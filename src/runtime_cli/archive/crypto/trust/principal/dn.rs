//! Parse textual distinguished names and retain their canonical DER encoding.

use openssl::x509::X509Name;

use super::tlv;
use crate::runtime_cli::archive::crypto::der::append as der;

pub(super) fn read(text: &str) -> Option<super::Name> {
    read_mapped(text, &super::Aliases::default())
}

pub(super) fn read_mapped(text: &str, aliases: &super::Aliases) -> Option<super::Name> {
    let mut input = text.trim_start_matches([' ', '\n']);
    let mut rdns = Vec::new();
    let mut raw_value = false;
    while !input.is_empty() {
        let mut group = Vec::new();
        loop {
            let equals = input.find('=')?;
            let keyword = input[..equals].trim().to_ascii_uppercase();
            let identifier = if let Some(mapped) = aliases.get(&keyword) {
                if !mapped.as_bytes().first()?.is_ascii_digit() {
                    return None;
                }
                oid(mapped)?
            } else {
                oid(&keyword)?
            };
            let value_start = input[equals + 1..].trim_start_matches([' ', '\n']);
            let (value, remaining) = split_value(value_start)?;
            let mut attribute = Vec::new();
            der(0x06, identifier.as_slice(), &mut attribute);
            raw_value |= value.starts_with('#');
            read_value(&keyword, value, &mut attribute)?;
            let mut entry = Vec::new();
            der(0x30, &attribute, &mut entry);
            group.push(entry);
            input = remaining;
            if let Some(rest) = input.strip_prefix('+') {
                input = rest.trim_start_matches([' ', '\n']);
            } else {
                break;
            }
        }
        group.sort_unstable();
        let mut rdn = Vec::new();
        der(
            0x31,
            &group.into_iter().flatten().collect::<Vec<_>>(),
            &mut rdn,
        );
        rdns.push(rdn);
        if input.is_empty() {
            break;
        }
        input = input[1..].trim_start_matches([' ', '\n']);
        if input.is_empty() {
            return None;
        }
    }
    let mut encoded = Vec::new();
    der(
        0x30,
        &rdns.into_iter().rev().flatten().collect::<Vec<_>>(),
        &mut encoded,
    );
    // Hexadecimal attribute values contain caller-supplied ASN.1. Keep the
    // additional string-type validation for those opaque values only.
    if raw_value {
        X509Name::from_der(&encoded).ok()?;
    }
    super::Name::decode(encoded).ok()
}

fn oid(name: &str) -> Option<Vec<u8>> {
    let oid = match name {
        "CN" => "2.5.4.3",
        "SURNAME" => "2.5.4.4",
        "SERIALNUMBER" => "2.5.4.5",
        "C" => "2.5.4.6",
        "L" => "2.5.4.7",
        "S" | "ST" => "2.5.4.8",
        "STREET" => "2.5.4.9",
        "O" => "2.5.4.10",
        "OU" => "2.5.4.11",
        "T" => "2.5.4.12",
        "GIVENNAME" => "2.5.4.42",
        "INITIALS" => "2.5.4.43",
        "GENERATION" => "2.5.4.44",
        "DNQ" | "DNQUALIFIER" => "2.5.4.46",
        "UID" => "0.9.2342.19200300.100.1.1",
        "DC" => "0.9.2342.19200300.100.1.25",
        "EMAIL" | "EMAILADDRESS" => "1.2.840.113549.1.9.1",
        _ => {
            let numeric = name.strip_prefix("OID.").unwrap_or(name);
            if !numeric.contains('.')
                || !numeric
                    .split('.')
                    .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            {
                return None;
            }
            numeric
        }
    };
    super::super::pkcs12_attribute::oid_bytes(oid)
}

fn split_value(text: &str) -> Option<(&str, &str)> {
    let quoted = text.starts_with('"');
    let mut in_quote = quoted;
    let mut chars = text.char_indices();
    if quoted {
        chars.next();
    }
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next()?;
            }
            '"' if in_quote => in_quote = false,
            '"' => return None,
            ',' | ';' | '+' if !in_quote => return Some(text.split_at(index)),
            _ => (),
        }
    }
    (!in_quote).then_some((text, ""))
}

fn hex(bytes: &[u8]) -> Option<u8> {
    let [hi, lo] = *bytes else { return None };
    Some((char::from(hi).to_digit(16)? * 16 + char::from(lo).to_digit(16)?) as u8)
}

fn read_value(keyword: &str, text: &str, der_value: &mut Vec<u8>) -> Option<()> {
    if let Some(encoded) = text.strip_prefix('#') {
        let digits = encoded.trim_end().as_bytes();
        let value = digits.chunks(2).map(hex).collect::<Option<Vec<_>>>()?;
        let mut input = value.as_slice();
        tlv(&mut input)?;
        if !input.is_empty() {
            return None;
        }
        der_value.extend(value);
        return Some(());
    }
    let quoted = text.starts_with('"');
    let text = if quoted {
        text.trim_end().strip_prefix('"')?.strip_suffix('"')?
    } else {
        text
    };
    let mut input = text.as_bytes();
    let mut value = Vec::new();
    let mut effective_length = 0;
    while let Some((&byte, rest)) = input.split_first() {
        input = rest;
        if byte == b'\\' {
            let (&first, rest) = input.split_first()?;
            if first.is_ascii_hexdigit() {
                value.push(hex(input.get(..2)?)?);
                input = &input[2..];
            } else if b" ,=+<>#;\"\\".contains(&first) {
                value.push(first);
                input = rest;
            } else {
                return None;
            }
            effective_length = value.len();
        } else {
            if !quoted && b"<>".contains(&byte) || byte == b'"' {
                return None;
            }
            value.push(byte);
            if quoted || byte != b' ' {
                effective_length = value.len();
            }
        }
    }
    value.truncate(effective_length);
    let value = std::str::from_utf8(&value).ok()?;
    let printable = value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b" '()+,-./:=?".contains(&byte));
    let tag = if matches!(keyword, "DC" | "EMAIL" | "EMAILADDRESS") {
        0x16
    } else if printable {
        0x13
    } else {
        0x0c
    };
    if tag == 0x16 && !value.is_ascii() {
        return None;
    }
    der(tag, value.as_bytes(), der_value);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_cli::archive::crypto::trust::principal::Format;

    #[test]
    fn distinguished_name_preserves_escaped_values_and_multivalued_rdns() {
        let name = read(r"CN=Alice\, Example+OU=Site\+One,O=Example,C=JP").unwrap();
        let rfc2253 = name.text(Format::Rfc2253);
        assert!(rfc2253.contains(r"CN=Alice\, Example"));
        assert!(rfc2253.contains(r"OU=Site\+One"));
        assert!(rfc2253.ends_with(",O=Example,C=JP"));
        let reparsed = read(&rfc2253).unwrap();
        assert_eq!(name.canonical(), reparsed.canonical());
        assert!(read("CN=unfinished,").is_none());
        assert!(read("missing equals sign").is_none());
        assert!(read("1.40.2=test").is_none());
        let opaque = read("CN=#0c03414243").unwrap();
        assert_eq!(opaque.canonical(), read("CN=ABC").unwrap().canonical());
        let wide = read("2.18446744073709551616.1=ABC").unwrap();
        assert_eq!(wide.rdns[0][0].oid, "2.18446744073709551616.1");
    }
}
