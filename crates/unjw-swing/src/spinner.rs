//! SpinnerModel and the list, numeric and calendar models.
use crate::{EventListenerList, ListenerId};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpinnerError {
    EmptyList,
    UnknownValue,
    InvalidRange,
    InvalidCalendarField,
}
#[derive(Default)]
pub struct AbstractSpinnerModel {
    pub listeners: EventListenerList<()>,
}
impl AbstractSpinnerModel {
    pub fn add_change_listener(&self, callback: impl Fn() + 'static) -> ListenerId {
        self.listeners.add(move |()| callback())
    }
    pub fn remove_change_listener(&self, id: &ListenerId) {
        self.listeners.remove(id)
    }
    pub fn fire_state_changed(&self) {
        self.listeners.fire(())
    }
}
pub trait SpinnerModel {
    type Value: Clone;
    fn model(&self) -> &AbstractSpinnerModel;
    fn value(&self) -> &Self::Value;
    fn set_value(&mut self, value: Self::Value) -> Result<(), SpinnerError>;
    fn next_value(&self) -> Option<Self::Value>;
    fn previous_value(&self) -> Option<Self::Value>;
}
pub struct SpinnerListModel<T> {
    base: AbstractSpinnerModel,
    list: Vec<T>,
    index: usize,
}
impl Default for SpinnerListModel<String> {
    fn default() -> Self {
        Self::new(vec!["empty".into()]).unwrap()
    }
}
impl<T: PartialEq> SpinnerListModel<T> {
    pub fn new(list: Vec<T>) -> Result<Self, SpinnerError> {
        if list.is_empty() {
            return Err(SpinnerError::EmptyList);
        }
        Ok(Self {
            list,
            index: 0,
            base: Default::default(),
        })
    }
    pub fn list(&self) -> &[T] {
        &self.list
    }
    pub fn set_list(&mut self, list: Vec<T>) -> Result<(), SpinnerError> {
        if list.is_empty() {
            return Err(SpinnerError::EmptyList);
        }
        if self.list != list {
            self.list = list;
            self.index = 0;
            self.base.fire_state_changed();
        }
        Ok(())
    }
    pub fn find_next_match(&self, prefix: &str) -> Option<&T>
    where
        T: ToString,
    {
        self.list[self.index..]
            .iter()
            .chain(&self.list[..self.index])
            .find(|v| v.to_string().starts_with(prefix))
    }
}
impl<T: PartialEq + Clone> SpinnerModel for SpinnerListModel<T> {
    type Value = T;
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn value(&self) -> &T {
        &self.list[self.index]
    }
    fn set_value(&mut self, value: T) -> Result<(), SpinnerError> {
        let i = self
            .list
            .iter()
            .position(|v| v == &value)
            .ok_or(SpinnerError::UnknownValue)?;
        if self.index != i {
            self.index = i;
            self.base.fire_state_changed();
        }
        Ok(())
    }
    fn next_value(&self) -> Option<T> {
        self.list.get(self.index + 1).cloned()
    }
    fn previous_value(&self) -> Option<T> {
        self.index.checked_sub(1).map(|i| self.list[i].clone())
    }
}
pub trait SpinnerNumber: Copy + PartialOrd {
    fn step(self, amount: Self, forward: bool) -> Self;
}
macro_rules! integer_spinner{
 ($($n:ty),*)=>{$(impl SpinnerNumber for $n{
 fn step(self,amount:Self,forward:bool)->Self{if forward{self.wrapping_add(amount)}else{self.wrapping_sub(amount)}}
 })*}
}
integer_spinner!(i8, i16, i32, i64);
impl SpinnerNumber for f32 {
    fn step(self, n: Self, forward: bool) -> Self {
        if forward { self + n } else { self - n }
    }
}
impl SpinnerNumber for f64 {
    fn step(self, n: Self, forward: bool) -> Self {
        if forward { self + n } else { self - n }
    }
}
fn within<T: PartialOrd>(value: &T, start: &Option<T>, end: &Option<T>) -> bool {
    !start.as_ref().is_some_and(|s| s > value) && !end.as_ref().is_some_and(|e| e < value)
}
fn update<T: PartialEq>(base: &AbstractSpinnerModel, field: &mut T, value: T) {
    if *field != value {
        *field = value;
        base.fire_state_changed();
    }
}
pub struct SpinnerNumberModel<T = i32> {
    base: AbstractSpinnerModel,
    value: T,
    minimum: Option<T>,
    maximum: Option<T>,
    step_size: T,
}
impl Default for SpinnerNumberModel<i32> {
    fn default() -> Self {
        Self::new(0, None, None, 1).unwrap()
    }
}
impl<T: SpinnerNumber> SpinnerNumberModel<T> {
    pub fn new(
        value: T,
        minimum: Option<T>,
        maximum: Option<T>,
        step_size: T,
    ) -> Result<Self, SpinnerError> {
        if !within(&value, &minimum, &maximum) {
            return Err(SpinnerError::InvalidRange);
        }
        Ok(Self {
            base: Default::default(),
            value,
            minimum,
            maximum,
            step_size,
        })
    }
    pub fn minimum(&self) -> Option<T> {
        self.minimum
    }
    pub fn maximum(&self) -> Option<T> {
        self.maximum
    }
    pub fn step_size(&self) -> T {
        self.step_size
    }
    pub fn number(&self) -> T {
        self.value
    }
    pub fn set_minimum(&mut self, min: Option<T>) {
        update(&self.base, &mut self.minimum, min)
    }
    pub fn set_maximum(&mut self, max: Option<T>) {
        update(&self.base, &mut self.maximum, max)
    }
    pub fn set_step_size(&mut self, step: T) {
        update(&self.base, &mut self.step_size, step)
    }
    fn incr_value(&self, forward: bool) -> Option<T> {
        let value = self.value.step(self.step_size, forward);
        within(&value, &self.minimum, &self.maximum).then_some(value)
    }
}
impl<T: SpinnerNumber> SpinnerModel for SpinnerNumberModel<T> {
    type Value = T;
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn value(&self) -> &T {
        &self.value
    }
    fn set_value(&mut self, value: T) -> Result<(), SpinnerError> {
        update(&self.base, &mut self.value, value);
        Ok(())
    }
    fn next_value(&self) -> Option<T> {
        self.incr_value(true)
    }
    fn previous_value(&self) -> Option<T> {
        self.incr_value(false)
    }
}
/// The SDK calendar owns time-zone rules, month lengths and daylight saving.
pub struct SpinnerDateModel<D, C> {
    base: AbstractSpinnerModel,
    value: D,
    start: Option<D>,
    end: Option<D>,
    calendar_field: i32,
    calendar_add: C,
}
impl<D: Clone + PartialOrd, C: Fn(&D, i32, i32) -> D> SpinnerDateModel<D, C> {
    pub fn new(
        value: D,
        start: Option<D>,
        end: Option<D>,
        calendar_field: i32,
        calendar_add: C,
    ) -> Result<Self, SpinnerError> {
        if !(0..=14).contains(&calendar_field) {
            return Err(SpinnerError::InvalidCalendarField);
        }
        if !within(&value, &start, &end) {
            return Err(SpinnerError::InvalidRange);
        }
        Ok(Self {
            base: Default::default(),
            value,
            start,
            end,
            calendar_field,
            calendar_add,
        })
    }
    pub fn date(&self) -> D {
        self.value.clone()
    }
    pub fn start(&self) -> Option<&D> {
        self.start.as_ref()
    }
    pub fn end(&self) -> Option<&D> {
        self.end.as_ref()
    }
    pub fn calendar_field(&self) -> i32 {
        self.calendar_field
    }
    pub fn set_start(&mut self, start: Option<D>) {
        update(&self.base, &mut self.start, start)
    }
    pub fn set_end(&mut self, end: Option<D>) {
        update(&self.base, &mut self.end, end)
    }
    pub fn set_calendar_field(&mut self, field: i32) -> Result<(), SpinnerError> {
        if !(0..=14).contains(&field) {
            return Err(SpinnerError::InvalidCalendarField);
        }
        update(&self.base, &mut self.calendar_field, field);
        Ok(())
    }
}
impl<D: Clone + PartialOrd, C: Fn(&D, i32, i32) -> D> SpinnerModel for SpinnerDateModel<D, C> {
    type Value = D;
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn value(&self) -> &D {
        &self.value
    }
    fn set_value(&mut self, value: D) -> Result<(), SpinnerError> {
        update(&self.base, &mut self.value, value);
        Ok(())
    }
    fn next_value(&self) -> Option<D> {
        let next = (self.calendar_add)(&self.value, self.calendar_field, 1);
        (!self.end.as_ref().is_some_and(|end| end < &next)).then_some(next)
    }
    fn previous_value(&self) -> Option<D> {
        let prev = (self.calendar_add)(&self.value, self.calendar_field, -1);
        (!self.start.as_ref().is_some_and(|start| start > &prev)).then_some(prev)
    }
}

pub struct JSpinner<M: SpinnerModel> {
    model: M,
    listener: ListenerId,
    pub changes: std::rc::Rc<EventListenerList<()>>,
    pub editor: Option<usize>,
}
impl<M: SpinnerModel> JSpinner<M> {
    pub fn new(model: M) -> Self {
        let changes = std::rc::Rc::new(EventListenerList::<()>::default());
        let sink = changes.clone();
        let listener = model.model().add_change_listener(move || sink.fire(()));
        Self {
            model,
            listener,
            changes,
            editor: None,
        }
    }
    pub fn model(&self) -> &M {
        &self.model
    }
    pub fn set_model(&mut self, model: M) {
        self.model.model().remove_change_listener(&self.listener);
        let sink = self.changes.clone();
        self.listener = model.model().add_change_listener(move || sink.fire(()));
        self.model = model;
    }
    pub fn value(&self) -> &M::Value {
        self.model.value()
    }
    pub fn set_value(&mut self, value: M::Value) -> Result<(), SpinnerError> {
        self.model.set_value(value)
    }
    pub fn next_value(&self) -> Option<M::Value> {
        self.model.next_value()
    }
    pub fn previous_value(&self) -> Option<M::Value> {
        self.model.previous_value()
    }
    pub fn step(&mut self, forward: bool) -> Result<bool, SpinnerError> {
        let value = if forward {
            self.next_value()
        } else {
            self.previous_value()
        };
        if let Some(value) = value {
            self.set_value(value)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn commit_edit(
        &mut self,
        editor: &mut crate::text::formatter::JFormattedTextField<M::Value>,
    ) -> Result<(), crate::text::formatter::ParseException> {
        editor.commit_edit()?;
        if let Some(v) = editor.value() {
            if self.set_value(v.clone()).is_err() {
                editor.set_value(Some(self.value().clone()))
            }
        }
        Ok(())
    }
}
