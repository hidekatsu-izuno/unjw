use super::*;
use crate::{
    controls::{JToolBar, JToolTip, Orientation},
    graphics::Icon,
    menu::JMenuBar,
    panes::JSplitPane,
    plaf::{
        MenuBarUI, SplitPaneUI, ToolBarUI, ToolTipUI,
        basic::{BasicMenuBarUI, BasicSplitPaneUI, BasicToolBarUI, BasicToolTipUI},
    },
};
pub type MetalTextFieldUI<'a> = crate::plaf::basic::BasicTextFieldUI<'a>;
pub struct MetalSplitPaneDivider {
    pub theme: MetalTheme,
    pub focused: bool,
}
impl MetalSplitPaneDivider {
    pub fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        let t = self.theme;
        let colors = if self.focused { t.primary } else { t.secondary };
        g.fill(colors[2], r);
        let size = Dimension::new(r.width - 4, r.height - 4);
        MetalBumps {
            size,
            top: t.white,
            shadow: colors[0],
            background: None,
        }
        .paint_icon(None, g, r.x + 2, r.y + 2)
    }
}
pub struct MetalSplitPaneUI {
    pub base: BasicSplitPaneUI,
    pub divider: MetalSplitPaneDivider,
}
impl<T> ComponentUI<JSplitPane<T>> for MetalSplitPaneUI {
    fn preferred_size(&self, c: &JSplitPane<T>) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn minimum_size(&self, c: &JSplitPane<T>) -> Option<Dimension> {
        self.base.minimum_size(c)
    }
    fn maximum_size(&self, c: &JSplitPane<T>) -> Option<Dimension> {
        self.base.maximum_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JSplitPane<T>) {
        self.divider
            .paint(g, self.base.bounds(c, c.divider_location())[1])
    }
}
impl<T> SplitPaneUI<JSplitPane<T>> for MetalSplitPaneUI {
    fn reset_to_preferred_sizes(&self, c: &mut JSplitPane<T>) {
        self.base.reset_to_preferred_sizes(c)
    }
    fn set_divider_location(&self, c: &mut JSplitPane<T>, position: i32) {
        self.base.set_divider_location(c, position)
    }
    fn divider_location(&self, c: &JSplitPane<T>) -> i32 {
        c.divider_location()
    }
    fn minimum_divider_location(&self, c: &JSplitPane<T>) -> i32 {
        self.base.minimum_divider_location(c)
    }
    fn maximum_divider_location(&self, c: &JSplitPane<T>) -> i32 {
        self.base.maximum_divider_location(c)
    }
    fn finished_painting_children(&self, c: &JSplitPane<T>, g: &mut dyn Graphics) {
        self.base.finished_painting_children(c, g)
    }
}

pub struct MetalToolTipUI<'a> {
    pub base: BasicToolTipUI<'a>,
    pub accelerator_metrics: &'a dyn FontMetrics,
    pub accelerator: Option<String>,
    pub hide_accelerator: bool,
    pub theme: MetalTheme,
}
impl MetalToolTipUI<'_> {
    pub const PAD_SPACE_BETWEEN_STRINGS: i32 = 12;
    pub fn accelerator_string(&self) -> &str {
        if self.hide_accelerator {
            ""
        } else {
            self.accelerator.as_deref().unwrap_or("")
        }
    }
}
impl ComponentUI<JToolTip> for MetalToolTipUI<'_> {
    fn install_ui(&self, c: &mut JToolTip) {
        self.base.install_ui(c)
    }
    fn preferred_size(&self, c: &JToolTip) -> Option<Dimension> {
        let mut s = self.base.preferred_size(c)?;
        let key = self.accelerator_string();
        if !key.is_empty() {
            s.width += Self::PAD_SPACE_BETWEEN_STRINGS + self.accelerator_metrics.width(key)
        }
        Some(s)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JToolTip) {
        let key = self.accelerator_string();
        if key.is_empty() {
            self.base.paint(g, c);
            return;
        }
        let w = self.accelerator_metrics.width(key);
        self.base
            .paint_area(g, c, w + Self::PAD_SPACE_BETWEEN_STRINGS);
        let r = compute_interior_area(&c.component);
        let offset = self.base.metrics.ascent() - self.accelerator_metrics.ascent();
        g.label(
            key,
            self.theme.primary[0],
            Rect::new(
                r.x + r.width - w - 3,
                r.y + offset,
                w,
                self.accelerator_metrics.height(),
            ),
        )
    }
}
impl ToolTipUI<JToolTip> for MetalToolTipUI<'_> {}
pub struct MetalMenuBarUI<'a> {
    pub base: BasicMenuBarUI<'a>,
    pub theme: MetalTheme,
    pub toolbar_height: i32,
}
pub struct MetalToolBarUI {
    pub base: BasicToolBarUI,
    pub theme: MetalTheme,
    pub menubar_height: i32,
}
fn bar_background(
    g: &mut dyn Graphics,
    c: &crate::controls::JComponent,
    gradient: bool,
    start: i32,
    end: i32,
    theme: MetalTheme,
) {
    if !c.opaque {
        return;
    }
    let (w, h) = (c.bounds.width, c.bounds.height);
    if gradient && theme == OCEAN_THEME && c.background.is_none() {
        let total = (start + h + end).max(1);
        for y in 0..h {
            let color = derive_argb(theme.white, 0xffdadada, (start + y) as f32 / total as f32);
            g.fill(color, Rect::new(0, y, w, 1))
        }
    } else {
        g.fill(
            c.background.unwrap_or(theme.secondary[2]),
            Rect::new(0, 0, w, h),
        )
    }
}
impl ComponentUI<JMenuBar> for MetalMenuBarUI<'_> {
    fn install_ui(&self, c: &mut JMenuBar) {
        self.base.install_ui(c)
    }
    fn preferred_size(&self, c: &JMenuBar) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn update(&self, g: &mut dyn Graphics, c: &JMenuBar) {
        bar_background(g, &c.component, true, 0, self.toolbar_height, self.theme);
        self.paint(g, c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JMenuBar) {
        self.base.paint(g, c)
    }
}
impl MenuBarUI<JMenuBar> for MetalMenuBarUI<'_> {}
impl MetalToolBarUI {
    pub fn drag_handle(&self, c: &JToolBar) -> Rect {
        let s = c.size();
        if c.orientation == Orientation::Horizontal {
            Rect::new(
                if c.component.right_to_left {
                    s.width - 14
                } else {
                    0
                },
                0,
                14,
                s.height,
            )
        } else {
            Rect::new(0, 0, s.width, 14)
        }
    }
    pub fn can_drag(&self, c: &JToolBar, p: crate::panes::Point) -> bool {
        c.floatable && self.drag_handle(c).contains(Rect::new(p.x, p.y, 1, 1))
    }
    pub fn adjacent(menu: &JMenuBar, toolbar: &JToolBar) -> bool {
        let a = menu.component.bounds;
        let b = toolbar.component.bounds;
        a.x == b.x
            && a.y + a.height == b.y
            && a.width == b.width
            && toolbar.orientation == Orientation::Horizontal
    }
}
impl ComponentUI<JToolBar> for MetalToolBarUI {
    fn install_ui(&self, c: &mut JToolBar) {
        self.base.install_ui(c)
    }
    fn update(&self, g: &mut dyn Graphics, c: &JToolBar) {
        bar_background(
            g,
            &c.component,
            c.orientation == Orientation::Horizontal,
            self.menubar_height,
            0,
            self.theme,
        );
        self.paint(g, c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JToolBar) {
        self.base.paint(g, c)
    }
}
impl ToolBarUI<JToolBar> for MetalToolBarUI {}
