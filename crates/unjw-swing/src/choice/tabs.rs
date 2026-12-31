//! Model and container operations for the tabbed pane. The application can
//! replace pages, change selection or run listeners during any callback.
//! Keep the authoritative page list on the pane across those calls.
pub mod layout;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    Unchanged,
    Notify,
    Move(i32),
}

pub fn after_insert(index: i32, size: i32, selected: i32) -> Selection {
    if size == 1 {
        Selection::Move(0)
    } else if selected >= index {
        Selection::Move(selected + 1)
    } else {
        Selection::Unchanged
    }
}

pub fn after_remove(index: i32, size: i32, selected: i32) -> Selection {
    if selected > index || selected >= size {
        Selection::Move(selected - 1)
    } else if selected == index {
        Selection::Notify
    } else {
        Selection::Unchanged
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Field {
    Title,
    Icon,
    Component,
    ToolTipText,
    DisabledIcon,
    Background,
    Foreground,
    TabComponent,
}

impl Field {
    pub const ALL: [Self; 8] = [
        Self::Title,
        Self::Icon,
        Self::Component,
        Self::ToolTipText,
        Self::DisabledIcon,
        Self::Background,
        Self::Foreground,
        Self::TabComponent,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Icon => "Icon",
            Self::Component => "Component",
            Self::ToolTipText => "ToolTipText",
            Self::DisabledIcon => "DisabledIcon",
            Self::Background => "Background",
            Self::Foreground => "Foreground",
            Self::TabComponent => "TabComponent",
        }
    }
}

pub trait TabRuntime {
    type Object: Copy;
    type Error;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn get(&mut self, index: i32, field: Field) -> Result<Option<Self::Object>, Self::Error>;
    fn put(
        &mut self,
        index: i32,
        field: Field,
        value: Option<Self::Object>,
    ) -> Result<(), Self::Error>;
    fn same(
        &self,
        left: Option<Self::Object>,
        right: Option<Self::Object>,
    ) -> Result<bool, Self::Error>;
    fn equals(
        &mut self,
        left: Self::Object,
        right: Option<Self::Object>,
    ) -> Result<bool, Self::Error>;
    fn insert_page(&mut self, index: i32, page: Self::Object) -> Result<(), Self::Error>;
    fn remove_page(&mut self, index: i32) -> Result<(), Self::Error>;
    fn attach(&mut self, c: Self::Object) -> Result<(), Self::Error>;
    fn detach(&mut self, c: Self::Object) -> Result<bool, Self::Error>;
    fn selected(&mut self) -> Result<i32, Self::Error>;
    fn select(&mut self, index: i32) -> Result<(), Self::Error>;
    fn changed(&mut self) -> Result<(), Self::Error>;
    fn visible(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn remember(&mut self, value: Option<Self::Object>) -> Result<(), Self::Error>;
    fn show(&mut self, c: Self::Object, visible: bool) -> Result<(), Self::Error>;
    fn property(&mut self, key: &'static str, index: i32) -> Result<(), Self::Error>;
    fn refresh(&mut self) -> Result<(), Self::Error>;

    fn find(&mut self, field: Field, value: Option<Self::Object>) -> Result<i32, Self::Error> {
        let mut index = 0;
        while index < self.count()? {
            let current = self.get(index, field)?;
            let matches = match current {
                Some(c) if field != Field::TabComponent => self.equals(c, value)?,
                _ => self.same(current, value)?,
            };
            if matches {
                return Ok(index);
            }
            index += 1;
        }
        Ok(-1)
    }

    fn sync_visible(&mut self) -> Result<(), Self::Error> {
        let selected = self.selected()?;
        let old = self.visible()?;
        let new = if selected < 0 {
            None
        } else {
            self.get(selected, Field::Component)?
        };
        // A selected page without content keeps the previous page visible.
        if selected >= 0 && new.is_none() || self.same(old, new)? {
            return Ok(());
        }
        if let Some(old) = old {
            self.show(old, false)?;
        }
        if let Some(new) = new {
            self.show(new, true)?;
        }
        self.remember(new)
    }

    fn set_header(
        &mut self,
        index: i32,
        header: Option<Self::Object>,
    ) -> Result<bool, Self::Error> {
        if header.is_some() && self.find(Field::Component, header)? >= 0 {
            return Ok(false);
        }
        let old = self.get(index, Field::TabComponent)?;
        if self.same(old, header)? {
            return Ok(true);
        }
        if header.is_some() {
            let other = self.find(Field::TabComponent, header)?;
            if other >= 0 {
                self.put(other, Field::TabComponent, None)?;
                self.property("indexForTabComponent", other)?;
            }
        }
        self.put(index, Field::TabComponent, header)?;
        self.property("indexForTabComponent", index)?;
        Ok(true)
    }

    fn insert(
        &mut self,
        requested: i32,
        page: Self::Object,
        component: Option<Self::Object>,
    ) -> Result<(), Self::Error> {
        let mut index = requested;
        if component.is_some() {
            let previous = self.find(Field::Component, component)?;
            if previous >= 0 {
                self.remove(previous)?;
                if index > previous {
                    index -= 1;
                }
            }
        }
        let selected = self.selected()?;
        self.insert_page(index, page)?;
        if let Some(c) = component {
            self.attach(c)?;
            self.show(c, false)?;
        } else {
            self.property("indexForNullComponent", requested)?;
        }
        if let Selection::Move(next) = after_insert(index, self.count()?, selected) {
            self.select(next)?;
        }
        self.refresh()
    }

    fn remove(&mut self, index: i32) -> Result<(), Self::Error> {
        let component = self.get(index, Field::Component)?;
        let selected = self.selected()?;
        let visible = self.visible()?;
        if self.same(visible, component)? {
            self.remember(None)?;
        }
        self.set_header(index, None)?;
        self.remove_page(index)?;
        if component.is_none() {
            self.property("indexForRemovedNullComponent", index)?;
        }
        match after_remove(index, self.count()?, selected) {
            Selection::Move(next) => self.select(next)?,
            Selection::Notify => self.changed()?,
            Selection::Unchanged => {}
        }
        if let Some(c) = component
            && self.detach(c)?
        {
            self.show(c, true)?;
        }
        self.refresh()
    }

    fn replace(&mut self, index: i32, component: Option<Self::Object>) -> Result<(), Self::Error> {
        let old = self.get(index, Field::Component)?;
        if self.same(old, component)? {
            return Ok(());
        }
        if let Some(c) = old {
            self.detach(c)?;
        }
        self.put(index, Field::Component, component)?;
        let selected = self.selected()? == index;
        if selected {
            if let Some(old) = self.visible()?
                && !self.same(Some(old), component)?
            {
                self.show(old, false)?;
            }
            self.remember(component)?;
        }
        if let Some(c) = component {
            self.show(c, selected)?;
            self.attach(c)?;
        } else {
            self.refresh()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Operation {
    Insert,
    Remove,
    RemoveAll,
    RemoveChild,
    Replace,
    Header,
    Sync,
    Find,
}
impl Operation {
    pub const ALL: [Self; 8] = [
        Self::Insert,
        Self::Remove,
        Self::RemoveAll,
        Self::RemoveChild,
        Self::Replace,
        Self::Header,
        Self::Sync,
        Self::Find,
    ];
}
