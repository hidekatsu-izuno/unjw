//! Preserve the application's active filter while a glob is being edited.
use super::*;
use unjw_swing::api::filechooser::widget::{TEXT, actions::GLOB};

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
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
    match m.name.as_str() {
        "<init>" => {
            let parent = l.classes.load(FILTER)?;
            let ctor = l
                .construct(class, &method(FILTER, "<init>", "()V"), parent, class)?
                .context("glob filter parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        "setPattern" => put!("globPattern", TEXT, LocalGet(1)),
        "getDescription" => get!("globPattern", TEXT),
        "accept" => {
            let arr = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                call!(FILE, "isDirectory", "()Z"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
            ]);
            get!("globPattern", TEXT);
            c.extend([
                call!("java/lang/String", "toCharArray", "()[C"),
                cast(arr),
                LocalGet(1),
                call!(FILE, "getName", GET_TEXT),
                call!("java/lang/String", "toCharArray", "()[C"),
                cast(arr),
                I32Const(1),
                Call(l.import(Import::SwingChooserGlob)),
            ]);
        }
        "resetGlobFilter" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("actualFileFilter", FILTER_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                LocalTee(2),
                call!(CHOOSER, "getFileFilter", GET_FILTER),
            ]);
            get!("globFilter", FILTER_TYPE);
            c.extend([
                LocalTee(3),
                RefEq,
                If(EMPTY),
                LocalGet(2),
                LocalGet(1),
                call!(CHOOSER, "setFileFilter", SET_FILTER),
                LocalGet(2),
                LocalGet(3),
                call!(CHOOSER, DEL_FILTER, REMOVE_FILTER),
                Drop,
                End,
            ]);
            put!("actualFileFilter", FILTER_TYPE, RefNull(NULL_REF));
        }
        "applyGlobFilter" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            let arr = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                call!(FILE, "getName", GET_TEXT),
                LocalTee(2),
                call!("java/lang/String", "toCharArray", "()[C"),
                LocalTee(3),
                cast(arr),
                LocalGet(3),
                cast(arr),
                I32Const(0),
                Call(l.import(Import::SwingChooserGlob)),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                LocalTee(4),
                LocalGet(1),
                call!(FILE, "getParentFile", GET_FILE),
                call!(CHOOSER, "setCurrentDirectory", SET_FILE),
            ]);
            get!("globFilter", FILTER_TYPE);
            c.extend([LocalTee(3), RefIsNull, If(EMPTY)]);
            let ty = l.allocate(class, GLOB)?;
            let ctor = l
                .construct(class, &method(GLOB, "<init>", "()V"), ty, ty)?
                .context("file glob")?;
            c.extend([l.new_object(ty), LocalTee(3), Call(ctor)]);
            put!("globFilter", FILTER_TYPE, LocalGet(3));
            c.extend([
                End,
                LocalGet(3),
                LocalGet(2),
                call!(GLOB, "setPattern", SET_TEXT),
                LocalGet(4),
                call!(CHOOSER, "getFileFilter", GET_FILTER),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(ty)),
                I32Eqz,
                If(EMPTY),
            ]);
            put!("actualFileFilter", FILTER_TYPE, LocalGet(5));
            c.extend([
                End,
                LocalGet(4),
                RefNull(NULL_REF),
                call!(CHOOSER, "setFileFilter", SET_FILTER),
                LocalGet(4),
                LocalGet(3),
                call!(CHOOSER, "setFileFilter", SET_FILTER),
                I32Const(1),
            ]);
        }
        _ => bail!("unknown chooser glob method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
