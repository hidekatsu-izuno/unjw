use super::*;
pub use crate::colorchooser::CenterLayout;
use crate::panes::JViewport;
pub struct BasicPanelUI;
impl ComponentUI<JPanel> for BasicPanelUI {
    fn install_ui(&self, c: &mut JPanel) {
        c.component.install_opaque(true)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JPanel) {
        if let Some(bg) = c.opaque_background() {
            let s = c.size();
            g.fill(bg, Rectangle::new(0, 0, s.width, s.height))
        }
    }
    fn update(&self, g: &mut dyn Graphics, c: &JPanel) {
        self.paint(g, c)
    }
}
impl PanelUI<JPanel> for BasicPanelUI {}
pub struct BasicToolTipUI<'a> {
    pub metrics: &'a dyn FontMetrics,
}
impl BasicToolTipUI<'_> {
    fn label(&self, c: &JToolTip) -> JLabel {
        let mut label = JLabel::default();
        label.component.right_to_left = c.component.right_to_left;
        label.component.foreground = c.component.foreground;
        for name in ["html.disable", "html.base", "html"] {
            if let Some(value) = c.component.client_properties.get(name) {
                label
                    .component
                    .client_properties
                    .insert(name.into(), value.clone());
            }
        }
        if label.accessible_text().is_some() {
            label.text = c.tip_text.clone();
        } else {
            label.set_text(c.tip_text.clone());
        }
        label
    }
    pub(crate) fn paint_area(&self, g: &mut dyn Graphics, c: &JToolTip, reserved: i32) {
        if c.tip_text.as_ref().is_none_or(String::is_empty) {
            return;
        }
        let mut r = compute_interior_area(&c.component);
        r.x += 3;
        r.width = (r.width - 6 - reserved).max(0);
        BasicLabelUI {
            metrics: self.metrics,
        }
        .paint_in(g, &self.label(c), false, r)
    }
}
impl ComponentUI<JToolTip> for BasicToolTipUI<'_> {
    fn install_ui(&self, c: &mut JToolTip) {
        c.component.install_opaque(true);
        BasicHTML::update_renderer(&mut c.component, c.tip_text.as_deref().unwrap_or_default())
    }
    fn uninstall_ui(&self, c: &mut JToolTip) {
        BasicHTML::update_renderer(&mut c.component, "")
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JToolTip) {
        self.paint_area(g, c, 0)
    }
    fn preferred_size(&self, c: &JToolTip) -> Option<Dimension> {
        let mut size = BasicLabelUI {
            metrics: self.metrics,
        }
        .preferred_size(&self.label(c))?;
        if c.tip_text.as_ref().is_some_and(|s| !s.is_empty()) {
            size.width += 6
        }
        Some(include_insets(size, c.component.insets()))
    }
    fn minimum_size(&self, c: &JToolTip) -> Option<Dimension> {
        Some(BasicHTML::size_limit(
            &self.label(c),
            self.metrics,
            self.preferred_size(c)?,
            false,
        ))
    }
    fn maximum_size(&self, c: &JToolTip) -> Option<Dimension> {
        Some(BasicHTML::size_limit(
            &self.label(c),
            self.metrics,
            self.preferred_size(c)?,
            true,
        ))
    }
}
impl ToolTipUI<JToolTip> for BasicToolTipUI<'_> {}
impl Component for JViewport {
    fn size(&self) -> Dimension {
        self.extent_size()
    }
    fn opaque_background(&self) -> Option<u32> {
        None
    }
}
pub struct BasicViewportUI {
    pub background: u32,
    pub paint_view: Rc<dyn Fn(&mut dyn Graphics, Rectangle)>,
}
impl ComponentUI<JViewport> for BasicViewportUI {
    fn preferred_size(&self, c: &JViewport) -> Option<Dimension> {
        Some(c.view_size())
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JViewport) {
        let visible = c.view_rect();
        g.fill(
            self.background,
            Rectangle::new(0, 0, visible.width, visible.height),
        );
        let s = c.view_size();
        (self.paint_view)(g, Rectangle::new(-visible.x, -visible.y, s.width, s.height))
    }
}
impl ViewportUI<JViewport> for BasicViewportUI {}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dock {
    #[default]
    North,
    East,
    West,
    South,
}
#[derive(Default)]
pub struct BasicToolBarUI {
    pub floating: bool,
    pub floating_location: Point,
    pub before_floating: Dock,
    pub focused: Option<usize>,
    pub blocked: Vec<Dock>,
    pub drag_bounds: Option<Rectangle>,
    pub docking: Option<Dock>,
}
impl BasicToolBarUI {
    pub fn docking_constraint(&self, c: &JToolBar, size: Dimension, p: Point) -> Option<Dock> {
        if p.x < 0 || p.y < 0 || p.x >= size.width || p.y >= size.height {
            return None;
        }
        let sensitivity = if c.orientation == Orientation::Horizontal {
            c.size().height
        } else {
            c.size().width
        };
        [
            (Dock::North, p.y < sensitivity),
            (Dock::East, p.x >= size.width - sensitivity),
            (Dock::West, p.x < sensitivity),
            (Dock::South, p.y >= size.height - sensitivity),
        ]
        .into_iter()
        .find(|(dock, ok)| *ok && !self.blocked.contains(dock))
        .map(|v| v.0)
    }
    pub fn drag_to(&mut self, c: &JToolBar, parent: Dimension, point: Point, offset: Point) {
        if !c.floatable {
            return;
        }
        self.docking = self.docking_constraint(c, parent, point);
        let mut size = c.size();
        if self
            .docking
            .is_some_and(|dock| Self::orientation(dock) != c.orientation)
        {
            std::mem::swap(&mut size.width, &mut size.height)
        }
        self.drag_bounds = Some(Rectangle::new(
            point.x - offset.x,
            point.y - offset.y,
            size.width,
            size.height,
        ))
    }
    fn orientation(dock: Dock) -> Orientation {
        match dock {
            Dock::North | Dock::South => Orientation::Horizontal,
            _ => Orientation::Vertical,
        }
    }
    pub fn float_at(&mut self, c: &mut JToolBar) {
        let Some(r) = self.drag_bounds.take() else {
            return;
        };
        if !c.floatable {
            return;
        }
        self.floating_location = Point { x: r.x, y: r.y };
        self.floating = self.docking.is_none();
        if let Some(dock) = self.docking.take() {
            self.before_floating = dock;
            c.set_orientation(Self::orientation(dock))
        }
    }
    pub fn navigate_focused_component(
        &mut self,
        c: &JToolBar,
        forward: bool,
        accept: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let n = c.component.children.len();
        if n == 0 {
            return None;
        }
        let mut i = self.focused.unwrap_or(if forward { n - 1 } else { 0 }) % n;
        for _ in 0..n {
            i = if forward {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            };
            let child = c.component.children[i];
            if accept(child) {
                self.focused = Some(i);
                return Some(child);
            }
        }
        None
    }
}
impl ComponentUI<JToolBar> for BasicToolBarUI {
    fn install_ui(&self, c: &mut JToolBar) {
        c.component.opaque = true
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JToolBar) {
        if c.border_painted {
            if let Some(border) = &c.component.border {
                let s = c.size();
                border.paint(g, Rectangle::new(0, 0, s.width, s.height))
            }
        }
    }
}
impl ToolBarUI<JToolBar> for BasicToolBarUI {}
