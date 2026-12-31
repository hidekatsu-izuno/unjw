use super::{Attributes, CSS, split};

pub(super) fn font(out: &mut Attributes, value: &str) {
    let mut words = split(value, ' ')
        .into_iter()
        .filter(|s| !s.is_empty())
        .peekable();
    let mut style = None;
    let mut variant = None;
    let mut weight = None;
    for _ in 0..3 {
        let Some(&word) = words.peek() else { break };
        match word {
            "italic" | "oblique" if style.is_none() => style = Some(word),
            "small-caps" if variant.is_none() => variant = Some(word),
            "normal" => {}
            _ if weight.is_none()
                && (matches!(word, "bold" | "bolder" | "lighter" | "italic")
                    || matches!(word.as_bytes(), [b'1'..=b'9', b'0', b'0'])) =>
            {
                weight = Some(word)
            }
            _ => break,
        }
        words.next();
    }
    let size = words.next().unwrap_or("medium");
    let (size, line) = if let Some((s, l)) = size.split_once('/') {
        (s, Some(l))
    } else {
        (size, words.next_if(|s| s.starts_with('/')).map(|s| &s[1..]))
    };
    let line = if line == Some("") { words.next() } else { line };
    let family = words.collect::<Vec<_>>().join(" ");
    for (key, value) in [
        ("font-style", style.unwrap_or("normal")),
        ("font-variant", variant.unwrap_or("normal")),
        ("font-weight", weight.unwrap_or("normal")),
        ("font-size", size),
        ("line-height", line.unwrap_or("normal")),
        (
            "font-family",
            if family.is_empty() {
                "SansSerif"
            } else {
                &family
            },
        ),
    ] {
        out.insert(key.into(), value.into());
    }
}
pub(super) fn background(out: &mut Attributes, value: &str) {
    let mut position = vec![];
    let mut image = None;
    let mut color = None;
    let mut repeat = None;
    let mut attachment = None;
    for word in split(value, ' ') {
        match word {
            "repeat" | "repeat-x" | "repeat-y" | "no-repeat" => {
                repeat.get_or_insert(word);
            }
            "fixed" | "scroll" => {
                attachment.get_or_insert(word);
            }
            _ if word.starts_with("url(") && word.ends_with(')') => {
                image.get_or_insert(word);
            }
            _ if position.len() < 2
                && (matches!(word, "left" | "center" | "right" | "top" | "bottom")
                    || CSS::length(word, 100., 12., true).is_some()) =>
            {
                position.push(word)
            }
            _ if CSS::color(word).is_some() => {
                color.get_or_insert(word);
            }
            _ => {}
        }
    }
    for (key, value) in [
        ("background-image", image.unwrap_or("none")),
        ("background-repeat", repeat.unwrap_or("repeat")),
        ("background-attachment", attachment.unwrap_or("scroll")),
        ("background-color", color.unwrap_or("transparent")),
    ] {
        out.insert(key.into(), value.into());
    }
    out.insert(
        "background-position".into(),
        if position.is_empty() {
            "0% 0%".into()
        } else {
            position.join(" ")
        },
    );
}

pub(super) fn border(out: &mut Attributes, key: &str, value: &str) {
    use super::super::views::BorderStyle;
    let mut style = None;
    let mut width = None;
    let mut color = None;
    for word in split(value, ' ').into_iter().filter(|s| !s.is_empty()) {
        let slot = if BorderStyle::parse(word).is_some() {
            &mut style
        } else if matches!(word, "thin" | "medium" | "thick")
            || CSS::length(word, 0., 12., false).is_some()
        {
            &mut width
        } else if CSS::color(word).is_some() {
            &mut color
        } else {
            return;
        };
        if slot.replace(word).is_some() {
            return;
        }
    }
    for side in ["top", "bottom", "left", "right"] {
        if key != "border" && !key.ends_with(side) {
            continue;
        }
        for (kind, val) in [
            ("style", style.unwrap_or("none")),
            ("width", width.unwrap_or("medium")),
            ("color", color.unwrap_or("currentColor")),
        ] {
            out.insert(format!("border-{side}-{kind}"), val.into());
        }
    }
}
