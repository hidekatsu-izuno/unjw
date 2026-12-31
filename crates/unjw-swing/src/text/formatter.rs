//! Formatted text fields and UTF-16 mask editing.
use super::components::JTextField;
use crate::EventListenerList;
use std::rc::Rc;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseException(pub usize);
pub struct FormattedEdit {
    pub text: Vec<u16>,
    pub caret: usize,
    pub selection_end: Option<usize>,
}
fn splice(
    text: &[u16],
    range: std::ops::Range<usize>,
    input: &[u16],
    overwrite: bool,
) -> Result<FormattedEdit, ParseException> {
    if range.start > range.end || range.end > text.len() {
        return Err(ParseException(range.start));
    }
    let end = if overwrite && range.is_empty() {
        (range.start + input.len()).min(text.len())
    } else {
        range.end
    };
    let mut edited = text.to_vec();
    edited.splice(range.start..end, input.iter().copied());
    Ok(FormattedEdit {
        text: edited,
        caret: range.start + input.len(),
        selection_end: None,
    })
}
pub trait AbstractFormatter<T> {
    fn navigable(&self, _offset: usize) -> bool {
        true
    }
    fn backspace_offset(&self, offset: usize) -> usize {
        offset
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        splice(text, range, input, false)
    }
    fn commits_on_valid_edit(&self) -> bool {
        false
    }
    fn string_to_value(&self, text: &[u16]) -> Result<T, ParseException>;
    fn value_to_string(&self, value: Option<&T>) -> Result<Vec<u16>, ParseException>;
}
#[derive(Clone, Copy)]
enum Slot {
    Literal(u16),
    Digit,
    Upper,
    Lower,
    Letter,
    Hex,
    AlphaNumeric,
    Any,
}
pub struct MaskFormatter {
    pub base: DefaultFormatter,
    slots: Vec<Slot>,
    mask: Vec<u16>,
    pub valid_characters: Option<Vec<u16>>,
    pub invalid_characters: Option<Vec<u16>>,
    pub placeholder: Vec<u16>,
    pub placeholder_character: u16,
    pub value_contains_literal_characters: bool,
}
impl MaskFormatter {
    pub fn new(mask: &[u16]) -> Self {
        let mut result = Self {
            base: DefaultFormatter {
                allows_invalid: false,
                ..Default::default()
            },
            slots: vec![],
            mask: vec![],
            valid_characters: None,
            invalid_characters: None,
            placeholder: vec![],
            placeholder_character: 32,
            value_contains_literal_characters: true,
        };
        result.set_mask(mask);
        result
    }
    pub fn mask(&self) -> &[u16] {
        &self.mask
    }
    pub fn set_mask(&mut self, mask: &[u16]) {
        use Slot::*;
        self.mask = mask.to_vec();
        self.slots.clear();
        let mut iter = mask.iter().copied();
        while let Some(unit) = iter.next() {
            self.slots.push(match char::from_u32(unit as u32) {
                Some('#') => Digit,
                Some('U') => Upper,
                Some('L') => Lower,
                Some('A') => AlphaNumeric,
                Some('?') => Letter,
                Some('*') => Any,
                Some('H') => Hex,
                Some('\'') => {
                    if let Some(ch) = iter.next() {
                        Literal(ch)
                    } else {
                        break;
                    }
                }
                _ => Literal(unit),
            })
        }
    }
    pub fn is_literal(&self, index: usize) -> bool {
        matches!(self.slots.get(index), Some(Slot::Literal(_)))
    }
    fn convert(&self, slot: Slot, input: u16) -> Option<u16> {
        use Slot::*;
        let c = char::from_u32(input.into());
        let mapped = match slot {
            Literal(unit) => return (unit == input).then_some(unit),
            Digit if decimal_digit(input) => input,
            Upper | Lower if c.is_some_and(char::is_alphabetic) => {
                let ch = c?;
                let mapped = if matches!(slot, Upper) {
                    let mut iter = ch.to_uppercase();
                    let first = iter.next()?;
                    if iter.next().is_some() { ch } else { first }
                } else {
                    ch.to_lowercase().next()?
                };
                mapped as u16
            }
            Letter if c.is_some_and(char::is_alphabetic) => input,
            AlphaNumeric if c.is_some_and(char::is_alphabetic) || decimal_digit(input) => input,
            Hex if c?.is_ascii_hexdigit() => c?.to_ascii_uppercase() as u16,
            Any => input,
            _ => return None,
        };
        if self
            .valid_characters
            .as_ref()
            .is_some_and(|v| !v.contains(&mapped))
            || self
                .invalid_characters
                .as_ref()
                .is_some_and(|v| v.contains(&mapped))
        {
            None
        } else {
            Some(mapped)
        }
    }
}
impl AbstractFormatter<Vec<u16>> for MaskFormatter {
    fn navigable(&self, offset: usize) -> bool {
        self.base.allows_invalid || !self.is_literal(offset)
    }
    fn backspace_offset(&self, mut offset: usize) -> usize {
        if !self.base.allows_invalid {
            while offset > 0 && self.is_literal(offset) {
                offset -= 1
            }
        }
        offset
    }
    fn commits_on_valid_edit(&self) -> bool {
        self.base.commits_on_valid_edit
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        if self.base.allows_invalid {
            return splice(text, range, input, self.base.overwrite_mode);
        }
        if text.len() != self.slots.len()
            || range.start >= text.len()
            || range.end > text.len()
            || range.start > range.end
        {
            return Err(ParseException(range.start));
        }
        let mut edited = text.to_vec();
        let mut suffix = range.end;
        let mut next = 0;
        let mut caret = range.start;
        for i in range.start..text.len() {
            if self.base.overwrite_mode && next == input.len() && i >= range.end {
                break;
            }
            let slot = self.slots[i];
            if let Slot::Literal(ch) = slot {
                edited[i] = ch;
                if input.get(next) == Some(&ch) {
                    next += 1;
                    caret = i + 1
                }
                continue;
            }
            let ch = if let Some(&ch) = input.get(next) {
                next += 1;
                caret = i + 1;
                ch
            } else if self.base.overwrite_mode {
                edited[i] = self.placeholder_character;
                continue;
            } else {
                while suffix < text.len() && self.is_literal(suffix) {
                    suffix += 1
                }
                let ch = text
                    .get(suffix)
                    .copied()
                    .unwrap_or(self.placeholder_character);
                suffix += 1;
                if ch == self.placeholder_character || self.placeholder.get(i) == Some(&ch) {
                    edited[i] = ch;
                    continue;
                }
                ch
            };
            edited[i] = self.convert(slot, ch).ok_or(ParseException(i))?;
        }
        while caret < text.len() && self.is_literal(caret) {
            caret += 1
        }
        Ok(FormattedEdit {
            text: edited,
            caret,
            selection_end: None,
        })
    }
    fn string_to_value(&self, text: &[u16]) -> Result<Vec<u16>, ParseException> {
        if text.len() != self.slots.len() {
            return Err(ParseException(text.len()));
        }
        let mut value = vec![];
        for (i, (&unit, &slot)) in text.iter().zip(&self.slots).enumerate() {
            self.convert(slot, unit).ok_or(ParseException(i))?;
            if self.value_contains_literal_characters || !self.is_literal(i) {
                value.push(unit)
            }
        }
        Ok(value)
    }
    fn value_to_string(&self, value: Option<&Vec<u16>>) -> Result<Vec<u16>, ParseException> {
        let text = value.map(Vec::as_slice).unwrap_or_default();
        let mut i = 0;
        let mut out = Vec::with_capacity(self.slots.len());
        for &slot in &self.slots {
            if let Slot::Literal(ch) = slot {
                out.push(ch);
                if !self.value_contains_literal_characters {
                    continue;
                }
                if text.get(i).is_some_and(|&v| ch != v) {
                    return Err(ParseException(i));
                }
            } else if let Some(&ch) = text.get(i) {
                out.push(self.convert(slot, ch).ok_or(ParseException(i))?)
            } else {
                out.push(
                    self.placeholder
                        .get(i)
                        .copied()
                        .unwrap_or(self.placeholder_character),
                )
            }
            i += 1;
        }
        Ok(out)
    }
}
pub struct DefaultFormatter {
    pub allows_invalid: bool,
    pub overwrite_mode: bool,
    pub commits_on_valid_edit: bool,
}
impl Default for DefaultFormatter {
    fn default() -> Self {
        Self {
            allows_invalid: true,
            overwrite_mode: true,
            commits_on_valid_edit: false,
        }
    }
}
impl AbstractFormatter<Vec<u16>> for DefaultFormatter {
    fn commits_on_valid_edit(&self) -> bool {
        self.commits_on_valid_edit
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        splice(text, range, input, self.overwrite_mode)
    }
    fn string_to_value(&self, text: &[u16]) -> Result<Vec<u16>, ParseException> {
        Ok(text.to_vec())
    }
    fn value_to_string(&self, value: Option<&Vec<u16>>) -> Result<Vec<u16>, ParseException> {
        Ok(value.cloned().unwrap_or_default())
    }
}
/// Pick the appropriate formatter lazily. Application factories can
/// override each getter, so getters after a match must not be called.
pub fn choose_formatter<T, E>(
    null: bool,
    mut focused: impl FnMut() -> Result<bool, E>,
    mut getter: impl FnMut(usize) -> Result<Option<T>, E>,
) -> Result<Option<T>, E> {
    if null && let Some(value) = getter(3)? {
        return Ok(Some(value));
    }
    if let Some(value) = getter(if focused()? { 2 } else { 1 })? {
        return Ok(Some(value));
    }
    getter(0)
}
pub struct DefaultFormatterFactory<T> {
    pub default: Rc<dyn AbstractFormatter<T>>,
    pub display: Option<Rc<dyn AbstractFormatter<T>>>,
    pub edit: Option<Rc<dyn AbstractFormatter<T>>>,
    pub null: Option<Rc<dyn AbstractFormatter<T>>>,
}
impl<T> DefaultFormatterFactory<T> {
    pub fn new(default: Rc<dyn AbstractFormatter<T>>) -> Self {
        Self {
            default,
            display: None,
            edit: None,
            null: None,
        }
    }
    pub fn formatter(&self, focused: bool, null: bool) -> Rc<dyn AbstractFormatter<T>> {
        choose_formatter(
            null,
            || Ok::<_, std::convert::Infallible>(focused),
            |i| {
                Ok(match i {
                    3 => self.null.clone(),
                    2 => self.edit.clone(),
                    1 => self.display.clone(),
                    _ => Some(self.default.clone()),
                })
            },
        )
        .unwrap()
        .unwrap()
    }
}
pub fn valid_focus_behavior(behavior: i32) -> i32 {
    i32::from((0..=3).contains(&behavior))
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusLostBehavior {
    Commit,
    #[default]
    CommitOrRevert,
    Revert,
    Persist,
}
pub struct JFormattedTextField<T> {
    pub field: JTextField,
    pub factory: DefaultFormatterFactory<T>,
    pub behavior: FocusLostBehavior,
    value: Option<T>,
    focused: bool,
    edited: bool,
    valid: bool,
    formatter: Rc<dyn AbstractFormatter<T>>,
    pub changes: EventListenerList<()>,
}
impl<T> JFormattedTextField<T> {
    pub fn new(factory: DefaultFormatterFactory<T>, value: Option<T>) -> Self {
        let formatter = factory.formatter(false, value.is_none());
        let mut field = Self {
            factory,
            value,
            formatter,
            field: Default::default(),
            behavior: Default::default(),
            focused: false,
            edited: false,
            valid: true,
            changes: Default::default(),
        };
        field.reformat();
        field
    }
    pub fn set_formatter_factory(&mut self, factory: DefaultFormatterFactory<T>) {
        self.factory = factory;
        self.reformat()
    }
    pub fn formatter(&self) -> Rc<dyn AbstractFormatter<T>> {
        self.formatter.clone()
    }
    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }
    pub fn edit_valid(&self) -> bool {
        self.valid
    }
    pub fn set_value(&mut self, value: Option<T>) {
        self.value = value;
        self.reformat();
        self.changes.fire(())
    }
    pub fn edit(&mut self, text: &[u16]) {
        self.field.text.set_text(text);
        self.edited = true;
        self.valid = self.formatter.string_to_value(text).is_ok()
    }
    pub fn replace_selection(&mut self, input: &[u16]) -> bool {
        self.replace_range(self.field.text.caret.selection(), input)
    }
    pub fn navigable(&self, offset: usize) -> bool {
        self.formatter.navigable(offset)
    }
    pub fn delete_range(&mut self, mut range: std::ops::Range<usize>) -> bool {
        if range.end > self.field.text.text().len() || range.is_empty() {
            return false;
        }
        if range.len() == 1 && self.field.text.selection_start() != range.start {
            let start = self.formatter.backspace_offset(range.start);
            range = start..start + 1;
        }
        self.replace_range(range, &[])
    }
    pub(crate) fn replace_range(&mut self, range: std::ops::Range<usize>, input: &[u16]) -> bool {
        let c = &mut self.field.text;
        if !c.editable || !c.enabled {
            return false;
        }
        let Ok(edit) = self.formatter.filter_edit(c.text(), range, input) else {
            return false;
        };
        if edit.caret > edit.text.len()
            || edit.selection_end.is_some_and(|end| end > edit.text.len())
        {
            return false;
        }
        let old = c.text();
        let first = old
            .iter()
            .zip(&edit.text)
            .take_while(|(a, b)| a == b)
            .count();
        let tail = old[first..]
            .iter()
            .rev()
            .zip(edit.text[first..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        c.select(first as i32, (old.len() - tail) as i32);
        if c.replace_selection(&edit.text[first..edit.text.len() - tail])
            .is_err()
        {
            return false;
        }
        c.select(
            edit.caret as i32,
            edit.selection_end.unwrap_or(edit.caret) as i32,
        );
        self.edited = true;
        let parsed = self.formatter.string_to_value(c.text());
        self.valid = parsed.is_ok();
        if self.formatter.commits_on_valid_edit()
            && let Ok(value) = parsed
        {
            self.value = Some(value);
            self.edited = false;
            self.changes.fire(());
        }
        true
    }
    pub fn commit_edit(&mut self) -> Result<(), ParseException> {
        let parsed = self.formatter.string_to_value(self.field.text.text())?;
        self.value = Some(parsed);
        self.valid = true;
        self.edited = false;
        self.changes.fire(());
        Ok(())
    }
    fn reformat(&mut self) {
        self.formatter = self.factory.formatter(self.focused, self.value.is_none());
        let text = self.formatter.value_to_string(self.value.as_ref());
        self.valid = text.is_ok();
        let display = text.unwrap_or_default();
        if self.field.text.text() != display {
            self.field.text.set_text(&display);
        }
        self.edited = false;
    }
    pub fn focus_changed(&mut self, focused: bool) {
        if self.focused == focused {
            return;
        }
        self.focused = focused;
        if !self.edited {
            self.reformat();
            return;
        }
        if focused {
            return;
        }
        use FocusLostBehavior::*;
        match self.behavior {
            Persist => return,
            Revert => (),
            Commit | CommitOrRevert => {
                if self.commit_edit().is_err() && self.behavior == Commit {
                    return;
                }
            }
        }
        self.reformat()
    }
}

// Character.isDigit(char) accepts decimal digits, excluding fractions and superscripts.
fn decimal_digit(unit: u16) -> bool {
    decimal_value(unit).is_some()
}

pub(crate) fn decimal_value(unit: u16) -> Option<u16> {
    const ZEROES: &[u16] = &[
        0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
        0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90,
        0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0,
        0xff10,
    ];
    let i = ZEROES.partition_point(|&z| z <= unit);
    let value = unit - ZEROES[i.checked_sub(1)?];
    (value < 10).then_some(value)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormatField {
    Integer,
    Fraction,
    Exponent,
    ExponentSymbol,
    ExponentSign,
    DecimalSeparator,
    GroupingSeparator,
    Sign,
    Percent,
    Permille,
    Currency,
    Calendar(i32),
    Hour1,
    Other,
}
pub struct FormattedValue {
    pub units: Vec<u16>,
    pub fields: Vec<(std::ops::Range<usize>, FormatField)>,
}
impl FormattedValue {
    pub fn fields_at(&self, index: usize) -> impl Iterator<Item = FormatField> + '_ {
        self.fields
            .iter()
            .filter(move |(r, _)| r.contains(&index))
            .map(|(_, f)| *f)
    }
    pub fn field_range(&self, field: FormatField, n: usize) -> Option<std::ops::Range<usize>> {
        self.fields
            .iter()
            .filter(|(_, f)| *f == field)
            .nth(n)
            .map(|(r, _)| r.clone())
    }
}
/// Adapter to java.text.Format's parse and attributed-format operations.
pub trait Format<T> {
    fn parse(&self, text: &[u16]) -> Result<T, ParseException>;
    fn format(&self, value: &T) -> Result<FormattedValue, ParseException>;
}
pub struct InternationalFormatter<T> {
    pub base: DefaultFormatter,
    pub format: Rc<dyn Format<T>>,
    pub minimum: Option<T>,
    pub maximum: Option<T>,
}
/// Consult each Comparable in turn. A failed lower bound must not invoke
/// an application-defined upper bound, even to retrieve it.
pub fn check_formatter_bounds<E>(
    mut compare: impl FnMut(bool) -> Result<Option<i32>, E>,
) -> Result<bool, E> {
    if compare(true)?.is_some_and(|v| v > 0) {
        return Ok(false);
    }
    Ok(!compare(false)?.is_some_and(|v| v < 0))
}
impl<T: PartialOrd> InternationalFormatter<T> {
    pub fn new(format: Rc<dyn Format<T>>) -> Self {
        Self {
            base: DefaultFormatter {
                overwrite_mode: false,
                ..Default::default()
            },
            format,
            minimum: None,
            maximum: None,
        }
    }
    pub fn is_valid_value(&self, value: &T) -> bool {
        self.minimum.as_ref().is_none_or(|v| value >= v)
            && self.maximum.as_ref().is_none_or(|v| value <= v)
    }
    pub fn fields(&self, text: &[u16], index: usize) -> Vec<FormatField> {
        self.string_to_value(text)
            .and_then(|v| self.format.format(&v))
            .map(|v| v.fields_at(index).collect())
            .unwrap_or_default()
    }
    pub fn replace(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        insert: &[u16],
    ) -> Result<Vec<u16>, ParseException> {
        if range.end > text.len() || range.start > range.end {
            return Err(ParseException(range.start));
        }
        let mut edited = text.to_vec();
        edited.splice(range, insert.iter().copied());
        if self.base.allows_invalid {
            return Ok(edited);
        }
        let value = self.string_to_value(&edited)?;
        self.value_to_string(Some(&value))
    }
}
impl<T: PartialOrd> AbstractFormatter<T> for InternationalFormatter<T> {
    fn commits_on_valid_edit(&self) -> bool {
        self.base.commits_on_valid_edit
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        let mut edit = splice(text, range, input, self.base.overwrite_mode)?;
        if !self.base.allows_invalid {
            let value = self.string_to_value(&edit.text)?;
            edit.text = self.value_to_string(Some(&value))?;
            edit.caret = edit.caret.min(edit.text.len());
        }
        Ok(edit)
    }
    fn string_to_value(&self, text: &[u16]) -> Result<T, ParseException> {
        let value = self.format.parse(text)?;
        self.is_valid_value(&value)
            .then_some(value)
            .ok_or(ParseException(0))
    }
    fn value_to_string(&self, v: Option<&T>) -> Result<Vec<u16>, ParseException> {
        v.map_or_else(|| Ok(vec![]), |v| self.format.format(v).map(|f| f.units))
    }
}
pub struct NumberFormatter<T> {
    pub international: InternationalFormatter<T>,
    pub special_characters: Vec<u16>,
    pub minus: u16,
    pub decimal_separator: u16,
}
impl<T: PartialOrd> NumberFormatter<T> {
    pub fn new(format: Rc<dyn Format<T>>) -> Self {
        Self {
            international: InternationalFormatter::new(format),
            special_characters: "$.,-+%‰E∞NaN".encode_utf16().collect(),
            minus: 45,
            decimal_separator: 46,
        }
    }
    pub fn is_legal_insert_text(&self, text: &[u16]) -> bool {
        self.international.base.allows_invalid
            || text.iter().all(|&v| {
                decimal_digit(v)
                    || self.special_characters.contains(&v)
                    || v == self.minus
                    || v == self.decimal_separator
            })
    }
    pub fn is_literal(&self, fields: &[FormatField]) -> bool {
        use FormatField::*;
        fields.iter().all(|f| match f {
            Integer => fields.contains(&GroupingSeparator),
            GroupingSeparator | ExponentSymbol | Percent | Permille | Currency | Sign => true,
            _ => false,
        })
    }
    pub fn toggle_sign(
        &self,
        text: &[u16],
        offset: usize,
        positive: bool,
    ) -> Result<Vec<u16>, ParseException> {
        use FormatField::*;
        let value = self.string_to_value(text)?;
        let formatted = self.international.format.format(&value)?;
        let exponent = formatted
            .fields
            .iter()
            .any(|(r, f)| *f == ExponentSymbol && r.start <= offset);
        let field = if exponent { ExponentSign } else { Sign };
        let mut edited = formatted.units.clone();
        let range = formatted.field_range(field, 0).unwrap_or_else(|| {
            let at = if exponent {
                formatted
                    .field_range(Exponent, 0)
                    .map_or(offset, |r| r.start)
            } else {
                0
            };
            at..at
        });
        if range.end > edited.len() || range.start > range.end {
            return Err(ParseException(offset));
        }
        edited.splice(range, (!positive).then_some(self.minus));
        let result = self.string_to_value(&edited)?;
        self.value_to_string(Some(&result))
    }
}
pub struct DateFormatter<T> {
    pub international: InternationalFormatter<T>,
    calendar_add: Rc<dyn Fn(&T, i32, i32) -> Option<T>>,
}
impl<T: PartialOrd> DateFormatter<T> {
    pub fn new(
        format: Rc<dyn Format<T>>,
        calendar_add: impl Fn(&T, i32, i32) -> Option<T> + 'static,
    ) -> Self {
        Self {
            international: InternationalFormatter::new(format),
            calendar_add: Rc::new(calendar_add),
        }
    }
    pub fn adjust_value(
        &self,
        value: &T,
        offset: usize,
        direction: i32,
    ) -> Result<T, ParseException> {
        let formatted = self.international.format.format(value)?;
        let field = formatted
            .fields_at(offset)
            .find_map(|f| match f {
                FormatField::Hour1 => Some(10),
                FormatField::Calendar(i) if i >= 0 => Some(i),
                _ => None,
            })
            .ok_or(ParseException(offset))?;
        (self.calendar_add)(value, field, direction)
            .filter(|v| self.international.is_valid_value(v))
            .ok_or(ParseException(offset))
    }
}
impl<T: PartialOrd> AbstractFormatter<T> for DateFormatter<T> {
    fn commits_on_valid_edit(&self) -> bool {
        self.international.base.commits_on_valid_edit
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        self.international.filter_edit(text, range, input)
    }
    fn string_to_value(&self, text: &[u16]) -> Result<T, ParseException> {
        self.international.string_to_value(text)
    }
    fn value_to_string(&self, value: Option<&T>) -> Result<Vec<u16>, ParseException> {
        self.international.value_to_string(value)
    }
}
impl<T: PartialOrd> AbstractFormatter<T> for NumberFormatter<T> {
    fn commits_on_valid_edit(&self) -> bool {
        self.international.base.commits_on_valid_edit
    }
    fn filter_edit(
        &self,
        text: &[u16],
        range: std::ops::Range<usize>,
        input: &[u16],
    ) -> Result<FormattedEdit, ParseException> {
        if !self.is_legal_insert_text(input) {
            return Err(ParseException(range.start));
        }
        self.international.filter_edit(text, range, input)
    }
    fn string_to_value(&self, text: &[u16]) -> Result<T, ParseException> {
        self.international.string_to_value(text)
    }
    fn value_to_string(&self, value: Option<&T>) -> Result<Vec<u16>, ParseException> {
        self.international.value_to_string(value)
    }
}
