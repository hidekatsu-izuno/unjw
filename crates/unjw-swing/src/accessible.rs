//! Swing-specific accessible properties. The host supplies AWT focus,
//! visibility and parent relationships, and maps component IDs to peers.
use crate::ListSelectionModel;
use crate::{
    Range,
    action::KeyStroke,
    choice::{JComboBox, JList},
    controls::*,
};
use std::collections::BTreeSet;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    #[default]
    SwingComponent,
    Icon,
    Label,
    PushButton,
    ToggleButton,
    RadioButton,
    CheckBox,
    Panel,
    ProgressBar,
    ScrollBar,
    Slider,
    List,
    ListItem,
    ComboBox,
    Separator,
    ToolBar,
    ToolTip,
    Text,
    PasswordText,
    Table,
    Tree,
    TreeItem,
    TableCell,
    PageTabList,
    PageTab,
    SpinBox,
    FileChooser,
    ColorChooser,
    Alert,
    OptionPane,
    Viewport,
    ScrollPane,
    SplitPane,
    RootPane,
    DesktopPane,
    InternalFrame,
    Menu,
    MenuBar,
    MenuItem,
    PopupMenu,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Enabled,
    Opaque,
    Focused,
    Armed,
    Pressed,
    Checked,
    Horizontal,
    Vertical,
    Busy,
    Selected,
    Selectable,
    Expanded,
    Collapsed,
    Editable,
    MultiSelectable,
    SingleLine,
    MultiLine,
}
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct AccessibleJComponent {
    pub role: Role,
    pub name: Option<String>,
    pub description: Option<String>,
    pub states: BTreeSet<State>,
    pub labeled_by: Option<usize>,
    pub label_for: Option<usize>,
    pub key_binding: Option<KeyStroke>,
    pub children: Vec<usize>,
    pub icon: Option<usize>,
}
impl AccessibleJComponent {
    pub fn inherit_label(&mut self, lookup: impl FnOnce(usize) -> Option<Self>) {
        if let Some(label) = self.labeled_by.and_then(lookup) {
            self.name = self.name.take().or(label.name);
            self.description = self.description.take().or(label.description);
            self.key_binding = self.key_binding.take().or(label.key_binding);
        }
    }
    fn set(&mut self, state: State, active: bool) {
        if active {
            self.states.insert(state);
        } else {
            self.states.remove(&state);
        }
    }
    fn orientation(&mut self, o: Orientation) {
        self.states.insert(if o == Orientation::Horizontal {
            State::Horizontal
        } else {
            State::Vertical
        });
    }
}
pub trait Accessible {
    fn accessible_context(&self) -> AccessibleJComponent;
}
impl Accessible for crate::graphics::ImageIcon {
    fn accessible_context(&self) -> AccessibleJComponent {
        AccessibleJComponent {
            role: Role::Icon,
            icon: self.image(),
            ..Default::default()
        }
    }
}
pub trait AccessibleIcon {
    fn icon_description(&self) -> Option<&str>;
    fn set_icon_description(&mut self, description: Option<String>);
    fn icon_size(&self) -> crate::panes::Dimension;
}
impl AccessibleIcon for crate::graphics::ImageIcon {
    fn icon_description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    fn set_icon_description(&mut self, description: Option<String>) {
        self.description = description;
    }
    fn icon_size(&self) -> crate::panes::Dimension {
        use crate::graphics::Icon;
        crate::panes::Dimension::new(self.icon_width(), self.icon_height())
    }
}
impl JComponent {
    fn context(&self, role: Role, text: Option<&str>) -> AccessibleJComponent {
        let string = |key| self.client_property::<String>(key).cloned();
        let mut result = AccessibleJComponent {
            role,
            name: string("AccessibleName")
                .or_else(|| text.map(str::to_owned))
                .or_else(|| self.border.as_ref()?.title().map(str::to_owned)),
            description: string("AccessibleDescription").or_else(|| self.tooltip.clone()),
            labeled_by: self.client_property::<usize>("labeledBy").copied(),
            children: self.children.clone(),
            ..Default::default()
        };
        result.set(State::Enabled, !self.disabled);
        result.set(State::Opaque, self.opaque);
        result
    }
}
impl Accessible for JComponent {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.context(Role::SwingComponent, None)
    }
}
impl JLabel {
    pub fn set_label_for(
        &mut self,
        id: usize,
        target: Option<usize>,
        mut lookup: impl FnMut(usize, &mut dyn FnMut(&mut JComponent)),
    ) {
        if let Some(old) = self.component.client_property::<usize>("labelFor").copied() {
            lookup(old, &mut |previous| {
                if previous.client_property::<usize>("labeledBy") == Some(&id) {
                    previous.put_client_property::<usize>("labeledBy".into(), None)
                }
            });
        }
        self.component
            .put_client_property("labelFor".into(), target);
        if let Some(next) = target {
            lookup(next, &mut |c| {
                c.put_client_property("labeledBy".into(), Some(id))
            })
        }
    }
    fn label_context(&self, role: Role) -> AccessibleJComponent {
        let mut ctx = self.component.context(role, self.text.as_deref());
        ctx.label_for = self.component.client_property::<usize>("labelFor").copied();
        ctx.icon = self.icon;
        if self.displayed_mnemonic != 0 {
            ctx.key_binding = Some(KeyStroke::pressed(
                self.displayed_mnemonic,
                if role == Role::Label {
                    0
                } else {
                    crate::internal::SwingUtilities2::system_mnemonic_key_mask()
                },
                false,
            ))
        }
        ctx
    }
}
impl Accessible for JLabel {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.label_context(Role::Label);
        if ctx.name.as_deref().is_none_or(str::is_empty) && self.icon.is_some() {
            ctx.role = Role::Icon;
        }
        ctx
    }
}
pub trait AccessibleAction {
    fn actions(&self) -> &'static [&'static str];
    fn do_action(&mut self, index: usize, when: i64) -> bool;
}
pub trait AccessibleValue {
    fn value_range(&self) -> Range;
    fn set_current_value(&mut self, value: i32);
}
impl AbstractButton {
    fn button_context(&self, role: Role) -> AccessibleJComponent {
        let mut ctx = self.label.label_context(role);
        let state = self.model.borrow().state();
        ctx.set(State::Enabled, state.enabled);
        ctx.set(State::Armed, state.armed);
        ctx.set(State::Pressed, state.pressed);
        ctx.set(State::Checked, state.selected);
        ctx
    }
}
pub fn accessible_button_click(index: i32) -> bool {
    index == 0
}
pub fn accessible_button_value<H, V, E>(
    host: &mut H,
    value: Option<V>,
    number: impl FnOnce(&mut H, V) -> Result<i32, E>,
    select: impl FnOnce(&mut H, bool) -> Result<(), E>,
) -> Result<bool, E> {
    let Some(value) = value else { return Ok(false) };
    let selected = number(host, value)? != 0;
    select(host, selected)?;
    Ok(true)
}
macro_rules! button {
    ($ty:ty,$field:tt,$role:ident) => {
        impl Accessible for $ty {
            fn accessible_context(&self) -> AccessibleJComponent {
                self.$field.button_context(Role::$role)
            }
        }
        impl AccessibleAction for $ty {
            fn actions(&self) -> &'static [&'static str] {
                &["click"]
            }
            fn do_action(&mut self, index: usize, when: i64) -> bool {
                if !i32::try_from(index).is_ok_and(accessible_button_click) {
                    return false;
                }
                self.$field.do_click(when, 0);
                true
            }
        }
        impl AccessibleValue for $ty {
            fn value_range(&self) -> Range {
                Range {
                    min: 0,
                    max: 1,
                    extent: 0,
                    value: i32::from(self.$field.is_selected()),
                    adjusting: false,
                }
            }
            fn set_current_value(&mut self, value: i32) {
                self.$field.set_selected(value != 0)
            }
        }
    };
}
button!(JButton, button, PushButton);
button!(JRadioButton, 0, RadioButton);
button!(JToggleButton, 0, ToggleButton);
button!(JCheckBox, button, CheckBox);

macro_rules! bounded {
    ($ty:ty,$role:ident) => {
        impl Accessible for $ty {
            fn accessible_context(&self) -> AccessibleJComponent {
                let mut ctx = self.component.context(Role::$role, None);
                ctx.orientation(self.orientation);
                ctx.set(State::Busy, self.model.state().adjusting);
                ctx
            }
        }
        impl AccessibleValue for $ty {
            fn value_range(&self) -> Range {
                let mut r = self.model.state();
                r.max -= r.extent;
                r.extent = 0;
                r
            }
            fn set_current_value(&mut self, value: i32) {
                self.set_value(value)
            }
        }
    };
}
bounded!(JScrollBar, ScrollBar);
bounded!(JProgressBar, ProgressBar);
bounded!(JSlider, Slider);
impl AccessibleAction for JSlider {
    fn actions(&self) -> &'static [&'static str] {
        &["increment", "decrement"]
    }
    fn do_action(&mut self, index: usize, _: i64) -> bool {
        let delta = match index {
            0 => 1,
            1 => -1,
            _ => return false,
        };
        self.set_value(self.value().wrapping_add(delta));
        true
    }
}
impl<T> Accessible for JList<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::List, None);
        ctx.set(
            State::MultiSelectable,
            self.selection.mode() != crate::SelectionMode::Single,
        );
        ctx
    }
}
impl<T> JList<T> {
    pub fn accessible_item(
        &self,
        index: usize,
        render: impl FnOnce(&T) -> String,
    ) -> Option<AccessibleJComponent> {
        let item = self.model.items().get(index)?;
        let mut ctx = AccessibleJComponent {
            role: Role::ListItem,
            name: Some(render(item)),
            ..Default::default()
        };
        ctx.set(State::Selectable, true);
        ctx.set(State::Selected, self.selection.selected().contains(&index));
        ctx.set(State::Enabled, !self.component.disabled);
        Some(ctx)
    }
}
impl<T: PartialEq> Accessible for JComboBox<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::ComboBox, None);
        ctx.set(State::Editable, self.editable);
        ctx.set(State::Expanded, self.is_popup_visible());
        ctx.set(State::Collapsed, !self.is_popup_visible());
        ctx
    }
}

use crate::text::components::{JPasswordField, JTextArea, JTextComponent, JTextField};
impl JTextComponent {
    fn text_context(&self, role: Role, lines: State) -> AccessibleJComponent {
        let mut ctx = self.component.context(role, None);
        ctx.set(State::Editable, self.editable);
        ctx.set(State::Enabled, self.enabled && !self.component.disabled);
        ctx.set(lines, true);
        ctx
    }
}
impl Accessible for JTextField {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.text.text_context(Role::Text, State::SingleLine)
    }
}
impl Accessible for JTextArea {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.text.text_context(Role::Text, State::MultiLine)
    }
}
impl Accessible for JPasswordField {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.field
            .text
            .text_context(Role::PasswordText, State::SingleLine)
    }
}
mod text;
pub use text::{
    AccessibleEditableText, AccessibleHyperlink, AccessibleHypertext, AccessibleTextSequence,
    TextPart, indexed_text,
};
pub trait AccessibleText {
    fn attribute_run(&self, _index: usize) -> std::ops::Range<usize> {
        0..self.character_count()
    }
    fn text_sequence(
        &self,
        part: TextPart,
        index: usize,
        direction: i32,
    ) -> Option<AccessibleTextSequence> {
        text::sequence(self, part, index, direction)
    }
    fn character_count(&self) -> usize;
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>>;
    fn selection(&self) -> std::ops::Range<usize>;
}
impl AccessibleText for JTextComponent {
    fn character_count(&self) -> usize {
        self.text().len()
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        Some(self.text().get(text::nonempty(r)?)?.to_vec())
    }
    fn selection(&self) -> std::ops::Range<usize> {
        self.selection_start()..self.selection_end()
    }
}
impl AccessibleText for JPasswordField {
    fn text_sequence(
        &self,
        part: TextPart,
        index: usize,
        direction: i32,
    ) -> Option<AccessibleTextSequence> {
        if part == TextPart::Character {
            return text::sequence(self, part, index, direction);
        }
        let n = self.character_count();
        if direction != 0 || index >= n {
            return None;
        }
        Some(AccessibleTextSequence {
            start_index: 0,
            end_index: n - 1,
            text: vec![self.echo_char; n],
        })
    }
    fn character_count(&self) -> usize {
        self.field.text.character_count()
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        let units = self.field.text.text().get(text::nonempty(r)?)?;
        Some(vec![self.echo_char; units.len()])
    }
    fn selection(&self) -> std::ops::Range<usize> {
        self.field.text.selection()
    }
}
impl<T: PartialEq> AccessibleAction for JComboBox<T> {
    fn actions(&self) -> &'static [&'static str] {
        &["togglePopup"]
    }
    fn do_action(&mut self, index: usize, _: i64) -> bool {
        if index != 0 {
            return false;
        }
        self.set_popup_visible(!self.is_popup_visible());
        true
    }
}
pub trait AccessibleSelection {
    fn selected_children(&self) -> Vec<usize>;
    fn select_child(&mut self, index: usize, selected: bool);
    fn clear_selection(&mut self);
    fn select_all(&mut self);
}
impl<T> AccessibleSelection for JList<T> {
    fn selected_children(&self) -> Vec<usize> {
        self.selected_indices()
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        if index >= self.model.items().len() {
            return;
        }
        if selected {
            self.selection.add_interval(index, index)
        } else {
            self.selection.remove_interval(index, index)
        }
    }
    fn clear_selection(&mut self) {
        self.selection.clear()
    }
    fn select_all(&mut self) {
        let n = self.model.items().len();
        if n > 0 {
            self.selection.set_interval(0, n - 1)
        }
    }
}

use crate::{Node, choice::JTabbedPane, table_view::JTable, tree_view::JTree};
impl<T: Ord> Accessible for JTable<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::Table, None);
        ctx.set(
            State::MultiSelectable,
            self.rows.mode() != crate::SelectionMode::Single,
        );
        ctx.set(
            State::Busy,
            self.rows.adjusting() || self.columns.selection.adjusting(),
        );
        ctx
    }
}
impl<T: Ord> JTable<T> {
    pub fn accessible_index(&self, row: usize, col: usize) -> Option<usize> {
        if row >= self.row_count() || col >= self.column_count() {
            return None;
        }
        row.checked_mul(self.column_count())?.checked_add(col)
    }
    pub fn accessible_coordinates(&self, index: usize) -> Option<(usize, usize)> {
        let count = self.column_count();
        let row = index.checked_div(count)?;
        (row < self.row_count()).then_some((row, index % count))
    }
    pub fn accessible_cell(
        &self,
        row: usize,
        col: usize,
        render: impl FnOnce(Option<&T>) -> String,
    ) -> Option<AccessibleJComponent> {
        self.accessible_index(row, col)?;
        let mut ctx = AccessibleJComponent {
            role: Role::TableCell,
            name: Some(render(self.value_at(row, col))),
            description: self.columns.columns[col].header_value.clone(),
            ..Default::default()
        };
        ctx.set(State::Selected, self.is_cell_selected(row, col));
        ctx.set(
            State::Selectable,
            self.row_selection_allowed || self.columns.selection_allowed,
        );
        ctx.set(State::Enabled, !self.component.disabled);
        Some(ctx)
    }
}
impl<T: Ord> AccessibleSelection for JTable<T> {
    fn selected_children(&self) -> Vec<usize> {
        let mut result = vec![];
        if !self.row_selection_allowed && !self.columns.selection_allowed {
            return result;
        }
        for row in 0..self.row_count() {
            if self.row_selection_allowed && !self.rows.selected().contains(&row) {
                continue;
            }
            if self.columns.selection_allowed {
                result.extend(
                    self.columns
                        .selection
                        .selected()
                        .iter()
                        .filter_map(|&col| self.accessible_index(row, col)),
                )
            } else {
                result.extend(
                    (0..self.column_count()).filter_map(|col| self.accessible_index(row, col)),
                )
            }
        }
        result
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        if let Some((r, c)) = self.accessible_coordinates(index)
            && selected != self.is_cell_selected(r, c)
        {
            self.change_selection(r, c, true, false)
        }
    }
    fn clear_selection(&mut self) {
        JTable::clear_selection(self)
    }
    fn select_all(&mut self) {
        JTable::select_all(self)
    }
}
impl<T> Accessible for JTree<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::Tree, None);
        ctx.set(State::Editable, self.editable);
        ctx
    }
}
impl<T> JTree<T> {
    pub fn accessible_child(&self, parent: Option<&Node<T>>, index: usize) -> Option<Node<T>> {
        match parent {
            Some(p) => p.child(index),
            None if self.root_visible => (index == 0).then(|| self.model.root.clone()),
            None => self.model.root.child(index),
        }
    }
    pub fn accessible_node(
        &self,
        node: &Node<T>,
        render: impl FnOnce(&T) -> String,
    ) -> AccessibleJComponent {
        let mut ctx = AccessibleJComponent {
            role: Role::TreeItem,
            name: Some(render(&node.user_object())),
            ..Default::default()
        };
        ctx.set(State::Enabled, !self.component.disabled);
        ctx.set(State::Selectable, true);
        ctx.set(State::Selected, self.selection.is_selected(node));
        if !self.model.is_leaf(node) {
            ctx.set(State::Expanded, self.is_expanded(node));
            ctx.set(State::Collapsed, !self.is_expanded(node));
        }
        ctx
    }
    pub fn toggle_accessible_node(&mut self, node: &Node<T>) -> bool {
        if self.is_expanded(node) {
            self.collapse(node)
        } else {
            self.expand(node)
        }
    }
}

impl<T> Accessible for JTabbedPane<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let title = self
            .tabs()
            .get(self.model.selected_index() as usize)
            .map(|page| page.title.as_str());
        self.component.context(Role::PageTabList, title)
    }
}
impl<T> JTabbedPane<T> {
    pub fn set_accessible_tab_value(&mut self, index: usize, value: i32) -> bool {
        if index >= self.tabs().len() {
            return false;
        }
        crate::choice::tabs::set_accessible_value(
            index as i32,
            self.model.selected_index(),
            value,
            |next| {
                self.set_selected_index(next);
                Ok::<_, std::convert::Infallible>(())
            },
        )
        .unwrap()
    }
    pub fn accessible_tab(&self, index: usize) -> Option<AccessibleJComponent> {
        let page = self.tabs().get(index)?;
        let mut ctx = AccessibleJComponent {
            role: Role::PageTab,
            name: Some(page.title.clone()),
            description: page.tip.clone(),
            icon: if page.enabled {
                page.icon
            } else {
                page.disabled_icon.or(page.icon)
            },
            ..Default::default()
        };
        ctx.set(State::Enabled, page.enabled && !self.component.disabled);
        ctx.set(State::Selectable, true);
        ctx.set(
            State::Selected,
            self.model.selected_index() as usize == index,
        );
        Some(ctx)
    }
}
impl<T> AccessibleSelection for JTabbedPane<T> {
    fn selected_children(&self) -> Vec<usize> {
        usize::try_from(self.model.selected_index())
            .ok()
            .into_iter()
            .collect()
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        if selected && index < self.tabs().len() {
            self.set_selected_index(index as i32);
        }
    }
    // A page list has one selected page. AccessibleJTabbedPane ignores requests
    // to remove its selection or select every page.
    fn clear_selection(&mut self) {}
    fn select_all(&mut self) {}
}
impl Accessible for JPanel {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::Panel, None)
    }
}
impl Accessible for JToolTip {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::ToolTip, None);
        if ctx.description.is_none() {
            ctx.description = self.tip_text.clone()
        }
        ctx
    }
}
impl Accessible for JToolBar {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::ToolBar, None)
    }
}
impl Accessible for JSeparator {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::Separator, None);
        ctx.orientation(self.orientation);
        ctx
    }
}

impl<T: PartialEq> AccessibleSelection for JComboBox<T> {
    fn selected_children(&self) -> Vec<usize> {
        self.selected_index().into_iter().collect()
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        if index >= self.item_count() {
            return;
        }
        if selected {
            self.clear_selection();
            self.set_selected_index(Some(index));
        } else if self.selected_index() == Some(index) {
            self.clear_selection()
        }
    }
    fn clear_selection(&mut self) {
        self.set_selected_index(None);
    }
    fn select_all(&mut self) {}
}

/// The tree itself exposes selection of the root. The accessible node at
/// each level separately exposes selection of its immediate children.
impl<T> AccessibleSelection for JTree<T> {
    fn selected_children(&self) -> Vec<usize> {
        if self.selection.is_selected(&self.model.root) {
            vec![0]
        } else {
            vec![]
        }
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        if index != 0 {
            return;
        }
        let root = [self.model.root.clone()];
        if selected {
            self.add_selection_path(&root)
        } else {
            self.remove_selection_path(&root)
        }
    }
    fn clear_selection(&mut self) {
        self.select_child(0, false)
    }
    fn select_all(&mut self) {
        self.select_child(0, true)
    }
}
pub struct AccessibleTreeSelection<'a, T> {
    tree: &'a mut JTree<T>,
    parent: Node<T>,
}
impl<T> JTree<T> {
    pub fn accessible_selection_for(&mut self, parent: &Node<T>) -> AccessibleTreeSelection<'_, T> {
        AccessibleTreeSelection {
            tree: self,
            parent: parent.clone(),
        }
    }
}
impl<T> AccessibleSelection for AccessibleTreeSelection<'_, T> {
    fn selected_children(&self) -> Vec<usize> {
        self.parent
            .children()
            .iter()
            .enumerate()
            .filter_map(|(i, n)| self.tree.selection.is_selected(n).then_some(i))
            .collect()
    }
    fn select_child(&mut self, index: usize, selected: bool) {
        let Some(child) = self.parent.child(index) else {
            return;
        };
        if selected {
            self.tree.add_selection_path(&[child])
        } else {
            self.tree.remove_selection_path(&[child])
        }
    }
    fn clear_selection(&mut self) {
        for i in 0..self.parent.child_count() {
            self.select_child(i, false)
        }
    }
    fn select_all(&mut self) {
        for i in 0..self.parent.child_count() {
            self.select_child(i, true)
        }
    }
}

mod components;

/// Take the group snapshot only on the first MEMBER_OF lookup. An application
/// may return an enumeration shorter than the reported number of buttons.
pub fn group_members<H, V: Copy, E>(
    host: &mut H,
    count: usize,
    more: impl Fn(&mut H) -> Result<bool, E>,
    next: impl Fn(&mut H) -> Result<Option<V>, E>,
) -> Result<Vec<Option<V>>, E> {
    let mut members = vec![None; count];
    for member in &mut members {
        if more(host)? {
            *member = next(host)?;
        }
    }
    Ok(members)
}
