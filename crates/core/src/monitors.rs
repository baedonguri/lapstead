//! Which monitors are connected, how they stand, and whether two sets of them are the same.

use crate::{Error, Rect, SavedMonitor};
use std::collections::HashMap;

/// A display as the system reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    pub vendor: u32,
    pub model: u32,
    pub serial: u32,
    pub builtin: bool,
    /// Only the display of a laptop may have none. The screen has a word for it.
    pub name: String,
    pub frame: Rect,
    /// `frame` without the menu bar and the Dock, or without the taskbar.
    pub visible: Rect,
}

pub type Monitor = SavedMonitor;
/// The key of the laptop's own display.
pub const BUILTIN: &str = "builtin";
/// The top left corner of monitors, by key.
pub type Origins = HashMap<String, (f64, f64)>;

impl Display {
    /// Public values only. DisplayLink monitors are real and must not match.
    fn is_virtual(&self) -> bool {
        const IPAD: u32 = 0x6950_6164; // 'iPad', Sidecar
        const AIRP: u32 = 0x6169_7270; // 'airp', AirPlay
        const UNKN: u32 = 0x756e_6b6e;
        const VIRT: u32 = 0x7669_7274;
        let name = self.name.to_lowercase();
        self.model == IPAD
            || self.model == AIRP
            || (self.vendor == UNKN && self.model == VIRT)
            || name.contains("sidecar")
            || name.contains("airplay")
    }

    fn base_key(&self) -> String {
        if self.builtin {
            BUILTIN.into()
        } else {
            format!("{}:{}:{}", self.vendor, self.model, self.serial)
        }
    }
}

/// Real monitors with their keys, left to right. Identical monitors get `#1`, `#2`.
pub fn identify(displays: &[Display]) -> Vec<Monitor> {
    let mut real: Vec<&Display> = displays.iter().filter(|d| !d.is_virtual()).collect();
    real.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x).then(a.frame.y.total_cmp(&b.frame.y)));
    real.iter()
        .enumerate()
        .map(|(i, d)| {
            let base = d.base_key();
            let same = |o: &&&Display| o.base_key() == base;
            let key = if real.iter().filter(same).count() > 1 {
                format!("{base}#{}", real[..=i].iter().filter(same).count())
            } else {
                base.clone()
            };
            Monitor { key, name: d.name.clone(), frame: d.frame, visible: d.visible }
        })
        .collect()
}

pub fn same_setup(a: &[Monitor], b: &[Monitor]) -> bool {
    let keys = |m: &[Monitor]| {
        let mut k: Vec<String> = m.iter().map(|m| m.key.clone()).collect();
        k.sort();
        k
    };
    !a.is_empty() && keys(a) == keys(b)
}

/// Whether an external monitor is connected that was not there before.
pub fn gained(before: &[Monitor], now: &[Monitor]) -> bool {
    // The number of an identical monitor changes when another one comes or goes.
    let base = |m: &Monitor| m.key.split('#').next().map(str::to_owned);
    let count = |monitors: &[Monitor], m: &Monitor| monitors.iter().filter(|other| base(other) == base(m)).count();
    now.iter().filter(|m| m.key != BUILTIN).any(|m| count(now, m) > count(before, m))
}

/// The part of the key of an external monitor that all of its model share. The rest is the serial number.
fn model(key: &str) -> &str {
    key.rsplit_once(':').map_or(key, |(model, _)| model)
}

/// Whether two external monitors are of the same model, by their keys.
pub fn same_model(a: &str, b: &str) -> bool {
    model(a) == model(b)
}

/// All but the display of the laptop, from the left.
pub fn externals(monitors: &[Monitor]) -> Vec<Monitor> {
    let mut m: Vec<Monitor> = monitors.iter().filter(|m| m.key != BUILTIN).cloned().collect();
    m.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x).then(a.frame.y.total_cmp(&b.frame.y)));
    m
}

/// Whether the display of the laptop is among them, so its lid is open.
pub fn has_builtin(monitors: &[Monitor]) -> bool {
    monitors.iter().any(|m| m.key == BUILTIN)
}

/// Pairs the monitors of `old` with those of `new` that take their place: the same external models on another
/// desk, or on this one with the lid of the laptop closed or opened.
/// The very same monitor stands in for itself, the others of one model pair up from the left.
/// The map goes from old to new keys; the display of a laptop is only in it while both have one.
/// `None` when the external monitors differ, or there are none.
pub fn stand_ins(old: &[Monitor], new: &[Monitor]) -> Option<HashMap<String, String>> {
    let (old_external, mut free) = (externals(old), externals(new));
    if old_external.is_empty() || old_external.len() != free.len() {
        return None;
    }
    let (same, others): (Vec<_>, Vec<_>) = old_external.into_iter().partition(|m| free.iter().any(|n| n.key == m.key));
    free.retain(|n| !same.iter().any(|m| m.key == n.key));
    let mut pairs: HashMap<_, _> = same.into_iter().map(|m| (m.key.clone(), m.key)).collect();
    for m in others {
        let i = free.iter().position(|n| same_model(&n.key, &m.key))?;
        pairs.insert(m.key, free.remove(i).key);
    }
    if has_builtin(old) && has_builtin(new) {
        pairs.insert(BUILTIN.into(), BUILTIN.into());
    }
    Some(pairs)
}

/// The monitors at new origins. macOS wants the main one at 0, 0, so everything shifts to keep it there.
pub fn rearrange(monitors: &[Monitor], origins: &Origins) -> Vec<Monitor> {
    let origin = |m: &Monitor| origins.get(&m.key).copied().unwrap_or((m.frame.x, m.frame.y));
    let main = monitors.iter().find(|m| (m.frame.x, m.frame.y) == (0., 0.)).or(monitors.first());
    let (left, top) = main.map_or((0., 0.), origin);
    let moved = |r: Rect, dx: f64, dy: f64| Rect { x: r.x + dx, y: r.y + dy, ..r };
    monitors
        .iter()
        .map(|m| {
            let (x, y) = origin(m);
            let (dx, dy) = ((x - left).round() - m.frame.x, (y - top).round() - m.frame.y);
            Monitor { frame: moved(m.frame, dx, dy), visible: moved(m.visible, dx, dy), ..m.clone() }
        })
        .collect()
}

/// Whether macOS can use this arrangement: nothing overlaps and every monitor can be reached from the first.
pub fn is_joined(monitors: &[Monitor]) -> bool {
    let touch = |a: &Rect, b: &Rect| {
        let (w, h) = ((a.x + a.w).min(b.x + b.w) - a.x.max(b.x), (a.y + a.h).min(b.y + b.h) - a.y.max(b.y));
        (w == 0. && h > 0.) || (h == 0. && w > 0.)
    };
    let mut reached = vec![0];
    let mut next = 0;
    while next < reached.len() {
        let from = &monitors[reached[next]].frame;
        for (i, m) in monitors.iter().enumerate() {
            if !reached.contains(&i) && touch(from, &m.frame) {
                reached.push(i);
            }
        }
        next += 1;
    }
    let overlaps =
        monitors.iter().enumerate().any(|(i, a)| monitors[..i].iter().any(|b| a.frame.overlap(&b.frame) > 0.));
    reached.len() == monitors.len() && !overlaps
}

/// Numbers identical monitors from the left again, as [`identify`] would. The map goes from old to new keys.
pub fn renumber(mut monitors: Vec<Monitor>) -> (Vec<Monitor>, HashMap<String, String>) {
    monitors.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x).then(a.frame.y.total_cmp(&b.frame.y)));
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut keys = HashMap::new();
    for m in &mut monitors {
        if let Some((base, _)) = m.key.clone().split_once('#') {
            let count = seen.entry(base.into()).or_default();
            *count += 1;
            let key = format!("{base}#{count}");
            keys.insert(std::mem::replace(&mut m.key, key.clone()), key);
        } else {
            keys.insert(m.key.clone(), m.key.clone());
        }
    }
    (monitors, keys)
}

/// Where the monitors connected now belong according to a layout. `None` when they are there already,
/// or when one has another size than it was saved with, since the saved positions would not fit then.
pub fn misplaced(saved: &[Monitor], now: &[Monitor]) -> Option<Origins> {
    if !same_setup(saved, now) || !is_joined(saved) {
        return None;
    }
    let find = |key: &str| saved.iter().find(|m| m.key == key).map(|m| m.frame);
    if now.iter().any(|m| find(&m.key).is_none_or(|f| (f.w, f.h) != (m.frame.w, m.frame.h))) {
        return None;
    }
    let origins: Origins = saved.iter().map(|m| (m.key.clone(), (m.frame.x, m.frame.y))).collect();
    let wanted = rearrange(now, &origins);
    let same = wanted.iter().zip(now).all(|(a, b)| a.frame.near(&b.frame, 1.));
    (!same).then(|| wanted.into_iter().map(|m| (m.key, (m.frame.x, m.frame.y))).collect())
}

/// The monitor a window belongs to: the one it overlaps most. `None` when off screen
/// or when its center is on a virtual display.
pub fn owner<'a>(frame: &Rect, monitors: &'a [Monitor], displays: &[Display]) -> Option<&'a Monitor> {
    if displays.iter().any(|d| d.is_virtual() && d.frame.contains(frame.center())) {
        return None;
    }
    monitors
        .iter()
        .filter(|m| frame.overlap(&m.frame) > 0.)
        .max_by(|a, b| frame.overlap(&a.frame).total_cmp(&frame.overlap(&b.frame)))
}

/// The same place on a monitor that moved since: `was` is the monitor as it was with this frame, `now` are
/// all monitors by now. `None` when it is gone. Only a monitor that changed its size changes the frame itself.
pub fn carry(frame: &Rect, was: &Monitor, now: &[Monitor]) -> Option<Rect> {
    let m = now.iter().find(|m| m.key == was.key)?;
    let moved = Rect { x: frame.x + m.frame.x - was.frame.x, y: frame.y + m.frame.y - was.frame.y, ..*frame };
    let same_size = (m.frame.w, m.frame.h) == (was.frame.w, was.frame.h);
    Some(if same_size { moved } else { moved.fit_into(&m.visible) })
}

/// Where a rect dropped on the map belongs: the monitor under its center, or the one it overlaps most.
pub fn land(rect: Rect, monitors: &[Monitor]) -> Result<(Monitor, Rect), Error> {
    if !rect.is_usable() {
        return Err(Error::BadSize);
    }
    let monitor = monitors
        .iter()
        .find(|m| m.frame.contains(rect.center()))
        .or_else(|| owner(&rect, monitors, &[]))
        .or_else(|| monitors.iter().min_by(|a, b| a.frame.distance(&rect).total_cmp(&b.frame.distance(&rect))))
        .ok_or(Error::NoDisplay)?;
    let r = Rect::new(rect.x.round(), rect.y.round(), rect.w.round(), rect.h.round());
    Ok((monitor.clone(), r.fit_into(&monitor.visible)))
}

/// The monitor in `new` that takes over the windows of `key`: the same one if it is still there.
/// Otherwise removed and added monitors pair up from the left, and the largest one takes the rest.
pub fn successor(key: &str, old: &[Monitor], new: &[Monitor]) -> String {
    let only_in = |these: &[Monitor], others: &[Monitor]| {
        let mut only: Vec<Monitor> =
            these.iter().filter(|m| !others.iter().any(|other| other.key == m.key)).cloned().collect();
        only.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x).then(a.frame.y.total_cmp(&b.frame.y)));
        only
    };
    if new.iter().any(|m| m.key == key) {
        return key.into();
    }
    let place = only_in(old, new).iter().position(|m| m.key == key);
    let area = |m: &Monitor| m.visible.w * m.visible.h;
    place
        .and_then(|i| only_in(new, old).get(i).cloned())
        .or_else(|| new.iter().max_by(|a, b| area(a).total_cmp(&area(b))).cloned())
        .map_or(key.into(), |m| m.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(model: u32, serial: u32, x: f64) -> Display {
        let r = Rect::new(x, 0., 1000., 800.);
        Display { vendor: 1, model, serial, builtin: false, name: "M".into(), frame: r, visible: r }
    }

    #[test]
    fn identical_monitors_are_numbered_from_the_left() {
        let m = identify(&[d(7, 0, 2000.), d(7, 0, 0.), d(8, 5, 1000.)]);
        let keys: Vec<_> = m.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, ["1:7:0#1", "1:8:5", "1:7:0#2"]);
    }

    #[test]
    fn virtual_displays_are_left_out() {
        let displays = [d(7, 0, 0.), d(0x6950_6164, 0, 1000.)];
        let m = identify(&displays);
        assert_eq!(m.len(), 1);
        assert!(owner(&Rect::new(1100., 10., 300., 300.), &m, &displays).is_none());
        assert!(owner(&Rect::new(10., 10., 300., 300.), &m, &displays).is_some());
    }

    #[test]
    fn monitors_of_the_same_models_stand_in_for_each_other() {
        let laptop = |x| Display { builtin: true, ..d(0, 0, x) };
        let here = identify(&[laptop(0.), d(7, 1, 1000.), d(7, 2, 2000.), d(8, 3, 3000.)]);
        let there = identify(&[d(8, 9, 0.), d(7, 5, 1000.), d(7, 4, 2000.)]);
        let pairs = stand_ins(&here, &there).unwrap();
        let expected = [("1:7:1", "1:7:5"), ("1:7:2", "1:7:4"), ("1:8:3", "1:8:9")];
        assert_eq!(pairs, expected.map(|(a, b)| (a.to_string(), b.to_string())).into());
        assert_eq!(stand_ins(&there, &here).unwrap().len(), 3);

        let swapped = identify(&[d(7, 2, 0.), d(7, 3, 1000.)]);
        let pairs = stand_ins(&here[1..3], &swapped).unwrap();
        assert_eq!((&*pairs["1:7:2"], &*pairs["1:7:1"]), ("1:7:2", "1:7:3"), "the very same one first");

        let twins = identify(&[d(7, 0, 0.), d(7, 0, 1000.)]);
        assert_eq!(stand_ins(&twins, &here[1..3]).unwrap()["1:7:0#2"], "1:7:2");
        assert!(stand_ins(&here, &here[..3]).is_none(), "one is missing");
        assert!(stand_ins(&here[..1], &here[..1]).is_none(), "a laptop on its own is only itself");
        assert!(stand_ins(&twins[..1], &there[..1]).is_none(), "another model");
    }

    #[test]
    fn a_window_goes_along_with_its_monitor_and_shrinks_only_if_that_did() {
        let was = identify(&[d(7, 0, 0.), d(8, 0, 1000.)]);
        let window = Rect::new(1900., 100., 300., 300.); // Partly beyond the edge.
        let moved = identify(&[d(7, 0, 0.), d(8, 0, -1000.)]);
        assert_eq!(carry(&window, &was[1], &moved), Some(Rect::new(-100., 100., 300., 300.)));
        let mut small = was.clone();
        small[1].frame.w = 500.;
        small[1].visible.w = 500.;
        assert_eq!(carry(&window, &was[1], &small), Some(Rect::new(1200., 100., 300., 300.)));
        assert_eq!(carry(&window, &was[1], &was[..1]), None);
    }

    #[test]
    fn setup_ignores_order_but_not_count() {
        let (a, b) = (identify(&[d(7, 0, 0.), d(8, 0, 1000.)]), identify(&[d(8, 0, 0.), d(7, 0, 1000.)]));
        assert!(same_setup(&a, &b));
        assert!(!same_setup(&a, &a[..1]));
        assert!(!same_setup(&[], &[]));
    }
}
