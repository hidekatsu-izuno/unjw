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
            self.contents_changed()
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
        assert_eq!(m.log, [-3, 7, 0]);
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
