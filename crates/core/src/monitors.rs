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
    pub name: String,
    pub frame: Rect,
    /// `frame` without the menu bar and the Dock.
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
    fn setup_ignores_order_but_not_count() {
        let (a, b) = (identify(&[d(7, 0, 0.), d(8, 0, 1000.)]), identify(&[d(8, 0, 0.), d(7, 0, 1000.)]));
        assert!(same_setup(&a, &b));
        assert!(!same_setup(&a, &a[..1]));
        assert!(!same_setup(&[], &[]));
    }
}
