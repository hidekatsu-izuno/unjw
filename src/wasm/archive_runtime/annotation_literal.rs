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

/// Java annotation syntax shared by linked values and factory overrides.
pub fn append_annotation_primitive(out: &mut Vec<u16>, bits: i64, kind: u8, release: u16) {
    match kind {
        b'C' => append_annotation_literal(out, &[bits as u16], b'\'', release),
        b'B' if release >= 17 => out.extend(format!("(byte)0x{:02x}", bits as u8).encode_utf16()),
        b'B' => out.extend((bits as i8).to_string().encode_utf16()),
        b'J' => {
            out.extend(bits.to_string().encode_utf16());
            if release >= 17 || release == 11 && i32::try_from(bits).is_err() {
                out.push(b'L'.into());
            }
        }
        b'F' | b'D' => {
            let double = kind == b'D';
            let value = if double {
                f64::from_bits(bits as u64)
            } else {
                f32::from_bits(bits as u32).into()
            };
            if release == 8 || value.is_finite() {
                out.extend(super::floating_text_for_release(bits, double, release).encode_utf16());
                if release != 8 && !double {
                    out.push(b'f'.into());
                }
            } else {
                if value.is_sign_negative() && !value.is_nan() {
                    out.push(b'-'.into());
                }
                out.extend(if value.is_nan() { "0.0" } else { "1.0" }.encode_utf16());
                out.extend(if double { "/0.0" } else { "f/0.0f" }.encode_utf16());
            }
        }
        _ => (),
    }
}

#[test]
fn annotation_primitive_spellings() {
    let literal = |bits, kind, release| {
        let mut out = vec![];
        append_annotation_primitive(&mut out, bits, kind, release);
        String::from_utf16(&out).unwrap()
    };
    assert_eq!(literal(-1, b'B', 25), "(byte)0xff");
    assert_eq!(literal(10, b'C', 21), "'\\n'");
    assert_eq!(literal(10, b'J', 11), "10");
    assert_eq!(literal(10, b'J', 17), "10L");
    assert_eq!(
        literal(i64::from(f32::INFINITY.to_bits()), b'F', 21),
        "1.0f/0.0f"
    );
    assert_eq!(literal(f64::NAN.to_bits() as i64, b'D', 25), "0.0/0.0");
    assert_eq!(literal(i64::from((-0.0f32).to_bits()), b'F', 25), "-0.0f");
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
