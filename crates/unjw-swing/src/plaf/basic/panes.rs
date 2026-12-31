use super::*;
use crate::panes::{JScrollPane, JSplitPane, ScrollBarPolicy, scroll::ScrollSync};
use std::cell::Cell;
impl<T> Component for JSplitPane<T> {
    fn size(&self) -> Dimension {
        self.size
    }
    fn opaque_background(&self) -> Option<u32> {
        None
    }
}
#[derive(Default)]
pub struct BasicSplitPaneDivider {
    drag: Cell<Option<i32>>,
    pub color: u32,
    pub dragging_color: u32,
}
pub struct BasicSplitPaneUI {
    pub divider: BasicSplitPaneDivider,
    pub insets: Insets,
    pub preferred: [Dimension; 2],
    pub minimum: [Dimension; 2],
}
impl Default for BasicSplitPaneUI {
    fn default() -> Self {
        Self {
            divider: BasicSplitPaneDivider {
                color: 0xffeeeeee,
                dragging_color: 0xff808080,
                ..Default::default()
            },
            insets: Default::default(),
            preferred: Default::default(),
            minimum: Default::default(),
        }
    }
}
impl BasicSplitPaneUI {
    fn span<T>(c: &JSplitPane<T>, size: Dimension) -> i32 {
        if c.orientation == Orientation::Horizontal {
            size.width
        } else {
            size.height
        }
    }
    fn area<T>(&self, c: &JSplitPane<T>) -> (i32, i32) {
        let (a, b) = if c.orientation == Orientation::Horizontal {
            (self.insets.left, self.insets.right)
        } else {
            (self.insets.top, self.insets.bottom)
        };
        (a, (Self::span(c, c.size) - b - c.divider_size).max(a))
    }
    fn constrain<T>(&self, c: &JSplitPane<T>, position: i32) -> i32 {
        let (start, end) = self.area(c);
        let min = self.minimum_divider_location(c);
        let max = self.maximum_divider_location(c);
        if max < min {
            position.clamp(start, end)
        } else {
            position.clamp(min, max)
        }
    }
    pub fn resize<T>(&self, c: &mut JSplitPane<T>, size: Dimension) {
        let delta = Self::span(c, size) - Self::span(c, c.size);
        c.size = size;
        if c.divider_location() < 0 {
            self.reset_to_preferred_sizes(c)
        } else {
            let value = c.divider_location() + (c.resize_weight() * delta as f64) as i32;
            c.set_divider_location(self.constrain(c, value))
        }
    }
    pub fn drag<T>(&self, c: &mut JSplitPane<T>, location: i32, finished: bool) {
        let value = self.constrain(c, location);
        if finished || c.continuous_layout {
            self.divider.drag.set(None);
            c.set_divider_location(value)
        } else {
            self.divider.drag.set(Some(value))
        }
    }
    pub fn one_touch<T>(&self, c: &mut JSplitPane<T>, first: bool) {
        if !c.one_touch_expandable {
            return;
        }
        let (start, end) = self.area(c);
        let (hide, opposite) = if first { (start, end) } else { (end, start) };
        let pos = if c.divider_location() == opposite {
            c.last_divider_location().clamp(start, end)
        } else {
            hide
        };
        c.set_divider_location(pos)
    }
    pub fn bounds<T>(&self, c: &JSplitPane<T>, position: i32) -> [Rectangle; 3] {
        let (first, end) = self.area(c);
        let p = position.clamp(first, end);
        let area = self
            .insets
            .interior(Rectangle::new(0, 0, c.size.width, c.size.height));
        let rect = |pos, n| {
            if c.orientation == Orientation::Horizontal {
                Rectangle::new(pos, area.y, n, area.height)
            } else {
                Rectangle::new(area.x, pos, area.width, n)
            }
        };
        [
            rect(first, p - first),
            rect(p, c.divider_size),
            rect(p + c.divider_size, end - p),
        ]
    }
    fn combined<T>(&self, c: &JSplitPane<T>, [a, b]: [Dimension; 2]) -> Dimension {
        let d = if c.orientation == Orientation::Horizontal {
            Dimension::new(a.width + b.width + c.divider_size, a.height.max(b.height))
        } else {
            Dimension::new(a.width.max(b.width), a.height + b.height + c.divider_size)
        };
        include_insets(d, self.insets)
    }
}
impl<T> ComponentUI<JSplitPane<T>> for BasicSplitPaneUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSplitPane<T>) {
        g.fill(self.divider.color, self.bounds(c, c.divider_location())[1])
    }
    fn preferred_size(&self, c: &JSplitPane<T>) -> Option<Dimension> {
        Some(self.combined(c, self.preferred))
    }
    fn minimum_size(&self, c: &JSplitPane<T>) -> Option<Dimension> {
        Some(self.combined(c, self.minimum))
    }
    fn maximum_size(&self, _: &JSplitPane<T>) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
}
impl<T> SplitPaneUI<JSplitPane<T>> for BasicSplitPaneUI {
    fn reset_to_preferred_sizes(&self, c: &mut JSplitPane<T>) {
        let (start, end) = self.area(c);
        let [first, second] = self.preferred.map(|s| Self::span(c, s));
        let extra = end - start - first - second;
        let value = start + first + (c.resize_weight() * extra as f64) as i32;
        c.set_divider_location(self.constrain(c, value))
    }
    fn set_divider_location(&self, c: &mut JSplitPane<T>, value: i32) {
        c.set_divider_location(value)
    }
    fn divider_location(&self, c: &JSplitPane<T>) -> i32 {
        c.divider_location()
    }
    fn minimum_divider_location(&self, c: &JSplitPane<T>) -> i32 {
        self.area(c).0 + Self::span(c, self.minimum[0])
    }
    fn maximum_divider_location(&self, c: &JSplitPane<T>) -> i32 {
        self.area(c).1 - Self::span(c, self.minimum[1])
    }
    fn finished_painting_children(&self, c: &JSplitPane<T>, g: &mut dyn Graphics) {
        if let Some(location) = self.divider.drag.get() {
            g.fill(self.divider.dragging_color, self.bounds(c, location)[1])
        }
    }
}
impl Component for JScrollPane {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicScrollPaneUI {
    pub viewport_border: Option<Rc<dyn Border>>,
}
impl BasicScrollPaneUI {
    pub fn sync_scroll_pane_with_viewport(&self, c: &mut JScrollPane) {
        let pos = c.viewport.view_position();
        let size = c.viewport.view_size();
        let extent = c.viewport.extent_size();
        let y = ScrollSync::vertical_value(pos.y, extent.height, size.height);
        c.vertical.set_values(y, extent.height, 0, size.height);
        let (value, x) = ScrollSync::default().horizontal_value(
            c.left_to_right,
            c.horizontal.value(),
            size.width,
            extent.width,
            pos.x,
        );
        if x != pos.x {
            c.viewport.set_view_position(Point { x, y: pos.y });
        }
        c.horizontal.set_values(value, extent.width, 0, size.width);
        c.sync_headers()
    }
    pub fn sync_viewport_with_scroll_bars(&self, c: &mut JScrollPane) {
        let x = c.horizontal.value();
        let y = c.vertical.value();
        let x = ScrollSync::default().horizontal_position(
            c.left_to_right,
            x,
            c.viewport.view_size().width,
            c.viewport.extent_size().width,
            c.viewport.view_position().x,
        );
        c.viewport.set_view_position(Point { x, y });
        c.sync_headers()
    }
    pub fn wheel(
        &self,
        c: &mut JScrollPane,
        rotation: i32,
        shift: bool,
        block: bool,
        units: i32,
    ) -> bool {
        self.wheel_with_view(c, None, rotation, shift, block, units)
    }
    pub fn wheel_with_view(
        &self,
        c: &mut JScrollPane,
        view: Option<&dyn crate::panes::Scrollable>,
        rotation: i32,
        shift: bool,
        block: bool,
        units: i32,
    ) -> bool {
        if !c.wheel_scrolling_enabled || c.component.disabled || rotation == 0 {
            return false;
        }
        let visible = |bar: &JScrollBar, policy| {
            let s = bar.model.state();
            policy == ScrollBarPolicy::Always
                || (policy == ScrollBarPolicy::AsNeeded && s.max.saturating_sub(s.min) > s.extent)
        };
        let bar = if !shift && visible(&c.vertical, c.vertical_policy) {
            &mut c.vertical
        } else if visible(&c.horizontal, c.horizontal_policy) {
            &mut c.horizontal
        } else {
            return false;
        };
        let direction = rotation.signum();
        let mut rect = c.viewport.view_rect();
        let axis = bar.orientation;
        let page = || {
            view.map_or(bar.block_increment, |v| {
                v.block_increment(rect, axis, direction)
            })
            .max(0)
        };
        let start = bar.value();
        let delta = if block {
            page()
        } else {
            let count = units.unsigned_abs().saturating_mul(rotation.unsigned_abs());
            let range = bar.model.state();
            let remaining = if direction > 0 {
                range.max.saturating_sub(range.extent).saturating_sub(start)
            } else {
                start.saturating_sub(range.min)
            };
            let limit = if rotation.unsigned_abs() == 1 {
                page().min(remaining)
            } else {
                remaining
            };
            if let Some(view) = view {
                // Advance a temporary viewport for variable row sizes and notify the bar once.
                let mut distance = 0i32;
                for _ in 0..count {
                    if distance >= limit {
                        break;
                    }
                    let step = view.unit_increment(rect, axis, direction);
                    if step <= 0 {
                        break;
                    }
                    distance = distance.saturating_add(step).min(limit);
                    if axis == Orientation::Vertical {
                        rect.y = rect.y.saturating_add(direction * step)
                    } else if c.left_to_right {
                        rect.x = rect.x.saturating_add(direction * step)
                    } else {
                        rect.x = rect.x.saturating_sub(direction * step)
                    }
                }
                distance
            } else {
                bar.unit_increment
                    .max(0)
                    .saturating_mul(count.min(i32::MAX as u32) as i32)
                    .min(limit)
            }
        };
        bar.set_value(start.saturating_add(direction * delta));
        self.sync_viewport_with_scroll_bars(c);
        true
    }
}
impl ComponentUI<JScrollPane> for BasicScrollPaneUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JScrollPane) {
        if let Some(border) = &self.viewport_border {
            let b = c.viewport.component.bounds;
            let i = border.insets();
            let r = Rectangle::new(
                b.x - i.left,
                b.y - i.top,
                b.width + i.left + i.right,
                b.height + i.top + i.bottom,
            );
            border.paint(g, r)
        }
    }
}
impl ScrollPaneUI<JScrollPane> for BasicScrollPaneUI {}

impl BasicScrollPaneUI {
    pub fn perform_action(
        &self,
        c: &mut JScrollPane,
        name: &str,
        view: Option<&dyn crate::panes::Scrollable>,
    ) -> bool {
        use Orientation::*;
        if c.component.disabled {
            return false;
        }
        let rect = c.viewport.view_rect();
        let size = c.viewport.view_size();
        let right = size.width - rect.width;
        let bottom = size.height - rect.height;
        let mut p = c.viewport.view_position();
        match name {
            "scrollHome" => {
                p = Point {
                    x: if c.left_to_right { 0 } else { right },
                    y: 0,
                }
            }
            "scrollEnd" => {
                p = Point {
                    x: if c.left_to_right { right } else { 0 },
                    y: bottom,
                }
            }
            _ => {
                let (axis, step) = match name {
                    "scrollUp" | "unitScrollUp" => (Vertical, -1),
                    "scrollDown" | "unitScrollDown" => (Vertical, 1),
                    "scrollLeft" | "unitScrollLeft" => (Horizontal, -1),
                    "scrollRight" | "unitScrollRight" => (Horizontal, 1),
                    _ => return false,
                };
                let direction = if axis == Horizontal && !c.left_to_right {
                    -step
                } else {
                    step
                };
                let amount = if name.starts_with("unit") {
                    view.map_or(10, |v| v.unit_increment(rect, axis, direction))
                } else {
                    view.map_or(
                        if axis == Vertical {
                            rect.height
                        } else {
                            rect.width
                        },
                        |v| v.block_increment(rect, axis, direction),
                    )
                };
                let delta = amount.saturating_mul(step);
                if axis == Vertical {
                    p.y = p.y.saturating_add(delta).clamp(0, bottom.max(0))
                } else if !c.left_to_right && right < 0 {
                    p.x = right
                } else {
                    p.x = p.x.saturating_add(delta).clamp(0, right.max(0))
                }
            }
        }
        c.viewport.set_view_position(p);
        self.sync_scroll_pane_with_viewport(c);
        true
    }
}

/// Resolve split pane actions against the current AWT focus cycle.
pub struct SplitFocus<'a> {
    pub tree: &'a SwingUtilities,
    pub policy: &'a dyn crate::managers::FocusManager,
    pub candidates: &'a [crate::managers::FocusCandidate],
    pub owner: Option<usize>,
    pub splits: &'a std::collections::BTreeMap<usize, [Option<usize>; 2]>,
}
impl SplitFocus<'_> {
    fn parent(&self, id: usize) -> Option<usize> {
        self.tree
            .ancestors(id)
            .skip(1)
            .find(|n| self.splits.contains_key(n))
    }
    fn first(&self, root: usize) -> Option<usize> {
        let mut stack = vec![root];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(children) = self.splits.get(&id) {
                stack.extend(children.iter().rev().flatten().copied());
            } else {
                let nodes: Vec<_> = self
                    .candidates
                    .iter()
                    .cloned()
                    .filter(|c| self.tree.is_descending_from(c.id, id))
                    .collect();
                if let Some(target) = self.policy.first_component(&nodes, false) {
                    return Some(target);
                }
            }
        }
        None
    }
    pub fn target(&self, id: usize, action: &str) -> Option<usize> {
        let sides = self.splits.get(&id)?;
        match action {
            "startResize" => {
                if self.owner == Some(id) {
                    self.parent(id)
                } else {
                    Some(id)
                }
            }
            "focusOutForward" | "focusOutBackward" => {
                let mut seen = std::collections::BTreeSet::new();
                let mut current = id;
                while seen.insert(current) {
                    current = self.policy.component_after(
                        self.candidates,
                        current,
                        action == "focusOutBackward",
                    )?;
                    if !self.tree.is_descending_from(current, id) {
                        return Some(current);
                    }
                }
                None
            }
            "toggleFocus" => {
                let within = |side| {
                    self.owner
                        .is_some_and(|n| self.tree.is_descending_from(n, side))
                };
                let mut current = id;
                let next = loop {
                    let [left, right] = self.splits[&current];
                    if left.is_some_and(within)
                        && let Some(target) = right.and_then(|n| self.first(n))
                    {
                        break target;
                    }
                    let Some(parent) = self.parent(current) else {
                        break left
                            .and_then(|n| self.first(n))
                            .or_else(|| right.and_then(|n| self.first(n)))?;
                    };
                    current = parent;
                };
                (!sides
                    .iter()
                    .flatten()
                    .any(|&side| within(side) && self.tree.is_descending_from(next, side)))
                .then_some(next)
            }
            _ => None,
        }
    }
}
impl BasicSplitPaneUI {
    pub fn perform_action<T>(
        &self,
        c: &mut JSplitPane<T>,
        id: usize,
        name: &str,
        focus: &SplitFocus<'_>,
        request: impl FnOnce(usize) -> bool,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        if matches!(
            name,
            "startResize" | "toggleFocus" | "focusOutForward" | "focusOutBackward"
        ) {
            return focus.target(id, name).is_some_and(request);
        }
        if focus.owner != Some(id) {
            return false;
        }
        let p = self.divider_location(c);
        let pos = match name {
            "negativeIncrement" => p.saturating_sub(3).max(0),
            "positiveIncrement" => p.saturating_add(3),
            "selectMin" => 0,
            "selectMax" => {
                if c.orientation == Orientation::Vertical {
                    c.size.height - self.insets.bottom
                } else {
                    c.size.width - self.insets.right
                }
            }
            _ => return false,
        };
        c.set_divider_location(pos);
        true
    }
}
