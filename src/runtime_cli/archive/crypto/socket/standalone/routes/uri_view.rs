//! URI views for pre- and post-matching filters.
use super::*;
use std::sync::Arc;
pub(super) type Template = (Arc<[String]>, usize, usize);

// Only a wildcard crossing slash boundaries needs a request-specific layout.
// Empty slots retain matrix parameters without repeating the variable name.
pub(super) fn layout(
    plan: &Template,
    names: &[(String, Capture)],
    units: &[u16],
    groups: &[i32],
) -> Template {
    let (parts, root, class) = plan;
    let mut expanded: Option<Vec<String>> = None;
    let mut boundary = *class;
    for (name, capture) in names {
        let Capture::Group(i) = *capture else {
            continue;
        };
        let Some(g) = groups.get(2 * i..2 * i + 2) else {
            continue;
        };
        let Some(value) = units.get(g[0] as usize..g[1] as usize) else {
            continue;
        };
        let count = value.iter().filter(|&&u| u == u16::from(b'/')).count();
        if count == 0 {
            continue;
        }
        let items = expanded.get_or_insert_with(|| parts.to_vec());
        if let Some(slot) = items
            .iter()
            .position(|part| unjw::wasm::archive_runtime::rest::has_variable(part, name))
        {
            if slot < boundary {
                boundary += count;
            }
            items.splice(
                slot + 1..slot + 1,
                std::iter::repeat_with(String::new).take(count),
            );
        }
    }
    (
        expanded
            .map(Into::into)
            .unwrap_or_else(|| Arc::clone(parts)),
        *root,
        boundary,
    )
}
fn render(parts: &[String], raw: &[&str]) -> String {
    let mut output = String::new();
    for (i, part) in parts.iter().enumerate() {
        if !part.is_empty() {
            output.push('/');
            output.push_str(part);
        }
        if let Some((_, matrix)) = raw.get(i).and_then(|s| s.split_once(';')) {
            output.push(';');
            output.push_str(matrix);
        }
    }
    output
}
pub(super) fn matched<T>(
    mut caller: Caller<'_, T>,
    index: i32,
    chars: GuestArray,
    bytes: GuestArray,
    metadata: Option<Template>,
    uri: hyper::Uri,
) -> Result<(i32, Option<GuestArray>)> {
    let mut items = Vec::new();
    if let Some((parts, root, class)) = metadata {
        let raw: Vec<_> = uri
            .path()
            .trim_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();
        if index == -14 {
            let text = render(&parts, &raw);
            return Ok((
                0,
                Some(char_array(&mut caller, &chars, text.encode_utf16())?),
            ));
        }
        for count in [raw.len(), class] {
            if let Some(path) = raw.get(root..count) {
                let mut value = path.join("/");
                if index == -12 && value.contains('%') {
                    value = parameters::decode_path_text(&value).unwrap_or(value);
                }
                let item = char_array(&mut caller, &chars, value.encode_utf16())?;
                items.push(wasmtime::Val::AnyRef(Some(item.into())));
            }
            if class >= parts.len() {
                break;
            }
        }
    } else if index == -14 {
        return Ok((
            0,
            Some(char_array(&mut caller, &chars, std::iter::empty())?),
        ));
    }
    Ok((
        0,
        Some(crate::runtime_cli::archive::http::array(
            &mut caller,
            &bytes,
            &items,
        )?),
    ))
}
pub(super) fn parameters_view<T>(
    mut caller: Caller<'_, T>,
    index: i32,
    chars: GuestArray,
    bytes: GuestArray,
) -> Result<(i32, Option<GuestArray>)> {
    if matches!(index, -10 | -11) {
        // Split raw delimiters before decoding so %3B and %3D remain data.
        let path = string(&mut caller, &chars)?;
        let mut segments = Vec::new();
        for segment in path.split_terminator('/') {
            let mut pieces = segment.split(';');
            let mut fields = Vec::new();
            let mut push = |token: &str| -> Result<()> {
                let decoded = if index == -10 && token.contains('%') {
                    parameters::decode_path_text(token)
                } else {
                    None
                };
                let units = decoded.as_deref().unwrap_or(token).encode_utf16();
                let item = char_array(&mut caller, &chars, units)?;
                fields.push(wasmtime::Val::AnyRef(Some(item.into())));
                Ok(())
            };
            push(pieces.next().unwrap_or_default())?;
            for pair in pieces.filter(|p| !p.is_empty()) {
                let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
                push(name)?;
                push(value)?;
            }
            let item = crate::runtime_cli::archive::http::array(&mut caller, &bytes, &fields)?;
            segments.push(wasmtime::Val::AnyRef(Some(item.into())));
        }
        return Ok((
            0,
            Some(crate::runtime_cli::archive::http::array(
                &mut caller,
                &bytes,
                &segments,
            )?),
        ));
    } else {
        let query = string(&mut caller, &chars)?;
        let mut pairs = Vec::new();
        for pair in query.split('&').filter(|s| !s.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            for token in [name, value] {
                let decoded = (index == -6).then(|| decode_query(token)).flatten();
                let units = decoded.as_deref().unwrap_or(token).encode_utf16();
                let item = char_array(&mut caller, &chars, units)?;
                pairs.push(wasmtime::Val::AnyRef(Some(item.into())));
            }
        }
        return Ok((
            0,
            Some(crate::runtime_cli::archive::http::array(
                &mut caller,
                &bytes,
                &pairs,
            )?),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unjw::wasm::archive_runtime::rest::template_segments;

    #[test]
    fn slash_in_class_capture_preserves_next_segment() {
        let parts = template_segments("/api/{id:[^/]{2}}/{rest:.+}/tail").unwrap();
        assert_eq!(parts.len(), 4);
        let plan: Template = (parts.into(), 1, 3);
        let names = vec![("rest".to_owned(), Capture::Group(2))];
        let units = "/ab/x/y/tail".encode_utf16().collect::<Vec<_>>();
        let (parts, root, class) = layout(&plan, &names, &units, &[0, 12, 1, 3, 4, 7]);
        assert_eq!((root, class), (1, 4));
        assert_eq!(
            render(&parts, &["api", "ab", "x", "y;k=1", "tail;n=2"]),
            "/api/{id:[^/]{2}}/{rest:.+};k=1/tail;n=2"
        );
        let (simple, _, _) = layout(&plan, &names, &units, &[0, 12, 1, 3, 4, 5]);
        assert!(Arc::ptr_eq(&simple, &plan.0));
    }
}
