//! Track and thumb coordinates relative to a Metal scrollbar. A bar inside
//! a scroll pane extends under its border along the narrow axis.
use super::*;
impl MetalScrollBarUI {
    fn along_border(&self, mut r: Rect, horizontal: bool, rtl: bool) -> Rect {
        if !self.free_standing {
            if horizontal {
                r.height += 2;
            } else {
                r.width += 2;
                if rtl {
                    r.x -= 1;
                }
            }
        }
        r
    }
    pub fn paint_track(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        horizontal: bool,
        rtl: bool,
        enabled: bool,
        shadow: Option<i32>,
    ) {
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        let r = self.along_border(r, horizontal, rtl);
        let (x, y) = (r.x, r.y);
        let (u, v) = (x + r.width - 1, y + r.height - 1);
        let [dark, mid, _] = self.theme.secondary;
        if !enabled {
            g.stroke(mid, r, 1., 0);
            return;
        }
        if horizontal {
            g.line(dark, x, y, u, y);
            g.line(dark, x, y + 2, x, v - 1);
            g.line(dark, x, v - 1, u, v - 1);
            g.line(dark, u, y + 2, u, v);
            g.line(mid, x + 1, y + 1, u - 1, y + 1);
            g.line(mid, x + 1, y + 1, x + 1, v - 2);
            g.line(mid, x, v, u, v);
            if let Some(p) = shadow {
                g.line(mid, p, y + 1, p, v);
            }
        } else {
            g.line(dark, x, y, x, v);
            g.line(dark, u - 1, y, u - 1, v);
            g.line(dark, x + 2, v, u, v);
            g.line(dark, x + 2, y, u - 1, y);
            g.line(mid, x + 1, y + 1, x + 1, v - 1);
            g.line(mid, x + 1, y + 1, u - 2, y + 1);
            if let Some(p) = shadow {
                g.line(mid, x + 1, p, u, p);
            }
            g.line(self.theme.white, u, y, u, v);
        }
    }
    pub fn paint_thumb(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        horizontal: bool,
        rtl: bool,
        enabled: bool,
    ) {
        if !enabled || r.width <= 0 || r.height <= 0 {
            return;
        }
        let t = self.theme;
        let r = self.along_border(r, horizontal, rtl);
        let (x, y) = (r.x, r.y);
        let w = r.width - if horizontal { 0 } else { 1 };
        let h = r.height - if horizontal { 1 } else { 0 };
        g.fill(t.primary[1], Rect::new(x, y, w - 1, h - 1));
        g.stroke(t.primary[0], Rect::new(x, y, w, h), 1., 0);
        g.line(
            t.primary[2],
            x + 1,
            y + 1,
            x + w - 2 - i32::from(horizontal && t != OCEAN_THEME),
            y + 1,
        );
        g.line(t.primary[2], x + 1, y + 1, x + 1, y + h - 2);
        if t != OCEAN_THEME {
            MetalBumps {
                size: Dimension::new(
                    w + if horizontal { -7 } else { -5 },
                    h + if horizontal { -5 } else { -7 },
                ),
                top: t.primary[2],
                shadow: t.primary[0],
                background: Some(t.primary[1]),
            }
            .paint_icon(
                None,
                g,
                x + if horizontal { 4 } else { 3 },
                y + if horizontal { 3 } else { 4 },
            );
            return;
        }
        MetalUtils::draw_gradient(
            g,
            Rect::new(x + 2, y + 2, w - 3, h - 3),
            horizontal,
            [0.3, 0.],
            [0xffdde8f3, t.white, t.secondary[1]],
        );
        let (grip, len) = if horizontal {
            (r.height - 8, r.width)
        } else {
            (r.width - 8, r.height)
        };
        if grip > 2 && len >= 10 {
            for (offset, color) in [(0, t.primary[0]), (1, t.white)] {
                for delta in [-2, 0, 2] {
                    let p = len / 2 + delta + offset;
                    let q = 4 + offset;
                    g.fill(
                        color,
                        if horizontal {
                            Rect::new(x + p, y + q, 1, grip)
                        } else {
                            Rect::new(x + q, y + p, grip, 1)
                        },
                    );
                }
            }
        }
    }
}
