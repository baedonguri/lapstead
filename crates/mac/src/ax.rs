//! A thin, safe wrapper around the Accessibility C API.

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::{CGPoint, CGSize};
use lapstead_core::Rect;
use std::ffi::c_void;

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
    fn AXUIElementSetMessagingTimeout(el: CFTypeRef, seconds: f32) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> u8;
}

pub fn has_access() -> bool {
    trusted(false)
}

/// Shows the system prompt if access was not given yet.
pub fn request_access() -> bool {
    trusted(true)
}

fn trusted(prompt: bool) -> bool {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let options = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::from(prompt))]);
    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) != 0 }
}

/// Set on the system-wide element: a limit set on an app does not fully cover its windows.
pub fn limit_waiting(seconds: f32) {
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

pub struct Element(CFType);

impl Element {
    pub fn app(pid: i32) -> Self {
        Self(unsafe { CFType::wrap_under_create_rule(AXUIElementCreateApplication(pid)) })
    }

    pub fn same_as(&self, other: &Element) -> bool {
        self.0 == other.0
    }

    pub fn exists(&self) -> bool {
        !matches!(self.get("AXRole"), Err(AxError(INVALID_ELEMENT)))
    }

    pub fn windows(&self) -> Result<Vec<Element>, AxError> {
        let list = self.get("AXWindows")?.downcast_into::<CFArray>().ok_or(AxError(0))?;
        Ok(list.iter().map(|p| Element(unsafe { CFType::wrap_under_get_rule(*p) })).collect())
    }

    /// Title and frame, or `None` for windows we leave alone: dialogs, minimized, full screen.
    /// Every question to another app waits for its answer, so this asks for all six values at once.
    pub fn describe(&self) -> Result<Option<(String, Rect)>, AxError> {
        let names = ["AXSubrole", "AXMinimized", "AXFullScreen", "AXTitle", "AXPosition", "AXSize"];
        let [subrole, minimized, full_screen, title, position, size] = self.get_all(names)?;
        if string(&subrole).as_deref() != Some("AXStandardWindow") || flag(&minimized) || flag(&full_screen) {
            return Ok(None);
        }
        Ok(Some((string(&title).unwrap_or_default(), rect(&position, &size)?)))
    }

    pub fn frame(&self) -> Result<Rect, AxError> {
        let [position, size] = self.get_all(["AXPosition", "AXSize"])?;
        rect(&position, &size)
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

    pub fn enhanced_ui(&self) -> bool {
        self.get("AXEnhancedUserInterface").is_ok_and(|v| flag(&v))
    }

    pub fn set_enhanced_ui(&self, on: bool) {
        let _ = self.set("AXEnhancedUserInterface", &CFBoolean::from(on).as_CFType());
    }

    /// Answers in the same order. A value the element doesn't have comes back as an error object,
    /// which is neither text, a flag nor a rect.
    fn get_all<const N: usize>(&self, names: [&str; N]) -> Result<[CFType; N], AxError> {
        let names = CFArray::from_CFTypes(&names.map(CFString::new));
        let mut out: CFArrayRef = std::ptr::null();
        let e = unsafe {
            AXUIElementCopyMultipleAttributeValues(self.0.as_CFTypeRef(), names.as_concrete_TypeRef(), 0, &mut out)
        };
        if e != 0 || out.is_null() {
            return Err(AxError(e));
        }
        let values: CFArray = unsafe { CFArray::wrap_under_create_rule(out) };
        let values: Vec<CFType> = values.iter().map(|v| unsafe { CFType::wrap_under_get_rule(*v) }).collect();
        values.try_into().map_err(|_| AxError(0))
    }

    fn get(&self, name: &str) -> Result<CFType, AxError> {
        let name = CFString::new(name);
        let mut out: CFTypeRef = std::ptr::null();
        let e = unsafe { AXUIElementCopyAttributeValue(self.0.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut out) };
        if e != 0 || out.is_null() {
            return Err(AxError(e));
        }
        Ok(unsafe { CFType::wrap_under_create_rule(out) })
    }

    fn set_value(&self, name: &str, kind: u32, value: *const c_void) -> Result<(), AxError> {
        let value = unsafe { CFType::wrap_under_create_rule(AXValueCreate(kind, value)) };
        self.set(name, &value)
    }

    fn set(&self, name: &str, value: &CFType) -> Result<(), AxError> {
        let name = CFString::new(name);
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
    // Checks the type itself: false for anything that is not a point or a size.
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
