//! HTMLDocument.HTMLReader.ConvertAction adds CSS keys to the text run in
//! addition to retaining the original inline tag and its own attributes.
use super::*;
use unjw_swing::api::{html, html_kit};
pub(in super::super) fn apply<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    run: u32,
    tag: u32,
) -> Result<()> {
    apply_for_doc(l, class, m, c, run, tag, 0)
}
pub(in super::super) fn apply_for_doc<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    run: u32,
    tag: u32,
    document: u32,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == attr::ATTR)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! html_key {
        ($t:expr,$key:expr,$d:expr) => {{
            let id = l.classes.load($t)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    macro_rules! tag_is {
        ($key:expr) => {{
            c.push(LocalGet(tag));
            html_key!(html::TAG, $key, html::TAG_TYPE);
            c.extend([RefEq, If(E)]);
        }};
    }
    macro_rules! key {
        ($key:expr) => {{
            let id = l.classes.load(spec::KEY)?;
            c.extend([
                Call(l.initialize(id)),
                GlobalGet(symbol(l, class, m, spec::KEY, $key)?),
            ]);
        }};
    }
    macro_rules! add {
        ($key:expr) => {{
            c.extend([
                LocalGet(document),
                call!(html_kit::DOC, "getStyleSheet", html_kit::GET_SS),
                LocalGet(run),
            ]);
            key!($key);
        }};
    }
    macro_rules! previous {
        ($key:expr) => {{
            c.push(LocalGet(run));
            key!($key);
            c.push(call!(attr::ATTR, "getAttribute", attr::GET));
        }};
    }
    for (t, k, v) in [
        ("B", "font-weight", "bold"),
        ("I", "font-style", "italic"),
        ("U", "text-decoration", "underline"),
        ("STRIKE", "text-decoration", "line-through"),
        ("S", "text-decoration", "line-through"),
        ("SUP", "vertical-align", "sup"),
        ("SUB", "vertical-align", "sub"),
    ] {
        tag_is!(t);
        add!(k);
        if matches!(t, "B" | "I") {
            c.push(lit!(v));
        } else {
            previous!(k);
            c.extend([
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(v),
                Else,
                lit!(format!("{v},")),
            ]);
            previous!(k);
            c.extend([
                call!(OBJ, "toString", spec::GET_TEXT),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                End,
            ]);
        }
        c.extend([call!(spec::SHEET, "addCSSAttribute", spec::ADD_CSS), End]);
    }
    tag_is!("FONT");
    macro_rules! read {
        ($key:expr) => {{
            c.extend([
                LocalGet(run),
                LocalGet(tag),
                call!(attr::ATTR, "getAttribute", attr::GET),
            ]);
            html_key!(html::ATTRIBUTE, $key, html::ATTRIBUTE_TYPE);
            c.push(call!(attr::ATTR, "getAttribute", attr::GET));
        }};
    }
    for (name, property) in [
        ("COLOR", "color"),
        ("FACE", "font-family"),
        ("SIZE", "font-size"),
    ] {
        read!(name);
        c.extend([RefIsNull, I32Eqz, If(E)]);
        add!(property);
        read!(name);
        if name == "SIZE" {
            c.extend([
                call!(spec::SHEET, "addCSSAttributeFromHTML", spec::ADD_HTML),
                Drop,
            ]);
        } else {
            c.push(call!(spec::SHEET, "addCSSAttribute", spec::ADD_CSS));
        }
        c.push(End);
    }
    c.push(End);
    Ok(())
}
