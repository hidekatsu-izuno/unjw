use super::*;
use crate::text::{
    editor::visible_html,
    html::{
        HTMLDocument, Node,
        css::{CSS, StyleSheet},
    },
};
use crate::text::{html::views::ImageView, view::View};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct LabelStyle {
    pub preformatted: bool,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub foreground: Option<u32>,
    pub background: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub image: Option<Box<ImageView>>,
    pub style: LabelStyle,
    pub text: String,
    pub bounds: Rect,
}

pub(crate) fn layout(
    doc: &HTMLDocument,
    metrics: &dyn FontMetrics,
    available: i32,
) -> (String, Rect, Vec<Run>) {
    let (units, offsets) = visible_html(doc);
    let mut sheet = StyleSheet::basic();
    sheet.remove_style("body");
    sheet.load_document(doc, |_, _| None);
    let mut parents = vec![];
    let mut stack = vec![];
    let mut style = LabelStyle::default();
    let mut fragments: Vec<(String, LabelStyle, Option<Box<ImageView>>)> = vec![];
    for (i, node) in doc.nodes().iter().enumerate() {
        match node {
            Node::Start(tag, attrs) => {
                stack.push(style);
                style.preformatted |= tag.preformatted();
                let css = sheet.cascade(tag, attrs, &parents);
                parents.push((tag, attrs));
                if let Some(color) = css
                    .get("color")
                    .or_else(|| attrs.get("color"))
                    .and_then(|v| CSS::color(v))
                {
                    style.foreground = Some(color)
                }
                if let Some(color) = css.get("background-color").and_then(|v| CSS::color(v)) {
                    style.background = Some(color)
                }
                if let Some(weight) = css.get("font-weight") {
                    style.bold =
                        matches!(weight.as_str(), "bold" | "bolder" | "700" | "800" | "900")
                }
                if let Some(font) = css.get("font-style") {
                    style.italic = matches!(font.as_str(), "italic" | "oblique")
                }
                if let Some(decor) = css.get("text-decoration") {
                    style.underline = decor.contains("underline");
                    style.strike = decor.contains("line-through");
                }
            }
            Node::End(_) => {
                parents.pop();
                style = stack.pop().unwrap_or_default()
            }
            _ => (),
        }
        let end = offsets
            .get(i + 1)
            .copied()
            .unwrap_or(units.len())
            .min(units.len());
        if offsets[i] < end {
            if let Node::Simple(tag, attrs) = node
                && tag.0 == "img"
            {
                let mut image = ImageView::new(attrs.clone());
                image.loads_synchronously = true;
                image.hyperlink = parents
                    .iter()
                    .any(|(t, a)| t.0 == "a" && a.contains_key("href"));
                image.border_color = style.foreground.unwrap_or(0xff000000);
                if let Some((id, d)) = image
                    .source()
                    .and_then(|src| metrics.html_image(doc.base.as_deref(), src))
                {
                    image.update(Some(id), Some(d));
                } else if let Some(alt) = image.alt_text() {
                    image.alt_size = Dimension::new(metrics.width(alt), metrics.height());
                }
                fragments.push((String::new(), style, Some(Box::new(image))));
                continue;
            }
            let text = String::from_utf16_lossy(&units[offsets[i]..end]);
            if let Some((last, previous, None)) = fragments.last_mut()
                && *previous == style
            {
                last.push_str(&text);
            } else {
                fragments.push((text, style, None))
            }
        }
    }
    let mut lines = Lines {
        metrics,
        available,
        runs: vec![],
        first: 0,
        x: 0,
        y: 0,
        width: 0,
        space: None,
    };
    for (text, style, image) in fragments {
        if let Some(image) = image {
            let d = image.preferred_size();
            lines.push(style, "", Some(image), d);
            continue;
        }
        for token in text.split_inclusive(|c| c == '\n' || (!style.preformatted && c == ' ')) {
            let word = if style.preformatted {
                token.trim_end_matches('\n')
            } else {
                token.trim_end_matches([' ', '\n'])
            };
            if !word.is_empty() {
                let d = Dimension::new(metrics.styled_width(word, style), metrics.height());
                lines.push(style, word, None, d);
            }
            if token.ends_with('\n') {
                lines.finish()
            } else if !style.preformatted && token.ends_with(' ') {
                lines.space = Some(style)
            }
        }
    }
    if !units.is_empty() {
        lines.finish()
    }
    (
        String::from_utf16_lossy(&units),
        Rect::new(0, 0, lines.width, lines.y),
        lines.runs,
    )
}

struct Lines<'a> {
    metrics: &'a dyn FontMetrics,
    available: i32,
    runs: Vec<Run>,
    first: usize,
    x: i32,
    y: i32,
    width: i32,
    space: Option<LabelStyle>,
}
impl Lines<'_> {
    fn push(&mut self, style: LabelStyle, text: &str, image: Option<Box<ImageView>>, d: Dimension) {
        if let Some(space) = self.space.take() {
            let gap = self.metrics.styled_width(" ", space);
            if self.x > 0 && self.x.saturating_add(gap).saturating_add(d.width) > self.available {
                self.finish()
            } else {
                self.runs.push(Run {
                    style: space,
                    text: " ".into(),
                    image: None,
                    bounds: Rect::new(self.x, 0, gap, self.metrics.height()),
                });
                self.x = self.x.saturating_add(gap);
            }
        }
        self.runs.push(Run {
            style,
            text: text.into(),
            image,
            bounds: Rect::new(self.x, 0, d.width, d.height),
        });
        self.x = self.x.saturating_add(d.width);
    }
    fn finish(&mut self) {
        let line = &mut self.runs[self.first..];
        let height = line
            .iter()
            .map(|r| r.bounds.height)
            .max()
            .unwrap_or(self.metrics.height());
        for r in line {
            let alignment = r.image.as_ref().map_or(1., |i| i.alignment());
            r.bounds.y = self
                .y
                .saturating_add(((height - r.bounds.height) as f32 * alignment) as i32);
        }
        self.first = self.runs.len();
        self.y = self.y.saturating_add(height);
        self.width = self.width.max(self.x);
        self.x = 0;
        self.space = None;
    }
}
