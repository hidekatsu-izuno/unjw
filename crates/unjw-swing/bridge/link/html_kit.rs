//! Parser callbacks and document properties for the HTML editor.
use super::*;
use unjw_swing::api::{
    editor_kit::{MIME, READ, STYLED, WRITE},
    html_kit::{TAG, *},
    html_parser::{PARSE, PARSER as PARSER_CLASS},
    html_structure::{BUILD, RECORD, RECORDS},
    html_writer::{HTML_RANGE, HTML_WRITER, MINIMAL, MINIMAL_RANGE},
    styled,
    text::{BASE_DOC, INSERT_TEXT},
};
const E: BlockType = BlockType::Empty;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const STR: &str = "java/lang/String";
const BUILDER: &str = "java/lang/StringBuilder";
const SB: &str = "Ljava/lang/StringBuilder;";
const HTML_DOC: &str = "Ljavax/swing/text/html/HTMLDocument;";
pub(super) fn priority<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    key: &str,
    property: &str,
    default: i32,
    locals: &mut Vec<ValType>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let integer = "java/lang/Integer";
    c.extend([
        LocalGet(0),
        Call(
            l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                .1,
        ),
    ]);
    if key.starts_with("set") {
        if default < 0 {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
            ]);
        }
        c.extend([
            LocalGet(1),
            Call(l.call(
                class,
                &method(integer, "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?),
        ]);
        if default < 0 {
            c.push(End);
        }
        c.push(Call(
            l.virtual_call(class, &method(BASE_DOC, "putProperty", PUT), false)?
                .0,
        ));
    } else {
        locals.push(PAYLOAD);
        c.extend([
            Call(
                l.virtual_call(class, &method(BASE_DOC, "getProperty", GET), false)?
                    .0,
            ),
            LocalTee(1),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(default),
            Else,
            LocalGet(1),
            Call(
                l.virtual_call(class, &method(integer, "intValue", "()I"), false)?
                    .0,
            ),
            End,
        ]);
    }
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n == KIT && k == "getAccessibleContext" {
        return super::editor_kit::access::bind(l, class, m);
    }
    let next = 1 + l.signature(d)?.params.len() as u32;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])}}
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! global {
        ($name:expr,$desc:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: KIT.into(),
                    name: $name.into(),
                    descriptor: $desc.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    macro_rules! new{($name:expr,$ctor:expr $(,$arg:expr)*)=>{{
let id=l.allocate(class,$name)?;let init=l.construct(class,&method($name,"<init>",$ctor),id,id)?.context("HTML delegate")?;
c.extend([l.new_object(id),LocalTee(next),$($arg,)* Call(init),LocalGet(next)]);
}}}
    macro_rules! parent{($name:expr,$ctor:expr $(,$arg:expr)*)=>{{
let id=l.classes.load($name)?;let init=l.construct(class,&method($name,"<init>",$ctor),id,class)?.context("HTML superclass")?;
c.extend([LocalGet(0),$($arg,)* Call(init)]);
}}}
    match (n, k) {
        (KIT, "<init>") => {
            parent!(STYLED, "()V");
            put!("auto", "Z", I32Const(1));
            for (key, shape) in [("DefaultCursor", 0), ("LinkCursor", 12)] {
                put!(
                    key,
                    CURSOR,
                    I32Const(shape),
                    Call(l.call(
                        class,
                        &method(
                            "java/awt/Cursor",
                            "getPredefinedCursor",
                            "(I)Ljava/awt/Cursor;"
                        ),
                        false
                    )?)
                );
            }
        }
        (KIT, "getDefaultCursor" | "getLinkCursor") => get!(&k[3..], CURSOR),
        (KIT, "setDefaultCursor" | "setLinkCursor") => put!(&k[3..], CURSOR, LocalGet(1)),
        (KIT, "getContentType") => c.push(lit!("text/html")),
        (KIT, "isAutoFormSubmission") => get!("auto", "Z"),
        (KIT, "setAutoFormSubmission") => put!("auto", "Z", LocalGet(1)),
        (KIT, "setStyleSheet") => c.extend([LocalGet(1), GlobalSet(global!("sharedStyles", SS))]),
        (KIT, "getStyleSheet" | "getParser" | "getViewFactory") => {
            let (index, ty) = if k == "getViewFactory" {
                (
                    global!("defaultFactory", "Ljavax/swing/text/ViewFactory;"),
                    unjw_swing::api::html_views::FACTORY,
                )
            } else if k == "getStyleSheet" {
                (global!("sharedStyles", SS), SHEET)
            } else {
                (global!("defaultParser", PARSER), DELEGATE)
            };
            locals.push(PAYLOAD);
            c.extend([GlobalGet(index), RefIsNull, If(E)]);
            new!(ty, "()V");
            c.extend([GlobalSet(index), End, GlobalGet(index)]);
        }
        (KIT, "createDefaultDocument") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            new!(SHEET, "()V");
            c.extend([
                LocalTee(2),
                LocalGet(0),
                call!(KIT, "getStyleSheet", GET_SS),
                call!(SHEET, "addStyleSheet", SET_SS),
            ]);
            new!(DOC, SET_SS, LocalGet(2));
            c.extend([
                LocalGet(0),
                call!(KIT, "getParser", GET_PARSER),
                call!(DOC, "setParser", SET_PARSER),
                LocalGet(1),
                I32Const(4),
                call!(BASE_DOC, "setAsynchronousLoadPriority", "(I)V"),
                LocalGet(1),
                I32Const(100),
                call!(DOC, "setTokenThreshold", "(I)V"),
                LocalGet(1),
            ]);
        }
        (KIT, "write") => {
            locals.push(PAYLOAD);
            for (ty, writer, ctor) in [
                (DOC, HTML_WRITER, HTML_RANGE),
                (styled::DOC, MINIMAL, MINIMAL_RANGE),
            ] {
                let id = l.classes.load(ty)?;
                c.extend([LocalGet(2), RefTestNonNull(HeapType::Concrete(id)), If(E)]);
                new!(
                    writer,
                    ctor,
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4)
                );
                c.extend([call!(writer, "write", "()V"), Return, End]);
            }
            c.extend((0..next).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(STYLED, k, WRITE), false)?.0,
            ));
        }
        (KIT, "insertHTML") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!(BASE_DOC, "getLength", "()I"),
                I32GtS,
                If(E),
            ]);
            super::text::bad_location(l, class, 7, "Invalid location", 2, &mut c)?;
            c.extend([
                End,
                LocalGet(1),
                call!(DOC, "getParser", GET_PARSER),
                LocalTee(8),
                RefIsNull,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(KIT, "getParser", GET_PARSER),
                LocalTee(8),
                call!(DOC, "setParser", SET_PARSER),
                End,
                LocalGet(1),
                LocalGet(2),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                call!(DOC, "getReader", GET_INSERT),
                LocalSet(9),
                LocalGet(8),
            ]);
            new!("java/io/StringReader", "(Ljava/lang/String;)V", LocalGet(3));
            c.extend([
                LocalGet(9),
                LocalGet(1),
                lit!("IgnoreCharsetDirective"),
                call!(BASE_DOC, "getProperty", GET),
                LocalTee(7),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
                LocalGet(7),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                End,
                call!(PARSER_CLASS, "parse", PARSE),
                LocalGet(9),
                call!(CALLBACK, "flush", "()V"),
            ]);
        }
        (KIT, "read") => {
            let ty = l.classes.load(DOC)?;
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(ty)),
                I32Eqz,
                If(E),
            ]);
            c.extend((0..next).map(LocalGet));
            c.extend([
                Call(l.special_call(class, &method(STYLED, k, READ), false)?.0),
                Return,
                End,
            ]);

            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(3),
                LocalGet(2),
                call!(BASE_DOC, "getLength", "()I"),
                I32GtS,
                If(E),
            ]);
            super::text::bad_location(l, class, 4, "Invalid location", 3, &mut c)?;
            c.extend([
                End,
                LocalGet(2),
                call!(DOC, "getParser", GET_PARSER),
                LocalTee(4),
                RefIsNull,
                If(E),
                LocalGet(2),
                LocalGet(0),
                call!(KIT, "getParser", GET_PARSER),
                LocalTee(4),
                call!(DOC, "setParser", SET_PARSER),
                End,
                LocalGet(2),
                LocalGet(3),
                call!(DOC, "getReader", GET_READER),
                LocalSet(5),
                LocalGet(4),
                LocalGet(1),
                LocalGet(5),
                LocalGet(2),
                lit!("IgnoreCharsetDirective"),
                call!(BASE_DOC, "getProperty", GET),
                LocalTee(6),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
                LocalGet(6),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                End,
                call!(PARSER_CLASS, "parse", PARSE),
                LocalGet(5),
                call!(CALLBACK, "flush", "()V"),
            ]);
        }
        (DOC, "<init>") => {
            if d == "()V" {
                locals.push(PAYLOAD);
                new!(SHEET, "()V");
                c.push(LocalSet(1));
            }
            if d == WITH_DATA {
                parent!(
                    styled::DOC,
                    "(Ljavax/swing/text/AbstractDocument$Content;Ljavax/swing/text/StyleContext;)V",
                    LocalGet(1),
                    LocalGet(2)
                );
            } else {
                parent!(
                    styled::DOC,
                    "(Ljavax/swing/text/StyleContext;)V",
                    LocalGet(1)
                );
            }
            put!("css", SS, LocalGet(if next == 3 { 2 } else { 1 }));
            put!("preservesUnknownTags", "Z", I32Const(1));
            put!(
                "htmlRoot",
                unjw_swing::api::element_cursor::NODE,
                LocalGet(0),
                call!(
                    DOC,
                    "createDefaultRoot",
                    unjw_swing::api::element_buffer::ROOT
                )
            );
        }
        (DOC, "getStyleSheet") => get!("css", SS),
        (DOC, "getBase") => get!("base", URL),
        (DOC, "setBase") => {
            put!("base", URL, LocalGet(1));
            get!("css", SS);
            c.extend([LocalGet(1), call!(SHEET, "setBase", SET_BASE)]);
        }
        (DOC, "getParser") => {
            locals.push(PAYLOAD);
            let parser = l.classes.load(PARSER_CLASS)?;
            c.extend([
                LocalGet(0),
                lit!("__PARSER__"),
                call!(BASE_DOC, "getProperty", GET),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(parser)),
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            get!("parser", PARSER);
        }
        (DOC, "setParser") => {
            put!("parser", PARSER, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("__PARSER__"),
                RefNull(NULL_REF),
                call!(BASE_DOC, "putProperty", PUT),
            ]);
        }
        (DOC, "getPreservesUnknownTags") => get!("preservesUnknownTags", "Z"),
        (DOC, "setPreservesUnknownTags") => put!("preservesUnknownTags", "Z", LocalGet(1)),
        (DOC, "setTokenThreshold" | "getTokenThreshold") => priority(
            l,
            class,
            k,
            "token threshold",
            i32::MAX,
            &mut locals,
            &mut c,
        )?,
        (DOC, "getReader") if d == GET_INSERT => {
            locals.push(PAYLOAD);
            new!(
                READER,
                READ_INSERT,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4)
            );
        }
        (DOC, "getReader") => {
            locals.push(PAYLOAD);
            new!(READER, READ_INIT, LocalGet(0), LocalGet(1));
        }
        (READER, "<init>") => {
            parent!(CALLBACK, "()V");
            locals.push(PAYLOAD);
            put!("doc", HTML_DOC, LocalGet(1));
            if d == READ_INSERT {
                put!("fragment", "Z", I32Const(1));
                put!("popDepth", "I", LocalGet(3));
                put!("pushDepth", "I", LocalGet(4));
                put!("insertTag", TAG, LocalGet(5));
            }
            put!("position", "I", LocalGet(2));
            new!(BUILDER, "()V");
            c.push(LocalSet(next));
            put!("text", SB, LocalGet(next));
            new!("java/util/ArrayList", "()V");
            c.push(LocalSet(next));
            put!("records", RECORDS, LocalGet(next));
            c.extend([LocalGet(0), call!(READER, "initializeTagActions", "()V")]);
        }
        (READER, "handleEndOfLineString") => {
            get!("doc", HTML_DOC);
            c.extend([
                lit!(unjw_swing::api::editor_kit::EOL),
                LocalGet(1),
                call!(BASE_DOC, "putProperty", PUT),
            ]);
        }
        (READER, "flush") => {
            get!("fragment", "Z");
            c.push(If(E));
            get!("doc", HTML_DOC);
            c.push(LocalGet(0));
            get!("position", "I");
            get!("insertTag", TAG);
            get!("popDepth", "I");
            get!("pushDepth", "I");
            c.extend([
                call!(DOC, "insertFragment", unjw_swing::api::html_edit::INSERT),
                Else,
            ]);
            get!("doc", HTML_DOC);
            get!("position", "I");
            get!("text", SB);
            c.extend([
                call!(BUILDER, "toString", MIME),
                RefNull(NULL_REF),
                call!(BASE_DOC, "insertString", INSERT_TEXT),
            ]);
            get!("position", "I");
            c.extend([I32Eqz, If(E)]);
            get!("doc", HTML_DOC);
            get!("records", RECORDS);
            c.extend([call!(DOC, "buildTree", BUILD), End, End]);
            get!("text", SB);
            c.extend([I32Const(0), call!(BUILDER, "setLength", "(I)V")]);
            get!("parseBuffer", unjw_swing::api::html_reader::VECTOR);
            c.push(call!("java/util/Vector", "removeAllElements", "()V"));
        }
        (READER, _) => {
            let chars = l.classes.load("[C")?;
            locals.push(ValType::I32);
            get!("text", SB);
            c.push(LocalGet(1));
            let op = match k {
                "handleText" | "appendText" => 0,
                "handleStartTag" | "appendStart" => 1,
                "handleEndTag" | "appendEnd" => 2,
                "handleSimpleTag" | "appendSimple" => 3,
                _ => bail!("unknown parser callback {m:?}"),
            };
            if op == 0 {
                use unjw_swing::text::html::flow;
                let string = l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?;
                get!("state", "I");
                c.extend([I32Const(flow::TITLE), I32And, If(E)]);
                get!("doc", HTML_DOC);
                c.extend([
                    lit!("title"),
                    LocalGet(1),
                    Call(string),
                    call!(BASE_DOC, "putProperty", PUT),
                    End,
                ]);
                get!("state", "I");
                c.extend([I32Const(flow::STYLE), I32And, If(E)]);
                get!("doc", HTML_DOC);
                c.extend([
                    call!(DOC, "getStyleSheet", GET_SS),
                    LocalGet(1),
                    Call(string),
                    call!(SHEET, "addRule", "(Ljava/lang/String;)V"),
                    End,
                ]);
            }
            if op != 0 {
                c.extend([
                    call!(unjw_swing::api::html::TAG, "toString", MIME),
                    call!(STR, "toCharArray", "()[C"),
                ]);
            }
            c.extend([cast(chars), I32Const(op)]);
            get!("state", "I");
            c.extend([
                Call(l.import(Import::SwingHtmlContent)),
                LocalSet(next),
                call!(BUILDER, "append", "([C)Ljava/lang/StringBuilder;"),
                Drop,
            ]);
            put!("state", "I", LocalGet(next));
            c.extend([
                LocalGet(0),
                I32Const(op),
                LocalGet(1),
                if matches!(op, 1 | 3) {
                    LocalGet(2)
                } else {
                    RefNull(NULL_REF)
                },
            ]);
            get!("text", SB);
            c.extend([
                call!(BUILDER, "length", "()I"),
                call!(READER, "record", RECORD),
            ]);
        }
        _ => bail!("unknown HTML method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
