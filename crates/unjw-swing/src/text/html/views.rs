use super::{Attributes, HTML, css::CSS};
use crate::{
    Rectangle as Rect,
    border::{Graphics, Insets},
    panes::Dimension,
};
#[derive(Clone, Copy)]
enum Track {
    Fixed(i32),
    Percent(i32),
    Relative(i32),
}
pub struct FrameSetView {
    tracks: Vec<Track>,
    pub vertical: bool,
}
impl FrameSetView {
    pub fn new(spec: &str, count: usize, vertical: bool) -> Option<Self> {
        let mut tracks = vec![];
        for token in spec.split(',').map(str::trim).filter(|v| !v.is_empty()) {
            let v = token.to_ascii_lowercase();
            let number = |s: &str| s.trim().parse::<i32>().ok().filter(|&i| i >= 0);
            tracks.push(if v == "100%" || v == "*" {
                Track::Relative(1)
            } else if let Some(n) = v.strip_suffix('*') {
                Track::Relative(number(n)?)
            } else if v.contains('%') {
                Track::Percent(number(
                    &v.chars().filter(char::is_ascii_digit).collect::<String>(),
                )?)
            } else {
                Track::Fixed(number(v.strip_suffix("px").unwrap_or(&v))?)
            })
        }
        if count > tracks.len() {
            tracks.resize(count, Track::Relative(1))
        }
        Some(Self { tracks, vertical })
    }
    pub fn spans(&self, target: i32) -> Vec<i32> {
        let mut result = vec![0; self.tracks.len()];
        if result.is_empty() || target <= 0 {
            return result;
        }
        let (mut percent, mut relative) = (0i64, 0i64);
        let mut remaining = i64::from(target);
        for (out, &track) in result.iter_mut().zip(&self.tracks) {
            match track {
                Track::Fixed(n) => {
                    *out = n;
                    remaining -= i64::from(n)
                }
                Track::Percent(n) => percent += i64::from(n),
                Track::Relative(n) => relative += i64::from(n),
            }
        }
        let free = remaining;
        for (i, &track) in self.tracks.iter().enumerate() {
            if let Track::Percent(p) = track {
                if p == 0 {
                    continue;
                }
                let p = (i64::from(p) * 100) / percent.max(100);
                result[i] = if free > 0 {
                    (free * p / 100) as i32
                } else {
                    target / result.len() as i32
                };
                remaining -= i64::from(result[i])
            }
        }
        if remaining > 0 && relative > 0 {
            for (out, &track) in result.iter_mut().zip(&self.tracks) {
                if let Track::Relative(n) = track {
                    *out = (remaining * i64::from(n) / relative) as i32
                }
            }
        } else if remaining > 0 {
            let used = i64::from(target) - remaining;
            let n = result.len() as i32;
            remaining = i64::from(target);
            for out in &mut result {
                *out = if used == 0 {
                    target / n
                } else {
                    (i64::from(*out) * i64::from(target) / used) as i32
                };
                remaining -= i64::from(*out)
            }
            for v in result.iter_mut().take(remaining as usize) {
                *v += 1
            }
        }
        result
    }
    pub fn layout(&self, r: Rect) -> Vec<Rect> {
        let mut offset = 0;
        self.spans(if self.vertical { r.height } else { r.width })
            .into_iter()
            .map(|n| {
                let rect = if self.vertical {
                    Rect::new(r.x, r.y + offset, r.width, n)
                } else {
                    Rect::new(r.x + offset, r.y, n, r.height)
                };
                offset = offset.saturating_add(n);
                rect
            })
            .collect()
    }
}

pub struct HRuleView {
    pub margin: Insets,
    pub size: i32,
    pub no_shade: bool,
    pub width: Option<String>,
    pub alignment: f32,
}
impl HRuleView {
    pub fn new(a: &Attributes) -> Self {
        let size = HTML::integer_attribute_value(a, "size", 2);
        let alignment = match a.get("align").map(String::as_str) {
            Some("left") => 0.,
            Some("right") => 1.,
            _ => 0.5,
        };
        Self {
            margin: Insets::default(),
            size: if size <= 0 { 2 } else { size },
            no_shade: a.contains_key("noshade"),
            width: a.get("width").cloned(),
            alignment,
        }
    }
    pub fn preferred_height(&self) -> i32 {
        self.size + 6 + self.margin.top + self.margin.bottom
    }
    pub fn paint(&self, g: &mut dyn Graphics, r: Rect, bg: Option<u32>) {
        let inner = self.margin.interior(r);
        let width = self
            .width
            .as_deref()
            .and_then(|v| CSS::length(v, inner.width as f32, 12., false))
            .map_or(inner.width, |n| n as i32);
        let x = inner.x + ((inner.width - width) as f32 * self.alignment) as i32;
        let y = inner.y + 3;
        let h = inner.height - 6;
        if self.no_shade {
            g.fill(0xff000000, Rect::new(x, y, width, h));
            return;
        }
        let light = if bg.unwrap_or(0xffffffff) == 0xffffffff {
            0xffc0c0c0
        } else {
            0xffffffff
        };
        let u = x + width - 1;
        let v = y + h - 1;
        g.line(light, u, y, u, v);
        g.line(light, x, v, u, v);
        g.line(0xff404040, x, y, u, y);
        g.line(0xff404040, x, y, x, v)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HTMLFrameHyperlinkEvent {
    pub url: String,
    pub description: String,
    pub target: String,
    pub source_element: usize,
}
pub struct FrameView {
    pub name: Option<String>,
    pub source: Option<String>,
    pub margin: Dimension,
    pub border: bool,
    pub scroll: Option<bool>,
}
impl FrameView {
    pub fn new(a: &Attributes) -> Self {
        Self {
            name: a.get("name").cloned(),
            source: a.get("src").cloned(),
            margin: Dimension::new(
                HTML::integer_attribute_value(a, "marginwidth", -1),
                HTML::integer_attribute_value(a, "marginheight", -1),
            ),
            border: !a
                .get("frameborder")
                .is_some_and(|s| s == "0" || s.eq_ignore_ascii_case("no")),
            scroll: match a
                .get("scrolling")
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("yes") => Some(true),
                Some("no") => Some(false),
                _ => None,
            },
        }
    }
    pub fn navigate(&mut self, event: &HTMLFrameHyperlinkEvent, same: bool) -> bool {
        if event.target == "_self" && same || self.name.as_ref() == Some(&event.target) {
            self.source = Some(event.url.clone());
            true
        } else {
            false
        }
    }
}

use crate::{
    panes::Point,
    plaf::Bias,
    text::{
        BadLocation,
        view::{BoxView, GlyphView, IconView, Metrics, View},
    },
};
use std::ops::Range;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageView {
    pub attributes: Attributes,
    pub image: Option<usize>,
    pub intrinsic: Option<Dimension>,
    pub hyperlink: bool,
    pub border_color: u32,
    pub missing_icon: Option<usize>,
    pub alt_size: Dimension,
    pub loads_synchronously: bool,
}
impl ImageView {
    pub fn new(attributes: Attributes) -> Self {
        Self {
            attributes,
            image: None,
            intrinsic: None,
            hyperlink: false,
            border_color: 0xff000000,
            missing_icon: None,
            alt_size: Dimension::default(),
            loads_synchronously: false,
        }
    }
    pub fn alt_text(&self) -> Option<&str> {
        self.attributes.get("alt").map(String::as_str)
    }
    pub fn source(&self) -> Option<&str> {
        self.attributes.get("src").map(String::as_str)
    }
    pub fn alignment(&self) -> f32 {
        match self
            .attributes
            .get("align")
            .map(|v| v.to_ascii_lowercase())
            .as_deref()
        {
            Some("top") => 0.,
            Some("middle") => 0.5,
            _ => 1.,
        }
    }
    fn attr(&self, key: &str, fallback: i32) -> i32 {
        HTML::integer_attribute_value(&self.attributes, key, fallback)
    }
    pub fn border(&self) -> i32 {
        self.attr("border", if self.hyperlink { 2 } else { 0 })
            .max(0)
    }
    pub fn insets(&self) -> Insets {
        let x = self.attr("hspace", 0).max(0) + self.border();
        let y = self.attr("vspace", 0).max(0) + self.border();
        Insets {
            left: x,
            right: x,
            top: y,
            bottom: y,
        }
    }
    pub fn dimensions(&self) -> Dimension {
        let d = self.intrinsic.unwrap_or(Dimension::new(38, 38));
        let (w, h) = (self.attr("width", -1), self.attr("height", -1));
        let scale = |n: i32, num: i32, den: i32| {
            (f64::from(num) / f64::from(den.max(1)) * f64::from(n)) as i32
        };
        match (w >= 0, h >= 0) {
            (true, true) => Dimension::new(w, h),
            (true, false) => Dimension::new(w, scale(d.height, w, d.width)),
            (false, true) => Dimension::new(scale(d.width, h, d.height), h),
            _ => d,
        }
    }
    pub fn update(&mut self, image: Option<usize>, size: Option<Dimension>) -> bool {
        let old = self.preferred_size();
        self.image = image;
        self.intrinsic = size;
        old != self.preferred_size()
    }
}
impl View for ImageView {
    fn preferred_size(&self) -> Dimension {
        let mut d = self.dimensions();
        if self.image.is_none() && self.alt_text().is_some() {
            if self.attr("width", -1) < 0 {
                d.width += self.alt_size.width
            }
            if self.attr("height", -1) < 0 {
                d.height = d.height.max(self.alt_size.height)
            }
        }
        let i = self.insets();
        Dimension::new(d.width + i.left + i.right, d.height + i.top + i.bottom)
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        IconView {
            icon: 0,
            size: self.dimensions(),
        }
        .model_to_view(pos, r, bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        IconView {
            icon: 0,
            size: self.dimensions(),
        }
        .view_to_model(p, r)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect, _: Range<usize>, fg: u32, _: u32) {
        let inside = self.insets().interior(r);
        let n = self.border();
        let d = self.dimensions();
        let b = Rect::new(inside.x, inside.y, d.width, d.height);
        if n > 0 {
            g.stroke(
                self.border_color,
                Insets::uniform(-n).interior(b),
                n as f32,
                0,
            )
        }
        if let Some(image) = self.image {
            g.image(image, b, None)
        } else {
            if let Some(id) = self.missing_icon {
                g.tile(id, Rect::new(b.x, b.y, 38, 38), (b.x, b.y))
            }
            if let Some(text) = self.alt_text() {
                if inside.width > 38 {
                    g.label(
                        text,
                        fg,
                        Rect::new(b.x + 38, b.y, inside.width - 38, inside.height),
                    )
                }
            }
        }
    }
}
pub struct EditableView<'a> {
    pub view: Box<dyn View + 'a>,
    pub editable: bool,
}
pub type NoFramesView<'a> = EditableView<'a>;
impl View for EditableView<'_> {
    fn preferred_size(&self) -> Dimension {
        if self.editable {
            self.view.preferred_size()
        } else {
            Dimension::default()
        }
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        self.view.model_to_view(pos, r, bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        self.view.view_to_model(p, r)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect, sel: Range<usize>, fg: u32, selected: u32) {
        if self.editable {
            self.view.paint(g, r, sel, fg, selected)
        }
    }
}
pub struct InlineView<'a> {
    pub glyph: GlyphView<'a>,
    pub nowrap: bool,
    pub color: Option<u32>,
}
impl<'a> InlineView<'a> {
    pub fn new(units: &'a [u16], metrics: &'a dyn Metrics, style: &Attributes) -> Self {
        let mut glyph = GlyphView::new(units, metrics);
        if let Some(decor) = style.get("text-decoration") {
            glyph.underline = decor.contains("underline");
            glyph.strike_through = decor.contains("line-through")
        }
        let align = style.get("vertical-align").map(String::as_str);
        glyph.superscript = align == Some("super");
        glyph.subscript = align == Some("sub");
        glyph.background = style.get("background-color").and_then(|v| CSS::color(v));
        Self {
            glyph,
            nowrap: style.get("white-space").is_some_and(|v| v == "nowrap"),
            color: style.get("color").and_then(|v| CSS::color(v)),
        }
    }
    pub fn break_position(&self, x: i32, width: i32) -> usize {
        if self.nowrap {
            self.glyph.units.len()
        } else {
            self.glyph.break_position(x, width)
        }
    }
}
impl View for InlineView<'_> {
    fn preferred_size(&self) -> Dimension {
        self.glyph.preferred_size()
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        self.glyph.model_to_view(pos, r, bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        self.glyph.view_to_model(p, r)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect, sel: Range<usize>, fg: u32, selected: u32) {
        self.glyph
            .paint(g, r, sel, self.color.unwrap_or(fg), selected)
    }
}
pub struct BRView;
impl BRView {
    pub fn break_weight(horizontal: bool) -> i32 {
        if horizontal { 3000 } else { 0 }
    }
}
pub type ParagraphView<'a> = crate::text::view::ParagraphView<'a>;
pub type TableView<'a> = crate::text::grid::TableView<'a>;

pub struct LineView {
    pub tab_base: i32,
    pub tab_size: i32,
    pub char_width: i32,
}
impl crate::text::view::TabExpander for LineView {
    fn next_tab_stop(&self, x: i32, _: usize) -> i32 {
        let w = self.tab_size * self.char_width;
        if w <= 0 {
            return x + 10;
        }
        ((x - self.tab_base) / w + 1) * w + self.tab_base
    }
}
pub struct ListView;
impl ListView {
    pub fn number(mut index: usize, kind: &str) -> String {
        if index == 0 {
            return "0".to_string();
        }
        let mut text = String::new();
        match kind {
            "A" | "a" | "upper-alpha" | "lower-alpha" => {
                while index > 0 {
                    index -= 1;
                    text.push((b'a' + (index % 26) as u8) as char);
                    index /= 26
                }
                text = text.chars().rev().collect()
            }
            "I" | "i" | "upper-roman" | "lower-roman" if index < 4000 => {
                for (n, s) in [
                    (1000, "m"),
                    (900, "cm"),
                    (500, "d"),
                    (400, "cd"),
                    (100, "c"),
                    (90, "xc"),
                    (50, "l"),
                    (40, "xl"),
                    (10, "x"),
                    (9, "ix"),
                    (5, "v"),
                    (4, "iv"),
                    (1, "i"),
                ] {
                    while index >= n {
                        index -= n;
                        text.push_str(s)
                    }
                }
            }
            _ => return index.to_string(),
        }
        if matches!(kind, "A" | "I" | "upper-alpha" | "upper-roman") {
            text.make_ascii_uppercase()
        }
        text
    }
}

use crate::border::Border;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BorderStyle {
    None,
    Hidden,
    Solid,
    Double,
    Dotted,
    Dashed,
    Groove,
    Ridge,
    Inset,
    Outset,
}
impl BorderStyle {
    pub(super) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "none" => Self::None,
            "hidden" => Self::Hidden,
            "solid" => Self::Solid,
            "double" => Self::Double,
            "dotted" => Self::Dotted,
            "dashed" => Self::Dashed,
            "groove" => Self::Groove,
            "ridge" => Self::Ridge,
            "inset" => Self::Inset,
            "outset" => Self::Outset,
            _ => return None,
        })
    }
}
struct Edge {
    color: u32,
    style: BorderStyle,
    width: i32,
}
pub struct CSSBorder {
    edges: [Edge; 4],
}
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
impl CSSBorder {
    pub fn new(a: &Attributes, em: f32) -> Self {
        let edges = SIDES.map(|side| {
            let mut edge = Edge {
                color: a
                    .get("color")
                    .and_then(|s| CSS::color(s))
                    .unwrap_or(0xff000000),
                style: BorderStyle::None,
                width: 3,
            };
            for key in [
                "border".to_string(),
                format!("border-{side}"),
                format!("border-{side}-style"),
                format!("border-{side}-width"),
                format!("border-{side}-color"),
            ] {
                if let Some(v) = a.get(&key) {
                    for word in super::css::split(v, ' ') {
                        if let Some(style) = BorderStyle::parse(word) {
                            edge.style = style
                        } else if let Some(color) = CSS::color(word) {
                            edge.color = color
                        } else if let Some(n) = match word {
                            "thin" => Some(1.),
                            "medium" => Some(3.),
                            "thick" => Some(5.),
                            _ => CSS::length(word, 0., em, false),
                        } {
                            edge.width = (n as i32).max(0)
                        }
                    }
                }
            }
            if edge.style == BorderStyle::None {
                edge.width = 0
            }
            edge
        });
        Self { edges }
    }
    fn shade(color: u32, light: bool) -> u32 {
        let mut c = color.to_be_bytes();
        for v in &mut c[1..] {
            let n = f64::from(*v);
            *v = if light {
                (n * 0.3 + 178.5) as u8
            } else {
                (n * 0.7) as u8
            }
        }
        u32::from_be_bytes(c)
    }
}
impl Border for CSSBorder {
    fn insets(&self) -> Insets {
        let [top, right, bottom, left] = self.edges.each_ref().map(|e| e.width);
        Insets {
            top,
            right,
            bottom,
            left,
        }
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        use BorderStyle::*;
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        for (i, e) in self.edges.iter().enumerate() {
            if matches!(e.style, None | Hidden) || e.width <= 0 {
                continue;
            }
            let vertical = i % 2 == 1;
            let length = if vertical { r.height } else { r.width };
            let width = e.width.min(if vertical { r.width } else { r.height });
            let inset = |side: usize, k: i32| {
                ((i64::from(self.edges[side % 4].width) * i64::from(k)) / i64::from(width)) as i32
            };
            for k in 0..width {
                let third = (width / 3).max(1);
                if e.style == Double && k >= third && k < width - third {
                    continue;
                }
                let a = inset(i + 3, k);
                let b = length - inset(i + 1, k);
                let point = |p| match i {
                    0 => (r.x + p, r.y + k),
                    1 => (r.x + r.width - 1 - k, r.y + p),
                    2 => (r.x + r.width - 1 - p, r.y + r.height - 1 - k),
                    _ => (r.x + k, r.y + r.height - 1 - p),
                };
                let segment = |start: i32, end: i32, color| (point(start), point(end - 1), color);
                let mut draw = |start, end, color| {
                    if end > start {
                        let ((x, y), (u, v), c) = segment(start, end, color);
                        g.line(c, x, y, u, v)
                    }
                };
                match e.style {
                    Dotted | Dashed => {
                        let n = width.saturating_mul(if e.style == Dotted { 1 } else { 3 });
                        for j in (0..b).step_by(n as usize * 2) {
                            draw(j.max(a), j.saturating_add(n).min(b), e.color)
                        }
                    }
                    Groove | Ridge | Inset | Outset => {
                        let light = matches!(i, 1 | 2)
                            ^ matches!(e.style, Ridge | Outset)
                            ^ (matches!(e.style, Groove | Ridge) && k >= width / 2);
                        draw(a, b, Self::shade(e.color, light))
                    }
                    _ => draw(a, b, e.color),
                }
            }
        }
    }
}
pub struct BlockView<'a> {
    pub content: BoxView<'a>,
    pub border: CSSBorder,
    pub background: Option<u32>,
    pub margin: Insets,
    pub width: Option<i32>,
    pub height: Option<i32>,
}
impl<'a> BlockView<'a> {
    pub fn new(mut content: BoxView<'a>, a: &Attributes, reference: Dimension, em: f32) -> Self {
        let length = |name: &str, n| {
            a.get(name)
                .and_then(|s| CSS::length(s, n as f32, em, false))
                .map(|v| v as i32)
        };
        let edges = |prefix: &str| {
            let [top, right, bottom, left] =
                SIDES.map(|side| length(&format!("{prefix}-{side}"), reference.width).unwrap_or(0));
            Insets {
                top,
                right,
                bottom,
                left,
            }
        };
        let border = CSSBorder::new(a, em);
        let margin = edges("margin");
        content.composite.insets = border.insets() + edges("padding");
        Self {
            content,
            border,
            background: a.get("background-color").and_then(|v| CSS::color(v)),
            margin,
            width: length("width", reference.width),
            height: length("height", reference.height),
        }
    }
}
impl View for BlockView<'_> {
    fn preferred_size(&self) -> Dimension {
        let s = self.content.preferred_size();
        let i = self.margin;
        Dimension::new(
            self.width.unwrap_or(s.width) + i.left + i.right,
            self.height.unwrap_or(s.height) + i.top + i.bottom,
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        self.content
            .model_to_view(pos, self.margin.interior(r), bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        self.content.view_to_model(p, self.margin.interior(r))
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        fg: u32,
        selected: u32,
    ) {
        let area = self.margin.interior(r);
        if let Some(bg) = self.background {
            g.fill(bg, area)
        }
        self.border.paint(g, area);
        self.content.paint(g, area, selection, fg, selected)
    }
}

use super::{HTMLDocument, Node};
pub struct HiddenTagView {
    pub index: usize,
}
impl HiddenTagView {
    pub fn name<'a>(&self, doc: &'a HTMLDocument) -> Option<&'a str> {
        match doc.nodes.get(self.index)? {
            Node::Start(t, _) | Node::End(t) | Node::Simple(t, _) => Some(&t.0),
            _ => None,
        }
    }
    pub fn update(&self, doc: &mut HTMLDocument, name: &str) -> bool {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | ':' | '_'))
        {
            return false;
        }
        let range = match doc.nodes.get(self.index) {
            Some(Node::Start(..)) => {
                let Some(range) = doc.range(self.index) else {
                    return false;
                };
                range
            }
            Some(Node::End(..)) => {
                let mut depth = 0usize;
                let start = doc.nodes[..self.index].iter().rposition(|node| match node {
                    Node::End(_) => {
                        depth += 1;
                        false
                    }
                    Node::Start(..) if depth > 0 => {
                        depth -= 1;
                        false
                    }
                    Node::Start(..) => true,
                    _ => false,
                });
                start.unwrap_or(self.index)..self.index + 1
            }
            Some(Node::Simple(..)) => self.index..self.index + 1,
            _ => return false,
        };
        let mut nodes = doc.nodes[range.clone()].to_vec();
        if let Node::Start(tag, _) | Node::Simple(tag, _) | Node::End(tag) = &mut nodes[0] {
            tag.0 = name.into()
        }
        if let Some(Node::End(tag)) = nodes.last_mut() {
            tag.0 = name.into()
        }
        doc.splice(range, nodes);
        true
    }
}
pub struct CommentView {
    pub index: usize,
}
impl CommentView {
    pub fn text<'a>(&self, doc: &'a HTMLDocument) -> Option<&'a str> {
        if let Node::Comment(s) = doc.nodes.get(self.index)? {
            Some(s)
        } else {
            None
        }
    }
    pub fn update(&self, doc: &mut HTMLDocument, text: String) -> bool {
        if matches!(doc.nodes.get(self.index), Some(Node::Comment(_))) {
            doc.splice(self.index..self.index + 1, vec![Node::Comment(text)]);
            true
        } else {
            false
        }
    }
}
pub struct IsindexView;
impl IsindexView {
    pub fn submit(doc: &HTMLDocument, attributes: &Attributes, text: &str) -> Option<String> {
        let base = attributes.get("action").or(doc.base.as_ref())?;
        Some(format!("{base}?{}", super::forms::encode(text)))
    }
}
pub struct ObjectView;
impl ObjectView {
    pub fn create<T>(
        a: &Attributes,
        factory: impl FnOnce(&str, &Attributes) -> Option<T>,
    ) -> Option<T> {
        factory(a.get("classid")?, a)
    }
}

impl super::HTMLDocument {
    pub fn process_html_frame_hyperlink_event(&mut self, event: &HTMLFrameHyperlinkEvent) -> bool {
        use super::{Node, Tag};
        if event.target == "_parent" {
            if !matches!(self.nodes.get(event.source_element).and_then(Node::element),Some((tag,_)) if tag.0=="frame")
            {
                return false;
            }
            let mut stack = Vec::new();
            for (i, node) in self.nodes[..event.source_element].iter().enumerate() {
                match node {
                    Node::Start(tag, _) if tag.0 == "frameset" => stack.push(i),
                    Node::End(tag) if tag.0 == "frameset" => {
                        stack.pop();
                    }
                    _ => {}
                }
            }
            let Some(parent) = stack.pop().and_then(|index| self.range(index)) else {
                return false;
            };
            self.splice(
                parent,
                vec![Node::Simple(
                    Tag("frame".into()),
                    [("src".into(), event.url.clone())].into(),
                )],
            );
            return true;
        }
        let index = if event.target == "_self" {
            event.source_element
        } else {
            let Some(i) = self
                .elements("frame")
                .find_map(|(i, a)| (a.get("name") == Some(&event.target)).then_some(i))
            else {
                return false;
            };
            i
        };
        let Some(mut node) = self.nodes.get(index).cloned() else {
            return false;
        };
        match &mut node {
            Node::Simple(tag, attrs) | Node::Start(tag, attrs) if tag.0 == "frame" => {
                attrs.insert("src".into(), event.url.clone());
            }
            _ => return false,
        }
        self.splice(index..index + 1, vec![node]);
        true
    }
}
