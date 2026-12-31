//! Resolve document bases without fetching resources. The host still controls
//! how images, linked stylesheets and hyperlink targets are opened.
use super::{HTMLDocument, Node};

fn resolve(base: &str, href: &str) -> String {
    let href = href.trim();
    if base.is_empty()
        || href
            .split(['/', '?', '#'])
            .next()
            .is_some_and(|s| s.contains(':'))
    {
        return href.to_owned();
    }
    let base = base.split('#').next().unwrap_or_default();
    if href.is_empty() || href.starts_with('#') {
        return format!("{base}{href}");
    }
    let base = base.split('?').next().unwrap_or_default();
    if href.starts_with('?') {
        return format!("{base}{href}");
    }
    let scheme = base
        .find(':')
        .filter(|&i| !base[..i].contains('/'))
        .map_or(0, |i| i + 1);
    if href.starts_with("//") {
        return format!("{}{href}", &base[..scheme]);
    }
    let root = if let Some(authority) = base[scheme..].strip_prefix("//") {
        scheme + 2 + authority.find('/').unwrap_or(authority.len())
    } else {
        scheme
    };
    let path = &base[root..];
    let (relative, extra) = href.split_at(href.find(['?', '#']).unwrap_or(href.len()));
    let prefix = if relative.starts_with('/') {
        ""
    } else if path.is_empty() && root > scheme {
        "/"
    } else {
        &path[..path.rfind('/').map_or(0, |i| i + 1)]
    };
    let joined = format!("{prefix}{relative}");
    let absolute = joined.starts_with('/');
    let mut segments = vec![];
    for part in joined.strip_prefix('/').unwrap_or(&joined).split('/') {
        match part {
            "." => (),
            ".." if segments.last().is_some_and(|s| *s != "..") => {
                segments.pop();
            }
            ".." if absolute => (),
            _ => segments.push(part),
        }
    }
    if matches!(relative, "." | "..") || relative.ends_with("/.") || relative.ends_with("/..") {
        segments.push("")
    }
    format!(
        "{}{}{}{extra}",
        &base[..root],
        if absolute { "/" } else { "" },
        segments.join("/")
    )
}
impl HTMLDocument {
    pub fn set_document_url(&mut self, url: Option<String>) {
        self.document_url = url;
        self.refresh_base()
    }
    pub(super) fn refresh_base(&mut self) {
        let mut base = self.document_url.clone();
        for (_, attrs) in self.elements("base") {
            if let Some(href) = attrs.get("href") {
                base = Some(resolve(base.as_deref().unwrap_or_default(), href))
            }
        }
        self.base = base;
    }
    pub(super) fn contains_base(nodes: &[Node]) -> bool {
        nodes
            .iter()
            .any(|n| n.element().is_some_and(|(t, _)| t.0 == "base"))
    }
}
