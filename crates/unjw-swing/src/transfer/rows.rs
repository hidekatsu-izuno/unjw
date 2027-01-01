//! Text and HTML clipboard representations for the basic list and tree UIs.
use super::basic::Text;

// BasicHTML recognizes the tag only at the beginning of the string. Examine
// just that prefix so the data can retain unpaired UTF-16 surrogates.
fn is_html(value: &[u16]) -> bool {
    value.get(..6).is_some_and(|prefix| {
        prefix.iter().zip(b"<html>").all(|(&unit, expected)| {
            u8::try_from(unit).is_ok_and(|ch| ch.eq_ignore_ascii_case(expected))
        })
    })
}

impl Text {
    pub fn rows<E>(
        values: impl IntoIterator<Item = Result<Vec<u16>, E>>,
        escape_plain: bool,
    ) -> Result<Option<Self>, E> {
        let mut text = Self::default();
        text.html.extend("<html>\n<body>\n<ul>\n".encode_utf16());
        for value in values {
            let value = value?;
            text.plain.extend_from_slice(&value);
            text.plain.push(b'\n' as u16);
            text.html.extend("  <li>".encode_utf16());
            if escape_plain && !is_html(&value) {
                for ch in value {
                    match ch {
                        38 => text.html.extend("&amp;".encode_utf16()),
                        60 => text.html.extend("&lt;".encode_utf16()),
                        62 => text.html.extend("&gt;".encode_utf16()),
                        _ => text.html.push(ch),
                    }
                }
            } else {
                text.html.extend_from_slice(&value);
            }
            text.html.push(b'\n' as u16);
        }
        if text.plain.pop().is_none() {
            return Ok(None);
        }
        text.html.extend("</ul>\n</body>\n</html>".encode_utf16());
        Ok(Some(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_keeps_html_and_quotes_plain_values() {
        let strings = ["<&>", "<HtMl>X & Y", "", "é"];
        let values = strings
            .into_iter()
            .map(|s| Ok::<_, ()>(s.encode_utf16().collect()));
        let text = Text::rows(values, true).unwrap().unwrap();
        assert_eq!(String::from_utf16(&text.plain).unwrap(), strings.join("\n"));
        assert_eq!(
            String::from_utf16(&text.html).unwrap(),
            "<html>\n<body>\n<ul>\n  <li>&lt;&amp;&gt;\n  <li><HtMl>X & Y\n  <li>\n  <li>é\n</ul>\n</body>\n</html>"
        );
    }
    #[test]
    fn empty_item_differs_from_no_selection() {
        assert!(Text::rows::<()>([], true).unwrap().is_none());
        assert!(
            Text::rows::<()>([Ok(vec![])], true)
                .unwrap()
                .unwrap()
                .plain
                .is_empty()
        );
        let text = Text::rows::<()>([Ok(vec![0xd800])], true).unwrap().unwrap();
        assert_eq!(text.plain, [0xd800]);
        assert!(text.html.contains(&0xd800));
    }
}
