//! Desks from one person to another: the link to a layout, and a layout made from the link of somebody else.

use crate::desk_code::{app_name, is_app_id, Desk, DeskDisplay, DeskWindow};
use crate::fitting::{fit, pins_on};
use crate::monitors::BUILTIN;
use crate::view::{monitor_view, MonitorView};
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore, Monitor, Pin, PinId, Rect};
use serde::Serialize;
use std::collections::HashMap;

/// The desk of somebody else, on the displays connected here.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ReceivedDesk {
    pub monitors: Vec<MonitorView>,
    pub windows: Vec<ReceivedWindow>,
    /// How many windows were on displays that have no counterpart here.
    pub left_out: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ReceivedWindow {
    pub bundle_id: String,
    pub app: String,
    pub rect: Rect,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// A link to a layout for other people. It says which app has a window where, and nothing about the windows
    /// themselves. `apps` are the ones the person sees in the picture, so no other can slip in.
    pub fn share_desk(&self, layout: &LayoutId, apps: &[String]) -> Result<String, Error> {
        let l = self.layout(layout)?;
        let monitors = self.sight.monitors_of(l);
        if monitors.is_empty() {
            return Err(Error::NoDisplaysInWorkspace);
        }
        let displays = monitors.iter().map(|m| DeskDisplay { laptop: m.key == BUILTIN, frame: m.frame }).collect();
        // The link doesn't know full screen, so there the window fills its display.
        let whole = Rect::new(0., 0., 1., 1.);
        let on = |pin: &Pin| {
            let display = monitors.iter().position(|m| m.key == pin.monitor)?;
            Some(DeskWindow {
                bundle_id: pin.bundle_id.clone(),
                display,
                rect: if pin.full_screen { whole } else { pin.rect },
            })
        };
        let shared = l.pins.iter().filter(|pin| apps.contains(&pin.bundle_id) && is_app_id(&pin.bundle_id));
        Desk { displays, windows: shared.filter_map(on).collect() }.link()
    }

    /// The desk behind a link, on the displays connected now. Nothing is saved or moved.
    pub fn read_desk(&mut self, link: &str) -> Result<ReceivedDesk, Error> {
        let desk = Desk::read(link)?;
        self.read_monitors();
        let monitors = self.sight.monitors();
        let pins = here(&desk, monitors)?;
        let shown = |pin: &Pin| {
            let on = monitors.iter().find(|m| m.key == pin.monitor)?;
            Some(ReceivedWindow {
                bundle_id: pin.bundle_id.clone(),
                app: pin.app.clone(),
                rect: pin.rect.from_ratio(&on.visible),
            })
        };
        Ok(ReceivedDesk {
            monitors: monitors.iter().map(monitor_view).collect(),
            windows: pins.iter().filter_map(shown).collect(),
            left_out: (desk.windows.len() - pins.len()) as u32,
        })
    }

    /// Saves the desk behind a link as a new layout for the displays connected now. Its positions belong to the
    /// windows of these apps that are open, the closest one first, and to whichever opens next for the others.
    pub fn add_desk(&mut self, link: &str, name: &str, apps: &[String]) -> Result<LayoutId, Error> {
        let desk = Desk::read(link)?;
        if name.trim().is_empty() {
            return Err(Error::NameEmpty);
        }
        self.refresh();
        let monitors = self.sight.monitors().to_vec();
        let mut pins = here(&desk, &monitors)?;
        pins.retain(|pin| apps.contains(&pin.bundle_id));
        let mut layout = Layout::draft(LayoutId::random(), self.numbered(name.trim()), monitors);
        layout.pins = pins;
        let mut known = vec![];
        for (i, m) in self.sight.matches(&layout).into_iter().enumerate() {
            let Some(w) = m.window().map(|i| &self.sight.windows()[i]) else { continue };
            let pin = &mut layout.pins[i];
            (pin.app, pin.title) = (w.app.clone(), w.title.clone());
            known.push((pin.id.clone(), w.id));
        }
        let id = layout.id.clone();
        // Positions borrowed for these displays give way to any saved layout, so they have to become one first.
        let borrowed = self.unsaved().filter(|l| !l.pins.is_empty()).cloned();
        let layouts = borrowed.into_iter().chain(self.library.layouts().iter().cloned()).chain([layout]).collect();
        self.commit(layouts, vec![])?;
        self.know(known);
        Ok(id)
    }
}

/// The windows of a desk as pins on other displays. Those on a display without a counterpart are left out: on top
/// of the others nobody would find them.
fn here(desk: &Desk, monitors: &[Monitor]) -> Result<Vec<Pin>, Error> {
    let main = monitors.iter().max_by(|a, b| area(a).total_cmp(&area(b))).ok_or(Error::NoDisplay)?;
    let theirs = layout_of(desk);
    let mut pairs = fit(&theirs, monitors);
    if pairs.is_empty() {
        // One side has only a laptop. The display with the most windows is what the desk is about.
        let windows = |m: &Monitor| theirs.pins.iter().filter(|pin| pin.monitor == m.key).count();
        let busiest = theirs.monitors.iter().rev().max_by_key(|m| windows(m)).expect("a desk has a display");
        pairs = HashMap::from([(busiest.key.clone(), main.key.clone())]);
    }
    Ok(pins_on(&theirs, &pairs))
}

fn area(m: &Monitor) -> f64 {
    m.visible.w * m.visible.h
}

/// The desk as if it was saved here. Nobody knows the real keys of its displays, and nobody needs them.
fn layout_of(desk: &Desk) -> Layout {
    let key = |i: usize| if desk.displays[i].laptop { BUILTIN.into() } else { format!("shared:{i}") };
    let monitor =
        |(i, d): (usize, &DeskDisplay)| Monitor { key: key(i), name: String::new(), frame: d.frame, visible: d.frame };
    let pin = |w: &DeskWindow| Pin {
        id: PinId::random(),
        bundle_id: w.bundle_id.clone(),
        app: app_name(&w.bundle_id).into(),
        title: String::new(),
        monitor: key(w.display),
        rect: w.rect,
        full_screen: false,
    };
    let monitors = desk.displays.iter().enumerate().map(monitor).collect();
    let pins = desk.windows.iter().map(pin).collect();
    Layout { pins, ..Layout::draft(LayoutId::random(), String::new(), monitors) }
}
