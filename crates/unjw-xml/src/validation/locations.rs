//! Map fastxml's most recent start tag to a Java UTF-16 source location.
use super::super::stax::position::{Positioned, Tracker};
use super::position;
use fastxml::{
    Parser,
    error::{StructuredError, ValidationErrorType},
    event::XmlEvent,
};
use std::sync::Arc;

pub(in super::super) type Point = (i32, i32);

pub(in super::super) type Ids = Arc<[Option<String>; 2]>;

enum Origin {
    Parsed(Arc<str>),
    Original(Option<Ids>),
    Reader([Ids; 2]),
}

pub(in super::super) struct Span {
    pub start: Point,
    pub(in super::super) end: Point,
    parser: Point,
    parent: Option<usize>,
    depth: usize,
    origin: Origin,
}

impl Span {
    pub(in super::super) fn reader(start: Point, ids: Ids, parent: Option<usize>) -> Self {
        Self {
            start,
            end: start,
            parent,
            parser: start,
            depth: 0,
            origin: Origin::Reader([ids.clone(), ids]),
        }
    }
    pub(in super::super) fn finish(&mut self, end: Point, ids: Ids) -> Option<usize> {
        self.end = end;
        if let Origin::Reader(pair) = &mut self.origin {
            pair[1] = ids;
        }
        self.parent
    }
    pub(in super::super) fn ids(&self, closing: bool) -> Option<Ids> {
        match &self.origin {
            Origin::Parsed(_) => None,
            Origin::Original(ids) => ids.clone(),
            Origin::Reader(pair) => Some(pair[usize::from(closing)].clone()),
        }
    }
    fn named(&self, name: &str) -> bool {
        matches!(&self.origin,Origin::Parsed(s) if s.as_ref()==name)
    }
}

// Use the same normalized consume boundary as StAX. Empty tags produce
// both events at the same location, even when written with whitespace.
pub(in super::super) fn track(
    bytes: &[u8],
    spans: &mut Vec<Span>,
    mut accept: impl FnMut(&XmlEvent) -> fastxml::Result<()>,
) -> fastxml::Result<()> {
    let tracker = Tracker::new();
    let mut parent: Option<usize> = None;
    let input = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let tracked = std::str::from_utf8(input).is_ok() && !input.starts_with(b"<\0");
    let parser = if tracked {
        Parser::from_reader(Positioned::new(input, &tracker))
    } else {
        Parser::from(bytes)
    };
    parser.for_each_event(|event| {
        let at = tracker.position(false, true);
        match event {
            XmlEvent::StartElement {
                name, line, column, ..
            } => {
                let parser = position(*line, *column);
                let start = if tracked {
                    (at.line, at.column)
                } else {
                    parser
                };
                let index = spans.len();
                let depth = parent.map_or(0, |id| spans[id].depth + 1);
                spans.push(Span {
                    depth,
                    parser,
                    start,
                    end: start,
                    parent,
                    origin: Origin::Parsed(name.clone()),
                });
                parent = Some(index);
            }
            XmlEvent::EndElement { .. } => {
                if let Some(index) = parent {
                    let span = &mut spans[index];
                    if tracked {
                        span.end = (at.line, at.column);
                    }
                    parent = span.parent;
                }
            }
            _ => {}
        }
        accept(event)
    })
}

pub(super) fn locate(
    error: &StructuredError,
    parsed: &[Span],
    source: &[Span],
) -> (Point, Option<Ids>, usize) {
    use ValidationErrorType::*;
    let point = position(error.line(), error.column());
    let Ok(mut index) = parsed.binary_search_by_key(&point, |s| s.parser) else {
        return (
            if source.is_empty() { point } else { (-1, -1) },
            None,
            usize::MAX,
        );
    };
    let closing = matches!(
        error.error_type,
        InvalidTextContent | MissingRequiredElement | TooFewOccurrences | FacetViolation
    ) || (error.error_type == InvalidContent
        && (error.message.starts_with("invalid content for element")
            || (!source.is_empty()
                && error
                    .message
                    .ends_with(" has element-only content but contains text"))));
    if closing && let Some(name) = &error.node_name {
        // For end-tag checks fastxml has already popped the failing
        // element. Its path denotes the parent while the line and column
        // still identify the last descendant opened. Depth distinguishes
        // recursive declarations whose local names are identical.
        if let Some(path) = error.element_path() {
            let depth = path.split('/').filter(|part| !part.is_empty()).count();
            let mut candidate = index;
            while parsed[candidate].depth > depth {
                let Some(parent) = parsed[candidate].parent else {
                    break;
                };
                candidate = parent;
            }
            if parsed[candidate].named(name) {
                index = candidate;
            }
        }
        while !parsed[index].named(name) {
            let Some(parent) = parsed[index].parent else {
                break;
            };
            index = parent;
        }
    }
    let span = source.get(index).unwrap_or(&parsed[index]);
    (
        if closing { span.end } else { span.start },
        span.ids(closing),
        index,
    )
}

// Capture coordinates before the DTD and entity text are rewritten. An
// entity has its own identifiers, including the all-null internal case.
#[derive(Default)]
pub(in super::super) struct Original {
    pub spans: Vec<Span>,
    parent: Option<usize>,
}

impl Original {
    pub(in super::super) fn tag(&mut self, token: &str, at: Point, ids: &Option<Ids>) {
        if token.starts_with("<?") || token.starts_with("<!") {
            return;
        }
        if token.starts_with("</") {
            if let Some(index) = self.parent {
                let span = &mut self.spans[index];
                span.end = at;
                self.parent = span.parent;
            }
        } else {
            let index = self.spans.len();
            self.spans.push(Span {
                start: at,
                end: at,
                parser: at,
                parent: self.parent,
                depth: 0,
                origin: Origin::Original(ids.clone()),
            });
            if !token.ends_with("/>") {
                self.parent = Some(index);
            }
        }
    }
}
