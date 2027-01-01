use super::*;
use crate::{
    border::{Border, Insets},
    graphics::Icon,
};
#[derive(Clone, Copy, Debug)]
pub enum MetalBorderKind {
    Flush {
        enabled: bool,
    },
    TextField {
        enabled: bool,
        editable: bool,
    },
    Button {
        state: ButtonState,
        default: bool,
        toggle: bool,
        toolbar: bool,
        rollover_only: bool,
    },
    MenuBar {
        adjacent_toolbar: bool,
    },
    MenuItem {
        top_level: bool,
        active: bool,
    },
    PopupMenu,
    ToolBar {
        horizontal: bool,
        floatable: bool,
        rtl: bool,
    },
    ScrollPane {
        row_header_width: i32,
        column_header_height: i32,
    },
    TableHeader,
    Frame {
        active: bool,
        resizable: bool,
    },
    Palette,
    OptionDialog {
        color: Option<u32>,
    },
}
use MetalBorderKind::*;
pub struct MetalBorders {
    pub theme: MetalTheme,
    pub kind: MetalBorderKind,
    pub margin: Insets,
}
impl MetalBorders {
    pub fn new(theme: MetalTheme, kind: MetalBorderKind) -> Self {
        Self {
            theme,
            kind,
            margin: Insets::default(),
        }
    }
    pub fn button(
        theme: MetalTheme,
        button: &AbstractButton,
        toggle: bool,
        default: bool,
        toolbar: bool,
    ) -> Self {
        Self {
            theme,
            kind: Button {
                state: button.model.borrow().state(),
                toggle,
                default,
                toolbar,
                rollover_only: false,
            },
            margin: button.margin,
        }
    }
    fn button_edge(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        state: ButtonState,
        default: bool,
        toggle: bool,
        toolbar: bool,
    ) {
        let t = self.theme;
        let [dark, shadow, _] = t.secondary;
        let stroke = |g: &mut dyn Graphics, offset, color| {
            g.stroke(color, Insets::uniform(offset).interior(r), 1., 0)
        };
        if !state.enabled {
            let disabled = if t == OCEAN_THEME { 0xff999999 } else { shadow };
            if toolbar && t == OCEAN_THEME {
                g.stroke(
                    0xffcccccc,
                    Rect::new(r.x, r.y, r.width - 1, r.height - 1),
                    1.,
                    0,
                );
            } else {
                stroke(g, 0, disabled);
                if default {
                    stroke(g, 1, disabled)
                }
            }
            return;
        }
        let (x, y, w, h) = (r.x, r.y, r.width, r.height);
        if t == OCEAN_THEME {
            if toggle && !state.armed {
                stroke(g, 0, dark)
            } else if toolbar {
                if state.pressed || state.selected || state.rollover {
                    g.fill(t.white, Rect::new(x + 1, y + h - 1, w - 1, 1));
                    g.fill(t.white, Rect::new(x + w - 1, y + 1, 1, h - 1));
                } else {
                    g.stroke(t.white, Rect::new(x + 1, y + 1, w - 1, h - 1), 1., 0);
                }
                g.stroke(
                    if state.pressed || state.selected || state.rollover {
                        dark
                    } else {
                        0xff999999
                    },
                    Rect::new(x, y, w - 1, h - 1),
                    1.,
                    0,
                );
                if state.pressed {
                    g.fill(dark, Rect::new(x + 1, y + 1, w - 3, 1))
                }
            } else if default {
                stroke(g, 0, dark);
                stroke(g, 1, dark)
            } else if state.pressed {
                g.fill(dark, Rect::new(x, y, w, 2));
                g.fill(dark, Rect::new(x, y + 2, 2, h - 2));
                g.fill(dark, Rect::new(x + w - 1, y + 1, 1, h - 1));
                g.fill(dark, Rect::new(x + 1, y + h - 1, w - 2, 1))
            } else if state.rollover {
                stroke(g, 0, t.primary[2]);
                stroke(g, 2, t.primary[2]);
                stroke(g, 1, dark)
            } else {
                stroke(g, 0, dark)
            }
        } else {
            let area = if default {
                stroke(g, 0, dark);
                Insets::uniform(1).interior(r)
            } else {
                r
            };
            if state.pressed && state.armed {
                MetalUtils::draw_pressed_3d_border(g, t, area)
            } else {
                MetalUtils::draw_flush_3d_border(g, t, area);
                if toggle && state.selected {
                    g.line(shadow, x + 1, y + 1, x + 1, y + h - 2);
                    g.line(shadow, x + 1, y + 1, x + w - 2, y + 1);
                    g.line(t.secondary[2], x + 1, y + h - 2, x + w - 2, y + h - 2);
                    g.line(t.secondary[2], x + w - 2, y + 1, x + w - 2, y + h - 2)
                }
            }
        }
    }
}
impl Border for MetalBorders {
    fn insets(&self) -> Insets {
        let ocean = self.theme == OCEAN_THEME;
        let base = match self.kind {
            Button { .. } | OptionDialog { .. } => Insets::uniform(3),
            Palette => Insets::uniform(1),
            Frame { .. } => Insets::uniform(4),
            MenuBar { .. } => Insets {
                top: if ocean { 0 } else { 1 },
                bottom: if ocean { 2 } else { 1 },
                ..Default::default()
            },
            PopupMenu => Insets {
                top: 3,
                left: 1,
                bottom: 2,
                right: 1,
            },
            ScrollPane { .. } => Insets {
                top: 1,
                left: 1,
                bottom: 2,
                right: 2,
            },
            ToolBar {
                horizontal,
                floatable,
                rtl,
            } => {
                let mut i = if ocean {
                    Insets {
                        top: 1,
                        left: 2,
                        right: 2,
                        bottom: 3,
                    }
                } else {
                    Insets::uniform(2)
                };
                if floatable {
                    if !horizontal {
                        i.top = 16
                    } else if rtl {
                        i.right = 16
                    } else {
                        i.left = 16
                    }
                }
                i
            }
            _ => Insets::uniform(2),
        };
        base + self.margin
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        let t = self.theme;
        let [dark, shadow, control] = t.secondary;
        let (x, y, w, h) = (r.x, r.y, r.width, r.height);
        if w <= 0 || h <= 0 {
            return;
        }
        let (u, v) = (x + w - 1, y + h - 1);
        match self.kind {
            Flush { enabled: true }
            | TextField {
                enabled: true,
                editable: true,
            } => MetalUtils::draw_flush_3d_border(g, t, r),
            Flush { .. } | TextField { .. } => g.stroke(shadow, r, 1., 0),
            Button {
                state,
                default,
                toggle,
                toolbar,
                rollover_only,
            } => {
                if !rollover_only || (state.rollover && (!state.pressed || state.armed)) {
                    self.button_edge(g, r, state, default, toggle, toolbar)
                }
            }
            MenuBar { adjacent_toolbar } => {
                if t == OCEAN_THEME {
                    if !adjacent_toolbar {
                        g.line(control, x, v - 1, u, v - 1);
                        g.line(0xffcccccc, x, v, u, v)
                    }
                } else {
                    g.line(shadow, x, v, u, v)
                }
            }
            MenuItem { active, top_level } => {
                if active && top_level {
                    g.line(dark, x, y, u - 1, y);
                    g.line(dark, x, y, x, v);
                    g.line(dark, u - 1, y + 2, u - 1, v);
                    g.line(t.white, u, y + 1, u, v);
                    g.line(control, u, y, u, y)
                } else if active {
                    g.line(t.primary[0], x, y, u, y);
                    g.line(t.white, x, v, u, v)
                } else {
                    g.line(t.white, x, y, x, v)
                }
            }
            PopupMenu => {
                g.stroke(t.primary[0], r, 1., 0);
                g.line(t.white, x + 1, y + 1, u - 1, y + 1);
                g.line(t.white, x + 1, y + 2, x + 1, y + 2);
                g.line(t.white, x + 1, v - 1, x + 1, v - 1)
            }
            ToolBar {
                horizontal,
                floatable,
                rtl,
            } => {
                if floatable {
                    let size = if horizontal {
                        Dimension::new(10, h - 4)
                    } else {
                        Dimension::new(w - 4, 10)
                    };
                    MetalBumps {
                        size,
                        top: t.white,
                        shadow: dark,
                        background: Some(control),
                    }
                    .paint_icon(
                        None,
                        g,
                        if horizontal && rtl { u - 11 } else { x + 2 },
                        if horizontal && t == OCEAN_THEME {
                            y + 1
                        } else {
                            y + 2
                        },
                    )
                }
                if horizontal && t == OCEAN_THEME {
                    g.line(control, x, v - 1, u, v - 1);
                    g.line(0xffcccccc, x, v, u, v)
                }
            }
            ScrollPane {
                row_header_width,
                column_header_height,
            } => {
                g.stroke(dark, Rect::new(x, y, w - 1, h - 1), 1., 0);
                g.line(t.white, u, y + 1, u, v);
                g.line(t.white, x + 1, v, u, v);
                let a = x + 1 + row_header_width;
                let b = y + 2 + column_header_height;
                g.line(control, u - 1, b, u - 1, b);
                g.line(control, a, v - 1, a, v - 1)
            }
            TableHeader => {
                g.line(dark, u, y, u, v);
                g.line(dark, x, v, u, v);
                g.line(t.white, x, y, u - 1, y);
                g.line(t.white, x, y, x, v - 1)
            }
            Frame { active, resizable } => {
                let colors = if active { t.primary } else { t.secondary };
                for i in 0..4 {
                    g.stroke(colors[0], Insets::uniform(i).interior(r), 1., 0)
                }
                if resizable {
                    for edge in [x + 14, u - 14] {
                        g.line(colors[1], edge, y, edge, y + 3);
                        g.line(colors[1], edge, v - 3, edge, v)
                    }
                    for edge in [y + 14, v - 14] {
                        g.line(colors[1], x, edge, x + 3, edge);
                        g.line(colors[1], u - 3, edge, u, edge)
                    }
                }
            }
            Palette | OptionDialog { .. } => {
                let (color, depth) = match self.kind {
                    OptionDialog { color } => (color.unwrap_or(t.primary[0]), 2),
                    _ => (t.primary[0], 1),
                };
                g.line(color, x + 1, y, u - 1, y);
                g.line(color, x, y + 1, x, v - 1);
                g.line(color, u, y + 1, u, v - 1);
                g.line(color, x + 1, v, u - 1, v);
                for i in 1..=depth {
                    g.stroke(color, Insets::uniform(i).interior(r), 1., 0);
                }
            }
        }
    }
}
