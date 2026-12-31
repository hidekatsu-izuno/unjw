//! Plain text I/O and styled editing over UTF-16 documents.
use super::{
    BadLocation,
    components::{DefaultCaret, JTextComponent},
    style::*,
    styled::DefaultStyledDocument,
};
use std::{ops::Range, rc::Rc};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    Cr,
    CrLf,
}
impl LineEnding {
    pub fn units(self) -> &'static [u16] {
        match self {
            Self::Lf => &[10],
            Self::Cr => &[13],
            Self::CrLf => &[13, 10],
        }
    }
}
#[derive(Default)]
pub struct DefaultEditorKit {
    pub line_ending: LineEnding,
}
impl DefaultEditorKit {
    pub const END_OF_LINE_STRING_PROPERTY: &'static str = "__EndOfLine__";
    pub fn normalize(units: &[u16]) -> (Vec<u16>, LineEnding) {
        let mut ending = LineEnding::Lf;
        let mut out = Vec::with_capacity(units.len());
        let mut iter = units.iter().copied().peekable();
        while let Some(u) = iter.next() {
            if u == 13 {
                if iter.next_if_eq(&10).is_some() {
                    ending = LineEnding::CrLf
                } else if ending == LineEnding::Lf {
                    ending = LineEnding::Cr
                }
                out.push(10)
            } else {
                out.push(u)
            }
        }
        (out, ending)
    }
    pub fn read(
        &mut self,
        c: &mut JTextComponent,
        pos: usize,
        input: &[u16],
    ) -> Result<(), BadLocation> {
        let empty = c.text().is_empty();
        let (units, ending) = Self::normalize(input);
        c.document.insert(pos, &units)?;
        if empty {
            self.line_ending = ending
        }
        Ok(())
    }
    pub fn write(&self, units: &[u16], range: Range<usize>) -> Result<Vec<u16>, BadLocation> {
        let input = units.get(range.clone()).ok_or(BadLocation(range.start))?;
        let mut output = Vec::with_capacity(input.len());
        for &unit in input {
            if unit == 10 {
                output.extend_from_slice(self.line_ending.units())
            } else {
                output.push(unit)
            }
        }
        Ok(output)
    }
    pub fn delete_character(c: &mut JTextComponent, backward: bool) -> Result<bool, BadLocation> {
        if !c.enabled || !c.editable {
            return Ok(false);
        }
        let mut range = c.caret.selection();
        let units = c.text();
        if range.is_empty() {
            if backward {
                if range.start == 0 {
                    return Ok(false);
                }
                range.start -= 1;
                if range.start > 0
                    && (0xdc00..=0xdfff).contains(&units[range.start])
                    && (0xd800..=0xdbff).contains(&units[range.start - 1])
                {
                    range.start -= 1
                }
            } else {
                if range.end == units.len() {
                    return Ok(false);
                }
                range.end += 1;
                if range.end < units.len()
                    && (0xd800..=0xdbff).contains(&units[range.end - 1])
                    && (0xdc00..=0xdfff).contains(&units[range.end])
                {
                    range.end += 1
                }
            }
            c.select(range.start as i32, range.end as i32)
        }
        c.replace_selection(&[])?;
        Ok(true)
    }
}
#[derive(Default)]
pub struct StyledEditorKit {
    pub input_attributes: SimpleAttributeSet,
}
impl StyledEditorKit {
    pub fn update_input_attributes(
        &mut self,
        doc: &DefaultStyledDocument,
        selection: Range<usize>,
    ) {
        let pos = selection.start;
        let at = if selection.is_empty() && pos != doc.paragraph_element(pos).range.start {
            pos.saturating_sub(1)
        } else {
            pos
        };
        let run = doc.character_element(at);
        if run.attributes.attribute_count() == 0
            && run.range.len() == 1
            && run.range.end > doc.length()
        {
            return;
        }
        self.input_attributes = run.attributes.clone();
        for key in [
            StyleConstants::Component,
            StyleConstants::Icon,
            StyleConstants::ElementName,
            StyleConstants::ComposedText,
        ] {
            self.input_attributes.remove_attribute(&key)
        }
    }
}
pub struct JTextPane {
    pub document: DefaultStyledDocument,
    pub kit: StyledEditorKit,
    pub caret: DefaultCaret,
    pub editable: bool,
}
impl Default for JTextPane {
    fn default() -> Self {
        Self {
            document: Default::default(),
            kit: Default::default(),
            caret: Default::default(),
            editable: true,
        }
    }
}
impl JTextPane {
    pub fn select(&mut self, start: i32, end: i32) {
        self.caret.select(self.document.length(), start, end);
        self.kit
            .update_input_attributes(&self.document, self.caret.selection())
    }
    fn replace(
        &mut self,
        text: &[u16],
        attributes: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        let selection = self.caret.selection();
        let start = selection.start;
        self.document.remove(selection)?;
        self.document.insert_string(start, text, attributes)?;
        let end = (start + text.len()) as i32;
        self.select(end, end);
        Ok(())
    }
    pub fn replace_selection(&mut self, text: &[u16]) -> Result<bool, BadLocation> {
        if !self.editable {
            return Ok(false);
        }
        self.replace(text, &self.kit.input_attributes.clone())?;
        Ok(true)
    }
    fn insert_object(&mut self, key: StyleConstants, id: usize) -> Result<(), BadLocation> {
        let mut attributes = SimpleAttributeSet::default();
        attributes.set_object(key, id);
        self.replace(&[32], &attributes)?;
        self.kit.input_attributes = Default::default();
        Ok(())
    }
    pub fn insert_icon(&mut self, id: usize) -> Result<(), BadLocation> {
        self.insert_object(StyleConstants::Icon, id)
    }
    pub fn insert_component(&mut self, id: usize) -> Result<(), BadLocation> {
        self.insert_object(StyleConstants::Component, id)
    }
    pub fn set_character_attributes(&mut self, attrs: &SimpleAttributeSet, replace: bool) {
        let selection = self.caret.selection();
        if !selection.is_empty() {
            self.document
                .set_character_attributes(selection, attrs, replace)
        } else if replace {
            self.kit.input_attributes = attrs.clone()
        } else {
            self.kit.input_attributes.add_attributes(attrs)
        }
    }
    pub fn set_paragraph_attributes(&mut self, attrs: &SimpleAttributeSet, replace: bool) {
        self.document
            .set_paragraph_attributes(self.caret.selection(), attrs, replace)
    }
    pub fn set_logical_style(&mut self, style: Option<Rc<Style>>) {
        self.document
            .set_logical_style(self.caret.dot() as usize, style)
    }
    pub fn logical_style(&self) -> Option<Rc<Style>> {
        self.document.logical_style(self.caret.dot() as usize)
    }
}
