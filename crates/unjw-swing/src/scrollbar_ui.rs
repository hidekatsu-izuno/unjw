//! Layout and pointer conversion shared by Java scroll bar delegates.
//! Axis lengths use single precision so ties match the Swing calculations.
use crate::Rectangle;
use crate::plaf::basic::ScrollBarLayout;

pub struct Geometry {
    pub area: Rectangle,
    pub vertical: bool,
    pub rtl: bool,
    pub square: bool,
    pub buttons: [i32; 2],
    pub gaps: [i32; 2],
    pub limits: [i32; 2],
    pub show_full: bool,
    pub min: i32,
    pub max: i32,
    pub value: i32,
    pub extent: i32,
}
impl Geometry {
    pub fn layout(&self) -> ScrollBarLayout {
        let r = self.area;
        let flip = !self.vertical && self.rtl;
        let (length, cross) = if self.vertical {
            (r.height, r.width)
        } else {
            (r.width, r.height)
        };
        let axis = |offset: i32, size: i32| {
            if self.vertical {
                Rectangle::new(r.x, r.y.saturating_add(offset), cross, size)
            } else {
                Rectangle::new(r.x.saturating_add(offset), r.y, size, cross)
            }
        };
        let [mut first, mut last] = if self.square {
            [cross; 2]
        } else {
            self.buttons
        };
        let [mut before, mut after] = self.gaps;
        if flip {
            std::mem::swap(&mut first, &mut last);
            std::mem::swap(&mut before, &mut after);
        }
        let room = length
            .saturating_sub(first)
            .saturating_sub(last)
            .saturating_sub(before)
            .saturating_sub(after);
        if length < first.saturating_add(last) {
            first = length / 2;
            last = first;
        }
        let end = length.saturating_sub(last);
        let start = first.saturating_add(before);
        let track_length = end.saturating_sub(after).saturating_sub(start);
        let track = axis(start, track_length);
        let min = self.min as f32;
        let max = self.max as f32;
        let value = self.value as f32;
        let extent = self.extent as f32;
        let range = max - min;
        let [small, large] = self.limits;
        let span = if range <= 0. {
            large
        } else {
            (room as f32 * (extent / range)) as i32
        }
        .max(small)
        .min(large);
        let thumb = if extent >= range || span >= room {
            if self.show_full {
                track
            } else {
                Rectangle::default()
            }
        } else {
            let travel = room.saturating_sub(span);
            let distance = if value >= max - extent {
                if flip { 0 } else { travel }
            } else {
                let fraction = if flip {
                    max - extent - value
                } else {
                    value - min
                } / (range - extent);
                (0.5 + travel as f32 * fraction) as i32
            };
            axis(start.saturating_add(distance.clamp(0, travel)), span)
        };
        let (a, b) = (axis(0, first), axis(end, last));
        let (decrement, increment) = if flip { (b, a) } else { (a, b) };
        ScrollBarLayout {
            decrement,
            increment,
            track,
            thumb,
        }
    }
}
pub fn drag_value(
    min: i32,
    max: i32,
    extent: i32,
    travel: i32,
    relative: i32,
    reverse: bool,
) -> i32 {
    if travel <= 0 {
        return min;
    }
    let pos = relative.clamp(0, travel);
    let pos = if reverse { travel - pos } else { pos };
    let high = max.saturating_sub(extent).max(min);
    if pos == travel {
        return high;
    }
    let delta = (i64::from(high) - i64::from(min)) as f64;
    (i64::from(min) + (delta * f64::from(pos) / f64::from(travel)).round() as i64) as i32
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unequal_buttons_and_gaps_are_mirrored() {
        let mut g = Geometry {
            area: Rectangle::new(2, 3, 140, 15),
            vertical: false,
            rtl: false,
            square: false,
            buttons: [9, 17],
            gaps: [1, 3],
            limits: [8, 4096],
            show_full: false,
            min: 0,
            max: 100,
            value: 0,
            extent: 20,
        };
        let normal = g.layout();
        assert_eq!(normal.thumb, Rectangle::new(12, 3, 22, 15));
        g.rtl = true;
        let flipped = g.layout();
        assert_eq!(flipped.track, Rectangle::new(22, 3, 110, 15));
        assert_eq!(flipped.thumb, Rectangle::new(110, 3, 22, 15));
        g.value = 80;
        assert_eq!(g.layout().thumb.x, 22);
        g.extent = 100;
        assert_eq!(g.layout().thumb, Rectangle::default());
        g.show_full = true;
        assert_eq!(g.layout().thumb, g.layout().track);
    }
    #[test]
    fn signed_range_drag_preserves_endpoints() {
        assert_eq!(drag_value(i32::MIN, i32::MAX, 0, 50, 50, false), i32::MAX);
        assert_eq!(drag_value(-2, 16, 3, 3, 1, true), 8);
    }
}
