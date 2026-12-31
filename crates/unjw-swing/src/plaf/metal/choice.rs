use super::*;
use crate::{
    border::{Border, Insets},
    cells::{BasicComboBoxEditor, ComboBoxEditor},
    choice::JComboBox,
    plaf::{ComboBoxUI, basic::BasicComboBoxUI},
};
#[derive(Default)]
pub struct MetalComboBoxEditor(pub BasicComboBoxEditor);
impl MetalComboBoxEditor {
    pub const BORDER: Insets = Insets {
        top: 2,
        left: 2,
        bottom: 2,
        right: 0,
    };
    pub fn editor_size(mut size: Dimension) -> Dimension {
        size.height += 4;
        size
    }
}
impl ComboBoxEditor<Vec<u16>> for MetalComboBoxEditor {
    fn set_item(&mut self, item: Option<Vec<u16>>) {
        self.0.set_item(item)
    }
    fn item(&self) -> Option<Vec<u16>> {
        self.0.item()
    }
    fn select_all(&mut self) {
        self.0.select_all()
    }
}
pub struct MetalComboBoxButton {
    pub state: ButtonState,
    pub margin: Insets,
    pub theme: MetalTheme,
    pub focused: bool,
}
impl MetalComboBoxButton {
    pub fn new(theme: MetalTheme) -> Self {
        Self {
            theme,
            margin: Insets {
                top: 0,
                left: 1,
                bottom: 1,
                right: 3,
            },
            state: crate::DefaultButtonModel::default().state(),
            focused: false,
        }
    }
    pub fn insets(&self) -> Insets {
        Insets::uniform(3) + self.margin
    }
    pub fn minimum_size(&self) -> Dimension {
        let i = self.insets();
        Dimension::new(10 + i.left + i.right, 5 + i.top + i.bottom)
    }
    pub fn paint(&self, g: &mut dyn Graphics, r: Rect, enabled: bool, rtl: bool, icon_only: bool) {
        let mut state = self.state;
        state.enabled = enabled;
        let t = self.theme;
        if state.pressed && state.armed && enabled {
            g.fill(t.primary[2], r)
        } else if t == OCEAN_THEME && enabled {
            MetalUtils::draw_gradient(g, r, true, [0.3, 0.], [0xffdde8f3, t.white, t.secondary[1]])
        } else {
            g.fill(t.secondary[2], r)
        }
        let i = self.insets();
        let inside = i.interior(r);
        let x = if icon_only {
            r.x + (r.width - 10) / 2
        } else if rtl {
            inside.x
        } else {
            inside.x + inside.width - 10
        };
        MetalComboBoxIcon { theme: t }.paint_icon(g, enabled, x, r.y + (r.height - 5) / 2);
        if self.focused && enabled && t != OCEAN_THEME {
            g.stroke(t.primary[1], inside, 1., 0)
        }
        MetalBorders::new(
            t,
            MetalBorderKind::Button {
                state,
                default: false,
                toggle: false,
                toolbar: false,
                rollover_only: false,
            },
        )
        .paint(g, r)
    }
}
pub struct MetalComboBoxUI<'a> {
    pub base: BasicComboBoxUI<'a>,
    pub button: MetalComboBoxButton,
}
impl MetalComboBoxUI<'_> {
    pub fn layout<T>(&self, c: &JComboBox<T>) -> (Rect, Rect) {
        let r = compute_interior_area(&c.component);
        let ocean = self.button.theme == OCEAN_THEME;
        let w = if ocean {
            self.button.minimum_size().width
        } else {
            r.height
        }
        .min(r.width)
        .max(0);
        let rtl = c.component.right_to_left;
        let arrow = if !ocean && !c.editable {
            r
        } else {
            Rect::new(if rtl { r.x } else { r.x + r.width - w }, r.y, w, r.height)
        };
        let mut value = Rect::new(if rtl { r.x + w } else { r.x }, r.y, r.width - w, r.height);
        if !c.editable {
            let mut i = self.button.insets();
            if rtl {
                i.left = 0
            } else {
                i.right = 0
            }
            value = i.interior(value)
        }
        (arrow, self.base.padding.interior(value))
    }
}
impl<T: ToString + PartialEq> ComponentUI<JComboBox<T>> for MetalComboBoxUI<'_> {
    fn preferred_size(&self, c: &JComboBox<T>) -> Option<Dimension> {
        let mut size = self.base.preferred_size(c)?;
        let margin = self.button.margin;
        if c.editable {
            size.width += margin.left + margin.right;
            size.height += margin.top + margin.bottom
        } else {
            let i = self.button.insets();
            let p = self.base.padding;
            size.width += i.right + self.button.minimum_size().width
                - self.base.metrics.height()
                - p.top
                - p.bottom;
            size.height += i.top + i.bottom
        }
        Some(size)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JComboBox<T>) {
        let (arrow, value) = self.layout(c);
        let t = self.button.theme;
        let enabled = !c.component.disabled;
        let icon_only = c.editable || t == OCEAN_THEME;
        self.button
            .paint(g, arrow, enabled, c.component.right_to_left, icon_only);
        if c.editable {
            return;
        }
        let selected = self.button.focused && !c.is_popup_visible();
        if icon_only {
            let color = if selected {
                t.primary[2]
            } else {
                c.component.background.unwrap_or(t.secondary[2])
            };
            g.fill(color, value)
        }
        if self.base.paint_renderer(g, c, value, selected) {
            return;
        }
        if let Some(text) = c.model.selected() {
            let color = if enabled {
                c.component.foreground.unwrap_or(t.black)
            } else {
                t.secondary[1]
            };
            crate::plaf::basic::BasicHTML::paint_cell(
                g,
                self.base.metrics,
                text.to_string(),
                color,
                value,
                c.component.right_to_left,
            )
        }
    }
}
impl<T: ToString + PartialEq> ComboBoxUI<JComboBox<T>> for MetalComboBoxUI<'_> {
    fn set_popup_visible(&self, c: &mut JComboBox<T>, visible: bool) {
        c.set_popup_visible(visible)
    }
    fn is_popup_visible(&self, c: &JComboBox<T>) -> bool {
        c.is_popup_visible()
    }
    fn is_focus_traversable(&self, c: &JComboBox<T>) -> bool {
        !c.editable
    }
}

use crate::{
    choice::{JTabbedPane, Placement},
    panes::Point,
    plaf::{TabbedPaneUI, basic::BasicTabbedPaneUI},
};
pub struct MetalTabbedPaneUI<'a> {
    pub base: BasicTabbedPaneUI<'a>,
    pub theme: MetalTheme,
    pub focused: bool,
}
impl<T> ComponentUI<JTabbedPane<T>> for MetalTabbedPaneUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTabbedPane<T>) {
        let t = self.theme;
        self.base.paint_tabs(g, c, |g, r, _, selected| {
            let color = if selected {
                self.base.selected_color
            } else {
                c.component.background.unwrap_or(t.secondary[2])
            };
            let horizontal = matches!(c.placement, Placement::Top | Placement::Bottom);
            let (w, h) = if horizontal {
                (r.width, r.height)
            } else {
                (r.height, r.width)
            };
            let point = |a: i32, b: i32| {
                let a = if horizontal && c.component.right_to_left {
                    w - 1 - a
                } else {
                    a
                };
                match c.placement {
                    Placement::Top => (r.x + a, r.y + b),
                    Placement::Bottom => (r.x + a, r.y + h - b - 1),
                    Placement::Left => (r.x + b, r.y + a),
                    Placement::Right => (r.x + h - b - 1, r.y + a),
                }
            };
            let line = |g: &mut dyn Graphics, color, a, b, u, v| {
                let (x, y) = point(a, b);
                let (x2, y2) = point(u, v);
                g.line(color, x, y, x2, y2)
            };
            if w < 8 || h < 8 {
                g.fill(color, r);
                return;
            }
            for j in 1..h {
                line(g, color, (6 - j).max(1), j, w - 2, j)
            }
            let edge = if selected && t == OCEAN_THEME {
                t.primary[0]
            } else {
                t.secondary[0]
            };
            line(g, edge, 0, h - 1, 0, 6);
            line(g, edge, 0, 6, 6, 0);
            line(g, edge, 6, 0, w - 1, 0);
            line(g, edge, w - 1, 0, w - 1, h - 1);
            line(g, t.white, 1, h - 1, 1, 6);
            line(g, t.white, 1, 6, 6, 1);
            line(g, t.white, 6, 1, w - 2, 1);
            if !selected {
                line(g, edge, 0, h - 1, w - 1, h - 1)
            }
            if selected && self.focused {
                g.stroke(t.primary[1], Insets::uniform(3).interior(r), 1., 0)
            }
        })
    }
}
impl<T> TabbedPaneUI<JTabbedPane<T>> for MetalTabbedPaneUI<'_> {
    fn tab_for_coordinate(&self, c: &JTabbedPane<T>, p: Point) -> Option<usize> {
        self.base.tab_for_coordinate(c, p)
    }
    fn tab_bounds(&self, c: &JTabbedPane<T>, i: usize) -> Rect {
        self.base.tab_bounds(c, i)
    }
    fn tab_run_count(&self, c: &JTabbedPane<T>) -> usize {
        self.base.tab_run_count(c)
    }
}
use crate::{
    TreePath,
    plaf::{TreeUI, basic::BasicTreeUI},
    tree_view::JTree,
};
pub struct MetalTreeUI<'a> {
    pub base: BasicTreeUI<'a>,
    pub theme: MetalTheme,
}
impl<T: ToString> ComponentUI<JTree<T>> for MetalTreeUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTree<T>) {
        let style = c
            .component
            .client_property::<String>("JTree.lineStyle")
            .map(String::as_str);
        self.base
            .paint_rows(g, c, !matches!(style, Some("Horizontal" | "None")));
        if style == Some("Horizontal") && !c.large_model {
            for (i, node) in c.visible_nodes().iter().enumerate() {
                if node.level() != 1 {
                    continue;
                }
                if let Some(r) = c.path_for_row(i).and_then(|p| self.base.path_bounds(c, &p)) {
                    g.line(self.theme.primary[1], 0, r.y, c.size().width, r.y)
                }
            }
        }
    }
    fn preferred_size(&self, c: &JTree<T>) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
}
impl<T: ToString> TreeUI<JTree<T>, TreePath<T>> for MetalTreeUI<'_> {
    fn path_bounds(&self, c: &JTree<T>, p: &TreePath<T>) -> Option<Rect> {
        self.base.path_bounds(c, p)
    }
    fn path_for_row(&self, c: &JTree<T>, i: usize) -> Option<TreePath<T>> {
        c.path_for_row(i)
    }
    fn row_for_path(&self, c: &JTree<T>, p: &TreePath<T>) -> Option<usize> {
        self.base.row_for_path(c, p)
    }
    fn row_count(&self, c: &JTree<T>) -> usize {
        c.row_count()
    }
    fn closest_path_for_location(&self, c: &JTree<T>, p: Point) -> Option<TreePath<T>> {
        self.base.closest_path_for_location(c, p)
    }
    fn is_editing(&self, c: &JTree<T>) -> bool {
        self.base.is_editing(c)
    }
    fn stop_editing(&self, c: &mut JTree<T>) -> bool {
        self.base.stop_editing(c)
    }
    fn cancel_editing(&self, c: &mut JTree<T>) {
        self.base.cancel_editing(c)
    }
    fn start_editing_at_path(&self, c: &mut JTree<T>, p: &TreePath<T>) {
        self.base.start_editing_at_path(c, p)
    }
    fn editing_path(&self, c: &JTree<T>) -> Option<TreePath<T>> {
        self.base.editing_path(c)
    }
}
