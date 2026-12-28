//! The system the app runs on. This is the only file that names one: another system gets its own
//! crate next to `crates/mac`, implements `Platform` there and is named here.

use lapstead_core::Platform;

#[cfg(target_os = "macos")]
pub use lapstead_mac::MacPlatform as Host;

#[cfg(not(target_os = "macos"))]
compile_error!("Lapstead runs on macOS only. See \"Another system\" in docs/architecture.md.");

/// The windows and displays of that system.
pub type HostDesktop = <Host as Platform>::Desktop;
