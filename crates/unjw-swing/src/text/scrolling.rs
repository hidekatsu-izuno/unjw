//! Text scrolling uses sizes measured by the current text UI and font.
use super::{
    components::{JTextArea, JTextComponent, JTextField},
    editor::JEditorPane,
};
use crate::{
    Rectangle,
    controls::Orientation,
    panes::{Dimension, Scrollable},
};

pub struct TextViewport {
    preferred: Dimension,
    viewport: Dimension,
    unit: Option<Dimension>,
    tracks_width: bool,
    tracks_height: bool,
}
impl TextViewport {
    pub fn preferred_size(&self) -> Dimension {
        self.preferred
    }
}
impl JTextComponent {
    pub fn viewport(&self, preferred: Dimension, extent: Dimension) -> TextViewport {
        TextViewport {
            preferred,
            viewport: preferred,
            unit: None,
            tracks_width: extent.width > preferred.width,
            tracks_height: extent.height > preferred.height,
        }
    }
}
impl JTextArea {
    pub fn viewport(
        &self,
        mut preferred: Dimension,
        extent: Dimension,
        cell: Dimension,
    ) -> TextViewport {
        let i = self.text.component.insets();
        let mut viewport = preferred;
        if self.columns > 0 {
            viewport.width = cell
                .width
                .wrapping_mul(self.columns as i32)
                .wrapping_add(i.left)
                .wrapping_add(i.right);
            preferred.width = preferred.width.max(viewport.width);
        }
        if self.rows > 0 {
            viewport.height = cell
                .height
                .wrapping_mul(self.rows as i32)
                .wrapping_add(i.top)
                .wrapping_add(i.bottom);
            preferred.height = preferred.height.max(viewport.height);
        }
        TextViewport {
            preferred,
            viewport,
            unit: Some(cell),
            tracks_width: self.line_wrap || extent.width > preferred.width,
            tracks_height: extent.height > preferred.height,
        }
    }
}
impl JEditorPane {
    pub fn viewport(
        &self,
        mut preferred: Dimension,
        extent: Dimension,
        min: Dimension,
        max: Dimension,
    ) -> TextViewport {
        if extent.width != 0 && extent.width < min.width {
            preferred.width = min.width
        }
        if extent.height != 0 && extent.height < min.height {
            preferred.height = min.height
        }
        TextViewport {
            preferred,
            viewport: preferred,
            unit: None,
            tracks_width: (min.width..=max.width).contains(&extent.width),
            tracks_height: (min.height..=max.height).contains(&extent.height),
        }
    }
}
impl Scrollable for TextViewport {
    fn preferred_scrollable_viewport_size(&self) -> Dimension {
        self.viewport
    }
    fn tracks_viewport_width(&self) -> bool {
        self.tracks_width
    }
    fn tracks_viewport_height(&self) -> bool {
        self.tracks_height
    }
    fn unit_increment(&self, r: Rectangle, axis: Orientation, direction: i32) -> i32 {
        if let Some(cell) = self.unit {
            if axis == Orientation::Vertical {
                cell.height
            } else {
                cell.width
            }
        } else {
            self.block_increment(r, axis, direction) / 10
        }
    }
    fn block_increment(&self, r: Rectangle, axis: Orientation, _: i32) -> i32 {
        if axis == Orientation::Vertical {
            r.height
        } else {
            r.width
        }
    }
}
impl JTextField {
    pub fn scroll_rect_to_visible(&mut self, r: Rectangle) {
        let s = self.visibility.state();
        if let Some(offset) = field_offset(
            r.x,
            r.width,
            self.text.component.insets().left,
            s.value,
            s.extent,
        ) {
            self.set_scroll_offset(offset);
        }
    }
}

pub fn field_offset(x: i32, width: i32, inset: i32, value: i32, extent: i32) -> Option<i32> {
    let start = x.wrapping_add(value).wrapping_sub(inset);
    let end = start.wrapping_add(width);
    if start < value {
        Some(start)
    } else if end > value.wrapping_add(extent) {
        Some(end.wrapping_sub(extent))
    } else {
        None
    }
}
pub fn field_width(columns: i32, unit: i32, left: i32, right: i32) -> i32 {
    columns
        .wrapping_mul(unit)
        .wrapping_add(left)
        .wrapping_add(right)
}
