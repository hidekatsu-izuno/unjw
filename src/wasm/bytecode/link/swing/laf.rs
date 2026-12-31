//! The current look and feel and auxiliary instances belong to the guest
//! application's UIManager. Localized text is resolved by unjw-swing.
use super::*;
use crate::java::classfile::swing::laf::*;
use unjw_swing::{INSTALLED, Theme};
const EMPTY: BlockType = BlockType::Empty;
const VECTOR: &str = "java/util/Vector";
const STRING: &str = "java/lang/String";
type Op = W<'static>;
fn literal<R: Read + Seek>(l: &mut Linker<R>, value: &str) -> Op {
    Call(
        l.string_literal(&value.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}
fn allocate<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    name: &str,
    temp: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let id = l.allocate(class, name)?;
    let init = l
        .construct(class, &method(name, "<init>", "()V"), id, id)?
        .context("look and feel initialization")?;
    c.extend([l.new_object(id), LocalTee(temp), Call(init), LocalGet(temp)]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let args = l.signature(&m.descriptor)?.params.len() as u32;
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! manager {
        ($key:expr,$desc:expr) => {
            Call(l.call(class, &method(MANAGER, $key, $desc), false)?)
        };
    }
    if owner != MANAGER {
        nonnull(0, l, &mut c);
    }
    if owner == INFO {
        for (arg, name) in [(1, "Name"), (2, "ClassName")] {
            let idx = slot(l, class, m, owner, name, "Ljava/lang/String;")?;
            if key == "<init>" {
                c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, idx)]);
            } else if key.strip_prefix("get") == Some(name) {
                field(class, idx, 0, &mut c);
            }
        }
    } else if owner == MULTI_BUTTON {
        let idx = slot(l, class, m, owner, "uis", UI_ARRAY)?;
        if key == "<init>" {
            if args == 1 {
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, idx)]);
            }
        } else {
            let array = l.classes.load(UI_ARRAY)?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            field(class, idx, 0, &mut c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(array),
                Return,
                End,
                LocalGet(1),
                cast(array),
                ArrayLen,
                LocalTee(3),
                l.new_array(array),
                LocalTee(2),
                cast(array),
                I32Const(0),
                LocalGet(1),
                cast(array),
                I32Const(0),
                LocalGet(3),
                W::ArrayCopy {
                    array_type_index_dst: array,
                    array_type_index_src: array,
                },
                LocalGet(2),
            ]);
        }
    } else if owner == DEFAULTS {
        if key == "<init>" {
            let parent = l.classes.load("java/util/Hashtable")?;
            if let Some(init) = l.construct(
                class,
                &method("java/util/Hashtable", "<init>", "()V"),
                parent,
                class,
            )? {
                c.extend([LocalGet(0), Call(init)]);
            }
        } else {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            let synth = l.classes.load(SYNTH)?;
            c.extend([
                LocalGet(1),
                invoke!("javax/swing/JComponent", "getUIClassID", GET_TEXT),
                LocalSet(2),
                manager!("getLookAndFeel", GET_LAF),
                RefTestNonNull(HeapType::Concrete(synth)),
                LocalSet(4),
            ]);
            for (id, metal, synth) in UI_CLASSES {
                c.extend([
                    literal(l, id),
                    LocalGet(2),
                    invoke!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    LocalGet(4),
                    If(EMPTY),
                ]);
                allocate(l, class, synth, 3, &mut c)?;
                c.push(Return);
                c.push(End);
                allocate(l, class, metal, 3, &mut c)?;
                c.extend([Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
    } else if owner == MANAGER {
        let global = |l: &mut Linker<R>, name: &str, ty: &str| -> Result<u32> {
            Ok(l.field(
                class,
                m,
                &FieldRef {
                    class: MANAGER.into(),
                    name: name.into(),
                    descriptor: ty.into(),
                },
                true,
                true,
            )?
            .index)
        };
        match key {
            "getInstalledLookAndFeels" => {
                let id = l.allocate(class, INFO)?;
                let init = l
                    .construct(
                        class,
                        &method(INFO, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
                        id,
                        id,
                    )?
                    .context("look and feel info")?;
                let array = l.classes.load(INFO_ARRAY)?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    I32Const(INSTALLED.len() as i32),
                    l.new_array(array),
                    LocalSet(0),
                ]);
                for (i, theme) in INSTALLED.into_iter().enumerate() {
                    c.extend([
                        l.new_object(id),
                        LocalTee(1),
                        literal(l, theme.name()),
                        literal(l, theme.class()),
                        Call(init),
                        LocalGet(0),
                        cast(array),
                        I32Const(i as i32),
                        LocalGet(1),
                        ArraySet(array),
                    ]);
                }
                c.push(LocalGet(0));
            }
            "getCrossPlatformLookAndFeelClassName" | "getSystemLookAndFeelClassName" => {
                let system = key == "getSystemLookAndFeelClassName";
                locals.push(PAYLOAD);
                c.extend([
                    literal(
                        l,
                        if system {
                            "swing.systemlaf"
                        } else {
                            "swing.crossplatformlaf"
                        },
                    ),
                    Call(l.call(
                        class,
                        &method(
                            "java/lang/System",
                            "getProperty",
                            "(Ljava/lang/String;)Ljava/lang/String;",
                        ),
                        false,
                    )?),
                    LocalTee(0),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    Return,
                    End,
                ]);
                c.push(if system {
                    manager!("getCrossPlatformLookAndFeelClassName", GET_TEXT)
                } else {
                    literal(l, Theme::Metal.class())
                });
            }
            "getLookAndFeel" => {
                let look = global(l, "look", "Ljavax/swing/LookAndFeel;")?;
                locals.push(PAYLOAD);
                c.extend([GlobalGet(look), RefIsNull, If(EMPTY)]);
                allocate(l, class, METAL, 0, &mut c)?;
                c.extend([
                    GlobalSet(look),
                    GlobalGet(look),
                    invoke!(LAF, "initialize", "()V"),
                    End,
                    GlobalGet(look),
                ]);
            }
            "setLookAndFeel" if m.descriptor == SET_LAF => {
                let look = global(l, "look", "Ljavax/swing/LookAndFeel;")?;
                c.extend([
                    GlobalGet(look),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(look),
                    invoke!(LAF, "uninitialize", "()V"),
                    End,
                    LocalGet(0),
                    GlobalSet(look),
                    LocalGet(0),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(LAF, "initialize", "()V"),
                    End,
                ]);
            }
            "setLookAndFeel" => {
                nonnull(0, l, &mut c);
                locals.push(PAYLOAD);
                for theme in INSTALLED.into_iter().chain([Theme::Synth, Theme::Multi]) {
                    c.extend([
                        LocalGet(0),
                        literal(l, theme.class()),
                        invoke!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ]);
                    allocate(l, class, &theme.class().replace('.', "/"), 1, &mut c)?;
                    c.extend([manager!("setLookAndFeel", SET_LAF), Return, End]);
                }
                throw(Builtin::ClassNotFoundException, l, &mut c);
            }
            "getDefaults" | "getLookAndFeelDefaults" => c.extend([
                manager!("getLookAndFeel", GET_LAF),
                invoke!(LAF, "getDefaults", GET_DEFAULTS),
            ]),
            "put" | "get" => {
                if key == "put" {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        manager!("getDefaults", GET_DEFAULTS),
                        LocalGet(0),
                        invoke!(
                            "java/util/Hashtable",
                            "remove",
                            "(Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Return,
                        End,
                    ]);
                }
                c.push(manager!("getDefaults", GET_DEFAULTS));
                c.extend((0..args).map(LocalGet));
                c.push(invoke!("java/util/Hashtable", key, &m.descriptor));
            }
            "getString" => {
                let chars = l.classes.load("[C")?;
                let string = l.classes.load(STRING)?;
                let synth = l.classes.load(SYNTH)?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    manager!("get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(args),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(args),
                    RefTestNonNull(HeapType::Concrete(string)),
                    If(EMPTY),
                    LocalGet(args),
                    Return,
                    End,
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    invoke!("java/lang/Object", "toString", GET_TEXT),
                    invoke!(STRING, "toCharArray", "()[C"),
                    cast(chars),
                ]);
                let default = Call(l.call(
                    class,
                    &method("java/util/Locale", "getDefault", "()Ljava/util/Locale;"),
                    false,
                )?);
                if args == 2 {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        default,
                        Else,
                        LocalGet(1),
                        End,
                    ]);
                } else {
                    c.push(default);
                }
                c.extend([
                    invoke!("java/util/Locale", "toString", GET_TEXT),
                    invoke!(STRING, "toCharArray", "()[C"),
                    cast(chars),
                    manager!("getLookAndFeel", GET_LAF),
                    RefTestNonNull(HeapType::Concrete(synth)),
                    Call(l.import(Import::SwingResource)),
                    LocalTee(args),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(args),
                    Call(l.call(
                        class,
                        &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
                        false,
                    )?),
                ]);
            }
            "addAuxiliaryLookAndFeel"
            | "removeAuxiliaryLookAndFeel"
            | "getAuxiliaryLookAndFeels" => {
                let aux = global(l, "aux", "Ljava/util/Vector;")?;
                locals.push(PAYLOAD);
                c.extend([GlobalGet(aux), RefIsNull, If(EMPTY)]);
                allocate(l, class, VECTOR, args, &mut c)?;
                c.extend([GlobalSet(aux), End]);
                if key == "addAuxiliaryLookAndFeel" {
                    c.extend([
                        LocalGet(0),
                        invoke!(LAF, "isSupportedLookAndFeel", "()Z"),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
                        I32Eqz,
                        I32And,
                        If(EMPTY),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                        LocalGet(0),
                        invoke!(LAF, "initialize", "()V"),
                        End,
                    ]);
                } else if key == "removeAuxiliaryLookAndFeel" {
                    c.extend([
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "removeElement", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(LAF, "uninitialize", "()V"),
                        I32Const(1),
                        Return,
                        End,
                        I32Const(0),
                    ]);
                } else {
                    let array = l.classes.load("[Ljavax/swing/LookAndFeel;")?;
                    c.extend([
                        GlobalGet(aux),
                        invoke!(VECTOR, "isEmpty", "()Z"),
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        GlobalGet(aux),
                        invoke!(VECTOR, "size", "()I"),
                        l.new_array(array),
                        LocalSet(0),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "copyInto", "([Ljava/lang/Object;)V"),
                        LocalGet(0),
                    ]);
                }
            }
            "getUI" => {
                let aux = global(l, "aux", "Ljava/util/Vector;")?;
                let array = l.classes.load(UI_ARRAY)?;
                let button = l.classes.load("javax/swing/AbstractButton")?;
                let multi = l.allocate(class, MULTI_BUTTON)?;
                let init = l
                    .construct(
                        class,
                        &method(MULTI_BUTTON, "<init>", "([Ljavax/swing/plaf/ComponentUI;)V"),
                        multi,
                        multi,
                    )?
                    .context("multiple delegates")?;
                locals.extend([
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                    PAYLOAD,
                    ValType::I32,
                    PAYLOAD,
                ]);
                c.extend([
                    manager!("getDefaults", GET_DEFAULTS),
                    LocalGet(0),
                    invoke!(DEFAULTS, "getUI", GET_UI),
                    LocalSet(1),
                    GlobalGet(aux),
                    RefIsNull,
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(button)),
                    I32Eqz,
                    I32Or,
                    If(EMPTY),
                    LocalGet(1),
                    Return,
                    End,
                    GlobalGet(aux),
                    invoke!(VECTOR, "size", "()I"),
                    I32Const(1),
                    I32Add,
                    l.new_array(array),
                    LocalTee(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(1),
                    ArraySet(array),
                    I32Const(1),
                    LocalSet(5),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(3),
                    GlobalGet(aux),
                    invoke!(VECTOR, "size", "()I"),
                    I32GeU,
                    BrIf(1),
                    GlobalGet(aux),
                    LocalGet(3),
                    invoke!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    invoke!(LAF, "getDefaults", GET_DEFAULTS),
                    LocalGet(0),
                    invoke!(DEFAULTS, "getUI", GET_UI),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    cast(array),
                    LocalGet(5),
                    LocalGet(4),
                    ArraySet(array),
                    LocalGet(5),
                    I32Const(1),
                    I32Add,
                    LocalSet(5),
                    End,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                    LocalGet(5),
                    I32Const(1),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(1),
                    Return,
                    End,
                    LocalGet(5),
                    l.new_array(array),
                    LocalTee(6),
                    cast(array),
                    I32Const(0),
                    LocalGet(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(5),
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    },
                    l.new_object(multi),
                    LocalTee(4),
                    LocalGet(6),
                    Call(init),
                    LocalGet(4),
                ]);
            }
            _ => bail!("unknown UIManager operation"),
        }
    } else if key == "getDefaults" {
        let cache = slot(l, class, m, LAF, "defaults", "Ljavax/swing/UIDefaults;")?;
        locals.push(PAYLOAD);
        field(class, cache, 0, &mut c);
        c.extend([RefIsNull, If(EMPTY), LocalGet(0), cast(class)]);
        allocate(l, class, DEFAULTS, 1, &mut c)?;
        c.extend([store(class, cache), End]);
        field(class, cache, 0, &mut c);
    } else if !matches!(key, "<init>" | "initialize" | "uninitialize") {
        let theme = match owner {
            METAL => Theme::Metal,
            NIMBUS => Theme::Nimbus,
            SYNTH => Theme::Synth,
            MULTI => Theme::Multi,
            _ => bail!("unknown look and feel"),
        };
        c.push(match key {
            "getName" => literal(l, theme.name()),
            "getID" => literal(l, theme.id()),
            "getDescription" => literal(l, theme.description()),
            "isSupportedLookAndFeel" => I32Const(1),
            _ => I32Const(0),
        });
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
