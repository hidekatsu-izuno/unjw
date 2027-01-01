//! Filename completion updates the editor on the EDT after its guest
//! directory model has delivered the results of a new glob filter.
use super::*;
use unjw_swing::api::{action::ACTION, filechooser::widget::TEXT};
const STR: &str = "java/lang/String";
const STARTS: &str = "(Ljava/lang/String;)Z";
const LATER: &str = "(Ljava/lang/Runnable;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($name:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $name, $ty)?),
            ])
        };
    }
    match k {
        "<init>" => {
            let glob = n == themed::GLOB;
            let base = if glob { FILTER } else { ACTION };
            let id = l.classes.load(base)?;
            let ctor = l
                .construct(
                    class,
                    &method(base, "<init>", if glob { "()V" } else { SET_TEXT }),
                    id,
                    class,
                )?
                .context("completion base")?;
            c.push(LocalGet(0));
            if glob {
                put!("globPattern", TEXT, LocalGet(1));
            } else {
                put!("this$0", themed::OWNER, LocalGet(1));
                c.push(lit!("fileNameCompletion"));
            }
            c.push(Call(ctor));
        }
        "accept" => {
            let arr = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                call!(FILE, "isDirectory", "()Z"),
                If(E),
                I32Const(1),
                Return,
                End,
            ]);
            get!("globPattern", TEXT);
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(arr),
                LocalGet(1),
                call!(FILE, "getName", GET_TEXT),
                call!(STR, "toCharArray", "()[C"),
                cast(arr),
                I32Const(1),
                Call(l.import(Import::SwingChooserGlob)),
            ]);
        }
        "getDescription" => get!("globPattern", TEXT),
        "getFileNameCompletionAction" => {
            locals.push(PAYLOAD);
            get!("fileNameCompletionAction", actions::ACTION_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            let ty = l.allocate(class, themed::COMPLETE)?;
            let ctor = l
                .construct(
                    class,
                    &method(themed::COMPLETE, "<init>", themed::INIT),
                    ty,
                    ty,
                )?
                .context("file completion")?;
            c.extend([l.new_object(ty), LocalTee(1), LocalGet(0), Call(ctor)]);
            put!(
                "fileNameCompletionAction",
                actions::ACTION_TYPE,
                LocalGet(1)
            );
            c.extend([End, LocalGet(1)]);
        }
        "actionPerformed" => {
            get!("this$0", themed::OWNER);
            c.push(call!(SYNTH, "completeFileName", "()V"));
        }
        "completeFileName" => {
            locals.extend([PAYLOAD; 5]);
            c.extend([
                LocalGet(0),
                call!(BASIC, "getFileChooser", GET),
                LocalSet(1),
                LocalGet(0),
                call!(BASIC, "getFileName", GET_TEXT),
                LocalSet(2),
            ]);
            get!("completionFilter", FILTER_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                LocalGet(1),
                call!(CHOOSER, "getFileFilter", GET_FILTER),
                LocalGet(3),
                RefEq,
                I32And,
                If(E),
                LocalGet(1),
            ]);
            get!("originalFilter", FILTER_TYPE);
            c.extend([
                call!(CHOOSER, "setFileFilter", SET_FILTER),
                LocalGet(1),
                LocalGet(3),
                call!(CHOOSER, "removeChoosableFileFilter", REMOVE_FILTER),
                Drop,
                End,
            ]);
            put!("completionFilter", FILTER_TYPE, RefNull(NULL_REF));
            put!("completionPrefix", TEXT, RefNull(NULL_REF));
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(STR, "trim", GET_TEXT),
                LocalTee(2),
                call!(STR, "isEmpty", "()Z"),
                LocalGet(1),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                LocalGet(2),
                lit!("\""),
                call!(STR, "startsWith", STARTS),
                I32And,
                I32Or,
                If(E),
                Return,
                End,
            ]);
            let arr = l.classes.load("[C")?;
            c.extend([
                LocalGet(2),
                call!(STR, "toCharArray", "()[C"),
                LocalTee(4),
                cast(arr),
                LocalGet(4),
                cast(arr),
                I32Const(0),
                Call(l.import(Import::SwingChooserGlob)),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(2),
                Else,
                LocalGet(2),
                lit!("*"),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                End,
                LocalSet(4),
            ]);
            let ty = l.allocate(class, themed::GLOB)?;
            let ctor = l
                .construct(class, &method(themed::GLOB, "<init>", SET_TEXT), ty, ty)?
                .context("completion glob")?;
            c.extend([
                l.new_object(ty),
                LocalTee(3),
                LocalGet(4),
                Call(ctor),
                LocalGet(1),
                call!(CHOOSER, "getFileFilter", GET_FILTER),
                LocalSet(5),
            ]);
            put!("originalFilter", FILTER_TYPE, LocalGet(5));
            put!("completionFilter", FILTER_TYPE, LocalGet(3));
            put!("completionPrefix", TEXT, LocalGet(2));
            c.extend([
                LocalGet(1),
                RefNull(NULL_REF),
                call!(CHOOSER, "setFileFilter", SET_FILTER),
                LocalGet(1),
                LocalGet(3),
                call!(CHOOSER, "setFileFilter", SET_FILTER),
            ]);
        }
        "contentsChanged" | "intervalAdded" => {
            get!("completionPrefix", TEXT);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                Call(l.call(class, &method(UTILS, "invokeLater", LATER), false)?),
                End,
            ]);
        }
        "intervalRemoved" => {}
        "run" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            get!("completionPrefix", TEXT);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                LocalGet(0),
                call!(BASIC, "getFileName", GET_TEXT),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            put!("completionPrefix", TEXT, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                call!(BASIC, "getModel", dir::GET_MODEL),
                call!(dir::MODEL, "getFiles", dir::VECTOR),
                LocalTee(2),
                call!(VECTOR, "size", "()I"),
                LocalTee(5),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
                I32Const(0),
                call!(VECTOR, "get", spec::AT),
                call!(FILE, "getName", GET_TEXT),
                LocalSet(3),
                I32Const(1),
                LocalSet(6),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(2),
                LocalGet(6),
                call!(VECTOR, "get", spec::AT),
                call!(FILE, "getName", GET_TEXT),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(3),
                call!(STR, "startsWith", STARTS),
                BrIf(1),
                LocalGet(3),
                I32Const(0),
                LocalGet(3),
                call!(STR, "length", "()I"),
                I32Const(1),
                I32Sub,
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(3),
                LocalGet(1),
                call!(STR, "startsWith", STARTS),
                If(E),
                LocalGet(0),
                LocalGet(3),
                call!(BASIC, "setFileName", SET_TEXT),
                End,
            ]);
        }
        _ => bail!("unknown file completion method {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
