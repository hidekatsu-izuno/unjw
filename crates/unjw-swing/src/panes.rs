//! Viewport geometry, scroll panes, split panes, and layered containers.
pub mod scroll;
pub mod split;
use crate::{
    EventListenerList, Rectangle as Rect,
    controls::{JScrollBar, Orientation},
};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dimension {
    pub width: i32,
    pub height: i32,
}
impl Dimension {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub trait Scrollable {
    fn preferred_scrollable_viewport_size(&self) -> Dimension;
    fn unit_increment(&self, rect: Rect, orientation: Orientation, direction: i32) -> i32;
    fn block_increment(&self, rect: Rect, orientation: Orientation, direction: i32) -> i32;
    fn tracks_viewport_width(&self) -> bool;
    fn tracks_viewport_height(&self) -> bool;
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum ScrollMode {
    Simple,
    #[default]
    Blit,
    BackingStore,
}
#[derive(Default)]
pub struct JViewport {
    pub component: crate::controls::JComponent,
    position: Point,
    view_size: Dimension,
    extent: Dimension,
    pub mode: ScrollMode,
    pub changes: EventListenerList<Rect>,
}
impl JViewport {
    pub fn view_rect(&self) -> Rect {
        Rect::new(
            self.position.x,
            self.position.y,
            self.extent.width,
            self.extent.height,
        )
    }
    pub fn view_size(&self) -> Dimension {
        self.view_size
    }
    pub fn extent_size(&self) -> Dimension {
        self.extent
    }
    pub fn view_position(&self) -> Point {
        self.position
    }
    pub fn set_view_position(&mut self, p: Point) {
        if self.position != p {
            self.position = p;
            self.changes.fire(self.view_rect());
        }
    }
    pub fn set_view_size(&mut self, size: Dimension) {
        if self.view_size != size {
            self.view_size = size;
            self.changes.fire(self.view_rect());
        }
    }
    pub fn set_extent_size(&mut self, size: Dimension) {
        if self.extent != size {
            self.extent = size;
            self.changes.fire(self.view_rect());
        }
    }
    pub fn set_backing_store_enabled(&mut self, enabled: bool) {
        self.mode = if enabled {
            ScrollMode::BackingStore
        } else {
            ScrollMode::Blit
        }
    }
    fn position_adjustment(parent: i32, child: i32, at: i32) -> i32 {
        let far = at.wrapping_add(child);
        if (at >= 0 && far <= parent) || (at <= 0 && far >= parent) {
            0
        } else if (at > 0 && child <= parent) || (at < 0 && child >= parent) {
            parent.wrapping_sub(far)
        } else {
            at.wrapping_neg()
        }
    }
    /// A detached view may not have valid bounds yet. In that case the
    /// requested movement is applied without clipping to the current size.
    pub fn visible_position(
        position: Point,
        viewport: Dimension,
        extent: Dimension,
        view_size: Dimension,
        rect: Rect,
        valid: bool,
        ltr: bool,
    ) -> Point {
        let dx = Self::position_adjustment(viewport.width, rect.width, rect.x);
        let dy = Self::position_adjustment(viewport.height, rect.height, rect.y);
        if dx == 0 && dy == 0 {
            return position;
        }
        let mut p = Point {
            x: position.x.wrapping_sub(dx),
            y: position.y.wrapping_sub(dy),
        };
        if valid {
            let clamp = |n: i32, span: i32, total: i32| {
                if n.wrapping_add(span) > total {
                    total.wrapping_sub(span).max(0)
                } else {
                    n.max(0)
                }
            };
            p.x = if ltr {
                clamp(p.x, extent.width, view_size.width)
            } else {
                ViewportLayout::rtl(p.x, extent.width, view_size.width)
            };
            p.y = clamp(p.y, extent.height, view_size.height);
        }
        p
    }
    pub fn scroll_rect_to_visible(&mut self, rect: Rect, ltr: bool) {
        self.set_view_position(Self::visible_position(
            self.position,
            self.extent,
            self.extent,
            self.view_size,
            rect,
            true,
            ltr,
        ))
    }
    pub fn compute_blit(&self, dx: i32, dy: i32) -> Option<(Rect, Point, Rect)> {
        Self::blit(self.extent, dx, dy)
    }
    pub fn blit(extent: Dimension, dx: i32, dy: i32) -> Option<(Rect, Point, Rect)> {
        let Dimension {
            width: w,
            height: h,
        } = extent;
        if dx == 0 && dy != 0 && dy.unsigned_abs() < h.max(0) as u32 {
            let d = dy.abs();
            Some((
                Rect::new(0, (-dy).max(0), w, h - d),
                Point { x: 0, y: dy.max(0) },
                Rect::new(0, if dy < 0 { h - d } else { 0 }, w, d),
            ))
        } else if dy == 0 && dx != 0 && dx.unsigned_abs() < w.max(0) as u32 {
            let d = dx.abs();
            Some((
                Rect::new((-dx).max(0), 0, w - d, h),
                Point { x: dx.max(0), y: 0 },
                Rect::new(if dx < 0 { w - d } else { 0 }, 0, d, h),
            ))
        } else {
            None
        }
    }
}
pub struct ViewportLayout;
impl ViewportLayout {
    fn rtl(x: i32, extent: i32, width: i32) -> i32 {
        let end = width.wrapping_sub(extent);
        if extent > width {
            end
        } else {
            x.min(end).max(0)
        }
    }
    pub fn geometry(
        mut p: Point,
        viewport: Dimension,
        extent: Dimension,
        mut size: Dimension,
        tracks: Option<(bool, bool)>,
        ltr: bool,
    ) -> (Point, Dimension) {
        if let Some((width, height)) = tracks {
            if width {
                size.width = viewport.width;
            }
            if height {
                size.height = viewport.height;
            }
        }
        if tracks.is_some() && !ltr {
            p.x = Self::rtl(p.x, extent.width, size.width);
        } else if p.x.wrapping_add(extent.width) > size.width {
            p.x = size.width.wrapping_sub(extent.width).max(0);
        }
        if p.y.wrapping_add(extent.height) > size.height {
            p.y = size.height.wrapping_sub(extent.height).max(0);
        }
        if tracks.is_none() {
            if p.x == 0 {
                size.width = size.width.max(viewport.width)
            }
            if p.y == 0 {
                size.height = size.height.max(viewport.height)
            }
        }
        (p, size)
    }
    pub fn layout(
        viewport: &mut JViewport,
        pref: Dimension,
        scrollable: Option<&dyn Scrollable>,
        ltr: bool,
    ) {
        let tracks = scrollable.map(|s| (s.tracks_viewport_width(), s.tracks_viewport_height()));
        let (p, size) = Self::geometry(
            viewport.position,
            viewport.extent,
            viewport.extent,
            pref,
            tracks,
            ltr,
        );
        viewport.set_view_position(p);
        viewport.set_view_size(size);
    }
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum ScrollBarPolicy {
    #[default]
    AsNeeded,
    Never,
    Always,
}
impl ScrollBarPolicy {
    fn visible(self, needed: bool) -> bool {
        self == Self::Always || self == Self::AsNeeded && needed
    }
}
pub struct JScrollPane {
    pub component: crate::controls::JComponent,
    pub viewport: JViewport,
    pub row_header: Option<JViewport>,
    pub column_header: Option<JViewport>,
    pub viewport_border: crate::border::Insets,
    pub vertical: JScrollBar,
    pub horizontal: JScrollBar,
    pub vertical_policy: ScrollBarPolicy,
    pub horizontal_policy: ScrollBarPolicy,
    pub wheel_scrolling_enabled: bool,
    pub left_to_right: bool,
}
impl Default for JScrollPane {
    fn default() -> Self {
        Self {
            component: Default::default(),
            viewport: Default::default(),
            row_header: None,
            column_header: None,
            viewport_border: Default::default(),
            vertical: Default::default(),
            horizontal: JScrollBar::new(Orientation::Horizontal, 0, 10, 0, 100).unwrap(),
            vertical_policy: Default::default(),
            horizontal_policy: Default::default(),
            wheel_scrolling_enabled: true,
            left_to_right: true,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollPaneLayout {
    pub row_header: Option<Rect>,
    pub column_header: Option<Rect>,
    pub upper_left: Rect,
    pub upper_right: Rect,
    pub lower_left: Rect,
    pub lower_right: Rect,
    pub viewport_border: Rect,
    pub viewport: Rect,
    pub horizontal: Option<Rect>,
    pub vertical: Option<Rect>,
}
impl JScrollPane {
    pub fn sync_headers(&mut self) {
        let pos = self.viewport.view_position();
        if let Some(row) = &mut self.row_header {
            row.set_view_position(Point { x: 0, y: pos.y });
        }
        if let Some(column) = &mut self.column_header {
            column.set_view_position(Point {
                x: if self.left_to_right {
                    pos.x
                } else {
                    pos.x.max(0)
                },
                y: 0,
            });
        }
    }
    pub fn layout(
        &mut self,
        bounds: Rect,
        pref: Dimension,
        scrollable: Option<&dyn Scrollable>,
        bar: Dimension,
    ) -> ScrollPaneLayout {
        let measures = scroll::Measures {
            view: pref,
            row: self.row_header.as_ref().map(JViewport::view_size),
            column: self.column_header.as_ref().map(JViewport::view_size),
            border: self.viewport_border,
            vertical: Some(bar),
            horizontal: Some(bar),
            tracks_x: scrollable.is_some_and(Scrollable::tracks_viewport_width),
            tracks_y: scrollable.is_some_and(Scrollable::tracks_viewport_height),
            vertical_policy: self.vertical_policy,
            horizontal_policy: self.horizontal_policy,
            ..Default::default()
        };
        let layout = measures.place(bounds, self.left_to_right);
        let viewport = layout.viewport;
        self.viewport.component.bounds = viewport;
        self.viewport
            .set_extent_size(Dimension::new(viewport.width, viewport.height));
        ViewportLayout::layout(&mut self.viewport, pref, scrollable, self.left_to_right);
        let size = self.viewport.view_size;
        let pos = self.viewport.position;
        self.vertical
            .set_values(pos.y, viewport.height, 0, size.height);
        let x = if self.left_to_right {
            pos.x
        } else {
            size.width.wrapping_sub(viewport.width).wrapping_sub(pos.x)
        };
        self.horizontal.set_values(x, viewport.width, 0, size.width);
        for (header, bounds) in [
            (&mut self.row_header, layout.row_header),
            (&mut self.column_header, layout.column_header),
        ] {
            if let (Some(header), Some(r)) = (header, bounds) {
                header.component.bounds = r;
                header.set_extent_size(Dimension::new(r.width, r.height));
            }
        }
        self.sync_headers();
        self.vertical.component.bounds = layout.vertical.unwrap_or_default();
        self.horizontal.component.bounds = layout.horizontal.unwrap_or_default();
        layout
    }
}
pub struct JSplitPane<C> {
    pub component: crate::controls::JComponent,
    pub first: Option<C>,
    pub second: Option<C>,
    pub orientation: Orientation,
    pub size: Dimension,
    pub divider_size: i32,
    pub one_touch_expandable: bool,
    pub continuous_layout: bool,
    resize_weight: f64,
    divider: i32,
    last_divider: i32,
    pub changes: EventListenerList<i32>,
}
impl<C> Default for JSplitPane<C> {
    fn default() -> Self {
        Self {
            first: None,
            component: Default::default(),
            second: None,
            orientation: Default::default(),
            size: Default::default(),
            divider_size: 0,
            one_touch_expandable: false,
            continuous_layout: false,
            resize_weight: 0.,
            divider: -1,
            last_divider: 0,
            changes: Default::default(),
        }
    }
}
impl<C> JSplitPane<C> {
    pub fn set_resize_weight(&mut self, value: f64) -> bool {
        if value < 0.0 || value > 1.0 {
            return false;
        }
        self.resize_weight = value;
        true
    }
    pub fn resize_weight(&self) -> f64 {
        self.resize_weight
    }
    pub fn divider_location(&self) -> i32 {
        self.divider
    }
    pub fn last_divider_location(&self) -> i32 {
        self.last_divider
    }
    pub fn set_divider_location(&mut self, location: i32) {
        let old = std::mem::replace(&mut self.divider, location);
        if old != location {
            self.changes.fire(location);
        }
        self.last_divider = old;
    }
    pub fn set_divider_fraction(&mut self, value: f64) -> bool {
        let length = if self.orientation == Orientation::Vertical {
            self.size.height
        } else {
            self.size.width
        };
        let Some(location) = split::fraction(length, self.divider_size, value) else {
            return false;
        };
        self.set_divider_location(location);
        true
    }
}
pub struct JLayeredPane<C> {
    children: Vec<(i32, Rc<C>)>,
}
impl<C> Default for JLayeredPane<C> {
    fn default() -> Self {
        Self { children: vec![] }
    }
}
impl<C> JLayeredPane<C> {
    pub const DEFAULT_LAYER: i32 = 0;
    pub const PALETTE_LAYER: i32 = 100;
    pub const MODAL_LAYER: i32 = 200;
    pub const POPUP_LAYER: i32 = 300;
    pub const DRAG_LAYER: i32 = 400;
    pub const FRAME_CONTENT_LAYER: i32 = -30000;
    pub fn children(&self) -> impl Iterator<Item = &Rc<C>> {
        self.children.iter().map(|(_, c)| c)
    }
    pub fn index_of(&self, c: &Rc<C>) -> Option<usize> {
        self.children().position(|child| Rc::ptr_eq(child, c))
    }
    pub fn layer(&self, c: &Rc<C>) -> Option<i32> {
        Some(self.children[self.index_of(c)?].0)
    }
    pub fn position(&self, c: &Rc<C>) -> Option<usize> {
        let i = self.index_of(c)?;
        Some(i - self.children.partition_point(|p| p.0 > self.children[i].0))
    }
    pub fn components_in_layer(&self, layer: i32) -> impl Iterator<Item = &Rc<C>> {
        self.children
            .iter()
            .filter(move |p| p.0 == layer)
            .map(|p| &p.1)
    }
    pub fn highest_layer(&self) -> i32 {
        self.children.first().map_or(0, |v| v.0)
    }
    pub fn lowest_layer(&self) -> i32 {
        self.children.last().map_or(0, |v| v.0)
    }
    pub fn set_layer(&mut self, c: Rc<C>, layer: i32, position: Option<usize>) {
        if let Some(i) = self.index_of(&c) {
            self.children.remove(i);
        }
        let start = self.children.partition_point(|p| p.0 > layer);
        let end = self.children.partition_point(|p| p.0 >= layer);
        let i = position.map_or(end, |n| start + n.min(end - start));
        self.children.insert(i, (layer, c));
    }
    pub fn set_position(&mut self, c: &Rc<C>, pos: Option<usize>) {
        if let Some(layer) = self.layer(c) {
            self.set_layer(c.clone(), layer, pos);
        }
    }
    pub fn move_to_front(&mut self, c: &Rc<C>) {
        self.set_position(c, Some(0))
    }
    pub fn move_to_back(&mut self, c: &Rc<C>) {
        self.set_position(c, None)
    }
    pub fn remove(&mut self, i: usize) -> Rc<C> {
        self.children.remove(i).1
    }
    pub fn remove_all(&mut self) {
        self.children.clear()
    }
}

pub struct ScrollPaneConstants;
impl ScrollPaneConstants {
    pub const VIEWPORT: &str = "VIEWPORT";
    pub const VERTICAL_SCROLLBAR: &str = "VERTICAL_SCROLLBAR";
    pub const HORIZONTAL_SCROLLBAR: &str = "HORIZONTAL_SCROLLBAR";
    pub const ROW_HEADER: &str = "ROW_HEADER";
    pub const COLUMN_HEADER: &str = "COLUMN_HEADER";
    pub const LOWER_LEFT_CORNER: &str = "LOWER_LEFT_CORNER";
    pub const LOWER_RIGHT_CORNER: &str = "LOWER_RIGHT_CORNER";
    pub const UPPER_LEFT_CORNER: &str = "UPPER_LEFT_CORNER";
    pub const UPPER_RIGHT_CORNER: &str = "UPPER_RIGHT_CORNER";
    pub const LOWER_LEADING_CORNER: &str = "LOWER_LEADING_CORNER";
    pub const LOWER_TRAILING_CORNER: &str = "LOWER_TRAILING_CORNER";
    pub const UPPER_LEADING_CORNER: &str = "UPPER_LEADING_CORNER";
    pub const UPPER_TRAILING_CORNER: &str = "UPPER_TRAILING_CORNER";
    pub const VERTICAL_SCROLLBAR_POLICY: &str = "VERTICAL_SCROLLBAR_POLICY";
    pub const HORIZONTAL_SCROLLBAR_POLICY: &str = "HORIZONTAL_SCROLLBAR_POLICY";
    pub const VERTICAL_SCROLLBAR_AS_NEEDED: i32 = 20;
    pub const VERTICAL_SCROLLBAR_NEVER: i32 = 21;
    pub const VERTICAL_SCROLLBAR_ALWAYS: i32 = 22;
    pub const HORIZONTAL_SCROLLBAR_AS_NEEDED: i32 = 30;
    pub const HORIZONTAL_SCROLLBAR_NEVER: i32 = 31;
    pub const HORIZONTAL_SCROLLBAR_ALWAYS: i32 = 32;
}

/// Operations which inspect the actual AWT child order, including components
/// added by subclasses and application overrides of getLayer.
pub trait LayeredChildren {
    type Node: Copy;
    type Error;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn child(&mut self, i: i32) -> Result<Self::Node, Self::Error>;
    fn layer(&mut self, c: Self::Node) -> Result<i32, Self::Error>;
    fn explicit_layer(&mut self, c: Self::Node) -> Result<Option<i32>, Self::Error>;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn index(&mut self, c: Self::Node) -> Result<i32, Self::Error> {
        for i in 0..self.count()? {
            let v = self.child(i)?;
            if self.same(c, v)? {
                return Ok(i);
            }
        }
        Ok(-1)
    }
    fn position(&mut self, c: Self::Node) -> Result<i32, Self::Error> {
        let start = self.index(c)?;
        if start < 0 {
            return Ok(-1);
        }
        let layer = self.layer(c)?;
        let mut pos = 0;
        for i in (0..start).rev() {
            let child = self.child(i)?;
            if self.layer(child)? != layer {
                break;
            }
            pos += 1;
        }
        Ok(pos)
    }
    fn extreme(&mut self, highest: bool) -> Result<i32, Self::Error> {
        let n = self.count()?;
        if n == 0 {
            return Ok(0);
        }
        let v = self.child(if highest { 0 } else { n - 1 })?;
        self.layer(v)
    }
    fn members(&mut self, layer: i32) -> Result<Vec<Self::Node>, Self::Error> {
        let mut out = Vec::new();
        for i in 0..self.count()? {
            let v = self.child(i)?;
            let current = self.layer(v)?;
            if current == layer {
                out.push(v)
            } else if current < layer || !out.is_empty() {
                break;
            }
        }
        Ok(out)
    }
    fn insert_index(
        &mut self,
        skip: Option<Self::Node>,
        layer: i32,
        position: i32,
    ) -> Result<i32, Self::Error> {
        let mut start = 0;
        let mut end = 0;
        for i in 0..self.count()? {
            let v = self.child(i)?;
            if let Some(c) = skip
                && self.same(c, v)?
            {
                continue;
            }
            let current = self.layer(v)?;
            if current < layer {
                break;
            }
            if current > layer {
                start += 1
            }
            end += 1;
        }
        Ok(if position < 0 {
            end
        } else {
            start + position.min(end - start)
        })
    }
    fn optimized(&mut self) -> Result<bool, Self::Error> {
        for i in 0..self.count()? {
            let v = self.child(i)?;
            if let Some(layer) = self.explicit_layer(v)?
                && layer != JLayeredPane::<()>::FRAME_CONTENT_LAYER
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Update the layer property even before a component is attached. Changing
/// only the layer of a detached component must not insert it into a pane.
pub fn change_layer<H, E>(
    host: &mut H,
    layer: i32,
    position: i32,
    current: impl FnOnce(&mut H) -> Result<i32, E>,
    existing: impl FnOnce(&mut H) -> Result<i32, E>,
    assign: impl FnOnce(&mut H) -> Result<(), E>,
    attached: impl FnOnce(&mut H) -> Result<bool, E>,
    index: impl FnOnce(&mut H) -> Result<i32, E>,
    move_child: impl FnOnce(&mut H, i32) -> Result<(), E>,
    repaint: impl FnOnce(&mut H) -> Result<(), E>,
) -> Result<(), E> {
    if current(host)? != layer || existing(host)? != position {
        assign(host)?;
        if attached(host)? {
            let at = index(host)?;
            move_child(host, at)?;
        }
    }
    repaint(host)
}
