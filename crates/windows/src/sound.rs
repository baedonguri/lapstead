//! Where Windows plays sound.

use crate::com::{self, Apartment};
use lapstead_core::{Error, Sound, SoundOutput};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use windows::core::{IUnknown, IUnknown_Vtbl, Interface, Result, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Devices::Enumeration::{DeviceClass, DeviceInformation, DeviceWatcher};
use windows::Foundation::TypedEventHandler;
use windows::Media::Devices::MediaDevice;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{E_NOINTERFACE, S_OK};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Vtbl,
};
use windows::Win32::Media::Audio::{
    eConsole, eMultimedia, eRender, ERole, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL, STGM_READ};

type Changed = Box<dyn Fn() + Send + Sync>;
static CHANGED: OnceLock<Changed> = OnceLock::new();

fn tell() {
    if let Some(changed) = CHANGED.get() {
        changed();
    }
}

/// Reads the outputs, and hears from then on when one of them is muted. Windows wants to be asked for each one.
#[derive(Default)]
pub struct Outputs {
    heard: Vec<Heard>,
}

impl Outputs {
    /// The outputs that the settings of Windows list, too. The thread has to be in an [`Apartment`] for as long as
    /// `self` is there.
    pub fn read(&mut self) -> Sound {
        self.try_to_read().unwrap_or_default()
    }

    fn try_to_read(&mut self) -> Result<Sound> {
        let all = devices()?;
        // SAFETY: only reads. Without any output there is none in use, which is an error here.
        let current = unsafe { all.GetDefaultAudioEndpoint(eRender, eConsole) }.and_then(|device| id(&device)).ok();
        // SAFETY: only reads. An output that goes meanwhile is an error, and left out.
        let active: Vec<IMMDevice> = unsafe {
            let active = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            (0..active.GetCount()?).filter_map(|i| active.Item(i).ok()).collect()
        };
        let mut sound = Sound { current, ..Sound::default() };
        for device in active {
            let (Ok(id), Ok(name)) = (id(&device), name(&device)) else { continue };
            if let Ok(muted) = self.hear(&id, &device) {
                sound.muted.insert(id.clone(), muted);
            }
            sound.outputs.push(SoundOutput { id, name });
        }
        self.heard.retain(|heard| sound.outputs.iter().any(|output| output.id == heard.id));
        Ok(sound)
    }

    /// Answers whether it is muted now.
    fn hear(&mut self, id: &str, device: &IMMDevice) -> Result<bool> {
        if !self.heard.iter().any(|heard| heard.id == id) {
            self.heard.push(Heard::new(id, volume(device)?)?);
        }
        let heard = self.heard.iter().find(|heard| heard.id == id).expect("it was added above");
        // SAFETY: only reads.
        Ok(unsafe { heard.volume.GetMute() }?.as_bool())
    }
}

/// An output that reports when it is muted, until this is dropped.
struct Heard {
    id: String,
    volume: IAudioEndpointVolume,
    listener: IAudioEndpointVolumeCallback,
}

impl Heard {
    fn new(id: &str, volume: IAudioEndpointVolume) -> Result<Self> {
        // SAFETY: the listener is never freed.
        let listener = unsafe {
            let listener = MuteListener::make(volume.GetMute()?.as_bool());
            volume.RegisterControlChangeNotify(&listener)?;
            listener
        };
        Ok(Self { id: id.into(), volume, listener })
    }
}

impl Drop for Heard {
    fn drop(&mut self) {
        // SAFETY: the listener was registered with this volume.
        let _ = unsafe { self.volume.UnregisterControlChangeNotify(&self.listener) };
    }
}

/// What Windows calls when the volume of an output changes. Written out by hand, because the short way of the
/// `windows` crate needs another crate. It is a few bytes, and never freed: Windows may still be calling it when its
/// output goes.
#[repr(C)]
struct MuteListener {
    methods: &'static IAudioEndpointVolumeCallback_Vtbl,
    /// Windows also reports each step of the volume, which means nothing here.
    was_muted: AtomicBool,
}

impl MuteListener {
    const METHODS: IAudioEndpointVolumeCallback_Vtbl = IAudioEndpointVolumeCallback_Vtbl {
        base__: IUnknown_Vtbl { QueryInterface: Self::query, AddRef: Self::count, Release: Self::count },
        OnNotify: Self::notify,
    };

    fn make(is_muted: bool) -> IAudioEndpointVolumeCallback {
        let listener = Box::leak(Box::new(Self { methods: &Self::METHODS, was_muted: is_muted.into() }));
        // SAFETY: it starts with the methods of this interface, as every object of COM does, and lasts forever.
        unsafe { IAudioEndpointVolumeCallback::from_raw((listener as *mut Self).cast()) }
    }

    unsafe extern "system" fn query(this: *mut c_void, wanted: *const GUID, out: *mut *mut c_void) -> HRESULT {
        // SAFETY: Windows passes a valid name, and room for the answer.
        unsafe {
            let is_this = [IUnknown::IID, IAudioEndpointVolumeCallback::IID].contains(&*wanted);
            *out = if is_this { this } else { std::ptr::null_mut() };
            if is_this {
                S_OK
            } else {
                E_NOINTERFACE
            }
        }
    }

    /// Nobody counts who still uses it, because it is never freed.
    unsafe extern "system" fn count(_: *mut c_void) -> u32 {
        1
    }

    unsafe extern "system" fn notify(this: *mut c_void, news: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> HRESULT {
        // SAFETY: `this` is the listener from `make`, and Windows passes valid news. Several threads may be here at once.
        let (listener, is_muted) = unsafe { (&*this.cast::<Self>(), (*news).bMuted.as_bool()) };
        if listener.was_muted.swap(is_muted, Ordering::Relaxed) != is_muted {
            tell();
        }
        S_OK
    }
}

/// Like picking the output in the settings of Windows. Calls keep the device the person chose for those.
pub fn play_on(output: &str) -> std::result::Result<(), Error> {
    let _apartment = Apartment::enter();
    let switch = || {
        // SAFETY: asks for the interface that belongs to this class.
        let policy: PolicyConfig = unsafe { CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL) }?;
        [eConsole, eMultimedia].into_iter().try_for_each(|role| policy.set_default(output, role))
    };
    switch().map_err(|_| Error::SoundRefused)
}

/// Mutes this output like the button next to its volume, whether it is in use or not.
pub fn set_muted(output: &str, muted: bool) -> std::result::Result<(), Error> {
    let _apartment = Apartment::enter();
    let switch = || {
        // SAFETY: the text outlives the call.
        let device = unsafe { devices()?.GetDevice(&HSTRING::from(output)) }?;
        // SAFETY: a missing context means that nobody in particular did it.
        unsafe { volume(&device)?.SetMute(muted, std::ptr::null()) }
    };
    switch().map_err(|_| Error::MuteRefused)
}

/// Calls back on a thread of Windows when an output comes or goes, another one is in use, or one of the [`Outputs`]
/// is muted or no longer is. Only the first call counts.
pub fn on_change(changed: impl Fn() + Send + Sync + 'static) {
    if CHANGED.set(Box::new(changed)).is_ok() {
        let _apartment = Apartment::enter();
        let _ = try_to_watch();
    }
}

fn try_to_watch() -> Result<()> {
    MediaDevice::DefaultAudioRenderDeviceChanged(&TypedEventHandler::new(|_, _| {
        tell();
        Ok(())
    }))?;
    let watcher: DeviceWatcher = DeviceInformation::CreateWatcherDeviceClass(DeviceClass::AudioRender)?;
    watcher.Added(&TypedEventHandler::new(|_, _| {
        tell();
        Ok(())
    }))?;
    // Windows only looks for devices while someone also wants to know what became of them.
    watcher.Updated(&TypedEventHandler::new(|_, _| Ok(())))?;
    watcher.Removed(&TypedEventHandler::new(|_, _| {
        tell();
        Ok(())
    }))?;
    watcher.Start()?;
    std::mem::forget(watcher); // It lasts as long as the app.
    Ok(())
}

fn devices() -> Result<IMMDeviceEnumerator> {
    // SAFETY: asks for the interface that belongs to this class.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn volume(device: &IMMDevice) -> Result<IAudioEndpointVolume> {
    // SAFETY: takes no options.
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

fn id(device: &IMMDevice) -> Result<String> {
    // SAFETY: only reads, and the text is ours.
    unsafe { com::text(device.GetId()?) }
}

/// Such as "Speakers (Realtek Audio)", in the language of Windows.
fn name(device: &IMMDevice) -> Result<String> {
    // SAFETY: only reads.
    Ok(unsafe { device.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName) }?.to_string())
}

const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Windows has no official way to choose the output for all apps. This is the one its own settings use. It is the same
/// since Windows 7, and other apps that switch the output rely on it too.
#[derive(Clone)]
#[repr(transparent)]
struct PolicyConfig(IUnknown);

#[repr(C)]
struct PolicyConfigMethods {
    unknown: <IUnknown as Interface>::Vtable,
    /// About formats and settings of a device.
    others: [*const c_void; 10],
    set_default: unsafe extern "system" fn(this: *mut c_void, device: PCWSTR, role: ERole) -> HRESULT,
}

// SAFETY: it holds nothing but the pointer to an object of this interface, whose methods are listed in their order.
unsafe impl Interface for PolicyConfig {
    type Vtable = PolicyConfigMethods;
    const IID: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
}

impl PolicyConfig {
    fn set_default(&self, device: &str, role: ERole) -> Result<()> {
        let device = HSTRING::from(device);
        // SAFETY: the object is alive as long as `self`, and the text outlives the call.
        unsafe { (self.vtable().set_default)(self.as_raw(), PCWSTR(device.as_ptr()), role) }.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn the_output_in_use_is_one_of_the_outputs() {
        let _apartment = Apartment::enter();
        let mut all = Outputs::default();
        let Sound { outputs, current, muted } = all.read(); // A computer without any is fine.
        assert!(outputs.iter().all(|output| !output.name.is_empty()));
        assert!(current.iter().chain(muted.keys()).all(|id| outputs.iter().any(|output| output.id == *id)));
    }

    #[test]
    fn an_output_that_is_gone_changes_nothing() {
        let gone = "{0.0.0.00000000}.{00000000-0000-0000-0000-000000000000}";
        assert_eq!(play_on(gone), Err(Error::SoundRefused));
        assert_eq!(set_muted(gone, true), Err(Error::MuteRefused));
    }

    #[test]
    fn only_a_change_of_the_mute_is_told() {
        static TOLD: AtomicUsize = AtomicUsize::new(0);
        let _ = CHANGED.set(Box::new(|| {
            TOLD.fetch_add(1, Ordering::Relaxed);
        }));
        let listener = MuteListener::make(false);
        for (is_muted, told) in [(false, 0), (true, 1), (true, 1), (false, 2)] {
            let mut news = AUDIO_VOLUME_NOTIFICATION_DATA { bMuted: is_muted.into(), ..Default::default() };
            // SAFETY: `news` outlives the call.
            unsafe { listener.OnNotify(&mut news) }.unwrap();
            assert_eq!(TOLD.load(Ordering::Relaxed), told);
        }
        assert_eq!(listener.cast::<IUnknown>().unwrap().as_raw(), listener.as_raw());
        assert!(listener.cast::<IMMDevice>().is_err());
    }
}
