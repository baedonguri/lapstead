//! Hears what Windows reports by itself: displays, sleep, the lock screen, and windows that open or come to the front.
//!
//! Windows sends these to windows, so there is one that nobody sees, on a thread of its own.

use crate::com::Apartment;
use crate::window::{Desktops, Handle};
use crate::{apps, this_app};
use lapstead_core::{Power, Signal};
use std::cell::{Cell, OnceCell};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    RegisterPowerSettingNotification, RegisterSuspendResumeNotification, POWERBROADCAST_SETTING,
};
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("LapsteadListener");
/// The values of `GUID_CONSOLE_DISPLAY_STATE`. The third one is for a dimmed display, which is still on.
const DISPLAYS_OFF: u8 = 0;
const DISPLAYS_ON: u8 = 1;

struct Listener {
    tell: Box<dyn Fn(Signal)>,
    desktops: Desktops,
    /// The number of the message about windows that open or come to the front.
    shell: u32,
    /// The number of the message from a second start.
    again: u32,
    /// Windows says how it is right after being asked to report changes, which is no change.
    displays: Cell<Option<u8>>,
}

thread_local! {
    static LISTENER: OnceCell<Listener> = const { OnceCell::new() };
}

/// Calls back on a thread of its own, for as long as the app runs.
pub fn start(tell: impl Fn(Signal) + Send + 'static) {
    let listen = move || {
        let _apartment = Apartment::enter();
        let listener = Listener {
            tell: Box::new(tell),
            desktops: Desktops::new(),
            shell: number_of(w!("SHELLHOOK")),
            again: again(),
            displays: Cell::new(None),
        };
        LISTENER.with(|cell| cell.set(listener).ok());
        if make_window().is_ok() {
            pass_on_messages();
        }
    };
    // Without it the app still does what it is asked to.
    let _ = std::thread::Builder::new().name("listener".into()).spawn(listen);
}

/// Hands the messages for this thread to its windows, until the thread is told to quit.
fn pass_on_messages() {
    let mut message = MSG::default();
    // SAFETY: `message` outlives the calls. An error counts as the end, too.
    unsafe {
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
}

fn number_of(name: PCWSTR) -> u32 {
    // SAFETY: takes a constant text.
    unsafe { RegisterWindowMessageW(name) }
}

fn again() -> u32 {
    number_of(w!("LapsteadStartedAgain"))
}

/// Tells the copy of this app that runs already that the person started it again.
pub fn tell_running_app() {
    // SAFETY: the texts outlive the call, and `pid` does too. The message has no arguments.
    unsafe {
        let Ok(window) = FindWindowW(CLASS, &HSTRING::from(this_app::name())) else { return };
        // Only the app a person just started may come to the front, so it hands that on.
        let _ = AllowSetForegroundWindow(Handle::new(window).pid());
        let _ = PostMessageW(Some(window), again(), WPARAM(0), LPARAM(0));
    }
}

/// An ordinary window that is never shown. Windows does not send these reports to one made only for messages.
fn make_window() -> Result<()> {
    // SAFETY: the class and all texts outlive the calls, and `received` is there as long as the program.
    unsafe {
        let program = GetModuleHandleW(None)?.into();
        let class =
            WNDCLASSW { lpfnWndProc: Some(received), hInstance: program, lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&class);
        let name = HSTRING::from(this_app::name());
        let window = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASS,
            &name,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(program),
            None,
        )?;
        // Each one only costs its own reports when it fails. They end with the app.
        let receiver = HANDLE(window.0);
        let _ = RegisterShellHookWindow(window);
        let _ = RegisterSuspendResumeNotification(receiver, DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = RegisterPowerSettingNotification(receiver, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
    }
    Ok(())
}

unsafe extern "system" fn received(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // The window gets its first messages while it is being made. They mean nothing here.
    LISTENER.with(|cell| {
        if let Some(listener) = cell.get() {
            if let Some(signal) = listener.signal(message, w, l) {
                (listener.tell)(signal);
            }
        }
    });
    // SAFETY: hands on what Windows gave.
    unsafe { DefWindowProcW(window, message, w, l) }
}

impl Listener {
    fn signal(&self, message: u32, w: WPARAM, l: LPARAM) -> Option<Signal> {
        match message {
            WM_DISPLAYCHANGE => Some(Signal::DisplaysChanged),
            // The taskbar moved or changed its size.
            WM_SETTINGCHANGE if w.0 == SPI_SETWORKAREA.0 as usize => Some(Signal::DisplaysChanged),
            WM_POWERBROADCAST => match w.0 as u32 {
                PBT_APMSUSPEND => Some(Signal::Power(Power::Sleeping)),
                PBT_APMRESUMEAUTOMATIC => Some(Signal::Power(Power::Woke)),
                PBT_POWERSETTINGCHANGE => {
                    // SAFETY: with this message Windows passes a valid setting, or nothing.
                    let setting = unsafe { (l.0 as *const POWERBROADCAST_SETTING).as_ref() }?;
                    self.displays_changed_to(setting.Data[0]).map(Signal::Power)
                }
                _ => None,
            },
            WM_WTSSESSION_CHANGE => match w.0 as u32 {
                WTS_SESSION_LOCK => Some(Signal::Power(Power::Locked)),
                WTS_SESSION_UNLOCK => Some(Signal::Power(Power::Unlocked)),
                _ => None,
            },
            _ if message == self.shell && w.0 as u32 == HSHELL_WINDOWCREATED => {
                let window = Handle::new(HWND(l.0 as *mut _));
                apps::is_first_window(window, &self.desktops).map(Signal::AppStarted)
            }
            // Another virtual desktop or a window that was minimized comes with a window in front, too.
            // The bit is for one that fills the screen.
            _ if message == self.shell && w.0 as u32 & !HSHELL_HIGHBIT == HSHELL_WINDOWACTIVATED => {
                Some(Signal::WindowsShown)
            }
            _ if message == self.again => Some(Signal::StartedAgain),
            _ => None,
        }
    }

    fn displays_changed_to(&self, state: u8) -> Option<Power> {
        let before = self.displays.replace(Some(state));
        match state {
            DISPLAYS_OFF => Some(Power::Sleeping),
            DISPLAYS_ON if before == Some(DISPLAYS_OFF) => Some(Power::Woke),
            _ => None,
        }
    }
}
