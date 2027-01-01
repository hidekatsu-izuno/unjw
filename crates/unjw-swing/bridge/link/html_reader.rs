//! HTMLReader dispatches registered actions in the guest, then sends their
//! original or transformed tag records to the Rust document builder.
use super::*;
use unjw_swing::api::{
    attributes::{ADD, ALL, ATTR, GET, MUT, PARENT, SET, SIMPLE, STYLE, VALUE},
    css, html as h,
    html_kit::{self, DOC, READER},
    html_reader as action,
    html_writer::OPTION,
    text,
};
mod forms;
mod hooks;
mod tags;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const STR: &str = "java/lang/String";
const VECTOR: &str = "java/util/Vector";
const TABLE: &str = "java/util/Hashtable";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const ADD_ELEMENT: &str = "(Ljava/lang/Object;)V";
const DOC_TYPE: &str = "Ljavax/swing/text/html/HTMLDocument;";
fn key<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    o: &str,
    k: &str,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let id = l.classes.load(o)?;
    let ty = match o {
        h::TAG => h::TAG_TYPE,
        h::ATTRIBUTE => h::ATTRIBUTE_TYPE,
        css::KEY => css::KEY_TYPE,
        _ => VALUE,
    };
    let index = l
        .field(
            class,
            m,
            &FieldRef {
                class: o.into(),
                name: k.into(),
                descriptor: ty.into(),
            },
            true,
            false,
        )?
        .index;
    c.extend([Call(l.initialize(id)), GlobalGet(index)]);
    Ok(())
}
fn new<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    ty: &str,
    i: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let id = l.allocate(class, ty)?;
    let ctor = l
        .construct(class, &method(ty, "<init>", "()V"), id, id)?
        .context("HTMLReader container")?;
    c.extend([l.new_object(id), LocalTee(i), Call(ctor)]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    if matches!(n, action::FIXED | action::AREA) {
        return forms::document(l, class, m, c);
    }
    if n != READER {
        return tags::bind(l, class, m, c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ATTR | MUT))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, READER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, READER, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! key {
        ($t:expr,$k:expr) => {
            key(l, class, m, $t, $k, &mut c)?
        };
    }
    macro_rules! string {
        () => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
            ])
        };
    }
    match k {
        "initializeTagActions" => {
            locals.push(PAYLOAD);
            for (ty, name, d) in [
                (VECTOR, "styleStack", action::VECTOR),
                (VECTOR, "parseBuffer", action::VECTOR),
                (TABLE, "tagMap", action::TABLE),
                (SIMPLE, "charAttr", action::MUTABLE),
            ] {
                new(l, class, ty, 1, &mut c)?;
                put!(name, d, LocalGet(1));
            }
            for &(ty, tags) in action::TAGS {
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", action::INIT), id, id)?
                    .context("tag action")?;
                c.extend([l.new_object(id), LocalTee(1), LocalGet(0), Call(init)]);
                for tag in tags.split_ascii_whitespace() {
                    get!("tagMap", action::TABLE);
                    key!(h::TAG, tag);
                    c.extend([LocalGet(1), call!(TABLE, "put", PUT), Drop]);
                }
            }
        }
        "ownerDocument" => get!("doc", DOC_TYPE),
        "registerTag" => {
            get!("tagMap", action::TABLE);
            c.extend([LocalGet(1), LocalGet(2), call!(TABLE, "put", PUT), Drop]);
        }
        "handleStartTag" | "handleEndTag" | "handleSimpleTag" => {
            let end = k == "handleEndTag";
            let simple = k == "handleSimpleTag";
            let temp = if end { 3 } else { 4 };
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("finished", "Z");
            c.extend([If(E), Return, End]);
            if end {
                c.push(LocalGet(1));
                key!(h::TAG, "HTML");
                c.extend([RefEq, If(E)]);
                put!("finished", "Z", I32Const(1));
                c.push(End);
            } else {
                put!("styleAttributes", SET, RefNull(NULL_REF));
                // Decode inline style declarations before invoking user actions.
                c.push(LocalGet(2));
                key!(h::ATTRIBUTE, "STYLE");
                c.extend([
                    call!(ATTR, "getAttribute", GET),
                    LocalTee(temp + 1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                    If(E),
                    LocalGet(2),
                ]);
                key!(h::ATTRIBUTE, "STYLE");
                c.extend([call!(MUT, "removeAttribute", ADD_ELEMENT), LocalGet(2)]);
                get!("doc", DOC_TYPE);
                c.extend([
                    call!(DOC, "getStyleSheet", html_kit::GET_SS),
                    LocalGet(temp + 1),
                    call!(css::SHEET, "getDeclaration", css::GET_DECL),
                    LocalTee(temp + 1),
                    call!(MUT, "addAttributes", ALL),
                ]);
                put!("styleAttributes", SET, LocalGet(temp + 1));
                c.push(End);
            }
            get!("tagMap", action::TABLE);
            c.extend([
                LocalGet(1),
                call!(TABLE, "get", GET),
                LocalTee(temp),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            if !end {
                c.extend([
                    LocalGet(temp),
                    LocalGet(1),
                    LocalGet(2),
                    call!(action::ACTION, "start", action::START),
                ]);
            }
            if end || simple {
                c.extend([
                    LocalGet(temp),
                    LocalGet(1),
                    call!(action::ACTION, "end", action::END),
                ]);
            }
            c.extend([Return, End]);
            if simple {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(h::UNKNOWN)?)),
                    If(E),
                ]);
                get!("doc", DOC_TYPE);
                c.extend([
                    call!(DOC, "getPreservesUnknownTags", "()Z"),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(READER, "addSpecialElement", action::START),
                    End,
                    Return,
                    End,
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            if !end {
                c.push(LocalGet(3));
            }
            c.push(call!(
                READER,
                if end {
                    "appendEnd"
                } else if simple {
                    "appendSimple"
                } else {
                    "appendStart"
                },
                if end { html_kit::STOP } else { html_kit::START }
            ));
        }
        "handleText" => {
            use unjw_swing::text::html::flow;
            get!("finished", "Z");
            c.extend([If(E), Return, End]);
            get!("state", "I");
            c.extend([
                I32Const(flow::TITLE | flow::STYLE),
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(READER, "appendText", "([CI)V"),
                Return,
                End,
            ]);
            get!("textAreaDocument", "Ljavax/swing/text/PlainDocument;");
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(READER, "textAreaContent", "([C)V"),
                Return,
                End,
            ]);
            get!("option", action::OPTION);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("option", action::OPTION);
            string!();
            c.extend([
                call!(OPTION, "setLabel", "(Ljava/lang/String;)V"),
                Return,
                End,
            ]);
            get!("inPre", "Z");
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(READER, "preContent", "([C)V"),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                LocalGet(1),
                cast(l.classes.load("[C")?),
                ArrayLen,
                call!(READER, "addContent", "([CII)V"),
            ]);
        }
        "handleComment" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("finished", "Z");
            get!("depth", "I");
            c.extend([I32Eqz, I32Or, If(E)]);
            get!("doc", DOC_TYPE);
            c.extend([
                lit!("AdditionalComments"),
                call!(DOC, "getProperty", GET),
                LocalTee(3),
                RefIsNull,
                If(E),
            ]);
            new(l, class, VECTOR, 3, &mut c)?;
            get!("doc", DOC_TYPE);
            c.extend([
                lit!("AdditionalComments"),
                LocalGet(3),
                call!(DOC, "putProperty", ADD),
                End,
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(VECTOR)?)),
                If(E),
                LocalGet(3),
            ]);
            string!();
            c.extend([call!(VECTOR, "addElement", ADD_ELEMENT), End, Return, End]);
            get!("state", "I");
            c.extend([
                I32Const(unjw_swing::text::html::flow::STYLE),
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(READER, "appendText", "([CI)V"),
                Else,
            ]);
            get!("doc", DOC_TYPE);
            c.extend([call!(DOC, "getPreservesUnknownTags", "()Z"), If(E)]);
            new(l, class, SIMPLE, 3, &mut c)?;
            c.push(LocalGet(3));
            key!(h::ATTRIBUTE, "COMMENT");
            string!();
            c.extend([call!(SIMPLE, "addAttribute", ADD), LocalGet(0)]);
            key!(h::TAG, "COMMENT");
            c.extend([
                LocalGet(3),
                call!(READER, "addSpecialElement", action::START),
                End,
                End,
            ]);
            get!("tagMap", action::TABLE);
            key!(h::TAG, "COMMENT");
            c.extend([
                call!(TABLE, "get", GET),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            new(l, class, SIMPLE, 3, &mut c)?;
            c.push(LocalGet(4));
            key!(h::TAG, "COMMENT");
            c.extend([
                LocalGet(3),
                call!(action::ACTION, "start", action::START),
                LocalGet(4),
            ]);
            key!(h::TAG, "COMMENT");
            c.extend([call!(action::ACTION, "end", action::END), End]);
        }
        _ => return hooks::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
