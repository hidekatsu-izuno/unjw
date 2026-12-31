use super::*;
use crate::{
    Rectangle as Rect,
    internal::{FilePane, FileViewType},
};
use crate::{
    filechooser::{FileFilter, FileSystemView, FileView, JFileChooser},
    plaf::{FileChooserUI, basic::BasicFileChooserUI},
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};
pub struct FileChooserColors {
    pub foreground: u32,
    pub background: u32,
    pub selection: u32,
    pub outline: u32,
}
pub trait FileChooserTheme {
    fn default_theme() -> Self;
    fn chooser_colors(&self) -> FileChooserColors;
}
pub struct FileChooserPanel<T> {
    pub base: BasicFileChooserUI,
    pub pane: FilePane,
    pub theme: T,
    pub strings: [String; 3],
}
impl<T: FileChooserTheme> Default for FileChooserPanel<T> {
    fn default() -> Self {
        Self {
            base: Default::default(),
            pane: FilePane::default(),
            theme: T::default_theme(),
            strings: [
                "File Name:".into(),
                "Files of Type:".into(),
                "Cancel".into(),
            ],
        }
    }
}
impl<T: FileChooserTheme> FileChooserPanel<T> {
    pub fn choose_directory<F: FileSystemView>(
        &self,
        c: &mut JFileChooser<F>,
        index: usize,
    ) -> bool {
        let Some((p, _)) = self.directory_choices(c).get(index).cloned() else {
            return false;
        };
        if !c.is_traversable(&p) {
            return false;
        }
        c.set_current_directory(Some(p));
        self.rescan_current_directory(c);
        true
    }
    pub fn choose_filter<F: FileSystemView>(&self, c: &mut JFileChooser<F>, index: usize) -> bool {
        let Some(filter) = c.choosable_file_filters().get(index).cloned() else {
            return false;
        };
        c.set_file_filter(Some(filter));
        self.rescan_current_directory(c);
        true
    }
    pub fn directory_choices<F: FileSystemView>(
        &self,
        c: &JFileChooser<F>,
    ) -> Vec<(PathBuf, usize)> {
        let fs = &c.file_system_view;
        let mut paths: Vec<_> = fs.roots().into_iter().map(|root| (root, 0)).collect();
        let Some(mut dir) = c.current_directory().map(Path::to_owned) else {
            return paths;
        };
        let mut chain = vec![];
        loop {
            if let Some(index) = paths.iter().position(|(p, _)| p == &dir) {
                paths.splice(
                    index + 1..index + 1,
                    chain.into_iter().rev().enumerate().map(|(i, p)| (p, i + 1)),
                );
                break;
            }
            if chain.contains(&dir) {
                break;
            }
            let Some(parent) = fs.parent_directory(&dir) else {
                break;
            };
            chain.push(dir);
            dir = parent
        }
        paths
    }
    pub fn file_name<F: FileSystemView>(&self, c: &JFileChooser<F>) -> String {
        let display = |p: &Path| {
            if !c.is_file_selection_enabled()
                || c.is_directory_selection_enabled() && c.file_system_view.is_root(p)
            {
                p.to_string_lossy().into_owned()
            } else {
                p.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            }
        };
        if c.multi_selection_enabled && c.selected_files().len() > 1 {
            c.selected_files()
                .iter()
                .map(|p| format!("\"{}\"", display(p)))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            c.selected_file().map(display).unwrap_or_default()
        }
    }
}
impl<T: FileChooserTheme, F: FileSystemView> ComponentUI<JFileChooser<F>> for FileChooserPanel<T> {
    fn install_ui(&self, c: &mut JFileChooser<F>) {
        self.base.install_ui(c)
    }
    fn uninstall_ui(&self, c: &mut JFileChooser<F>) {
        self.base.uninstall_ui(c)
    }
    fn minimum_size(&self, _: &JFileChooser<F>) -> Option<Dimension> {
        Some(Dimension::new(500, 326))
    }
    fn preferred_size(&self, c: &JFileChooser<F>) -> Option<Dimension> {
        self.minimum_size(c)
    }
    fn maximum_size(&self, _: &JFileChooser<F>) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JFileChooser<F>) {
        let t = self.theme.chooser_colors();
        let r = compute_interior_area(&c.component);
        let fs = &c.file_system_view;
        if let Some(dir) = c.current_directory() {
            g.label(
                &c.name(dir),
                t.foreground,
                Rect::new(r.x + 10, r.y + 6, r.width - 20, 24),
            )
        }
        let bottom = r.y + r.height - if c.control_buttons_shown { 38 } else { 4 };
        let list = Rect::new(r.x + 10, r.y + 36, r.width - 20, (bottom - 92 - r.y).max(0));
        g.fill(t.background, list);
        let rows = (list.height / 20) as usize;
        let model = self.base.model.borrow();
        let first = self
            .base
            .visible_index
            .get()
            .unwrap_or(0)
            .saturating_sub(rows.saturating_sub(1));
        let width = if self.pane.view == FileViewType::Details {
            list.width
        } else {
            150.min(list.width)
        };
        let cols = if self.pane.view == FileViewType::Details {
            1
        } else {
            (list.width / width.max(1)).max(0) as usize
        };
        for (i, p) in model
            .entries()
            .iter()
            .skip(first)
            .take(rows * cols)
            .enumerate()
        {
            let x = list.x + width * (i / rows) as i32;
            let y = list.y + 20 * (i % rows) as i32;
            let b = Rect::new(x, y, width, 20);
            if c.selected_files().contains(p) || c.selected_file() == Some(p) {
                g.fill(t.selection, b)
            }
            let label_bounds = |g: &mut dyn Graphics, mut bounds: Rect| {
                if let Some(id) = c.icon(p).filter(|_| bounds.width >= 20) {
                    let x = if c.component.right_to_left {
                        bounds.x + bounds.width - 18
                    } else {
                        bounds.x + 2
                    };
                    g.image(id, Rect::new(x, bounds.y + 2, 16, 16), None);
                    if !c.component.right_to_left {
                        bounds.x += 20
                    }
                    bounds.width -= 20;
                }
                bounds
            };
            if self.pane.view == FileViewType::Details {
                let details = fs.details(p);
                let values = [
                    c.name(p),
                    details.size,
                    c.display_type(p, details.kind),
                    details.modified,
                ];
                let mut offset = 0;
                for (value, edge) in values.iter().zip([40, 55, 75, 100]) {
                    let next = width * edge / 100;
                    let x = if c.component.right_to_left {
                        x + width - next
                    } else {
                        x + offset
                    };
                    let mut bounds = Rect::new(x, y, next - offset, 20);
                    if offset == 0 {
                        bounds = label_bounds(g, bounds);
                    }
                    g.label(value, t.foreground, bounds);
                    offset = next;
                }
            } else {
                let bounds = label_bounds(g, b);
                g.label(&c.name(p), t.foreground, bounds)
            }
        }
        drop(model);
        g.stroke(t.outline, list, 1., 0);
        for i in 0..2 {
            let y = bottom - 54 + i * 26;
            g.label(
                &self.strings[i as usize],
                t.foreground,
                Rect::new(r.x + 10, y, 100, 24),
            );
            let field = Rect::new(r.x + 111, y, r.width - 121, 24);
            g.fill(t.background, field);
            if i == 0 {
                g.label(&self.file_name(c), t.foreground, field)
            } else if let Some(filter) = c.file_filter() {
                g.label(filter.description().unwrap_or(""), t.foreground, field)
            }
        }
        if c.control_buttons_shown {
            for (i, label) in [self.approve_button_text(c), self.strings[2].clone()]
                .iter()
                .enumerate()
            {
                let b = Rect::new(r.x + r.width - 196 + i as i32 * 96, bottom, 90, 26);
                g.stroke(t.outline, b, 1., 0);
                g.label(label, t.foreground, b)
            }
        }
        self.base.paint(g, c)
    }
}
impl<T: FileChooserTheme, F: FileSystemView> FileChooserUI<JFileChooser<F>>
    for FileChooserPanel<T>
{
    fn accept_all_file_filter(&self, c: &JFileChooser<F>) -> Rc<dyn FileFilter> {
        self.base.accept_all_file_filter(c)
    }
    fn file_view(&self, c: &JFileChooser<F>) -> Rc<dyn FileView> {
        self.base.file_view(c)
    }
    fn approve_button_text(&self, c: &JFileChooser<F>) -> String {
        self.base.approve_button_text(c)
    }
    fn dialog_title(&self, c: &JFileChooser<F>) -> String {
        self.base.dialog_title(c)
    }
    fn rescan_current_directory(&self, c: &mut JFileChooser<F>) {
        self.base.rescan_current_directory(c)
    }
    fn ensure_file_is_visible(&self, c: &mut JFileChooser<F>, path: &Path) {
        self.base.ensure_file_is_visible(c, path)
    }
    fn default_button(&self, c: &JFileChooser<F>) -> Option<usize> {
        self.base.default_button(c)
    }
}
