//! macOS notifications, one at a time: a new one replaces the one before.

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass};
use objc2_foundation::{NSArray, NSBundle, NSError, NSSet, NSString};
use objc2_user_notifications::*;

/// Identifies both the notification and its set of buttons.
const ID: &str = "arrival";

pub struct Notice {
    pub title: String,
    pub body: String,
    /// Id and label. A press reports the id.
    pub buttons: Vec<(String, String)>,
}

type OnPress = Box<dyn Fn(Option<String>) + Send + Sync>;

define_class!(
    // SAFETY: NSObject has no requirements for subclasses, and this one does not implement Drop.
    #[unsafe(super(NSObject))]
    #[name = "LapsteadNotificationDelegate"]
    #[ivars = OnPress]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            // Without this macOS shows nothing while Lapstead is the active app.
            done.call((UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            let id = response.actionIdentifier();
            // SAFETY: a constant string of the framework.
            let clicked = &*id == unsafe { UNNotificationDefaultActionIdentifier };
            (self.ivars())(if clicked { None } else { Some(id.to_string()) });
            done.call(());
        }
    }
);

/// `None` when run outside an app bundle, where asking for the center ends the process.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

/// Reports the id of a pressed button, or `None` for a click on the notification itself.
/// Call it once, while the app starts, or macOS drops the press that started it.
pub fn on_press(press: impl Fn(Option<String>) + Send + Sync + 'static) {
    let Some(center) = center() else { return };
    let delegate = Delegate::alloc().set_ivars(Box::new(press) as OnPress);
    // SAFETY: the plain `init` of NSObject, on an object that was just allocated.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // The center holds it weakly, and it has to last as long as the app.
    std::mem::forget(delegate);
}

/// Shows a notification. macOS asks for permission the first time; after a no, nothing is shown.
pub fn show(notice: &Notice) {
    let Some(center) = center() else { return };
    let id = NSString::from_str(ID);
    let buttons: Vec<_> = notice
        .buttons
        .iter()
        .map(|(id, label)| {
            UNNotificationAction::actionWithIdentifier_title_options(
                &NSString::from_str(id),
                &NSString::from_str(label),
                UNNotificationActionOptions::empty(),
            )
        })
        .collect();
    let category = UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
        &id,
        &NSArray::from_retained_slice(&buttons),
        &NSArray::new(),
        UNNotificationCategoryOptions::empty(),
    );
    center.setNotificationCategories(&NSSet::from_retained_slice(&[category]));

    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(&notice.title));
    content.setBody(&NSString::from_str(&notice.body));
    content.setCategoryIdentifier(&id);
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&id, &content, None);
    let add = RcBlock::new(move |allowed: Bool, _: *mut NSError| {
        if allowed.as_bool() {
            UNUserNotificationCenter::currentNotificationCenter()
                .addNotificationRequest_withCompletionHandler(&request, None);
        }
    });
    center.requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert, &add);
}

/// Takes back a notification that no longer fits.
pub fn clear() {
    if let Some(center) = center() {
        center.removeDeliveredNotificationsWithIdentifiers(&NSArray::from_slice(&[&*NSString::from_str(ID)]));
    }
}
