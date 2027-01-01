//! Where the pictures appear that can be called up from any app: the displays in small, and the layouts to pick from.

use crate::Rect;

/// How much of a display they may cover, across and down.
const SHARE: (f64, f64) = (0.64, 0.6);
/// What stands around the displays: the edge on both sides, and above and below them their names, their feet and a line
/// of text. The same as the padding of `.peek .stage` in the styles.
const AROUND: (f64, f64) = (56., 148.);
/// Smaller than this nobody can grab a window.
const LEAST: (f64, f64) = (480., 340.);

/// The frame for a picture of `displays`, in the middle of the usable area `on`: as large as its share of that allows,
/// and in the shape of the displays, so there is no empty space beside them.
pub fn peek_frame(displays: &[Rect], on: &Rect) -> Rect {
    let most = ((on.w * SHARE.0).max(LEAST.0).min(on.w), (on.h * SHARE.1).max(LEAST.1).min(on.h));
    let end = |of: fn(&Rect) -> f64| displays.iter().map(of).fold(f64::MIN, f64::max);
    let start = |of: fn(&Rect) -> f64| displays.iter().map(of).fold(f64::MAX, f64::min);
    let desk = (end(|r| r.x + r.w) - start(|r| r.x), end(|r| r.y + r.h) - start(|r| r.y));
    let scale = ((most.0 - AROUND.0) / desk.0).min((most.1 - AROUND.1) / desk.1).max(0.);
    let size = |desk: f64, around: f64, least: f64, most: f64| (desk * scale + around).max(least).min(most).round();
    let (w, h) = (size(desk.0, AROUND.0, LEAST.0, most.0), size(desk.1, AROUND.1, LEAST.1, most.1));
    Rect::new((on.x + (on.w - w) / 2.).round(), (on.y + (on.h - h) / 2.).round(), w, h)
}

/// The picture of a layout with its name, and what is between two of them. The same as in `.choices` in the styles, and
/// so is the rest.
const CARD: (f64, f64) = (240., 166.);
const GAP: f64 = 8.;
/// What stands around them: the edge on all sides, and a line of text below.
const AROUND_CARDS: (f64, f64) = (40., 84.);
/// The line of text needs as much, also below a single picture.
const LINE: f64 = 520.;

/// The frame for the pictures of this many layouts, in the middle of the usable area `on`: in one row as long as they
/// fit. With more of them than fit at all, the screen scrolls.
pub fn choices_frame(count: usize, on: &Rect) -> Rect {
    let count = count.max(1) as f64;
    let size = |cards: f64, card: f64, around: f64| cards * (card + GAP) - GAP + around;
    let across = ((on.w - AROUND_CARDS.0 + GAP) / (CARD.0 + GAP)).floor().clamp(1., count);
    let w = size(across, CARD.0, AROUND_CARDS.0).max(LINE).min(on.w);
    let h = size((count / across).ceil(), CARD.1, AROUND_CARDS.1).min(on.h);
    Rect::new((on.x + (on.w - w) / 2.).round(), (on.y + (on.h - h) / 2.).round(), w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Rect = Rect::new(0., 0., 1512., 982.);

    #[test]
    fn it_has_the_shape_of_the_displays_and_stands_in_the_middle() {
        let beside = [LAPTOP, Rect::new(1512., 0., 2560., 1440.)];
        let above = [LAPTOP, Rect::new(0., -1440., 2560., 1440.)];
        let (wide, high) = (peek_frame(&beside, &LAPTOP), peek_frame(&above, &LAPTOP));
        assert!(wide.w > high.w && wide.h < high.h, "{wide:?} {high:?}");
        for frame in [wide, high] {
            assert_eq!(frame.fit_into(&LAPTOP), frame, "all of it is on the display");
            assert!(frame.w <= LAPTOP.w * SHARE.0 + 1. && frame.h <= LAPTOP.h * SHARE.1 + 1.);
            let (a, b) = (frame.center(), LAPTOP.center());
            assert!((a.0 - b.0).abs() <= 1. && (a.1 - b.1).abs() <= 1.);
        }
    }

    #[test]
    fn it_never_leaves_a_small_display_or_the_one_the_mouse_is_on() {
        let small = Rect::new(-800., 25., 800., 300.);
        let frame = peek_frame(&[LAPTOP, small], &small);
        assert_eq!(frame.fit_into(&small), frame);
        assert_eq!((frame.w >= LEAST.0, frame.h), (true, small.h));
    }

    #[test]
    fn the_pictures_stand_in_one_row_as_long_as_they_fit() {
        let [one, two, five, six] = [1, 2, 5, 6].map(|count| choices_frame(count, &LAPTOP));
        assert_eq!((one.w, two.w, five.w), (LINE, 528., 1272.));
        assert_eq!((five.h, six.w, six.h), (one.h, five.w, one.h + 174.), "the sixth starts a second row");
        assert_eq!(choices_frame(0, &LAPTOP), one, "there is a line of text at least");
    }

    #[test]
    fn they_never_take_more_than_the_display() {
        let all = choices_frame(60, &LAPTOP);
        assert_eq!((all.fit_into(&LAPTOP), all.h), (all, LAPTOP.h));
    }

    #[test]
    fn it_is_some_frame_even_without_displays() {
        assert!(peek_frame(&[], &LAPTOP).is_usable());
    }
}
