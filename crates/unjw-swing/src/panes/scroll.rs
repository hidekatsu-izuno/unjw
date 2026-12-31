//! Sizes and child placement in a scroll pane.
use super::{
    Dimension, Rect, ScrollBarPolicy as Policy, ScrollPaneConstants as Keys, ScrollPaneLayout,
};
use crate::border::Insets;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Viewport,
    Vertical,
    Horizontal,
    Row,
    Column,
    LowerLeft,
    LowerRight,
    UpperLeft,
    UpperRight,
}
impl Part {
    pub const ALL: [Self; 9] = [
        Self::Viewport,
        Self::Vertical,
        Self::Horizontal,
        Self::Row,
        Self::Column,
        Self::LowerLeft,
        Self::LowerRight,
        Self::UpperLeft,
        Self::UpperRight,
    ];
    pub fn key(self) -> &'static str {
        [
            Keys::VIEWPORT,
            Keys::VERTICAL_SCROLLBAR,
            Keys::HORIZONTAL_SCROLLBAR,
            Keys::ROW_HEADER,
            Keys::COLUMN_HEADER,
            Keys::LOWER_LEFT_CORNER,
            Keys::LOWER_RIGHT_CORNER,
            Keys::UPPER_LEFT_CORNER,
            Keys::UPPER_RIGHT_CORNER,
        ][self as usize]
    }
    pub fn resolve(key: &str, ltr: Option<bool>) -> Option<Self> {
        use Part::*;
        if let Some(value) = Self::ALL.into_iter().find(|v| v.key() == key) {
            return Some(value);
        }
        let ltr = ltr?;
        match key {
            Keys::LOWER_LEADING_CORNER => Some(if ltr { LowerLeft } else { LowerRight }),
            Keys::LOWER_TRAILING_CORNER => Some(if ltr { LowerRight } else { LowerLeft }),
            Keys::UPPER_LEADING_CORNER => Some(if ltr { UpperLeft } else { UpperRight }),
            Keys::UPPER_TRAILING_CORNER => Some(if ltr { UpperRight } else { UpperLeft }),
            _ => None,
        }
    }
}

impl Policy {
    pub fn from_code(code: i32, vertical: bool) -> Option<Self> {
        match code.wrapping_sub(if vertical { 20 } else { 30 }) {
            0 => Some(Self::AsNeeded),
            1 => Some(Self::Never),
            2 => Some(Self::Always),
            _ => None,
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Measures {
    pub viewport: Dimension,
    pub view: Dimension,
    pub row: Option<Dimension>,
    pub column: Option<Dimension>,
    pub vertical: Option<Dimension>,
    pub horizontal: Option<Dimension>,
    pub vertical_policy: Policy,
    pub horizontal_policy: Policy,
    pub border: Insets,
    pub tracks_x: bool,
    pub tracks_y: bool,
}
impl Measures {
    pub fn size(&self, outer: Insets, minimum: bool) -> Dimension {
        let mut w = self.viewport.width;
        let mut h = self.viewport.height;
        for i in [outer, self.border] {
            w = w.wrapping_add(i.left).wrapping_add(i.right);
            h = h.wrapping_add(i.top).wrapping_add(i.bottom);
        }
        let vsb = self
            .vertical_policy
            .visible(minimum || (!self.tracks_y && self.view.height > self.viewport.height));
        let hsb = self
            .horizontal_policy
            .visible(minimum || (!self.tracks_x && self.view.width > self.viewport.width));
        for (vertical, d) in [
            (true, self.row),
            (false, self.column),
            (true, self.vertical.filter(|_| vsb)),
            (false, self.horizontal.filter(|_| hsb)),
        ] {
            let Some(d) = d else { continue };
            if vertical {
                w = w.wrapping_add(d.width);
                if minimum {
                    h = h.max(d.height)
                }
            } else {
                h = h.wrapping_add(d.height);
                if minimum {
                    w = w.max(d.width)
                }
            }
        }
        Dimension::new(w, h)
    }
    pub fn border_bounds(&self, outer: Rect, ltr: bool) -> Rect {
        let row = self.row.unwrap_or_default().width;
        let col = self.column.unwrap_or_default().height;
        let v = self.vertical.unwrap_or_default().width;
        let h = self.horizontal.unwrap_or_default().height;
        Rect::new(
            outer.x.wrapping_add(if ltr { row } else { v }),
            outer.y.wrapping_add(col),
            outer.width.wrapping_sub(row).wrapping_sub(v),
            outer.height.wrapping_sub(col).wrapping_sub(h),
        )
    }
    pub fn place(&self, outer: Rect, ltr: bool) -> ScrollPaneLayout {
        let row = self.row.unwrap_or_default().width.min(outer.width);
        let col = self.column.unwrap_or_default().height.min(outer.height);
        let x = outer.x.wrapping_add(if ltr { row } else { 0 });
        let y = outer.y.wrapping_add(col);
        let b = self.border;
        let width = outer
            .width
            .wrapping_sub(row)
            .wrapping_sub(b.left)
            .wrapping_sub(b.right);
        let height = outer
            .height
            .wrapping_sub(col)
            .wrapping_sub(b.top)
            .wrapping_sub(b.bottom);
        let bar = self.vertical.unwrap_or_default().width.min(width).max(0);
        let bottom = self
            .horizontal
            .unwrap_or_default()
            .height
            .min(height)
            .max(0);
        let need_v = |h| {
            self.vertical.is_some()
                && self
                    .vertical_policy
                    .visible(!self.tracks_y && self.view.height > h)
        };
        let mut v = need_v(height);
        let h = self.horizontal.is_some()
            && self.horizontal_policy.visible(
                !self.tracks_x && self.view.width > width.wrapping_sub(if v { bar } else { 0 }),
            );
        let hh = if h { bottom } else { 0 };
        let height = height.wrapping_sub(hh);
        v |= need_v(height);
        let vw = if v { bar } else { 0 };
        let width = width.wrapping_sub(vw);
        let x = x.wrapping_add(if ltr { 0 } else { vw });
        let body = Rect::new(
            x,
            y,
            width.wrapping_add(b.left).wrapping_add(b.right),
            height.wrapping_add(b.top).wrapping_add(b.bottom),
        );
        let viewport = Rect::new(x.wrapping_add(b.left), y.wrapping_add(b.top), width, height);
        let end = x.wrapping_add(body.width);
        let bottom = if h { y.wrapping_add(body.height) } else { 0 };
        let bar_x = if v {
            if ltr { end } else { outer.x }
        } else {
            0
        };
        let row_x = if self.row.is_none() {
            0
        } else if ltr {
            outer.x
        } else {
            end
        };
        let (lx, lw, rx, rw) = if ltr {
            (row_x, row, bar_x, vw)
        } else {
            (bar_x, vw, row_x, row)
        };
        ScrollPaneLayout {
            row_header: self.row.map(|_| Rect::new(row_x, y, row, body.height)),
            column_header: self.column.map(|_| Rect::new(x, outer.y, body.width, col)),
            viewport,
            viewport_border: body,
            vertical: v.then(|| Rect::new(bar_x, y, vw, body.height)),
            horizontal: h.then(|| Rect::new(x, bottom, body.width, hh)),
            upper_left: Rect::new(lx, outer.y, lw, col),
            upper_right: Rect::new(rx, outer.y, rw, col),
            lower_left: Rect::new(lx, bottom, lw, hh),
            lower_right: Rect::new(rx, bottom, rw, hh),
        }
    }
}

/// State retained across changes of the viewport width in a right-to-left
/// scroll pane. Before layout, scroll bars can already have a nonzero value.
#[derive(Default, Debug, Clone, Copy)]
pub struct ScrollSync {
    pub old_extent: i32,
    pub value_set: bool,
}
impl ScrollSync {
    pub fn horizontal_position(
        &mut self,
        ltr: bool,
        value: i32,
        max: i32,
        extent: i32,
        old_x: i32,
    ) -> i32 {
        if ltr {
            return value;
        }
        let mut x = max.wrapping_sub(extent).wrapping_sub(value);
        if extent == 0 && value != 0 && old_x == max {
            self.value_set = true;
        } else if extent != 0 && old_x < 0 && x == 0 {
            x = x.wrapping_add(value);
        }
        x
    }
    pub fn horizontal_value(
        &mut self,
        ltr: bool,
        current: i32,
        max: i32,
        extent: i32,
        x: i32,
    ) -> (i32, i32) {
        let end = max.wrapping_sub(extent);
        let bound = |v: i32| v.min(end).max(0);
        let (value, x) = if ltr {
            (bound(x), x)
        } else if self.value_set && max.wrapping_sub(current) == x {
            if extent != 0 {
                self.value_set = false;
            }
            (bound(current), x)
        } else if extent > max {
            (0, end)
        } else {
            let diff = if self.old_extent > extent {
                self.old_extent.wrapping_sub(extent)
            } else {
                0
            };
            (bound(end.wrapping_sub(x)).wrapping_sub(diff), x)
        };
        self.old_extent = extent;
        (value, x)
    }
    pub fn vertical_value(y: i32, extent: i32, max: i32) -> i32 {
        y.min(max.wrapping_sub(extent)).max(0)
    }
}

/// Operations supplied by the component host. Reading the viewport again
/// after updating a model observes changes made by application listeners.
pub trait ScrollRuntime {
    type Error;
    fn ltr(&self) -> bool;
    fn position(&mut self) -> Result<super::Point, Self::Error>;
    fn move_view(&mut self, part: Part, p: super::Point) -> Result<(), Self::Error>;
    fn view_size(&mut self) -> Result<Dimension, Self::Error>;
    fn extent(&mut self) -> Result<Dimension, Self::Error>;
    fn value(&mut self, part: Part) -> Result<i32, Self::Error>;
    fn range(&mut self, part: Part, n: i32, extent: i32, max: i32) -> Result<(), Self::Error>;
    fn state(&mut self) -> Result<ScrollSync, Self::Error>;
    fn save(&mut self, s: ScrollSync) -> Result<(), Self::Error>;
    fn changed(&mut self, part: Part) -> Result<(), Self::Error> {
        use super::Point;
        use Part::*;
        let ltr = self.ltr();
        match part {
            Vertical => {
                let mut p = self.position()?;
                p.y = self.value(Vertical)?;
                self.move_view(Viewport, p)
            }
            Horizontal => {
                let mut p = self.position()?;
                let value = self.value(Horizontal)?;
                if ltr {
                    p.x = value
                } else {
                    let width = self.view_size()?.width;
                    let extent = self.extent()?.width;
                    let mut state = self.state()?;
                    p.x = state.horizontal_position(false, value, width, extent, p.x);
                    self.save(state)?;
                }
                self.move_view(Viewport, p)
            }
            Viewport => {
                let extent = self.extent()?;
                let size = self.view_size()?;
                let p = self.position()?;
                let y = ScrollSync::vertical_value(p.y, extent.height, size.height);
                self.range(Vertical, y, extent.height, size.height)?;
                let mut state = self.state()?;
                let current = if ltr { 0 } else { self.value(Horizontal)? };
                let (value, x) =
                    state.horizontal_value(ltr, current, size.width, extent.width, p.x);
                self.save(state)?;
                if x != p.x {
                    self.move_view(Viewport, Point { x, y: p.y })?;
                }
                self.range(Horizontal, value, extent.width, size.width)?;
                let p = self.position()?;
                self.move_view(Row, Point { x: 0, y: p.y })?;
                self.move_view(
                    Column,
                    Point {
                        x: if ltr { p.x } else { p.x.max(0) },
                        y: 0,
                    },
                )
            }
            _ => Ok(()),
        }
    }
}
