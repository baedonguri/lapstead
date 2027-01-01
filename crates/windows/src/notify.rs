//! Windows notifications, one at a time for each topic: a new one replaces the one before.

use crate::com::Apartment;
use crate::{registry, this_app};
use lapstead_core::{Notice, Notices, Topic};
use std::sync::{Mutex, OnceLock};
use windows::core::{IInspectable, Interface, Result, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    NotificationSetting, ToastActivatedEventArgs, ToastNotification, ToastNotificationManager, ToastNotifier,
};

/// All notifications of this app are in one group.
const GROUP: &str = "lapstead";
/// Next to the program, see `tauri.windows.conf.json`.
const ICON: &str = "icon.png";

type OnPress = Box<dyn Fn(Option<String>) + Send + Sync>;
static PRESSED: OnceLock<OnPress> = OnceLock::new();
/// Windows only reports a press while the app keeps the notification. The first is about windows.
static SHOWN: Mutex<[Option<ToastNotification>; 2]> = Mutex::new([None, None]);

/// Reports the id of a pressed button, or `None` for a click on the notification itself. Only the first call counts.
pub fn on_press(press: impl Fn(Option<String>) + Send + Sync + 'static) {
    let _ = PRESSED.set(Box::new(press));
}

/// Shows a notification, unless the person turned those of this app off.
pub fn show(notice: &Notice) {
    let _apartment = Apartment::enter();
    let _ = try_to_show(notice);
}

fn try_to_show(notice: &Notice) -> Result<()> {
    let content = XmlDocument::new()?;
    content.LoadXml(&HSTRING::from(xml(notice)))?;
    let toast = ToastNotification::CreateToastNotification(&content)?;
    toast.SetTag(&tag(notice.topic))?;
    toast.SetGroup(&HSTRING::from(GROUP))?;
    toast.Activated(&TypedEventHandler::new(|_, press: windows::core::Ref<IInspectable>| {
        let id = press.ok()?.cast::<ToastActivatedEventArgs>()?.Arguments()?.to_string();
        if let Some(pressed) = PRESSED.get() {
            pressed((!id.is_empty()).then_some(id));
        }
        Ok(())
    }))?;
    notifier()?.Show(&toast)?;
    SHOWN.lock().unwrap()[notice.topic as usize] = Some(toast);
    Ok(())
}

/// Whether Windows shows the notifications of this app.
pub fn state() -> Notices {
    let _apartment = Apartment::enter();
    // Windows knows no setting for an app that has not shown any yet, and then they are allowed.
    let setting = notifier().and_then(|notifier| notifier.Setting()).unwrap_or(NotificationSetting::Enabled);
    if setting == NotificationSetting::Enabled {
        Notices::Allowed
    } else {
        Notices::Denied
    }
}

/// Takes back a notification about windows that no longer fits.
pub fn clear() {
    if SHOWN.lock().unwrap()[Topic::Windows as usize].take().is_none() {
        return;
    }
    let _apartment = Apartment::enter();
    let remove = || {
        let history = ToastNotificationManager::History()?;
        history.RemoveGroupedTagWithId(&tag(Topic::Windows), &HSTRING::from(GROUP), &app_id())
    };
    let _ = remove();
}

/// Windows takes notifications only from apps it knows, so this one introduces itself first.
fn notifier() -> Result<ToastNotifier> {
    let id = app_id();
    let key = format!(r"Software\Classes\AppUserModelId\{id}");
    registry::set_text(&key, "DisplayName", &this_app::name())?;
    let icon = this_app::path().with_file_name(ICON);
    if icon.is_file() {
        registry::set_text(&key, "IconUri", &icon.to_string_lossy())?;
    }
    ToastNotificationManager::CreateToastNotifierWithId(&id)
}

fn app_id() -> HSTRING {
    HSTRING::from(format!("baedonguri.{}", this_app::name().replace(' ', ".")))
}

fn tag(topic: Topic) -> HSTRING {
    HSTRING::from(match topic {
        Topic::Windows => "windows",
        Topic::Update => "update",
    })
}

fn xml(notice: &Notice) -> String {
    let button = |(id, label): &(String, String)| {
        format!(r#"<action content="{}" arguments="{}"/>"#, escaped(label), escaped(id))
    };
    format!(
        r#"<toast><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><actions>{}</actions></toast>"#,
        escaped(&notice.title),
        escaped(&notice.body),
        notice.buttons.iter().map(button).collect::<String>()
    )
}

/// Names of workspaces are up to the person.
fn escaped(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => safe.push_str("&amp;"),
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            '"' => safe.push_str("&quot;"),
            // Not allowed in XML, in no form.
            letter if letter.is_control() => safe.push(' '),
            letter => safe.push(letter),
        }
    }
    safe
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_can_hold_any_letter() {
        let notice = Notice {
            title: "A & <B>".into(),
            body: "line\nbreak".into(),
            buttons: vec![("restore \"1\"".into(), "Undo".into())],
            ..Notice::default()
        };
        let xml = xml(&notice);
        assert!(xml.contains("<text>A &amp; &lt;B&gt;</text><text>line break</text>"));
        assert!(xml.contains(r#"<action content="Undo" arguments="restore &quot;1&quot;"/>"#));
    }
}
