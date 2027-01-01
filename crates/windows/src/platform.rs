//! Windows as the app sees it: every part of this crate behind the one trait of the core.

use crate::{
    address, icons, instance, listener, login, notify, pictures, share, shortcut, sound, update, WindowsDesktop,
};
use lapstead_core::{Error, Notice, Notices, Platform, Rect, Signal, Version};
use std::path::Path;
use std::sync::Arc;

pub struct WindowsPlatform;

impl Platform for WindowsPlatform {
    type Desktop = WindowsDesktop;

    fn is_only_one(&self) -> bool {
        instance::is_only_one(login::started_at_login())
    }

    fn desktop(&self) -> WindowsDesktop {
        WindowsDesktop::new()
    }

    fn listen(&self, tell: impl Fn(Signal) + Send + Sync + 'static) {
        let tell = Arc::new(tell);
        let keys = tell.clone();
        shortcut::on_press(move |action| keys(Signal::ShortcutPressed(action)));
        let press = tell.clone();
        notify::on_press(move |id| press(Signal::NoticePressed(id)));
        let sounds = tell.clone();
        sound::on_change(move || sounds(Signal::SoundChanged));
        listener::start(move |signal| tell(signal));
    }

    fn show_notice(&self, notice: &Notice) {
        notify::show(notice);
    }

    fn clear_notice(&self) {
        notify::clear();
    }

    fn notices(&self) -> Notices {
        notify::state()
    }

    /// Windows never asks: notifications are allowed until the person turns them off.
    fn ask_for_notices(&self) -> Notices {
        notify::state()
    }

    fn open_notice_settings(&self) {
        address::open("ms-settings:notifications");
    }

    fn started_at_login(&self) -> bool {
        login::started_at_login()
    }

    fn opens_at_login(&self) -> Option<bool> {
        login::opens_at_login()
    }

    fn set_opens_at_login(&self, on: bool) -> Result<(), Error> {
        login::set_opens_at_login(on)
    }

    fn open_login_settings(&self) {
        address::open("ms-settings:startupapps");
    }

    /// Windows has no such settings: moving windows is allowed.
    fn open_access_settings(&self) {}

    /// Nothing asks for it: [`Desktop::listen_for`](lapstead_core::Desktop::listen_for) refuses the shortcuts for it.
    fn show_above(&self, _: &str, _: impl Fn(&[Rect], &Rect) -> Rect + Send + 'static) {}

    fn hide_above(&self, _: &str) {}

    fn app_icon(&self, bundle_id: &str, size: u32) -> Option<Vec<u8>> {
        icons::app_icon(bundle_id, size)
    }

    fn copy_picture(&self, png: &[u8]) -> Result<(), Error> {
        share::copy(png)
    }

    fn copy_text(&self, text: &str) -> Result<(), Error> {
        share::copy_text(text)
    }

    fn save_picture(&self, png: &[u8]) -> Result<(), Error> {
        share::save(png)
    }

    fn choose_picture(&self) -> Option<String> {
        pictures::choose()
    }

    fn small_picture(&self, file: &str) -> Option<Vec<u8>> {
        pictures::small(file)
    }

    fn show_file(&self, file: &Path) {
        if let Some(folder) = file.parent() {
            address::open(&folder.to_string_lossy());
        }
    }

    fn newest_version(&self) -> Result<Version, Error> {
        update::newest_version()
    }

    /// The Windows version has no certificate yet, so nothing tells a real download from another one. The screen
    /// leads to the download page instead.
    fn install(&self, _: Version) -> Result<(), Error> {
        Err(Error::UpdateBlocked)
    }

    fn open_download_page(&self) {
        update::open_download_page();
    }
}
