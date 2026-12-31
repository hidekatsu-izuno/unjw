mod glob;
use super::*;
use crate::{EventListenerList, ListDataEvent, filechooser::*};
use std::{
    cell::{Cell, RefCell},
    io,
    path::PathBuf,
};
#[derive(Default)]
pub struct BasicDirectoryModel {
    entries: Vec<PathBuf>,
    generation: u64,
    loading: bool,
    directories: usize,
    pub events: EventListenerList<ListDataEvent>,
    pub busy: EventListenerList<bool>,
    pub error: Option<io::ErrorKind>,
}
impl BasicDirectoryModel {
    pub fn entries(&self) -> &[PathBuf] {
        &self.entries
    }
    pub fn files(&self) -> &[PathBuf] {
        &self.entries[self.directories..]
    }
    pub fn directories(&self) -> &[PathBuf] {
        &self.entries[..self.directories]
    }
    pub fn index_of(&self, path: &Path) -> Option<usize> {
        self.entries.iter().position(|p| p == path)
    }
    pub fn validate_file_cache<F: FileSystemView>(
        &mut self,
        c: &JFileChooser<F>,
    ) -> io::Result<()> {
        let Some(dir) = c.current_directory() else {
            self.invalidate_file_cache();
            return Ok(());
        };
        self.start_loading();
        self.apply(c, c.file_system_view.files(dir, c.file_hiding_enabled))
    }
    fn start_loading(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        if !self.loading {
            self.loading = true;
            self.busy.fire(true)
        }
        self.generation
    }
    pub fn invalidate_file_cache(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.finish_loading()
    }
    pub fn is_busy(&self) -> bool {
        self.loading
    }
    fn finish_loading(&mut self) {
        if self.loading {
            self.loading = false;
            self.busy.fire(false)
        }
    }
    fn apply<F: FileSystemView>(
        &mut self,
        c: &JFileChooser<F>,
        result: io::Result<Vec<PathBuf>>,
    ) -> io::Result<()> {
        let fs = &c.file_system_view;
        let list = match result {
            Ok(items) => items,
            Err(err) => {
                self.error = Some(err.kind());
                self.finish_loading();
                return Err(err);
            }
        };
        self.error = None;
        let mut directories = Vec::new();
        let mut files = Vec::new();
        for file in list {
            if !c.accept(&file) {
                continue;
            }
            if c.is_traversable(&file) {
                directories.push(file)
            } else if c.is_file_selection_enabled() {
                files.push(file)
            }
        }
        for entries in [&mut directories, &mut files] {
            entries.sort_by_cached_key(|path| fs.system_display_name(path).to_lowercase())
        }
        self.directories = directories.len();
        directories.append(&mut files);
        let old = std::mem::replace(&mut self.entries, directories);
        let new = &self.entries;
        let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        if start < old.len().max(new.len()) {
            let event = if new.len() > old.len()
                && old[start..] == new[start + new.len() - old.len()..]
            {
                ListDataEvent::Added(start, start + new.len() - old.len() - 1)
            } else if old.len() > new.len() && new[start..] == old[start + old.len() - new.len()..]
            {
                ListDataEvent::Removed(start, start + old.len() - new.len() - 1)
            } else {
                ListDataEvent::Changed(0, new.len().saturating_sub(1))
            };
            self.events.fire(event)
        }
        self.finish_loading();
        Ok(())
    }
    pub fn rename_file<F: FileSystemView>(
        &mut self,
        c: &JFileChooser<F>,
        old: &Path,
        new: &Path,
        rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    ) -> io::Result<()> {
        rename(old, new)?;
        self.validate_file_cache(c)
    }
}
#[derive(Default)]
pub struct BasicFileView {
    pub icons: RefCell<std::collections::BTreeMap<PathBuf, usize>>,
}
impl FileView for BasicFileView {
    fn name(&self, p: &Path) -> Option<String> {
        Some(
            p.file_name()
                .unwrap_or_else(|| p.as_os_str())
                .to_string_lossy()
                .into_owned(),
        )
    }
    fn description(&self, p: &Path) -> Option<String> {
        self.name(p)
    }
    fn icon(&self, p: &Path) -> Option<usize> {
        self.icons.borrow().get(p).copied()
    }
}
pub struct BasicFileChooserUI {
    glob: RefCell<Option<glob::Active>>,
    pub model: Rc<RefCell<BasicDirectoryModel>>,
    pub visible_index: Rc<Cell<Option<usize>>>,
    pub view: Rc<BasicFileView>,
    pub open: String,
    pub save: String,
    pub all_files: String,
    pub approve_button: Option<usize>,
}
impl Default for BasicFileChooserUI {
    fn default() -> Self {
        Self {
            glob: Default::default(),
            model: Default::default(),
            visible_index: Default::default(),
            view: Default::default(),
            open: "Open".into(),
            save: "Save".into(),
            all_files: "All Files".into(),
            approve_button: None,
        }
    }
}
impl<F> Component for JFileChooser<F> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
impl BasicFileChooserUI {
    pub fn new_folder<F: FileSystemView>(&self, c: &mut JFileChooser<F>) -> io::Result<PathBuf> {
        let dir = c.current_directory().ok_or(io::ErrorKind::NotFound)?;
        let folder = c.file_system_view.create_new_folder(dir)?;
        if c.multi_selection_enabled {
            c.set_selected_files(vec![folder.clone()])
        } else {
            c.set_selected_file(Some(folder.clone()))
        }
        self.rescan_current_directory(c);
        Ok(folder)
    }
    pub fn approve<F: FileSystemView>(&self, c: &mut JFileChooser<F>, value: &str) -> bool {
        self.approve_with_shortcut(c, value, false)
    }
    pub fn approve_with_shortcut<F: FileSystemView>(
        &self,
        c: &mut JFileChooser<F>,
        value: &str,
        shortcut: bool,
    ) -> bool {
        let had_glob = self.glob.borrow().is_some();
        self.reset_glob(c);
        if had_glob {
            self.rescan_current_directory(c)
        }
        if value.is_empty() {
            return false;
        }
        let Some(dir) = c.current_directory() else {
            return false;
        };
        let fs = &c.file_system_view;
        let resolve = |name: &str| {
            if Path::new(name).is_absolute() {
                PathBuf::from(name)
            } else {
                fs.child(dir, name)
            }
        };
        if c.multi_selection_enabled
            && value.starts_with('"')
            && value.ends_with('"')
            && value.len() >= 2
        {
            let mut names = value[1..value.len() - 1].split("\" \"").collect::<Vec<_>>();
            names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let mut children = None;
            let files: Vec<_> = names
                .into_iter()
                .map(|name| {
                    let path = PathBuf::from(name);
                    if path.is_absolute() {
                        return path;
                    }
                    children
                        .get_or_insert_with(|| fs.files(dir, false).unwrap_or_default())
                        .iter()
                        .find(|p| p.file_name() == Some(name.as_ref()))
                        .cloned()
                        .unwrap_or(path)
                })
                .collect();
            c.set_selected_files(files.clone());
            c.set_selected_files(files);
        } else {
            let path = if cfg!(unix) && value == "~" {
                fs.home_directory()
            } else if cfg!(unix) && value.starts_with("~/") {
                fs.child(&fs.home_directory(), &value[2..])
            } else {
                resolve(value)
            };
            if !fs.exists(&path) && self.apply_glob(c, &path) {
                return false;
            }
            let fs = &c.file_system_view;
            let directory = fs.is_directory(&path);
            if directory
                && c.is_traversable(&path)
                && (shortcut || !c.is_directory_selection_enabled())
            {
                c.set_current_directory(Some(path));
                self.rescan_current_directory(c);
                return false;
            }
            if (directory && !c.is_directory_selection_enabled())
                || (!directory && fs.exists(&path) && !c.is_file_selection_enabled())
            {
                if c.multi_selection_enabled {
                    c.set_selected_files(vec![])
                } else {
                    c.set_selected_file(None)
                }
                c.cancel_selection();
                return false;
            }
            if c.multi_selection_enabled {
                c.set_selected_files(vec![path.clone()]);
                c.set_selected_files(vec![path])
            } else {
                c.set_selected_file(Some(path))
            }
        }
        c.approve_selection();
        true
    }
}
impl<F: FileSystemView> ComponentUI<JFileChooser<F>> for BasicFileChooserUI {
    fn install_ui(&self, c: &mut JFileChooser<F>) {
        c.ui_view = Some(self.view.clone());
        let model = Rc::downgrade(&self.model);
        let visible = Rc::downgrade(&self.visible_index);
        c.reveal = Some(Box::new(move |path| {
            if let (Some(model), Some(visible)) = (model.upgrade(), visible.upgrade())
                && let Ok(model) = model.try_borrow()
            {
                visible.set(model.index_of(path));
            }
        }));
        c.set_accept_all_description(&self.all_files);
        self.rescan_current_directory(c)
    }
    fn uninstall_ui(&self, c: &mut JFileChooser<F>) {
        self.reset_glob(c);
        c.ui_view = None;
        c.reveal = None;
        self.view.icons.borrow_mut().clear();
        self.visible_index.set(None)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JFileChooser<F>) {
        if let Some(b) = &c.component.border {
            b.paint(g, Rectangle::new(0, 0, c.size().width, c.size().height))
        }
    }
}
impl<F: FileSystemView> FileChooserUI<JFileChooser<F>> for BasicFileChooserUI {
    fn accept_all_file_filter(&self, c: &JFileChooser<F>) -> Rc<dyn FileFilter> {
        c.accept_all_file_filter().clone()
    }
    fn file_view(&self, _: &JFileChooser<F>) -> Rc<dyn FileView> {
        self.view.clone()
    }
    fn approve_button_text(&self, c: &JFileChooser<F>) -> String {
        c.approve_button_text.clone().unwrap_or_else(|| {
            if c.dialog_type == DialogType::Save {
                self.save.clone()
            } else {
                self.open.clone()
            }
        })
    }
    fn dialog_title(&self, c: &JFileChooser<F>) -> String {
        c.dialog_title
            .clone()
            .unwrap_or_else(|| match c.dialog_type {
                DialogType::Open => self.open.clone(),
                DialogType::Save => self.save.clone(),
                DialogType::Custom => self.approve_button_text(c),
            })
    }
    fn rescan_current_directory(&self, c: &mut JFileChooser<F>) {
        let _ = self.model.borrow_mut().validate_file_cache(c);
        self.visible_index.set(None)
    }
    fn ensure_file_is_visible(&self, _: &mut JFileChooser<F>, path: &Path) {
        self.visible_index.set(self.model.borrow().index_of(path))
    }
    fn default_button(&self, _: &JFileChooser<F>) -> Option<usize> {
        self.approve_button
    }
}

impl BasicFileChooserUI {
    /// Directory enumeration runs on the supplied executor. Application
    /// filters, file views and model notifications stay on the dispatch thread.
    pub fn rescan_async<F: FileSystemView + Clone + Send + 'static>(
        self: &Rc<Self>,
        c: &Rc<RefCell<JFileChooser<F>>>,
        queue: &crate::dispatch::EventQueue,
        submit: impl FnOnce(Box<dyn FnOnce() + Send>),
    ) {
        let (fs, dir, hide) = {
            let c = c.borrow();
            let Some(dir) = c.current_directory() else {
                self.model.borrow_mut().invalidate_file_cache();
                return;
            };
            (
                c.file_system_view.clone(),
                dir.to_owned(),
                c.file_hiding_enabled,
            )
        };
        let generation = self.model.borrow_mut().start_loading();
        let weak = Rc::downgrade(self);
        let chooser = Rc::downgrade(c);
        let path = dir.clone();
        queue.submit(
            submit,
            move || fs.files(&path, hide),
            move |result| {
                let Some(ui) = weak.upgrade() else { return };
                let mut model = ui.model.borrow_mut();
                if generation != model.generation {
                    return;
                }
                let Some(c) = chooser.upgrade() else {
                    model.invalidate_file_cache();
                    return;
                };
                let c = c.borrow();
                if c.current_directory() != Some(dir.as_path()) || c.file_hiding_enabled != hide {
                    model.invalidate_file_cache();
                    return;
                }
                let _ = model.apply(
                    &c,
                    result.unwrap_or_else(|_| Err(io::ErrorKind::Interrupted.into())),
                );
            },
        )
    }
}
