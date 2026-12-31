//! A desk as a short text that fits into a link and a QR code: its displays, and which app has a window where.
//! Whoever reads one can't know who wrote it, so [`Desk::read`] takes nothing on trust.
//!
//! The bytes, before they become letters:
//!
//! ```text
//! version  1
//! displays count, then for each: 1 if it is a laptop, x and y (i16), width and height (u16), in points, big endian
//! apps     count, then for each: its number in known_apps.txt from 1, or 0, the length of its id, and the id
//! windows  count, then for each: display (3 bits) and app (5 bits), then left, top, right, bottom in 240ths
//! ```
//!
//! `website/src/desk-code.js` reads the same bytes, see `tests/desk_links.txt`.

use crate::{Error, Rect};
use std::ops::RangeInclusive;

/// The website shows the desk behind a link like this. What follows `#` stays in the browser.
const SITE: &str = "https://baedonguri.github.io/lapstead/";
/// The website opens the app with the same desk behind this, and macOS brings it here.
const APP: &str = "lapstead://";
const MARK: &str = "#desk=";

const VERSION: u8 = 1;
/// More than anyone needs, and few enough that nobody can keep the app busy with a link.
const MOST_LETTERS: usize = 4096;
const MOST_DISPLAYS: usize = 8; // 3 bits
const MOST_APPS: usize = 32; // 5 bits
const MOST_WINDOWS: usize = 64;
/// Of an app id, in bytes.
const LONGEST_ID: usize = 155;
/// Width and height of a display, in points.
const DISPLAY_SIZES: RangeInclusive<u16> = 320..=16384;
/// Halves, thirds, quarters, fifths, sixths and eighths of a display are whole numbers of these.
const SHARES: f64 = 240.;

/// Apps many people have, one per line as id and name. Their place in the file is part of every link that was ever
/// made, so new ones go to the end and no line ever changes its place.
const KNOWN_APPS: &str = include_str!("known_apps.txt");

/// What a link says. Titles, and the names of displays and workspaces, have no place in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub displays: Vec<DeskDisplay>,
    pub windows: Vec<DeskWindow>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeskDisplay {
    pub laptop: bool,
    pub frame: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeskWindow {
    pub bundle_id: String,
    /// The place of its display in [`Desk::displays`].
    pub display: usize,
    /// As a share of the usable area of its display.
    pub rect: Rect,
}

impl Desk {
    /// The link to this desk. Fails when it is larger than [`Desk::read`] accepts.
    pub fn link(&self) -> Result<String, Error> {
        let mut apps: Vec<&str> = vec![];
        for w in &self.windows {
            if !apps.contains(&w.bundle_id.as_str()) {
                apps.push(&w.bundle_id);
            }
        }
        if self.displays.len() > MOST_DISPLAYS || apps.len() > MOST_APPS || self.windows.len() > MOST_WINDOWS {
            return Err(Error::DeskTooLarge);
        }
        let mut bytes = vec![VERSION, self.displays.len() as u8];
        for d in &self.displays {
            bytes.push(u8::from(d.laptop));
            // `as` stops at the ends of the type.
            bytes.extend([d.frame.x, d.frame.y].map(|v| (v.round() as i16).to_be_bytes()).concat());
            let sizes =
                [d.frame.w, d.frame.h].map(|v| (v.round() as u16).clamp(*DISPLAY_SIZES.start(), *DISPLAY_SIZES.end()));
            bytes.extend(sizes.map(u16::to_be_bytes).concat());
        }
        bytes.push(apps.len() as u8);
        for id in &apps {
            if let Some(i) = known_apps().position(|(known, _)| known == *id) {
                bytes.push(i as u8 + 1);
            } else {
                bytes.extend([0, id.len() as u8]);
                bytes.extend(id.as_bytes());
            }
        }
        bytes.push(self.windows.len() as u8);
        for w in &self.windows {
            let app = apps.iter().position(|id| *id == w.bundle_id).expect("every app was collected above");
            bytes.push((w.display << 5 | app) as u8);
            // Edges instead of sizes, so windows side by side still touch after rounding.
            let edges = [w.rect.x, w.rect.y, w.rect.x + w.rect.w, w.rect.y + w.rect.h];
            let [left, top, right, bottom] = edges.map(|v| (v * SHARES).round().clamp(0., SHARES) as u8);
            let (left, top) = (left.min(SHARES as u8 - 1), top.min(SHARES as u8 - 1));
            bytes.extend([left, top, right.max(left + 1), bottom.max(top + 1)]);
        }
        let letters = to_letters(&bytes);
        if letters.len() > MOST_LETTERS {
            return Err(Error::DeskTooLarge);
        }
        Ok(format!("{SITE}{MARK}{letters}"))
    }

    /// The desk behind a link. Every number in it is checked, and there is nothing after its end.
    pub fn read(link: &str) -> Result<Self, Error> {
        let link = link.trim();
        let ours = link.strip_prefix(SITE).or_else(|| link.strip_prefix(APP));
        let letters = ours.and_then(|rest| Some(rest.split_once(MARK)?.1));
        let letters = letters.filter(|letters| letters.len() <= MOST_LETTERS).ok_or(Error::NotADesk)?;
        let bytes = from_letters(letters).ok_or(Error::NotADesk)?;
        let mut bytes = Bytes(&bytes);
        match bytes.byte()? {
            VERSION => {}
            0 => return Err(Error::NotADesk),
            _ => return Err(Error::DeskTooNew),
        }
        let displays = bytes.list(1..=MOST_DISPLAYS, Bytes::display)?;
        let apps = bytes.list(0..=MOST_APPS, Bytes::app)?;
        let windows = bytes.list(0..=MOST_WINDOWS, |bytes| bytes.window(displays.len(), &apps))?;
        let laptops = displays.iter().filter(|d| d.laptop).count();
        if !bytes.0.is_empty() || laptops > 1 {
            return Err(Error::NotADesk);
        }
        Ok(Self { displays, windows })
    }
}

/// Whether an app can be named in a link. Bundle IDs of macOS can. Anything else may be the path of a file, which
/// can have the name of a person in it.
pub fn is_app_id(id: &str) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_');
    (1..=LONGEST_ID).contains(&id.len()) && id.bytes().all(allowed) && id.bytes().any(|b| b.is_ascii_alphanumeric())
}

/// What to call an app that nobody told the name of: "Zed" for "dev.zed.Zed".
pub fn app_name(id: &str) -> &str {
    let known = known_apps().find(|(known, _)| *known == id).map(|(_, name)| name);
    known.or_else(|| id.rsplit('.').find(|part| !part.is_empty())).unwrap_or(id)
}

fn known_apps() -> impl Iterator<Item = (&'static str, &'static str)> {
    KNOWN_APPS.lines().filter_map(|line| line.split_once(' '))
}

/// What is left to read. Every step fails at the end instead of going beyond it.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take(&mut self, count: usize) -> Result<&[u8], Error> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(Error::NotADesk)?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| Error::NotADesk)
    }

    fn byte(&mut self) -> Result<u8, Error> {
        self.array::<1>().map(|[byte]| byte)
    }

    fn list<T>(
        &mut self,
        counts: RangeInclusive<usize>,
        mut one: impl FnMut(&mut Self) -> Result<T, Error>,
    ) -> Result<Vec<T>, Error> {
        let count = usize::from(self.byte()?);
        if !counts.contains(&count) {
            return Err(Error::NotADesk);
        }
        (0..count).map(|_| one(self)).collect()
    }

    fn display(&mut self) -> Result<DeskDisplay, Error> {
        let laptop = match self.byte()? {
            0 => false,
            1 => true,
            _ => return Err(Error::NotADesk),
        };
        let (x, y) = (i16::from_be_bytes(self.array()?), i16::from_be_bytes(self.array()?));
        let (w, h) = (u16::from_be_bytes(self.array()?), u16::from_be_bytes(self.array()?));
        if !DISPLAY_SIZES.contains(&w) || !DISPLAY_SIZES.contains(&h) {
            return Err(Error::NotADesk);
        }
        Ok(DeskDisplay { laptop, frame: Rect::new(x.into(), y.into(), w.into(), h.into()) })
    }

    fn app(&mut self) -> Result<String, Error> {
        let number = usize::from(self.byte()?);
        if let Some(i) = number.checked_sub(1) {
            // A later version of the app knows more of them.
            return known_apps().nth(i).map(|(id, _)| id.into()).ok_or(Error::DeskTooNew);
        }
        let length = self.byte()?.into();
        let id = std::str::from_utf8(self.take(length)?).map_err(|_| Error::NotADesk)?;
        is_app_id(id).then(|| id.into()).ok_or(Error::NotADesk)
    }

    fn window(&mut self, displays: usize, apps: &[String]) -> Result<DeskWindow, Error> {
        let what = usize::from(self.byte()?);
        let (display, app) = (what >> 5, what & 31);
        let [left, top, right, bottom] = self.array::<4>()?.map(|v| f64::from(v) / SHARES);
        let bundle_id = apps.get(app).ok_or(Error::NotADesk)?.clone();
        if display >= displays || left >= right || top >= bottom || right > 1. || bottom > 1. {
            return Err(Error::NotADesk);
        }
        Ok(DeskWindow { bundle_id, display, rect: Rect::new(left, top, right - left, bottom - top) })
    }
}

/// The letters of base64 that a link can carry as they are, each for 6 bits.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn to_letters(bytes: &[u8]) -> String {
    let group = |three: &[u8]| {
        let bits = three.iter().enumerate().fold(0, |bits, (i, b)| bits | u32::from(*b) << (16 - 8 * i));
        let letter = move |i: usize| char::from(LETTERS[(bits >> (18 - 6 * i) & 63) as usize]);
        (0..=three.len()).map(letter).collect::<String>()
    };
    bytes.chunks(3).map(group).collect()
}

/// `None` for anything [`to_letters`] doesn't write.
fn from_letters(letters: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(letters.len() * 3 / 4);
    for four in letters.as_bytes().chunks(4) {
        let mut bits = 0;
        for (i, letter) in four.iter().enumerate() {
            bits |= (LETTERS.iter().position(|l| l == letter)? as u32) << (18 - 6 * i);
        }
        bytes.extend(&bits.to_be_bytes()[1..four.len()]);
    }
    (to_letters(&bytes) == letters).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(bundle_id: &str, display: usize, rect: Rect) -> DeskWindow {
        DeskWindow { bundle_id: bundle_id.into(), display, rect }
    }

    fn desk() -> Desk {
        let laptop = DeskDisplay { laptop: true, frame: Rect::new(0., 0., 1512., 982.) };
        let monitor = DeskDisplay { laptop: false, frame: Rect::new(-1158., -2160., 3840., 2160.) };
        let windows = vec![
            window("com.google.Chrome", 1, Rect::new(0., 0., 0.5, 1.)),
            window("dev.zed.Zed", 1, Rect::new(0.5, 0., 0.5, 1.)),
            window("com.example.own-app", 0, Rect::new(0.25, 0.125, 0.75, 0.875)),
            window("com.google.Chrome", 0, Rect::new(0., 0., 0.25, 0.5)),
        ];
        Desk { displays: vec![laptop, monitor], windows }
    }

    /// The bytes of `desk`, to break one at a time.
    fn bytes() -> Vec<u8> {
        from_letters(desk().link().unwrap().split_once(MARK).unwrap().1).unwrap()
    }

    fn read(bytes: &[u8]) -> Result<Desk, Error> {
        Desk::read(&format!("{SITE}{MARK}{}", to_letters(bytes)))
    }

    #[test]
    fn a_link_brings_the_same_desk_back() {
        let link = desk().link().unwrap();
        assert_eq!(Desk::read(&link), Ok(desk()));
        assert_eq!(Desk::read(&format!(" {}\n", link.replace("lapstead/", "lapstead/ko/"))), Ok(desk()));
        assert_eq!(Desk::read(&link.replace(SITE, "lapstead://open")), Ok(desk()));
    }

    #[test]
    fn a_window_that_reaches_beyond_its_display_is_cut_off_there() {
        let odd = [Rect::new(-0.1, 0.9999, 0.6, 0.4), Rect::new(1., 1., 0., 0.), Rect::new(0.3, 0.3, 0., 0.)];
        let windows = odd.map(|rect| window("a", 0, rect)).to_vec();
        let read = Desk::read(&Desk { windows, ..desk() }.link().unwrap()).unwrap();
        for w in &read.windows {
            assert!(w.rect.x >= 0. && w.rect.y >= 0. && w.rect.w > 0. && w.rect.h > 0., "{w:?}");
            assert!(w.rect.x + w.rect.w <= 1. && w.rect.y + w.rect.h <= 1., "{w:?}");
        }
        assert_eq!((read.windows[0].rect.x, read.windows[0].rect.w), (0., 0.5));
    }

    #[test]
    fn only_a_link_to_this_site_is_a_desk() {
        let link = desk().link().unwrap();
        for other in [
            "",
            "hello",
            "https://example.com/",
            &link.replace("baedonguri", "someone"),
            &link.replace("https", "http"),
            &link.replace(SITE, "lapstead:"),
            &link.replace("#desk=", "?desk="),
            &link.replace("#desk=", "#desk= "),
            &format!("{link}="),
            &format!("{link}é"),
            &format!("{SITE}{MARK}"),
        ] {
            assert_eq!(Desk::read(other), Err(Error::NotADesk), "{other}");
        }
    }

    #[test]
    fn a_link_that_was_cut_off_or_added_to_is_refused() {
        let bytes = bytes();
        for end in 0..bytes.len() {
            assert_eq!(read(&bytes[..end]), Err(Error::NotADesk), "{end}");
        }
        assert_eq!(read(&[&bytes[..], &[0]].concat()), Err(Error::NotADesk));
        assert_eq!(read(&vec![1; MOST_LETTERS]), Err(Error::NotADesk));
    }

    #[test]
    fn numbers_out_of_range_are_refused() {
        // Two displays of 9 bytes after the version and their count, then three apps.
        let apps = 2 + 2 * 9;
        let windows = bytes().len() - 4 * 5;
        let broken = [
            (0, 0, "no version"),
            (1, 0, "no display"),
            (1, 9, "too many displays"),
            (2, 2, "neither a laptop nor a monitor"),
            (11, 1, "two laptops"),
            (7, 0, "a display that is too narrow"),
            (7, 0xff, "a display that is too wide"),
            (apps, 33, "too many apps"),
            (apps + 5, b'/', "a path instead of an app"),
            (apps + 5, 0xff, "no text"),
            (windows - 1, 65, "too many windows"),
            (windows, 2 << 5, "a display that isn't there"),
            (windows, 3, "an app that isn't there"),
            (windows + 1, 120, "a window without a width"),
            (windows + 3, 241, "a window beyond the edge"),
        ];
        for (at, value, why) in broken {
            let mut bytes = bytes();
            bytes[at] = value;
            assert_eq!(read(&bytes), Err(Error::NotADesk), "{why}");
        }
    }

    #[test]
    fn a_desk_from_a_later_version_says_so() {
        let (mut version, mut app) = (bytes(), bytes());
        version[0] = VERSION + 1;
        app[2 + 2 * 9 + 1] = 255;
        assert_eq!(read(&version), Err(Error::DeskTooNew));
        assert_eq!(read(&app), Err(Error::DeskTooNew));
    }

    #[test]
    fn whatever_the_bytes_are_reading_them_ends_with_a_desk_or_an_error() {
        let start = bytes();
        for at in 0..start.len() {
            for value in 0..=255 {
                let mut bytes = start.clone();
                bytes[at] = value;
                if let Ok(desk) = read(&bytes) {
                    assert_eq!(Desk::read(&desk.link().unwrap()).as_ref(), Ok(&desk));
                }
            }
        }
    }

    #[test]
    fn a_desk_that_is_too_large_has_no_link() {
        let many = |count: usize, id: &dyn Fn(usize) -> String| Desk {
            windows: (0..count).map(|i| window(&id(i), 0, Rect::new(0., 0., 1., 1.))).collect(),
            ..desk()
        };
        assert!(many(MOST_WINDOWS, &|_| "a".into()).link().is_ok());
        assert_eq!(many(MOST_WINDOWS + 1, &|_| "a".into()).link(), Err(Error::DeskTooLarge));
        assert!(many(MOST_APPS, &|i| format!("a{i}")).link().is_ok());
        assert_eq!(many(MOST_APPS + 1, &|i| format!("a{i}")).link(), Err(Error::DeskTooLarge));
        assert_eq!(many(MOST_APPS, &|i| format!("{i:0155}")).link(), Err(Error::DeskTooLarge));
    }

    #[test]
    fn every_known_app_can_be_named() {
        let ids: Vec<&str> = known_apps().map(|(id, _)| id).collect();
        assert_eq!(ids.len(), KNOWN_APPS.lines().count());
        assert!(ids.len() <= 255, "a number is one byte");
        for (i, id) in ids.iter().enumerate() {
            assert!(is_app_id(id) && !ids[..i].contains(id), "{id}");
        }
    }

    #[test]
    fn an_app_without_a_known_name_goes_by_the_end_of_its_id() {
        assert_eq!(app_name("com.tinyspeck.slackmacgap"), "Slack");
        assert_eq!(app_name("com.example.Tool"), "Tool");
        assert_eq!(app_name("com.example."), "example");
    }

    #[test]
    fn a_path_is_no_app_id() {
        for path in ["C:\\Users\\aiden\\app.exe", "/Applications/a.app", "", "..", "a b", "앱"] {
            assert!(!is_app_id(path), "{path}");
        }
    }

    /// Links that people may have sent to each other long ago.
    #[test]
    fn links_of_every_version_still_open() {
        for line in include_str!("../tests/desk_links.txt").lines().filter(|line| !line.starts_with('#')) {
            let (link, expected) = line.split_once(" -> ").expect("a link and what it says");
            let desk = Desk::read(link).unwrap();
            let displays = desk.displays.iter().map(|DeskDisplay { laptop, frame: f }| {
                format!("{} {} {} {} {}", if *laptop { "laptop" } else { "monitor" }, f.x, f.y, f.w, f.h)
            });
            let windows = desk.windows.iter().map(|w| {
                let edges = [w.rect.x, w.rect.y, w.rect.x + w.rect.w, w.rect.y + w.rect.h];
                let [left, top, right, bottom] = edges.map(|v| (v * SHARES).round());
                format!("{} {} {left} {top} {right} {bottom}", w.display, w.bundle_id)
            });
            assert_eq!(displays.chain(windows).collect::<Vec<_>>().join(", "), expected);
        }
    }
}
