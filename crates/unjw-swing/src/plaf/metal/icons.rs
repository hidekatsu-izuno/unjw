use super::*;
use crate::graphics::Icon;
pub struct MetalBumps {
    pub size: Dimension,
    pub top: u32,
    pub shadow: u32,
    pub background: Option<u32>,
}
impl Icon for MetalBumps {
    fn icon_width(&self) -> i32 {
        self.size.width.max(0) / 2 * 2
    }
    fn icon_height(&self) -> i32 {
        self.size.height.max(0) / 2 * 2
    }
    fn paint_icon(&self, _: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32) {
        let (w, h) = (self.icon_width(), self.icon_height());
        if let Some(color) = self.background {
            g.fill(color, Rect::new(x, y, w, h))
        }
        for row in (0..h).step_by(2) {
            for col in (row % 4..w).step_by(4) {
                g.fill(self.top, Rect::new(x + col, y + row, 1, 1));
                g.fill(self.shadow, Rect::new(x + col + 1, y + row + 1, 1, 1))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MetalIconFactory {
    Details,
    HomeFolder,
    List,
    NewFolder,
    UpFolder,
    Restore(i32),
    Close(i32),
    FrameMenu,
    Maximize(i32),
    Minimize(i32),
    RadioButton,
    CheckBox,
    Computer,
    FloppyDrive,
    Folder,
    HardDrive,
    Leaf,
    TreeControl(bool),
    MenuArrow,
    MenuItemArrow,
    CheckBoxMenuItem,
    RadioButtonMenuItem,
    HorizontalThumb,
    VerticalThumb,
}
pub struct MetalIcon {
    pub kind: MetalIconFactory,
    pub theme: MetalTheme,
    pub state: ButtonState,
    pub rtl: bool,
}
impl MetalIconFactory {
    pub fn icon(self, theme: MetalTheme, state: ButtonState, rtl: bool) -> MetalIcon {
        MetalIcon {
            kind: self,
            theme,
            state,
            rtl,
        }
    }
    pub fn dimensions(self) -> Dimension {
        use MetalIconFactory::*;
        let (w, h) = match self {
            Details | HomeFolder | List | NewFolder | UpFolder | TreeControl(_) => (18, 18),
            Restore(s) | Close(s) | Maximize(s) | Minimize(s) => (s, s),
            CheckBox | RadioButton => (13, 13),
            Folder => (16, 18),
            Leaf => (16, 20),
            MenuArrow | MenuItemArrow => (4, 8),
            CheckBoxMenuItem | RadioButtonMenuItem => (10, 10),
            HorizontalThumb => (15, 16),
            VerticalThumb => (16, 15),
            _ => (16, 16),
        };
        Dimension::new(w, h)
    }
}
impl Icon for MetalIcon {
    fn icon_width(&self) -> i32 {
        self.kind.dimensions().width
    }
    fn icon_height(&self) -> i32 {
        self.kind.dimensions().height
    }
    fn paint_icon(&self, _: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32) {
        use MetalIconFactory::*;
        let t = self.theme;
        let s = self.state;
        let w = self.icon_width();
        let h = self.icon_height();
        let ink = if !s.enabled {
            t.control_disabled()
        } else if s.armed || s.selected {
            t.menu_selected_foreground()
        } else {
            t.black
        };
        let [dark, shade, face] = t.primary;
        let r = |i, j, width, height| Rect::new(x + i, y + j, width, height);
        let outline = |g: &mut dyn Graphics, b: Rect, bg| {
            g.fill(bg, b);
            g.stroke(dark, b, 1., 0)
        };
        match self.kind {
            CheckBox => MetalCheckBoxIcon { theme: t }.paint_icon(g, s, false, x, y),
            MenuItemArrow => {}
            MenuArrow => {
                for i in 0..4 {
                    let px = x + if self.rtl { 3 - i } else { i };
                    g.line(ink, px, y + i, px, y + 7 - i)
                }
            }
            RadioButton | RadioButtonMenuItem => {
                let n = if self.kind == RadioButton { 13 } else { 10 };
                let bg = if s.pressed && s.armed { shade } else { t.white };
                g.stroke(
                    if s.enabled { dark } else { ink },
                    r(1, 1, n - 2, n - 2),
                    1.,
                    n / 2,
                );
                g.stroke(bg, r(2, 2, n - 4, n - 4), 1., n / 2);
                if s.selected {
                    let mid = n / 2;
                    for (i, d) in [1, 2, 2, 2, 1].into_iter().enumerate() {
                        let j = y + mid - 2 + i as i32;
                        g.line(ink, x + mid - d, j, x + mid + d, j)
                    }
                }
            }
            CheckBoxMenuItem => {
                g.stroke(ink, r(0, 0, 9, 9), 1., 0);
                if s.selected {
                    for i in 0..2 {
                        g.line(ink, x + 2, y + 4 + i, x + 4, y + 6 + i);
                        g.line(ink, x + 4, y + 6 + i, x + 8, y + 2 + i)
                    }
                }
            }
            TreeControl(collapsed) => {
                outline(g, r(4, 4, 10, 10), face);
                g.line(t.white, x + 5, y + 5, x + 12, y + 5);
                g.line(ink, x + 6, y + 9, x + 12, y + 9);
                if collapsed {
                    g.line(ink, x + 9, y + 6, x + 9, y + 12);
                    if self.rtl {
                        g.line(dark, x, y + 9, x + 3, y + 9)
                    } else {
                        g.line(dark, x + 14, y + 9, x + 17, y + 9)
                    }
                } else {
                    g.line(dark, x + 9, y + 14, x + 9, y + 17)
                }
            }
            Folder | NewFolder | UpFolder => {
                let shift = if self.kind == Folder { -1 } else { 0 };
                outline(g, r(1, 3 + shift, 7, 5), shade);
                outline(g, r(0, 5 + shift, 16, 10), face);
                g.line(t.white, x + 1, y + 6 + shift, x + 14, y + 6 + shift);
                if self.kind == NewFolder {
                    g.fill(ink, r(12, 9, 2, 9));
                    g.fill(ink, r(9, 12, 8, 2))
                }
                if self.kind == UpFolder {
                    g.fill(ink, r(9, 4, 3, 8));
                    for i in 0..5 {
                        g.line(ink, x + 10 - i, y + i, x + 10 + i, y + i)
                    }
                }
            }
            Leaf => {
                outline(g, r(2, 2, 12, 16), t.white);
                g.fill(face, r(9, 2, 5, 5));
                g.line(dark, x + 9, y + 2, x + 13, y + 6);
                for i in [9, 11, 13] {
                    g.line(shade, x + 4, y + i, x + 11, y + i)
                }
            }
            Computer => {
                outline(g, r(0, 0, 16, 12), face);
                outline(g, r(2, 2, 12, 8), t.white);
                g.fill(dark, r(6, 12, 4, 2));
                g.fill(shade, r(2, 14, 12, 2))
            }
            FloppyDrive => {
                outline(g, r(1, 1, 14, 14), shade);
                outline(g, r(4, 1, 8, 6), t.white);
                g.fill(dark, r(9, 2, 2, 4));
                outline(g, r(3, 9, 10, 6), t.white)
            }
            HardDrive => {
                for y0 in [2, 7, 12] {
                    outline(g, r(0, y0, 16, 4), face);
                    g.fill(ink, r(2, y0 + 1, 2, 2));
                    g.fill(dark, r(7, y0 + 2, 7, 1))
                }
            }
            Details | List => {
                for j in [1, 7, 13] {
                    outline(g, r(1, j, 4, 4), face);
                    if self.kind == List {
                        outline(g, r(10, j, 4, 4), face)
                    } else {
                        g.line(ink, x + 7, y + j + 1, x + 16, y + j + 1);
                        g.line(shade, x + 7, y + j + 3, x + 13, y + j + 3)
                    }
                }
            }
            HomeFolder => {
                outline(g, r(3, 7, 12, 10), face);
                g.fill(dark, r(7, 10, 4, 7));
                for i in 0..9 {
                    g.line(dark, x + 9 - i, y + i, x + 9 + i, y + i)
                }
            }
            FrameMenu | Restore(_) | Minimize(_) | Maximize(_) | Close(_) => {
                outline(
                    g,
                    r(0, 0, w, h),
                    if s.pressed && s.armed { shade } else { face },
                );
                let n = w - 5;
                match self.kind {
                    Close(_) => {
                        for i in 0..2 {
                            g.line(ink, x + 4 + i, y + 4, x + n + i, y + n);
                            g.line(ink, x + n + i, y + 4, x + 4 + i, y + n)
                        }
                    }
                    Minimize(_) => g.fill(ink, r(3, h - 6, w - 6, 2)),
                    Restore(_) => {
                        outline(g, r(5, 3, w - 8, h - 8), face);
                        outline(g, r(3, 5, w - 8, h - 8), t.white)
                    }
                    _ => {
                        outline(g, r(3, 3, w - 6, h - 6), t.white);
                        g.fill(dark, r(3, 3, w - 6, 3))
                    }
                }
            }
            HorizontalThumb | VerticalThumb => {
                let horizontal = self.kind == HorizontalThumb;
                let bg = if s.enabled && s.armed {
                    face
                } else {
                    t.secondary[2]
                };
                for i in 0..16 {
                    let d = (i - 8).max(0);
                    let b = if horizontal {
                        r(d, i, 15 - 2 * d, 1)
                    } else {
                        r(if self.rtl { 15 - i } else { i }, d, 1, 15 - 2 * d)
                    };
                    g.fill(bg, b);
                    g.fill(ink, Rect::new(b.x, b.y, 1, 1));
                    g.fill(ink, Rect::new(b.x + b.width - 1, b.y + b.height - 1, 1, 1))
                }
                MetalBumps {
                    size: Dimension::new(
                        if horizontal { 10 } else { 6 },
                        if horizontal { 6 } else { 10 },
                    ),
                    top: t.white,
                    shadow: t.secondary[0],
                    background: None,
                }
                .paint_icon(None, g, x + 3, y + 3)
            }
        }
    }
}
