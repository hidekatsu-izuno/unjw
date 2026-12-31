use super::*;
use crate::{
    action::ActionMap,
    choice::JComboBox,
    text::html::{HTMLDocument, HTMLEditorKit},
    transfer::{NONE, TransferError, Transferable},
};
pub struct BasicHTML;
impl BasicHTML {
    pub(crate) fn cell_size(m: &dyn FontMetrics, text: String) -> Dimension {
        if !Self::is_html_string(&text) {
            return Dimension::new(m.width(&text), m.height());
        }
        let label = JLabel::new(Some(text), None, Alignment::Leading);
        BasicLabelUI { metrics: m }
            .preferred_size(&label)
            .unwrap_or_default()
    }
    pub(crate) fn paint_cell(
        g: &mut dyn Graphics,
        m: &dyn FontMetrics,
        text: String,
        color: u32,
        bounds: Rectangle,
        rtl: bool,
    ) {
        if !Self::is_html_string(&text) {
            g.label(&text, color, bounds);
            return;
        }
        let mut label = JLabel::new(Some(text), None, Alignment::Leading);
        label.component.right_to_left = rtl;
        label.component.foreground = Some(color);
        BasicLabelUI { metrics: m }.paint_in(g, &label, false, bounds);
    }
    pub fn html_baseline(
        doc: &HTMLDocument,
        metrics: &dyn FontMetrics,
        width: i32,
        height: i32,
    ) -> Option<i32> {
        if width < 0 || height < 0 {
            return None;
        }
        let (_, _, runs) = crate::utilities::html::layout(doc, metrics, width);
        runs.first().map(|r| {
            r.bounds.y
                + if r.image.is_some() {
                    r.bounds.height
                } else {
                    metrics.ascent()
                }
        })
    }
    pub(crate) fn size_limit(
        c: &JLabel,
        metrics: &dyn FontMetrics,
        mut d: Dimension,
        maximum: bool,
    ) -> Dimension {
        let Some(doc) = c.accessible_text() else {
            return d;
        };
        if maximum {
            d.width = i32::MAX;
        } else {
            let natural = crate::utilities::html::layout(doc, metrics, 32767).1.width;
            let minimum = crate::utilities::html::layout(doc, metrics, 0).1.width;
            d.width -= natural - minimum;
        }
        d
    }
    pub const PROPERTY_KEY: &'static str = "html";
    pub const DOCUMENT_BASE_KEY: &'static str = "html.base";
    pub fn is_html_string(text: &str) -> bool {
        text.get(..6)
            .is_some_and(|v| v.eq_ignore_ascii_case("<html>"))
    }
    pub fn create_html_view(c: &JComponent, text: &str) -> HTMLDocument {
        let mut d = HTMLEditorKit::read(text);
        if let Some(url) = c.client_property::<String>(Self::DOCUMENT_BASE_KEY) {
            d.set_document_url(Some(url.clone()))
        }
        d
    }
    pub(crate) fn parsed_text(d: &HTMLDocument) -> String {
        String::from_utf16_lossy(&crate::text::editor::visible_html(d).0)
            .trim()
            .to_owned()
    }
    pub fn update_renderer(c: &mut JComponent, text: &str) {
        let old = c
            .client_property::<HTMLDocument>(Self::PROPERTY_KEY)
            .map(Self::parsed_text);
        let update_name = c
            .client_property::<String>("AccessibleName")
            .is_none_or(|s| Some(s) == old.as_ref());
        let d = (c.client_property::<bool>("html.disable") != Some(&true)
            && Self::is_html_string(text))
        .then(|| Self::create_html_view(c, text));
        c.put_client_property(Self::PROPERTY_KEY.into(), d);
        if update_name {
            let name = c
                .client_property::<HTMLDocument>(Self::PROPERTY_KEY)
                .map(Self::parsed_text);
            c.put_client_property("AccessibleName".into(), name)
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum TransferData {
    Icon(usize),
    String(String),
    Reader(Vec<u16>),
    InputStream(Vec<u8>),
}
pub struct BasicTransferable {
    plain: Option<String>,
    html: Option<String>,
    rtf: Option<String>,
    icon: Option<usize>,
    flavors: Vec<String>,
}
impl BasicTransferable {
    pub fn new(plain: Option<String>, html: Option<String>) -> Self {
        let mut flavors = vec![];
        for (name, exists) in [("html", html.is_some()), ("plain", plain.is_some())] {
            if exists {
                for kind in [
                    "class=java.lang.String",
                    "class=java.io.Reader",
                    "charset=unicode;class=java.io.InputStream",
                ] {
                    flavors.push(format!("text/{name};{kind}"))
                }
            }
        }
        if plain.is_some() {
            flavors.push("application/x-java-jvm-local-objectref;class=java.lang.String".into());
            flavors.push("application/x-java-serialized-object;class=java.lang.String".into())
        }
        Self {
            plain,
            html,
            rtf: None,
            icon: None,
            flavors,
        }
    }
}
impl Transferable for BasicTransferable {
    type Value = TransferData;
    fn flavors(&self) -> &[String] {
        &self.flavors
    }
    fn data(&self, flavor: &str) -> Result<TransferData, TransferError> {
        if !self.supported(flavor) {
            return Err(TransferError::UnsupportedFlavor);
        }
        if flavor == Self::ICON_FLAVOR {
            return self
                .icon
                .map(TransferData::Icon)
                .ok_or(TransferError::UnsupportedFlavor);
        }
        let text = if flavor.starts_with("text/rtf;") {
            &self.rtf
        } else if flavor.starts_with("text/html;") {
            &self.html
        } else {
            &self.plain
        }
        .as_ref()
        .ok_or(TransferError::UnsupportedFlavor)?;
        Ok(if flavor.ends_with("Reader") {
            TransferData::Reader(text.encode_utf16().collect())
        } else if flavor.starts_with("text/rtf;") && flavor.ends_with("InputStream") {
            TransferData::InputStream(text.as_bytes().to_vec())
        } else if flavor.ends_with("InputStream") {
            let bytes = std::iter::once(0xfeff)
                .chain(text.encode_utf16())
                .flat_map(u16::to_be_bytes)
                .collect();
            TransferData::InputStream(bytes)
        } else {
            TransferData::String(text.clone())
        })
    }
}
#[derive(Default)]
pub struct DragRecognitionSupport {
    armed: Option<(usize, Point, i32)>,
    threshold: u32,
}
impl DragRecognitionSupport {
    pub fn mouse_pressed(&mut self, source: usize, p: Point, action: i32, threshold: u32) -> bool {
        self.armed = (action != NONE).then_some((source, p, action));
        self.threshold = threshold;
        self.armed.is_some()
    }
    pub fn mouse_dragged(
        &mut self,
        source: usize,
        p: Point,
        action: i32,
        mut export: impl FnMut(Point, i32),
    ) -> bool {
        let Some((id, start, _)) = self.armed else {
            return false;
        };
        if source != id {
            self.armed = None;
            return false;
        }
        if action != NONE && p.x.abs_diff(start.x).max(p.y.abs_diff(start.y)) > self.threshold {
            self.armed = None;
            export(start, action)
        }
        true
    }
    pub fn mouse_released(&mut self, source: usize) -> Option<Point> {
        let (id, p, _) = self.armed.take()?;
        (id == source).then_some(p)
    }
}
pub struct LazyActionMap<A> {
    map: ActionMap<String, A>,
    loader: Option<Box<dyn FnOnce(&mut ActionMap<String, A>)>>,
}
impl<A: Clone> LazyActionMap<A> {
    pub fn new(loader: impl FnOnce(&mut ActionMap<String, A>) + 'static) -> Self {
        Self {
            map: Default::default(),
            loader: Some(Box::new(loader)),
        }
    }
    pub fn map(&mut self) -> &mut ActionMap<String, A> {
        if let Some(loader) = self.loader.take() {
            loader(&mut self.map)
        }
        &mut self.map
    }
    pub fn get(&mut self, key: &str) -> Option<A> {
        self.map().get(&key.to_string())
    }
}
pub trait ComboPopup<T> {
    fn show(&self, c: &mut JComboBox<T>);
    fn hide(&self, c: &mut JComboBox<T>);
    fn is_visible(&self, c: &JComboBox<T>) -> bool;
}
impl<T: PartialEq> ComboPopup<T> for BasicComboPopup {
    fn show(&self, c: &mut JComboBox<T>) {
        c.set_popup_visible(true)
    }
    fn hide(&self, c: &mut JComboBox<T>) {
        c.set_popup_visible(false)
    }
    fn is_visible(&self, c: &JComboBox<T>) -> bool {
        c.is_popup_visible()
    }
}
pub type BasicComboBoxRenderer = crate::cells::DefaultListCellRenderer;

impl BasicTransferable {
    fn rows(values: impl IntoIterator<Item = String>, escape: bool) -> Option<Self> {
        let mut html = String::from("<html>\n<body>\n<ul>\n");
        let mut plain = String::new();
        for value in values {
            plain.push_str(&value);
            plain.push('\n');
            html.push_str("  <li>");
            if escape && !BasicHTML::is_html_string(&value) {
                html.push_str(
                    &value
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;"),
                )
            } else {
                html.push_str(&value)
            }
            html.push('\n')
        }
        plain.pop()?;
        html.push_str("</ul>\n</body>\n</html>");
        Some(Self::new(Some(plain), Some(html)))
    }
    pub fn from_list<T: ToString>(list: &crate::choice::JList<T>) -> Option<Self> {
        Self::rows(
            list.selected_values().into_iter().map(ToString::to_string),
            true,
        )
    }
    pub fn from_tree<T: ToString>(tree: &crate::tree_view::JTree<T>) -> Option<Self> {
        let mut paths = tree.selection.selection_paths();
        let rows = tree.visible_nodes();
        let index: std::collections::HashMap<_, _> = rows
            .iter()
            .enumerate()
            .map(|(i, n)| (Rc::as_ptr(n), i as i32))
            .collect();
        paths.sort_by_key(|path| {
            path.last()
                .and_then(|n| index.get(&Rc::as_ptr(n)))
                .copied()
                .unwrap_or(-1)
        });
        Self::rows(
            paths
                .iter()
                .filter_map(|path| Some(path.last()?.user_object().to_string())),
            false,
        )
    }
    pub fn from_table<T: Ord + ToString>(table: &crate::table_view::JTable<T>) -> Option<Self> {
        if !table.row_selection_allowed && !table.columns.selection_allowed {
            return None;
        }
        let columns: Vec<_> = (0..table.column_count())
            .filter(|col| {
                !table.columns.selection_allowed || table.columns.selection.selected().contains(col)
            })
            .collect();
        if columns.is_empty() {
            return None;
        }
        let mut html = String::from("<html>\n<body>\n<table>\n");
        let mut plain = String::new();
        for row in (0..table.row_count())
            .filter(|i| !table.row_selection_allowed || table.rows.selected().contains(i))
        {
            html.push_str("<tr>\n");
            for (i, &col) in columns.iter().enumerate() {
                let value = table
                    .value_at(row, col)
                    .map(ToString::to_string)
                    .unwrap_or_default();
                if i > 0 {
                    plain.push('\t')
                }
                plain.push_str(&value);
                html.push_str("  <td>");
                html.push_str(&value);
                html.push_str("</td>\n");
            }
            plain.push('\n');
            html.push_str("</tr>\n")
        }
        plain.pop()?;
        html.push_str("</table>\n</body>\n</html>");
        Some(Self::new(Some(plain), Some(html)))
    }
}

impl BasicTransferable {
    pub const ICON_FLAVOR: &'static str =
        "application/x-java-jvm-local-objectref;class=javax.swing.Icon";
    pub fn with_icon(plain: String, icon: usize) -> Self {
        let mut result = Self::new(Some(plain), None);
        result.icon = Some(icon);
        result.flavors.insert(0, Self::ICON_FLAVOR.into());
        result
    }
    pub fn with_rtf(plain: String, rtf: String) -> Self {
        let mut result = Self::new(Some(plain), None);
        result.rtf = Some(rtf);
        result.flavors.splice(
            0..0,
            ["java.lang.String", "java.io.Reader", "java.io.InputStream"]
                .map(|class| format!("text/rtf;class={class}")),
        );
        result
    }
}
