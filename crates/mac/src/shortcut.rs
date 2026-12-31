//! Keys that reach this app whichever one is in front. macOS reports only these, so it needs no permission
//! to watch the keyboard.

use dispatch2::run_on_main;
use global_hotkey::hotkey::{HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use lapstead_core::{Action, Error, Shortcut, Shortcuts};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

thread_local! {
    /// What this app listens for. macOS wants shortcuts given back on the thread that registered them, so only the
    /// main thread has any.
    static REGISTERED: RefCell<Option<Registered>> = const { RefCell::new(None) };
}

/// Shortcuts that belong to this app until this is dropped.
struct Registered {
    manager: GlobalHotKeyManager,
    /// By the number macOS reports for the keys.
    actions: HashMap<u32, Action>,
}

/// Calls back on the main thread when a registered shortcut goes down, once however long it is held, and with
/// `false` when it is up again. Only the first call counts.
pub fn on_change(changed: impl Fn(Action, bool) + Send + Sync + 'static) {
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        let action = REGISTERED.with_borrow(|registered| registered.as_ref()?.actions.get(&event.id).copied());
        if let Some(action) = action {
            changed(action, event.state == HotKeyState::Pressed);
        }
    }));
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
        self.actions.insert(keys.id(), action);
        Ok(())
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
