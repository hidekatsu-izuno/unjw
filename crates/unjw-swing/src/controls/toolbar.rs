//! Tool bar properties and child configuration. Toolbar separators rotate
//! with the bar while ordinary JSeparator children keep their own direction.
use super::{AbstractButton, Alignment, JButton, JToolBar, Orientation};
use crate::{
    ButtonEvent,
    action::{AbstractAction, LARGE_ICON_KEY, SMALL_ICON},
    bindings::ButtonActionBinding,
    border::Insets,
    panes::Dimension,
};
use std::{cell::RefCell, rc::Rc};

pub const ROLLOVER: &str = "JToolBar.isRollover";
pub fn separator_orientation(bar: Orientation) -> Orientation {
    match bar {
        Orientation::Horizontal => Orientation::Vertical,
        Orientation::Vertical => Orientation::Horizontal,
    }
}
pub fn rotated_size(size: Dimension) -> Dimension {
    Dimension::new(size.height, size.width)
}
pub fn layout_axis(bar: Orientation) -> i32 {
    match bar {
        Orientation::Horizontal => 2,
        Orientation::Vertical => 3,
    }
}

/// The action can compute icons lazily. Only query the large icon if the
/// small icon did not supply a value.
pub fn action_has_icon<E>(mut has: impl FnMut(&'static str) -> Result<bool, E>) -> Result<bool, E> {
    Ok(has(SMALL_ICON)? || has(LARGE_ICON_KEY)?)
}
pub struct ActionButton {
    pub button: Rc<RefCell<AbstractButton>>,
    pub default_capable: bool,
    // Keep the registration alive until the button is detached.
    _binding: ButtonActionBinding,
}
impl JToolBar {
    pub fn new(name: Option<String>, orientation: Orientation) -> Self {
        let mut result = Self {
            orientation,
            ..Self::default()
        };
        result.component.name = name;
        result
    }
    fn refresh_bar(&self) {
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn set_floatable(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.floatable, value);
        if old != value {
            self.component.changed("floatable", Some(old), Some(value));
            self.refresh_bar();
        }
    }
    pub fn set_border_painted(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.border_painted, value);
        if old != value {
            self.component
                .changed("borderPainted", Some(old), Some(value));
            self.refresh_bar();
        }
    }
    pub fn set_margin(&mut self, margin: Option<Insets>) {
        let old = self.explicit_margin.then_some(self.margin);
        self.explicit_margin = margin.is_some();
        self.margin = margin.unwrap_or_default();
        if old.is_none() || old != margin {
            self.component.changed("margin", old, margin);
        }
        self.refresh_bar();
    }
    pub fn set_rollover(&mut self, value: bool) {
        self.rollover = value;
        self.component
            .put_client_property(ROLLOVER.into(), Some(value));
    }
    pub fn is_rollover(&self) -> bool {
        self.component
            .client_property::<bool>(ROLLOVER)
            .copied()
            .unwrap_or(false)
    }
    pub fn set_orientation(&mut self, orientation: Orientation) {
        let old = std::mem::replace(&mut self.orientation, orientation);
        if old == orientation {
            return;
        }
        for (axis, size) in self.separators.values_mut() {
            *axis = separator_orientation(orientation);
            *size = size.map(rotated_size);
        }
        self.component
            .changed("orientation", Some(old), Some(orientation));
        self.refresh_bar();
    }
    pub fn add_button(&mut self, id: usize, button: &mut JButton) {
        self.remove(id);
        self.component.children.push(id);
        button.default_capable = false;
    }
    pub fn create_action_component(action: Option<&AbstractAction<usize>>) -> JButton {
        let mut b = JButton::new(None);
        b.button.hide_action_text = action.is_some_and(|a| {
            action_has_icon::<std::convert::Infallible>(|key| Ok(a.value(key).is_some())).unwrap()
        });
        b.button
            .label
            .set_horizontal_text_position(Alignment::Center);
        b.button.label.set_vertical_text_position(Alignment::Bottom);
        b
    }
    pub fn add_action(
        &mut self,
        id: usize,
        action: &Rc<RefCell<AbstractAction<usize>>>,
        perform: impl Fn(&ButtonEvent) + 'static,
    ) -> &ActionButton {
        let mut b = Self::create_action_component(Some(&action.borrow()));
        self.add_button(id, &mut b);
        let button = Rc::new(RefCell::new(b.button));
        let binding = ButtonActionBinding::install(&button, action, perform);
        self.action_buttons.entry(id).or_insert(ActionButton {
            button,
            default_capable: b.default_capable,
            _binding: binding,
        })
    }
}

/// Component snapshots are taken before callbacks. A listener may remove
/// children while separators are being rotated.
pub trait Children {
    type Child: Copy;
    type Error;
    fn children(&mut self) -> Result<Vec<Self::Child>, Self::Error>;
    fn same(&self, a: Self::Child, b: Self::Child) -> Result<bool, Self::Error>;
    fn is_separator(&mut self, c: Self::Child) -> Result<bool, Self::Error>;
    fn orient(&mut self, c: Self::Child, direction: Orientation) -> Result<(), Self::Error>;
    fn size(&mut self, c: Self::Child) -> Result<Option<Dimension>, Self::Error>;
    fn resize(&mut self, c: Self::Child, size: Dimension) -> Result<(), Self::Error>;
    fn index(&mut self, wanted: Self::Child) -> Result<i32, Self::Error> {
        for (index, child) in self.children()?.into_iter().enumerate() {
            if self.same(child, wanted)? {
                return Ok(index as i32);
            }
        }
        Ok(-1)
    }
    fn child(&mut self, index: i32) -> Result<Option<Self::Child>, Self::Error> {
        Ok(self.children()?.get(index as usize).copied())
    }
    fn rotate(&mut self, bar: Orientation) -> Result<(), Self::Error> {
        for child in self.children()? {
            if self.is_separator(child)? {
                self.orient(child, separator_orientation(bar))?;
                if let Some(size) = self.size(child)?
                    && size.width != size.height
                {
                    self.resize(child, rotated_size(size))?;
                }
            }
        }
        Ok(())
    }
}
