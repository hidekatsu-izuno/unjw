//! Basic list, combo and tab layout.
use super::*;
use crate::choice::{JComboBox, JList, JTabbedPane, ListOrientation, Placement, TabLayoutPolicy};
macro_rules! composite {
    ($ty:ident) => {
        impl<T> Component for $ty<T> {
            fn size(&self) -> Dimension {
                self.component.size()
            }
            fn opaque_background(&self) -> Option<u32> {
                self.component.opaque_background()
            }
            fn accessible_children(&self) -> &[usize] {
                self.component.accessible_children()
            }
        }
    };
}
composite!(JList);
composite!(JComboBox);
composite!(JTabbedPane);
pub struct BasicListUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub selection_foreground: u32,
    pub selection_background: u32,
}
struct Grid {
    heights: Option<crate::size_sequence::SizeSequence>,
    rows: usize,
    columns: usize,
    width: i32,
    height: i32,
    view: Rectangle,
}
impl BasicListUI<'_> {
    fn grid<T: ToString>(&self, c: &JList<T>) -> Grid {
        let items = c.model.items();
        let view = compute_interior_area(&c.component);
        let mut width = c.fixed_cell_width.max(0);
        let mut height = c.fixed_cell_height.max(0);
        let mut heights = None;
        if let Some(renderer) = &c.cell_renderer {
            if c.fixed_cell_width < 0 || c.fixed_cell_height < 0 {
                let mut renderer = renderer.borrow_mut();
                let ui = BasicLabelUI {
                    metrics: self.metrics,
                };
                let mut sizes = vec![];
                for (i, item) in items.iter().enumerate() {
                    let label = renderer.render(item, i, false, false);
                    let d = label
                        .component
                        .preferred_size
                        .or_else(|| ui.preferred_size(label))
                        .unwrap_or_default();
                    if c.fixed_cell_width < 0 {
                        width = width.max(d.width)
                    }
                    if c.fixed_cell_height < 0 {
                        height = height.max(d.height);
                        if c.layout_orientation == ListOrientation::Vertical {
                            sizes.push(d.height.max(0))
                        }
                    }
                }
                if !sizes.is_empty() {
                    heights = Some(crate::size_sequence::SizeSequence::from_sizes(sizes))
                }
            }
        } else if c.fixed_cell_width < 0 || c.fixed_cell_height < 0 {
            let mut sizes = vec![];
            if c.fixed_cell_height < 0 {
                height = self.metrics.height() + 2
            }
            for item in items.iter() {
                let d = BasicHTML::cell_size(self.metrics, item.to_string());
                if c.fixed_cell_width < 0 {
                    width = width.max(d.width + 2)
                }
                if c.fixed_cell_height < 0 {
                    height = height.max(d.height + 2);
                    if c.layout_orientation == ListOrientation::Vertical {
                        sizes.push(d.height + 2)
                    }
                }
            }
            if sizes.iter().any(|&h| h != height) {
                heights = Some(crate::size_sequence::SizeSequence::from_sizes(sizes))
            }
        }
        Grid::new(c, view, width, height, heights)
    }
}
impl Grid {
    fn new<T>(
        c: &JList<T>,
        view: Rectangle,
        width: i32,
        height: i32,
        heights: Option<crate::size_sequence::SizeSequence>,
    ) -> Self {
        let n = c.model.items().len();
        let mut rows = n.max(1);
        let mut columns = 1;
        if c.layout_orientation != ListOrientation::Vertical {
            if c.visible_row_count > 0 {
                rows = c.visible_row_count;
                columns = n.div_ceil(rows).max(1);
                if c.layout_orientation == ListOrientation::HorizontalWrap {
                    rows = n.div_ceil(columns).max(1)
                }
            } else if c.layout_orientation == ListOrientation::VerticalWrap {
                rows = (view.height / height.max(1)).max(1) as usize;
                columns = n.div_ceil(rows).max(1);
            } else {
                columns = (view.width / width.max(1)).max(1) as usize;
                rows = n.div_ceil(columns).max(1)
            }
        }
        Grid {
            heights,
            rows,
            columns,
            width,
            height,
            view,
        }
    }
}
impl Grid {
    fn bounds<T>(&self, c: &JList<T>, i: usize) -> Rectangle {
        let (row, column) = match c.layout_orientation {
            ListOrientation::Vertical => (i, 0),
            ListOrientation::VerticalWrap => (i % self.rows, i / self.rows),
            ListOrientation::HorizontalWrap => (i / self.columns, i % self.columns),
        };
        let w = if c.layout_orientation == ListOrientation::Vertical {
            self.view.width
        } else {
            self.width
        };
        let x = if c.component.right_to_left {
            self.view.width - w * (column as i32 + 1)
        } else {
            column as i32 * w
        };
        Rectangle::new(
            self.view.x + x,
            self.view.y
                + self
                    .heights
                    .as_ref()
                    .map_or_else(|| row as i32 * self.height, |h| h.position(row)),
            w,
            self.heights.as_ref().map_or(self.height, |h| h.size(row)),
        )
    }
}
impl<T: ToString> ComponentUI<JList<T>> for BasicListUI<'_> {
    fn preferred_size(&self, c: &JList<T>) -> Option<Dimension> {
        self.grid(c).preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JList<T>) {
        let grid = self.grid(c);
        for (i, value) in c.model.items().iter().enumerate() {
            let bounds = grid.bounds(c, i);
            let clip = grid.view.intersection(bounds);
            if clip.width == 0 || clip.height == 0 {
                continue;
            }
            let selected = c.selection.selected().contains(&i);
            if let Some(renderer) = &c.cell_renderer {
                let mut renderer = renderer.borrow_mut();
                let label = renderer.render(
                    value,
                    i,
                    selected,
                    c.focused && c.selection.lead() == Some(i),
                );
                let component = &label.component;
                if component.opaque
                    && let Some(bg) = component.background
                {
                    g.fill(bg, bounds)
                }
                BasicLabelUI {
                    metrics: self.metrics,
                }
                .paint_in(
                    g,
                    label,
                    component.disabled || c.component.disabled,
                    component.insets().interior(bounds),
                );
                if let Some(border) = &component.border {
                    border.paint(g, bounds)
                }
                continue;
            }
            let color = if selected {
                g.fill(self.selection_background, bounds);
                self.selection_foreground
            } else {
                c.component.foreground.unwrap_or(0xff000000)
            };
            BasicHTML::paint_cell(
                g,
                self.metrics,
                value.to_string(),
                color,
                bounds.inset(1, 1, 1, 1),
                c.component.right_to_left,
            )
        }
    }
}
impl<T: ToString> ListUI<JList<T>> for BasicListUI<'_> {
    fn location_to_index(&self, c: &JList<T>, p: Point) -> Option<usize> {
        self.grid(c).location_to_index(c, p)
    }
    fn index_to_location(&self, c: &JList<T>, i: usize) -> Option<Point> {
        self.grid(c).index_to_location(c, i)
    }
    fn cell_bounds(&self, c: &JList<T>, a: usize, b: usize) -> Option<Rectangle> {
        self.grid(c).cell_bounds(c, a, b)
    }
}
impl<T> ComponentUI<JList<T>> for Grid {
    fn paint(&self, g: &mut dyn Graphics, c: &JList<T>) {
        if let Some(color) = c.opaque_background() {
            g.fill(color, self.view);
        }
    }
    fn preferred_size(&self, c: &JList<T>) -> Option<Dimension> {
        if c.model.items().is_empty() {
            return Some(Dimension::default());
        }
        let grid = self;
        Some(include_insets(
            Dimension::new(
                grid.columns as i32 * grid.width,
                grid.heights
                    .as_ref()
                    .map_or_else(|| grid.rows as i32 * grid.height, |h| h.position(grid.rows)),
            ),
            c.component.insets(),
        ))
    }
}
impl<T> ListUI<JList<T>> for Grid {
    fn location_to_index(&self, c: &JList<T>, p: Point) -> Option<usize> {
        let last = c.model.items().len().checked_sub(1)?;
        let g = self;
        let row = g.heights.as_ref().map_or_else(
            || ((p.y - g.view.y) / g.height.max(1)).max(0) as usize,
            |h| h.index((p.y - g.view.y).max(0)),
        );
        let x = if c.component.right_to_left {
            g.view.x + g.view.width - p.x - 1
        } else {
            p.x - g.view.x
        };
        let col = ((x / g.width.max(1)).max(0) as usize).min(g.columns - 1);
        Some(
            match c.layout_orientation {
                ListOrientation::Vertical => row,
                ListOrientation::VerticalWrap => col * g.rows + row.min(g.rows - 1),
                ListOrientation::HorizontalWrap => row.min(g.rows - 1) * g.columns + col,
            }
            .min(last),
        )
    }
    fn index_to_location(&self, c: &JList<T>, i: usize) -> Option<Point> {
        c.model.items().get(i)?;
        let r = self.bounds(c, i);
        Some(Point { x: r.x, y: r.y })
    }
    fn cell_bounds(&self, c: &JList<T>, a: usize, b: usize) -> Option<Rectangle> {
        let grid = self;
        let n = c.model.items().len();
        if a.min(b) >= n {
            return None;
        }
        let r = grid.bounds(c, a.min(b));
        let s = grid.bounds(c, a.max(b).min(n - 1));
        let mut result = r.union(s);
        match c.layout_orientation {
            ListOrientation::HorizontalWrap if r.y != s.y => {
                result.x = 0;
                result.width = c.size().width
            }
            ListOrientation::VerticalWrap if r.x != s.x => {
                result.y = 0;
                result.height = c.size().height
            }
            _ => (),
        }
        Some(result)
    }
}

/// A snapshot of application renderer sizes. Only variable heights need
/// per-row storage. Fixed cells also work for very large virtual models.
pub struct ListGeometry {
    list: JList<()>,
    grid: Grid,
}
impl ListGeometry {
    pub fn column_count(&self) -> i32 {
        self.grid.columns.max(1) as i32
    }

    pub fn new(list: JList<()>, sizes: &[Dimension]) -> Self {
        let width = if list.fixed_cell_width >= 0 {
            list.fixed_cell_width
        } else {
            sizes.iter().map(|d| d.width).max().unwrap_or(0)
        };
        let height = if list.fixed_cell_height >= 0 {
            list.fixed_cell_height
        } else {
            sizes.iter().map(|d| d.height).max().unwrap_or(0)
        };
        let heights = if list.fixed_cell_height < 0
            && list.layout_orientation == ListOrientation::Vertical
            && !sizes.is_empty()
        {
            Some(crate::size_sequence::SizeSequence::from_sizes(
                sizes.iter().map(|d| d.height.max(0)).collect(),
            ))
        } else {
            None
        };
        let grid = Grid::new(
            &list,
            compute_interior_area(&list.component),
            width,
            height,
            heights,
        );
        Self { list, grid }
    }
    pub fn preferred(&self) -> Dimension {
        self.grid.preferred_size(&self.list).unwrap_or_default()
    }
    pub fn bounds(&self, a: usize, b: usize) -> Option<Rectangle> {
        self.grid.cell_bounds(&self.list, a, b)
    }
    pub fn index(&self, p: Point) -> Option<usize> {
        self.grid.location_to_index(&self.list, p)
    }
    pub fn viewport(
        &self,
        extent: Dimension,
        font: Option<i32>,
    ) -> crate::choice::ListViewport<'_, ()> {
        self.list.viewport(&self.grid, extent, font)
    }
}
pub struct BasicComboPopup;
impl BasicComboPopup {
    pub fn compute_popup_bounds(
        mut rect: Rectangle,
        screen: Rectangle,
        border: Insets,
    ) -> Rectangle {
        let edge = border.top + border.bottom;
        let available = screen.height - edge;
        if rect.y + rect.height > screen.y + available {
            if rect.height <= -screen.y - edge {
                rect.y = -rect.height - edge
            } else {
                rect.y = screen.y + ((available - rect.height) / 2).max(0);
                rect.height = available.min(rect.height)
            }
        }
        rect
    }
    pub fn height_for_rows(
        heights: &[i32],
        rows: usize,
        fallback: i32,
        viewport: Insets,
        scroll: Insets,
    ) -> i32 {
        let height = heights.iter().take(rows).sum::<i32>();
        (if height == 0 { fallback } else { height })
            + viewport.top
            + viewport.bottom
            + scroll.top
            + scroll.bottom
    }
}
pub struct BasicComboBoxUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub padding: Insets,
}
impl BasicComboBoxUI<'_> {
    pub(crate) fn paint_renderer<T: PartialEq>(
        &self,
        g: &mut dyn Graphics,
        c: &JComboBox<T>,
        bounds: Rectangle,
        selected: bool,
    ) -> bool {
        let (Some(renderer), Some(item)) = (&c.renderer, c.model.selected()) else {
            return false;
        };
        let mut renderer = renderer.borrow_mut();
        let label = renderer.render_display(item, selected);
        let component = &label.component;
        if component.opaque
            && let Some(bg) = component.background
        {
            g.fill(bg, bounds)
        }
        BasicLabelUI {
            metrics: self.metrics,
        }
        .paint_in(
            g,
            label,
            component.disabled || c.component.disabled,
            component.insets().interior(bounds),
        );
        if let Some(border) = &component.border {
            border.paint(g, bounds)
        }
        true
    }
    pub fn current_value_bounds<T>(&self, c: &JComboBox<T>) -> Rectangle {
        let mut r = compute_interior_area(&c.component);
        let button = r.height.min(r.width);
        if c.component.right_to_left {
            r.x += button
        }
        r.width -= button;
        self.padding.interior(r)
    }
}
impl<T: PartialEq + ToString> ComponentUI<JComboBox<T>> for BasicComboBoxUI<'_> {
    fn preferred_size(&self, c: &JComboBox<T>) -> Option<Dimension> {
        let items = match &c.prototype_display_value {
            Some(value) => std::slice::from_ref(value),
            None => c.model.list().items(),
        };
        let mut size = Dimension::default();
        let ui = BasicLabelUI {
            metrics: self.metrics,
        };
        for value in items {
            let measured = if let Some(renderer) = &c.renderer {
                let mut renderer = renderer.borrow_mut();
                let label = renderer.render_display(value, false);
                label
                    .component
                    .preferred_size
                    .or_else(|| ui.preferred_size(label))
                    .unwrap_or_default()
            } else {
                BasicHTML::cell_size(self.metrics, value.to_string())
            };
            size.width = size.width.max(measured.width);
            size.height = size.height.max(measured.height);
        }
        if items.is_empty() {
            size = Dimension::new(self.metrics.width(" "), self.metrics.height())
        }
        let mut d = include_insets(size, self.padding);
        d.width += d.height;
        Some(include_insets(d, c.component.insets()))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JComboBox<T>) {
        if !c.editable {
            if self.paint_renderer(g, c, self.current_value_bounds(c), false) {
                return;
            }
            if let Some(v) = c.model.selected() {
                BasicHTML::paint_cell(
                    g,
                    self.metrics,
                    v.to_string(),
                    c.component.foreground.unwrap_or(0xff000000),
                    self.current_value_bounds(c),
                    c.component.right_to_left,
                )
            }
        }
    }
}
impl<T: PartialEq + ToString> ComboBoxUI<JComboBox<T>> for BasicComboBoxUI<'_> {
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
pub struct BasicTabbedPaneUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub tab_insets: Insets,
    pub area_insets: Insets,
    pub text_icon_gap: i32,
    pub selected_color: u32,
    pub scroll_offset: i32,
}
impl BasicTabbedPaneUI<'_> {
    pub(crate) fn layout<T>(&self, c: &JTabbedPane<T>) -> (Vec<Rectangle>, usize) {
        let r = self
            .area_insets
            .interior(compute_interior_area(&c.component));
        let horizontal = matches!(c.placement, Placement::Top | Placement::Bottom);
        let sizes: Vec<_> = c
            .tabs()
            .iter()
            .map(|tab| {
                let icon = tab
                    .icon
                    .map(|id| self.metrics.icon_size(id))
                    .unwrap_or_default();
                let gap = if tab.icon.is_some() && !tab.title.is_empty() {
                    self.text_icon_gap
                } else {
                    0
                };
                include_insets(
                    Dimension::new(
                        self.metrics.width(&tab.title) + icon.width + gap + 3,
                        self.metrics.height().max(icon.height) + 2,
                    ),
                    self.tab_insets,
                )
            })
            .collect();
        let width = sizes.iter().map(|s| s.width).max().unwrap_or(0);
        let height = sizes.iter().map(|s| s.height).max().unwrap_or(0);
        let max = if horizontal { r.width } else { r.height };
        let mut result = Vec::new();
        let mut run = 0;
        let mut pos = if c.layout_policy == TabLayoutPolicy::Scroll {
            -self.scroll_offset
        } else {
            0
        };
        for d in sizes {
            let span = if horizontal { d.width } else { height };
            if c.layout_policy == TabLayoutPolicy::Wrap && pos > 0 && pos + span > max {
                pos = 0;
                run += 1
            }
            let bounds = if horizontal {
                let x = if c.component.right_to_left {
                    r.x + r.width - pos - span
                } else {
                    r.x + pos
                };
                let y = if c.placement == Placement::Top {
                    r.y + run * height
                } else {
                    r.y + r.height - (run + 1) * height
                };
                Rectangle::new(x, y, d.width, height)
            } else {
                let x = if c.placement == Placement::Left {
                    r.x + run * width
                } else {
                    r.x + r.width - (run + 1) * width
                };
                Rectangle::new(x, r.y + pos, width, height)
            };
            result.push(bounds);
            pos += span;
        }
        let count = if result.is_empty() {
            0
        } else {
            run as usize + 1
        };
        (result, count)
    }
}
impl<T> ComponentUI<JTabbedPane<T>> for BasicTabbedPaneUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTabbedPane<T>) {
        self.paint_tabs(g, c, |g, b, _, selected| {
            g.fill(
                if selected {
                    self.selected_color
                } else {
                    c.component.background.unwrap_or(0xffcccccc)
                },
                b,
            );
            g.stroke(0xff808080, b, 1., 0);
        })
    }
}
impl BasicTabbedPaneUI<'_> {
    pub(crate) fn paint_tabs<T>(
        &self,
        g: &mut dyn Graphics,
        c: &JTabbedPane<T>,
        mut background: impl FnMut(&mut dyn Graphics, Rectangle, usize, bool),
    ) {
        let rects = self.layout(c).0;
        let selected = c.model.selected_index() as usize;
        for i in (0..rects.len())
            .filter(|&i| i != selected)
            .chain((selected < rects.len()).then_some(selected))
        {
            let b = rects[i];
            let tab = &c.tabs()[i];
            background(g, b, i, i == selected);
            if tab.tab_component.is_some() {
                continue;
            }
            let icon = if tab.enabled {
                tab.icon
            } else {
                tab.disabled_icon.or(tab.icon)
            };
            let mut label = JLabel::new(Some(tab.title.clone()), icon, Alignment::Center);
            label.icon_text_gap = self.text_icon_gap;
            label.component.right_to_left = c.component.right_to_left;
            let layout =
                layout_compound_label(&label, self.metrics, self.tab_insets.interior(b), icon);
            if let Some(id) = icon {
                let area = layout.icon_bounds;
                g.tile(id, area, (area.x, area.y))
            }
            let color = if tab.enabled {
                c.component.foreground.unwrap_or(0xff000000)
            } else {
                0xff808080
            };
            layout.paint_text(
                g,
                self.metrics,
                tab.mnemonic_index,
                color,
                layout.text_bounds,
            )
        }
    }
}
impl<T> TabbedPaneUI<JTabbedPane<T>> for BasicTabbedPaneUI<'_> {
    fn tab_for_coordinate(&self, c: &JTabbedPane<T>, p: Point) -> Option<usize> {
        self.layout(c)
            .0
            .iter()
            .position(|b| b.contains(Rectangle::new(p.x, p.y, 1, 1)))
    }
    fn tab_bounds(&self, c: &JTabbedPane<T>, i: usize) -> Rectangle {
        self.layout(c).0.get(i).copied().unwrap_or_default()
    }
    fn tab_run_count(&self, c: &JTabbedPane<T>) -> usize {
        self.layout(c).1
    }
}

impl BasicListUI<'_> {
    /// Run a List.actionMap command and return the cell to reveal, if any.
    pub fn perform_action<T: ToString>(
        &self,
        list: &mut JList<T>,
        action: &str,
        visible: Rectangle,
    ) -> Option<Rectangle> {
        use crate::{ListSelectionModel, SelectionMode};
        if list.component.disabled {
            return None;
        }
        let n = list.model.items().len();
        let last = n.checked_sub(1)?;
        let lead = list.selection.lead().filter(|&i| i < n);
        let anchor = list.selection.anchor().filter(|&i| i < n);
        let extend = action.ends_with("ExtendSelection") || action == "extendTo";
        let move_only = action.ends_with("ChangeLead")
            && list.selection.mode() == SelectionMode::MultipleIntervals;
        let name = action
            .strip_suffix("ExtendSelection")
            .or_else(|| action.strip_suffix("ChangeLead"))
            .unwrap_or(action);
        let grid = self.grid(list);
        let target = match name {
            "selectAll" if list.selection.mode() == SelectionMode::Single => {
                lead.or(list.selected_index()).unwrap_or(0)
            }
            "selectAll" => {
                list.selection.select_all_preserving_lead(n);
                list.component.repaint();
                return None;
            }
            "clearSelection" => {
                list.selection.clear();
                list.component.repaint();
                return None;
            }
            "toggleAndAnchor" | "addToSelection" => {
                let i = lead?;
                let model = &mut list.selection;
                if name == "toggleAndAnchor" {
                    if model.selected().contains(&i) {
                        model.remove_interval(i, i)
                    } else {
                        model.add_interval(i, i)
                    }
                } else if !model.selected().contains(&i) {
                    let adjusting = model.adjusting();
                    model.set_adjusting(true);
                    model.add_interval(i, i);
                    model.set_anchor_selection_index(anchor);
                    model.set_adjusting(adjusting);
                }
                list.component.repaint();
                return None;
            }
            "moveSelectionTo" | "extendTo" => lead?,
            "selectFirstRow" => 0,
            "selectLastRow" => last,
            "selectNextRow" | "selectPreviousRow" => {
                let step = if list.layout_orientation == ListOrientation::HorizontalWrap {
                    grid.columns
                } else {
                    1
                };
                match (lead, name == "selectNextRow") {
                    _ if n == 1 => 0,
                    (None, true) => 0,
                    (None, false) => last,
                    (Some(i), true) => i.checked_add(step)?,
                    (Some(i), false) => i.checked_sub(step)?,
                }
            }
            "selectNextColumn" | "selectPreviousColumn" => {
                if list.layout_orientation == ListOrientation::Vertical {
                    return None;
                }
                if let Some(i) = lead.filter(|_| n > 1) {
                    let (column, step) =
                        if list.layout_orientation == ListOrientation::HorizontalWrap {
                            (i % grid.columns, 1)
                        } else {
                            (i / grid.rows, grid.rows)
                        };
                    if name == "selectNextColumn" {
                        if column + 1 >= grid.columns {
                            return None;
                        }
                        i.checked_add(step)?
                    } else {
                        if column == 0 {
                            return None;
                        }
                        i.checked_sub(step)?
                    }
                } else {
                    0
                }
            }
            "scrollUp" | "scrollDown" => {
                use crate::panes::Scrollable;
                let direction = if name == "scrollDown" { 1 } else { -1 };
                let horizontal = list.layout_orientation == ListOrientation::VerticalWrap
                    && list.visible_row_count == 0;
                let axis = if horizontal {
                    Orientation::Horizontal
                } else {
                    Orientation::Vertical
                };
                let viewport =
                    list.viewport(self, Dimension::new(visible.width, visible.height), None);
                let mut r = visible;
                let edge = |r| {
                    if direction > 0 {
                        viewport.last_visible_index(r)
                    } else {
                        viewport.first_visible_index(r)
                    }
                };
                if edge(r) == lead {
                    let amount = viewport
                        .block_increment(r, axis, direction)
                        .saturating_mul(direction);
                    if !horizontal {
                        r.y = r.y.saturating_add(amount)
                    } else if list.component.right_to_left {
                        r.x = r.x.saturating_sub(amount)
                    } else {
                        r.x = r.x.saturating_add(amount)
                    }
                }
                edge(r).unwrap_or(if direction > 0 { last } else { 0 })
            }
            _ => return None,
        };
        if target >= n {
            return None;
        }
        if extend {
            list.selection.set_interval(anchor.unwrap_or(0), target)
        } else if move_only {
            list.selection.move_lead_selection_index(Some(target))
        } else {
            list.set_selected_index(target)
        }
        list.component.repaint();
        Some(grid.bounds(list, target))
    }
}

#[derive(Default)]
pub struct TabFocus {
    pub index: Option<usize>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum TabAction {
    FocusPane,
    FocusVisibleComponent,
    Reveal(usize),
}
impl BasicTabbedPaneUI<'_> {
    pub fn perform_action<T>(
        &self,
        pane: &mut JTabbedPane<T>,
        focus: &mut TabFocus,
        name: &str,
        selection_follows_focus: bool,
    ) -> Option<TabAction> {
        if pane.component.disabled {
            return None;
        }
        let tabs = pane.tabs();
        let count = tabs.len();
        if count == 0 {
            return None;
        }
        let selected = usize::try_from(pane.model.selected_index()).ok();
        let current = if selection_follows_focus {
            selected
        } else {
            focus.index.filter(|&i| i < count).or(selected)
        }
        .unwrap_or(0);
        let horizontal = matches!(pane.placement, Placement::Top | Placement::Bottom);
        let (bounds, runs) = self.layout(pane);
        let at = bounds[current];
        let line = |r: Rectangle| if horizontal { r.y } else { r.x };
        let cycle = |from: usize, forward: bool, same_run: bool| {
            (1..=count)
                .map(|step| {
                    if forward {
                        (from + step) % count
                    } else {
                        (from + count - step) % count
                    }
                })
                .find(|&i| tabs[i].enabled && (!same_run || line(bounds[i]) == line(at)))
        };
        let name = match name {
            "navigatePageDown" => {
                if horizontal {
                    "navigateRight"
                } else {
                    "navigateDown"
                }
            }
            "navigatePageUp" => {
                if horizontal {
                    "navigateLeft"
                } else {
                    "navigateUp"
                }
            }
            other => other,
        };
        let next = match name {
            "requestFocus" => return Some(TabAction::FocusPane),
            "requestFocusForVisibleComponent" => return Some(TabAction::FocusVisibleComponent),
            "selectTabWithFocus" => current,
            "navigateNext" | "navigatePrevious" => cycle(current, name == "navigateNext", false)?,
            "navigateLeft" | "navigateRight" | "navigateUp" | "navigateDown" => {
                let forward = matches!(name, "navigateDown" | "navigateRight");
                if matches!(name, "navigateLeft" | "navigateRight") == horizontal {
                    cycle(
                        current,
                        forward != (horizontal && pane.component.right_to_left),
                        true,
                    )?
                } else {
                    if runs < 2 {
                        return None;
                    }
                    let mut lines: Vec<_> = bounds.iter().copied().map(line).collect();
                    lines.dedup();
                    if lines.first() > lines.last() {
                        lines.reverse()
                    }
                    let run = lines.iter().position(|&v| v == line(at))?;
                    let target = lines[if forward {
                        (run + 1) % runs
                    } else {
                        (run + runs - 1) % runs
                    }];
                    let center = if horizontal {
                        at.x + at.width / 2
                    } else {
                        at.y + at.height / 2
                    };
                    let i = bounds.iter().position(|&r| {
                        let (start, length) = if horizontal {
                            (r.x, r.width)
                        } else {
                            (r.y, r.height)
                        };
                        line(r) == target && center >= start && center < start + length
                    })?;
                    if tabs[i].enabled {
                        i
                    } else {
                        cycle(i, true, false)?
                    }
                }
            }
            _ => return None,
        };
        if !tabs[next].enabled {
            return None;
        }
        focus.index = Some(next);
        if selection_follows_focus || name == "selectTabWithFocus" {
            pane.set_selected_index(next as i32);
        }
        pane.component.repaint();
        Some(TabAction::Reveal(next))
    }
}

/// Incremental search used by list, tree and combo box keyboard handlers.
#[derive(Default)]
pub struct TypeAhead {
    last: Option<i64>,
    typed: String,
    prefix: String,
}
impl TypeAhead {
    pub fn reset(&mut self) {
        self.last = None
    }
    pub fn search(
        &mut self,
        key: char,
        when: i64,
        timeout: i64,
        selected: Option<usize>,
        count: usize,
        mut label: impl FnMut(usize) -> String,
    ) -> Option<usize> {
        let consecutive = self
            .last
            .replace(when)
            .is_some_and(|t| when.wrapping_sub(t) < timeout);
        if !consecutive {
            self.typed.clear()
        }
        self.typed.push(key);
        let repeat = consecutive && self.prefix.chars().eq([key]);
        if !repeat {
            self.prefix.clone_from(&self.typed)
        }
        let start = selected.map_or(0, |i| i + usize::from(repeat || !consecutive));
        let prefix = self.prefix.to_uppercase();
        (0..count)
            .map(|i| (i + start) % count)
            .find(|&i| label(i).to_uppercase().starts_with(&prefix))
    }
}
#[derive(Default)]
pub struct ComboNavigation {
    pub no_action_on_navigation: bool,
    pub show_popup_on_navigation: bool,
    pub enter_selects: bool,
    pub table_editor: bool,
    pub search: TypeAhead,
}
impl ComboNavigation {
    pub fn typed<T: PartialEq + ToString>(
        &mut self,
        c: &mut JComboBox<T>,
        key: char,
        when: i64,
        timeout: i64,
    ) -> bool {
        if c.component.disabled || key.is_control() {
            return false;
        }
        let i = self.search.search(
            key,
            when,
            timeout,
            c.selected_index(),
            c.item_count(),
            |i| c.model.list().items()[i].to_string(),
        );
        i.is_some_and(|i| c.set_selected_index(Some(i)))
    }
    pub fn perform_action<T: PartialEq>(
        &mut self,
        c: &mut JComboBox<T>,
        name: &str,
        mut root_enter: impl FnMut() -> bool,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        let visible = c.is_popup_visible();
        let n = c.item_count();
        let defer = visible && self.no_action_on_navigation;
        let current = c.popup_index();
        self.search.reset();
        match name {
            "hidePopup" if visible => c.cancel_popup(),
            "spacePopup" if c.editable => return false,
            "togglePopup" | "spacePopup" => {
                if self.table_editor && (visible || name == "spacePopup") {
                    c.set_selected_index(current);
                } else {
                    c.set_popup_visible(!visible)
                }
            }
            "enterPressed" if visible => {
                if (defer || !c.editable || self.enter_selects || self.table_editor)
                    && current.is_some()
                {
                    c.set_selected_index(current);
                }
                c.set_popup_visible(false)
            }
            "enterPressed" => {
                let commit = self.table_editor && !c.editable;
                if commit {
                    c.set_selected_item(c.model.selected().cloned());
                }
                return root_enter() || commit;
            }
            "selectNext" if !visible => c.set_popup_visible(true),
            "selectPrevious" if !visible => {
                if self.show_popup_on_navigation {
                    c.set_popup_visible(true)
                }
            }
            "selectNext2" if !visible && (c.editable || self.table_editor) => {
                c.set_popup_visible(true)
            }
            "selectPrevious2" if !visible && c.editable => c.set_popup_visible(true),
            "selectNext" | "selectNext2" | "selectPrevious" | "selectPrevious2" => {
                let next = if name.starts_with("selectNext") {
                    Some(current.map_or(0, |i| i + 1)).filter(|&i| i < n)
                } else {
                    current.and_then(|i| i.checked_sub(1))
                };
                if let Some(i) = next {
                    c.popup_index = Some(i);
                    if !self.table_editor && !defer {
                        c.set_selected_index(Some(i));
                    }
                    c.component.repaint()
                }
            }
            "pageUpPassThrough" | "pageDownPassThrough" | "homePassThrough" | "endPassThrough"
                if n > 0 =>
            {
                let pos = if defer { current } else { c.selected_index() }.map_or(-1, |i| i as i64);
                let page = i64::from(c.maximum_row_count);
                let next = match name {
                    "homePassThrough" => 0,
                    "endPassThrough" => n as i64 - 1,
                    "pageUpPassThrough" => pos - page,
                    _ => pos + page,
                }
                .clamp(0, n as i64 - 1) as usize;
                if defer {
                    c.popup_index = Some(next);
                    c.component.repaint()
                } else {
                    c.set_selected_index(Some(next));
                }
            }
            _ => return false,
        }
        true
    }
}
