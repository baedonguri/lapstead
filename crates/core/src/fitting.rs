//! Displays that no layout fits: a saved one can be made to fit them, at a hotel or in a meeting room. That is
//! always a guess, about the layout as well as about its displays, so it only happens when the person says so.

use crate::arrival::Arrival;
use crate::monitors::{externals, has_builtin, same_model, same_setup, BUILTIN};
use crate::restoring::Way;
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore, Monitor, Pin, Restored};
use std::cmp::Reverse;
use std::collections::HashMap;

/// A layout the person had fitted to the connected displays.
#[derive(Clone)]
pub(crate) struct Fitted {
    layout: LayoutId,
    /// The displays it was fitted to. For any others it has to be asked for again.
    pub to: Vec<Monitor>,
    /// Taking this change back also takes the positions back. `None` when no window moved.
    pub change: Option<u64>,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// The id and name of the saved layout that comes closest to the connected displays, as long as nothing better is
    /// known for these: the one with the most displays of the same models, then one with about as many displays, then
    /// the one with the most windows to place, then the first in the list.
    pub(crate) fn fitting(&self) -> Option<(LayoutId, String)> {
        self.unsaved().filter(|l| l.pins.is_empty())?;
        let now = self.sight.monitors();
        let closest = self
            .library
            .layouts()
            .iter()
            .filter_map(|l| {
                let pairs = fit(l, now);
                let pins = pins_on(l, &pairs);
                // Without a running app there would be nothing to see.
                pins.iter().any(|pin| self.sight.is_running(pin)).then_some((l, pairs, pins.len()))
            })
            .min_by_key(|(l, pairs, windows)| {
                let known = pairs.iter().filter(|(old, new)| *old != BUILTIN && same_model(old, new)).count();
                let missing = externals(&l.monitors).len().abs_diff(externals(now).len());
                (Reverse(known), missing, Reverse(*windows))
            });
        closest.map(|(l, ..)| (l.id.clone(), l.name.clone()))
    }

    /// Moves windows to where a saved layout has them, as shares of the connected displays. From now on the layout for
    /// these displays has these positions, unsaved, until others are connected.
    pub fn fit(&mut self, layout: &LayoutId) -> Result<Restored, Error> {
        self.fit_windows(layout, Way::Seen).map(|(_, result)| result)
    }

    /// Like [`App::fit`], as the answer to [`Arrival::Fit`]. Too late an answer does nothing.
    pub fn fit_arrived(&mut self, layout: &LayoutId) -> Arrival {
        let Ok(name) = self.layout(layout).map(|l| l.name.clone()) else { return Arrival::Nothing };
        self.telling(name, |app| app.fit_windows(layout, Way::Unasked))
    }

    /// Answers with the id of the layout for the connected displays, which has the positions from now on.
    fn fit_windows(&mut self, layout: &LayoutId, way: Way) -> Result<(LayoutId, Restored), Error> {
        self.read_monitors();
        let before = self.last_change();
        let to = self.sight.monitors().to_vec();
        let earlier = self.session.here.fitted.replace(Fitted { layout: layout.clone(), to, change: None });
        self.update_drafts();
        let draft = self.unsaved().filter(|l| !l.pins.is_empty()).map(|l| l.id.clone());
        let result = draft.ok_or(Error::WorkspaceGone).and_then(|id| Ok((id.clone(), self.restore_windows(&id, way)?)));
        if result.is_err() {
            self.session.here.fitted = earlier;
            self.update_drafts();
        } else if let Some(fitted) = &mut self.session.here.fitted {
            fitted.change = self.history.last_id().filter(|id| Some(*id) != before);
        }
        result
    }

    /// The name of the layout that was fitted to the connected displays, and its pins on these.
    pub(crate) fn fitted(&self) -> Option<(String, Vec<Pin>)> {
        let now = self.sight.monitors();
        let fitted = self.session.here.fitted.as_ref().filter(|fitted| same_setup(&fitted.to, now))?;
        let l = self.library.layouts().iter().find(|l| l.id == fitted.layout)?;
        Some((l.name.clone(), pins_on(l, &fit(l, now))))
    }
}

/// The pins of a layout whose monitor has a pair, on that one.
pub(crate) fn pins_on(l: &Layout, pairs: &HashMap<String, String>) -> Vec<Pin> {
    let moved = |pin: &Pin| Some(Pin { monitor: pairs.get(&pin.monitor)?.clone(), ..pin.clone() });
    l.pins.iter().filter_map(moved).collect()
}

/// Pairs the monitors of a layout with others, each with one at most, so windows never pile up. The map goes from the
/// keys of the layout to those in `now`, and is empty when the layout has no window on an external monitor.
///
/// The very same monitors go first, then the same models, then the rest from the left. When there are too many, those
/// with the most windows count, and the largest of `now`. One that is left over goes to the display of the laptop if
/// the layout has no windows of its own for that.
pub(crate) fn fit(l: &Layout, now: &[Monitor]) -> HashMap<String, String> {
    let windows = |m: &Monitor| l.pins.iter().filter(|pin| pin.monitor == m.key).count();
    let area = |m: &Monitor| m.frame.w * m.frame.h;
    let mut old: Vec<Monitor> = externals(&l.monitors).into_iter().filter(|m| windows(m) > 0).collect();
    let mut free = externals(now);
    if old.is_empty() || free.is_empty() {
        return HashMap::new();
    }
    let mut pairs = HashMap::new();
    for is_same in [|a: &str, b: &str| a == b, same_model] {
        old.retain(|m| {
            let Some(i) = free.iter().position(|n| is_same(&m.key, &n.key)) else { return true };
            pairs.insert(m.key.clone(), free.remove(i).key);
            false
        });
    }
    old.sort_by(|a, b| windows(b).cmp(&windows(a)).then(area(b).total_cmp(&area(a))));
    free.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let left_over = old.split_off(old.len().min(free.len()));
    free.truncate(old.len());
    pairs.extend(externals(&old).into_iter().zip(externals(&free)).map(|(m, n)| (m.key, n.key)));
    if has_builtin(now) {
        let own = l.monitors.iter().find(|m| m.key == BUILTIN && windows(m) > 0);
        pairs.extend(own.or(left_over.first()).map(|m| (m.key.clone(), BUILTIN.into())));
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rect;
    use std::collections::BTreeMap;

    fn monitor(key: &str, x: f64, w: f64) -> Monitor {
        let frame = Rect::new(x, 0., w, 1000.);
        Monitor { key: key.into(), name: key.into(), frame, visible: frame }
    }

    /// A layout with these monitors from the left, each with its width and its number of windows.
    fn layout(monitors: &[(&str, f64, usize)]) -> Layout {
        let mut l = Layout {
            id: "l".into(),
            name: "L".into(),
            icon: None,
            open_apps: false,
            sound: None,
            muted: false,
            wallpapers: BTreeMap::new(),
            preferred: false,
            monitors: vec![],
            pins: vec![],
        };
        for (key, w, windows) in monitors {
            let x = l.monitors.last().map_or(0., |m| m.frame.x + m.frame.w);
            l.monitors.push(monitor(key, x, *w));
            l.pins.extend((0..*windows).map(|i| Pin {
                id: format!("{key} {i}").as_str().into(),
                bundle_id: "app".into(),
                app: "App".into(),
                title: String::new(),
                monitor: key.to_string(),
                rect: Rect::new(0., 0., 1., 1.),
                full_screen: false,
            }));
        }
        l
    }

    #[track_caller]
    fn assert_fits(l: &[(&str, f64, usize)], now: &[Monitor], expected: &[(&str, &str)]) {
        let expected: HashMap<String, String> = expected.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(fit(&layout(l), now), expected);
    }

    #[test]
    fn monitors_of_other_models_pair_up_from_the_left() {
        let now = [monitor("9:9:1", 3000., 900.), monitor(BUILTIN, 0., 1000.), monitor("8:8:1", 1000., 2000.)];
        let office = [(BUILTIN, 1000., 1), ("1:1:1", 2000., 1), ("2:2:2", 3000., 5)];
        assert_fits(&office, &now, &[(BUILTIN, BUILTIN), ("1:1:1", "8:8:1"), ("2:2:2", "9:9:1")]);
    }

    #[test]
    fn known_monitors_keep_their_windows_wherever_they_stand() {
        let now = [monitor("7:7:7", 0., 2000.), monitor("1:1:9", 2000., 2000.), monitor("2:2:2", 4000., 2000.)];
        let office = [("2:2:2", 2000., 1), ("1:1:1", 2000., 1), ("3:3:3", 2000., 1)];
        assert_fits(&office, &now, &[("2:2:2", "2:2:2"), ("1:1:1", "1:1:9"), ("3:3:3", "7:7:7")]);
    }

    #[test]
    fn with_too_few_monitors_the_one_with_the_most_windows_wins_and_the_laptop_helps_out() {
        let office = [("1:1:1", 3000., 1), ("2:2:2", 2000., 3), ("3:3:3", 2000., 2), ("4:4:4", 2000., 0)];
        let hotel = [monitor(BUILTIN, 0., 1000.), monitor("9:9:9", 1000., 2000.)];
        assert_fits(&office, &hotel, &[("2:2:2", "9:9:9"), ("3:3:3", BUILTIN)]);
        assert_fits(&office, &hotel[1..], &[("2:2:2", "9:9:9")]);

        // The laptop has windows of its own, which stay there.
        let desk = [(BUILTIN, 1000., 1), ("1:1:1", 3000., 1), ("2:2:2", 2000., 3)];
        assert_fits(&desk, &hotel, &[(BUILTIN, BUILTIN), ("2:2:2", "9:9:9")]);
    }

    #[test]
    fn with_too_many_monitors_the_largest_is_used() {
        let now = [monitor("8:8:8", 0., 1000.), monitor("9:9:9", 1000., 2000.)];
        assert_fits(&[("1:1:1", 2000., 1)], &now, &[("1:1:1", "9:9:9")]);
    }

    #[test]
    fn a_layout_without_windows_on_an_external_monitor_fits_nothing() {
        let now = [monitor(BUILTIN, 0., 1000.), monitor("9:9:9", 1000., 2000.)];
        assert_fits(&[(BUILTIN, 1000., 2), ("1:1:1", 2000., 0)], &now, &[]);
        assert_fits(&[("1:1:1", 2000., 1)], &now[..1], &[]);
    }
}
