//! Tells whether an app was signed by whoever signed this one, a thin wrapper around the Security framework.

use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::url::{CFURLRef, CFURL};
use std::path::Path;
use std::ptr;

const CHECK_ALL_ARCHITECTURES: u32 = 1 << 0; // kSecCSCheckAllArchitectures
const CHECK_NESTED_CODE: u32 = 1 << 3; // kSecCSCheckNestedCode
const STRICT_VALIDATE: u32 = 1 << 4; // kSecCSStrictValidate

#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SecCodeCopySelf(flags: u32, out: *mut CFTypeRef) -> i32;
    fn SecCodeCopyDesignatedRequirement(code: CFTypeRef, flags: u32, out: *mut CFTypeRef) -> i32;
    fn SecStaticCodeCreateWithPath(path: CFURLRef, flags: u32, out: *mut CFTypeRef) -> i32;
    fn SecStaticCodeCheckValidity(code: CFTypeRef, flags: u32, requirement: CFTypeRef) -> i32;
}

/// Whether nothing in the app at `path` was changed since it was signed, and macOS takes it for another version
/// of this one: the same bundle ID and the same certificate. That is also what Accessibility access is tied to.
/// Never true for a build without a certificate, since macOS only takes that for the very same build.
pub fn is_from_same_maker(path: &Path) -> bool {
    // SAFETY: each function gets valid objects and hands out one that is ours, see `created`.
    // A missing requirement ends here and never reaches the check, which would accept any signature without one.
    unsafe {
        let Some(this) = created(|out| SecCodeCopySelf(0, out)) else { return false };
        let requirement = created(|out| SecCodeCopyDesignatedRequirement(this.as_CFTypeRef(), 0, out));
        let Some(requirement) = requirement else { return false };
        let Some(url) = CFURL::from_path(path, true) else { return false };
        let app = created(|out| SecStaticCodeCreateWithPath(url.as_concrete_TypeRef(), 0, out));
        let Some(app) = app else { return false };
        let flags = CHECK_ALL_ARCHITECTURES | CHECK_NESTED_CODE | STRICT_VALIDATE;
        SecStaticCodeCheckValidity(app.as_CFTypeRef(), flags, requirement.as_CFTypeRef()) == 0
    }
}

/// The object a function gives away through its last argument, or `None` when it fails.
///
/// # Safety
/// After answering 0, `create` must have written an object that belongs to the caller, or null.
unsafe fn created(create: impl FnOnce(*mut CFTypeRef) -> i32) -> Option<CFType> {
    let mut out = ptr::null();
    let status = create(&mut out);
    // SAFETY: the caller promises that the object is valid and given away.
    (status == 0 && !out.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(out) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_of_someone_else_is_refused() {
        assert!(!is_from_same_maker(Path::new("/System/Applications/Calculator.app")));
        assert!(!is_from_same_maker(Path::new("/nowhere")));
    }
}
