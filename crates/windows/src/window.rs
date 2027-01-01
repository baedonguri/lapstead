//! A thin, safe wrapper around the windows of other apps.

use crate::screens;
use lapstead_core::Rect;
use std::ffi::c_void;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::Win32::UI::WindowsAndMessaging::*;

/// How long an app may take to answer before its windows are left alone, in milliseconds.
const PATIENCE: u32 = 1000;
/// How far a frame may be from the whole usable area to count as filling it. Saved positions are rounded shares.
const FILLS: f64 = 2.;
/// Windows of the system itself that look like those of an app: the wallpaper and what lies on it.
const SYSTEM_WINDOWS: [&str; 2] = ["Progman", "WorkerW"];

/// A window as Windows names it. It may be closed at any time, and then every question has an empty answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(HWND);

/// Knows on which of its virtual desktops Windows shows a window.
pub struct Desktops(Option<IVirtualDesktopManager>);

impl Desktops {
    /// The thread has to be in an [`Apartment`](crate::com::Apartment) for as long as this is used.
    pub fn new() -> Self {
        // SAFETY: asks for the interface that belongs to this class.
        Self(unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) }.ok())
    }

    /// The windows of other apps that a person would say are open, wherever they are: also minimized ones, and
    /// those on another virtual desktop.
    pub fn windows(&self) -> Vec<Handle> {
        let me = std::process::id();
        all().into_iter().filter(|w| w.belongs_to_an_app() && w.pid() != me && !self.is_ghost(*w)).collect()
    }

    /// Apps from the Store leave windows behind that nobody can see, on the desktop in view. On another desktop
    /// a window is hidden in the same way, but is really there.
    fn is_ghost(&self, window: Handle) -> bool {
        // SAFETY: a window that is gone is an error here.
        let in_view = |all: &IVirtualDesktopManager| unsafe { all.IsWindowOnCurrentVirtualDesktop(window.0) };
        window.is_cloaked() && self.0.as_ref().and_then(|all| in_view(all).ok()).is_none_or(BOOL::as_bool)
    }
}

fn all() -> Vec<Handle> {
    unsafe extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the pointer given to `EnumWindows` below, which calls this only while it runs.
        unsafe { &mut *(list.0 as *mut Vec<Handle>) }.push(Handle(window));
        true.into()
    }
    let mut list: Vec<Handle> = vec![];
    // SAFETY: `add` gets the pointer to a list of the type it expects, which outlives the call.
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut list as isize)) };
    list
}

impl Handle {
    /// The one the person works in.
    pub fn in_front() -> Option<Self> {
        // SAFETY: takes nothing.
        let window = unsafe { GetForegroundWindow() };
        (!window.is_invalid()).then_some(Self(window))
    }

    pub fn new(window: HWND) -> Self {
        Self(window)
    }

    pub fn raw(self) -> HWND {
        self.0
    }

    /// Windows uses it again for another window some time after this one was closed.
    pub fn number(self) -> usize {
        self.0 .0 as usize
    }

    pub fn exists(self) -> bool {
        // SAFETY: made for windows that may be gone. All other functions here answer with an error for those.
        unsafe { IsWindow(Some(self.0)) }.as_bool()
    }

    pub fn pid(self) -> u32 {
        let mut pid = 0;
        // SAFETY: `pid` outlives the call.
        unsafe { GetWindowThreadProcessId(self.0, Some(&mut pid)) };
        pid
    }

    /// Reads what Windows remembers and does not ask the app, so a hung one can't hold it up.
    pub fn title(self) -> String {
        let mut text = [0; 1024];
        // SAFETY: takes the room for the text together with its length.
        let length = unsafe { GetWindowTextW(self.0, &mut text) };
        String::from_utf16_lossy(&text[..length as usize])
    }

    pub fn class(self) -> String {
        let mut text = [0; 257]; // Longer names are not allowed.
                                 // SAFETY: as in `title`.
        let length = unsafe { GetClassNameW(self.0, &mut text) };
        String::from_utf16_lossy(&text[..length as usize])
    }

    /// Whether Windows shows it in the taskbar, which leaves out dialogs, menus and floating tools.
    pub fn belongs_to_an_app(self) -> bool {
        // SAFETY: both only read.
        let (is_visible, owner) = unsafe { (IsWindowVisible(self.0).as_bool(), GetWindow(self.0, GW_OWNER)) };
        let style = self.extended_style();
        is_visible
            && (style.contains(WS_EX_APPWINDOW)
                || (owner.is_err() && !style.contains(WS_EX_TOOLWINDOW) && !style.contains(WS_EX_NOACTIVATE)))
            && !self.title().is_empty()
            && !SYSTEM_WINDOWS.contains(&self.class().as_str())
    }

    /// Whether someone can see it, or could if no other window was in front. One that fills the screen for a game
    /// or a film is left alone.
    pub fn is_on_screen(self) -> bool {
        !self.is_minimized() && !self.is_cloaked() && !self.is_full_screen()
    }

    fn is_minimized(self) -> bool {
        // SAFETY: only reads.
        unsafe { IsIconic(self.0) }.as_bool()
    }

    fn is_maximized(self) -> bool {
        // SAFETY: only reads.
        unsafe { IsZoomed(self.0) }.as_bool()
    }

    fn is_cloaked(self) -> bool {
        self.attribute::<u32>(DWMWA_CLOAKED).is_some_and(|why| why != 0)
    }

    fn is_full_screen(self) -> bool {
        !self.style().contains(WS_CAPTION)
            && self.outer().is_some_and(|frame| {
                let display = screens::around(&frame).frame;
                frame.overlap(&display) >= display.w * display.h
            })
    }

    fn style(self) -> WINDOW_STYLE {
        // SAFETY: only reads.
        WINDOW_STYLE(unsafe { GetWindowLongW(self.0, GWL_STYLE) } as u32)
    }

    fn extended_style(self) -> WINDOW_EX_STYLE {
        // SAFETY: only reads.
        WINDOW_EX_STYLE(unsafe { GetWindowLongW(self.0, GWL_EXSTYLE) } as u32)
    }

    /// What a person sees of the window. A maximized one is a little larger than its display to hide its edges, so
    /// it counts as exactly what it fills.
    pub fn frame(self) -> Option<Rect> {
        if self.is_maximized() {
            return Some(screens::around(&self.outer()?).work);
        }
        self.attribute::<RECT>(DWMWA_EXTENDED_FRAME_BOUNDS).map(screens::rect).or_else(|| self.outer())
    }

    /// With the edges around it that can be grabbed but not seen.
    fn outer(self) -> Option<Rect> {
        let mut frame = RECT::default();
        // SAFETY: `frame` outlives the call.
        unsafe { GetWindowRect(self.0, &mut frame) }.ok()?;
        Some(screens::rect(frame))
    }

    /// Moves and resizes it, and answers with where it ended up. `None` when it can't be moved: its app hangs, or
    /// runs as administrator.
    ///
    /// Windows has no maximized frame to save, only the state. So a frame that fills the usable area of a display
    /// means maximized, and the window is maximized there.
    pub fn set_frame(self, to: &Rect) -> Option<Rect> {
        if !self.answers() {
            return None;
        }
        let fills = to.near(&screens::around(to).work, FILLS);
        if self.is_maximized() {
            if fills && self.frame()?.near(to, FILLS) {
                return self.frame();
            }
            // Gives the window back its own size, without bringing it to the front.
            // SAFETY: only changes how the window is shown.
            let _ = unsafe { ShowWindow(self.0, SW_SHOWNOACTIVATE) };
        }
        self.place(to)?;
        // An app may take another size on a display with another scaling, and its edges change with it.
        if !self.frame()?.near(to, 0.5) {
            self.place(to)?;
        }
        if fills && self.style().contains(WS_MAXIMIZEBOX) {
            // SAFETY: only changes how the window is shown.
            let _ = unsafe { ShowWindow(self.0, SW_MAXIMIZE) };
        }
        self.frame()
    }

    /// Puts it in front of the others, while the person goes on in the window they are in.
    pub fn raise(self) {
        let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER | SWP_NOACTIVATE;
        // SAFETY: takes no pointers.
        let _ = unsafe { SetWindowPos(self.0, Some(HWND_TOP), 0, 0, 0, 0, how) };
    }

    /// Lets the person go on in this one. Windows allows that only right after they did something in this app, such
    /// as pressing its shortcut, and otherwise lets the button in the taskbar blink.
    pub fn activate(self) {
        // SAFETY: takes no pointers.
        let _ = unsafe { SetForegroundWindow(self.0) };
    }

    fn place(self, to: &Rect) -> Option<()> {
        let (seen, outer) = (self.frame()?, self.outer()?);
        let (x, y) = (to.x + outer.x - seen.x, to.y + outer.y - seen.y);
        let (w, h) = (to.w + outer.w - seen.w, to.h + outer.h - seen.h);
        let mut how = SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE;
        if !self.style().contains(WS_THICKFRAME) {
            how |= SWP_NOSIZE; // Its app did not expect that it can get another size.
        }
        // SAFETY: takes no pointers.
        unsafe {
            SetWindowPos(self.0, None, x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32, how)
        }
        .ok()
    }

    /// Moving a window waits for its app, and that without end if it hangs. So it is asked for a sign of life first.
    pub fn answers(self) -> bool {
        let how = SMTO_ABORTIFHUNG | SMTO_BLOCK;
        // SAFETY: this message does nothing and has no arguments.
        unsafe { SendMessageTimeoutW(self.0, WM_NULL, WPARAM(0), LPARAM(0), how, PATIENCE, None) }.0 != 0
    }

    /// `T` has to be the type that Windows has for this attribute.
    fn attribute<T: Default>(self, which: DWMWINDOWATTRIBUTE) -> Option<T> {
        let mut value = T::default();
        let room: *mut c_void = (&raw mut value).cast();
        // SAFETY: `value` outlives the call, which gets its size and fails if that does not fit.
        unsafe { DwmGetWindowAttribute(self.0, which, room, size_of::<T>() as u32) }.ok()?;
        Some(value)
    }
}
