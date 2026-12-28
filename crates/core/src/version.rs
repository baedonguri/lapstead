//! Which version of the app runs, and whether another one is newer.

use serde::{Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Three numbers, such as 0.2.0. Compared as numbers, so 0.10.0 is newer than 0.9.0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, type = "string"))]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// The one that runs. Every crate of the app has the same.
    pub fn running() -> Self {
        env!("CARGO_PKG_VERSION").parse().expect("Cargo.toml has a version of three numbers")
    }

    pub fn is_newer(self) -> bool {
        self > Self::running()
    }
}

/// Fails for anything but three numbers: a version made for trying out is never an update.
impl FromStr for Version {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let numbers: Vec<u32> = text.split('.').map(str::parse).collect::<Result<_, _>>().map_err(|_| ())?;
        let [major, minor, patch] = numbers[..] else { return Err(()) };
        Ok(Self(major, minor, patch))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        let v = |text: &str| text.parse::<Version>().unwrap();
        assert!(v("0.10.0") > v("0.9.9") && v("1.0.0") > v("0.99.0") && v("0.2.1") > v("0.2.0"));
        assert!(!Version::running().is_newer());
        assert_eq!(v("0.10.2").to_string(), "0.10.2");
    }

    #[test]
    fn anything_but_three_numbers_is_no_version() {
        for text in ["", "1.2", "1.2.3.4", "v1.2.3", "1.2.3-beta", "1.2.x", "-1.2.3", "1..3"] {
            assert_eq!(text.parse::<Version>(), Err(()), "{text}");
        }
    }
}
