//! Parse fragments with the document's configured parser. The Rust editor
//! merges callback records and returns just the changed interval.
use super::*;
use unjw_swing::api::{
    html_edit::*,
    html_kit::*,
    html_parser::{PARSE, PARSER as ENGINE},
    html_structure::{BUILD, RECORDS},
    text::{BASE_DOC, ELEMENT, READ, REPLACE},
};
const E: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const LIST: &str = "java/util/ArrayList";
const TOSTR: &str = "()Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), $t == ELEMENT)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! error {
        ($ty:expr,$message:expr) => {{
            let message = l
                .string_literal(&$message.encode_utf16().collect::<Vec<_>>())
                .1;
            exceptions::throw_new_with_message(l.exception($ty), Call(message), &mut c);
        }};
    }
    if let Some(op) = ACTIONS.iter().position(|x| *x == k) {
        c.extend([
            LocalGet(0),
            LocalGet(0),
            call!(DOC, "getParser", GET_PARSER),
            RefIsNull,
            If(E),
        ]);
        error!(Builtin::IllegalStateException, "No HTMLEditorKit.Parser");
        c.extend([End, LocalGet(1), RefIsNull, If(E), Return, End]);
        if op == 2 {
            c.extend([LocalGet(2), RefIsNull, If(E), Return, End]);
        }
        if matches!(op, 0 | 2 | 3) {
            c.extend([LocalGet(1), call!(ELEMENT, "isLeaf", "()Z"), If(E)]);
            error!(
                Builtin::IllegalArgumentException,
                match op {
                    0 => "Can not set inner HTML of a leaf",
                    2 => "Can not insert HTML after start of a leaf",
                    _ => "Can not set inner HTML before end of leaf",
                }
            );
            c.push(End);
        } else {
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getParentElement", "()Ljavax/swing/text/Element;"),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
        }
        c.extend([
            LocalGet(2),
            RefIsNull,
            If(E),
            Return,
            End,
            LocalGet(1),
            LocalGet(2),
            I32Const(op as i32),
            call!(DOC, "editHtml", APPLY),
        ]);
    } else if k == "htmlChars" {
        field(
            class,
            read_slot(l, class, m, READER, "text", "Ljava/lang/StringBuilder;")?,
            0,
            &mut c,
        );
        c.extend([
            call!("java/lang/StringBuilder", "toString", TOSTR),
            call!(STR, "toCharArray", "()[C"),
        ]);
    } else if k == "replayHtml" {
        for (i, method_name, sig) in [
            (0, "appendText", "([CI)V"),
            (1, "appendStart", START),
            (2, "appendEnd", STOP),
            (3, "appendSimple", START),
        ] {
            c.extend([
                LocalGet(1),
                I32Const(i),
                I32Eq,
                If(E),
                LocalGet(0),
                LocalGet(2),
            ]);
            if i == 1 || i == 3 {
                c.push(LocalGet(3));
            }
            c.extend([I32Const(0), call!(READER, method_name, sig), Return, End]);
        }
    } else {
        // 4 fragment reader, 5 merged reader, 6 input then changed chars, 7 length, 8 offset
        let inserting = k == "insertFragment";
        let fragment = if inserting { 1 } else { 4 };
        let merged = if inserting { 9 } else { 5 };
        if !inserting {
            locals.extend([PAYLOAD, PAYLOAD]);
        }
        locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
        if inserting {
            locals.push(PAYLOAD);
        }
        let reader = l.allocate(class, READER)?;
        let init = l
            .construct(class, &method(READER, "<init>", READ_INIT), reader, reader)?
            .context("HTML edit reader")?;
        for i in (if inserting { merged } else { fragment })..=merged {
            c.extend([
                l.new_object(reader),
                LocalTee(i),
                LocalGet(0),
                I32Const(0),
                Call(init),
            ]);
        }
        if !inserting {
            let sr = "java/io/StringReader";
            let input = l.allocate(class, sr)?;
            let init = l
                .construct(
                    class,
                    &method(sr, "<init>", "(Ljava/lang/String;)V"),
                    input,
                    input,
                )?
                .context("fragment source")?;
            c.extend([
                l.new_object(input),
                LocalTee(6),
                LocalGet(2),
                Call(init),
                LocalGet(0),
                call!(DOC, "getParser", GET_PARSER),
                LocalGet(6),
                LocalGet(4),
                I32Const(1),
                call!(ENGINE, "parse", PARSE),
            ]);
        }
        let chars = l.classes.load("[C")?;
        field(
            class,
            read_slot(l, class, m, DOC, "sourceRecords", RECORDS)?,
            0,
            &mut c,
        );
        field(
            reader,
            read_slot(l, class, m, READER, "records", RECORDS)?,
            fragment,
            &mut c,
        );
        c.extend([LocalGet(merged)]);
        if inserting {
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.string_literal(&[]).1),
                Else,
                LocalGet(3),
                call!(unjw_swing::api::html::TAG, "toString", TOSTR),
                End,
            ]);
        } else {
            c.extend([LocalGet(1), call!(ELEMENT, "getName", TOSTR)]);
        }
        c.extend([
            call!(STR, "toCharArray", "()[C"),
            cast(chars),
            LocalGet(0),
            I32Const(0),
            LocalGet(0),
            call!(BASE_DOC, "getLength", "()I"),
            call!(BASE_DOC, "getText", READ),
            call!(STR, "toCharArray", "()[C"),
            cast(chars),
        ]);
        if inserting {
            c.extend([LocalGet(4), I32Const(6), I32Add, LocalGet(2), LocalGet(5)]);
        } else {
            c.extend([
                LocalGet(3),
                LocalGet(1),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(1),
                call!(ELEMENT, "getEndOffset", "()I"),
            ]);
        }
        c.extend([
            RefFunc(vf!(LIST, "size", "()I")),
            RefFunc(vf!(LIST, "get", "(I)Ljava/lang/Object;")),
            RefFunc(vf!("java/lang/Integer", "intValue", "()I")),
            RefFunc(vf!(unjw_swing::api::html::TAG, "toString", TOSTR)),
            RefFunc(vf!(STR, "toCharArray", "()[C")),
            RefFunc(vf!(READER, "replayHtml", REPLAY)),
            RefFunc(vf!(READER, "htmlChars", "()[C")),
            Call(l.import(Import::SwingHtmlEdit)),
            LocalSet(6),
            LocalSet(7),
            LocalTee(8),
            I32Const(0),
            I32LtS,
            If(E),
            Return,
            End,
            LocalGet(0),
            LocalGet(8),
            LocalGet(7),
            LocalGet(6),
            Call(l.call(
                class,
                &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                false,
            )?),
            RefNull(NULL_REF),
            call!(BASE_DOC, "replace", REPLACE),
            LocalGet(0),
        ]);
        field(
            reader,
            read_slot(l, class, m, READER, "records", RECORDS)?,
            merged,
            &mut c,
        );
        c.push(call!(DOC, "buildTree", BUILD));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
