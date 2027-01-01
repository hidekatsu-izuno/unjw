//! Action callbacks invoke the application's FileSystemView for all paths.
use super::*;
mod glob;
mod typed;
use unjw_swing::api::{
    action::ACTION,
    filechooser::{
        MAKE_FILE,
        widget::actions::{ACCEPT, ACTION_TYPE, ACTIONS, CANCEL, GLOB, HOME, NEW, UP, UPDATE},
    },
};
use unjw_swing::filechooser::widget::actions as decision;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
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
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    if owner == GLOB || matches!(key, "resetGlobFilter" | "applyGlobFilter") {
        return glob::bind(l, class, m);
    }
    if owner == BASIC {
        let &(ty, _, key, _) = ACTIONS
            .iter()
            .find(|&&(_, getter, ..)| getter == key)
            .context("file chooser action getter")?;
        locals.push(PAYLOAD);
        get!(key, ACTION_TYPE);
        c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
        let id = l.allocate(class, ty)?;
        let ctor = l
            .construct(class, &method(ty, "<init>", UI_ARG), id, id)?
            .context("file chooser action")?;
        c.extend([l.new_object(id), LocalTee(1), LocalGet(0), Call(ctor)]);
        if ty == NEW {
            get!("readOnly", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(1),
                I32Const(0),
                call!(ACTION, "setEnabled", "(Z)V"),
                End,
            ]);
        }
        put!(key, ACTION_TYPE, LocalGet(1));
        c.extend([End, LocalGet(1), End]);
        return Ok(Body::new(locals, c));
    }
    if key == "<init>" {
        put!("this$0", OWNER, LocalGet(1));
        let label = ACTIONS
            .iter()
            .find(|&&(name, ..)| name == owner)
            .context("file chooser action type")?
            .3;
        let id = l.classes.load(ACTION)?;
        let ctor = l
            .construct(
                class,
                &method(
                    ACTION,
                    "<init>",
                    if label.is_some() { SET_TEXT } else { "()V" },
                ),
                id,
                class,
            )?
            .context("file chooser action parent")?;
        c.push(LocalGet(0));
        if let Some(label) = label {
            c.push(lit!(label));
        }
        c.push(Call(ctor));
        if owner == UP {
            c.extend([
                LocalGet(0),
                lit!("ActionCommandKey"),
                lit!("Go Up"),
                call!(
                    ACTION,
                    "putValue",
                    "(Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    // UI, chooser, filesystem, destination, typed name, selection, decision.
    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT]);
    get!("this$0", OWNER);
    c.extend([
        LocalTee(2),
        call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
        LocalSet(3),
    ]);
    macro_rules! filesystem {
        () => {
            c.extend([
                LocalGet(3),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalSet(4),
            ])
        };
    }
    macro_rules! enter {
        () => {{
            c.extend([
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                LocalGet(5),
                call!(SYSTEM, "isLink", FILE_TEST),
                If(EMPTY),
                LocalGet(4),
                LocalGet(5),
                call!(SYSTEM, "getLinkLocation", FILE_MAP),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                LocalGet(6),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(6),
                LocalSet(5),
                End,
                End,
                End,
                LocalGet(3),
                LocalGet(5),
                call!(CHOOSER, "setCurrentDirectory", SET_FILE),
                LocalGet(3),
                call!(CHOOSER, "getFileSelectionMode", "()I"),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                LocalGet(5),
                call!(SYSTEM, "isFileSystem", FILE_TEST),
                If(EMPTY),
                LocalGet(2),
                LocalGet(5),
                call!(FILE, "getAbsolutePath", GET_TEXT),
                call!(BASIC, "setFileName", SET_TEXT),
                End,
                End,
                Return,
            ]);
        }};
    }
    macro_rules! select {
        ($twice:expr) => {{
            let arr = l.classes.load(FILES)?;
            c.extend([
                LocalGet(3),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                If(EMPTY),
                LocalGet(5),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                LocalSet(7),
            ]);
            for _ in 0..if $twice { 2 } else { 1 } {
                c.extend([
                    LocalGet(3),
                    LocalGet(7),
                    call!(CHOOSER, "setSelectedFiles", SET_FILES),
                ]);
            }
            c.extend([
                Else,
                LocalGet(3),
                LocalGet(5),
                call!(CHOOSER, "setSelectedFile", SET_FILE),
                End,
            ]);
        }};
    }
    match owner {
        UP => c.extend([
            LocalGet(3),
            call!(CHOOSER, "changeToParentDirectory", "()V"),
        ]),
        CANCEL => c.extend([LocalGet(3), call!(CHOOSER, "cancelSelection", "()V")]),
        HOME => {
            filesystem!();
            c.extend([
                LocalGet(4),
                call!(SYSTEM, "getHomeDirectory", GET_FILE),
                LocalSet(5),
            ]);
            enter!();
        }
        UPDATE => {
            filesystem!();
            c.extend([
                LocalGet(3),
                LocalGet(4),
                LocalGet(2),
                call!(BASIC, "getDirectoryName", GET_TEXT),
                call!(SYSTEM, "createFileObject", FROM_PATH),
                call!(CHOOSER, "setCurrentDirectory", SET_FILE),
                LocalGet(3),
                call!(CHOOSER, "rescanCurrentDirectory", "()V"),
            ]);
        }
        NEW => {
            let basic = l.classes.load(BASIC)?;
            c.extend([
                LocalGet(2),
                cast(basic),
                StructGet {
                    struct_type_index: basic,
                    field_index: read_slot(l, class, m, BASIC, "readOnly", "Z")?,
                },
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                LocalTee(5),
                call!(FILE, "exists", "()Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            throw(HEADLESS, l, &mut c);
            c.push(End);
            filesystem!();
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(SYSTEM, "createNewFolder", FILE_MAP),
                LocalSet(5),
            ]);
            select!(false);
            c.extend([LocalGet(3), call!(CHOOSER, "rescanCurrentDirectory", "()V")]);
        }
        ACCEPT => {
            filesystem!();
            c.extend([
                LocalGet(2),
                call!(BASIC, "isDirectorySelected", "()Z"),
                If(EMPTY),
                LocalGet(2),
                call!(BASIC, "getDirectory", GET_FILE),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                call!(FILE, "getCanonicalFile", GET_FILE),
                LocalSet(5),
            ]);
            enter!();
            c.extend([
                End,
                End,
                LocalGet(2),
                call!(BASIC, "getFileName", GET_TEXT),
                LocalTee(6),
                RefIsNull,
                If(EMPTY),
                LocalGet(2),
                call!(BASIC, "resetGlobFilter", "()V"),
                Return,
                End,
                LocalGet(6),
                call!("java/lang/String", "length", "()I"),
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(BASIC, "resetGlobFilter", "()V"),
                Return,
                End,
            ]);
            typed::names(l, class, &mut c, &mut locals)?;
            c.extend([
                LocalGet(4),
                LocalGet(6),
                call!(SYSTEM, "createFileObject", FROM_PATH),
                LocalTee(5),
                call!(FILE, "isAbsolute", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                LocalGet(3),
                call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                LocalGet(6),
                call!(SYSTEM, "getChild", MAKE_FILE),
                LocalSet(5),
                End,
                LocalGet(5),
                call!(FILE, "exists", "()Z"),
                LocalTee(8),
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(5),
                call!(BASIC, "applyGlobFilter", FILE_TEST),
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(2),
                call!(BASIC, "resetGlobFilter", "()V"),
                LocalGet(3),
                call!(CHOOSER, "getFileSelectionMode", "()I"),
                LocalGet(5),
                call!(FILE, "isDirectory", "()Z"),
                LocalGet(3),
                LocalGet(5),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(0),
                Else,
                LocalGet(1),
                call!(ACTION_EVENT, "getModifiers", "()I"),
                I32Const(2),
                I32And,
                End,
                LocalGet(8),
                Call(l.import(Import::SwingChooserApprove)),
                LocalTee(8),
                I32Const(decision::ENTER),
                I32Eq,
                If(EMPTY),
            ]);
            enter!();
            c.extend([
                End,
                LocalGet(8),
                I32Const(decision::APPROVE),
                I32Eq,
                If(EMPTY),
            ]);
            select!(true);
            c.extend([
                LocalGet(3),
                call!(CHOOSER, "approveSelection", "()V"),
                Else,
                LocalGet(3),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                If(EMPTY),
                LocalGet(3),
                RefNull(NULL_REF),
                call!(CHOOSER, "setSelectedFiles", SET_FILES),
                Else,
                LocalGet(3),
                RefNull(NULL_REF),
                call!(CHOOSER, "setSelectedFile", SET_FILE),
                End,
                LocalGet(3),
                call!(CHOOSER, "cancelSelection", "()V"),
                End,
            ]);
        }
        _ => bail!("unknown file chooser action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
