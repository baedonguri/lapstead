//! Keys that reach this app whichever one is in front. macOS reports only these, so it needs no permission
//! to watch the keyboard.

use crate::after;
use dispatch2::run_on_main;
use global_hotkey::hotkey::{HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use lapstead_core::{Action, Error, Shortcut, Shortcuts};
use objc2_app_kit::{NSEvent, NSEventModifierFlags};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// How often to look whether modifier keys are still down, in seconds. Nobody notices a wait this short.
const LOOK: f64 = 0.02;

thread_local! {
    /// What this app listens for. macOS wants shortcuts given back on the thread that registered them, so only the
    /// main thread has any.
    static REGISTERED: RefCell<Option<Registered>> = const { RefCell::new(None) };
    /// Somebody holds modifier keys, and [`wait_until_up`] looks for the end of it.
    static WAITS: Cell<bool> = const { Cell::new(false) };
}

/// Shortcuts that belong to this app until this is dropped.
struct Registered {
    manager: GlobalHotKeyManager,
    /// By the number macOS reports for the keys, each with its modifier keys.
    actions: HashMap<u32, (Action, NSEventModifierFlags)>,
}

/// Calls back on the main thread when a registered shortcut goes down, once however long it is held, and with
/// `false` when it is up again, see [`Signal::ShortcutReleased`](lapstead_core::Signal::ShortcutReleased). Only the
/// first call counts.
pub fn on_change(changed: impl Fn(Action, bool) + Send + Sync + 'static) {
    let changed = Arc::new(changed);
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        let registered = REGISTERED.with_borrow(|registered| registered.as_ref()?.actions.get(&event.id).copied());
        let Some((action, held)) = registered else { return };
        let is_down = event.state == HotKeyState::Pressed;
        if action != Action::Switch {
            changed(action, is_down);
        } else if is_down {
            changed(action, true);
            if !WAITS.replace(true) {
                let changed = changed.clone();
                wait_until_up(held, move || changed(action, false));
            }
        }
    }));
}

/// Calls back on the main thread once one of these modifier keys is up. macOS reports that only to apps that may watch
/// the keyboard, but it answers which keys are down to any.
fn wait_until_up(held: NSEventModifierFlags, up: impl FnOnce() + Send + 'static) {
    after(LOOK, move || {
        if NSEvent::modifierFlags_class().contains(held) {
            wait_until_up(held, up);
        } else {
            WAITS.set(false);
            up();
        }
    });
}

/// Listens for these instead of those before. Answers with the ones that another app has.
pub fn listen_for(shortcuts: &Shortcuts) -> BTreeSet<Action> {
    let shortcuts = shortcuts.clone();
    run_on_main(move |_| {
        // Given back first, or the same keys would count as taken.
        REGISTERED.take();
        if shortcuts.is_empty() {
            return BTreeSet::new();
        }
        let Ok(manager) = GlobalHotKeyManager::new() else { return shortcuts.into_keys().collect() };
        let mut registered = Registered { manager, actions: HashMap::new() };
        let mut refused = BTreeSet::new();
        for (action, shortcut) in shortcuts {
            if registered.add(action, &shortcut).is_err() {
                refused.insert(action);
            }
        }
        REGISTERED.set(Some(registered));
        refused
    })
}

impl Registered {
    fn add(&mut self, action: Action, shortcut: &Shortcut) -> Result<(), Error> {
        let keys = keys(shortcut)?;
        self.manager.register(keys).map_err(|_| Error::ShortcutRefused)?;
        self.actions.insert(keys.id(), (action, flags(shortcut)));
        Ok(())
    }
}

fn flags(shortcut: &Shortcut) -> NSEventModifierFlags {
    let mut held = NSEventModifierFlags::empty();
    held.set(NSEventModifierFlags::Control, shortcut.ctrl);
    held.set(NSEventModifierFlags::Option, shortcut.alt);
    held.set(NSEventModifierFlags::Shift, shortcut.shift);
    held.set(NSEventModifierFlags::Command, shortcut.meta);
    held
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
