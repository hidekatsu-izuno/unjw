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
    input_run: Option<(Range<usize>, SimpleAttributeSet)>,
    caret_listener: crate::ListenerId,
    pub component: crate::controls::JComponent,
    pub document: DefaultStyledDocument,
    pub kit: StyledEditorKit,
    pub caret: DefaultCaret,
    pub editable: bool,
}
impl Default for JTextPane {
    fn default() -> Self {
        Self::new(DefaultStyledDocument::default())
    }
}
impl JTextPane {
    pub fn new(document: DefaultStyledDocument) -> Self {
        let caret = DefaultCaret::default();
        let caret_listener = caret.attach_updates(&document.caret_updates);
        let mut pane = Self {
            component: Default::default(),
            document,
            kit: Default::default(),
            input_run: None,
            caret,
            caret_listener,
            editable: true,
        };
        pane.select(0, 0);
        pane
    }
    pub fn set_document(&mut self, document: DefaultStyledDocument) -> DefaultStyledDocument {
        self.document.caret_updates.remove(&self.caret_listener);
        self.caret_listener = self.caret.attach_updates(&document.caret_updates);
        let old = std::mem::replace(&mut self.document, document);
        self.kit.input_attributes = Default::default();
        self.input_run = None;
        self.select(0, 0);
        self.component.repaint();
        old
    }
    pub fn select(&mut self, start: i32, end: i32) {
        self.caret.select(self.document.length(), start, end);
        self.sync_input_attributes()
    }
    // Document edits can change a run without moving the caret. Keep
    // explicit typing attributes until the underlying run actually changes.
    fn sync_input_attributes(&mut self) {
        let selection = self.caret.selection();
        let start = selection.start;
        let offset = if selection.is_empty()
            && self.document.paragraph_element(start).range.start != start
        {
            start.saturating_sub(1)
        } else {
            start
        };
        let run = self.document.character_element(offset);
        if self
            .input_run
            .as_ref()
            .is_some_and(|(range, attrs)| *range == run.range && *attrs == run.attributes)
        {
            return;
        }
        self.input_run = Some((run.range.clone(), run.attributes.clone()));
        self.kit.update_input_attributes(&self.document, selection)
    }
    pub fn input_attributes(&mut self) -> &mut SimpleAttributeSet {
        self.sync_input_attributes();
        &mut self.kit.input_attributes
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
        self.sync_input_attributes();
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
        self.sync_input_attributes();
        let selection = self.caret.selection();
        if !selection.is_empty() {
            self.document
                .set_character_attributes(selection, attrs, replace);
            self.sync_input_attributes()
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

use super::{
    html::{HTMLDocument, HTMLEditorKit, HTMLWriter, Node},
    rtf::RTFEditorKit,
};
use crate::{
    EventListenerList,
    event::{HyperlinkEvent, HyperlinkEventType},
};
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditorKit {
    #[default]
    Plain,
    Html,
    Rtf,
}
impl EditorKit {
    pub fn for_type(content_type: &str) -> Self {
        match content_type.trim().to_ascii_lowercase().as_str() {
            "text/html" => Self::Html,
            "text/rtf" | "application/rtf" => Self::Rtf,
            _ => Self::Plain,
        }
    }
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Plain => "text/plain",
            Self::Html => "text/html",
            Self::Rtf => "text/rtf",
        }
    }
}
pub enum EditorDocument {
    Text(DefaultEditorKit),
    Html(HTMLDocument),
    Rtf(DefaultStyledDocument),
}
impl Default for EditorDocument {
    fn default() -> Self {
        Self::Text(Default::default())
    }
}
#[derive(Default)]
pub struct JEditorPane {
    pub text: JTextComponent,
    pub charset: Option<String>,
    pub page: Option<String>,
    page_load: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    document: EditorDocument,
    offsets: Vec<usize>,
    link_index: std::cell::OnceCell<Vec<HypertextLink>>,
    pub hyperlinks: EventListenerList<HyperlinkEvent<usize, String, usize, usize>>,
    pub properties: EventListenerList<&'static str>,
}
impl JEditorPane {
    pub const W3C_LENGTH_UNITS: &'static str = "JEditorPane.w3cLengthUnits";
    pub const HONOR_DISPLAY_PROPERTIES: &'static str = "JEditorPane.honorDisplayProperties";
    pub fn editor_kit(&self) -> EditorKit {
        match &self.document {
            EditorDocument::Html(_) => EditorKit::Html,
            EditorDocument::Rtf(_) => EditorKit::Rtf,
            EditorDocument::Text(_) => EditorKit::Plain,
        }
    }
    pub fn document(&self) -> &EditorDocument {
        &self.document
    }
    pub fn content_type(&self) -> &'static str {
        self.editor_kit().content_type()
    }
    pub fn set_content_type(&mut self, mime: &str) {
        let mut parts = mime.split(';');
        let name = parts.next().unwrap_or_default().trim();
        if name.to_ascii_lowercase().starts_with("text/") {
            for param in parts {
                if let Some((key, value)) = param.split_once('=') {
                    if key.trim().eq_ignore_ascii_case("charset") {
                        self.charset = Some(value.trim().trim_matches('"').into())
                    }
                }
            }
        }
        let kit = EditorKit::for_type(name);
        if kit != self.editor_kit() {
            self.set_editor_kit(kit)
        }
    }
    pub fn set_editor_kit(&mut self, kit: EditorKit) {
        self.cancel_page_load();
        self.page = None;
        self.offsets.clear();
        self.link_index.take();
        self.text.set_text(&[]);
        self.document = match kit {
            EditorKit::Plain => EditorDocument::default(),
            EditorKit::Html => EditorDocument::Html(HTMLDocument::default()),
            EditorKit::Rtf => EditorDocument::Rtf(Default::default()),
        };
        self.properties.fire("editorKit")
    }
    fn update_html(&mut self, doc: HTMLDocument) {
        let (units, offsets) = visible_html(&doc);
        self.offsets = offsets;
        self.link_index.take();
        self.text.set_text(&units);
        self.document = EditorDocument::Html(doc)
    }
    pub fn set_text(&mut self, source: &str) -> Result<(), BadLocation> {
        match self.editor_kit() {
            EditorKit::Plain => {
                let (units, line_ending) =
                    DefaultEditorKit::normalize(&source.encode_utf16().collect::<Vec<_>>());
                self.text.set_text(&units);
                self.document = EditorDocument::Text(DefaultEditorKit { line_ending })
            }
            EditorKit::Html => self.update_html(HTMLEditorKit::read(source)),
            EditorKit::Rtf => self.read_rtf(source.as_bytes())?,
        }
        Ok(())
    }
    pub fn read_rtf(&mut self, input: &[u8]) -> Result<(), BadLocation> {
        let document = RTFEditorKit::read(input)?;
        self.text
            .set_text(&document.get_text(0..document.length())?);
        self.offsets.clear();
        self.link_index.take();
        self.document = EditorDocument::Rtf(document);
        Ok(())
    }
    pub fn write(&self) -> Result<Vec<u8>, BadLocation> {
        match &self.document {
            EditorDocument::Text(kit) => Ok(String::from_utf16_lossy(
                &kit.write(self.text.text(), 0..self.text.text().len())?,
            )
            .into_bytes()),
            EditorDocument::Html(doc) => Ok(HTMLWriter::write(doc).into_bytes()),
            EditorDocument::Rtf(doc) => RTFEditorKit::write(doc),
        }
    }
    pub fn scroll_to_reference(&mut self, reference: &str) -> Option<usize> {
        let EditorDocument::Html(doc) = &self.document else {
            return None;
        };
        let index = doc
            .elements("a")
            .filter(|(_, a)| a.get("name").is_some_and(|s| s == reference))
            .map(|(i, _)| i)
            .last()?;
        let pos = self.offsets[index].min(self.text.text().len());
        self.text.set_caret_position(pos as i32).ok()?;
        Some(pos)
    }
    pub fn set_page<E>(
        &mut self,
        url: &str,
        load: impl FnOnce(&str) -> Result<(String, String), E>,
    ) -> Result<(), E> {
        self.cancel_page_load();
        let (resource, reference) = url
            .split_once('#')
            .map_or((url, None), |(r, f)| (r, Some(f)));
        if self
            .page
            .as_deref()
            .map(|s| s.split('#').next().unwrap_or_default())
            != Some(resource)
        {
            let (mime, source) = load(resource)?;
            self.set_content_type(&mime);
            self.set_text(&source)
                .expect("fresh document starts at offset zero");
            if let EditorDocument::Html(doc) = &mut self.document {
                doc.set_document_url(Some(resource.into()))
            }
        }
        let changed = self.page.as_deref() != Some(url);
        self.page = Some(url.into());
        if let Some(reference) = reference {
            self.scroll_to_reference(reference);
        }
        if changed {
            self.properties.fire("page");
        }
        Ok(())
    }
    pub fn hyperlink(
        &self,
        source: usize,
        index: usize,
        kind: HyperlinkEventType,
        input_event: Option<usize>,
        resolve: impl FnOnce(Option<&str>, &str) -> Option<String>,
    ) -> bool {
        let EditorDocument::Html(doc) = &self.document else {
            return false;
        };
        let Some((tag, attrs)) = doc.nodes().get(index).and_then(Node::element) else {
            return false;
        };
        let Some(href) = attrs.get("href") else {
            return false;
        };
        if tag.0 != "a" {
            return false;
        }
        self.hyperlinks.fire(HyperlinkEvent {
            source,
            kind,
            url: resolve(doc.base.as_deref(), href),
            description: Some(href.clone()),
            source_element: Some(index),
            input_event,
        });
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedCharSetException {
    pub char_set_spec: String,
    pub key_equals_char_set: bool,
}
impl std::fmt::Display for ChangedCharSetException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.char_set_spec)
    }
}
impl std::error::Error for ChangedCharSetException {}
#[derive(Clone)]
pub struct TextAction {
    pub name: String,
    pub perform: Rc<dyn Fn(&mut JTextComponent)>,
}
impl TextAction {
    pub fn invoke(
        &self,
        source: Option<&mut JTextComponent>,
        focused: Option<&mut JTextComponent>,
    ) {
        if let Some(c) = source.or(focused) {
            (self.perform)(c)
        }
    }
    pub fn augment_list(first: &[Self], second: &[Self]) -> Vec<Self> {
        let mut actions = std::collections::BTreeMap::new();
        for a in first.iter().chain(second) {
            actions.insert(&a.name, a.clone());
        }
        actions.into_values().collect()
    }
}
pub type DefaultTextUI<'a> = crate::plaf::basic::BasicTextUI<'a>;

impl JEditorPane {
    pub(crate) fn edit_range(
        &mut self,
        range: std::ops::Range<usize>,
        units: &[u16],
    ) -> Result<(), BadLocation> {
        if range.start > range.end || range.end > self.text.text().len() {
            return Err(BadLocation(range.end));
        }
        match &mut self.document {
            EditorDocument::Text(_) => {}
            EditorDocument::Rtf(doc) => {
                doc.remove(range.clone())?;
                doc.insert_string(range.start, units, &SimpleAttributeSet::default())?;
            }
            EditorDocument::Html(doc) => {
                let mark = self.text.caret.mark() as usize;
                let dot = self.text.caret.dot() as usize;
                let mut doc = std::mem::take(doc);
                let before = self.text.text().len();
                doc.replace_visible_text(&self.offsets, self.text.text(), range.clone(), units);
                self.update_html(doc);
                let after = self.text.text().len();
                let shift = |i: usize| {
                    if i < range.start {
                        i
                    } else {
                        after.saturating_sub(before - i.max(range.end))
                    }
                    .min(after) as i32
                };
                self.text.set_caret_position(shift(mark))?;
                return self.text.move_caret_position(shift(dot));
            }
        }
        self.text.document.remove(range.start, range.len())?;
        self.text.document.insert(range.start, units)?;
        Ok(())
    }
    pub fn replace_selection(&mut self, units: &[u16]) -> Result<(), BadLocation> {
        let range = self.text.selection_start()..self.text.selection_end();
        if range.is_empty() && units.is_empty() {
            return Ok(());
        }
        match &mut self.document {
            EditorDocument::Text(_) => self.text.replace_selection(units),
            EditorDocument::Rtf(doc) => {
                let attrs = doc
                    .character_element(range.start.saturating_sub(1))
                    .attributes
                    .clone();
                doc.remove(range.clone())?;
                doc.insert_string(range.start, units, &attrs)?;
                self.text.replace_selection(units)
            }
            EditorDocument::Html(doc) => {
                let mut doc = std::mem::take(doc);
                doc.replace_visible_text(&self.offsets, self.text.text(), range.clone(), units);
                self.update_html(doc);
                let end = (range.start + units.len()).min(self.text.text().len());
                self.text.set_caret_position(end as i32)
            }
        }
    }
    fn edit_html(&mut self, change: impl FnOnce(&mut HTMLDocument) -> bool) -> bool {
        let EditorDocument::Html(doc) = &mut self.document else {
            return false;
        };
        if !change(doc) {
            return false;
        }
        let doc = std::mem::take(doc);
        let mark = self.text.caret.mark();
        let dot = self.text.caret.dot();
        self.update_html(doc);
        let n = self.text.text().len() as i32;
        let _ = self.text.set_caret_position(mark.min(n));
        let _ = self.text.move_caret_position(dot.min(n));
        true
    }
    pub fn undo_html(&mut self) -> bool {
        self.edit_html(HTMLDocument::undo)
    }
    pub fn redo_html(&mut self) -> bool {
        self.edit_html(HTMLDocument::redo)
    }
    pub fn navigate_frame(&mut self, event: &super::html::views::HTMLFrameHyperlinkEvent) -> bool {
        self.edit_html(|doc| doc.process_html_frame_hyperlink_event(event))
    }
    pub fn insert_html(
        &mut self,
        index: usize,
        where_: super::html::Insertion,
        html: &str,
    ) -> bool {
        self.edit_html(|doc| doc.insert_html(index, where_, html))
    }
}

impl JTextPane {
    /// Named StyledEditorKit actions affect both the current selection
    /// and the attributes used by the next typed character.
    pub fn perform_style_action(&mut self, name: &str) -> Result<bool, BadLocation> {
        use StyleConstants::*;
        if self.component.disabled {
            return Ok(false);
        }
        self.sync_input_attributes();
        let mut attrs = SimpleAttributeSet::default();
        match name {
            "insert-break" => {
                if !self.editable {
                    return Ok(false);
                }
                let saved = self.kit.input_attributes.clone();
                self.replace_selection(&[10])?;
                self.kit.input_attributes = saved;
            }
            "left-justify" | "right-justify" | "center-justify" => {
                let alignment = match name {
                    "left-justify" => 0,
                    "center-justify" => 1,
                    _ => 2,
                };
                attrs.add_attribute(Alignment, Value::Int(alignment));
                self.set_paragraph_attributes(&attrs, false);
            }
            _ => {
                let (key, value) = match name {
                    "font-bold" | "font-italic" | "font-underline" => {
                        let key = match name {
                            "font-bold" => Bold,
                            "font-italic" => Italic,
                            _ => Underline,
                        };
                        let old = self.kit.input_attributes.get_attribute(&key)
                            == Some(Value::Bool(true));
                        (key, Value::Bool(!old))
                    }
                    _ if name.starts_with("font-family-") => {
                        let family = &name["font-family-".len()..];
                        if family.is_empty() {
                            return Ok(false);
                        }
                        (FontFamily, Value::Text(family.into()))
                    }
                    _ if name.starts_with("font-size-") => {
                        let Ok(size) = name["font-size-".len()..].parse::<i32>() else {
                            return Ok(false);
                        };
                        if size <= 0 {
                            return Ok(false);
                        }
                        (FontSize, Value::Int(size))
                    }
                    _ => return Ok(false),
                };
                attrs.add_attribute(key, value);
                self.set_character_attributes(&attrs, false);
                if !self.caret.selection().is_empty() {
                    self.kit.input_attributes.add_attributes(&attrs)
                }
            }
        }
        self.component.revalidate();
        self.component.repaint();
        Ok(true)
    }
}

use crate::plaf::basic::{BasicTransferable, TransferData};
use crate::transfer::Transferable;
impl JEditorPane {
    pub fn copy_selection(&self) -> Result<Option<BasicTransferable>, BadLocation> {
        let Some(units) = self.text.selected_text() else {
            return Ok(None);
        };
        let plain = String::from_utf16_lossy(units);
        let range = self.text.selection_start()..self.text.selection_end();
        Ok(Some(match &self.document {
            EditorDocument::Text(_) => BasicTransferable::new(Some(plain), None),
            EditorDocument::Html(doc) => BasicTransferable::new(
                Some(plain),
                Some(doc.fragment(&self.offsets, self.text.text(), range)),
            ),
            EditorDocument::Rtf(doc) => {
                let bytes = super::rtf::RTFGenerator::write(doc, range)?;
                BasicTransferable::with_rtf(plain, String::from_utf8_lossy(&bytes).into_owned())
            }
        }))
    }
    pub fn cut_selection(&mut self) -> Result<Option<BasicTransferable>, BadLocation> {
        if !self.text.enabled || !self.text.editable {
            return Ok(None);
        }
        let data = self.copy_selection()?;
        if data.is_some() {
            self.replace_selection(&[])?
        }
        Ok(data)
    }
    pub fn paste_transfer(
        &mut self,
        source: &impl Transferable<Value = TransferData>,
    ) -> Result<bool, BadLocation> {
        if !self.text.enabled || !self.text.editable {
            return Ok(false);
        }
        let Some((flavor, data)) = transfer_data(source, self.content_type()) else {
            return Ok(false);
        };
        let range = self.text.selection_start()..self.text.selection_end();
        let original = self.text.text().len() - range.len();
        match &mut self.document {
            EditorDocument::Html(doc) if flavor.eq_ignore_ascii_case("text/html") => {
                let Some(units) = transfer_units(data) else {
                    return Ok(false);
                };
                let mut doc = std::mem::take(doc);
                doc.replace_fragment(
                    &self.offsets,
                    self.text.text(),
                    range.clone(),
                    &String::from_utf16_lossy(&units),
                );
                self.update_html(doc);
                let len = self.text.text().len();
                self.text.set_caret_position(
                    (range.start + len.saturating_sub(original)).min(len) as i32,
                )?;
            }
            EditorDocument::Rtf(doc) if flavor.eq_ignore_ascii_case("text/rtf") => {
                // The RTF header determines the byte mapping, including raw
                // bytes in the ANSI and Macintosh character sets.
                let bytes = match data {
                    TransferData::InputStream(bytes) => bytes,
                    TransferData::String(s) => s.into_bytes(),
                    TransferData::Reader(units) => String::from_utf16_lossy(&units).into_bytes(),
                    TransferData::Icon(_) => return Ok(false),
                };
                if range.end > doc.length() {
                    return Err(BadLocation(range.end));
                }
                doc.remove(range.clone())?;
                super::rtf::RTFReader::read(doc, range.start, &bytes)?;
                let end = range.start + doc.length().saturating_sub(original);
                self.text
                    .replace_selection(&doc.get_text(range.start..end)?)?;
            }
            _ => {
                let Some(units) = transfer_units(data) else {
                    return Ok(false);
                };
                self.replace_selection(&DefaultEditorKit::normalize(&units).0)?
            }
        }
        Ok(true)
    }
}

impl JTextPane {
    pub fn copy_selection(&self) -> Result<Option<BasicTransferable>, BadLocation> {
        let selection = self.caret.selection();
        if selection.is_empty() {
            return Ok(None);
        }
        let plain = String::from_utf16_lossy(&self.document.get_text(selection.clone())?);
        if selection.len() == 1 {
            let attrs = &self.document.character_element(selection.start).attributes;
            if let Some(Value::Object(icon)) = attrs.get_attribute(&StyleConstants::Icon) {
                return Ok(Some(BasicTransferable::with_icon(plain, icon)));
            }
        }
        Ok(Some(BasicTransferable::new(Some(plain), None)))
    }
    pub fn cut_selection(&mut self) -> Result<Option<BasicTransferable>, BadLocation> {
        if !self.editable || self.component.disabled {
            return Ok(None);
        }
        let data = self.copy_selection()?;
        if data.is_some() {
            self.replace_selection(&[])?;
        }
        Ok(data)
    }
    pub fn paste_transfer(
        &mut self,
        source: &impl Transferable<Value = TransferData>,
    ) -> Result<bool, BadLocation> {
        if !self.editable || self.component.disabled {
            return Ok(false);
        }
        if source.supported(BasicTransferable::ICON_FLAVOR) {
            if let Ok(TransferData::Icon(id)) = source.data(BasicTransferable::ICON_FLAVOR) {
                self.insert_icon(id)?;
                return Ok(true);
            }
            return Ok(false);
        }
        let Some(units) =
            transfer_data(source, "text/plain").and_then(|(_, data)| transfer_units(data))
        else {
            return Ok(false);
        };
        self.replace_selection(&DefaultEditorKit::normalize(&units).0)
    }
}

fn transfer_data<'a>(
    source: &'a impl Transferable<Value = TransferData>,
    mime: &str,
) -> Option<(&'a str, TransferData)> {
    let Some(flavor) = [
        mime,
        "text/plain",
        "application/x-java-jvm-local-objectref",
        "application/x-java-serialized-object",
    ]
    .iter()
    .find_map(|&mime| {
        source.flavors().iter().find(|f| {
            f.split(';')
                .next()
                .is_some_and(|kind| kind.trim().eq_ignore_ascii_case(mime))
                && (!mime.starts_with("application/") || f.ends_with("java.lang.String"))
        })
    }) else {
        return None;
    };
    Some((flavor.split(';').next()?.trim(), source.data(flavor).ok()?))
}
fn transfer_units(data: TransferData) -> Option<Vec<u16>> {
    let units = match data {
        TransferData::Icon(_) => return None,
        TransferData::String(s) => s.encode_utf16().collect(),
        TransferData::Reader(u) => u,
        TransferData::InputStream(bytes) => {
            if let Some(bytes) = bytes.strip_prefix(&[0xfe, 0xff]) {
                bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_be_bytes([p[0], p[1]]))
                    .collect()
            } else if let Some(bytes) = bytes.strip_prefix(&[0xff, 0xfe]) {
                bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect()
            } else {
                String::from_utf8_lossy(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes))
                    .encode_utf16()
                    .collect()
            }
        }
    };
    Some(units)
}

impl JEditorPane {
    pub fn cancel_page_load(&mut self) {
        if let Some(token) = self.page_load.take() {
            token.store(true, std::sync::atomic::Ordering::Release)
        }
    }
    pub fn loading_page(&self) -> bool {
        self.page_load.is_some()
    }
    /// The host resolves the URL and can observe cancellation while reading
    /// it. The currently displayed document survives a failed load.
    pub fn set_page_async(
        pane: &Rc<std::cell::RefCell<Self>>,
        url: String,
        queue: &crate::dispatch::EventQueue,
        submit: impl FnOnce(Box<dyn FnOnce() + Send>),
        load: impl FnOnce(&str, &std::sync::atomic::AtomicBool) -> std::io::Result<(String, String)>
        + Send
        + 'static,
        finished: impl FnOnce(std::io::Result<()>) + 'static,
    ) {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let resource = url.split('#').next().unwrap_or_default().to_owned();
        let token = Arc::new(AtomicBool::new(false));
        {
            let mut current = pane.borrow_mut();
            current.cancel_page_load();
            if current.page.as_deref().and_then(|p| p.split('#').next()) == Some(resource.as_str())
            {
                let result = current.set_page(&url, |_| unreachable!());
                drop(current);
                finished(result);
                return;
            }
            current.page_load = Some(token.clone());
        }
        let weak = Rc::downgrade(pane);
        let request = token.clone();
        queue.submit(
            submit,
            move || {
                if request.load(Ordering::Acquire) {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                load(&resource, &request)
            },
            move |result| {
                let Some(pane) = weak.upgrade() else { return };
                if token.load(Ordering::Acquire) {
                    finished(Err(std::io::ErrorKind::Interrupted.into()));
                    return;
                }
                let result = result
                    .map_err(|_| std::io::Error::from(std::io::ErrorKind::Interrupted))
                    .and_then(|r| r);
                let result = {
                    let mut pane = pane.borrow_mut();
                    pane.page_load = None;
                    pane.set_page(&url, |_| result)
                };
                finished(result)
            },
        );
    }
}

mod links;
pub use links::{HypertextLink, LinkController, LinkHit};

/// Visible UTF-16 content and the start offset of each HTML node.
pub(crate) fn visible_html(doc: &HTMLDocument) -> (Vec<u16>, Vec<usize>) {
    let mut units = Vec::new();
    let mut offsets = Vec::new();
    let mut hidden = 0usize;
    let mut pre = 0usize;
    // Whitespace collapses only when the next visible character is known.
    // Keep the space with its original text node across inline tags.
    let mut space = None;
    let flush_space =
        |space: &mut Option<usize>, units: &mut Vec<u16>, offsets: &mut Vec<usize>| {
            if let Some(first) = space.take()
                && !units.is_empty()
                && units.last() != Some(&10)
            {
                units.push(32);
                for offset in &mut offsets[first..] {
                    *offset += 1
                }
            }
        };
    for node in doc.nodes() {
        offsets.push(units.len());
        match node {
            Node::Start(tag, _) => {
                if matches!(tag.0.as_str(), "head" | "script" | "style" | "title") {
                    hidden += 1
                }
                if tag.preformatted() {
                    pre += 1
                }
                if hidden == 0 && tag.is_block() && !units.is_empty() && units.last() != Some(&10) {
                    units.push(10);
                    space = None
                }
            }
            Node::End(tag) => {
                if matches!(tag.0.as_str(), "head" | "script" | "style" | "title") {
                    hidden = hidden.saturating_sub(1)
                }
                if tag.preformatted() {
                    pre = pre.saturating_sub(1)
                }
                if hidden == 0 && tag.is_block() && !units.is_empty() && units.last() != Some(&10) {
                    units.push(10);
                    space = None
                }
            }
            Node::Simple(tag, _) if hidden == 0 => {
                if tag.0 == "br" {
                    units.push(10);
                    space = None
                } else if matches!(tag.0.as_str(), "img" | "input" | "hr") {
                    flush_space(&mut space, &mut units, &mut offsets);
                    units.push(32)
                }
            }
            Node::Text(s) if hidden == 0 => {
                if pre > 0 {
                    units.extend(s.encode_utf16());
                    continue;
                }
                for ch in s.chars() {
                    if ch.is_ascii_whitespace() {
                        space.get_or_insert(offsets.len());
                        continue;
                    }
                    flush_space(&mut space, &mut units, &mut offsets);
                    units.extend_from_slice(ch.encode_utf16(&mut [0; 2]))
                }
            }
            _ => (),
        }
    }
    if units.last() == Some(&10) {
        units.pop();
    }
    (units, offsets)
}
pub mod stream;
