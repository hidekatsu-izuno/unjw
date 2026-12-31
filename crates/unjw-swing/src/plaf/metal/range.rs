use super::*;
use crate::{
    controls::{JProgressBar, JScrollBar, JSlider, Orientation},
    graphics::Icon,
    panes::JScrollPane,
    plaf::{
        ProgressBarUI, ScrollBarUI, ScrollPaneUI, SliderUI,
        basic::{BasicProgressBarUI, BasicScrollBarUI, BasicScrollPaneUI, BasicSliderUI},
    },
    utilities::SwingConstants as S,
};

pub struct ScrollPaneBorder;
impl ScrollPaneBorder {
    pub const INSETS: [i32; 4] = [1, 1, 2, 2];
    /// Outer shadow, two highlights and the two header separators in AWT coordinates.
    pub fn strokes(r: Rect, row_width: i32, column_height: i32) -> [[i32; 4]; 5] {
        let x = r.x;
        let y = r.y;
        let right = x.wrapping_add(r.width).wrapping_sub(1);
        let bottom = y.wrapping_add(r.height).wrapping_sub(1);
        let column = y.wrapping_add(2).wrapping_add(column_height);
        let row = x.wrapping_add(1).wrapping_add(row_width);
        [
            [x, y, r.width.wrapping_sub(2), r.height.wrapping_sub(2)],
            [right, y.wrapping_add(1), right, bottom],
            [x.wrapping_add(1), bottom, right, bottom],
            [right.wrapping_sub(1), column, right.wrapping_sub(1), column],
            [row, bottom.wrapping_sub(1), row, bottom.wrapping_sub(1)],
        ]
    }
}
pub struct MetalScrollButton {
    pub theme: MetalTheme,
    pub direction: i32,
    pub width: i32,
    pub free_standing: bool,
}
impl MetalScrollButton {
    pub fn preferred_size(&self) -> Dimension {
        let n = self.width;
        let k = if self.free_standing { 1 } else { 2 };
        match self.direction {
            S::NORTH => Dimension::new(n, n - 2),
            S::SOUTH => Dimension::new(n, n - k),
            S::WEST => Dimension::new(n - 2, n),
            S::EAST => Dimension::new(n - k, n),
            _ => Dimension::default(),
        }
    }
    pub fn paint(&self, g: &mut dyn Graphics, r: Rect, enabled: bool, pressed: bool) {
        let t = self.theme;
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        g.fill(
            if pressed {
                t.secondary[1]
            } else {
                t.secondary[2]
            },
            r,
        );
        if enabled {
            if pressed {
                MetalUtils::draw_pressed_3d_border(g, t, r)
            } else {
                MetalUtils::draw_flush_3d_border(g, t, r)
            }
        } else {
            g.stroke(t.secondary[1], r, 1., 0)
        }
        let n = (self.width / 2 - 2).max(1);
        let midx = r.x + r.width / 2;
        let midy = r.y + r.height / 2;
        let color = if enabled { t.black } else { t.secondary[1] };
        for i in 0..n {
            let off = if matches!(self.direction, S::NORTH | S::WEST) {
                i - n / 2
            } else {
                n / 2 - i
            };
            if matches!(self.direction, S::NORTH | S::SOUTH) {
                g.line(color, midx - i, midy + off, midx + i, midy + off)
            } else {
                g.line(color, midx + off, midy - i, midx + off, midy + i)
            }
        }
    }
}
pub struct MetalScrollBarUI {
    pub base: BasicScrollBarUI,
    pub theme: MetalTheme,
    pub free_standing: bool,
}
impl MetalScrollBarUI {
    pub fn preferred_dimensions(width: i32, horizontal: bool) -> Dimension {
        let length = width.wrapping_mul(3).wrapping_add(10);
        if horizontal {
            Dimension::new(length, width)
        } else {
            Dimension::new(width, length)
        }
    }
    pub fn new(theme: MetalTheme, free_standing: bool) -> Self {
        let base = BasicScrollBarUI {
            button_size: if free_standing { 17 } else { 15 },
            minimum_thumb: if free_standing { 17 } else { 15 },
            ..Default::default()
        };
        Self {
            base,
            theme,
            free_standing,
        }
    }
}
impl ComponentUI<JScrollBar> for MetalScrollBarUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JScrollBar) {
        let layout = self.base.layout(c);
        let t = self.theme;
        let h = c.orientation == Orientation::Horizontal;
        let enabled = !c.component.disabled;
        let (dec, inc) = if !h {
            (S::NORTH, S::SOUTH)
        } else if c.component.right_to_left {
            (S::EAST, S::WEST)
        } else {
            (S::WEST, S::EAST)
        };
        for (direction, r) in [(dec, layout.decrement), (inc, layout.increment)] {
            MetalScrollButton {
                theme: t,
                direction,
                width: self.base.button_size,
                free_standing: self.free_standing,
            }
            .paint(g, r, enabled, false)
        }
        g.fill(t.secondary[2], layout.track);
        g.stroke(t.secondary[0], layout.track, 1., 0);
        let thumb = layout.thumb;
        if !enabled || thumb.width <= 0 || thumb.height <= 0 {
            return;
        }
        if t == OCEAN_THEME {
            MetalUtils::draw_gradient(
                g,
                thumb,
                h,
                [0.3, 0.],
                [0xffdde8f3, t.white, t.secondary[1]],
            );
            let x = thumb.x + thumb.width / 2;
            let y = thumb.y + thumb.height / 2;
            if thumb.width.min(thumb.height) > 8 {
                for i in [-2, 0, 2] {
                    if h {
                        g.line(t.primary[0], x + i, y - 3, x + i, y + 3)
                    } else {
                        g.line(t.primary[0], x - 3, y + i, x + 3, y + i)
                    }
                }
            }
        } else {
            g.fill(t.primary[2], thumb);
            MetalBumps {
                size: Dimension::new(thumb.width - 6, thumb.height - 6),
                top: t.white,
                shadow: t.primary[0],
                background: None,
            }
            .paint_icon(None, g, thumb.x + 3, thumb.y + 3)
        }
        g.stroke(t.primary[0], thumb, 1., 0)
    }
    fn preferred_size(&self, c: &JScrollBar) -> Option<Dimension> {
        Some(Self::preferred_dimensions(
            self.base.button_size,
            c.orientation == Orientation::Horizontal,
        ))
    }
}
impl ScrollBarUI<JScrollBar> for MetalScrollBarUI {}
pub struct MetalSliderUI {
    pub base: BasicSliderUI,
    pub theme: MetalTheme,
    pub filled: bool,
    pub focused: bool,
}
impl MetalSliderUI {
    pub fn new(theme: MetalTheme, track: Rect) -> Self {
        Self {
            base: BasicSliderUI {
                track,
                thumb_size: Dimension::new(15, 16),
                ..Default::default()
            },
            theme,
            filled: theme == OCEAN_THEME,
            focused: false,
        }
    }
}
impl ComponentUI<JSlider> for MetalSliderUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSlider) {
        let t = self.theme;
        let h = c.orientation == Orientation::Horizontal;
        let r = self.base.track;
        let enabled = !c.component.disabled;
        if c.paint_track {
            let track = if h {
                Rect::new(r.x, r.y + r.height / 2 - 3, r.width, 6)
            } else {
                Rect::new(r.x + r.width / 2 - 3, r.y, 6, r.height)
            };
            g.fill(t.secondary[2], track);
            if self.filled {
                let p = self.base.position_for_value(c, c.value());
                let q = self.base.position_for_value(c, c.model.state().min);
                let fill = if h {
                    Rect::new(p.min(q), track.y, p.abs_diff(q) as i32, track.height)
                } else {
                    Rect::new(track.x, p.min(q), track.width, p.abs_diff(q) as i32)
                };
                g.fill(
                    if enabled {
                        t.primary[1]
                    } else {
                        t.secondary[1]
                    },
                    fill,
                )
            }
            g.stroke(
                if enabled {
                    t.secondary[0]
                } else {
                    t.secondary[1]
                },
                track,
                1.,
                0,
            )
        }
        self.base.paint_ticks_and_labels(g, c);
        let thumb = self.base.thumb(c);
        let state = ButtonState {
            enabled,
            armed: self.focused,
            selected: false,
            pressed: false,
            rollover: false,
            mnemonic: 0,
        };
        let kind = if h {
            MetalIconFactory::HorizontalThumb
        } else {
            MetalIconFactory::VerticalThumb
        };
        kind.icon(t, state, c.component.right_to_left)
            .paint_icon(None, g, thumb.x, thumb.y)
    }
    fn preferred_size(&self, c: &JSlider) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
}
impl SliderUI<JSlider> for MetalSliderUI {}
pub struct MetalProgressBarUI {
    pub base: BasicProgressBarUI,
    pub theme: MetalTheme,
}
impl ComponentUI<JProgressBar> for MetalProgressBarUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JProgressBar) {
        self.base.paint(g, c);
        if !c.border_painted {
            return;
        }
        let r = compute_interior_area(&c.component);
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        let part = self.base.filled_area(c);
        let dark = self.theme.primary[0];
        let shadow = self.theme.secondary[1];
        let horizontal = c.orientation == Orientation::Horizontal;
        let full = !c.indeterminate && c.percent_complete() == 1.;
        let left = full
            || (!c.indeterminate && horizontal && !c.component.right_to_left && part.width > 0);
        g.line(
            if full { dark } else { shadow },
            r.x,
            r.y,
            r.x + r.width - 1,
            r.y,
        );
        g.line(
            if left { dark } else { shadow },
            r.x,
            r.y,
            r.x,
            r.y + r.height - 1,
        );
        if horizontal && part.width > 0 {
            g.line(dark, part.x, r.y, part.x + part.width - 1, r.y)
        } else if !horizontal && part.height > 0 {
            g.line(dark, r.x, part.y, r.x, part.y + part.height - 1)
        }
    }
    fn preferred_size(&self, c: &JProgressBar) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
}
impl ProgressBarUI<JProgressBar> for MetalProgressBarUI {}
pub struct MetalScrollPaneUI {
    pub base: BasicScrollPaneUI,
}
impl ComponentUI<JScrollPane> for MetalScrollPaneUI {
    fn install_ui(&self, c: &mut JScrollPane) {
        for b in [&mut c.vertical, &mut c.horizontal] {
            b.component
                .put_client_property("JScrollBar.isFreeStanding".into(), Some(false))
        }
    }
    fn uninstall_ui(&self, c: &mut JScrollPane) {
        for b in [&mut c.vertical, &mut c.horizontal] {
            b.component
                .client_properties
                .remove("JScrollBar.isFreeStanding");
        }
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JScrollPane) {
        self.base.paint(g, c)
    }
}
impl ScrollPaneUI<JScrollPane> for MetalScrollPaneUI {}
