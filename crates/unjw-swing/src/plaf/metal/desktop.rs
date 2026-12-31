use super::*;
use crate::{
    border::{Border, Insets},
    desktop::{JInternalFrame, JRootPane, WindowDecorationStyle},
    graphics::Icon,
    panes::Point,
    plaf::{
        DesktopIconUI, InternalFrameUI, RootPaneUI,
        basic::{FrameCommand, JDesktopIcon},
    },
    utilities::clip_string,
};

pub struct MetalTitlePane<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub theme: MetalTheme,
}
impl MetalTitlePane<'_> {
    pub fn height(&self) -> i32 {
        (self.metrics.height() + 7).max(23)
    }
    pub fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        title: &str,
        active: bool,
        rtl: bool,
        commands: &[FrameCommand],
    ) {
        let t = self.theme;
        let colors = if active { t.primary } else { t.secondary };
        if t == OCEAN_THEME {
            MetalUtils::draw_gradient(
                g,
                r,
                true,
                [0.3, 0.],
                [
                    if active { 0xffdde8f3 } else { 0xffeeeeee },
                    t.white,
                    colors[1],
                ],
            )
        } else {
            g.fill(colors[2], r)
        }
        let y = r.y + (r.height - 16) / 2;
        let state = crate::DefaultButtonModel::default().state();
        for (i, cmd) in commands.iter().enumerate() {
            let offset = 4 + 18 * i as i32;
            let x = if rtl {
                r.x + offset
            } else {
                r.x + r.width - offset - 16
            };
            let icon = match cmd {
                FrameCommand::Close => MetalIconFactory::Close(16),
                FrameCommand::Restore => MetalIconFactory::Restore(16),
                FrameCommand::Minimize => MetalIconFactory::Minimize(16),
                FrameCommand::Maximize => MetalIconFactory::Maximize(16),
                _ => continue,
            };
            icon.icon(t, state, rtl).paint_icon(None, g, x, y)
        }
        let available = (r.width - 12 - 18 * commands.len() as i32).max(0);
        let text = clip_string(self.metrics, title, available);
        let w = self.metrics.width(&text);
        let x = if rtl { r.x + r.width - 6 - w } else { r.x + 6 };
        g.label(&text, t.black, Rect::new(x, r.y, w, r.height));
        let size = Dimension::new(available - w - 10, r.height - 6);
        let left = if rtl { x - size.width - 5 } else { x + w + 5 };
        MetalBumps {
            size,
            top: t.white,
            shadow: colors[0],
            background: None,
        }
        .paint_icon(None, g, left, r.y + 3);
        g.line(
            colors[0],
            r.x,
            r.y + r.height - 1,
            r.x + r.width - 1,
            r.y + r.height - 1,
        )
    }
}
pub struct MetalInternalFrameTitlePane<'a> {
    pub title: MetalTitlePane<'a>,
    pub palette: bool,
}
impl MetalInternalFrameTitlePane<'_> {
    pub fn commands(&self, c: &JInternalFrame) -> Vec<FrameCommand> {
        let mut commands = vec![];
        if c.closable {
            commands.push(FrameCommand::Close)
        }
        if !self.palette {
            if c.maximizable {
                commands.push(if c.is_maximum() {
                    FrameCommand::Restore
                } else {
                    FrameCommand::Maximize
                })
            }
            if c.iconifiable {
                commands.push(if c.is_icon() {
                    FrameCommand::Restore
                } else {
                    FrameCommand::Minimize
                })
            }
        }
        commands
    }
    pub fn height(&self) -> i32 {
        if self.palette {
            11
        } else {
            self.title.height()
        }
    }
    pub fn paint(&self, g: &mut dyn Graphics, c: &JInternalFrame, r: Rect) {
        if self.palette {
            let t = self.title.theme;
            g.fill(t.primary[1], r);
            let rtl = c.component.right_to_left;
            let n = if c.closable { 11 } else { 0 };
            MetalBumps {
                size: Dimension::new(r.width - n - 4, r.height - 2),
                top: t.white,
                shadow: t.primary[0],
                background: None,
            }
            .paint_icon(None, g, r.x + 2 + if rtl { n } else { 0 }, r.y + 1);
            if c.closable {
                let x = if rtl { r.x + 1 } else { r.x + r.width - 10 };
                g.line(t.black, x, r.y + 2, x + 6, r.y + 8);
                g.line(t.black, x, r.y + 8, x + 6, r.y + 2)
            }
        } else {
            self.title.paint(
                g,
                r,
                &c.title,
                c.is_selected(),
                c.component.right_to_left,
                &self.commands(c),
            )
        }
    }
}
pub struct MetalInternalFrameUI<'a> {
    pub title: MetalInternalFrameTitlePane<'a>,
}
impl MetalInternalFrameUI<'_> {
    pub fn border(&self, c: &JInternalFrame) -> MetalBorders {
        MetalBorders::new(
            self.title.title.theme,
            if self.title.palette {
                MetalBorderKind::Palette
            } else {
                MetalBorderKind::Frame {
                    active: c.is_selected(),
                    resizable: c.is_resizable(),
                }
            },
        )
    }
}
impl ComponentUI<JInternalFrame> for MetalInternalFrameUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JInternalFrame) {
        let b = self.border(c);
        let r = Rect::new(0, 0, c.bounds.width, c.bounds.height);
        b.paint(g, r);
        let mut title = b.interior(r);
        title.height = self.title.height();
        self.title.paint(g, c, title)
    }
    fn minimum_size(&self, c: &JInternalFrame) -> Option<Dimension> {
        let i = self.border(c).insets();
        let w =
            18 * self.title.commands(c).len() as i32 + self.title.title.metrics.width("...") + 12;
        Some(Dimension::new(
            i.left + w + i.right,
            i.top + self.title.height() + i.bottom,
        ))
    }
}
impl InternalFrameUI<JInternalFrame> for MetalInternalFrameUI<'_> {}
pub struct MetalDesktopIconUI<'a> {
    pub title: MetalTitlePane<'a>,
    pub width: i32,
}
impl ComponentUI<JDesktopIcon> for MetalDesktopIconUI<'_> {
    fn preferred_size(&self, c: &JDesktopIcon) -> Option<Dimension> {
        let i = c.component.insets();
        Some(Dimension::new(
            self.width,
            self.title.height() + i.top + i.bottom,
        ))
    }
    fn minimum_size(&self, c: &JDesktopIcon) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: &JDesktopIcon) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JDesktopIcon) {
        let f = c.frame.borrow();
        let t = self.title.theme;
        let r = compute_interior_area(&c.component);
        let rtl = c.component.right_to_left;
        MetalBumps {
            size: Dimension::new(8, r.height - 4),
            top: t.white,
            shadow: t.secondary[0],
            background: None,
        }
        .paint_icon(
            None,
            g,
            if rtl { r.x + r.width - 9 } else { r.x + 1 },
            r.y + 2,
        );
        let button = Rect::new(r.x + if rtl { 0 } else { 10 }, r.y, r.width - 10, r.height);
        MetalUtils::draw_flush_3d_border(g, t, button);
        g.label(&f.title, t.black, Insets::uniform(3).interior(button))
    }
}
impl DesktopIconUI<JDesktopIcon> for MetalDesktopIconUI<'_> {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowDrag {
    Move,
    Resize(i32, i32),
}
impl WindowDrag {
    pub fn bounds(self, mut r: Rect, delta: Point, min: Dimension) -> Rect {
        let Self::Resize(x, y) = self else {
            r.x += delta.x;
            r.y += delta.y;
            return r;
        };
        let w = (r.width + x * delta.x).max(min.width);
        let h = (r.height + y * delta.y).max(min.height);
        if x < 0 {
            r.x += r.width - w
        }
        if y < 0 {
            r.y += r.height - h
        }
        if x != 0 {
            r.width = w
        }
        if y != 0 {
            r.height = h
        }
        r
    }
}
pub struct MetalRootPaneUI<'a> {
    pub title: MetalTitlePane<'a>,
    pub text: String,
    pub active: bool,
    pub maximized: bool,
    pub resizable: bool,
}
impl MetalRootPaneUI<'_> {
    pub fn drag_at(&self, size: Dimension, p: Point) -> Option<WindowDrag> {
        if p.x < 0 || p.y < 0 || p.x >= size.width || p.y >= size.height || self.maximized {
            return None;
        }
        let direction = |n, total, threshold| {
            if n < threshold {
                -1
            } else if n >= total - threshold {
                1
            } else {
                0
            }
        };
        if self.resizable
            && (direction(p.x, size.width, 5) != 0 || direction(p.y, size.height, 5) != 0)
        {
            return Some(WindowDrag::Resize(
                direction(p.x, size.width, 16),
                direction(p.y, size.height, 16),
            ));
        }
        (p.y >= 5 && p.y < self.title.height() + 4 && p.x >= 5 && p.x < size.width - 5)
            .then_some(WindowDrag::Move)
    }
}
impl<C> ComponentUI<JRootPane<C>> for MetalRootPaneUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JRootPane<C>) {
        use WindowDecorationStyle::*;
        if c.decoration_style == None {
            return;
        }
        let size = c.size();
        let mut area = Rect::new(0, 0, size.width, size.height);
        if !self.maximized {
            let kind = match c.decoration_style {
                ErrorDialog => MetalBorderKind::OptionDialog {
                    color: Some(0xff993333),
                },
                QuestionDialog => MetalBorderKind::OptionDialog {
                    color: Some(0xff336633),
                },
                WarningDialog => MetalBorderKind::OptionDialog {
                    color: Some(0xff996633),
                },
                _ => MetalBorderKind::Frame {
                    active: self.active,
                    resizable: self.resizable,
                },
            };
            let b = MetalBorders::new(self.title.theme, kind);
            b.paint(g, area);
            area = b.interior(area)
        }
        area.height = self.title.height();
        let mut commands = vec![FrameCommand::Close];
        if c.decoration_style == Frame {
            if self.resizable {
                commands.push(if self.maximized {
                    FrameCommand::Restore
                } else {
                    FrameCommand::Maximize
                })
            }
            commands.push(FrameCommand::Minimize)
        }
        self.title.paint(
            g,
            area,
            &self.text,
            self.active,
            c.component.right_to_left,
            &commands,
        )
    }
}
impl<C> RootPaneUI<JRootPane<C>> for MetalRootPaneUI<'_> {}
