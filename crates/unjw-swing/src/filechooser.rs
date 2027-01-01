//! File chooser models. Directory operations go through the caller's file
//! system view, preserving the VM's file namespace and access checks.
pub mod widget;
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
struct AcceptAll(String);
impl FileFilter for AcceptAll {
    fn description(&self) -> Option<&str> {
        Some(&self.0)
    }
    fn accept(&self, _: &Path, _: bool) -> bool {
        true
    }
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
/// Display values formatted by the file system view in the user's locale.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct FileDetails {
    pub size: String,
    pub kind: String,
    pub modified: String,
}
pub trait FileSystemView {
    fn details(&self, _: &Path) -> FileDetails {
        FileDetails::default()
    }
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
        file.is_absolute() && self.roots().iter().any(|r| r == file)
    }
    fn parent_directory(&self, file: &Path) -> Option<PathBuf> {
        if !self.exists(file) {
            None
        } else {
            file.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(Path::to_owned)
        }
    }
    fn is_parent(&self, folder: &Path, file: &Path) -> bool {
        !folder.as_os_str().is_empty() && file.parent() == Some(folder)
    }
    fn is_file_system_root(&self, file: &Path) -> bool {
        file.is_absolute() && file.parent().is_none()
    }
    fn is_file_system(&self, _file: &Path) -> bool {
        true
    }
    fn is_drive(&self, _file: &Path) -> bool {
        false
    }
    fn is_floppy_drive(&self, _file: &Path) -> bool {
        false
    }
    fn is_computer_node(&self, _file: &Path) -> bool {
        false
    }
    fn chooser_combo_box_files(&self) -> Vec<PathBuf> {
        self.roots()
    }
    fn chooser_shortcut_panel_files(&self) -> Vec<PathBuf> {
        vec![self.home_directory()]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadlessException;
type RevealFile = Box<dyn Fn(&Path)>;

pub struct JFileChooser<F> {
    drag_enabled: bool,
    accessory: Option<usize>,
    pub(crate) reveal: Option<RevealFile>,
    pub component: crate::controls::JComponent,
    pub file_system_view: F,
    pub file_view: Option<Rc<dyn FileView>>,
    pub(crate) ui_view: Option<Rc<dyn FileView>>,
    current_directory: Option<PathBuf>,
    selected_file: Option<PathBuf>,
    selected_files: Vec<PathBuf>,
    pub selection_mode: FileSelectionMode,
    pub multi_selection_enabled: bool,
    pub file_hiding_enabled: bool,
    pub dialog_type: DialogType,
    dialog: Option<crate::windows::JDialog<usize>>,
    pub dialog_title: Option<String>,
    pub approve_button_text: Option<String>,
    pub approve_button_mnemonic: i32,
    pub approve_button_tooltip: Option<String>,
    pub control_buttons_shown: bool,
    accept_all: Rc<dyn FileFilter>,
    use_accept_all: bool,
    filters: Vec<Rc<dyn FileFilter>>,
    filter: Option<Rc<dyn FileFilter>>,
    pub result: DialogResult,
    pub actions: EventListenerList<DialogResult>,
    pub changes: EventListenerList<&'static str>,
}
impl<F: FileSystemView> JFileChooser<F> {
    pub fn new(fs: F) -> Self {
        let dir = fs.default_directory();
        let all: Rc<dyn FileFilter> = Rc::new(AcceptAll("All Files".into()));
        Self {
            component: Default::default(),
            file_system_view: fs,
            drag_enabled: false,
            accessory: None,
            reveal: None,
            file_view: None,
            ui_view: None,
            current_directory: Some(dir),
            selected_file: None,
            selected_files: vec![],
            selection_mode: Default::default(),
            multi_selection_enabled: false,
            file_hiding_enabled: true,
            dialog_type: Default::default(),
            dialog: None,
            dialog_title: None,
            approve_button_text: None,
            approve_button_mnemonic: 0,
            approve_button_tooltip: None,
            control_buttons_shown: true,
            filters: vec![all.clone()],
            filter: Some(all.clone()),
            use_accept_all: true,
            accept_all: all,
            result: Default::default(),
            actions: Default::default(),
            changes: Default::default(),
        }
    }
    pub fn accept_all_file_filter(&self) -> &Rc<dyn FileFilter> {
        &self.accept_all
    }
    pub fn is_accept_all_file_filter_used(&self) -> bool {
        self.use_accept_all
    }
    pub(crate) fn set_accept_all_description(&mut self, description: &str) {
        if self.accept_all.description() == Some(description) {
            return;
        }
        let old = std::mem::replace(
            &mut self.accept_all,
            Rc::new(AcceptAll(description.to_owned())),
        );
        if let Some(slot) = self.filters.iter_mut().find(|f| Rc::ptr_eq(f, &old)) {
            *slot = self.accept_all.clone();
            self.changes.fire("ChoosableFileFilterChangedProperty");
        }
        if self.filter.as_ref().is_some_and(|f| Rc::ptr_eq(f, &old)) {
            self.set_file_filter(Some(self.accept_all.clone()));
        }
    }
    pub fn set_accept_all_file_filter_used(&mut self, used: bool) {
        let old = std::mem::replace(&mut self.use_accept_all, used);
        let all = self.accept_all.clone();
        self.remove_choosable_file_filter(&all);
        if used {
            self.add_choosable_file_filter(all);
        }
        if used != old {
            self.changes.fire("acceptAllFileFilterUsedChanged");
        }
    }
    pub fn reset_choosable_file_filters(&mut self) {
        self.set_file_filter(None);
        self.filters.clear();
        if self.use_accept_all {
            self.add_choosable_file_filter(self.accept_all.clone());
        }
        self.changes.fire("ChoosableFileFilterChangedProperty");
    }
    pub fn set_file_system_view(&mut self, view: F) {
        self.file_system_view = view;
        self.changes.fire("FileSystemViewChanged");
    }
    pub fn accessory(&self) -> Option<usize> {
        self.accessory
    }
    pub fn set_accessory(&mut self, accessory: Option<usize>) {
        if self.accessory != accessory || accessory.is_none() {
            self.accessory = accessory;
            self.changes.fire("AccessoryChangedProperty");
        }
    }
    pub fn drag_enabled(&self) -> bool {
        self.drag_enabled
    }
    pub fn set_drag_enabled(
        &mut self,
        enabled: bool,
        headless: bool,
    ) -> Result<(), HeadlessException> {
        if enabled && headless {
            return Err(HeadlessException);
        }
        self.drag_enabled = enabled;
        Ok(())
    }
    pub fn set_approve_button_mnemonic_char(&mut self, ch: u16) {
        let value = if (97..=122).contains(&ch) {
            ch - 32
        } else {
            ch
        };
        self.set_approve_button_mnemonic(i32::from(value))
    }
    pub fn ensure_file_is_visible(&self, file: &Path) {
        if let Some(show) = &self.reveal {
            show(file)
        }
    }
    pub fn set_file_view(&mut self, view: Option<Rc<dyn FileView>>) {
        if self
            .file_view
            .as_ref()
            .zip(view.as_ref())
            .is_some_and(|(a, b)| Rc::ptr_eq(a, b))
        {
            return;
        }
        self.file_view = view;
        self.changes.fire("fileViewChanged");
    }
    pub fn set_selection_mode(&mut self, value: FileSelectionMode) {
        if self.selection_mode != value {
            self.selection_mode = value;
            self.changes.fire("fileSelectionChanged");
        }
    }
    pub fn set_file_hiding_enabled(&mut self, value: bool) {
        if self.file_hiding_enabled != value {
            self.file_hiding_enabled = value;
            self.changes.fire("FileHidingChanged");
        }
    }
    pub fn set_control_buttons_shown(&mut self, value: bool) {
        if self.control_buttons_shown != value {
            self.control_buttons_shown = value;
            self.changes.fire("ControlButtonsAreShownChangedProperty");
        }
    }
    pub fn set_multi_selection_enabled(&mut self, value: bool) {
        if self.multi_selection_enabled != value {
            self.multi_selection_enabled = value;
            self.changes.fire("MultiSelectionEnabledChangedProperty");
        }
    }
    pub fn set_approve_button_mnemonic(&mut self, value: i32) {
        if self.approve_button_mnemonic != value {
            self.approve_button_mnemonic = value;
            self.changes.fire("ApproveButtonMnemonicChangedProperty");
        }
    }
    pub fn set_approve_button_tooltip(&mut self, value: Option<String>) {
        if self.approve_button_tooltip != value {
            self.approve_button_tooltip = value;
            self.changes.fire("ApproveButtonToolTipTextChangedProperty");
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
        if let Some(path) = self.selected_file.as_deref()
            && (!self.multi_selection_enabled || self.selected_files.len() <= 1)
        {
            self.ensure_file_is_visible(path)
        }
        if old != self.selected_file || old.is_none() {
            self.changes.fire("SelectedFileChangedProperty");
        }
    }
    pub fn set_selected_files(&mut self, files: Vec<PathBuf>) {
        self.selected_files = files;
        self.set_selected_file(self.selected_files.first().cloned());
        self.changes.fire("SelectedFilesChangedProperty");
    }
    fn view_value<T>(&self, get: impl Fn(&dyn FileView) -> Option<T>) -> Option<T> {
        self.file_view
            .as_deref()
            .and_then(&get)
            .or_else(|| self.ui_view.as_deref().and_then(get))
    }
    pub fn name(&self, file: &Path) -> String {
        self.file_view
            .as_ref()
            .and_then(|v| v.name(file))
            .unwrap_or_else(|| self.file_system_view.system_display_name(file))
    }
    pub fn description(&self, file: &Path) -> String {
        self.view_value(|v| v.description(file)).unwrap_or_else(|| {
            file.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
    }
    pub fn type_description(&self, file: &Path) -> String {
        self.display_type(file, self.file_system_view.details(file).kind)
    }
    pub(crate) fn display_type(&self, file: &Path, system: String) -> String {
        self.view_value(|v| v.type_description(file))
            .unwrap_or_else(|| {
                if !system.is_empty() {
                    system
                } else if self.file_system_view.is_directory(file) {
                    "Directory".into()
                } else {
                    "Generic File".into()
                }
            })
    }
    pub fn icon(&self, file: &Path) -> Option<usize> {
        self.view_value(|v| v.icon(file))
    }
    pub fn is_traversable(&self, file: &Path) -> bool {
        self.view_value(|v| v.is_traversable(file))
            .unwrap_or_else(|| self.file_system_view.is_traversable(file))
    }
    pub fn set_current_directory(&mut self, dir: Option<PathBuf>) {
        let mut next = match dir {
            Some(d) if !self.file_system_view.exists(&d) => self.current_directory.clone(),
            Some(d) => Some(d),
            None => Some(self.file_system_view.default_directory()),
        };
        if next.is_some() && self.current_directory == next {
            return;
        }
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
    pub fn file_filter(&self) -> Option<&Rc<dyn FileFilter>> {
        self.filter.as_ref()
    }
    pub fn set_file_filter(&mut self, filter: Option<Rc<dyn FileFilter>>) {
        let unchanged = self
            .filter
            .as_ref()
            .zip(filter.as_ref())
            .is_some_and(|(old, new)| Rc::ptr_eq(old, new));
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
        if !unchanged {
            self.changes.fire("fileFilterChanged");
        }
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
        if self.filter.as_ref().is_some_and(|f| Rc::ptr_eq(f, filter)) {
            let next = if self.use_accept_all && !Rc::ptr_eq(&self.accept_all, filter) {
                Some(self.accept_all.clone())
            } else {
                self.filters.get(usize::from(i == 0)).cloned()
            };
            self.set_file_filter(next);
        }
        self.filters.remove(i);
        self.changes.fire("ChoosableFileFilterChangedProperty");
        true
    }
    pub fn choosable_file_filters(&self) -> &[Rc<dyn FileFilter>] {
        &self.filters
    }
    pub fn approve_selection(&mut self) {
        self.result = DialogResult::Approve;
        if let Some(dialog) = &mut self.dialog {
            dialog.window.set_visible(false)
        }
        self.actions.fire(self.result)
    }
    pub fn cancel_selection(&mut self) {
        self.result = DialogResult::Cancel;
        if let Some(dialog) = &mut self.dialog {
            dialog.window.set_visible(false)
        }
        self.actions.fire(self.result)
    }
}

use crate::{plaf::FileChooserUI, windows::JDialog};
impl<F: FileSystemView> JFileChooser<F> {
    pub fn set_approve_button_text(&mut self, text: Option<String>) {
        if self.approve_button_text != text {
            self.approve_button_text = text;
            self.changes.fire("ApproveButtonTextChangedProperty")
        }
    }
    pub fn set_dialog_type(&mut self, kind: DialogType) {
        if self.dialog_type != kind {
            self.dialog_type = kind;
            if kind != DialogType::Custom {
                self.set_approve_button_text(None)
            }
            self.changes.fire("DialogTypeChangedProperty")
        }
    }
    pub fn set_dialog_title(&mut self, title: Option<String>) {
        if self.dialog_title != title {
            self.dialog_title = title;
            if let Some(d) = &mut self.dialog {
                d.title = self.dialog_title.clone().unwrap_or_default()
            }
            self.changes.fire("DialogTitleChangedProperty")
        }
    }
    pub fn dialog(&self) -> Option<&JDialog<usize>> {
        self.dialog.as_ref()
    }
    pub fn window_closing(&mut self) {
        if let Some(d) = &mut self.dialog {
            self.result = DialogResult::Cancel;
            d.window.set_visible(false)
        }
    }
    pub fn show_open_dialog(
        &mut self,
        dialog: JDialog<usize>,
        ui: &dyn FileChooserUI<Self>,
        host: impl FnOnce(&mut Self),
    ) -> DialogResult {
        self.set_dialog_type(DialogType::Open);
        self.show_dialog(dialog, ui, None, host)
    }
    pub fn show_save_dialog(
        &mut self,
        dialog: JDialog<usize>,
        ui: &dyn FileChooserUI<Self>,
        host: impl FnOnce(&mut Self),
    ) -> DialogResult {
        self.set_dialog_type(DialogType::Save);
        self.show_dialog(dialog, ui, None, host)
    }
    /// Host runs the modal peer and routes close, approve and cancel events
    /// back to the chooser. The host returns once the peer is hidden.
    pub fn show_dialog(
        &mut self,
        mut dialog: JDialog<usize>,
        ui: &dyn FileChooserUI<Self>,
        approve: Option<String>,
        host: impl FnOnce(&mut Self),
    ) -> DialogResult {
        if self.dialog.is_some() {
            return DialogResult::Error;
        }
        if approve.is_some() {
            self.set_approve_button_text(approve);
            self.set_dialog_type(DialogType::Custom);
        }
        dialog.title = ui.dialog_title(self);
        dialog.modal = true;
        dialog.window.root.component.right_to_left = self.component.right_to_left;
        dialog
            .window
            .root
            .set_default_button(ui.default_button(self).map(Rc::new));
        if dialog.undecorated {
            dialog.window.root.decoration_style =
                crate::desktop::WindowDecorationStyle::FileChooserDialog;
        }
        self.dialog = Some(dialog);
        self.result = DialogResult::Error;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ui.rescan_current_directory(self);
            self.dialog.as_mut().unwrap().window.set_visible(true);
            host(self);
            self.changes.fire("JFileChooserDialogIsClosingProperty");
        }));
        if let Some(mut dialog) = self.dialog.take() {
            dialog.window.dispose()
        }
        if let Err(e) = result {
            std::panic::resume_unwind(e)
        }
        self.result
    }
}

/// Folder naming follows the guest's file system, independent of the host OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileSystemKind {
    Unix,
    Windows,
    Generic,
}

impl FileSystemKind {
    pub fn create_folder(
        self,
        view: &dyn FileSystemView,
        dir: &Path,
        theme: crate::Theme,
        locale: &str,
        mkdirs: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<PathBuf> {
        let key = if self == Self::Windows {
            "FileChooser.win32.newFolder"
        } else {
            "FileChooser.other.newFolder"
        };
        let label = |key: &str| {
            theme
                .string(locale, key)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, key.to_owned()))
        };
        let mut folder = Folder {
            view,
            dir,
            first: label(key)?,
            pattern: theme.string(locale, &format!("{key}.subsequent")),
            mkdirs: Some(mkdirs),
        };
        let suffix = match self {
            Self::Unix => Some(1),
            Self::Windows => Some(2),
            Self::Generic => None,
        };
        match create_numbered_folder(&mut folder, suffix)? {
            FolderResult::Created(path) => Ok(path),
            FolderResult::AlreadyExists(path) => Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("Directory already exists:{}", path.display()),
            )),
            FolderResult::Failed(path) => Err(io::Error::other(path.display().to_string())),
        }
    }
}

/// Operations provided by the host for a folder in the guest file system.
/// The host supplies file objects as well as the localized names.
pub trait FolderDestination {
    type File;
    type Identity: Eq + std::hash::Hash;
    type Error;
    fn child(&mut self, suffix: Option<i32>) -> Result<Self::File, Self::Error>;
    fn existing(&mut self, file: &Self::File) -> Result<Option<Self::Identity>, Self::Error>;
    fn mkdirs(&mut self, file: &Self::File) -> Result<bool, Self::Error>;
}

pub enum FolderResult<F> {
    Created(F),
    AlreadyExists(F),
    Failed(F),
}

pub fn create_numbered_folder<D: FolderDestination>(
    destination: &mut D,
    mut suffix: Option<i32>,
) -> Result<FolderResult<D::File>, D::Error> {
    let mut tried = std::collections::HashSet::new();
    let mut file = destination.child(None)?;
    while let Some(key) = destination.existing(&file)? {
        if suffix.is_none() || !tried.insert(key) {
            return Ok(FolderResult::AlreadyExists(file));
        }
        file = destination.child(suffix)?;
        suffix = suffix.map(|n| n.wrapping_add(1));
    }
    Ok(if destination.mkdirs(&file)? {
        FolderResult::Created(file)
    } else {
        FolderResult::Failed(file)
    })
}

struct Folder<'a, F> {
    view: &'a dyn FileSystemView,
    dir: &'a Path,
    first: String,
    pattern: Option<String>,
    mkdirs: Option<F>,
}
impl<F: FnOnce(&Path) -> io::Result<()>> FolderDestination for Folder<'_, F> {
    type File = PathBuf;
    type Identity = PathBuf;
    type Error = io::Error;
    fn child(&mut self, suffix: Option<i32>) -> io::Result<PathBuf> {
        let name = match suffix {
            None => self.first.clone(),
            Some(n) => self
                .pattern
                .as_ref()
                .ok_or(io::ErrorKind::InvalidInput)?
                .replace("{0}", &n.to_string()),
        };
        Ok(self.view.child(self.dir, &name))
    }
    fn existing(&mut self, file: &PathBuf) -> io::Result<Option<PathBuf>> {
        Ok(self.view.exists(file).then(|| file.clone()))
    }
    fn mkdirs(&mut self, file: &PathBuf) -> io::Result<bool> {
        self.mkdirs.take().ok_or(io::ErrorKind::AlreadyExists)?(file)?;
        Ok(true)
    }
}

pub trait DirectoryEntries {
    type File;
    type Error;
    fn interrupted(&mut self) -> Result<bool, Self::Error>;
    fn hidden(&mut self, file: &Self::File) -> Result<bool, Self::Error>;
    fn visible_files(
        &mut self,
        files: impl IntoIterator<Item = Self::File>,
        hide: bool,
    ) -> Result<Vec<Self::File>, Self::Error> {
        let mut visible = Vec::new();
        for file in files {
            if self.interrupted()? {
                break;
            }
            if !hide || !self.hidden(&file)? {
                visible.push(file)
            }
        }
        Ok(visible)
    }
}

/// Java file names and extensions can contain unpaired UTF-16 surrogates.
/// Lowercase each well-formed substring using locale-independent Unicode rules.
fn lowercase_utf16(value: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut text = String::new();
    for ch in char::decode_utf16(value.iter().copied()) {
        match ch {
            Ok(ch) => text.push(ch),
            Err(error) => {
                out.extend(text.to_lowercase().encode_utf16());
                text.clear();
                out.push(error.unpaired_surrogate());
            }
        }
    }
    out.extend(text.to_lowercase().encode_utf16());
    out
}

impl FileNameExtensionFilter {
    pub fn accepts_name(name: &[u16], extensions: &[Vec<u16>]) -> bool {
        let Some(separator) = name.iter().rposition(|&unit| unit == b'.' as u16) else {
            return false;
        };
        if separator == 0 || separator + 1 == name.len() {
            return false;
        }
        let ext = lowercase_utf16(&name[separator + 1..]);
        extensions
            .iter()
            .any(|candidate| lowercase_utf16(candidate) == ext)
    }

    pub fn describe(
        identity: &[u16],
        description: Option<&[u16]>,
        extensions: &[Vec<u16>],
    ) -> Vec<u16> {
        let mut out = identity.to_vec();
        out.extend("[description=".encode_utf16());
        if let Some(text) = description {
            out.extend_from_slice(text)
        } else {
            out.extend("null".encode_utf16())
        }
        out.extend(" extensions=[".encode_utf16());
        for (i, ext) in extensions.iter().enumerate() {
            if i != 0 {
                out.extend(", ".encode_utf16())
            }
            out.extend_from_slice(ext);
        }
        out.extend("]]".encode_utf16());
        out
    }
}
