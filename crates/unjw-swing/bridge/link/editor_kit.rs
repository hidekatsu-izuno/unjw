//! Connect the editor kits to application-supplied documents and streams.
use super::*;
use unjw_swing::api::{
    attributes::{ALL, ATTR, MUT, PARENT, SIMPLE, STYLE, VALUE},
    editor_kit::*,
    element_cursor::NODE,
    styled,
    text::{DOC, ELEMENT, GET_DOC, GET_LINE, INSERT_TEXT, PLAIN, TEXT_COMPONENT},
};
const STR: &str = "java/lang/String";
const E: BlockType = BlockType::Empty;
pub(super) mod access;
mod page;
mod pane;
mod registry;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if unjw_swing::api::editor_kit::access::handles(n) || n == PANE && k == "getAccessibleContext" {
        return access::bind(l, class, m);
    }
    use unjw_swing::api::editor_kit::page as pg;
    if matches!(n, pg::LOADER | pg::INSTALL) || n == PANE && pg::handles(k, d) {
        return page::bind(l, class, m);
    }
    if n == PANE && unjw_swing::api::editor_kit::registry::handles(k) {
        return registry::bind(l, class, m);
    }
    if matches!(
        n,
        PANE | RICH | unjw_swing::api::editor_kit::pane::PLAIN_KIT
    ) {
        return pane::bind(l, class, m);
    }
    if k == "getActions" {
        if n == STYLED {
            return super::styled_actions::actions(l, class, m);
        }
        return super::text_actions::actions(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let next = 1 + l.signature(d)?.params.len() as u32;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, DOC | ATTR | MUT | ELEMENT),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])}}
    macro_rules! new{($name:expr,$ctor:expr $(,$arg:expr)*)=>{{
let id=l.allocate(class,$name)?;let init=l.construct(class,&method($name,"<init>",$ctor),id,id)?.context("editor kit delegate")?;
c.extend([l.new_object(id),LocalTee(next),$($arg,)* Call(init),LocalGet(next)]);
}}}
    match k {
        "<init>" | "clone" => {
            if k == "clone" {
                c.extend([LocalGet(0), Call(l.object_clone()), LocalSet(0)]);
            }
            if n == STYLED {
                locals.push(PAYLOAD);
                new!(SIMPLE, "()V");
                c.push(LocalSet(next));
                put!("inputAttributes", INPUT_SET, LocalGet(next));
                if k == "clone" {
                    put!("currentRun", NODE, RefNull(NULL_REF));
                    put!("currentParagraph", NODE, RefNull(NULL_REF));
                }
            }
            if k == "clone" {
                c.push(LocalGet(0));
            }
        }
        "install" | "deinstall" if n == KIT => {}
        "getContentType" => c.push(lit!("text/plain")),
        "createCaret" => c.push(RefNull(NULL_REF)),
        "getViewFactory" if n == STYLED => {
            locals.push(PAYLOAD);
            new!(unjw_swing::api::text_views::FACTORY, "()V");
        }
        "getViewFactory" => c.push(RefNull(NULL_REF)),
        "createDefaultDocument" => {
            locals.push(PAYLOAD);
            let name = if n == STYLED { styled::DOC } else { PLAIN };
            new!(name, "()V");
        }
        "getInputAttributes" if n == DEFAULT => c.push(RefNull(NULL_REF)),
        "getInputAttributes" => get!("inputAttributes", INPUT_SET),
        "getCharacterAttributeRun" => get!("currentRun", NODE),
        "deinstall" => {
            put!("currentRun", NODE, RefNull(NULL_REF));
            put!("currentParagraph", NODE, RefNull(NULL_REF));
        }
        "install" => {
            locals.extend([PAYLOAD, ValType::I32]);
            let ty = l.classes.load(styled::DOC)?;
            c.extend([
                LocalGet(1),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(ty)),
                If(E),
                LocalGet(1),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                LocalSet(3),
            ]);
            put!(
                "currentParagraph",
                NODE,
                LocalGet(2),
                LocalGet(3),
                call!(styled::DOC, "getParagraphElement", GET_LINE)
            );
            put!(
                "currentRun",
                NODE,
                LocalGet(2),
                LocalGet(3),
                call!(styled::DOC, "getCharacterElement", GET_LINE)
            );
            c.push(LocalGet(0));
            get!("currentRun", NODE);
            get!("inputAttributes", INPUT_SET);
            c.extend([call!(STYLED, "createInputAttributes", COPY), End]);
        }
        "createInputAttributes" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getAttributes", PARENT),
                LocalTee(3),
                call!(ATTR, "getAttributeCount", "()I"),
                LocalGet(1),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalGet(1),
                call!(ELEMENT, "getStartOffset", "()I"),
                I32Sub,
                I32Const(1),
                I32GtS,
                I32Or,
                LocalGet(1),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalGet(1),
                call!(ELEMENT, "getDocument", GET_DOC),
                call!(DOC, "getLength", "()I"),
                I32LtS,
                I32Or,
                If(E),
                LocalGet(2),
                LocalGet(2),
                call!(MUT, "removeAttributes", ALL),
                LocalGet(2),
                LocalGet(3),
                call!(MUT, "addAttributes", ALL),
            ]);
            let st = l.classes.load(STYLE)?;
            c.push(Call(l.initialize(st)));
            for key in [
                "ComponentAttribute",
                "IconAttribute",
                "ElementNameAttribute",
                "ComposedTextAttribute",
            ] {
                c.push(LocalGet(2));
                if key == "ElementNameAttribute" {
                    c.push(lit!("$ename"));
                } else {
                    let index = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: STYLE.into(),
                                name: key.into(),
                                descriptor: VALUE.into(),
                            },
                            true,
                            false,
                        )?
                        .index;
                    c.push(GlobalGet(index));
                }
                c.push(call!(MUT, "removeAttribute", "(Ljava/lang/Object;)V"));
            }
            c.push(End);
        }
        "read" if d == READ => {
            locals.push(ValType::I32);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(0),
                call!(DEFAULT, "getInputAttributes", INPUT),
                I32Const(4096),
                l.new_array(chars),
                RefFunc(vf!("java/io/Reader", "read", "([CII)I")),
                RefFunc(vf!(DOC, "getLength", "()I")),
                RefFunc(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(vf!(DOC, "insertString", INSERT_TEXT)),
                Call(l.import(Import::SwingEditorRead)),
                LocalTee(4),
                I32Const(0),
                I32GeS,
                If(E),
                LocalGet(2),
                lit!(EOL),
                LocalGet(4),
                I32Const(2),
                I32Eq,
                If(BlockType::Result(PAYLOAD)),
                lit!("\r\n"),
                Else,
                LocalGet(4),
                If(BlockType::Result(PAYLOAD)),
                lit!("\r"),
                Else,
                lit!("\n"),
                End,
                End,
                call!(
                    DOC,
                    "putProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                End,
            ]);
        }
        "write" if d == WRITE => {
            locals.extend([PAYLOAD, ValType::I32]);
            let writer = "java/io/Writer";
            c.extend([
                LocalGet(3),
                I32Const(0),
                I32LtS,
                LocalGet(3),
                LocalGet(4),
                I32Add,
                LocalGet(2),
                call!(DOC, "getLength", "()I"),
                I32GtS,
                I32Or,
                If(E),
            ]);
            super::text::bad_location(l, class, 5, "DefaultEditorKit.write", 3, &mut c)?;
            c.extend([
                End,
                LocalGet(2),
                lit!(EOL),
                call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(5),
                RefIsNull,
                If(E),
                Call(l.call(
                    class,
                    &method("java/lang/System", "lineSeparator", MIME),
                    false,
                )?),
                LocalSet(5),
                End,
                Block(E),
                Loop(E),
                LocalGet(4),
                I32Const(0),
                I32LeS,
                BrIf(1),
                LocalGet(4),
                I32Const(4096),
                LocalGet(4),
                I32Const(4096),
                I32LtS,
                Select,
                LocalSet(6),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(6),
                call!(DOC, "getText", unjw_swing::api::text::READ),
                lit!("\n"),
                LocalGet(5),
                call!(
                    STR,
                    "replace",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;"
                ),
                call!(writer, "write", "(Ljava/lang/String;)V"),
                LocalGet(3),
                LocalGet(6),
                I32Add,
                LocalSet(3),
                LocalGet(4),
                LocalGet(6),
                I32Sub,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(1),
                call!(writer, "flush", "()V"),
            ]);
        }
        "read" | "write" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            if k == "read" {
                new!(
                    "java/io/InputStreamReader",
                    "(Ljava/io/InputStream;)V",
                    LocalGet(1)
                );
            } else {
                new!(
                    "java/io/OutputStreamWriter",
                    "(Ljava/io/OutputStream;)V",
                    LocalGet(1)
                );
            }
            c.extend((2..next).map(LocalGet));
            c.push(call!(KIT, k, if k == "read" { READ } else { WRITE }));
            if k == "write" {
                c.extend([LocalGet(next), call!("java/io/Writer", "flush", "()V")]);
            }
        }
        _ => bail!("unknown editor kit method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
