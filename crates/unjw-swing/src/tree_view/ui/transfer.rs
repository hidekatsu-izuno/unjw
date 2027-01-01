//! The tree clipboard preserves display order, independently of selection order.
use crate::transfer::basic::Text;
pub fn text<P, E>(
    mut paths: Vec<(i32, P)>,
    mut label: impl FnMut(P, i32) -> Result<Vec<u16>, E>,
) -> Result<Option<Text>, E> {
    if paths.is_empty() {
        return Ok(None);
    }
    paths.sort_by_key(|&(row, _)| row);
    let mut out = Text::default();
    out.html.extend("<html>\n<body>\n<ul>\n".encode_utf16());
    for (i, (row, path)) in paths.into_iter().enumerate() {
        let units = label(path, row)?;
        if i != 0 {
            out.plain.push(10);
        }
        out.plain.extend_from_slice(&units);
        out.html.extend("  <li>".encode_utf16());
        out.html.extend(units);
        out.html.push(10);
    }
    out.html.extend("</ul>\n</body>\n</html>".encode_utf16());
    Ok(Some(out))
}
#[cfg(test)]
mod tests {
    #[test]
    fn copy_display_order_and_preserve_utf16() {
        let t = super::text(vec![(3, 0xd800), (1, 65)], |ch, _| Ok::<_, ()>(vec![ch]))
            .unwrap()
            .unwrap();
        assert_eq!(t.plain, [65, 10, 0xd800]);
        assert_eq!(
            String::from_utf16_lossy(&t.html),
            "<html>\n<body>\n<ul>\n  <li>A\n  <li>�\n</ul>\n</body>\n</html>"
        );
    }
}
