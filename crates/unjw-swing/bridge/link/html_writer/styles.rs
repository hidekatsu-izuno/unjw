//! Translate CSS keys without mutating the document or its embedded attributes.
use super::*;
use unjw_swing::api::{
    attributes::{ADD, BOOL, NAMES, SIMPLE},
    css, html as h,
};
pub(super) fn convert<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let simple = l.allocate(class, SIMPLE)?;
    let init = l
        .construct(class, &method(SIMPLE, "<init>", "()V"), simple, simple)?
        .context("HTML attribute set")?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), matches!($o, ATTR | ENUM))?
                    .0,
            )
        };
    }
    macro_rules! field_value {
        ($t:expr,$k:expr,$d:expr) => {{
            let id = l.classes.load($t)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $k.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(index)]);
        }};
    }
    macro_rules! tag {
        ($k:expr) => {
            field_value!(h::TAG, $k, h::TAG_TYPE)
        };
    }
    macro_rules! attribute {
        ($k:expr) => {
            field_value!(h::ATTRIBUTE, $k, h::ATTRIBUTE_TYPE)
        };
    }
    macro_rules! matches_key {
        ($k:expr) => {{
            c.push(LocalGet(5));
            field_value!(css::KEY, $k, css::KEY_TYPE);
            c.push(RefEq);
        }};
    }
    macro_rules! concat {
        () => {
            call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
        };
    }
    macro_rules! show {
        () => {
            Call(l.call(
                class,
                &method(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
                false,
            )?)
        };
    }
    c.extend([
        LocalGet(1),
        RefIsNull,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
        l.new_object(simple),
        LocalTee(3),
        Call(init),
        LocalGet(1),
        call!(ATTR, "getAttributeNames", NAMES),
        LocalSet(4),
        lit(l, ""),
        LocalSet(7),
        Block(E),
        Loop(E),
        LocalGet(4),
        call!(ENUM, "hasMoreElements", "()Z"),
        I32Eqz,
        BrIf(1),
        LocalGet(4),
        call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
        LocalSet(5),
        LocalGet(1),
        LocalGet(5),
        call!(ATTR, "getAttribute", GET),
        LocalSet(6),
        LocalGet(5),
        RefTestNonNull(HeapType::Concrete(l.classes.load(css::KEY)?)),
        I32Eqz,
        If(E),
        LocalGet(3),
        LocalGet(5),
        LocalGet(6),
        call!(SIMPLE, "addAttribute", ADD),
        Br(1),
        End,
        LocalGet(6),
        show!(),
        LocalSet(6),
    ]);
    for (key, attr) in [
        ("COLOR", "COLOR"),
        ("FONT_FAMILY", "FACE"),
        ("FONT_SIZE", "SIZE"),
    ] {
        matches_key!(key);
        if key == "FONT_SIZE" {
            c.extend([LocalGet(2), I32And]);
        }
        c.extend([
            If(E),
            LocalGet(8),
            RefIsNull,
            If(E),
            l.new_object(simple),
            LocalTee(8),
            Call(init),
            LocalGet(3),
        ]);
        tag!("FONT");
        c.extend([
            LocalGet(8),
            call!(SIMPLE, "addAttribute", ADD),
            End,
            LocalGet(8),
        ]);
        if key == "FONT_SIZE" {
            c.extend([
                LocalGet(6),
                lit(l, "[+-]?[0-9]+"),
                call!(STR, "matches", "(Ljava/lang/String;)Z"),
                If(BlockType::Result(PAYLOAD)),
            ]);
            attribute!(attr);
            c.extend([
                Else,
                lit(l, "font-size: "),
                LocalGet(6),
                concat!(),
                LocalSet(6),
            ]);
            attribute!("STYLE");
            c.push(End);
        } else {
            attribute!(attr);
        }
        c.extend([LocalGet(6), call!(SIMPLE, "addAttribute", ADD), Br(1), End]);
    }
    for (key, tags) in [
        ("FONT_WEIGHT", &[("bold", "B")][..]),
        ("FONT_STYLE", &[("italic", "I")][..]),
        (
            "TEXT_DECORATION",
            &[("underline", "U"), ("line-through", "STRIKE")][..],
        ),
        ("VERTICAL_ALIGN", &[("sup", "SUP"), ("sub", "SUB")][..]),
    ] {
        matches_key!(key);
        c.push(If(E));
        for &(value, tag) in tags {
            c.extend([
                LocalGet(6),
                lit(l, value),
                call!(STR, "contains", "(Ljava/lang/CharSequence;)Z"),
            ]);
            if key == "FONT_WEIGHT" {
                for n in ["500", "600", "700", "800", "900"] {
                    c.extend([LocalGet(6), lit(l, n), call!(STR, "equals", BOOL), I32Or]);
                }
            }
            c.push(LocalGet(3));
            tag!(tag);
            c.extend([
                call!(SIMPLE, "isDefined", BOOL),
                I32Eqz,
                I32And,
                If(E),
                LocalGet(3),
            ]);
            tag!(tag);
            field_value!(SIMPLE, "EMPTY", SET);
            c.extend([call!(SIMPLE, "addAttribute", ADD), End]);
        }
        c.extend([Br(1), End]);
    }
    matches_key!("TEXT_ALIGN");
    c.push(LocalGet(1));
    field_value!(STYLE, "NameAttribute", VALUE);
    c.push(call!(ATTR, "getAttribute", GET));
    tag!("TABLE");
    c.extend([RefEq, I32Eqz, I32And, If(E), LocalGet(3)]);
    attribute!("ALIGN");
    c.extend([LocalGet(6), call!(SIMPLE, "addAttribute", ADD), Br(1), End]);
    c.extend([
        LocalGet(7),
        LocalGet(7),
        call!(STR, "length", "()I"),
        If(BlockType::Result(PAYLOAD)),
        lit(l, "; "),
        Else,
        lit(l, ""),
        End,
        concat!(),
        LocalGet(5),
        show!(),
        concat!(),
        lit(l, ": "),
        concat!(),
        LocalGet(6),
        concat!(),
        LocalSet(7),
        Br(0),
        End,
        End,
        LocalGet(7),
        call!(STR, "length", "()I"),
        If(E),
        LocalGet(3),
    ]);
    attribute!("STYLE");
    c.extend([
        LocalGet(7),
        call!(SIMPLE, "addAttribute", ADD),
        End,
        LocalGet(3),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 6], c))
}
