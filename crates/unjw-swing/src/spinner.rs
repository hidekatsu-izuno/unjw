//! SpinnerModel and the list, numeric and calendar models.
mod number;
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
    fn install_default_editor(_spinner: &mut JSpinner<Self>)
    where
        Self: Sized,
        Self::Value: ToString + 'static,
    {
    }
    fn editor_limits(&self) -> [Option<&Self::Value>; 2] {
        [None, None]
    }
    fn select_calendar_field(&mut self, _field: i32, _at_start: bool) {}
    fn selected_calendar_field(&self) -> Option<i32> {
        None
    }
}
/// List callbacks stay with the owner of the elements. Both the native
/// model and guest adapter pass their size, equality and indexOf results here.
fn change_list(length: usize, equal: bool) -> Result<bool, SpinnerError> {
    if length == 0 {
        return Err(SpinnerError::EmptyList);
    }
    Ok(!equal)
}
fn select_index(current: usize, found: Option<usize>) -> Result<Option<usize>, SpinnerError> {
    let next = found.ok_or(SpinnerError::UnknownValue)?;
    Ok((current != next).then_some(next))
}
fn adjacent(current: usize, length: usize, forward: bool) -> Option<usize> {
    if forward {
        current.checked_add(1).filter(|&i| i < length)
    } else {
        current.checked_sub(1)
    }
}

/// Guest ABI. A negative index denotes a missing neighbor. The second
/// result is -1 for invalid input, 0 for no change, 1 for a notification.
pub fn list_transition(operation: i32, index: i32, size: i32, argument: i32) -> (i32, i32) {
    let current = index as usize;
    let size = size.max(0) as usize;
    match operation {
        0 | 1 => (
            adjacent(current, size, operation == 1).map_or(-1, |i| i as i32),
            0,
        ),
        2 => match select_index(current, usize::try_from(argument).ok()) {
            Ok(Some(i)) => (i as i32, 1),
            Ok(None) => (index, 0),
            Err(_) => (index, -1),
        },
        3 => match change_list(size, argument != 0) {
            Ok(true) => (0, 1),
            Ok(false) => (index, 0),
            Err(_) => (index, -1),
        },
        _ => (index, -1),
    }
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
        change_list(list.len(), false)?;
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
        if change_list(list.len(), list == self.list)? {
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
    fn install_default_editor(spinner: &mut JSpinner<Self>)
    where
        T: ToString + 'static,
    {
        spinner.install_list_editor()
    }
    type Value = T;
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn value(&self) -> &T {
        &self.list[self.index]
    }
    fn set_value(&mut self, value: T) -> Result<(), SpinnerError> {
        let found = self.list.iter().position(|v| v == &value);
        if let Some(i) = select_index(self.index, found)? {
            self.index = i;
            self.base.fire_state_changed();
        }
        Ok(())
    }
    fn next_value(&self) -> Option<T> {
        adjacent(self.index, self.list.len(), true).map(|i| self.list[i].clone())
    }
    fn previous_value(&self) -> Option<T> {
        adjacent(self.index, self.list.len(), false).map(|i| self.list[i].clone())
    }
}
pub trait SpinnerNumber: Copy + PartialOrd {
    fn default_format() -> Option<Rc<dyn Format<Self>>> {
        None
    }
    fn compare(self, other: Self) -> std::cmp::Ordering {
        self.partial_cmp(&other)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
    fn step(self, amount: Self, forward: bool) -> Self;
}
macro_rules! integer_spinner{
 ($($n:ty),*)=>{$(impl SpinnerNumber for $n{
 fn default_format()->Option<Rc<dyn Format<Self>>> {Some(Rc::new(number::Decimal))}

 fn step(self,amount:Self,forward:bool)->Self{if forward{self.wrapping_add(amount)}else{self.wrapping_sub(amount)}}
 })*}
}
integer_spinner!(i8, i16, i32, i64);
impl SpinnerNumber for f32 {
    fn default_format() -> Option<Rc<dyn Format<Self>>> {
        Some(Rc::new(number::Decimal))
    }

    fn compare(self, other: Self) -> std::cmp::Ordering {
        // Java wrappers order every NaN above infinity and distinguish signed zero.
        if self.is_nan() || other.is_nan() {
            self.is_nan().cmp(&other.is_nan())
        } else {
            self.total_cmp(&other)
        }
    }
    fn step(self, n: Self, forward: bool) -> Self {
        if forward { self + n } else { self - n }
    }
}
impl SpinnerNumber for f64 {
    fn default_format() -> Option<Rc<dyn Format<Self>>> {
        Some(Rc::new(number::Decimal))
    }

    fn compare(self, other: Self) -> std::cmp::Ordering {
        // Java wrappers order every NaN above infinity and distinguish signed zero.
        if self.is_nan() || other.is_nan() {
            self.is_nan().cmp(&other.is_nan())
        } else {
            self.total_cmp(&other)
        }
    }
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
fn in_number_range<T: SpinnerNumber>(value: T, min: Option<T>, max: Option<T>) -> bool {
    min.is_none_or(|v| v.compare(value).is_le()) && max.is_none_or(|v| v.compare(value).is_ge())
}
fn same_limit<T: SpinnerNumber>(a: Option<T>, b: Option<T>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => x.compare(y).is_eq(),
        (None, None) => true,
        _ => false,
    }
}
impl<T: SpinnerNumber> SpinnerNumberModel<T> {
    pub fn new(
        value: T,
        minimum: Option<T>,
        maximum: Option<T>,
        step_size: T,
    ) -> Result<Self, SpinnerError> {
        if !in_number_range(value, minimum, maximum) {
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
        if !same_limit(self.minimum, min) {
            self.minimum = min;
            self.base.fire_state_changed()
        }
    }
    pub fn set_maximum(&mut self, max: Option<T>) {
        if !same_limit(self.maximum, max) {
            self.maximum = max;
            self.base.fire_state_changed()
        }
    }
    pub fn set_step_size(&mut self, step: T) {
        if self.step_size.compare(step).is_ne() {
            self.step_size = step;
            self.base.fire_state_changed()
        }
    }
    fn incr_value(&self, forward: bool) -> Option<T> {
        let value = self.value.step(self.step_size, forward);
        in_number_range(value, self.minimum, self.maximum).then_some(value)
    }
}
impl<T: SpinnerNumber> SpinnerModel for SpinnerNumberModel<T> {
    fn install_default_editor(spinner: &mut JSpinner<Self>)
    where
        T: ToString + 'static,
    {
        if let Some(fmt) = T::default_format() {
            spinner.install_number_editor(fmt)
        }
    }
    fn editor_limits(&self) -> [Option<&T>; 2] {
        [self.minimum.as_ref(), self.maximum.as_ref()]
    }
    type Value = T;
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn value(&self) -> &T {
        &self.value
    }
    fn set_value(&mut self, value: T) -> Result<(), SpinnerError> {
        if self.value.compare(value).is_ne() {
            self.value = value;
            self.base.fire_state_changed()
        }
        Ok(())
    }
    fn next_value(&self) -> Option<T> {
        self.incr_value(true)
    }
    fn previous_value(&self) -> Option<T> {
        self.incr_value(false)
    }
}
pub fn valid_calendar_field(field: i32) -> bool {
    (0..=14).contains(&field)
}
pub fn date_in_direction(bound_order: i32, forward: bool) -> bool {
    if forward {
        bound_order >= 0
    } else {
        bound_order <= 0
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
        if !valid_calendar_field(calendar_field) {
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
        if !valid_calendar_field(field) {
            return Err(SpinnerError::InvalidCalendarField);
        }
        update(&self.base, &mut self.calendar_field, field);
        Ok(())
    }
}
impl<D: Clone + PartialOrd, C: Fn(&D, i32, i32) -> D> SpinnerModel for SpinnerDateModel<D, C> {
    type Value = D;
    fn editor_limits(&self) -> [Option<&D>; 2] {
        [self.start.as_ref(), self.end.as_ref()]
    }
    fn model(&self) -> &AbstractSpinnerModel {
        &self.base
    }
    fn selected_calendar_field(&self) -> Option<i32> {
        Some(self.calendar_field)
    }
    fn select_calendar_field(&mut self, field: i32, at_start: bool) {
        if at_start
            && self.calendar_field != field
            && let (Some(start), Some(end)) = (&self.start, &self.end)
            && (self.calendar_add)(&self.value, field, -1) < *start
            && (self.calendar_add)(&self.value, field, 1) > *end
        {
            return;
        }
        let _ = self.set_calendar_field(field);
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
        self.end
            .as_ref()
            .and_then(|end| end.partial_cmp(&next))
            .is_none_or(|order| date_in_direction(order as i32, true))
            .then_some(next)
    }
    fn previous_value(&self) -> Option<D> {
        let prev = (self.calendar_add)(&self.value, self.calendar_field, -1);
        self.start
            .as_ref()
            .and_then(|start| start.partial_cmp(&prev))
            .is_none_or(|order| date_in_direction(order as i32, false))
            .then_some(prev)
    }
}

type EditorFactory<M> = Rc<dyn Fn(&M) -> Rc<dyn AbstractFormatter<<M as SpinnerModel>::Value>>>;
pub struct JSpinner<M: SpinnerModel> {
    pub properties: EventListenerList<&'static str>,
    default_editor: Option<EditorFactory<M>>,
    number_editor: bool,
    pub component: crate::controls::JComponent,
    model: M,
    listener: ListenerId,
    pub changes: std::rc::Rc<EventListenerList<()>>,
    pub editor: Option<usize>,
    date_format: Option<Rc<dyn Format<M::Value>>>,
    pub text_editor: Option<crate::text::formatter::JFormattedTextField<M::Value>>,
}
impl<M: SpinnerModel> JSpinner<M> {
    pub fn new(model: M) -> Self
    where
        M::Value: ToString + 'static,
    {
        let mut spinner = Self::without_editor(model);
        M::install_default_editor(&mut spinner);
        spinner
    }
    /// Construct a spinner for opaque or borrowed values before supplying its custom editor.
    pub fn without_editor(model: M) -> Self {
        let changes = std::rc::Rc::new(EventListenerList::<()>::default());
        let sink = changes.clone();
        let listener = model.model().add_change_listener(move || sink.fire(()));
        Self {
            properties: Default::default(),
            default_editor: None,
            number_editor: false,
            model,
            listener,
            component: Default::default(),
            changes,
            editor: None,
            date_format: None,
            text_editor: None,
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
        self.properties.fire("model");
        if let Some(factory) = &self.default_editor {
            self.build_editor(factory(&self.model), true)
        }
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.component.set_enabled(enabled);
        if let Some(field) = &mut self.text_editor {
            field.field.text.set_enabled(enabled);
        }
    }
    pub fn set_tool_tip_text(&mut self, text: Option<String>) {
        self.component.set_tool_tip_text(text.clone());
        if let Some(field) = &mut self.text_editor {
            field.field.text.component.set_tool_tip_text(text);
        }
    }
    pub fn set_right_to_left(&mut self, rtl: bool) {
        self.component.right_to_left = rtl;
        if let Some(editor) = &mut self.text_editor {
            editor.field.text.component.right_to_left = rtl;
            if self.number_editor {
                editor.field.horizontal_alignment = if rtl {
                    crate::controls::Alignment::Left
                } else {
                    crate::controls::Alignment::Right
                }
            }
        }
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn display_text(&self) -> String
    where
        M::Value: ToString,
    {
        self.text_editor.as_ref().map_or_else(
            || self.value().to_string(),
            |e| String::from_utf16_lossy(e.field.text.text()),
        )
    }
    pub fn set_editor(&mut self, id: usize) {
        if self.editor == Some(id) {
            return;
        }
        self.editor = Some(id);
        self.date_format = None;
        self.default_editor = None;
        self.number_editor = false;
        self.text_editor = None;
        self.properties.fire("editor");
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn value(&self) -> &M::Value {
        self.model.value()
    }
    pub fn set_value(&mut self, value: M::Value) -> Result<(), SpinnerError> {
        self.model.set_value(value)?;
        if let Some(field) = &mut self.text_editor {
            field.set_value(Some(self.model.value().clone()))
        }
        self.component.repaint();
        Ok(())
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

use crate::text::formatter::{
    AbstractFormatter, DefaultFormatterFactory, Format, FormattedEdit, JFormattedTextField,
    ParseException,
};
use std::{cell::Cell, rc::Rc};

impl<M: SpinnerModel> JSpinner<M> {
    pub fn install_editor(
        &mut self,
        formatter: Rc<dyn AbstractFormatter<M::Value>>,
        editable: bool,
    ) {
        self.date_format = None;
        self.editor = None;
        self.default_editor = None;
        self.number_editor = false;
        self.build_editor(formatter, editable);
    }
    fn install_standard_editor(
        &mut self,
        factory: EditorFactory<M>,
        number: bool,
        date: Option<Rc<dyn Format<M::Value>>>,
    ) {
        let formatter = factory(&self.model);
        self.editor = None;
        self.number_editor = number;
        self.date_format = date;
        self.default_editor = Some(factory);
        self.build_editor(formatter, true);
    }
    // Replacing a model creates a new standard editor. Mutating a model in
    // place only updates the installed field's formatter and displayed value.
    fn refresh_editor(&mut self) {
        if let Some(field) = &mut self.text_editor {
            if let Some(factory) = &self.default_editor {
                field.factory = DefaultFormatterFactory::new(factory(&self.model));
            }
            field.set_value(Some(self.model.value().clone()));
        }
        self.component.repaint()
    }
    fn build_editor(&mut self, formatter: Rc<dyn AbstractFormatter<M::Value>>, editable: bool) {
        let columns = if self.default_editor.is_some() {
            self.model
                .editor_limits()
                .into_iter()
                .flatten()
                .map(|v| formatter.value_to_string(Some(v)).map(|text| text.len()))
                .try_fold(0, |max, n| n.map(|n| max.max(n)))
                .unwrap_or(0)
        } else {
            0
        };
        let mut field = JFormattedTextField::new(
            DefaultFormatterFactory::new(formatter),
            Some(self.value().clone()),
        );
        field.field.columns = columns;
        field.field.text.editable = editable;
        field.field.text.component.name = Some("Spinner.formattedTextField".into());
        field.field.text.component.set_inherits_popup_menu(true);
        field
            .field
            .text
            .component
            .set_tool_tip_text(self.component.tooltip.clone());
        field.field.text.set_enabled(!self.component.disabled);
        field.field.text.component.right_to_left = self.component.right_to_left;
        if self.default_editor.is_some() {
            field.field.horizontal_alignment = crate::controls::Alignment::Trailing;
        }
        self.text_editor = Some(field);
        self.properties.fire("editor");
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn step_editor(&mut self, forward: bool) -> bool {
        use crate::text::formatter::FormatField;
        let calendar = |f| match f {
            FormatField::Hour1 => Some(10),
            FormatField::Calendar(v) if valid_calendar_field(v) => Some(v),
            _ => None,
        };
        let selected = self
            .date_format
            .as_ref()
            .zip(self.text_editor.as_ref())
            .and_then(|(fmt, editor)| {
                let range = editor.field.text.caret.selection();
                let parsed = fmt.parse(editor.field.text.text()).ok()?;
                let formatted = fmt.format(&parsed).ok()?;
                let field = formatted.fields_at(range.start).find_map(calendar)?;
                Some((field, range.end == 0))
            });
        if self.component.disabled || self.commit_editor().is_err() {
            return false;
        }
        if let Some((field, at_start)) = selected {
            self.model.select_calendar_field(field, at_start)
        }
        if self.step(forward) != Ok(true) {
            return false;
        }
        if let Some(format) = &self.date_format
            && let Some(field) = self.model.selected_calendar_field()
            && let Ok(formatted) = format.format(self.model.value())
            && let Some((range, _)) = formatted
                .fields
                .iter()
                .find(|(_, f)| calendar(*f) == Some(field))
            && let Some(editor) = &mut self.text_editor
        {
            editor
                .field
                .text
                .select(range.start as i32, range.end as i32);
        }
        true
    }
    pub fn commit_editor(&mut self) -> Result<(), ParseException> {
        let Some(field) = &mut self.text_editor else {
            return Ok(());
        };
        field.commit_edit()?;
        if let Some(value) = field.value()
            && self.model.set_value(value.clone()).is_err()
        {
            field.set_value(Some(self.model.value().clone()));
        }
        Ok(())
    }
}

struct ListFormatter<T> {
    items: Vec<T>,
    current: Cell<usize>,
}
impl<T: ToString + Clone + PartialEq> AbstractFormatter<T> for ListFormatter<T> {
    fn string_to_value(&self, text: &[u16]) -> Result<T, ParseException> {
        let matches = |v: &T| v.to_string().encode_utf16().eq(text.iter().copied());
        let current = &self.items[self.current.get()];
        if matches(current) {
            return Ok(current.clone());
        }
        self.items
            .iter()
            .find(|v| matches(v))
            .cloned()
            .ok_or(ParseException(0))
    }
    fn value_to_string(&self, value: Option<&T>) -> Result<Vec<u16>, ParseException> {
        let Some(value) = value else {
            return Ok(vec![]);
        };
        if let Some(i) = self.items.iter().position(|v| v == value) {
            self.current.set(i)
        }
        Ok(value.to_string().encode_utf16().collect())
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        if range.start > range.end || range.end > text.len() {
            return Err(ParseException(range.start));
        }
        let mut edited = text[..range.start].to_vec();
        edited.extend_from_slice(input);
        let caret = edited.len();
        if range.end == text.len() && !input.is_empty() {
            let (before, after) = self.items.split_at(self.current.get());
            for item in after.iter().chain(before) {
                let value: Vec<_> = item.to_string().encode_utf16().collect();
                if value.starts_with(&edited) {
                    return Ok(FormattedEdit {
                        caret,
                        selection_end: Some(value.len()),
                        text: value,
                    });
                }
            }
        }
        edited.extend_from_slice(&text[range.end..]);
        Ok(FormattedEdit {
            text: edited,
            caret,
            selection_end: None,
        })
    }
}
impl<T: ToString + PartialEq + Clone + 'static> JSpinner<SpinnerListModel<T>> {
    pub fn install_list_editor(&mut self) {
        self.install_standard_editor(
            Rc::new(|model| {
                Rc::new(ListFormatter {
                    items: model.list.clone(),
                    current: Cell::new(model.index),
                })
            }),
            false,
            None,
        );
    }
    pub fn set_list(&mut self, items: Vec<T>) -> Result<(), SpinnerError> {
        if self.model.list() != items.as_slice() {
            self.model.set_list(items)?;
            self.refresh_editor();
        }
        Ok(())
    }
}
impl<T: SpinnerNumber + 'static> JSpinner<SpinnerNumberModel<T>> {
    pub fn install_number_editor(&mut self, format: Rc<dyn Format<T>>) {
        self.install_standard_editor(
            Rc::new(move |model| {
                let mut number = crate::text::formatter::NumberFormatter::new(format.clone());
                number.international.minimum = model.minimum();
                number.international.maximum = model.maximum();
                Rc::new(number)
            }),
            true,
            None,
        );
    }
    pub fn set_minimum(&mut self, min: Option<T>) {
        if !same_limit(self.model.minimum(), min) {
            self.model.set_minimum(min);
            self.refresh_editor()
        }
    }
    pub fn set_maximum(&mut self, max: Option<T>) {
        if !same_limit(self.model.maximum(), max) {
            self.model.set_maximum(max);
            self.refresh_editor()
        }
    }
    pub fn set_step_size(&mut self, step: T) {
        if self.model.step_size().compare(step).is_ne() {
            self.model.set_step_size(step);
            self.refresh_editor()
        }
    }
}
impl<D: PartialOrd + Clone + 'static, C: Fn(&D, i32, i32) -> D> JSpinner<SpinnerDateModel<D, C>> {
    pub fn install_date_editor(&mut self, format: Rc<dyn Format<D>>) {
        let current = format.clone();
        self.install_standard_editor(
            Rc::new(move |model| {
                let mut date = crate::text::formatter::InternationalFormatter::new(format.clone());
                date.minimum = model.start.clone();
                date.maximum = model.end.clone();
                Rc::new(date)
            }),
            false,
            Some(current),
        );
    }
    pub fn set_start(&mut self, start: Option<D>) {
        if self.model.start() != start.as_ref() {
            self.model.set_start(start);
            self.refresh_editor()
        }
    }
    pub fn set_end(&mut self, end: Option<D>) {
        if self.model.end() != end.as_ref() {
            self.model.set_end(end);
            self.refresh_editor()
        }
    }
    pub fn set_calendar_field(&mut self, field: i32) -> Result<(), SpinnerError> {
        if self.model.calendar_field() != field {
            self.model.set_calendar_field(field)?;
            self.refresh_editor();
        }
        Ok(())
    }
}

/// Numeric spinner step with Java Number conversions. A Float model uses a
/// double-precision intermediate even when the step has another wrapper type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumberStep {
    Byte(i8),
    Short(i16),
    Integer(i32),
    Long(i64),
    Float(f32),
    Double(f64),
}
impl NumberStep {
    pub fn integral(kind: i32, value: i64, step: i64, forward: bool) -> Self {
        let n = value.step(step, forward);
        match kind {
            1 => Self::Short(n as i16),
            2 => Self::Integer(n as i32),
            3 => Self::Long(n),
            _ => Self::Byte(n as i8),
        }
    }
    pub fn floating(single: bool, value: f64, step: f64, forward: bool) -> Self {
        let n = value.step(step, forward);
        if single {
            Self::Float(n as f32)
        } else {
            Self::Double(n)
        }
    }
}

/// User-defined bounds implement Comparable. Construction checks the lower
/// bound first, stepping checks the upper bound first, and both short circuit.
pub fn check_number_bounds<T, E>(
    minimum: Option<T>,
    maximum: Option<T>,
    constructing: bool,
    mut compare: impl FnMut(T) -> Result<i32, E>,
) -> Result<bool, E> {
    let mut bounds = [(minimum, true), (maximum, false)];
    if !constructing {
        bounds.reverse()
    }
    for (bound, lower) in bounds {
        if let Some(limit) = bound {
            let order = compare(limit)?;
            if (lower && order > 0) || (!lower && order < 0) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}
