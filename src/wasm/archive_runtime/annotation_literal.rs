//! Keep linked annotation strings and runtime XML values identical.
pub fn append_annotation_literal(out: &mut Vec<u16>, units: &[u16], delimiter: u8, release: u16) {
    if release == 8 {
        out.extend_from_slice(units);
        return;
    }
    out.push(delimiter.into());
    for &unit in units {
        let escape = if release == 11 {
            match unit {
                0x22 if delimiter == b'"' => "\\\"",
                0x27 if delimiter == b'\'' => "\\'",
                _ => {
                    out.push(unit);
                    continue;
                }
            }
        } else {
            match unit {
                0x08 => "\\b",
                0x09 => "\\t",
                0x0a => "\\n",
                0x0c => "\\f",
                0x0d => "\\r",
                0x22 if release < 25 || delimiter == b'"' => "\\\"",
                0x27 if release < 25 || delimiter == b'\'' => "\\'",
                0x5c => "\\\\",
                0x20..=0x7e => {
                    out.push(unit);
                    continue;
                }
                _ => {
                    out.extend(format!("\\u{unit:04x}").encode_utf16());
                    continue;
                }
            }
        };
        out.extend(escape.encode_utf16());
    }
    out.push(delimiter.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotation_string_escaping_tracks_release() {
        let input: Vec<u16> = "あ\\d'\"".encode_utf16().collect();
        for (release, expected) in [
            (8, "あ\\d'\""),
            (11, r#""あ\d'\"""#),
            (21, r#""\u3042\\d\'\"""#),
            (25, r#""\u3042\\d'\"""#),
        ] {
            let mut out = Vec::new();
            append_annotation_literal(&mut out, &input, b'"', release);
            assert_eq!(String::from_utf16(&out).unwrap(), expected);
        }
    }
}
