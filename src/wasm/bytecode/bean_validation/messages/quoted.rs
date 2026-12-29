//! A quoted Jakarta EL operand. Keep the common unescaped case borrowed.
//! Only a matching delimiter and a backslash may be escaped.
use std::borrow::Cow;

pub(super) fn prefix(input: &str) -> Option<(Cow<'_, str>, &str)> {
    let delimiter = input.chars().next()?;
    if !matches!(delimiter, '\'' | '"') {
        return None;
    }
    let mut rest = &input[1..];
    let mut decoded = None::<String>;
    loop {
        let pos = rest.find([delimiter, '\\'])?;
        let (head, tail) = rest.split_at(pos);
        if tail.starts_with(delimiter) {
            let value = if let Some(mut s) = decoded {
                s.push_str(head);
                Cow::Owned(s)
            } else {
                Cow::Borrowed(head)
            };
            return Some((value, tail[1..].trim_start()));
        }
        let escaped = tail[1..].chars().next()?;
        if escaped != delimiter && escaped != '\\' {
            return None;
        }
        let result = decoded.get_or_insert_with(String::new);
        result.push_str(head);
        result.push(escaped);
        rest = &tail[2..];
    }
}

pub(super) fn whole(input: &str) -> Option<Cow<'_, str>> {
    let (text, tail) = prefix(input)?;
    tail.is_empty().then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimiters_and_escapes() {
        assert!(matches!(whole("'日本語'"), Some(Cow::Borrowed("日本語"))));
        let (text, tail) = prefix(r#"'one\'s,🌳\\'  , next"#).unwrap();
        assert_eq!(text, "one's,🌳\\");
        assert_eq!(tail, ", next");
        assert_eq!(whole(r#""a\"b""#).as_deref(), Some("a\"b"));
        assert!(whole("'x' + 'y'").is_none());
        assert!(whole(r"'\n'").is_none());
        assert!(whole(r"'\'").is_none());
    }
}
