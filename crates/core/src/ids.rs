//! Names for the things that are told apart: a type each, so one can't be passed for another.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! text_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
        pub struct $name(String);

        impl $name {
            /// One that nothing else has.
            pub fn random() -> Self {
                Self(uuid::Uuid::new_v4().to_string())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(id: &str) -> Self {
                Self(id.into())
            }
        }

        impl From<String> for $name {
            fn from(id: String) -> Self {
                Self(id)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

text_id!(
    /// Names a layout. It stays the same when the layout is renamed.
    LayoutId
);
text_id!(
    /// Names a pinned window within its layout.
    PinId
);

/// Names a window on screen for as long as it exists. Given out by the [`Desktop`](crate::Desktop),
/// and worth nothing after a restart of this app, unlike a [`WindowMark`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct WindowId(pub u32);

impl fmt::Display for WindowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Names a window for as long as it exists, also after a restart of this app. What it says is up to the
/// [`Desktop`](crate::Desktop), which never gives the same one to another window, not even after a restart
/// of the system.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WindowMark(String);

impl From<String> for WindowMark {
    fn from(mark: String) -> Self {
        Self(mark)
    }
}
