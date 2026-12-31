//! Selection protocol for a JComboBox backed by an application model.
//! Model callbacks may synchronously deliver events or replace the model.
pub trait ComboRuntime {
    type Item: Copy;
    type Error;
    fn model_size(&mut self) -> Result<i32, Self::Error>;
    fn at(&mut self, index: i32) -> Result<Option<Self::Item>, Self::Error>;
    fn equals(&mut self, lhs: Self::Item, rhs: Option<Self::Item>) -> Result<bool, Self::Error>;
    fn same(
        &mut self,
        lhs: Option<Self::Item>,
        rhs: Option<Self::Item>,
    ) -> Result<bool, Self::Error>;
    fn editable(&mut self) -> Result<bool, Self::Error>;
    fn editor_item(&mut self, value: Self::Item) -> Result<(), Self::Error>;
    fn configure_editor(&mut self, item: Option<Self::Item>) -> Result<(), Self::Error> {
        if let Some(value) = item {
            self.editor_item(value)?;
        }
        Ok(())
    }
    fn selection(&mut self) -> Result<Option<Self::Item>, Self::Error>;
    fn select(&mut self, value: Option<Self::Item>) -> Result<(), Self::Error>;
    fn reminder(&mut self) -> Result<Option<Self::Item>, Self::Error>;
    fn remember(&mut self, value: Option<Self::Item>) -> Result<(), Self::Error>;
    fn selecting(&mut self) -> Result<bool, Self::Error>;
    fn mark_selecting(&mut self, active: bool) -> Result<(), Self::Error>;
    fn changed(&mut self) -> Result<(), Self::Error>;
    fn item_event(&mut self, item: Self::Item, selected: bool) -> Result<(), Self::Error>;
    fn action(&mut self) -> Result<(), Self::Error>;
    fn selected_index(&mut self) -> Result<i32, Self::Error> {
        let selected = self.selection()?;
        for i in 0..self.model_size()? {
            if let Some(item) = self.at(i)?
                && self.equals(item, selected)?
            {
                return Ok(i);
            }
        }
        Ok(-1)
    }
    fn set_selected_item(&mut self, requested: Option<Self::Item>) -> Result<(), Self::Error> {
        if let Some(old) = self.reminder()?
            && self.equals(old, requested)?
        {
            return self.action();
        }
        let mut chosen = requested;
        if let Some(value) = requested
            && !self.editable()?
        {
            let mut i = 0;
            loop {
                if i >= self.model_size()? {
                    return Ok(());
                }
                let item = self.at(i)?;
                if self.equals(value, item)? {
                    chosen = item;
                    break;
                }
                i += 1;
            }
            self.editor_item(value)?;
        }
        self.mark_selecting(true)?;
        let result = self.select(chosen);
        self.mark_selecting(false)?;
        result?;
        self.interval_added()?;
        self.action()
    }
    fn interval_added(&mut self) -> Result<(), Self::Error> {
        let old = self.reminder()?;
        let new = self.selection()?;
        if !self.same(old, new)? {
            self.changed()?
        }
        Ok(())
    }
    // The Basic UI observes model changes before the box fires its own events.
    fn model_changed(&mut self, added: bool) -> Result<(), Self::Error> {
        if self.editable()? {
            let selected = self.selection()?;
            self.configure_editor(selected)?;
        }
        if added {
            self.interval_added()
        } else {
            self.contents_changed()
        }
    }
    fn contents_changed(&mut self) -> Result<(), Self::Error> {
        let old = self.reminder()?;
        let new = self.selection()?;
        if let Some(item) = old
            && self.equals(item, new)?
        {
            return Ok(());
        }
        self.changed()?;
        if !self.selecting()? {
            self.action()?
        }
        Ok(())
    }
    fn selected_item_changed(&mut self) -> Result<(), Self::Error> {
        if let Some(old) = self.reminder()? {
            self.item_event(old, false)?
        }
        let new = self.selection()?;
        self.remember(new)?;
        if let Some(item) = self.reminder()? {
            self.item_event(item, true)?
        }
        Ok(())
    }
}
/// Search once, starting just after the current selection. Query lazily since
/// application model access and formatting can have side effects.
pub fn key_index<E>(
    size: usize,
    selected: Option<usize>,
    key: char,
    mut initial: impl FnMut(usize) -> Result<Option<char>, E>,
) -> Result<Option<usize>, E> {
    let start = selected.map_or(0, |i| i + 1).min(size);
    let lower = key.to_lowercase().next();
    for index in (start..size).chain(0..start) {
        if let Some(c) = initial(index)?
            && c.to_lowercase().next() == lower
        {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::ComboRuntime;
    #[derive(Default)]
    struct Model {
        selected: Option<i32>,
        remembered: Option<i32>,
        selecting: bool,
        editable: bool,
        log: Vec<i32>,
    }
    impl ComboRuntime for Model {
        type Item = i32;
        type Error = ();
        fn model_size(&mut self) -> Result<i32, ()> {
            Ok(3)
        }
        fn at(&mut self, i: i32) -> Result<Option<i32>, ()> {
            Ok(Some(i + 1))
        }
        fn equals(&mut self, a: i32, b: Option<i32>) -> Result<bool, ()> {
            Ok(b.is_some_and(|b| a.abs() == b.abs()))
        }
        fn same(&mut self, a: Option<i32>, b: Option<i32>) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn editable(&mut self) -> Result<bool, ()> {
            Ok(self.editable)
        }
        fn editor_item(&mut self, item: i32) -> Result<(), ()> {
            self.log.push(item * 10);
            Ok(())
        }
        fn selection(&mut self) -> Result<Option<i32>, ()> {
            Ok(self.selected)
        }
        fn select(&mut self, item: Option<i32>) -> Result<(), ()> {
            self.selected = item;
            self.model_changed(false)
        }
        fn reminder(&mut self) -> Result<Option<i32>, ()> {
            Ok(self.remembered)
        }
        fn remember(&mut self, item: Option<i32>) -> Result<(), ()> {
            self.remembered = item;
            Ok(())
        }
        fn selecting(&mut self) -> Result<bool, ()> {
            Ok(self.selecting)
        }
        fn mark_selecting(&mut self, b: bool) -> Result<(), ()> {
            self.selecting = b;
            Ok(())
        }
        fn changed(&mut self) -> Result<(), ()> {
            self.selected_item_changed()
        }
        fn item_event(&mut self, item: i32, b: bool) -> Result<(), ()> {
            self.log.push(if b { item } else { -item });
            Ok(())
        }
        fn action(&mut self) -> Result<(), ()> {
            self.log.push(0);
            Ok(())
        }
    }
    #[test]
    fn selection_canonicalizes_and_suppresses_nested_notifications() {
        let mut m = Model::default();
        for item in [-2, 2, 8, 3] {
            m.set_selected_item(Some(item)).unwrap()
        }
        assert_eq!(m.log, [-20, 2, 0, 0, 30, -2, 3, 0]);
        assert_eq!(m.selected_index(), Ok(2));
        m.log.clear();
        m.editable = true;
        m.set_selected_item(Some(7)).unwrap();
        assert_eq!(m.log, [70, -3, 7, 0]);
        assert_eq!(m.selected_index(), Ok(-1));
    }
    #[test]
    fn model_and_interval_events_have_separate_action_rules() {
        let mut m = Model::default();
        m.selected = Some(2);
        m.interval_added().unwrap();
        m.select(Some(1)).unwrap();
        m.select(None).unwrap();
        assert_eq!(m.log, [2, -2, 1, 0, -1, 0]);
    }
}

/// The accessible selection represents one item, even when the editor
/// contains a value which does not occur in the model.
#[derive(Clone, Copy)]
#[repr(i32)]
pub enum AccessibleRequest {
    Count,
    IsSelected,
    Add,
    Remove,
    Clear,
    SelectAll,
    Toggle,
}

impl AccessibleRequest {
    pub const METHODS: [(&str, Self); 7] = [
        ("getAccessibleSelectionCount", Self::Count),
        ("isAccessibleChildSelected", Self::IsSelected),
        ("addAccessibleSelection", Self::Add),
        ("removeAccessibleSelection", Self::Remove),
        ("clearAccessibleSelection", Self::Clear),
        ("selectAllAccessibleSelection", Self::SelectAll),
        ("doAccessibleAction", Self::Toggle),
    ];
}

pub trait AccessibleCombo {
    type Error;
    fn has_value(&mut self) -> Result<bool, Self::Error>;
    fn index(&mut self) -> Result<i32, Self::Error>;
    fn set_index(&mut self, index: i32) -> Result<(), Self::Error>;
    fn popup_visible(&mut self) -> Result<bool, Self::Error>;
    fn set_visible(&mut self, visible: bool) -> Result<(), Self::Error>;

    fn request(&mut self, request: AccessibleRequest, i: i32) -> Result<bool, Self::Error> {
        use AccessibleRequest::*;
        match request {
            Count => return self.has_value(),
            IsSelected => return Ok(self.index()? == i),
            Add => {
                // Both changes fire callbacks, even for a repeated selection.
                self.set_index(-1)?;
                self.set_index(i)?;
            }
            Remove if self.index()? == i => self.set_index(-1)?,
            Clear => self.set_index(-1)?,
            Toggle if i == 0 => {
                let show = !self.popup_visible()?;
                self.set_visible(show)?;
                return Ok(true);
            }
            Remove | SelectAll | Toggle => {}
        }
        Ok(false)
    }
}

#[cfg(test)]
mod access_tests {
    use super::{AccessibleCombo, AccessibleRequest::*};

    #[derive(Default)]
    struct BoxState {
        changes: Vec<i32>,
        visible: bool,
    }
    impl AccessibleCombo for BoxState {
        type Error = ();
        fn has_value(&mut self) -> Result<bool, ()> {
            Ok(self.index()? != -1)
        }
        fn index(&mut self) -> Result<i32, ()> {
            Ok(self.changes.last().copied().unwrap_or(0))
        }
        fn set_index(&mut self, index: i32) -> Result<(), ()> {
            self.changes.push(index);
            Ok(())
        }
        fn popup_visible(&mut self) -> Result<bool, ()> {
            Ok(self.visible)
        }
        fn set_visible(&mut self, visible: bool) -> Result<(), ()> {
            self.visible = visible;
            Ok(())
        }
    }

    #[test]
    fn accessible_combo_clears_before_selection_and_toggles_only_action_zero() {
        let mut b = BoxState::default();
        b.request(Add, 0).unwrap();
        b.request(Remove, 1).unwrap();
        assert_eq!(b.changes, [-1, 0]);
        assert!(b.request(Count, 0).unwrap());
        b.request(Remove, 0).unwrap();
        b.request(SelectAll, 0).unwrap();
        assert!(!b.request(Count, 0).unwrap());
        assert!(!b.request(Toggle, -1).unwrap());
        assert!(b.request(Toggle, 0).unwrap());
        assert!(b.visible);
    }
}

/// Closing the popup can notify application listeners synchronously. Commit
/// the highlighted row only if it still represents the item seen on release.
pub trait PopupSelection {
    type Item: Copy;
    type Error;
    fn highlighted(&mut self) -> Result<i32, Self::Error>;
    fn highlighted_value(&mut self) -> Result<Self::Item, Self::Error>;
    fn hide(&mut self) -> Result<(), Self::Error>;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn matches(&mut self, index: i32, value: Self::Item) -> Result<bool, Self::Error>;
    fn current(&mut self) -> Result<i32, Self::Error>;
    fn configure_editor(&mut self, value: Self::Item) -> Result<(), Self::Error>;
    fn select(&mut self, index: i32) -> Result<(), Self::Error>;

    fn finish(&mut self, commit: bool) -> Result<(), Self::Error> {
        let index = self.highlighted()?;
        let value = self.highlighted_value()?;
        self.hide()?;
        if !commit || index >= self.count()? || (index >= 0 && !self.matches(index, value)?) {
            return Ok(());
        }
        if self.current()? == index {
            self.configure_editor(value)?;
        }
        self.select(index)
    }
}

#[cfg(test)]
mod popup_tests {
    use super::PopupSelection;

    struct Popup {
        value: i32,
        replacement: Option<i32>,
        events: Vec<&'static str>,
    }

    impl PopupSelection for Popup {
        type Item = i32;
        type Error = ();
        fn highlighted(&mut self) -> Result<i32, ()> {
            Ok(0)
        }
        fn highlighted_value(&mut self) -> Result<i32, ()> {
            Ok(self.value)
        }
        fn hide(&mut self) -> Result<(), ()> {
            self.events.push("hide");
            if let Some(item) = self.replacement {
                self.value = item;
            }
            Ok(())
        }
        fn count(&mut self) -> Result<i32, ()> {
            Ok(1)
        }
        fn matches(&mut self, _: i32, value: i32) -> Result<bool, ()> {
            Ok(self.value == value)
        }
        fn current(&mut self) -> Result<i32, ()> {
            Ok(0)
        }
        fn configure_editor(&mut self, _: i32) -> Result<(), ()> {
            self.events.push("edit");
            Ok(())
        }
        fn select(&mut self, _: i32) -> Result<(), ()> {
            self.events.push("select");
            Ok(())
        }
    }
    #[test]
    fn popup_checks_row_again_after_hiding() {
        let mut popup = Popup {
            value: 1,
            replacement: Some(2),
            events: vec![],
        };
        popup.finish(true).unwrap();
        assert_eq!(popup.events, ["hide"]);
        popup.finish(true).unwrap();
        assert_eq!(popup.events, ["hide", "hide", "edit", "select"]);
        popup.finish(false).unwrap();
        assert_eq!(popup.events.last(), Some(&"hide"));
    }
}
