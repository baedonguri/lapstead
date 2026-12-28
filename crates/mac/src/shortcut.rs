//! Keys that reach this app whichever one is in front. macOS reports only these, so it needs no permission
//! to watch the keyboard.

use dispatch2::run_on_main;
use global_hotkey::hotkey::{HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use lapstead_core::{Error, Shortcut};

/// Calls back on the main thread when a registered shortcut goes down, once however long it is held.
/// Only the first call counts.
pub fn on_press(pressed: impl Fn() + Send + Sync + 'static) {
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            pressed();
        }
    }));
}

/// A shortcut that belongs to this app until this is dropped.
pub struct Registered(Option<GlobalHotKeyManager>);

impl Registered {
    /// Fails when another app has the shortcut.
    pub fn new(shortcut: &Shortcut) -> Result<Self, Error> {
        let keys = keys(shortcut)?;
        let register = move |_| {
            let manager = GlobalHotKeyManager::new()?;
            manager.register(keys)?;
            Ok(Self(Some(manager)))
        };
        run_on_main(register).map_err(|_: global_hotkey::Error| Error::ShortcutRefused)
    }
}

/// macOS wants a shortcut given back on the thread that registered it.
impl Drop for Registered {
    fn drop(&mut self) {
        let manager = self.0.take();
        run_on_main(move |_| drop(manager));
    }
}

fn keys(shortcut: &Shortcut) -> Result<HotKey, Error> {
    // For these the crate would watch every key instead. Only a settings file edited by hand can name one.
    if shortcut.key.starts_with("Media") {
        return Err(Error::ShortcutRefused);
    }
    let key = shortcut.key.parse().map_err(|_| Error::ShortcutRefused)?;
    let mut held = Modifiers::empty();
    held.set(Modifiers::CONTROL, shortcut.ctrl);
    held.set(Modifiers::ALT, shortcut.alt);
    held.set(Modifiers::SHIFT, shortcut.shift);
    held.set(Modifiers::META, shortcut.meta);
    Ok(HotKey::new(Some(held), key))
}
