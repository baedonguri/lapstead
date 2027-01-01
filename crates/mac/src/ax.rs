//! A thin, safe wrapper around the Accessibility C API.
//!
//! Core Foundation has two ways to hand out an object, told apart by the name of the function: "Create" and
//! "Copy" give it away, "Get" only lends it. `wrap_under_create_rule` and `wrap_under_get_rule` follow that.

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::{CGPoint, CGSize};
use lapstead_core::Rect;
use std::ffi::c_void;
use std::sync::LazyLock;

const POINT: u32 = 1; // kAXValueCGPointType
const SIZE: u32 = 2; // kAXValueCGSizeType
const INVALID_ELEMENT: i32 = -25202;
const CANNOT_COMPLETE: i32 = -25204;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(el: CFTypeRef, name: CFStringRef, out: *mut CFTypeRef) -> i32;
    fn AXUIElementCopyMultipleAttributeValues(
        el: CFTypeRef,
        names: CFArrayRef,
        options: u32,
        out: *mut CFArrayRef,
    ) -> i32;
    fn AXUIElementSetAttributeValue(el: CFTypeRef, name: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementPerformAction(el: CFTypeRef, name: CFStringRef) -> i32;
    fn AXUIElementSetMessagingTimeout(el: CFTypeRef, seconds: f32) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> u8;
}

type GetWindow = unsafe extern "C" fn(el: CFTypeRef, out: *mut u32) -> i32;

/// Tells the number the window server gave a window. Accessibility has no public function for it, and window
/// managers have used this one for years. It is looked up while running, so a macOS without it costs the
/// numbers and not the start of the app.
static GET_WINDOW: LazyLock<Option<GetWindow>> = LazyLock::new(|| {
    // SAFETY: the name is a valid C string, and the function by this name has had this type since it exists.
    // A null pointer, for a name that is not there, becomes `None`.
    unsafe {
        let found = libc::dlsym(libc::RTLD_DEFAULT, c"_AXUIElementGetWindow".as_ptr());
        std::mem::transmute::<*mut c_void, Option<GetWindow>>(found)
    }
});

pub fn has_access() -> bool {
    trusted(false)
}

/// Opens the page of System Settings where the person gives access.
pub fn open_access_settings() {
    trusted(true); // Shows the system prompt, and puts the app on the list there.
    let page = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
    // By its full path: what this app starts can use its Accessibility access.
    let _ = std::process::Command::new("/usr/bin/open").arg(page).status();
}

fn trusted(prompt: bool) -> bool {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let options = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::from(prompt))]);
    // SAFETY: `options` is a valid dictionary until the call returns.
    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) != 0 }
}

/// Set on the system-wide element: a limit set on an app does not fully cover its windows.
pub fn limit_waiting(seconds: f32) {
    // SAFETY: the element is created here, so it is valid and ours.
    unsafe {
        let system = CFType::wrap_under_create_rule(AXUIElementCreateSystemWide());
        AXUIElementSetMessagingTimeout(system.as_CFTypeRef(), seconds);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AxError(i32);

impl AxError {
    pub fn is_timeout(self) -> bool {
        self.0 == CANNOT_COMPLETE
    }
}

#[derive(Clone)]
pub struct Element(CFType);

impl Element {
    pub fn app(pid: i32) -> Self {
        // SAFETY: a created element is ours. One for a process that is gone is valid too, it just never answers.
        Self(unsafe { CFType::wrap_under_create_rule(AXUIElementCreateApplication(pid)) })
    }

    pub fn same_as(&self, other: &Element) -> bool {
        self.0 == other.0
    }

    pub fn exists(&self) -> bool {
        !matches!(self.get("AXRole"), Err(AxError(INVALID_ELEMENT)))
    }

    /// The number the window server gave this window, see [`GET_WINDOW`].
    pub fn number(&self) -> Option<u32> {
        let get_window = (*GET_WINDOW)?;
        let mut number = 0;
        // SAFETY: the element is valid, and `number` is only used after the call reports success.
        let e = unsafe { get_window(self.0.as_CFTypeRef(), &mut number) };
        (e == 0 && number != 0).then_some(number)
    }

    pub fn windows(&self) -> Result<Vec<Element>, AxError> {
        let list = self.get("AXWindows")?.downcast_into::<CFArray>().ok_or(AxError(0))?;
        // SAFETY: the list holds valid elements and lends them, so each one is retained.
        Ok(list.iter().map(|p| Element(unsafe { CFType::wrap_under_get_rule(*p) })).collect())
    }

    /// The window of an app that gets what the person types.
    pub fn focused_window(&self) -> Option<Element> {
        self.get("AXFocusedWindow").ok().map(Element)
    }

    /// Puts a window in front of the others of its app.
    pub fn raise(&self) {
        let name = CFString::new("AXRaise");
        // SAFETY: element and name are valid until the call returns.
        unsafe { AXUIElementPerformAction(self.0.as_CFTypeRef(), name.as_concrete_TypeRef()) };
    }

    /// Brings an app to the front.
    pub fn set_frontmost(&self) {
        let _ = self.set("AXFrontmost", &CFBoolean::from(true).as_CFType());
    }

    /// Title, frame and whether it is in full screen, or `None` for windows we leave alone: dialogs and minimized ones.
    /// Every question to another app waits for its answer, so this asks for all six values at once.
    pub fn describe(&self) -> Result<Option<(String, Rect, bool)>, AxError> {
        let names = ["AXSubrole", "AXMinimized", "AXFullScreen", "AXTitle", "AXPosition", "AXSize"];
        let [subrole, minimized, full_screen, title, position, size] = self.get_all(names)?;
        if string(&subrole).as_deref() != Some("AXStandardWindow") || flag(&minimized) {
            return Ok(None);
        }
        Ok(Some((string(&title).unwrap_or_default(), rect(&position, &size)?, flag(&full_screen))))
    }

    pub fn frame(&self) -> Result<Rect, AxError> {
        let [position, size] = self.get_all(["AXPosition", "AXSize"])?;
        rect(&position, &size)
    }

    /// The frame, and whether the window is in full screen. That changes as soon as it is on its way there.
    pub fn pose(&self) -> Result<(Rect, bool), AxError> {
        let [position, size, full_screen] = self.get_all(["AXPosition", "AXSize", "AXFullScreen"])?;
        Ok((rect(&position, &size)?, flag(&full_screen)))
    }

    /// Returns before the window is there.
    pub fn set_full_screen(&self, on: bool) -> Result<(), AxError> {
        self.set("AXFullScreen", &CFBoolean::from(on).as_CFType())
    }

    /// Size, position, size: the first size may be limited by the monitor the window is leaving.
    pub fn set_frame(&self, r: &Rect) -> Result<Rect, AxError> {
        let (p, s) = (CGPoint::new(r.x, r.y), CGSize::new(r.w, r.h));
        // Windows that cannot be resized still move, so only the position has to work.
        let _ = self.set_value("AXSize", SIZE, (&raw const s).cast());
        self.set_value("AXPosition", POINT, (&raw const p).cast())?;
        let _ = self.set_value("AXSize", SIZE, (&raw const s).cast());
        self.frame()
    }

    /// Fails only when the app does not answer. Most don't know the attribute, which means that it is off.
    pub fn enhanced_ui(&self) -> Result<bool, AxError> {
        match self.get("AXEnhancedUserInterface") {
            Ok(value) => Ok(flag(&value)),
            Err(e) if e.is_timeout() => Err(e),
            Err(_) => Ok(false),
        }
    }

    pub fn set_enhanced_ui(&self, on: bool) {
        let _ = self.set("AXEnhancedUserInterface", &CFBoolean::from(on).as_CFType());
    }

    /// Answers in the same order. A value the element doesn't have comes back as an error object,
    /// which is neither text, a flag nor a rect.
    fn get_all<const N: usize>(&self, names: [&str; N]) -> Result<[CFType; N], AxError> {
        let names = CFArray::from_CFTypes(&names.map(CFString::new));
        let mut out: CFArrayRef = std::ptr::null();
        // SAFETY: element and names are valid, and `out` is only read after the call reports success.
        let e = unsafe {
            AXUIElementCopyMultipleAttributeValues(self.0.as_CFTypeRef(), names.as_concrete_TypeRef(), 0, &mut out)
        };
        if e != 0 || out.is_null() {
            return Err(AxError(e));
        }
        // SAFETY: a copied array is ours, and checked for null above.
        let values: CFArray = unsafe { CFArray::wrap_under_create_rule(out) };
        // SAFETY: the array lends its values, so each one is retained.
        let values: Vec<CFType> = values.iter().map(|v| unsafe { CFType::wrap_under_get_rule(*v) }).collect();
        values.try_into().map_err(|_| AxError(0))
    }

    fn get(&self, name: &str) -> Result<CFType, AxError> {
        let name = CFString::new(name);
        let mut out: CFTypeRef = std::ptr::null();
        // SAFETY: element and name are valid, and `out` is only read after the call reports success.
        let e = unsafe { AXUIElementCopyAttributeValue(self.0.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut out) };
        if e != 0 || out.is_null() {
            return Err(AxError(e));
        }
        // SAFETY: a copied value is ours, and checked for null above.
        Ok(unsafe { CFType::wrap_under_create_rule(out) })
    }

    fn set_value(&self, name: &str, kind: u32, value: *const c_void) -> Result<(), AxError> {
        // SAFETY: `set_frame`, the only caller, passes a pointer to a value of the type that `kind` names.
        let value = unsafe { CFType::wrap_under_create_rule(AXValueCreate(kind, value)) };
        self.set(name, &value)
    }

    fn set(&self, name: &str, value: &CFType) -> Result<(), AxError> {
        let name = CFString::new(name);
        // SAFETY: element, name and value are valid until the call returns.
        match unsafe {
            AXUIElementSetAttributeValue(self.0.as_CFTypeRef(), name.as_concrete_TypeRef(), value.as_CFTypeRef())
        } {
            0 => Ok(()),
            e => Err(AxError(e)),
        }
    }
}

fn string(value: &CFType) -> Option<String> {
    value.downcast::<CFString>().map(|s| s.to_string())
}

fn flag(value: &CFType) -> bool {
    value.downcast::<CFBoolean>().is_some_and(bool::from)
}

fn rect(position: &CFType, size: &CFType) -> Result<Rect, AxError> {
    let mut p = CGPoint::new(0., 0.);
    let mut s = CGSize::new(0., 0.);
    // SAFETY: `p` and `s` have the types that `POINT` and `SIZE` name. The call checks the type of the value
    // itself: false for anything that is not a point or a size.
    let ok = unsafe {
        AXValueGetValue(position.as_CFTypeRef(), POINT, (&raw mut p).cast()) != 0
            && AXValueGetValue(size.as_CFTypeRef(), SIZE, (&raw mut s).cast()) != 0
    };
    if ok {
        Ok(Rect::new(p.x, p.y, s.width, s.height))
    } else {
        Err(AxError(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If this fails, Apple removed the function and no window has a mark any more.
    #[test]
    fn macos_can_tell_the_number_of_a_window() {
        assert!(GET_WINDOW.is_some());
    }
}
