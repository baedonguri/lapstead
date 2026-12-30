//! macOS as the app sees it: every part of this crate behind the one trait of the core.

use crate::{apps, ax, icons, login, notify, pictures, screens, share, shortcut, sleep, sound, update, Mac};
use lapstead_core::{Error, Notice, Platform, Signal, Version};
use std::sync::Arc;

pub struct MacPlatform;

impl Platform for MacPlatform {
    type Desktop = Mac;

    /// macOS never starts a second copy. It tells the running one with an event of its own.
    fn is_only_one(&self) -> bool {
        true
    }

    fn desktop(&self) -> Mac {
        Mac::new()
    }

    fn listen(&self, tell: impl Fn(Signal) + Send + Sync + 'static) {
        let tell = Arc::new(tell);
        let displays = tell.clone();
        screens::on_change(move || displays(Signal::DisplaysChanged));
        let sounds = tell.clone();
        sound::on_change(move || sounds(Signal::SoundChanged));
        let apps = tell.clone();
        apps::on_start(move |id| apps(Signal::AppStarted(id)));
        let shown = tell.clone();
        apps::on_show(move || shown(Signal::WindowsShown));
        let power = tell.clone();
        sleep::on_change(move |change| power(Signal::Power(change)));
        let keys = tell.clone();
        shortcut::on_press(move || keys(Signal::ShortcutPressed));
        notify::on_press(move |id| tell(Signal::NoticePressed(id)));
    }

    fn show_notice(&self, notice: &Notice) {
        notify::show(notice);
    }

    fn clear_notice(&self) {
        notify::clear();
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
        login::open_login_settings();
    }

    fn open_access_settings(&self) {
        ax::open_access_settings();
    }

    fn app_icon(&self, bundle_id: &str, size: u32) -> Option<Vec<u8>> {
        icons::app_icon(bundle_id, size)
    }

    fn copy_picture(&self, png: &[u8]) -> Result<(), Error> {
        share::copy(png)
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

    fn newest_version(&self) -> Result<Version, Error> {
        update::newest_version()
    }

    fn install(&self, version: Version) -> Result<(), Error> {
        update::install(version)
    }

    fn open_download_page(&self) {
        update::open_download_page();
    }
}
