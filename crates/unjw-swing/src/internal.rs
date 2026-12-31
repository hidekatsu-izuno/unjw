//! Implementation helpers shared by the Rust UI delegates.
use crate::{
    Rectangle,
    border::Graphics,
    graphics::Icon,
    table_view::{JTable, SortOrder},
};
pub struct SortArrowIcon {
    pub ascending: bool,
    pub color: u32,
}
impl Icon for SortArrowIcon {
    fn icon_width(&self) -> i32 {
        17
    }
    fn icon_height(&self) -> i32 {
        7
    }
    fn paint_icon(&self, _: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32) {
        for line in 0..5 {
            let row = if self.ascending { line } else { 4 - line };
            g.fill(
                self.color,
                Rectangle::new(x + 9 - line, y + row, 2 * line + 1, 1),
            )
        }
    }
}
pub struct DefaultTableCellHeaderRenderer {
    pub foreground: u32,
    pub background: u32,
    pub right_align_arrow: bool,
    pub printing: bool,
}
impl DefaultTableCellHeaderRenderer {
    pub fn column_sort_order<T: Ord>(table: &JTable<T>, column: usize) -> Option<SortOrder> {
        let key = table.sorter.sort_keys().first()?;
        (table.convert_column_index_to_model(column) == Some(key.column)).then_some(key.order)
    }
    pub fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rectangle,
        text: &str,
        order: Option<SortOrder>,
        rtl: bool,
    ) {
        self.paint_with_metrics(g, None, r, text, order, rtl);
    }
    pub(crate) fn paint_with_metrics(
        &self,
        g: &mut dyn Graphics,
        metrics: Option<&dyn crate::utilities::FontMetrics>,
        r: Rectangle,
        text: &str,
        order: Option<SortOrder>,
        rtl: bool,
    ) {
        g.fill(self.background, r);
        g.stroke(0xff808080, r, 1., 0);
        let mut area = r.inset(1, 2, 1, 2);
        if let Some(sort) = order.filter(|s| !self.printing && *s != SortOrder::Unsorted) {
            let arrow = SortArrowIcon {
                ascending: sort == SortOrder::Ascending,
                color: self.foreground,
            };
            let w = arrow.icon_width();
            let left = rtl && !self.right_align_arrow;
            let x = if left {
                area.x
            } else {
                area.x + area.width - w
            };
            let y = r.y + (r.height - arrow.icon_height()) / 2;
            arrow.paint_icon(None, g, x, y);
            if left {
                area.x += w
            }
            area.width = (area.width - w).max(0)
        }
        if let Some(metrics) = metrics {
            crate::plaf::basic::BasicHTML::paint_cell(
                g,
                metrics,
                text.into(),
                self.foreground,
                area,
                rtl,
            )
        } else {
            g.label(text, self.foreground, area)
        }
    }
}

use crate::{
    action::Action,
    border::Insets,
    defaults::{UIDefaults, Value},
};
use std::{any::Any, cell::RefCell, collections::HashMap, rc::Rc, sync::Mutex};
pub struct AccumulativeRunnable<T> {
    pending: Mutex<Option<Vec<T>>>,
}
impl<T> Default for AccumulativeRunnable<T> {
    fn default() -> Self {
        Self {
            pending: Mutex::new(None),
        }
    }
}
impl<T> AccumulativeRunnable<T> {
    pub fn add(&self, items: impl IntoIterator<Item = T>, submit: impl FnOnce()) {
        let mut p = self.pending.lock().unwrap();
        let schedule = p.is_none();
        p.get_or_insert_with(Vec::new).extend(items);
        drop(p);
        if schedule {
            submit()
        }
    }
    pub fn run(&self, work: impl FnOnce(Vec<T>)) {
        let items = self.pending.lock().unwrap().take();
        if let Some(items) = items {
            work(items)
        }
    }
}
pub struct BakedArrayList<T> {
    items: Vec<T>,
    hash: i32,
}
impl<T> BakedArrayList<T> {
    pub fn new(items: Vec<T>, hash: impl Fn(&T) -> i32) -> Self {
        let code = items
            .iter()
            .rev()
            .fold(1i32, |v, item| v.wrapping_mul(31).wrapping_add(hash(item)));
        Self { items, hash: code }
    }
    pub fn hash_code(&self) -> i32 {
        self.hash
    }
    pub fn items(&self) -> &[T] {
        &self.items
    }
}
impl<T: PartialEq> PartialEq for BakedArrayList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.items == other.items
    }
}
impl<T: Eq> Eq for BakedArrayList<T> {}
impl<T> std::hash::Hash for BakedArrayList<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_i32(self.hash)
    }
}
pub struct UIAction<E> {
    pub name: String,
    pub accept: fn(Option<&E>) -> bool,
    pub perform: fn(&E),
}
impl<E> Action<E> for UIAction<E> {
    fn accept(&self, event: &E) -> bool {
        (self.accept)(Some(event))
    }
    fn is_enabled(&self) -> bool {
        (self.accept)(None)
    }
    fn action_performed(&self, e: &E) {
        (self.perform)(e)
    }
}

/// One instance per event queue, owned by its host.
#[derive(Default)]
pub struct SwingContext {
    pub(crate) pressed_keys: RefCell<std::collections::HashSet<i32>>,
    verifying: std::cell::Cell<Option<*const crate::controls::JComponent>>,
    values: RefCell<HashMap<usize, Rc<dyn Any>>>,
}
impl SwingContext {
    /// The permanent owner comes from AWT. Verification may itself request focus.
    pub fn request_focus(
        &self,
        owner: Option<&crate::controls::JComponent>,
        target: &crate::controls::JComponent,
        request: impl FnOnce() -> bool,
    ) -> bool {
        if let Some(source) = owner
            && target.verify_input_when_focus_target()
            && !std::ptr::eq(source, target)
            && let Some(verifier) = &source.input_verifier
            && self.verifying.get() != Some(source)
        {
            struct Restore<'a, T: Copy>(&'a std::cell::Cell<T>, T);
            impl<T: Copy> Drop for Restore<'_, T> {
                fn drop(&mut self) {
                    self.0.set(self.1)
                }
            }
            let _restore = Restore(&self.verifying, self.verifying.replace(Some(source)));
            if !verifier.should_yield_focus(source, target) {
                return false;
            }
        }
        request()
    }

    pub fn get<T: 'static>(&self, key: usize) -> Option<Rc<T>> {
        self.values.borrow().get(&key)?.clone().downcast().ok()
    }
    pub fn put<T: 'static>(&self, key: usize, value: Rc<T>) {
        self.values.borrow_mut().insert(key, value);
    }
    pub fn remove(&self, key: usize) -> Option<Rc<dyn Any>> {
        self.values.borrow_mut().remove(&key)
    }
}
pub struct DefaultLookup<'a> {
    pub defaults: &'a mut UIDefaults,
    pub lookup: Option<&'a dyn Fn(&str) -> Option<Value>>,
}
impl DefaultLookup<'_> {
    pub fn get(&mut self, key: &str) -> Option<Value> {
        match self.lookup {
            Some(f) => f(key),
            None => self.defaults.get(key),
        }
    }
    pub fn integer(&mut self, key: &str, fallback: i32) -> i32 {
        if let Some(Value::Integer(n)) = self.get(key) {
            n
        } else {
            fallback
        }
    }
    pub fn boolean(&mut self, key: &str, fallback: bool) -> bool {
        if let Some(Value::Boolean(n)) = self.get(key) {
            n
        } else {
            fallback
        }
    }
    pub fn color(&mut self, key: &str, fallback: u32) -> u32 {
        if let Some(Value::Color(n)) = self.get(key) {
            n
        } else {
            fallback
        }
    }
    pub fn insets(&mut self, key: &str, fallback: Insets) -> Insets {
        if let Some(Value::Insets(n)) = self.get(key) {
            n
        } else {
            fallback
        }
    }
    pub fn icon(&mut self, key: &str) -> Option<usize> {
        if let Some(Value::Icon(n)) = self.get(key) {
            Some(n)
        } else {
            None
        }
    }
    pub fn border(&mut self, key: &str) -> Option<usize> {
        if let Some(Value::Border(n)) = self.get(key) {
            Some(n)
        } else {
            None
        }
    }
}
pub type ImageIconUIResource = crate::plaf::Resource<crate::graphics::ImageIcon>;
pub struct PrintColorUIResource {
    pub rgb: u32,
    pub print_color: u32,
}
impl crate::plaf::UIResource for PrintColorUIResource {}
pub struct StringUIClientPropertyKey(pub String);
impl std::fmt::Display for StringUIClientPropertyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
pub struct SwingPainting;
impl SwingPainting {
    pub fn apply_insets(r: &mut Rectangle, i: Insets, ltr: bool) {
        r.x += if ltr { i.left } else { i.right };
        r.y += i.top;
        r.width -= i.left + i.right;
        r.height -= i.top + i.bottom
    }
    pub fn paint_icon(g: &mut dyn Graphics, icon: &dyn Icon, r: Rectangle) {
        icon.paint_icon(None, g, r.x, r.y)
    }
    pub fn paint_border(g: &mut dyn Graphics, border: &dyn crate::border::Border, r: Rectangle) {
        border.paint(g, r)
    }
}
struct CachedImage<K, I> {
    key: K,
    config: usize,
    width: i32,
    height: i32,
    image: Rc<I>,
}
pub struct CachedPainter<K, I> {
    capacity: usize,
    entries: RefCell<std::collections::VecDeque<CachedImage<K, I>>>,
}
impl<K: PartialEq, I> CachedPainter<K, I> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: RefCell::default(),
        }
    }
    pub fn flush(&self) {
        self.entries.borrow_mut().clear()
    }
    pub fn paint(
        &self,
        config: usize,
        key: K,
        r: Rectangle,
        render: impl FnOnce(i32, i32) -> I,
        draw: impl FnOnce(&I, Rectangle),
    ) {
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        let mut cache = self.entries.borrow_mut();
        let hit = cache.iter().position(|e| {
            e.config == config && e.key == key && e.width == r.width && e.height == r.height
        });
        let entry = if let Some(i) = hit {
            cache.remove(i).unwrap()
        } else {
            drop(cache);
            let image = Rc::new(render(r.width, r.height));
            cache = self.entries.borrow_mut();
            CachedImage {
                config,
                key,
                width: r.width,
                height: r.height,
                image,
            }
        };
        let image = entry.image.clone();
        if self.capacity > 0 {
            cache.push_front(entry);
            cache.truncate(self.capacity)
        }
        drop(cache);
        draw(&image, r)
    }
}
pub trait MenuItemCheckIconFactory<C> {
    fn icon(&self, item: &C) -> Box<dyn Icon>;
    fn compatible(&self, icon: &dyn Icon, prefix: &str) -> bool;
}

use crate::{controls::JComponent, panes::Point, utilities::FontMetrics};
pub struct SwingAccessor;
thread_local! {static ALLOW_HTML_OBJECT:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
impl SwingAccessor {
    pub fn allow_html_object() -> Option<bool> {
        ALLOW_HTML_OBJECT.get()
    }
    pub fn set_allow_html_object(enabled: Option<bool>) {
        ALLOW_HTML_OBJECT.set(enabled)
    }
}
pub trait UndoableEditLockSupport {
    fn lock_edit(&self);
    fn unlock_edit(&self);
}
pub trait FrameEditorPaneTag {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Leading,
    Middle,
    Trailing,
}
pub struct SwingUtilities2;
impl SwingUtilities2 {
    fn section(start: i32, length: i32, point: i32, forward: bool, three: bool) -> Section {
        let offset = i64::from(point) - i64::from(start);
        let first = if three {
            let edge = i64::from(if length >= 30 { 10 } else { length / 3 });
            if offset < edge {
                true
            } else if offset >= i64::from(length) - edge {
                false
            } else {
                return Section::Middle;
            }
        } else {
            offset < i64::from(length / 2)
        };
        if first == forward {
            Section::Leading
        } else {
            Section::Trailing
        }
    }
    pub fn lies_in_horizontal(r: Rectangle, p: Point, ltr: bool, three: bool) -> Section {
        Self::section(r.x, r.width, p.x, ltr, three)
    }
    pub fn lies_in_vertical(r: Rectangle, p: Point, three: bool) -> Section {
        Self::section(r.y, r.height, p.y, true, three)
    }
    pub fn set_skip_click_count(c: &mut JComponent, n: i32) {
        c.put_client_property("skipClickCount".into(), Some(n))
    }
    pub fn adjusted_click_count(c: &mut JComponent, n: i32) -> i32 {
        if n == 1 {
            c.client_properties.remove("skipClickCount");
            1
        } else {
            n - c
                .client_property::<i32>("skipClickCount")
                .copied()
                .unwrap_or(0)
        }
    }
    pub fn defaults_int(d: &mut UIDefaults, key: &str, locale: &str, fallback: i32) -> i32 {
        match d.get_localized(key, locale) {
            Some(Value::Integer(i)) => i,
            Some(Value::Text(s)) => s.parse().unwrap_or(fallback),
            _ => fallback,
        }
    }
    pub fn boolean(c: &JComponent, d: &mut UIDefaults, key: &str) -> bool {
        c.client_property::<bool>(key)
            .copied()
            .unwrap_or_else(|| d.get_boolean(key))
    }
    pub fn clip_string_if_necessary(metrics: &dyn FontMetrics, text: &str, width: i32) -> String {
        crate::utilities::clip_string(metrics, text, width)
    }
    pub fn set_alt_graph_mask(modifier: i32) -> i32 {
        modifier | 8192
    }
    pub fn system_mnemonic_key_mask() -> i32 {
        8
    }
    pub fn draw_h_line(g: &mut dyn Graphics, color: u32, x1: i32, x2: i32, y: i32) {
        g.fill(
            color,
            Rectangle::new(
                x1.min(x2),
                y,
                x1.abs_diff(x2).min(i32::MAX as u32 - 1) as i32 + 1,
                1,
            ),
        )
    }
    pub fn draw_v_line(g: &mut dyn Graphics, color: u32, x: i32, y1: i32, y2: i32) {
        g.fill(
            color,
            Rectangle::new(
                x,
                y1.min(y2),
                1,
                y1.abs_diff(y2).min(i32::MAX as u32 - 1) as i32 + 1,
            ),
        )
    }
}

pub struct DesktopProperty {
    pub key: String,
    pub fallback: Value,
    cached: RefCell<Option<Value>>,
}
impl DesktopProperty {
    pub fn new(key: String, fallback: Value) -> Self {
        Self {
            key,
            fallback,
            cached: RefCell::default(),
        }
    }
    pub fn create_value(&self, lookup: impl FnOnce(&str) -> Option<Value>) -> Value {
        if let Some(v) = self.cached.borrow().as_ref() {
            return v.clone();
        }
        let value = lookup(&self.key).unwrap_or_else(|| self.fallback.clone());
        self.cached.replace(Some(value.clone()));
        value
    }
    pub fn invalidate(&self) {
        self.cached.take();
    }
}
pub type Paint9Painter = crate::plaf::nimbus::ImageScalingHelper;
use crate::{
    filechooser::{FileSystemView, JFileChooser},
    plaf::{FileChooserUI, basic::BasicFileChooserUI},
};
use std::{
    io,
    path::{Path, PathBuf},
};
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum FileViewType {
    #[default]
    List,
    Details,
}
#[derive(Default)]
pub struct FilePane {
    pub view: FileViewType,
    pub editing: Option<PathBuf>,
    pub read_only: bool,
}
impl FilePane {
    pub fn select<F: FileSystemView>(
        &self,
        ui: &BasicFileChooserUI,
        c: &mut JFileChooser<F>,
        indices: &[usize],
    ) {
        let model = ui.model.borrow();
        let mut selected = vec![];
        for &i in indices {
            let Some(p) = model.entries().get(i) else {
                continue;
            };
            if c.file_system_view.is_directory(p) {
                if !c.is_directory_selection_enabled() {
                    continue;
                }
            } else if !c.is_file_selection_enabled() {
                continue;
            }
            selected.push(p.clone());
            if !c.multi_selection_enabled {
                break;
            }
        }
        drop(model);
        if c.multi_selection_enabled {
            c.set_selected_files(selected)
        } else {
            c.set_selected_file(selected.pop())
        }
    }
    pub fn activate<F: FileSystemView>(
        &self,
        ui: &BasicFileChooserUI,
        c: &mut JFileChooser<F>,
        index: usize,
    ) {
        let item = ui.model.borrow().entries().get(index).cloned();
        if let Some(p) = item {
            if c.is_traversable(&p) {
                c.set_current_directory(Some(p));
                ui.rescan_current_directory(c)
            } else if c.is_file_selection_enabled() {
                self.select(ui, c, &[index]);
                c.approve_selection()
            }
        }
    }
    pub fn rename<F: FileSystemView>(
        &mut self,
        ui: &BasicFileChooserUI,
        c: &mut JFileChooser<F>,
        name: &str,
        rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    ) -> io::Result<bool> {
        let Some(old) = self.editing.take() else {
            return Ok(false);
        };
        let name = name.trim();
        if self.read_only || name.is_empty() || Path::new(name).file_name() != Some(name.as_ref()) {
            return Ok(false);
        }
        let fs = &c.file_system_view;
        let Some(dir) = fs.parent_directory(&old) else {
            return Ok(false);
        };
        let mut new_name = name.to_owned();
        let display = c.name(&old);
        if let Some(actual) = old.file_name().and_then(|v| v.to_str()) {
            if let Some(suffix) = actual.strip_prefix(&display).filter(|v| v.starts_with('.')) {
                new_name.push_str(suffix)
            }
        }
        let dest = fs.child(&dir, &new_name);
        if dest == old {
            return Ok(false);
        }
        if fs.exists(&dest) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        ui.model.borrow_mut().rename_file(c, &old, &dest, rename)?;
        if c.multi_selection_enabled {
            c.set_selected_files(vec![dest.clone()]);
        } else {
            c.set_selected_file(Some(dest.clone()));
        }
        ui.ensure_file_is_visible(c, &dest);
        Ok(true)
    }
}

pub struct GTKKeybindings;
pub struct WindowsKeybindings;
impl GTKKeybindings {
    pub fn install(d: &mut UIDefaults) {
        install_keys(d, include_str!("../resources/gtk-keys.tsv"))
    }
}
impl WindowsKeybindings {
    pub fn install(d: &mut UIDefaults) {
        install_keys(d, include_str!("../resources/windows-keys.tsv"))
    }
}
pub(crate) fn install_keys(d: &mut UIDefaults, data: &str) {
    let mut name = "";
    let mut bindings = vec![];
    for line in data.lines() {
        if let Some(key) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            if !name.is_empty() {
                d.put(
                    name,
                    Some(Value::KeyBindings(std::mem::take(&mut bindings))),
                );
            }
            name = key
        } else if let Some((key, action)) = line.split_once('\t') {
            // RETURN has no AWT key code. InputMap.put ignores the resulting null stroke.
            if key == "RETURN" {
                continue;
            }
            let stroke = crate::action::KeyStroke::parse(key).expect("built-in Swing key binding");
            bindings.push((stroke, action.into()))
        }
    }
    if !name.is_empty() {
        d.put(name, Some(Value::KeyBindings(bindings)));
    }
}

/// Column widths accumulated across siblings in a popup menu.
#[derive(Default, Clone, Copy, Debug)]
pub struct MenuItemLayoutHelper {
    pub check: i32,
    pub icon: i32,
    pub text: i32,
    pub accelerator: i32,
    pub arrow: i32,
}
impl MenuItemLayoutHelper {
    pub fn include(&mut self, row: Self) {
        self.check = self.check.max(row.check);
        self.icon = self.icon.max(row.icon);
        self.text = self.text.max(row.text);
        self.accelerator = self.accelerator.max(row.accelerator);
        self.arrow = self.arrow.max(row.arrow);
    }
    pub fn preferred_width(&self, gap: i32, icon_gap: i32) -> i32 {
        let gaps = 2 + i32::from(self.accelerator > 0);
        self.check
            + self.icon
            + self.text
            + self.accelerator
            + self.arrow
            + gaps * gap
            + if self.icon > 0 && self.text > 0 {
                icon_gap
            } else {
                0
            }
    }
    /// Check, icon, label, accelerator, and submenu arrow, in logical order.
    pub fn layout(&self, r: Rectangle, gap: i32, icon_gap: i32, rtl: bool) -> [Rectangle; 5] {
        let icon = self.check + gap;
        let text = icon
            + self.icon
            + if self.icon > 0 && self.text > 0 {
                icon_gap
            } else {
                0
            };
        let arrow = r.width - self.arrow;
        let accelerator = arrow - gap - self.accelerator;
        let end = accelerator - if self.accelerator > 0 { gap } else { 0 };
        [
            (0, self.check),
            (icon, self.icon),
            (text, (end - text).max(0)),
            (accelerator, self.accelerator),
            (arrow, self.arrow),
        ]
        .map(|(x, width)| {
            let a = x.clamp(0, r.width.max(0));
            let b = (x + width).clamp(a, r.width.max(0));
            Rectangle::new(
                r.x + if rtl { r.width - b } else { a },
                r.y,
                b - a,
                r.height,
            )
        })
    }
}
