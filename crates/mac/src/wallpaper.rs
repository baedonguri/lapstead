//! The picture on the desktop of each display.

use crate::{pictures, screens};
use dispatch2::run_on_main;
use lapstead_core::{Error, Rect, Wallpaper};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSColor, NSColorSpace, NSImageScaling, NSWorkspace, NSWorkspaceDesktopImageAllowClippingKey,
    NSWorkspaceDesktopImageFillColorKey, NSWorkspaceDesktopImageOptionKey, NSWorkspaceDesktopImageScalingKey,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use std::path::Path;

/// What macOS answers for a wallpaper that is no picture file, such as a moving one.
const NO_FILE: &str = "/System/Library/CoreServices/DefaultDesktop.heic";

type Options = NSDictionary<NSWorkspaceDesktopImageOptionKey, AnyObject>;

/// The picture on the desktop in view of a display. `None` for anything that can't be put back: a moving wallpaper, a
/// folder of changing pictures, or one that macOS doesn't fully describe.
pub fn read(display: &Rect) -> Option<Wallpaper> {
    let display = *display;
    let (file, style) = run_on_main(move |mtm| {
        let screen = screens::at(mtm, &display)?;
        let workspace = NSWorkspace::sharedWorkspace();
        let file = workspace.desktopImageURLForScreen(&screen)?.path()?.to_string();
        Some((file, Style::read(&*workspace.desktopImageOptionsForScreen(&screen)?)))
    })?;
    let is_picture = file != NO_FILE && Path::new(&file).is_file();
    is_picture.then(|| Wallpaper { file: pictures::one_spelling(file), style: Some(style.to_words()) })
}

/// Puts a picture on the desktop in view of a display. macOS keeps the file by its path.
pub fn set(display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error> {
    // macOS takes a missing file without a word and shows its own picture then.
    if !Path::new(&wallpaper.file).is_file() {
        return Err(Error::WallpaperRefused);
    }
    let style = wallpaper.style.as_deref().map_or(Style::FILLING, Style::from_words);
    let (display, file) = (*display, wallpaper.file.clone());
    run_on_main(move |mtm| {
        let screen = screens::at(mtm, &display).ok_or(Error::NoDisplay)?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(&file));
        // SAFETY: `options` has the types that the names ask for.
        unsafe {
            NSWorkspace::sharedWorkspace().setDesktopImageURL_forScreen_options_error(&url, &screen, &style.options())
        }
        .map_err(|_| Error::WallpaperRefused)
    })
}

/// How a picture covers a display. Whatever macOS left out stays out when it is put back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    scaling: Option<usize>,
    clips: Option<bool>,
    /// Around a picture that doesn't cover everything: red, green, blue and alpha.
    color: Option<[f64; 4]>,
}

impl Style {
    const FILLING: Self =
        Self { scaling: Some(NSImageScaling::ScaleProportionallyUpOrDown.0), clips: Some(true), color: None };

    fn read(options: &Options) -> Self {
        // SAFETY: these names are constants of the framework.
        let [scaling, clips, color] = unsafe { names() }.map(|name| options.objectForKey(name));
        let number = |value: Option<Retained<AnyObject>>| value?.downcast::<NSNumber>().ok();
        let color = color.and_then(|color| color.downcast::<NSColor>().ok());
        let color = color.and_then(|color| color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()));
        Self {
            scaling: number(scaling).map(|n| n.as_usize()),
            clips: number(clips).map(|n| n.as_bool()),
            color: color.map(|c| [c.redComponent(), c.greenComponent(), c.blueComponent(), c.alphaComponent()]),
        }
    }

    fn options(&self) -> Retained<Options> {
        // SAFETY: these names are constants of the framework.
        let [scaling, clips, color] = unsafe { names() };
        let color_of = |[r, g, b, a]: [f64; 4]| NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, a);
        let given: Vec<(&NSString, Retained<AnyObject>)> = [
            self.scaling.map(|n| (scaling, NSNumber::new_usize(n).into())),
            self.clips.map(|on| (clips, NSNumber::new_bool(on).into())),
            self.color.map(|parts| (color, color_of(parts).into())),
        ]
        .into_iter()
        .flatten()
        .collect();
        let (names, values): (Vec<_>, Vec<_>) = given.into_iter().unzip();
        NSDictionary::from_retained_objects(&names, &values)
    }

    /// Such as `scaling=3 clips=1 color=0,0,0,1`.
    fn to_words(self) -> String {
        let color = |parts: [f64; 4]| format!("color={}", parts.map(|part| part.to_string()).join(","));
        let words = [
            self.scaling.map(|n| format!("scaling={n}")),
            self.clips.map(|on| format!("clips={}", u8::from(on))),
            self.color.map(color),
        ];
        words.into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    fn from_words(words: &str) -> Self {
        let word = |name| words.split(' ').filter_map(|word| word.split_once('=')).find(|(key, _)| *key == name);
        let color = |parts: &str| {
            let parts: Vec<f64> = parts.split(',').filter_map(|part| part.parse().ok()).collect();
            parts.try_into().ok()
        };
        Self {
            scaling: word("scaling").and_then(|(_, n)| n.parse().ok()),
            clips: word("clips").map(|(_, on)| on == "1"),
            color: word("color").and_then(|(_, parts)| color(parts)),
        }
    }
}

/// # Safety
/// Only reads constants of the framework, which are there as long as the app runs.
unsafe fn names() -> [&'static NSString; 3] {
    // SAFETY: see above.
    unsafe {
        [
            NSWorkspaceDesktopImageScalingKey,
            NSWorkspaceDesktopImageAllowClippingKey,
            NSWorkspaceDesktopImageFillColorKey,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_comes_back_as_it_was() {
        let centered = Style { scaling: Some(2), clips: Some(false), color: Some([0.5, 0.25, 1., 1.]) };
        let left_out = Style { scaling: None, clips: None, color: None };
        for style in [Style::FILLING, centered, left_out] {
            assert_eq!(Style::from_words(&style.to_words()), style);
            assert_eq!(Style::read(&style.options()).to_words(), style.to_words());
        }
    }
}
