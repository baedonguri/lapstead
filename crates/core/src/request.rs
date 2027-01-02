//! Everything the screen can ask of the app, as one type. A new request is a new variant here and
//! its line in `carry_out`; its type for the screen is generated from this.

use crate::{
    App, Desktop, Error, Event, LayoutId, LayoutStore, Look, Origins, PinId, ReceivedDesk, Rect, Restored,
    SettingsChange, SettingsStore, SoundOutput, Touched, WindowId,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    /// Only looks at the desktop again.
    GetState,
    /// Answers with the id of the new layout.
    CreateLayout {
        look: Look,
    },
    EditLayout {
        layout: LayoutId,
        look: Look,
    },
    /// Takes the displays connected now, or those of another layout. Answers with how many pinned
    /// windows changed display.
    SetMonitors {
        layout: LayoutId,
        from: Option<LayoutId>,
    },
    MoveLayout {
        layout: LayoutId,
        to: usize,
    },
    RenameLayout {
        layout: LayoutId,
        name: String,
    },
    DeleteLayout {
        layout: LayoutId,
    },
    /// Whether a layout is restored without asking, in place of others for the same displays.
    SetPreferred {
        layout: LayoutId,
        preferred: bool,
    },
    Pin {
        layout: LayoutId,
        windows: Vec<WindowId>,
    },
    /// Pins a window and moves it there, in one undo step.
    PinAt {
        layout: LayoutId,
        window: WindowId,
        rect: Rect,
    },
    /// Saves a pin in full screen or no longer, and has its window follow.
    SetFullScreen {
        layout: LayoutId,
        pin: PinId,
        on: bool,
    },
    Unpin {
        layout: LayoutId,
        pin: PinId,
    },
    /// Moves an open window without saving anything. `goesOn` says that it is still being dragged: moves of one
    /// window up to the first without it are one undo step.
    MoveOpen {
        window: WindowId,
        rect: Rect,
        #[serde(rename = "goesOn")]
        goes_on: bool,
    },
    /// Several at once are one undo step. Answers with how many windows refused to move.
    SetPinRects {
        layout: LayoutId,
        rects: Vec<(PinId, Rect)>,
    },
    /// The top left corner of each display, by key. Changes the system too while they are connected.
    Arrange {
        layout: LayoutId,
        origins: Origins,
    },
    Restore {
        layout: LayoutId,
    },
    /// Picks another one of the layouts that show while the shortcut for switching is held.
    PickLayout {
        layout: LayoutId,
    },
    /// Moves windows to where this layout has them, fitted to the connected displays, which have none of their own.
    /// Answers like `Restore`.
    Fit {
        layout: LayoutId,
    },
    /// Where sound comes out in a layout, or null to leave it as it is.
    SetSound {
        layout: LayoutId,
        sound: Option<SoundOutput>,
    },
    /// Whether a layout is muted.
    SetMuted {
        layout: LayoutId,
        muted: bool,
    },
    /// The picture file on these displays of a layout, or null to leave them as they are.
    SetWallpaper {
        layout: LayoutId,
        monitors: Vec<String>,
        file: Option<String>,
    },
    /// Answers with a link to a layout for other people, with only the windows of these apps, by bundle ID.
    ShareDesk {
        layout: LayoutId,
        apps: Vec<String>,
    },
    /// Answers with the desk behind a link, on the displays connected now. Nothing is saved.
    ReadDesk {
        link: String,
    },
    /// Saves that desk as a new layout for the displays connected now, with only the windows of these apps.
    /// No window moves. Answers with its id.
    AddDesk {
        link: String,
        name: String,
        apps: Vec<String>,
    },
    /// Answers with the workspace that changed, if it is a single one.
    Undo,
    /// Does the last change again that was taken back. Answers like `Undo`.
    Redo,
    ChangeSettings {
        change: SettingsChange,
    },
    /// Takes over what an older version kept in the screen, unless something was chosen since.
    AdoptSettings {
        choices: SettingsChange,
    },
}

/// What a [`Request`] answers with besides the new state. The screen gets the value inside.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Answer {
    Nothing,
    Layout(LayoutId),
    Count(u32),
    Restored(Restored),
    Link(String),
    Desk(ReceivedDesk),
    Touched(Option<Touched>),
}

impl Request {
    /// What to tell [`Automation`](crate::Automation) once it was carried out.
    pub fn event(&self) -> Event {
        match self {
            // When the screen loads, or after a failure. Another one of these is for the choices of an older version.
            Self::GetState | Self::AdoptSettings { .. } => Event::Fetched,
            _ => Event::Requested,
        }
    }

    /// Whether the desktop may look different afterwards. The others only change what is saved:
    /// looking again means asking every open app about its windows, by far the slowest part, and
    /// nothing there has changed.
    pub fn moves_windows(&self) -> bool {
        match self {
            Self::GetState
            | Self::SetMonitors { .. }
            | Self::PinAt { .. }
            | Self::SetPinRects { .. }
            | Self::SetFullScreen { .. }
            | Self::Arrange { .. }
            | Self::Restore { .. }
            | Self::Fit { .. }
            | Self::Undo
            | Self::Redo => true,
            // Looking takes longer than the next step of a drag.
            Self::MoveOpen { goes_on, .. } => !goes_on,
            Self::CreateLayout { .. }
            | Self::EditLayout { .. }
            | Self::MoveLayout { .. }
            | Self::RenameLayout { .. }
            | Self::DeleteLayout { .. }
            | Self::SetPreferred { .. }
            | Self::PickLayout { .. }
            | Self::Pin { .. }
            | Self::Unpin { .. }
            | Self::SetSound { .. }
            | Self::SetMuted { .. }
            | Self::SetWallpaper { .. }
            | Self::ShareDesk { .. }
            | Self::ReadDesk { .. }
            | Self::AddDesk { .. }
            | Self::ChangeSettings { .. }
            | Self::AdoptSettings { .. } => false,
        }
    }
}

impl<D: Desktop, S: LayoutStore + SettingsStore> App<D, S> {
    /// Carries out a request of the screen, and looks at the desktop again when it may have changed,
    /// also after a failure. [`App::state`] is the other half of the reply.
    pub fn handle(&mut self, request: Request) -> Result<Answer, Error> {
        self.retry_settings();
        let look = request.moves_windows();
        if look && request != Request::GetState {
            self.forget_sleep(); // What the person does with windows counts more than where they were.
        }
        let answer = self.carry_out(request);
        if look {
            self.refresh();
        }
        answer
    }

    fn carry_out(&mut self, request: Request) -> Result<Answer, Error> {
        let done = |()| Answer::Nothing;
        match request {
            Request::GetState => Ok(Answer::Nothing),
            Request::CreateLayout { look } => self.create_layout(look).map(Answer::Layout),
            Request::EditLayout { layout, look } => self.edit_layout(&layout, look).map(done),
            Request::SetMonitors { layout, from } => self.set_monitors(&layout, from.as_ref()).map(Answer::Count),
            Request::MoveLayout { layout, to } => self.move_layout(&layout, to).map(done),
            Request::RenameLayout { layout, name } => self.rename_layout(&layout, &name).map(done),
            Request::DeleteLayout { layout } => self.delete_layout(&layout).map(done),
            Request::SetPreferred { layout, preferred } => self.set_preferred(&layout, preferred).map(done),
            Request::Pin { layout, windows } => self.pin(&layout, &windows).map(done),
            Request::PinAt { layout, window, rect } => self.pin_at(&layout, window, rect).map(done),
            Request::Unpin { layout, pin } => self.unpin(&layout, &pin).map(done),
            Request::SetFullScreen { layout, pin, on } => self.set_full_screen(&layout, &pin, on).map(done),
            Request::MoveOpen { window, rect, goes_on } => self.move_open(window, rect, goes_on).map(done),
            Request::SetPinRects { layout, rects } => self.set_pin_rects(&layout, &rects).map(Answer::Count),
            Request::Arrange { layout, origins } => self.arrange(&layout, &origins).map(done),
            Request::Restore { layout } => self.restore(&layout).map(Answer::Restored),
            Request::PickLayout { layout } => self.pick_layout(&layout).map(done),
            Request::Fit { layout } => self.fit(&layout).map(Answer::Restored),
            Request::SetSound { layout, sound } => self.set_sound(&layout, sound).map(done),
            Request::SetMuted { layout, muted } => self.set_muted(&layout, muted).map(done),
            Request::SetWallpaper { layout, monitors, file } => {
                self.set_wallpaper(&layout, &monitors, file.as_deref()).map(done)
            }
            Request::ShareDesk { layout, apps } => self.share_desk(&layout, &apps).map(Answer::Link),
            Request::ReadDesk { link } => self.read_desk(&link).map(Answer::Desk),
            Request::AddDesk { link, name, apps } => self.add_desk(&link, &name, &apps).map(Answer::Layout),
            Request::Undo => self.undo().map(Answer::Touched),
            Request::Redo => self.redo().map(Answer::Touched),
            Request::ChangeSettings { change } => self.change_settings(change).map(done),
            Request::AdoptSettings { choices } => self.adopt_settings(choices).map(done),
        }
    }
}
