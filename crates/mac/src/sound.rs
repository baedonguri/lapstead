//! Where the Mac plays sound, a thin wrapper around Core Audio.

use core_foundation::base::TCFType;
use core_foundation::string::{CFString, CFStringRef};
use lapstead_core::{Error, Sound, SoundOutput};
use std::ffi::c_void;
use std::mem::{size_of, MaybeUninit};
use std::ptr;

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
    let outputs = devices()
        .into_iter()
        .filter(|device| number(*device, &CAN_BE_USED) == Some(1) && number(*device, &HIDDEN) != Some(1))
        .filter_map(|device| Some(SoundOutput { id: text(device, &UID)?, name: text(device, &NAME)? }))
        .collect();
    Sound { outputs, current }
}

/// Like picking the output in System Settings.
pub fn play_on(id: &str) -> Result<(), Error> {
    let device = devices().into_iter().find(|device| text(*device, &UID).as_deref() == Some(id));
    let device = device.ok_or(Error::SoundRefused)?;
    // SAFETY: the data is one `u32`, as large as this property.
    let status = unsafe {
        AudioObjectSetPropertyData(SYSTEM, &IN_USE, 0, ptr::null(), size_of::<u32>() as u32, (&raw const device).cast())
    };
    if status == 0 {
        Ok(())
    } else {
        Err(Error::SoundRefused)
    }
}

/// Calls back on a thread of Core Audio when an output comes or goes, or another one is in use.
pub fn on_change(changed: impl Fn() + Send + Sync + 'static) {
    type Changed = Box<dyn Fn() + Send + Sync>;
    extern "C" fn listener(_: u32, _: u32, _: *const Property, client: *mut c_void) -> i32 {
        // SAFETY: `client` is the box from below, which is never freed and may be used from any thread.
        let changed = unsafe { &*client.cast::<Changed>() };
        changed();
        0
    }
    // It lasts as long as the app.
    let client: *mut Changed = Box::into_raw(Box::new(Box::new(changed)));
    for property in [&DEVICES, &IN_USE] {
        // SAFETY: the listener has the type Core Audio expects, and `client` stays valid.
        unsafe { AudioObjectAddPropertyListener(SYSTEM, property, listener, client.cast()) };
    }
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
