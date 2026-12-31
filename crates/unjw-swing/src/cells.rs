//! Swing list, table and tree editors and reusable cell renderers.
pub mod editor;
use crate::{
    Rectangle,
    choice::JComboBox,
    controls::{AbstractCellEditor, Alignment, JCheckBox, JComponent, JLabel},
    text::components::JTextField,
};
use editor::Kind;
use std::rc::Rc;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellValue<T> {
    Text(Vec<u16>),
    Boolean(bool),
    Item(Option<Rc<T>>),
}
impl<T: ToString> CellValue<T> {
    fn text(&self) -> Vec<u16> {
        match self {
            Self::Text(s) => s.clone(),
            Self::Boolean(b) => b.to_string().encode_utf16().collect(),
            Self::Item(v) => v
                .as_ref()
                .map_or_else(Vec::new, |s| s.to_string().encode_utf16().collect()),
        }
    }
}
pub enum EditorComponent<T> {
    Text(JTextField),
    Check(JCheckBox),
    Combo(JComboBox<T>),
}
pub struct DefaultCellEditor<T> {
    pub editor: EditorComponent<T>,
    pub base: AbstractCellEditor,
    pub click_count_to_start: usize,
    pub editing_item: Option<Rc<T>>,
}
pub trait CellEditor {
    type Value;
    fn cell_editor_value(&self) -> Self::Value;
    fn is_cell_editable(&self, clicks: Option<usize>) -> bool;
    fn should_select_cell(&self, mouse_dragged: bool) -> bool;
    fn stop_cell_editing(&mut self) -> bool;
    fn cancel_cell_editing(&mut self);
}
pub trait TableCellEditor: CellEditor {
    fn edit_table_cell(&mut self, value: Self::Value, renderer: Option<&JComponent>);
}
pub trait TreeCellEditor: CellEditor {
    fn edit_tree_cell(&mut self, text: &str);
}
impl<T: ToString + PartialEq> DefaultCellEditor<T> {
    pub fn new(mut editor: EditorComponent<T>) -> Self {
        let base = AbstractCellEditor::default();
        let weak = Rc::downgrade(&base.listeners);
        let stop = move || {
            if let Some(listeners) = weak.upgrade() {
                listeners.fire(crate::controls::Editing::Stopped)
            }
        };
        let kind = match &mut editor {
            EditorComponent::Text(field) => {
                field.actions.add(move |_| stop());
                Kind::Text
            }
            EditorComponent::Check(check) => {
                check
                    .button
                    .label
                    .component
                    .set_request_focus_enabled(false);
                check.button.events.add(move |e| {
                    if matches!(e, crate::ButtonEvent::Action { .. }) {
                        stop()
                    }
                });
                Kind::Check
            }
            EditorComponent::Combo(combo) => {
                combo
                    .component
                    .put_client_property("JComboBox.isTableCellEditor".into(), Some(true));
                combo.events.add(move |e| {
                    if matches!(e, crate::choice::ComboEvent::Action(_)) {
                        stop()
                    }
                });
                Kind::Combo
            }
        };
        Self {
            editor,
            base,
            click_count_to_start: kind.clicks() as usize,
            editing_item: None,
        }
    }
    pub fn kind(&self) -> Kind {
        match self.editor {
            EditorComponent::Text(_) => Kind::Text,
            EditorComponent::Check(_) => Kind::Check,
            EditorComponent::Combo(_) => Kind::Combo,
        }
    }
    pub fn set_value(&mut self, value: CellValue<T>) {
        match &mut self.editor {
            EditorComponent::Text(field) => field.text.set_text(&value.text()),
            EditorComponent::Check(check) => {
                let selected = match value {
                    CellValue::Boolean(b) => b,
                    CellValue::Text(s) => s == "true".encode_utf16().collect::<Vec<_>>(),
                    _ => false,
                };
                check.button.set_selected(selected)
            }
            EditorComponent::Combo(combo) => {
                let item = if let CellValue::Item(item) = value {
                    item
                } else {
                    let units = value.text();
                    combo
                        .model
                        .list()
                        .items()
                        .iter()
                        .find(|v| v.to_string().encode_utf16().eq(units.iter().copied()))
                        .cloned()
                };
                if !combo.set_selected_item(item) {
                    combo.set_selected_item(None);
                }
                self.editing_item = combo.model.selected().cloned()
            }
        }
    }
    pub fn action_performed(&mut self, preparing_popup: bool) {
        if self.kind().accept_action(preparing_popup) {
            self.stop_cell_editing();
        }
    }
}
impl<T: ToString + PartialEq> CellEditor for DefaultCellEditor<T> {
    type Value = CellValue<T>;
    fn cell_editor_value(&self) -> Self::Value {
        match &self.editor {
            EditorComponent::Text(f) => CellValue::Text(f.text.text().to_vec()),
            EditorComponent::Check(c) => CellValue::Boolean(c.button.is_selected()),
            EditorComponent::Combo(c) => CellValue::Item(c.model.selected().cloned()),
        }
    }
    fn is_cell_editable(&self, clicks: Option<usize>) -> bool {
        clicks.is_none_or(|n| n >= self.click_count_to_start)
    }
    fn should_select_cell(&self, mouse_dragged: bool) -> bool {
        self.kind().should_select(mouse_dragged)
    }
    fn stop_cell_editing(&mut self) -> bool {
        if let EditorComponent::Combo(c) = &mut self.editor {
            if c.editable {
                c.editor_action(self.editing_item.clone());
            }
        }
        self.base.stop_cell_editing()
    }
    fn cancel_cell_editing(&mut self) {
        self.base.cancel_cell_editing()
    }
}
impl<T: ToString + PartialEq> TableCellEditor for DefaultCellEditor<T> {
    fn edit_table_cell(&mut self, value: Self::Value, renderer: Option<&JComponent>) {
        self.set_value(value);
        if let EditorComponent::Check(check) = &mut self.editor {
            let c = &mut check.button.label.component;
            c.opaque = renderer.is_some();
            if let Some(r) = renderer {
                c.background = r.background;
                c.border = r.border.clone()
            }
        }
    }
}
impl<T: ToString + PartialEq> TreeCellEditor for DefaultCellEditor<T> {
    fn edit_tree_cell(&mut self, text: &str) {
        self.set_value(CellValue::Text(text.encode_utf16().collect()))
    }
}
pub trait ComboBoxEditor<T> {
    fn set_item(&mut self, value: Option<T>);
    fn item(&self) -> Option<T>;
    fn select_all(&mut self);
}
#[derive(Default)]
pub struct BasicComboBoxEditor {
    pub editor: JTextField,
}
impl ComboBoxEditor<Vec<u16>> for BasicComboBoxEditor {
    fn set_item(&mut self, value: Option<Vec<u16>>) {
        let value = value.unwrap_or_default();
        if self.editor.text.text() != value {
            self.editor.text.set_text(&value)
        }
    }
    fn item(&self) -> Option<Vec<u16>> {
        Some(self.editor.text.text().to_vec())
    }
    fn select_all(&mut self) {
        self.editor.text.select_all()
    }
}
pub trait ListCellRenderer<T> {
    /// The combo box display has no list index (the Java sentinel is -1).
    fn render_display(&mut self, value: &T, selected: bool) -> &JLabel {
        self.render(value, usize::MAX, selected, false)
    }
    fn render(&mut self, value: &T, index: usize, selected: bool, focus: bool) -> &JLabel;
}
pub struct DefaultListCellRenderer {
    pub label: JLabel,
    pub background: u32,
    pub foreground: u32,
    pub selection_background: u32,
    pub selection_foreground: u32,
}
impl Default for DefaultListCellRenderer {
    fn default() -> Self {
        let mut label = JLabel::new(None, None, Alignment::Leading);
        label.component.opaque = true;
        label.component.name = Some("List.cellRenderer".into());
        Self {
            label,
            background: 0xffffffff,
            foreground: 0xff000000,
            selection_background: 0xffb8cfe5,
            selection_foreground: 0xff000000,
        }
    }
}
impl<T: ToString> ListCellRenderer<T> for DefaultListCellRenderer {
    fn render(&mut self, value: &T, index: usize, selected: bool, focus: bool) -> &JLabel {
        self.label.set_text(Some(value.to_string()));
        self.label.icon = None;
        let c = &mut self.label.component;
        c.background = Some(if selected {
            self.selection_background
        } else {
            self.background
        });
        c.foreground = Some(if selected {
            self.selection_foreground
        } else {
            self.foreground
        });
        c.put_client_property("List.cellIndex".into(), Some(index));
        c.put_client_property("List.cellHasFocus".into(), Some(focus));
        &self.label
    }
}
#[derive(Default)]
pub struct CellRendererPane {
    pub children: Vec<usize>,
}
impl CellRendererPane {
    pub fn paint_component(
        &mut self,
        id: usize,
        c: &mut JComponent,
        bounds: Rectangle,
        paint: impl FnOnce(&JComponent),
    ) {
        if !self.children.contains(&id) {
            self.children.push(id)
        }
        let buffered = std::mem::replace(&mut c.double_buffered, false);
        c.bounds = bounds;
        paint(c);
        c.double_buffered = buffered;
        c.bounds = Self::parked(bounds)
    }
    pub fn remove_all(&mut self) {
        self.children.clear()
    }
}

pub trait TableCellRenderer<T> {
    fn render_cell(
        &self,
        table: &crate::table_view::JTable<T>,
        value: Option<&T>,
        selected: bool,
        focused: bool,
        row: usize,
        column: usize,
    ) -> JLabel;
}
impl<T: ToString> TableCellRenderer<T> for crate::plaf::basic::DefaultTableCellRenderer {
    fn render_cell(
        &self,
        table: &crate::table_view::JTable<T>,
        value: Option<&T>,
        selected: bool,
        focused: bool,
        row: usize,
        _column: usize,
    ) -> JLabel {
        let mut label = JLabel::default();
        label.set_text(Some(value.map(ToString::to_string).unwrap_or_default()));
        label.component.right_to_left = !table.left_to_right;
        label.component.opaque = true;
        label.component.background = Some(if selected {
            self.selection_background
        } else if row % 2 == 1 {
            self.alternate.unwrap_or(self.background)
        } else {
            self.background
        });
        label.component.foreground = Some(if selected {
            self.selection_foreground
        } else {
            self.foreground
        });
        if focused {
            if let Some(color) = self.focus {
                label
                    .component
                    .put_client_property("Table.focusCellHighlightBorder".into(), Some(color))
            }
        }
        label
    }
}

/// A renderer can be an AWT Component, a Swing component or absent.
pub trait RendererHost {
    type Error;
    type Graphics: Copy;
    fn attach(&mut self) -> Result<(), Self::Error>;
    fn set_bounds(&mut self, bounds: Rectangle) -> Result<(), Self::Error>;
    fn validate(&mut self) -> Result<(), Self::Error>;
    fn buffered(&mut self) -> Result<bool, Self::Error>;
    fn set_buffered(&mut self, value: bool) -> Result<(), Self::Error>;
    fn create(&mut self, bounds: Rectangle) -> Result<Self::Graphics, Self::Error>;
    fn paint(&mut self, g: Self::Graphics) -> Result<(), Self::Error>;
    fn dispose(&mut self, g: Self::Graphics) -> Result<(), Self::Error>;
}
impl CellRendererPane {
    fn parked(bounds: Rectangle) -> Rectangle {
        Rectangle::new(
            bounds.width.wrapping_neg(),
            bounds.height.wrapping_neg(),
            0,
            0,
        )
    }
    pub fn render<H: RendererHost>(
        host: &mut H,
        bounds: Rectangle,
        validate: bool,
    ) -> Result<(), H::Error> {
        host.attach()?;
        host.set_bounds(bounds)?;
        if validate {
            host.validate()?;
        }
        let buffered = host.buffered()?;
        if buffered {
            host.set_buffered(false)?;
        }
        let g = host.create(bounds)?;
        let result = host.paint(g);
        host.dispose(g)?;
        result?;
        if buffered {
            host.set_buffered(true)?;
        }
        host.set_bounds(Self::parked(bounds))
    }
}
