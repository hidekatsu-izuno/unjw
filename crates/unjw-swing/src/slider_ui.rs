//! BasicSliderUI's integral pixel geometry. Java rounds before clipping and
//! treats the last pixel as an inclusive endpoint for inverse conversion.
pub mod synth;
pub const X: i32 = 1;
pub const Y: i32 = 2;
pub const FROM_X: i32 = 3;
pub const FROM_Y: i32 = 4;
pub const SNAP: i32 = 5;
pub const STEP: i32 = 6;
pub const TRACK: i32 = 7;
pub const TICKS: i32 = 8;
pub const LABELS: i32 = 9;
pub const FOCUS: i32 = 10;
pub const CONTENT: i32 = 11;
pub const LEN: usize = 12;
#[derive(Clone, Copy)]
pub struct Scale {
    pub min: i32,
    pub max: i32,
    pub inverted: bool,
}
fn rounded(x: f64) -> i32 {
    (x + 0.5).floor() as i64 as i32
}
impl Scale {
    pub fn position(self, value: i32, start: i32, length: i32, vertical: bool) -> i32 {
        let end = start.wrapping_add(length).wrapping_sub(1);
        let range = self.max as f64 - self.min as f64;
        let distance = if vertical && !self.inverted {
            self.max as f64 - value as f64
        } else {
            value as f64 - self.min as f64
        };
        let pixels = rounded(length as f64 / range * distance);
        let pos = if !vertical && self.inverted {
            end.wrapping_sub(pixels)
        } else {
            start.wrapping_add(pixels)
        };
        pos.max(start).min(end)
    }
    pub fn value(self, position: i32, start: i32, length: i32, vertical: bool) -> i32 {
        let reverse = vertical ^ self.inverted;
        if position <= start {
            return if reverse { self.max } else { self.min };
        }
        if position >= start.wrapping_add(length).wrapping_sub(1) {
            return if reverse { self.min } else { self.max };
        }
        let per_pixel = (self.max as f64 - self.min as f64) / length as f64;
        let delta = rounded(position.wrapping_sub(start) as f64 * per_pixel);
        if reverse {
            self.max.wrapping_sub(delta)
        } else {
            self.min.wrapping_add(delta)
        }
    }
}
pub fn snap(value: i32, last: i32, min: i32, spacing: i32) -> i32 {
    let delta = value.wrapping_sub(min);
    if spacing <= 0 || delta % spacing == 0 {
        return value;
    }
    let n = delta as f32 / spacing as f32;
    let mut tick = (n as f64 + 0.5).floor() as i32;
    if n.fract() == 0.5 && value < last {
        tick -= 1;
    }
    min.wrapping_add(tick.wrapping_mul(spacing))
}
pub fn step(
    value: i32,
    min: i32,
    max: i32,
    spacing: i32,
    block: bool,
    snap: bool,
    direction: i32,
) -> i32 {
    let mut increment = if block { max.wrapping_sub(min) / 10 } else { 1 };
    if increment == 0 {
        increment = 1;
    }
    if block && snap {
        increment = increment.max(spacing);
    } else if (block && spacing > 0) || (!block && snap) {
        increment = spacing;
    }
    if direction > 0 {
        value.wrapping_add(increment)
    } else {
        value.wrapping_sub(increment)
    }
}
/// The first four slots describe the input rectangle. Replace just those
/// slots so applications overriding adjacent geometry methods stay in control.
pub fn rect(op: i32, data: &mut [i32; LEN], vertical: bool, ltr: bool, buffer: i32) {
    let [x, y, w, h, a, b, c, d, tick, label, _, _] = *data;
    let r = match op {
        FOCUS | CONTENT => [
            x.wrapping_add(a),
            y.wrapping_add(b),
            w.wrapping_sub(a).wrapping_sub(c),
            h.wrapping_sub(b).wrapping_sub(d),
        ],
        TRACK => {
            let extra = tick.wrapping_add(label);
            let inset = buffer.wrapping_mul(2);
            if vertical {
                let spacing = if ltr {
                    a.wrapping_add(extra)
                } else {
                    a.wrapping_sub(extra)
                };
                [
                    x.wrapping_add(w.wrapping_sub(spacing).wrapping_sub(1) / 2),
                    y.wrapping_add(buffer),
                    a,
                    h.wrapping_sub(inset),
                ]
            } else {
                [
                    x.wrapping_add(buffer),
                    y.wrapping_add(h.wrapping_sub(b).wrapping_sub(extra).wrapping_sub(1) / 2),
                    w.wrapping_sub(inset),
                    b,
                ]
            }
        }
        TICKS | LABELS => {
            let size = if op == TICKS { tick } else { label };
            let pad = if op == LABELS && a != 0 { buffer } else { 0 };
            if vertical {
                [
                    if ltr {
                        x.wrapping_add(w)
                    } else {
                        x.wrapping_sub(size)
                    },
                    y.wrapping_sub(pad),
                    size,
                    h.wrapping_add(pad.wrapping_mul(2)),
                ]
            } else {
                [
                    x.wrapping_sub(pad),
                    y.wrapping_add(h),
                    w.wrapping_add(pad.wrapping_mul(2)),
                    size,
                ]
            }
        }
        _ => return,
    };
    data[..4].copy_from_slice(&r);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints_and_midpoints() {
        let scale = Scale {
            min: -50,
            max: 50,
            inverted: false,
        };
        assert_eq!(scale.position(50, 4, 100, false), 103);
        assert_eq!(scale.position(0, 4, 100, true), 54);
        assert_eq!(scale.value(103, 4, 100, true), -50);
        assert_eq!(scale.value(54, 4, 100, false), 0);
        assert_eq!(
            Scale {
                inverted: true,
                ..scale
            }
            .position(0, 4, 100, false),
            53
        );
        assert_eq!(snap(15, 20, 0, 10), 10);
        assert_eq!(snap(15, 10, 0, 10), 20);
    }
    #[test]
    fn vertical_rtl_places_ticks_and_labels_before_track() {
        let mut data = [2, 2, 50, 200, 20, 11, 0, 0, 8, 13, 0, 0];
        rect(TRACK, &mut data, true, false, 5);
        assert_eq!(&data[..4], &[27, 7, 20, 190]);
        rect(TICKS, &mut data, true, false, 5);
        assert_eq!(&data[..4], &[19, 7, 8, 190]);
        data[4] = 1;
        rect(LABELS, &mut data, true, false, 5);
        assert_eq!(&data[..4], &[6, 2, 13, 200]);
    }
}
