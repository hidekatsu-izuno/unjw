//! Nimbus color offsets and painter coordinate decoding.
use crate::{
    border::Insets,
    colorchooser::ColorModel,
    defaults::{UIDefaults, Value},
    panes::Dimension,
};
#[derive(Debug, Clone, Copy)]
pub struct DerivedColor {
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub alpha: i32,
}
impl DerivedColor {
    pub fn derive(&self, parent: Option<u32>) -> u32 {
        let argb = parent.unwrap_or(0);
        let [h, s, v, _, _] = ColorModel::Hsv.components(argb);
        let h = (h + self.hue).rem_euclid(1.) * 6.;
        let s = (s + self.saturation).clamp(0., 1.);
        let v = (v + self.brightness).clamp(0., 1.);
        let f = h.fract();
        let p = v * (1. - s);
        let q = v * (1. - s * f);
        let t = v * (1. - s * (1. - f));
        let rgb = match h as i32 {
            0 => [v, t, p],
            1 => [q, v, p],
            2 => [p, v, t],
            3 => [p, q, v],
            4 => [t, p, v],
            _ => [v, p, q],
        };
        let [r, g, b] = rgb.map(|v| (255. * v + 0.5) as u8);
        let a = ((argb >> 24) as i32)
            .saturating_add(self.alpha)
            .clamp(0, 255) as u8;
        u32::from_be_bytes([a, r, g, b])
    }
}
pub fn derive_argb(first: u32, second: u32, midpoint: f32) -> u32 {
    let a = first.to_be_bytes();
    let b = second.to_be_bytes();
    u32::from_be_bytes(std::array::from_fn(|i| {
        let delta = f32::from(b[i]) - f32::from(a[i]);
        a[i].wrapping_add((delta * midpoint + 0.5).floor() as i32 as u8)
    }))
}
pub fn defaults() -> UIDefaults {
    let mut d = UIDefaults::default();
    for (key, rgb) in [
        ("text", 0),
        ("control", 0xd6d9df),
        ("nimbusBase", 0x33628c),
        ("nimbusOrange", 0xbf6204),
        ("nimbusGreen", 0xb0b332),
        ("nimbusRed", 0xa92e22),
        ("nimbusInfoBlue", 0x2f5cb4),
        ("nimbusAlertYellow", 0xffdc23),
        ("nimbusFocus", 0x73a4d1),
        ("nimbusSelectedText", 0xffffff),
        ("nimbusSelectionBackground", 0x39698a),
        ("nimbusDisabledText", 0x8e8f91),
        ("nimbusLightBackground", 0xffffff),
        ("info", 0xf2f2bd),
    ] {
        d.put(key, Some(Value::Color(0xff000000 | rgb)));
    }
    for (key, parent, hue, saturation, brightness) in [
        (
            "nimbusBlueGrey",
            "nimbusBase",
            0.032459438,
            -0.52518797,
            0.19607842,
        ),
        (
            "nimbusBorder",
            "nimbusBlueGrey",
            0.,
            -0.017358616,
            -0.11372548,
        ),
        (
            "nimbusSelection",
            "nimbusBase",
            -0.010750473,
            -0.04875779,
            -0.007843137,
        ),
        ("menu", "nimbusBase", 0.021348298, -0.6150531, 0.39999998),
        (
            "scrollbar",
            "nimbusBlueGrey",
            -0.006944418,
            -0.07296763,
            0.09019607,
        ),
    ] {
        let c = DerivedColor {
            hue,
            saturation,
            brightness,
            alpha: 0,
        }
        .derive(d.get_color(parent));
        d.put(key, Some(Value::Color(c)));
    }
    d
}
#[derive(Clone, Copy, Default)]
struct Axis {
    lengths: [f32; 3],
    scales: [f32; 3],
}
impl Axis {
    fn prepare(canvas: f32, start: f32, end: f32, target: f32, scale: f32, inverted: bool) -> Self {
        let center = canvas - end - start;
        let lengths = if inverted {
            let available = start + end;
            let free = target - center * scale;
            let side = |n| {
                if available > 0. {
                    free * (n / available)
                } else {
                    0.
                }
            };
            [side(start), center * scale, side(canvas - end)]
        } else {
            [
                start * scale,
                target - start * scale - end * scale,
                end * scale,
            ]
        };
        let base = [start, center, end];
        let scales = std::array::from_fn(|i| {
            if base[i] == 0. {
                0.
            } else {
                lengths[i] / base[i]
            }
        });
        Self { lengths, scales }
    }
    fn decode(self, v: f32, delta: f32) -> Option<f32> {
        if !(0.0..=3.0).contains(&v) {
            return None;
        }
        let i = if v <= 1. {
            0
        } else if v < 2. {
            1
        } else {
            2
        };
        Some(
            self.lengths[..i].iter().sum::<f32>()
                + (v - i as f32) * self.lengths[i]
                + delta * self.scales[i],
        )
    }
}
pub struct PaintContext {
    pub canvas: Dimension,
    pub stretching_insets: Insets,
    pub inverted: bool,
}
#[derive(Default)]
pub struct AbstractRegionPainter {
    x: Axis,
    y: Axis,
}
impl AbstractRegionPainter {
    pub fn prepare(ctx: &PaintContext, size: Dimension, scale: f32) -> Self {
        let i = ctx.stretching_insets;
        Self {
            x: Axis::prepare(
                ctx.canvas.width as f32,
                i.left as f32,
                i.right as f32,
                size.width as f32,
                scale,
                ctx.inverted,
            ),
            y: Axis::prepare(
                ctx.canvas.height as f32,
                i.top as f32,
                i.bottom as f32,
                size.height as f32,
                scale,
                ctx.inverted,
            ),
        }
    }
    pub fn decode_x(&self, x: f32) -> Option<f32> {
        self.x.decode(x, 0.)
    }
    pub fn decode_y(&self, y: f32) -> Option<f32> {
        self.y.decode(y, 0.)
    }
    pub fn decode_anchor_x(&self, x: f32, dx: f32) -> Option<f32> {
        self.x.decode(x, dx)
    }
    pub fn decode_anchor_y(&self, y: f32, dy: f32) -> Option<f32> {
        self.y.decode(y, dy)
    }
}
