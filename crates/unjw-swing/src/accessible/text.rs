use super::*;
use crate::text::{
    editor::{JEditorPane, JTextPane},
    view::WordBreaks,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPart {
    Character,
    Word,
    Sentence,
    Line,
    AttributeRun,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibleTextSequence {
    pub start_index: usize,
    pub end_index: usize,
    pub text: Vec<u16>,
}
pub(super) fn nonempty(r: std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
    (r.start != r.end).then_some(r.start.min(r.end)..r.start.max(r.end))
}
fn sentence(text: &[u16], index: usize) -> std::ops::Range<usize> {
    let mut start = 0;
    for (i, &u) in text.iter().enumerate() {
        if !matches!(u, 10 | 13 | 33 | 46 | 63 | 0x3002 | 0xff01 | 0xff1f) {
            continue;
        }
        let mut end = i + 1;
        while end < text.len() && matches!(text[end], 9 | 32) {
            end += 1
        }
        if u == 46 && end == i + 1 && end < text.len() {
            continue;
        }
        if index < end {
            return start..end;
        }
        start = end;
    }
    start..text.len()
}
pub(super) fn sequence<T: AccessibleText + ?Sized>(
    c: &T,
    part: TextPart,
    index: usize,
    direction: i32,
) -> Option<AccessibleTextSequence> {
    let n = c.character_count();
    if !(-1..=1).contains(&direction) || index > n {
        return None;
    }
    if part == TextPart::Character {
        let start = index.checked_add_signed(direction as isize)?;
        if start >= n {
            return None;
        }
        return Some(AccessibleTextSequence {
            start_index: start,
            end_index: start + 1,
            text: c.text_range(start..start + 1)?,
        });
    }
    if index == n {
        return None;
    }
    let text = c.text_range(0..n)?;
    let span = |i: usize| match part {
        TextPart::Word => WordBreaks::new(&text).span(i),
        TextPart::Sentence => sentence(&text, i),
        TextPart::Line => {
            let start = text[..i]
                .iter()
                .rposition(|&u| u == 10)
                .map_or(0, |p| p + 1);
            let end = text[i..]
                .iter()
                .position(|&u| u == 10)
                .map_or(n, |p| i + p + 1);
            start..end
        }
        TextPart::AttributeRun => c.attribute_run(i),
        TextPart::Character => unreachable!(),
    };
    let mut r = span(index);
    if direction != 0 {
        let next = if direction < 0 {
            r.start.checked_sub(1)?
        } else {
            r.end
        };
        if next >= n {
            return None;
        }
        r = span(next)
    }
    Some(AccessibleTextSequence {
        start_index: r.start,
        end_index: r.end,
        text: text.get(r)?.to_vec(),
    })
}
macro_rules! plain_control {
    ($ty:ty) => {
        impl AccessibleText for $ty {
            fn character_count(&self) -> usize {
                self.text.character_count()
            }
            fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
                self.text.text_range(r)
            }
            fn selection(&self) -> std::ops::Range<usize> {
                self.text.selection()
            }
        }
    };
}
plain_control!(JTextArea);
plain_control!(JTextField);
plain_control!(JEditorPane);
impl AccessibleText for JTextPane {
    fn character_count(&self) -> usize {
        self.document.length()
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        let r = nonempty(r)?;
        if r.end > self.character_count() {
            return None;
        }
        self.document.get_text(r).ok()
    }
    fn selection(&self) -> std::ops::Range<usize> {
        self.caret.selection()
    }
    fn attribute_run(&self, index: usize) -> std::ops::Range<usize> {
        let r = self.document.character_element(index).range.clone();
        r.start..r.end.min(self.character_count())
    }
}

use crate::{
    plaf::basic::EditableControl,
    text::{BadLocation, style::SimpleAttributeSet},
};

/// UTF-16 editing operations used by the accessibility bridge. The clipboard
/// remains with the host, which can reject access before requesting a cut.
pub trait AccessibleEditableText: AccessibleText {
    fn select_text(&mut self, start: i32, end: i32);
    fn insert_text_at_index(&mut self, index: usize, text: &[u16]) -> Result<bool, BadLocation>;
    fn replace_text(&mut self, start: i32, end: i32, text: &[u16]) -> Result<bool, BadLocation>;
    fn delete_text(&mut self, a: usize, b: usize) -> Result<bool, BadLocation>;
    fn cut_text(&mut self, start: i32, end: i32) -> Result<Option<Vec<u16>>, BadLocation>;
    fn paste_text(&mut self, index: i32, text: &[u16]) -> Result<bool, BadLocation>;
    fn set_attributes(&mut self, _range: std::ops::Range<usize>, _: &SimpleAttributeSet) {}
}
impl<T: AccessibleText + EditableControl> AccessibleEditableText for T {
    fn select_text(&mut self, start: i32, end: i32) {
        self.control_mut().select(start, end)
    }
    fn replace_text(&mut self, start: i32, end: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.select_text(start, end);
        self.replace(text)
    }
    fn delete_text(&mut self, a: usize, b: usize) -> Result<bool, BadLocation> {
        if !self.control().enabled || !self.control().editable || a == b {
            return Ok(false);
        }
        if a.max(b) > self.character_count() {
            return Err(BadLocation(a.max(b)));
        }
        self.edit_document_range(a.min(b)..a.max(b), &[])
    }
    fn insert_text_at_index(&mut self, index: usize, text: &[u16]) -> Result<bool, BadLocation> {
        if text.is_empty() {
            return Ok(false);
        }
        self.edit_document_range(index..index, text)
    }
    fn cut_text(&mut self, start: i32, end: i32) -> Result<Option<Vec<u16>>, BadLocation> {
        self.select_text(start, end);
        if !self.allow_copy() || !self.control().enabled || !self.control().editable {
            return Ok(None);
        }
        let Some(text) = self.control().selected_text().map(<[u16]>::to_vec) else {
            return Ok(None);
        };
        Ok(self.replace(&[])?.then_some(text))
    }
    fn paste_text(&mut self, index: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.control_mut().set_caret_position(index)?;
        if !self.control().enabled || !self.control().editable {
            return Ok(false);
        }
        self.replace(text)
    }
}
impl AccessibleEditableText for JTextPane {
    fn insert_text_at_index(&mut self, index: usize, text: &[u16]) -> Result<bool, BadLocation> {
        if text.is_empty() {
            return Ok(false);
        }
        self.document
            .insert_string(index, text, &SimpleAttributeSet::default())?;
        Ok(true)
    }
    fn select_text(&mut self, start: i32, end: i32) {
        self.select(start, end)
    }
    fn replace_text(&mut self, start: i32, end: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.select(start, end);
        self.replace_selection(text)
    }
    fn delete_text(&mut self, a: usize, b: usize) -> Result<bool, BadLocation> {
        if !self.editable || self.component.disabled || a == b {
            return Ok(false);
        }
        self.document.remove(a.min(b)..a.max(b))?;
        Ok(true)
    }
    fn cut_text(&mut self, start: i32, end: i32) -> Result<Option<Vec<u16>>, BadLocation> {
        self.select(start, end);
        let r = self.caret.selection();
        if self.component.disabled || !self.editable || r.is_empty() {
            return Ok(None);
        }
        let data = self.document.get_text(r)?;
        self.replace_selection(&[])?;
        Ok(Some(data))
    }
    fn paste_text(&mut self, index: i32, text: &[u16]) -> Result<bool, BadLocation> {
        self.caret.set_dot(self.document.length(), index)?;
        self.select(index, index);
        if self.component.disabled {
            return Ok(false);
        }
        self.replace_selection(text)
    }
    fn set_attributes(&mut self, range: std::ops::Range<usize>, attrs: &SimpleAttributeSet) {
        self.document.set_character_attributes(range, attrs, true)
    }
}

/// A borrowed link cannot outlive an edit that invalidates the link table.
pub struct AccessibleHyperlink<'a> {
    pane: &'a JEditorPane,
    link: &'a crate::text::editor::HypertextLink,
}
impl AccessibleHyperlink<'_> {
    pub fn range(&self) -> std::ops::Range<usize> {
        self.link.span.clone()
    }
    pub fn anchor(&self) -> &[u16] {
        &self.pane.text.text()[self.range()]
    }
    pub fn action_object(
        &self,
        resolve: impl FnOnce(Option<&str>, &str) -> Option<String>,
    ) -> Option<String> {
        resolve(self.pane.page.as_deref(), &self.link.href)
    }
    pub fn activate(
        &self,
        source: usize,
        action: usize,
        resolve: impl FnOnce(Option<&str>, &str) -> Option<String>,
    ) -> bool {
        if action != 0 {
            return false;
        }
        let Some(url) = self.action_object(resolve) else {
            return false;
        };
        self.pane.hyperlinks.fire(crate::event::HyperlinkEvent {
            source,
            kind: crate::event::HyperlinkEventType::Activated,
            url: Some(url),
            description: None,
            source_element: None,
            input_event: None,
        });
        true
    }
}
pub trait AccessibleHypertext: AccessibleText {
    fn link_count(&self) -> usize;
    fn link_index(&self, index: usize) -> Option<usize>;
    fn link(&self, index: usize) -> Option<AccessibleHyperlink<'_>>;
}
impl AccessibleHypertext for JEditorPane {
    fn link_count(&self) -> usize {
        self.links().len()
    }
    fn link_index(&self, index: usize) -> Option<usize> {
        let links = self.links();
        let i = links
            .partition_point(|l| l.span.start <= index)
            .checked_sub(1)?;
        links[i].span.contains(&index).then_some(i)
    }
    fn link(&self, index: usize) -> Option<AccessibleHyperlink<'_>> {
        let link = self.links().get(index)?;
        self.text.text().get(link.span.clone())?;
        Some(AccessibleHyperlink { pane: self, link })
    }
}

use crate::text::{editor::visible_html, html::HTMLDocument};

impl JLabel {
    /// Plain labels expose their name only. HTML labels also expose the document.
    pub fn accessible_text(&self) -> Option<&HTMLDocument> {
        self.component.client_property("html")
    }
}
impl AbstractButton {
    pub fn accessible_text(&self) -> Option<&HTMLDocument> {
        self.label.accessible_text()
    }
}
impl AccessibleText for HTMLDocument {
    fn character_count(&self) -> usize {
        visible_html(self).0.len()
    }
    fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
        Some(visible_html(self).0.get(nonempty(r)?)?.to_vec())
    }
    fn selection(&self) -> std::ops::Range<usize> {
        0..0
    }
    fn attribute_run(&self, index: usize) -> std::ops::Range<usize> {
        let (text, offsets) = visible_html(self);
        if index >= text.len() {
            return text.len()..text.len();
        }
        let next = offsets.partition_point(|&i| i <= index);
        let start = offsets[next - 1];
        let end = offsets.get(next).copied().unwrap_or(text.len());
        start..end.min(text.len())
    }
}
/// Map the UTF-16 indices used by AccessibleText to the application's text
/// snapshot. For a password field the caller supplies the echo character.
pub fn indexed_text(
    units: &[u16],
    part: i32,
    index: i32,
    direction: i32,
    echo: Option<u16>,
) -> Option<AccessibleTextSequence> {
    let index = usize::try_from(index).ok()?;
    if let Some(echo) = echo
        && part != 1
    {
        return (direction == 0 && index < units.len()).then(|| AccessibleTextSequence {
            start_index: 0,
            end_index: units.len() - 1,
            text: vec![echo; units.len()],
        });
    }
    struct Snapshot<'a>(&'a [u16]);
    impl AccessibleText for Snapshot<'_> {
        fn character_count(&self) -> usize {
            self.0.len()
        }
        fn selection(&self) -> std::ops::Range<usize> {
            0..0
        }
        fn text_range(&self, r: std::ops::Range<usize>) -> Option<Vec<u16>> {
            Some(self.0.get(r)?.to_vec())
        }
    }
    let part = match part {
        1 => TextPart::Character,
        2 => TextPart::Word,
        3 => TextPart::Sentence,
        4 => TextPart::Line,
        5 => TextPart::AttributeRun,
        _ => return None,
    };
    let mut result = sequence(&Snapshot(units), part, index, direction)?;
    if let Some(ch) = echo {
        result.text.fill(ch);
    }
    Some(result)
}
#[cfg(test)]
mod indexed_tests {
    use super::*;
    #[test]
    fn masks_every_password_query() {
        let text: Vec<_> = "a b".encode_utf16().collect();
        let echo = Some(42);
        assert_eq!(indexed_text(&text, 1, 3, -1, echo).unwrap().text, [42]);
        let word = indexed_text(&text, 2, 2, 0, echo).unwrap();
        assert_eq!(
            (word.start_index, word.end_index, word.text),
            (0, 2, vec![42; 3])
        );
        assert!(indexed_text(&text, 2, 1, 1, echo).is_none());
        assert!(indexed_text(&text, 2, -1, 0, echo).is_none());
    }
}
