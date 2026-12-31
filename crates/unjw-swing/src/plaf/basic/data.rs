//! Basic delegates for tabular and hierarchical data.
use super::*;
use crate::{
    TreePath,
    table_view::{JTable, JTableHeader},
    tree_view::JTree,
};
impl<T> Component for JTable<T> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
impl<T> Component for JTree<T> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
impl Component for JTableHeader {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct DefaultTableCellRenderer {
    pub foreground: u32,
    pub background: u32,
    pub selection_foreground: u32,
    pub selection_background: u32,
    pub focus: Option<u32>,
    pub alternate: Option<u32>,
}
impl Default for DefaultTableCellRenderer {
    fn default() -> Self {
        Self {
            foreground: 0xff000000,
            background: 0xffffffff,
            selection_foreground: 0xff000000,
            selection_background: 0xffb8cfe5,
            focus: Some(0xff6382bf),
            alternate: None,
        }
    }
}
impl DefaultTableCellRenderer {
    pub fn render(
        &self,
        g: &mut dyn Graphics,
        bounds: Rectangle,
        text: &str,
        row: usize,
        selected: bool,
        focused: bool,
    ) {
        let mut fg = self.foreground;
        let mut bg = self.background;
        if selected {
            fg = self.selection_foreground;
            bg = self.selection_background
        } else if row % 2 == 1 {
            bg = self.alternate.unwrap_or(bg)
        }
        g.fill(bg, bounds);
        if focused {
            if let Some(color) = self.focus {
                g.stroke(color, bounds, 1., 0)
            }
        }
        if !text.is_empty() {
            g.label(text, fg, bounds.inset(1, 1, 1, 1))
        }
    }
}
pub struct BasicTableUI {
    pub renderer: DefaultTableCellRenderer,
    pub grid_color: u32,
    pub horizontal_lines: bool,
    pub vertical_lines: bool,
    pub focused: bool,
    pub clip: Option<Rectangle>,
}
impl Default for BasicTableUI {
    fn default() -> Self {
        Self {
            renderer: Default::default(),
            grid_color: 0xff7a8a99,
            horizontal_lines: true,
            vertical_lines: true,
            focused: false,
            clip: None,
        }
    }
}
impl<T: Ord + ToString> ComponentUI<JTable<T>> for BasicTableUI {
    fn preferred_size(&self, c: &JTable<T>) -> Option<Dimension> {
        let width = c
            .columns
            .columns
            .iter()
            .fold(0i32, |sum, col| sum.saturating_add(col.widths.preferred));
        Some(include_insets(
            Dimension::new(width, c.total_height()),
            c.component.insets(),
        ))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JTable<T>) {
        self.paint_cells(g, c, None)
    }
}
impl BasicTableUI {
    pub fn paint_with_metrics<T: Ord + ToString>(
        &self,
        g: &mut dyn Graphics,
        c: &JTable<T>,
        metrics: &dyn FontMetrics,
    ) {
        self.paint_cells(g, c, Some(metrics))
    }
    fn paint_cells<T: Ord + ToString>(
        &self,
        g: &mut dyn Graphics,
        c: &JTable<T>,
        metrics: Option<&dyn FontMetrics>,
    ) {
        let area = compute_interior_area(&c.component);
        let clip = self.clip.map_or(area, |r| area.intersection(r));
        if clip.width <= 0 || clip.height <= 0 {
            return;
        }
        let Some(first) = c.row_at_point(clip.y) else {
            return;
        };
        for row in first..c.row_count() {
            for col in 0..c.column_count() {
                let outer = c.cell_rect(row, col, true);
                if outer.y >= clip.y + clip.height {
                    return;
                }
                let visible = outer.intersection(clip);
                if visible.width <= 0 || visible.height <= 0 {
                    continue;
                }
                let bounds = c.cell_rect(row, col, false);
                if c.editing_cell() != Some((row, col)) {
                    let renderer = c.cell_renderer(col).unwrap_or(&self.renderer);
                    let label = c.prepare_renderer(renderer, row, col, self.focused, false);
                    let component = &label.component;
                    if component.opaque
                        && let Some(bg) = component.background
                    {
                        g.fill(bg, bounds)
                    }
                    if let Some(border) = &component.border {
                        border.paint(g, bounds)
                    }
                    if let Some(&color) =
                        component.client_property::<u32>("Table.focusCellHighlightBorder")
                    {
                        g.stroke(color, bounds, 1., 0)
                    }
                    let mut inner = component.border.as_ref().map_or_else(
                        || bounds.inset(1, 1, 1, 1),
                        |border| border.interior(bounds),
                    );
                    if let Some(metrics) = metrics {
                        BasicLabelUI { metrics }.paint_in(
                            g,
                            &label,
                            component.disabled || c.component.disabled,
                            inner,
                        );
                    } else {
                        if let Some(icon) = label.icon {
                            let size = inner.height.min(inner.width).max(0);
                            let x = if component.right_to_left {
                                inner.x + inner.width - size
                            } else {
                                inner.x
                            };
                            g.image(icon, Rectangle::new(x, inner.y, size, size), None);
                            let advance = size + label.icon_text_gap;
                            inner.width -= advance;
                            if !component.right_to_left {
                                inner.x += advance
                            }
                        }
                        let plain = label
                            .accessible_text()
                            .map(BasicHTML::parsed_text)
                            .or(label.text);
                        if let Some(text) = plain.filter(|s| !s.is_empty())
                            && inner.width > 0
                        {
                            g.label(
                                &text,
                                component.foreground.unwrap_or(self.renderer.foreground),
                                inner,
                            )
                        }
                    }
                }
                let right = outer.x + outer.width - 1;
                let bottom = outer.y + outer.height - 1;
                if self.horizontal_lines {
                    g.line(self.grid_color, outer.x, bottom, right, bottom)
                }
                if self.vertical_lines {
                    g.line(self.grid_color, right, outer.y, right, bottom)
                }
            }
        }
    }
}
impl<T: Ord + ToString> TableUI<JTable<T>> for BasicTableUI {}
pub struct BasicTableHeaderUI<'a, T> {
    pub table: &'a JTable<T>,
    pub metrics: &'a dyn FontMetrics,
}
impl<T: Ord> ComponentUI<JTableHeader> for BasicTableHeaderUI<'_, T> {
    fn preferred_size(&self, c: &JTableHeader) -> Option<Dimension> {
        Some(include_insets(
            Dimension::new(
                self.table.columns.total_column_width(),
                self.table
                    .columns
                    .columns
                    .iter()
                    .filter_map(|c| c.header_value.as_deref())
                    .filter(|s| BasicHTML::is_html_string(s))
                    .map(|s| BasicHTML::cell_size(self.metrics, s.to_owned()).height)
                    .fold(self.metrics.height(), i32::max)
                    + 4,
            ),
            c.component.insets(),
        ))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JTableHeader) {
        let fg = c.component.foreground.unwrap_or(0xff000000);
        let bg = c.component.background.unwrap_or(0xffeeeeee);
        let renderer = crate::internal::DefaultTableCellHeaderRenderer {
            foreground: fg,
            background: bg,
            right_align_arrow: false,
            printing: false,
        };
        for i in (0..self.table.column_count())
            .filter(|i| Some(*i) != c.dragged_column)
            .chain(c.dragged_column)
        {
            let Some(column) = self.table.columns.columns.get(i) else {
                continue;
            };
            let mut r = c.header_rect(self.table, i as i32);
            if Some(i) == c.dragged_column {
                r.x += c.dragged_distance
            }
            let order =
                crate::internal::DefaultTableCellHeaderRenderer::column_sort_order(self.table, i);
            renderer.paint_with_metrics(
                g,
                Some(self.metrics),
                r,
                column.header_value.as_deref().unwrap_or_default(),
                order,
                c.component.right_to_left,
            )
        }
    }
}
impl<T: Ord> TableHeaderUI<JTableHeader> for BasicTableHeaderUI<'_, T> {}
pub struct DefaultTreeCellRenderer {
    pub leaf_icon: Option<usize>,
    pub open_icon: Option<usize>,
    pub closed_icon: Option<usize>,
    pub foreground: u32,
    pub selected_foreground: u32,
    pub selection_background: u32,
    pub selection_border: Option<u32>,
}
impl Default for DefaultTreeCellRenderer {
    fn default() -> Self {
        Self {
            leaf_icon: None,
            open_icon: None,
            closed_icon: None,
            foreground: 0xff000000,
            selected_foreground: 0xff000000,
            selection_background: 0xffb8cfe5,
            selection_border: Some(0xff6382bf),
        }
    }
}
impl DefaultTreeCellRenderer {
    pub fn icon(&self, leaf: bool, expanded: bool) -> Option<usize> {
        if leaf {
            self.leaf_icon
        } else if expanded {
            self.open_icon
        } else {
            self.closed_icon
        }
    }
}
pub struct BasicTreeUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub renderer: DefaultTreeCellRenderer,
    pub left_child_indent: i32,
    pub right_child_indent: i32,
    pub paint_lines: bool,
}
impl<'a> BasicTreeUI<'a> {
    pub fn new(metrics: &'a dyn FontMetrics) -> Self {
        Self {
            metrics,
            renderer: Default::default(),
            left_child_indent: 7,
            right_child_indent: 13,
            paint_lines: true,
        }
    }
    fn bounds<T: ToString>(&self, c: &JTree<T>, node: &crate::Node<T>, y: i32) -> Rectangle {
        let interior = compute_interior_area(&c.component);
        let depth =
            node.level() as i32 + i32::from(c.shows_root_handles) - i32::from(!c.root_visible);
        let indent = depth.max(0) * (self.left_child_indent + self.right_child_indent);
        let icon = self
            .renderer
            .icon(c.model.is_leaf(node), c.is_expanded(node));
        let d = BasicHTML::cell_size(self.metrics, node.user_object().to_string());
        let width = d.width + icon.map_or(0, |id| self.metrics.icon_size(id).width + 4) + 3;
        let h = if c.row_height > 0 {
            c.row_height
        } else {
            (d.height + 2).max(icon.map_or(0, |id| self.metrics.icon_size(id).height))
        };
        let x = if c.component.right_to_left {
            interior.x + interior.width - width - indent
        } else {
            interior.x + indent
        };
        Rectangle::new(x, interior.y + y, width, h)
    }
    pub fn toggle<T>(&self, c: &mut JTree<T>, path: &TreePath<T>) -> bool {
        let Some(n) = path.last() else { return false };
        if c.is_expanded(n) {
            c.collapse(n)
        } else {
            c.expand(n)
        }
    }
}
impl BasicTreeUI<'_> {
    pub(crate) fn paint_rows<T: ToString>(&self, g: &mut dyn Graphics, c: &JTree<T>, lines: bool) {
        let renderer = &self.renderer;
        let rtl = c.component.right_to_left;
        let mut y = 0;
        for node in &c.visible_nodes() {
            let r = self.bounds(c, node, y);
            y += r.height;
            if r.y >= c.size().height {
                break;
            }
            let selected = c.selection.is_selected(node);
            let leaf = c.model.is_leaf(node);
            let expanded = c.is_expanded(node);
            let center = r.y + r.height / 2;
            let edge = if rtl { r.x + r.width } else { r.x };
            let x = edge
                + if rtl {
                    self.right_child_indent
                } else {
                    -self.right_child_indent
                };
            if c.shows_root_handles || node.level() > usize::from(!c.root_visible) {
                if lines {
                    g.line(0xff808080, x, r.y, x, center);
                    g.line(0xff808080, x, center, edge, center)
                }
                if !leaf {
                    let box_rect = Rectangle::new(x - 4, center - 4, 9, 9);
                    g.fill(0xffffffff, box_rect);
                    g.stroke(0xff808080, box_rect, 1., 0);
                    g.line(renderer.foreground, x - 2, center, x + 2, center);
                    if !expanded {
                        g.line(renderer.foreground, x, center - 2, x, center + 2)
                    }
                }
            }
            if c.editing_path
                .as_ref()
                .and_then(|p| p.last())
                .is_some_and(|n| std::rc::Rc::ptr_eq(n, node))
            {
                continue;
            }
            let mut text = r;
            if let Some(icon) = renderer.icon(leaf, expanded) {
                let size = self.metrics.icon_size(icon);
                let b = Rectangle::new(
                    if rtl { r.x + r.width - size.width } else { r.x },
                    center - size.height / 2,
                    size.width,
                    size.height,
                );
                g.tile(icon, b, (b.x, b.y));
                text.width -= size.width + 4;
                if !rtl {
                    text.x += size.width + 4
                }
            }
            if selected {
                g.fill(renderer.selection_background, text);
                if let Some(color) = renderer.selection_border {
                    g.stroke(color, text, 1., 0)
                }
            }
            BasicHTML::paint_cell(
                g,
                self.metrics,
                node.user_object().to_string(),
                if selected {
                    renderer.selected_foreground
                } else {
                    renderer.foreground
                },
                text,
                rtl,
            )
        }
    }
}
impl<T: ToString> ComponentUI<JTree<T>> for BasicTreeUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTree<T>) {
        self.paint_rows(g, c, self.paint_lines)
    }
    fn preferred_size(&self, c: &JTree<T>) -> Option<Dimension> {
        let mut size = Dimension::default();
        let area = compute_interior_area(&c.component);
        for node in &c.visible_nodes() {
            let b = self.bounds(c, node, size.height);
            let width = if c.component.right_to_left {
                area.x + area.width - b.x
            } else {
                b.x - area.x + b.width
            };
            size.width = size.width.max(width);
            size.height += b.height;
        }
        Some(include_insets(size, c.component.insets()))
    }
}
impl<T: ToString> TreeUI<JTree<T>, TreePath<T>> for BasicTreeUI<'_> {
    fn path_bounds(&self, c: &JTree<T>, path: &TreePath<T>) -> Option<Rectangle> {
        let row = usize::try_from(c.row_for_path(path)).ok()?;
        let y = if c.row_height > 0 {
            row as i32 * c.row_height
        } else {
            c.visible_nodes()
                .iter()
                .take(row)
                .map(|n| self.bounds(c, n, 0).height)
                .sum()
        };
        Some(self.bounds(c, path.last()?, y))
    }
    fn path_for_row(&self, c: &JTree<T>, i: usize) -> Option<TreePath<T>> {
        c.path_for_row(i)
    }
    fn row_for_path(&self, c: &JTree<T>, path: &TreePath<T>) -> Option<usize> {
        usize::try_from(c.row_for_path(path)).ok()
    }
    fn row_count(&self, c: &JTree<T>) -> usize {
        c.row_count()
    }
    fn closest_path_for_location(&self, c: &JTree<T>, p: Point) -> Option<TreePath<T>> {
        let mut y = (p.y - c.component.insets().top).max(0);
        if c.row_height > 0 {
            let row = (y / c.row_height) as usize;
            return c.path_for_row(row.min(c.row_count().checked_sub(1)?));
        }
        let nodes = c.visible_nodes();
        for (i, n) in nodes.iter().enumerate() {
            y -= self.bounds(c, n, 0).height;
            if y < 0 {
                return c.path_for_row(i);
            }
        }
        c.path_for_row(nodes.len().checked_sub(1)?)
    }
    fn is_editing(&self, c: &JTree<T>) -> bool {
        c.editing_path.is_some()
    }
    fn stop_editing(&self, c: &mut JTree<T>) -> bool {
        c.stop_editing()
    }
    fn cancel_editing(&self, c: &mut JTree<T>) {
        c.cancel_editing()
    }
    fn start_editing_at_path(&self, c: &mut JTree<T>, path: &TreePath<T>) {
        c.start_editing(path);
    }
    fn editing_path(&self, c: &JTree<T>) -> Option<TreePath<T>> {
        c.editing_path.clone()
    }
}

impl BasicTableUI {
    /// Move along the selected rows/columns without scanning the entire table.
    fn next_cell<T: Ord>(table: &JTable<T>, vertical: bool, forward: bool) -> (usize, usize, bool) {
        let rs = table.row_selection_allowed;
        let cs = table.columns.selection_allowed;
        let rows = &table.rows;
        let cols = &table.columns.selection;
        let count = match (rs, cs) {
            (true, true) => rows.selected().len().saturating_mul(cols.selected().len()),
            (true, false) => rows.selected().len(),
            (false, true) => cols.selected().len(),
            _ => 0,
        };
        let here = rows.lead().zip(cols.lead());
        let stay =
            count > 1 || (count == 1 && !here.is_some_and(|(r, c)| table.is_cell_selected(r, c)));
        let step = |sel: &crate::DefaultListSelectionModel,
                    allowed: bool,
                    n: usize,
                    from: Option<usize>| {
            if stay && allowed {
                let set = sel.selected();
                if forward {
                    let next = from.and_then(|i| set.range(i.saturating_add(1)..n).next().copied());
                    (
                        next.or_else(|| set.first().copied()).unwrap_or(0),
                        next.is_none(),
                    )
                } else {
                    let prev = from.and_then(|i| set.range(..i).next_back().copied());
                    (
                        prev.or_else(|| set.last().copied()).unwrap_or(0),
                        prev.is_none(),
                    )
                }
            } else {
                let next = from
                    .and_then(|i| i.checked_add_signed(if forward { 1 } else { -1 }))
                    .filter(|&i| i < n);
                (
                    next.unwrap_or(if forward { 0 } else { n - 1 }),
                    next.is_none(),
                )
            }
        };
        let row = |from| step(rows, rs, table.row_count(), from);
        let col = |from| step(cols, cs, table.column_count(), from);
        let Some((r, c)) = here else {
            return (row(None).0, col(None).0, stay);
        };
        if vertical {
            let (next, wrap) = row(Some(r));
            (
                next,
                if wrap || (stay && cs && !cols.selected().contains(&c)) {
                    col(Some(c)).0
                } else {
                    c
                },
                stay,
            )
        } else {
            let (next, wrap) = col(Some(c));
            (
                if wrap || (stay && rs && !rows.selected().contains(&r)) {
                    row(Some(r)).0
                } else {
                    r
                },
                next,
                stay,
            )
        }
    }

    pub fn perform_action<T: Ord>(
        &self,
        table: &mut JTable<T>,
        action: &str,
        visible: Rectangle,
    ) -> Option<Rectangle> {
        use crate::{ListSelectionModel, SelectionMode};
        if table.component.disabled {
            return None;
        }
        match action {
            "cancel" => {
                table.cancel_cell_editing();
                return None;
            }
            "selectAll" => {
                table.select_all();
                table.component.repaint();
                return None;
            }
            "clearSelection" => {
                table.clear_selection();
                table.component.repaint();
                return None;
            }
            _ => {}
        }
        let name = ["ChangeLead", "ChangeSelection", "ExtendSelection", "Cell"]
            .iter()
            .find_map(|s| action.strip_suffix(s))
            .unwrap_or(action);
        let vertical = name.ends_with("Row");
        let forward = name.starts_with("selectNext");
        if !matches!(
            name,
            "selectNextRow"
                | "selectPreviousRow"
                | "selectNextColumn"
                | "selectPreviousColumn"
                | "selectFirstRow"
                | "selectLastRow"
                | "selectFirstColumn"
                | "selectLastColumn"
                | "scrollUp"
                | "scrollDown"
                | "scrollLeft"
                | "scrollRight"
                | "moveSelectionTo"
                | "extendTo"
                | "toggleAndAnchor"
                | "addToSelection"
        ) || !table.stop_cell_editing()
        {
            return None;
        }
        let last = table.row_count().checked_sub(1)?;
        let end = table.column_count().checked_sub(1)?;
        let r = table.rows.lead().filter(|&i| i <= last);
        let c = table.columns.selection.lead().filter(|&i| i <= end);
        let (mut row, mut col) = (r.unwrap_or(0), c.unwrap_or(0));
        let mut preserve = false;
        if action.ends_with("Cell") {
            (row, col, preserve) = Self::next_cell(table, vertical, forward)
        } else {
            let b = table.cell_rect(row, col, true);
            match name {
                "selectNextRow" => row = r.map_or(0, |i| (i + 1).min(last)),
                "selectNextColumn" => col = c.map_or(0, |i| (i + 1).min(end)),
                "selectPreviousRow" => row = row.saturating_sub(1),
                "selectPreviousColumn" => col = col.saturating_sub(1),
                "selectFirstRow" => row = 0,
                "selectLastRow" => row = last,
                "selectFirstColumn" => col = 0,
                "selectLastColumn" => col = end,
                "scrollDown" => {
                    row = table
                        .row_at_point(b.y.saturating_add(visible.height.max(b.height)))
                        .unwrap_or(last)
                }
                "scrollUp" => {
                    row = table
                        .row_at_point(
                            b.y.saturating_sub(1)
                                .saturating_sub((visible.height - b.height).max(0)),
                        )
                        .unwrap_or(0)
                }
                "scrollRight" | "scrollLeft" => {
                    let right = name == "scrollRight";
                    let x = if right {
                        b.x.saturating_add(visible.width.max(b.width))
                    } else {
                        b.x.saturating_sub(visible.width)
                    };
                    col = table
                        .column_at_point(x, table.component.bounds.width)
                        .unwrap_or(if right == table.left_to_right { end } else { 0 });
                }
                _ => {
                    r?;
                    c?;
                }
            }
        }
        let lead_only = action.ends_with("ChangeLead")
            && (if vertical {
                table.rows.mode()
            } else {
                table.columns.selection.mode()
            }) == SelectionMode::MultipleIntervals;
        if preserve || lead_only {
            for (model, i) in [(&mut table.rows, row), (&mut table.columns.selection, col)] {
                if preserve {
                    model.set_anchor_selection_index(Some(i))
                }
                model.move_lead_selection_index(Some(i))
            }
        } else if name == "addToSelection" {
            if !table.is_cell_selected(row, col) {
                let anchors = (table.rows.anchor(), table.columns.selection.anchor());
                table.rows.set_adjusting(true);
                table.columns.selection.set_adjusting(true);
                table.change_selection(row, col, true, false);
                table.rows.set_anchor_selection_index(anchors.0);
                table
                    .columns
                    .selection
                    .set_anchor_selection_index(anchors.1);
                table.rows.set_adjusting(false);
                table.columns.selection.set_adjusting(false);
            }
        } else {
            table.change_selection(
                row,
                col,
                name == "toggleAndAnchor",
                action.ends_with("ExtendSelection") || name == "extendTo",
            )
        }
        table.component.repaint();
        Some(table.cell_rect(row, col, false))
    }
}

impl BasicTreeUI<'_> {
    pub fn perform_action<T: ToString>(
        &self,
        tree: &mut JTree<T>,
        action: &str,
        visible: Rectangle,
    ) -> Option<Rectangle> {
        use crate::{DISCONTIGUOUS_TREE, SINGLE_TREE, TreeSelectionEdit::*};
        if tree.component.disabled {
            return None;
        }
        if action == "cancel" {
            self.cancel_editing(tree);
            return None;
        }
        let last = tree.row_count().checked_sub(1)?;
        let lead = tree.lead_selection_path.clone();
        let anchor = tree.anchor_selection_path.clone();
        let row = lead.as_ref().and_then(|path| self.row_for_path(tree, path));
        let name = ["ChangeLead", "ExtendSelection", "ChangeSelection"]
            .iter()
            .find_map(|suffix| action.strip_suffix(suffix))
            .unwrap_or(action);
        let target = match name {
            "selectAll" if tree.selection.selection_mode == SINGLE_TREE => row
                .or_else(|| tree.selection_rows().into_iter().min().map(|v| v as usize))
                .unwrap_or(0),
            "selectAll" | "clearSelection" => {
                if name == "selectAll" {
                    tree.selection_interval(Replace, 0, last)
                } else {
                    tree.clear_selection()
                }
                if row.is_some() || name == "clearSelection" {
                    tree.lead_selection_path = lead
                }
                if name == "clearSelection"
                    || anchor.as_ref().is_some_and(|p| tree.row_for_path(p) >= 0)
                {
                    tree.anchor_selection_path = anchor
                }
                return None;
            }
            "selectFirst" => 0,
            "selectLast" => last,
            "selectNext" => row.map_or(0, |i| (i + 1).min(last)),
            "selectPrevious" => row.map_or(last, |i| i.saturating_sub(1)),
            "selectParent" | "selectChild" if row.is_none() => 0,
            "selectChild" | "selectParent" | "moveSelectionToParent" => {
                let path = lead.as_ref()?;
                let node = path.last()?;
                if name == "selectChild" {
                    if tree.model.is_leaf(node) {
                        return None;
                    }
                    if !tree.is_expanded(node) {
                        tree.expand(node);
                        return self.path_bounds(tree, path);
                    }
                    (row? + 1).min(last)
                } else if name == "selectParent"
                    && tree.is_expanded(node)
                    && !tree.model.is_leaf(node)
                {
                    tree.collapse(node);
                    return self.path_bounds(tree, path);
                } else {
                    usize::try_from(tree.row_for_path(&path[..path.len() - 1])).ok()?
                }
            }
            "expand" | "collapse" | "toggle" | "startEditing" => {
                let path = lead.as_ref()?;
                let node = path.last()?;
                match name {
                    "expand" => {
                        tree.expand(node);
                    }
                    "collapse" => {
                        tree.collapse(node);
                    }
                    "toggle" => {
                        self.toggle(tree, path);
                    }
                    _ => self.start_editing_at_path(tree, path),
                }
                return self.path_bounds(tree, path);
            }
            "scrollUp" | "scrollDown" => {
                let down = name == "scrollDown";
                let mut y = if down {
                    visible.y.saturating_add(visible.height).saturating_sub(1)
                } else {
                    visible.y
                };
                let mut path = self.closest_path_for_location(tree, Point { x: visible.x, y })?;
                if self.row_for_path(tree, &path) == row {
                    y = if down {
                        y.saturating_add(visible.height)
                    } else {
                        y.saturating_sub(visible.height)
                    };
                    path = self.closest_path_for_location(tree, Point { x: visible.x, y })?;
                }
                self.row_for_path(tree, &path)?
            }
            "scrollLeft" | "scrollRight" => {
                let mut r = visible;
                let step = if action == name { 10 } else { visible.width };
                r.x = if name == "scrollLeft" {
                    r.x.saturating_sub(step).max(0)
                } else {
                    r.x.saturating_add(step)
                        .min((tree.component.bounds.width - r.width).max(0))
                };
                if action != name {
                    let path = self.closest_path_for_location(tree, Point { x: r.x, y: r.y })?;
                    if action.ends_with("ChangeLead") {
                        tree.lead_selection_path = Some(path)
                    } else {
                        let start = anchor
                            .as_ref()
                            .and_then(|a| self.row_for_path(tree, a))
                            .unwrap_or(0);
                        let end = self.row_for_path(tree, &path)?;
                        tree.selection_interval(Replace, start, end);
                        tree.anchor_selection_path = anchor;
                        tree.lead_selection_path = Some(path);
                    }
                }
                return Some(r);
            }
            "extendTo" | "moveSelectionTo" | "addToSelection" | "toggleAndAnchor" => row?,
            _ => return None,
        };
        let path = tree.path_for_row(target)?;
        if name == "toggleAndAnchor" || name == "addToSelection" {
            let selected = tree.selection.is_selected(path.last()?);
            if !selected || name == "toggleAndAnchor" {
                tree.selection_interval(if selected { Remove } else { Add }, target, target);
                tree.anchor_selection_path = if name == "toggleAndAnchor" {
                    Some(path.clone())
                } else {
                    anchor
                };
            }
        } else if action.ends_with("ExtendSelection") || action == "extendTo" {
            let start = anchor
                .as_ref()
                .and_then(|p| self.row_for_path(tree, p))
                .unwrap_or(0);
            tree.selection_interval(Replace, start, target);
            tree.anchor_selection_path = tree.path_for_row(start);
        } else if !action.ends_with("ChangeLead")
            || tree.selection.selection_mode != DISCONTIGUOUS_TREE
        {
            tree.set_selection_path(&path)
        }
        tree.lead_selection_path = Some(path.clone());
        tree.component.repaint();
        self.path_bounds(tree, &path)
    }
}
