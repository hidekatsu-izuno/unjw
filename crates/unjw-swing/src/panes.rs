//! Viewport geometry, scroll panes, split panes, and layered containers.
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
        let remaining = parent - child;
        if (at >= 0 && at <= remaining) || (at <= 0 && at >= remaining) {
            0
        } else if (at > 0 && child <= parent) || (at < 0 && child >= parent) {
            remaining - at
        } else {
            -at
        }
    }
    fn clamp(&self, p: Point, ltr: bool) -> Point {
        let end = self.view_size.width - self.extent.width;
        Point {
            x: if !ltr && end < 0 {
                end
            } else {
                p.x.clamp(0, end.max(0))
            },
            y: p.y
                .clamp(0, (self.view_size.height - self.extent.height).max(0)),
        }
    }
    pub fn scroll_rect_to_visible(&mut self, rect: Rect, ltr: bool) {
        let dx = Self::position_adjustment(self.extent.width, rect.width, rect.x);
        let dy = Self::position_adjustment(self.extent.height, rect.height, rect.y);
        if dx != 0 || dy != 0 {
            self.set_view_position(self.clamp(
                Point {
                    x: self.position.x - dx,
                    y: self.position.y - dy,
                },
                ltr,
            ));
        }
    }
    pub fn compute_blit(&self, dx: i32, dy: i32) -> Option<(Rect, Point, Rect)> {
        let Dimension {
            width: w,
            height: h,
        } = self.extent;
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
    pub fn layout(
        viewport: &mut JViewport,
        mut pref: Dimension,
        scrollable: Option<&dyn Scrollable>,
        ltr: bool,
    ) {
        let e = viewport.extent;
        if let Some(s) = scrollable {
            if s.tracks_viewport_width() {
                pref.width = e.width
            }
            if s.tracks_viewport_height() {
                pref.height = e.height
            }
        } else {
            if viewport.position.x == 0 {
                pref.width = pref.width.max(e.width);
            }
            if viewport.position.y == 0 {
                pref.height = pref.height.max(e.height);
            }
        }
        viewport.set_view_size(pref);
        viewport.set_view_position(viewport.clamp(viewport.position, ltr || scrollable.is_none()));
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
    pub viewport: JViewport,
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
            viewport: Default::default(),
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
    pub viewport: Rect,
    pub horizontal: Option<Rect>,
    pub vertical: Option<Rect>,
}
impl JScrollPane {
    pub fn layout(
        &mut self,
        bounds: Rect,
        pref: Dimension,
        scrollable: Option<&dyn Scrollable>,
        bar: Dimension,
    ) -> ScrollPaneLayout {
        let tracks_x = scrollable.is_some_and(Scrollable::tracks_viewport_width);
        let tracks_y = scrollable.is_some_and(Scrollable::tracks_viewport_height);
        let mut v = self
            .vertical_policy
            .visible(!tracks_y && pref.height > bounds.height);
        let h = self
            .horizontal_policy
            .visible(!tracks_x && pref.width > bounds.width - if v { bar.width } else { 0 });
        let height = (bounds.height - if h { bar.height } else { 0 }).max(0);
        v |= self
            .vertical_policy
            .visible(!tracks_y && pref.height > height);
        let width = (bounds.width - if v { bar.width } else { 0 }).max(0);
        let x = if v && !self.left_to_right {
            bounds.x + bar.width
        } else {
            bounds.x
        };
        self.viewport.set_extent_size(Dimension::new(width, height));
        ViewportLayout::layout(&mut self.viewport, pref, scrollable, self.left_to_right);
        let size = self.viewport.view_size;
        let pos = self.viewport.position;
        self.vertical.set_values(pos.y, height, 0, size.height);
        self.horizontal.set_values(
            if self.left_to_right {
                pos.x
            } else {
                size.width - width - pos.x
            },
            width,
            0,
            size.width,
        );
        ScrollPaneLayout {
            viewport: Rect::new(x, bounds.y, width, height),
            horizontal: h.then(|| Rect::new(x, bounds.y + height, width, bar.height)),
            vertical: v.then(|| {
                Rect::new(
                    if self.left_to_right {
                        x + width
                    } else {
                        bounds.x
                    },
                    bounds.y,
                    bar.width,
                    height,
                )
            }),
        }
    }
}
pub struct JSplitPane<C> {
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
        if !(0.0..=1.0).contains(&value) {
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
        if !(0.0..=1.0).contains(&value) {
            return false;
        }
        let length = if self.orientation == Orientation::Vertical {
            self.size.height
        } else {
            self.size.width
        };
        self.set_divider_location((f64::from(length - self.divider_size) * value) as i32);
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
