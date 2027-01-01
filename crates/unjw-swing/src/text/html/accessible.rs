//! Accessibility information is derived from document nodes, including cells
//! spanning more than one position in an HTML table.
use super::{Attributes, HTMLDocument, Node};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessibleRole {
    Text,
    Icon,
    Table,
}
pub struct AccessibleHTML<'a> {
    pub document: &'a HTMLDocument,
}
#[derive(Debug, Clone)]
pub struct AccessibleElement<'a> {
    pub node: usize,
    pub role: AccessibleRole,
    pub text: &'a str,
}
#[derive(Debug, Clone)]
pub struct AccessibleCell {
    pub node: usize,
    pub rows: Range<usize>,
    pub columns: Range<usize>,
    pub header: bool,
}
#[derive(Default)]
pub struct AccessibleTable {
    pub caption: Option<usize>,
    pub cells: Vec<AccessibleCell>,
    pub rows: usize,
    pub columns: usize,
}
impl AccessibleTable {
    /// Place an element in the first available slot of a row, skipping cells
    /// continued from an earlier row. Both parser nodes and live elements use
    /// the same sparse representation, even for very wide COLSPAN values.
    pub fn place(
        &mut self,
        node: usize,
        row: usize,
        mut col: usize,
        height: usize,
        width: usize,
        header: bool,
    ) -> Option<usize> {
        while let Some(previous) = self.at(row, col) {
            col = previous.columns.end;
        }
        let right = col.checked_add(width.max(1))?;
        let bottom = row.checked_add(height.max(1))?;
        self.cells.push(AccessibleCell {
            node,
            rows: row..bottom,
            columns: col..right,
            header,
        });
        self.columns = self.columns.max(right);
        Some(right)
    }

    pub fn at(&self, row: usize, col: usize) -> Option<&AccessibleCell> {
        self.cells
            .iter()
            .find(|c| c.rows.contains(&row) && c.columns.contains(&col))
    }
    pub fn selected_cells(&self, selection: Range<usize>) -> impl Iterator<Item = &AccessibleCell> {
        self.cells
            .iter()
            .filter(move |cell| selection.contains(&cell.node))
    }
}
impl<'a> AccessibleHTML<'a> {
    pub fn elements(&self) -> impl Iterator<Item = AccessibleElement<'a>> + 'a {
        let mut hidden = 0usize;
        self.document
            .nodes()
            .iter()
            .enumerate()
            .filter_map(move |(node, n)| {
                let (role, text) = match n {
                    Node::Start(t, _) if matches!(t.0.as_str(), "script" | "style" | "head") => {
                        hidden += 1;
                        return None;
                    }
                    Node::End(t) if matches!(t.0.as_str(), "script" | "style" | "head") => {
                        hidden = hidden.saturating_sub(1);
                        return None;
                    }
                    _ if hidden > 0 => return None,
                    Node::Text(text) => (AccessibleRole::Text, text.as_str()),
                    Node::Simple(t, a) if t.0 == "img" => (
                        AccessibleRole::Icon,
                        a.get("alt").map_or("", String::as_str),
                    ),
                    Node::Start(t, a) if t.0 == "table" => (
                        AccessibleRole::Table,
                        a.get("summary").map_or("", String::as_str),
                    ),
                    _ => return None,
                };
                Some(AccessibleElement { node, role, text })
            })
    }
    pub fn table(&self, index: usize) -> Option<AccessibleTable> {
        let doc = self.document;
        let nodes = doc.nodes();
        let range = doc.range(index)?;
        if nodes[index].element()?.0.0 != "table" {
            return None;
        }
        let mut table = AccessibleTable::default();
        let (mut col, mut nested) = (0usize, 0usize);
        let span = |attrs: &Attributes, key: &str| {
            attrs
                .get(key)
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .max(1)
        };
        for i in range.start + 1..range.end - 1 {
            match &nodes[i] {
                Node::Start(t, _) if t.0 == "table" => nested += 1,
                Node::End(t) if t.0 == "table" => nested = nested.saturating_sub(1),
                _ if nested != 0 => {}
                Node::Start(t, _) if t.0 == "caption" => table.caption = Some(i),
                Node::Start(t, _) if t.0 == "tr" => {
                    table.rows += 1;
                    col = 0
                }
                Node::Start(t, a) if matches!(t.0.as_str(), "td" | "th") => {
                    table.rows = table.rows.max(1);
                    let row = table.rows - 1;
                    col = table.place(
                        i,
                        row,
                        col,
                        span(a, "rowspan"),
                        span(a, "colspan"),
                        t.0 == "th",
                    )?;
                }
                _ => {}
            }
        }
        for cell in &mut table.cells {
            cell.rows.end = cell.rows.end.min(table.rows)
        }
        Some(table)
    }
}
