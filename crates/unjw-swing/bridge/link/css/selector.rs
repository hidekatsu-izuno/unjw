//! Build the selector from the leaf toward the document root. Inline tags
//! carry their ID and class in a nested AttributeSet, unlike block tags.
use super::*;
use unjw_swing::api::{
    html,
    text::{ELEMENT, GET_ROOT},
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $d),
                    matches!($t, attr::ATTR | ELEMENT),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! constant {
        ($t:expr,$key:expr,$desc:expr) => {{
            let id = l.classes.load($t)?;
            let slot = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: $desc.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(slot)]);
        }};
    }
    macro_rules! concat {
        () => {
            call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
        };
    }
    macro_rules! string {
        () => {
            call!(OBJ, "toString", spec::GET_TEXT)
        };
    }
    macro_rules! read {
        () => {
            call!(attr::ATTR, "getAttribute", attr::GET)
        };
    }
    // Locals 3-5 are the accumulated path, current attributes and component.
    c.extend([
        LocalGet(1),
        RefIsNull,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
        lit!(""),
        LocalSet(3),
        Loop(E),
        LocalGet(2),
        call!(
            ELEMENT,
            "getAttributes",
            "()Ljavax/swing/text/AttributeSet;"
        ),
        LocalSet(4),
        LocalGet(1),
        RefIsNull,
        If(E),
        LocalGet(4),
    ]);
    constant!(attr::STYLE, "NameAttribute", attr::VALUE);
    c.extend([
        read!(),
        LocalSet(5),
        Else,
        LocalGet(1),
        LocalSet(5),
        LocalGet(2),
        call!(ELEMENT, "isLeaf", "()Z"),
        If(E),
        LocalGet(4),
        LocalGet(1),
        read!(),
        LocalTee(4),
    ]);
    let ty = l.classes.load(attr::ATTR)?;
    l.type_test(ty, &mut c);
    c.extend([
        I32Eqz,
        If(E),
        RefNull(NULL_REF),
        LocalSet(4),
        End,
        End,
        End,
        LocalGet(5),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(5),
        string!(),
        LocalSet(5),
        LocalGet(4),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    for (key, suffix) in [("ID", "#"), ("CLASS", ".")] {
        c.push(LocalGet(4));
        constant!(html::ATTRIBUTE, key, html::ATTRIBUTE_TYPE);
        c.extend([
            call!(attr::ATTR, "isDefined", attr::BOOL),
            If(E),
            LocalGet(5),
            lit!(suffix),
            concat!(),
            LocalGet(4),
        ]);
        constant!(html::ATTRIBUTE, key, html::ATTRIBUTE_TYPE);
        c.extend([read!(), string!(), concat!(), LocalSet(5), End]);
    }
    c.extend([
        End,
        LocalGet(1),
        RefIsNull,
        If(E),
        LocalGet(5),
        lit!(" "),
        concat!(),
        LocalSet(5),
        End,
        LocalGet(5),
        LocalGet(3),
        concat!(),
        LocalSet(3),
        End,
        RefNull(NULL_REF),
        LocalSet(1),
        LocalGet(2),
        call!(ELEMENT, "getParentElement", GET_ROOT),
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
        LocalGet(0),
        LocalGet(3),
        call!(spec::SHEET, "getRule", ctx::GET_STYLE),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 3], c))
}
