//! The same device-pixel conventions for hosts using Rust UI delegates.
use super::{Graphics, Rectangle, SwingPainting, SwingUtilities2};
use crate::text::style::Font;

impl SwingPainting {
    /// Maps a border to device coordinates. The six matrix entries follow
    /// AffineTransform.getMatrix order. The last result requests a temporary
    /// identity transform while painting the returned bounds.
    pub fn border_geometry(area: Rectangle, matrix: [f64; 6]) -> (Rectangle, f64, bool) {
        let [sx, shy, shx, sy, dx, dy] = matrix;
        let scale = sx.min(sy);
        if shx != 0.0 || shy != 0.0 || !(sx > 1.0 || sy > 1.0) {
            return (area, scale, false);
        }
        let axis = |pos: i32, len: i32, s: f64, d: f64| {
            let origin = s * f64::from(pos) + d;
            let start = SwingUtilities2::clip_round(origin);
            (
                start,
                SwingUtilities2::clip_round(origin + s * f64::from(len)).wrapping_sub(start),
            )
        };
        let (x, w) = axis(area.x, area.width, sx, dx);
        let (y, h) = axis(area.y, area.height, sy, dy);
        (Rectangle::new(x, y, w, h), scale, true)
    }
}

impl SwingUtilities2 {
    pub fn clip_round(coordinate: f64) -> i32 {
        (coordinate - 0.5).ceil() as i32
    }
    pub fn draw_rect(g: &mut dyn Graphics, color: u32, area: Rectangle) {
        let Rectangle {
            x,
            y,
            width: w,
            height: h,
        } = area;
        if w < 0 || h < 0 {
            return;
        }
        if w == 0 || h == 0 {
            g.fill(
                color,
                Rectangle::new(x, y, w.wrapping_add(1), h.wrapping_add(1)),
            );
            return;
        }
        // Keep all four corners single-covered, including translucent strokes.
        for strip in [
            Rectangle::new(x, y, w, 1),
            Rectangle::new(x.wrapping_add(w), y, 1, h),
            Rectangle::new(x.wrapping_add(1), y.wrapping_add(h), w, 1),
            Rectangle::new(x, y.wrapping_add(1), 1, h),
        ] {
            g.fill(color, strip);
        }
    }
    pub fn display_properties_to_css(font: Option<&Font>, foreground: Option<u32>) -> String {
        use std::fmt::Write;
        let mut rule = String::from("body {");
        if let Some(font) = font {
            let family = font.family.replace('\\', "\\\\").replace('"', "\\\"");
            write!(
                &mut rule,
                " font-family: \"{family}\" ;  font-size: {}pt ;",
                font.size
            )
            .unwrap();
            if font.bold {
                rule.push_str(" font-weight: 700 ; ");
            }
            if font.italic {
                rule.push_str(" font-style: italic ; ");
            }
        }
        if let Some(argb) = foreground {
            write!(&mut rule, " color: #{:06x} ; ", argb & 0xffffff).unwrap();
        }
        rule.push_str(" }");
        rule
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn border_scales_both_endpoints() {
        let matrix = [1.5, 0., 0., 1.25, 0.5, -0.5];
        let (a, scale, reset) = SwingPainting::border_geometry(Rectangle::new(0, 0, 1, 2), matrix);
        let (b, _, _) = SwingPainting::border_geometry(Rectangle::new(1, 0, 1, 2), matrix);
        assert_eq!(a, Rectangle::new(0, -1, 2, 3));
        assert_eq!(a.x + a.width, b.x);
        assert_eq!(b.width, 1);
        assert_eq!(scale, 1.25);
        assert!(reset);
        assert_eq!(
            SwingPainting::border_geometry(a, [2., 0., 1., 2., 0., 0.]),
            (a, 2., false)
        );
        assert_eq!(SwingUtilities2::clip_round(f64::INFINITY), i32::MAX);
    }
    #[test]
    fn display_properties_escape_the_font_name() {
        let f = Font {
            family: "A\\B\"C".into(),
            size: 11,
            bold: true,
            italic: false,
        };
        assert_eq!(
            SwingUtilities2::display_properties_to_css(Some(&f), Some(0xff020aee)),
            r#"body { font-family: "A\\B\"C" ;  font-size: 11pt ; font-weight: 700 ;  color: #020aee ;  }"#
        );
        assert_eq!(
            SwingUtilities2::display_properties_to_css(None, None),
            "body { }"
        );
    }
}
