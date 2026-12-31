use super::*;
use crate::{
    colorchooser::{ColorSelectionModel, JColorChooser},
    desktop::{JDesktopPane, JInternalFrame, JRootPane},
    filechooser::JFileChooser,
    menu::{
        JCheckBoxMenuItem, JMenu, JMenuBar, JMenuItem, JPopupMenu, JRadioButtonMenuItem,
        MenuItemKind,
    },
    panes::{JScrollPane, JSplitPane, JViewport},
    spinner::{JSpinner, SpinnerModel, SpinnerNumberModel},
    text::{
        BadLocation,
        editor::{JEditorPane, JTextPane},
        formatter::JFormattedTextField,
    },
    windows::{JOptionPane, MessageType},
};
impl Accessible for JEditorPane {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.text.text_context(Role::Text, State::MultiLine);
        ctx.description = self
            .text
            .component
            .client_property::<String>("AccessibleDescription")
            .cloned()
            .or_else(|| Some(self.content_type().into()));
        ctx
    }
}
impl Accessible for JTextPane {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::Text, None);
        ctx.set(State::MultiLine, true);
        ctx.set(State::Editable, self.editable);
        ctx.description = self
            .component
            .client_property::<String>("AccessibleDescription")
            .cloned()
            .or_else(|| Some("text/plain".into()));
        ctx
    }
}
impl<T> Accessible for JFormattedTextField<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.field.accessible_context()
    }
}
impl<T> AccessibleText for JFormattedTextField<T> {
    fn character_count(&self) -> usize {
        self.field.character_count()
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        self.field.text_range(r)
    }
    fn selection(&self) -> std::ops::Range<usize> {
        self.field.selection()
    }
}
impl<M: SpinnerModel> Accessible for JSpinner<M> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::SpinBox, None);
        ctx.children = self.editor.into_iter().collect();
        ctx
    }
}
impl<M: SpinnerModel> AccessibleText for JSpinner<M> {
    fn character_count(&self) -> usize {
        self.text_editor
            .as_ref()
            .map_or(0, AccessibleText::character_count)
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        self.text_editor.as_ref()?.text_range(r)
    }
    fn selection(&self) -> std::ops::Range<usize> {
        self.text_editor
            .as_ref()
            .map_or(0..0, AccessibleText::selection)
    }
}
impl<M: SpinnerModel> AccessibleEditableText for JSpinner<M> {
    fn select_text(&mut self, start: i32, end: i32) {
        if let Some(e) = &mut self.text_editor {
            e.select_text(start, end)
        }
    }
    fn insert_text_at_index(&mut self, index: usize, text: &[u16]) -> Result<bool, BadLocation> {
        self.text_editor
            .as_mut()
            .map_or(Ok(false), |e| e.insert_text_at_index(index, text))
    }
    fn replace_text(&mut self, start: i32, end: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.text_editor
            .as_mut()
            .map_or(Ok(false), |e| e.replace_text(start, end, text))
    }
    fn delete_text(&mut self, a: usize, b: usize) -> Result<bool, BadLocation> {
        self.text_editor
            .as_mut()
            .map_or(Ok(false), |e| e.delete_text(a, b))
    }
    fn cut_text(&mut self, start: i32, end: i32) -> Result<Option<Vec<u16>>, BadLocation> {
        self.text_editor
            .as_mut()
            .map_or(Ok(None), |e| e.cut_text(start, end))
    }
    fn paste_text(&mut self, index: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.text_editor
            .as_mut()
            .map_or(Ok(false), |e| e.paste_text(index, text))
    }
}
impl<M: SpinnerModel> AccessibleAction for JSpinner<M> {
    fn actions(&self) -> &'static [&'static str] {
        &["increment", "decrement"]
    }
    fn do_action(&mut self, index: usize, _: i64) -> bool {
        index < 2 && self.step(index == 0) == Ok(true)
    }
}
impl AccessibleValue for JSpinner<SpinnerNumberModel<i32>> {
    fn value_range(&self) -> Range {
        Range {
            min: self.model().minimum().unwrap_or(i32::MIN),
            max: self.model().maximum().unwrap_or(i32::MAX),
            value: *self.value(),
            extent: 0,
            adjusting: false,
        }
    }
    fn set_current_value(&mut self, value: i32) {
        let _ = self.set_value(value);
    }
}
impl<F> Accessible for JFileChooser<F> {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::FileChooser, None)
    }
}
impl<M: ColorSelectionModel> Accessible for JColorChooser<M> {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::ColorChooser, None)
    }
}
impl<T> Accessible for JOptionPane<T> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let role = match self.message_type {
            MessageType::Error | MessageType::Information | MessageType::Warning => Role::Alert,
            _ => Role::OptionPane,
        };
        self.component.context(role, None)
    }
}
impl<C> Accessible for JRootPane<C> {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::RootPane, None)
    }
}
impl Accessible for JDesktopPane {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::DesktopPane, None)
    }
}
impl Accessible for JInternalFrame {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component
            .context(Role::InternalFrame, Some(&self.title))
    }
}
impl Accessible for JViewport {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::Viewport, None)
    }
}
impl Accessible for JScrollPane {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::ScrollPane, None)
    }
}
impl<C> Accessible for JSplitPane<C> {
    fn accessible_context(&self) -> AccessibleJComponent {
        let mut ctx = self.component.context(Role::SplitPane, None);
        ctx.set(
            if self.orientation == Orientation::Horizontal {
                State::Horizontal
            } else {
                State::Vertical
            },
            true,
        );
        ctx
    }
}
impl Accessible for JMenuBar {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component.context(Role::MenuBar, None)
    }
}
impl Accessible for JPopupMenu {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.component
            .context(Role::PopupMenu, self.label.as_deref())
    }
}
impl Accessible for JMenu {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.item.button.button_context(Role::Menu)
    }
}
impl Accessible for JMenuItem {
    fn accessible_context(&self) -> AccessibleJComponent {
        let role = match self.kind {
            MenuItemKind::Plain => Role::MenuItem,
            MenuItemKind::Check => Role::CheckBox,
            MenuItemKind::Radio => Role::RadioButton,
        };
        let mut ctx = self.button.button_context(role);
        if ctx.key_binding.is_none() {
            ctx.key_binding = self.accelerator.clone()
        }
        ctx
    }
}
impl Accessible for JCheckBoxMenuItem {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.0.accessible_context()
    }
}
impl Accessible for JRadioButtonMenuItem {
    fn accessible_context(&self) -> AccessibleJComponent {
        self.0.accessible_context()
    }
}
impl AccessibleAction for JMenuItem {
    fn actions(&self) -> &'static [&'static str] {
        &["click"]
    }
    fn do_action(&mut self, index: usize, when: i64) -> bool {
        if index != 0 {
            return false;
        }
        self.button.do_click(when, 0);
        true
    }
}
