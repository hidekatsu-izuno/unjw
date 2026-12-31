//! Link navigation uses document UTF-16 positions supplied by the text view.
//! Image coordinates are relative to the image content area.
use super::{EditorDocument, JEditorPane};
use crate::{
    event::{HyperlinkEvent, HyperlinkEventType},
    panes::{Dimension, Point},
    plaf::Bias,
    text::html::{forms::Map, views::HTMLFrameHyperlinkEvent},
};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HypertextLink {
    pub node: usize,
    pub span: Range<usize>,
    pub href: String,
    pub target: String,
}
#[derive(Clone, Copy)]
pub struct LinkHit {
    pub position: usize,
    pub bias: Bias,
    pub image: Option<(Point, Dimension)>,
}
impl LinkHit {
    pub fn new(position: usize) -> Self {
        Self {
            position,
            bias: Bias::Forward,
            image: None,
        }
    }
}
impl JEditorPane {
    pub fn links(&self) -> &[HypertextLink] {
        self.link_index.get_or_init(|| self.collect_links())
    }
    fn collect_links(&self) -> Vec<HypertextLink> {
        let EditorDocument::Html(doc) = &self.document else {
            return vec![];
        };
        let n = self.text.text().len();
        let default = doc
            .elements("base")
            .find_map(|(_, a)| a.get("target"))
            .map_or("_self", String::as_str);
        doc.elements("a")
            .filter_map(|(node, attrs)| {
                let href = attrs.get("href")?.clone();
                let end = doc.range(node)?.end - 1;
                let span = self.offsets[node].min(n)..self.offsets[end].min(n);
                let target = attrs.get("target").map_or(default, String::as_str);
                (!span.is_empty()).then(|| HypertextLink {
                    node,
                    span,
                    href,
                    target: if target.is_empty() {
                        "_self".into()
                    } else {
                        target.into()
                    },
                })
            })
            .collect()
    }
    pub fn link_at(&self, hit: LinkHit) -> Option<HypertextLink> {
        let EditorDocument::Html(doc) = &self.document else {
            return None;
        };
        let pos = hit
            .position
            .saturating_sub(usize::from(hit.bias == Bias::Backward));
        if pos >= self.text.text().len() {
            return None;
        }
        let links = self.links();
        let index = links.partition_point(|link| link.span.start <= pos);
        if let Some(anchor) = index
            .checked_sub(1)
            .and_then(|i| links.get(i))
            .filter(|link| link.span.contains(&pos))
        {
            return Some(anchor.clone());
        }
        let (point, size) = hit.image?;
        let (index, image) = doc.elements("img").find(|(i, _)| self.offsets[*i] == pos)?;
        let name = image.get("usemap")?.strip_prefix('#')?;
        let (map, _) = doc
            .elements("map")
            .find(|(_, a)| a.get("name").is_some_and(|n| n == name))?;
        let range = doc.range(map)?;
        let mut regions = Map::default();
        for (node, attrs) in doc.elements("area") {
            if range.contains(&node) {
                regions.add_area(attrs.clone())
            }
        }
        let attrs = regions.area(point, size)?;
        Some(HypertextLink {
            node: index,
            span: pos..pos + 1,
            href: attrs.get("href")?.clone(),
            target: attrs
                .get("target")
                .cloned()
                .unwrap_or_else(|| "_self".into()),
        })
    }
    pub fn focus_link(&mut self, forward: bool) -> Option<HypertextLink> {
        if self.text.editable || !self.text.enabled {
            return None;
        }
        let links = self.links();
        let p = self.text.caret.dot() as usize;
        let i = if forward {
            links.partition_point(|l| l.span.start <= p)
        } else {
            links.partition_point(|l| l.span.start < p).checked_sub(1)?
        };
        let next = links.get(i)?.clone();
        self.text.set_caret_position(next.span.start as i32).ok()?;
        Some(next)
    }
}
#[derive(Default)]
pub struct LinkController {
    current: Option<HypertextLink>,
    pub source: usize,
    pub frame: bool,
    pub frame_events: crate::EventListenerList<HTMLFrameHyperlinkEvent>,
}
impl LinkController {
    fn fire(
        &self,
        pane: &JEditorPane,
        link: &HypertextLink,
        kind: HyperlinkEventType,
        event: Option<usize>,
        resolve: &mut impl FnMut(Option<&str>, &str) -> Option<String>,
    ) {
        let EditorDocument::Html(doc) = &pane.document else {
            return;
        };
        let url = resolve(doc.base.as_deref(), &link.href);
        if self.frame
            && kind == HyperlinkEventType::Activated
            && let Some(url) = url.as_ref()
        {
            self.frame_events.fire(HTMLFrameHyperlinkEvent {
                url: url.clone(),
                description: link.href.clone(),
                source_element: link.node,
                target: link.target.clone(),
            });
            return;
        }
        pane.hyperlinks.fire(HyperlinkEvent {
            source: self.source,
            kind,
            url,
            description: Some(link.href.clone()),
            source_element: Some(link.node),
            input_event: event,
        });
    }
    /// Returns whether the host should display the link cursor.
    pub fn mouse_moved(
        &mut self,
        pane: &JEditorPane,
        hit: Option<LinkHit>,
        event: usize,
        mut resolve: impl FnMut(Option<&str>, &str) -> Option<String>,
    ) -> bool {
        if !pane.text.enabled {
            return self.current.is_some();
        }
        let next = hit
            .filter(|_| !pane.text.editable)
            .and_then(|h| pane.link_at(h));
        if next != self.current {
            if let Some(old) = self.current.take() {
                self.fire(
                    pane,
                    &old,
                    HyperlinkEventType::Exited,
                    Some(event),
                    &mut resolve,
                )
            }
            if let Some(link) = &next {
                self.fire(
                    pane,
                    link,
                    HyperlinkEventType::Entered,
                    Some(event),
                    &mut resolve,
                )
            }
            self.current = next;
        }
        self.current.is_some()
    }
    pub fn activate(
        &self,
        pane: &JEditorPane,
        hit: LinkHit,
        event: Option<usize>,
        mut resolve: impl FnMut(Option<&str>, &str) -> Option<String>,
    ) -> bool {
        if pane.text.editable || !pane.text.enabled {
            return false;
        }
        let Some(link) = pane.link_at(hit) else {
            return false;
        };
        self.fire(
            pane,
            &link,
            HyperlinkEventType::Activated,
            event,
            &mut resolve,
        );
        true
    }
}
