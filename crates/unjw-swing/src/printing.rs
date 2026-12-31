//! Swing page division. Page dimensions are the imageable area in points.
use crate::{Rectangle, panes::Dimension, table_view::JTable};
use std::ops::Range;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintMode {
    Normal,
    FitWidth,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintError {
    NoWidth,
    NoHeight,
}
#[derive(Default, Clone, Copy)]
pub struct PageFormat {
    pub area: Rectangle,
    pub header_height: Option<i32>,
    pub footer_height: Option<i32>,
}
impl PageFormat {
    pub fn body(self) -> Result<Rectangle, PrintError> {
        if self.area.width <= 0 {
            return Err(PrintError::NoWidth);
        }
        let top = self.header_height.map_or(0, |v| v + 8);
        let height = self.area.height - top - self.footer_height.map_or(0, |v| v + 8);
        if height <= 0 {
            return Err(PrintError::NoHeight);
        }
        Ok(Rectangle::new(
            self.area.x,
            self.area.y + top,
            self.area.width,
            height,
        ))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TablePage {
    pub rows: Range<usize>,
    pub columns: Range<usize>,
    pub clip: Rectangle,
    pub column_header: Rectangle,
    pub scale: f64,
    pub origin: (i32, i32),
    pub body: Rectangle,
}
pub trait CountingPrintable {
    fn number_of_pages(&self) -> usize;
}
pub struct TablePrintable {
    pub pages: Vec<TablePage>,
}
impl TablePrintable {
    pub fn new<T: Ord>(
        table: &JTable<T>,
        mode: PrintMode,
        format: PageFormat,
        header: i32,
    ) -> Result<Self, PrintError> {
        let mut pages = vec![];
        let body = format.body()?;
        let total = table.columns.total_column_width();
        let fit = mode == PrintMode::FitWidth;
        let scale = if fit && total > body.width {
            body.width as f64 / total as f64
        } else {
            1.
        };
        let height = ((body.height - header) as f64 / scale) as i32;
        let width = (body.width as f64 / scale) as i32;
        let mut row = 0;
        let mut y = 0;
        while row < table.row_count() {
            let first = row;
            let mut h = 0i32;
            while row < table.row_count() {
                let next = h.saturating_add(table.row_height_at(row));
                if row != first && next > height {
                    break;
                }
                h = next;
                row += 1;
            }
            let mut col = 0;
            let mut used = 0;
            while col < table.column_count() {
                let left = col;
                let mut w = 0i32;
                while col < table.column_count() {
                    let next = w.saturating_add(table.columns.columns[col].widths.width);
                    if !fit && col != left && next > width {
                        break;
                    }
                    w = next;
                    col += 1;
                }
                let x = if table.left_to_right {
                    used
                } else {
                    total - used - w
                };
                let dx = if scale == 1. { (body.width - w) / 2 } else { 0 };
                pages.push(TablePage {
                    rows: first..row,
                    columns: left..col,
                    clip: Rectangle::new(x, y, w, h),
                    column_header: Rectangle::new(x, 0, w, header),
                    scale,
                    origin: (body.x + dx, body.y),
                    body,
                });
                used += w
            }
            y += h
        }
        Ok(Self { pages })
    }
    pub fn print(&self, index: usize, paint: impl FnOnce(&TablePage, usize)) -> bool {
        if let Some(p) = self.pages.get(index) {
            paint(p, index + 1);
            true
        } else {
            false
        }
    }
}
impl CountingPrintable for TablePrintable {
    fn number_of_pages(&self) -> usize {
        self.pages.len()
    }
}
pub struct TextComponentPrintable {
    pub page_size: Dimension,
    pub pages: Vec<Range<i32>>,
}
impl TextComponentPrintable {
    pub fn new(
        size: Dimension,
        rectangles: impl IntoIterator<Item = Rectangle>,
    ) -> Result<Self, PrintError> {
        if size.height <= 0 {
            return Err(PrintError::NoHeight);
        }
        if size.width <= 0 {
            return Err(PrintError::NoWidth);
        }
        let mut rows: Vec<_> = rectangles
            .into_iter()
            .filter(|r| r.height > 0)
            .map(|r| r.y..r.y.saturating_add(r.height))
            .collect();
        rows.sort_by_key(|r| r.start);
        let mut merged: Vec<Range<i32>> = vec![];
        for r in rows {
            if let Some(last) = merged.last_mut()
                && r.start < last.end
            {
                last.end = last.end.max(r.end)
            } else {
                merged.push(r)
            }
        }
        let mut start = 0i32;
        let mut i = 0;
        let mut pages = vec![];
        while i < merged.len() {
            let limit = start.saturating_add(size.height);
            let before = i;
            while i < merged.len() && merged[i].end <= limit {
                i += 1
            }
            let end = if i == before {
                limit
            } else {
                merged[i - 1].end
            };
            if end > start {
                pages.push(start..end);
                start = end
            }
        }
        Ok(Self {
            page_size: size,
            pages,
        })
    }
    pub fn print(
        &self,
        index: usize,
        component_width: i32,
        ltr: bool,
        paint: impl FnOnce(Rectangle, usize),
    ) -> bool {
        let Some(p) = self.pages.get(index) else {
            return false;
        };
        paint(
            Rectangle::new(
                if ltr {
                    0
                } else {
                    component_width - self.page_size.width
                },
                p.start,
                self.page_size.width,
                p.end - p.start,
            ),
            index + 1,
        );
        true
    }
}
impl CountingPrintable for TextComponentPrintable {
    fn number_of_pages(&self) -> usize {
        self.pages.len()
    }
}
pub struct CompoundPrintable<P> {
    pub parts: Vec<P>,
}
impl<P: CountingPrintable> CountingPrintable for CompoundPrintable<P> {
    fn number_of_pages(&self) -> usize {
        self.parts
            .iter()
            .map(CountingPrintable::number_of_pages)
            .sum()
    }
}
impl<P: CountingPrintable> CompoundPrintable<P> {
    pub fn page(&self, mut index: usize) -> Option<(&P, usize)> {
        for part in &self.parts {
            let size = part.number_of_pages();
            if index < size {
                return Some((part, index));
            }
            index -= size
        }
        None
    }
}

#[derive(Default)]
pub struct PrintingStatus {
    visible: std::sync::atomic::AtomicBool,
    aborted: std::sync::atomic::AtomicBool,
}
impl PrintingStatus {
    pub fn show_modal(&self, modal: bool, show: impl FnOnce(bool)) {
        if !self.visible.swap(true, std::sync::atomic::Ordering::AcqRel) {
            show(modal)
        }
    }
    pub fn dispose(&self, close: impl FnOnce()) {
        if self
            .visible
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            close()
        }
    }
    pub fn abort(&self, cancel: impl FnOnce()) {
        if !self.aborted.swap(true, std::sync::atomic::Ordering::AcqRel) {
            cancel()
        }
    }
    pub fn is_aborted(&self) -> bool {
        self.aborted.load(std::sync::atomic::Ordering::Acquire)
    }
    pub fn print_page<E>(
        &self,
        index: usize,
        print: impl FnOnce(usize) -> Result<bool, E>,
        notify: impl FnOnce(usize),
    ) -> Result<bool, E> {
        let exists = print(index)?;
        if exists && !self.is_aborted() {
            notify(index + 1)
        }
        Ok(exists)
    }
}
