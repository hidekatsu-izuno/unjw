//! File chooser models. Directory operations go through the caller's file
//! system view, preserving the VM's file namespace and access checks.
use crate::EventListenerList;
use std::{
    io,
    path::{Path, PathBuf},
    rc::Rc,
};
pub trait FileFilter {
    fn accept(&self, file: &Path, directory: bool) -> bool;
    fn description(&self) -> Option<&str>;
}
pub struct FileNameExtensionFilter {
    description: Option<String>,
    extensions: Vec<String>,
    lower_case_extensions: Vec<String>,
}
impl FileNameExtensionFilter {
    pub fn new(description: Option<String>, extensions: Vec<String>) -> Option<Self> {
        if extensions.is_empty() || extensions.iter().any(String::is_empty) {
            return None;
        }
        let lower_case_extensions = extensions.iter().map(|e| e.to_lowercase()).collect();
        Some(Self {
            description,
            extensions,
            lower_case_extensions,
        })
    }
    pub fn extensions(&self) -> &[String] {
        &self.extensions
    }
}
impl FileFilter for FileNameExtensionFilter {
    fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    fn accept(&self, file: &Path, directory: bool) -> bool {
        if directory {
            return true;
        }
        let Some(ext) = file.extension().and_then(|v| v.to_str()) else {
            return false;
        };
        !ext.is_empty() && self.lower_case_extensions.contains(&ext.to_lowercase())
    }
}
pub trait FileView {
    fn name(&self, _: &Path) -> Option<String> {
        None
    }
    fn description(&self, _: &Path) -> Option<String> {
        None
    }
    fn type_description(&self, _: &Path) -> Option<String> {
        None
    }
    fn icon(&self, _: &Path) -> Option<usize> {
        None
    }
    fn is_traversable(&self, _: &Path) -> Option<bool> {
        None
    }
}
pub trait FileSystemView {
    fn roots(&self) -> Vec<PathBuf>;
    fn home_directory(&self) -> PathBuf;
    fn default_directory(&self) -> PathBuf {
        self.home_directory()
    }
    fn exists(&self, file: &Path) -> bool;
    fn is_directory(&self, file: &Path) -> bool;
    fn is_traversable(&self, file: &Path) -> bool {
        self.is_directory(file)
    }
    fn is_hidden_file(&self, file: &Path) -> bool;
    fn files(&self, dir: &Path, use_file_hiding: bool) -> io::Result<Vec<PathBuf>>;
    fn create_new_folder(&self, dir: &Path) -> io::Result<PathBuf>;
    fn is_root(&self, file: &Path) -> bool {
        self.roots().iter().any(|r| r == file)
    }
    fn parent_directory(&self, file: &Path) -> Option<PathBuf> {
        if self.is_root(file) {
            None
        } else {
            file.parent().map(Path::to_owned)
        }
    }
    fn is_parent(&self, folder: &Path, file: &Path) -> bool {
        self.parent_directory(file).as_deref() == Some(folder)
    }
    fn child(&self, parent: &Path, name: &str) -> PathBuf {
        parent.join(name)
    }
    fn system_display_name(&self, file: &Path) -> String {
        file.file_name()
            .unwrap_or_else(|| file.as_os_str())
            .to_string_lossy()
            .into_owned()
    }
    fn link_location(&self, file: &Path) -> io::Result<Option<PathBuf>>;
    fn is_link(&self, file: &Path) -> bool {
        matches!(self.link_location(file), Ok(Some(_)))
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileSelectionMode {
    #[default]
    FilesOnly,
    DirectoriesOnly,
    FilesAndDirectories,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogType {
    #[default]
    Open,
    Save,
    Custom,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DialogResult {
    #[default]
    Error = -1,
    Approve = 0,
    Cancel = 1,
}
pub struct JFileChooser<F> {
    pub file_system_view: F,
    pub file_view: Option<Rc<dyn FileView>>,
    current_directory: Option<PathBuf>,
    selected_file: Option<PathBuf>,
    selected_files: Vec<PathBuf>,
    pub selection_mode: FileSelectionMode,
    pub multi_selection_enabled: bool,
    pub file_hiding_enabled: bool,
    pub dialog_type: DialogType,
    pub dialog_title: Option<String>,
    pub approve_button_text: Option<String>,
    pub approve_button_mnemonic: i32,
    pub approve_button_tooltip: Option<String>,
    pub control_buttons_shown: bool,
    filters: Vec<Rc<dyn FileFilter>>,
    filter: Option<Rc<dyn FileFilter>>,
    pub result: DialogResult,
    pub actions: EventListenerList<DialogResult>,
    pub changes: EventListenerList<&'static str>,
}
impl<F: FileSystemView> JFileChooser<F> {
    pub fn new(fs: F) -> Self {
        let dir = fs.default_directory();
        Self {
            file_system_view: fs,
            file_view: None,
            current_directory: Some(dir),
            selected_file: None,
            selected_files: vec![],
            selection_mode: Default::default(),
            multi_selection_enabled: false,
            file_hiding_enabled: true,
            dialog_type: Default::default(),
            dialog_title: None,
            approve_button_text: None,
            approve_button_mnemonic: 0,
            approve_button_tooltip: None,
            control_buttons_shown: true,
            filters: vec![],
            filter: None,
            result: Default::default(),
            actions: Default::default(),
            changes: Default::default(),
        }
    }
    pub fn is_file_selection_enabled(&self) -> bool {
        self.selection_mode != FileSelectionMode::DirectoriesOnly
    }
    pub fn is_directory_selection_enabled(&self) -> bool {
        self.selection_mode != FileSelectionMode::FilesOnly
    }
    pub fn current_directory(&self) -> Option<&Path> {
        self.current_directory.as_deref()
    }
    pub fn selected_file(&self) -> Option<&Path> {
        self.selected_file.as_deref()
    }
    pub fn selected_files(&self) -> &[PathBuf] {
        &self.selected_files
    }
    pub fn set_selected_file(&mut self, file: Option<PathBuf>) {
        let old = std::mem::replace(&mut self.selected_file, file);
        if let Some(f) = self.selected_file.as_ref()
            && f.is_absolute()
            && !self
                .current_directory()
                .is_some_and(|dir| self.file_system_view.is_parent(dir, f))
        {
            self.set_current_directory(f.parent().map(Path::to_owned));
        }
        if old != self.selected_file {
            self.changes.fire("SelectedFileChangedProperty");
        }
    }
    pub fn set_selected_files(&mut self, files: Vec<PathBuf>) {
        self.selected_files = files;
        self.set_selected_file(self.selected_files.first().cloned());
        self.changes.fire("SelectedFilesChangedProperty");
    }
    pub fn is_traversable(&self, file: &Path) -> bool {
        self.file_view
            .as_ref()
            .and_then(|v| v.is_traversable(file))
            .unwrap_or_else(|| self.file_system_view.is_traversable(file))
    }
    pub fn set_current_directory(&mut self, dir: Option<PathBuf>) {
        let mut next = match dir {
            Some(d) if !self.file_system_view.exists(&d) => self.current_directory.clone(),
            Some(d) => Some(d),
            None => Some(self.file_system_view.default_directory()),
        };
        while let Some(d) = &next {
            if self.is_traversable(d) {
                break;
            }
            let parent = self.file_system_view.parent_directory(d);
            if parent == next {
                break;
            }
            next = parent;
        }
        if self.current_directory != next {
            self.current_directory = next;
            self.changes.fire("directoryChanged");
        }
    }
    pub fn change_to_parent_directory(&mut self) {
        self.selected_file = None;
        if let Some(dir) = self.current_directory() {
            self.set_current_directory(self.file_system_view.parent_directory(dir));
        }
    }
    pub fn accept(&self, file: &Path) -> bool {
        self.filter
            .as_ref()
            .is_none_or(|f| f.accept(file, self.file_system_view.is_directory(file)))
    }
    pub fn set_file_filter(&mut self, filter: Option<Rc<dyn FileFilter>>) {
        self.filter = filter;
        if self.multi_selection_enabled && !self.selected_files.is_empty() {
            let keep: Vec<_> = self
                .selected_files
                .iter()
                .filter(|p| self.accept(p))
                .cloned()
                .collect();
            if keep.len() != self.selected_files.len() {
                self.set_selected_files(keep);
            }
        } else if self.selected_file().is_some_and(|p| !self.accept(p)) {
            self.set_selected_file(None);
        }
        self.changes.fire("fileFilterChanged");
    }
    pub fn add_choosable_file_filter(&mut self, filter: Rc<dyn FileFilter>) {
        if self.filters.iter().any(|f| Rc::ptr_eq(f, &filter)) {
            return;
        }
        self.filters.push(filter.clone());
        self.changes.fire("ChoosableFileFilterChangedProperty");
        if self.filter.is_none() && self.filters.len() == 1 {
            self.set_file_filter(Some(filter));
        }
    }
    pub fn remove_choosable_file_filter(&mut self, filter: &Rc<dyn FileFilter>) -> bool {
        let Some(i) = self.filters.iter().position(|f| Rc::ptr_eq(f, filter)) else {
            return false;
        };
        self.filters.remove(i);
        if self.filter.as_ref().is_some_and(|f| Rc::ptr_eq(f, filter)) {
            self.set_file_filter(self.filters.first().cloned());
        }
        self.changes.fire("ChoosableFileFilterChangedProperty");
        true
    }
    pub fn choosable_file_filters(&self) -> &[Rc<dyn FileFilter>] {
        &self.filters
    }
    pub fn approve_selection(&mut self) {
        self.result = DialogResult::Approve;
        self.actions.fire(self.result)
    }
    pub fn cancel_selection(&mut self) {
        self.result = DialogResult::Cancel;
        self.actions.fire(self.result)
    }
}
