//! Formatted text fields and UTF-16 mask editing.
use super::components::JTextField;
use crate::EventListenerList;
use std::rc::Rc;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseException(pub usize);
pub trait AbstractFormatter<T> {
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
            Digit if c.is_some_and(|v| v.is_numeric()) => input,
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
            AlphaNumeric if c.is_some_and(char::is_alphanumeric) => input,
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
    fn string_to_value(&self, text: &[u16]) -> Result<Vec<u16>, ParseException> {
        Ok(text.to_vec())
    }
    fn value_to_string(&self, value: Option<&Vec<u16>>) -> Result<Vec<u16>, ParseException> {
        Ok(value.cloned().unwrap_or_default())
    }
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
        if null {
            if let Some(f) = &self.null {
                return f.clone();
            }
        }
        let f = if focused { &self.edit } else { &self.display };
        f.as_ref().unwrap_or(&self.default).clone()
    }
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
        self.field.text.set_text(&text.unwrap_or_default());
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
