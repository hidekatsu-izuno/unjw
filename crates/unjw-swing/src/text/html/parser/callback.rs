//! DocumentParser callback stream. Positions refer to the original UTF-16
//! source, including line terminators which collapse in ordinary text.
use super::{DocumentParser, HTML32};
use crate::text::html::{Attributes, Node, ParserCallback};

#[derive(Debug)]
pub enum Event {
    Start(String, Attributes, bool),
    End(String),
    Simple(String, Attributes),
    Text(String),
    Comment(String),
    Error(String),
    Charset(String, bool),
    Eol(&'static str),
}
#[derive(Default)]
struct Document {
    events: Vec<(Event, usize)>,
    html: bool,
    head: bool,
    seen_head: bool,
    body: bool,
    raw: Option<String>,
    pre: bool,
    flow: bool,
}
impl Document {
    /// A pending separator before an inline element is significant, but
    /// the same whitespace at a block boundary is discarded by the parser.
    fn break_flow(&mut self) {
        if !self.pre
            && self.raw.as_deref() != Some("script")
            && let Some((Event::Text(text), _)) = self.events.last_mut()
            && text.ends_with(' ')
        {
            text.pop();
            if text.is_empty() {
                self.events.pop();
            }
        }
        self.flow = false;
    }
    fn start(&mut self, name: &str, attrs: Attributes, implied: bool, pos: usize) {
        self.events
            .push((Event::Start(name.into(), attrs, implied), pos));
        match name {
            "html" => self.html = true,
            "head" => {
                self.seen_head = true;
                self.head = true;
            }
            "body" | "frameset" => self.body = true,
            "pre" | "textarea" => self.pre = true,
            "title" | "style" | "script" => self.raw = Some(name.into()),
            _ => {}
        }
    }
    fn end(&mut self, name: &str, pos: usize) {
        match name {
            "html" => self.html = false,
            "head" => self.head = false,
            "body" | "frameset" => self.body = false,
            "pre" | "textarea" => self.pre = false,
            "title" | "style" | "script" => self.raw = None,
            _ => {}
        }
        self.events.push((Event::End(name.into()), pos));
    }
    fn ensure(&mut self, name: &str, pos: usize) {
        if name == "html" {
            return;
        }
        if !self.html {
            self.start("html", Attributes::new(), true, pos);
        }
        if name == "head" || self.body {
            return;
        }
        if !self.seen_head {
            self.start("head", Attributes::new(), true, pos);
        }
        if self.head
            && (self.raw.is_some()
                || matches!(
                    name,
                    "title" | "base" | "meta" | "style" | "script" | "link" | "isindex"
                ))
        {
            return;
        }
        if self.head {
            self.end("head", pos);
        }
        if !matches!(name, "body" | "frameset") {
            self.start("body", Attributes::new(), true, pos);
        }
    }
}
impl ParserCallback for Document {
    fn handle(&mut self, node: Node, pos: usize) {
        let simple = matches!(node, Node::Simple(..));
        match node {
            Node::Start(t, a) | Node::Simple(t, a) => {
                self.ensure(&t.0, pos);
                if t.breaks_flow() {
                    self.break_flow();
                }
                if !HTML32.elements.contains_key(&t.0) {
                    self.events.push((
                        Event::Error(format!("tag.unrecognized {} ? ?", t.0)),
                        pos + t.0.len() + 2,
                    ));
                    self.events.push((Event::Simple(t.0, a), pos));
                } else if simple {
                    self.events.push((Event::Simple(t.0, a), pos));
                } else {
                    self.start(&t.0, a, false, pos);
                }
            }
            Node::End(t) => {
                if t.breaks_flow() {
                    self.break_flow();
                }
                if t.0 == "html" {
                    if self.body {
                        self.end("body", pos);
                    }
                    if self.head {
                        self.end("head", pos);
                    }
                }
                if !HTML32.elements.contains_key(&t.0) {
                    self.events.push((
                        Event::Error(format!("end.unrecognized {} ? ?", t.0)),
                        pos + t.0.len() + 3,
                    ));
                    self.events.push((
                        Event::Simple(t.0, Attributes::from([("endtag".into(), "true".into())])),
                        pos,
                    ));
                } else {
                    self.end(&t.0, pos);
                }
            }
            Node::Comment(s) => self.events.push((Event::Comment(s), pos)),
            Node::Text(s) => {
                let mut s = s.replace("\r\n", "\n").replace('\r', "\n");
                if !self.pre && self.raw.as_deref() != Some("script") {
                    let mut space = false;
                    let mut text = String::new();
                    for ch in s.chars() {
                        if ch.is_ascii_whitespace() {
                            space = self.flow;
                            continue;
                        }
                        if space {
                            text.push(' ');
                            space = false;
                        }
                        text.push(ch);
                        self.flow = true;
                    }
                    if space {
                        text.push(' ');
                    }
                    s = text;
                }
                if s.is_empty() {
                    return;
                }
                self.ensure("#pcdata", pos);
                let text = if self.raw.as_deref() == Some("script") {
                    Event::Comment(s)
                } else {
                    Event::Text(s)
                };
                self.events.push((text, pos));
            }
        }
    }
}
pub fn events(source: &str, ignore: bool) -> Vec<(Event, usize)> {
    let mut document = Document::default();
    if let Err(change) = DocumentParser::parse(source, &mut document, ignore) {
        document.events.push((
            Event::Charset(change.char_set_spec, change.key_equals_char_set),
            0,
        ));
        return document.events;
    }
    document.break_flow();
    let pos = source.encode_utf16().count().saturating_sub(1);
    if document.body {
        document.end("body", pos);
    }
    if document.head {
        document.end("head", pos);
    }
    if document.html {
        document.end("html", pos);
    }
    let crlf = source.matches("\r\n").count();
    let cr = source.matches('\r').count() - crlf;
    let lf = source.matches('\n').count() - crlf;
    document.events.push((
        Event::Eol(if lf >= crlf.max(cr) {
            "\n"
        } else if crlf >= cr {
            "\r\n"
        } else {
            "\r"
        }),
        0,
    ));
    document.events
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragment_keeps_original_utf16_positions() {
        let list = events("<p>🌿<br>abc</p>\r\n", true);
        assert!(matches!(&list[0],(Event::Start(name,_,true),0)if name=="html"));
        assert!(
            list.iter()
                .any(|item| matches!(item,(Event::Simple(tag,_),5) if tag=="br"))
        );
        assert!(matches!(list.last(), Some((Event::Eol("\r\n"), 0))));
    }
    #[test]
    fn indentation_does_not_add_trailing_spaces() {
        let stream = events(
            "<p>
  hello <b>there</b>
 </p><p>next
</p><pre> x </pre>",
            true,
        );
        let parts = stream
            .iter()
            .filter_map(|(event, _)| {
                if let Event::Text(value) = event {
                    Some(value.as_str())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(parts, ["hello ", "there", "next", " x "]);
    }
    #[test]
    fn charset_stops_delivery_and_can_be_ignored() {
        let html = "<meta http-equiv='charset' content='utf-8'><p>body</p>";
        let strict = events(html, false);
        assert!(matches!(strict.last(),Some((Event::Charset(s,true),_))if s=="utf-8"));
        assert!(
            events(html, true)
                .iter()
                .any(|(ev, _)| matches!(ev,Event::Text(s) if s=="body"))
        );
    }
}
