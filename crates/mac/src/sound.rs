//! Where the Mac plays sound, a thin wrapper around Core Audio.

use core_foundation::base::TCFType;
use core_foundation::string::{CFString, CFStringRef};
use lapstead_core::{Error, Sound, SoundOutput};
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{size_of, MaybeUninit};
use std::ptr;
use std::sync::{Mutex, OnceLock};

const fn code(name: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*name)
}
const SYSTEM: u32 = 1; // kAudioObjectSystemObject
const EVERYWHERE: u32 = code(b"glob"); // kAudioObjectPropertyScopeGlobal
const OUTPUT: u32 = code(b"outp"); // kAudioObjectPropertyScopeOutput
const DEVICES: Property = Property::new(b"dev#", EVERYWHERE); // kAudioHardwarePropertyDevices
const IN_USE: Property = Property::new(b"dOut", EVERYWHERE); // kAudioHardwarePropertyDefaultOutputDevice
const UID: Property = Property::new(b"uid ", EVERYWHERE); // kAudioDevicePropertyDeviceUID
const NAME: Property = Property::new(b"lnam", EVERYWHERE); // kAudioObjectPropertyName
const CAN_BE_USED: Property = Property::new(b"dflt", OUTPUT); // kAudioDevicePropertyDeviceCanBeDefaultDevice
const MUTE: Property = Property::new(b"mute", OUTPUT); // kAudioDevicePropertyMute
const HIDDEN: Property = Property::new(b"hidn", EVERYWHERE); // kAudioDevicePropertyIsHidden

/// `AudioObjectPropertyAddress`.
#[repr(C)]
struct Property {
    selector: u32,
    scope: u32,
    element: u32,
}

impl Property {
    const fn new(name: &[u8; 4], scope: u32) -> Self {
        Self { selector: code(name), scope, element: 0 }
    }
}

static CHANGED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
/// The devices that already report when they are muted.
static HEARD: Mutex<Vec<u32>> = Mutex::new(vec![]);

type Listener = extern "C" fn(u32, u32, *const Property, *mut c_void) -> i32;

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyDataSize(
        object: u32,
        property: *const Property,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
    ) -> i32;
    fn AudioObjectGetPropertyData(
        object: u32,
        property: *const Property,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
        object: u32,
        property: *const Property,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        data: *const c_void,
    ) -> i32;
    fn AudioObjectIsPropertySettable(object: u32, property: *const Property, settable: *mut u8) -> i32;
    fn AudioObjectAddPropertyListener(
        object: u32,
        property: *const Property,
        listener: Listener,
        client: *mut c_void,
    ) -> i32;
}

/// The outputs that System Settings lists, too.
pub fn read() -> Sound {
    let current = number(SYSTEM, &IN_USE).and_then(|device| text(device, &UID));
    let devices = devices();
    listen_to(&devices);
    let mut muted = HashMap::new();
    let outputs = devices
        .into_iter()
        .filter(|device| number(*device, &CAN_BE_USED) == Some(1) && number(*device, &HIDDEN) != Some(1))
        .filter_map(|device| {
            let output = SoundOutput { id: text(device, &UID)?, name: text(device, &NAME)? };
            if can_be_muted(device) {
                muted.extend(number(device, &MUTE).map(|on| (output.id.clone(), on == 1)));
            }
            Some(output)
        })
        .collect();
    Sound { outputs, current, muted }
}

/// Like picking the output in System Settings.
pub fn play_on(id: &str) -> Result<(), Error> {
    let device = device_named(id).ok_or(Error::SoundRefused)?;
    set_number(SYSTEM, &IN_USE, device).ok_or(Error::SoundRefused)
}

/// Like the mute key, but for this output, whether it is in use or not.
pub fn set_muted(id: &str, muted: bool) -> Result<(), Error> {
    let device = device_named(id).filter(|device| can_be_muted(*device)).ok_or(Error::MuteRefused)?;
    set_number(device, &MUTE, muted.into()).ok_or(Error::MuteRefused)
}

fn device_named(id: &str) -> Option<u32> {
    devices().into_iter().find(|device| text(*device, &UID).as_deref() == Some(id))
}

/// Many monitors have no volume that the Mac could change.
fn can_be_muted(device: u32) -> bool {
    let mut settable = 0;
    // SAFETY: `settable` is a `Boolean` of Core Audio, which is one byte. A missing property is reported as an error.
    unsafe { AudioObjectIsPropertySettable(device, &MUTE, &mut settable) == 0 && settable != 0 }
}

/// Calls back on a thread of Core Audio when an output comes or goes, another one is in use, or one that was
/// [`read`] is muted or no longer is. Only the first call counts.
pub fn on_change(changed: impl Fn() + Send + Sync + 'static) {
    if CHANGED.set(Box::new(changed)).is_ok() {
        listen(SYSTEM, &DEVICES);
        listen(SYSTEM, &IN_USE);
    }
}

/// Only a device itself reports that it was muted, so this follows as they come and go.
fn listen_to(devices: &[u32]) {
    if devices.is_empty() {
        return; // The list could not be read. Forgetting them would register each a second time.
    }
    let mut heard = HEARD.lock().unwrap_or_else(|e| e.into_inner());
    heard.retain(|device| devices.contains(device)); // The system may give the number of one that is gone to another.
    for device in devices {
        if !heard.contains(device) && can_be_muted(*device) {
            listen(*device, &MUTE);
            heard.push(*device);
        }
    }
}

fn listen(object: u32, property: &Property) {
    extern "C" fn listener(_: u32, _: u32, _: *const Property, _: *mut c_void) -> i32 {
        if let Some(changed) = CHANGED.get() {
            changed();
        }
        0
    }
    // SAFETY: the listener has the type Core Audio expects, and needs no data of its own.
    unsafe { AudioObjectAddPropertyListener(object, property, listener, ptr::null_mut()) };
}

fn devices() -> Vec<u32> {
    let mut size = 0;
    // SAFETY: only writes the size.
    if unsafe { AudioObjectGetPropertyDataSize(SYSTEM, &DEVICES, 0, ptr::null(), &mut size) } != 0 {
        return vec![];
    }
    let mut devices = vec![0_u32; size as usize / size_of::<u32>()];
    // SAFETY: there is room for `size` bytes. A list that got shorter since then says so in `size`.
    let status =
        unsafe { AudioObjectGetPropertyData(SYSTEM, &DEVICES, 0, ptr::null(), &mut size, devices.as_mut_ptr().cast()) };
    devices.truncate(if status == 0 { size as usize / size_of::<u32>() } else { 0 });
    devices
}

fn number(object: u32, property: &Property) -> Option<u32> {
    // SAFETY: only used for properties that are one `u32`.
    unsafe { value(object, property) }
}

/// `None` when the system refuses.
fn set_number(object: u32, property: &Property, value: u32) -> Option<()> {
    let size = size_of::<u32>() as u32;
    // SAFETY: only used for properties that are one `u32`, as large as the data.
    let status =
        unsafe { AudioObjectSetPropertyData(object, property, 0, ptr::null(), size, (&raw const value).cast()) };
    (status == 0).then_some(())
}

fn text(object: u32, property: &Property) -> Option<String> {
    // SAFETY: only used for properties that are a string, which belongs to the caller.
    let text = unsafe {
        let text: CFStringRef = value(object, property)?;
        (!text.is_null()).then(|| CFString::wrap_under_create_rule(text))
    };
    text.map(|text| text.to_string())
}

/// # Safety
/// `T` must be what Core Audio writes for this property.
unsafe fn value<T: Copy>(object: u32, property: &Property) -> Option<T> {
    let mut size = size_of::<T>() as u32;
    let mut out = MaybeUninit::<T>::uninit();
    // SAFETY: there is room for `size` bytes.
    let status =
        unsafe { AudioObjectGetPropertyData(object, property, 0, ptr::null(), &mut size, out.as_mut_ptr().cast()) };
    // SAFETY: it was written completely, and the caller promises that it is a `T`.
    (status == 0 && size as usize == size_of::<T>()).then(|| unsafe { out.assume_init() })
}
