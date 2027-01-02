//! Logical JAXP references only. All reads go through the guest URL and file APIs.
pub(super) fn resolve(base: Option<&str>, href: &str) -> Option<String> {
    if let Ok(url) = url::Url::parse(href) {
        return Some(url.to_string());
    }
    if let Some(base) = base {
        if let Some((archive, path)) = base.rsplit_once("!/") {
            let mut url = url::Url::parse("file:///").ok()?;
            url.set_path(path);
            let path = url.join(href).ok()?;
            return Some(format!("{archive}!{}", path.path()));
        }
        if let Ok(uri) = url::Url::parse(base) {
            return uri.join(href).ok().map(Into::into);
        }
    }
    let path = std::path::Path::new(base.unwrap_or(""));
    Some(
        path.parent()
            .unwrap_or(path)
            .join(href)
            .to_str()?
            .to_owned(),
    )
}

// OpenJDK SecuritySupport.checkAccess tests the inner protocol for
// jar URLs. "all" only has special meaning as the entire property.
pub(super) fn allowed(policy: &str, target: &str) -> bool {
    if policy.eq_ignore_ascii_case("all") {
        return true;
    }
    let scheme = match target.split_once(':') {
        None => "file",
        Some((p, _)) if p.eq_ignore_ascii_case("jrt") => "file",
        Some((p, rest)) if p.eq_ignore_ascii_case("jar") => {
            let Some((inner, _)) = rest.split_once(':') else {
                return false;
            };
            inner
        }
        Some((p, _)) => p,
    };
    !scheme.is_empty()
        && policy
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case(scheme))
}
