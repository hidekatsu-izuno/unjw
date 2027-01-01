//! Guest object identities, listener references and UI defaults callbacks.
use super::*;
use unjw_swing::api::{
    action::FIRE as CHANGE,
    column::PROPS,
    defaults::*,
    editor::UNSUPPORTED,
    laf::{DEFAULTS, GET_DEFAULTS, INFO, INFO_ARRAY, MANAGER, METAL, NIMBUS},
    menu::SUPPORT_EDT,
    tree_selection::PROP_DESC,
};
use unjw_swing::defaults::runtime::TYPES;
const MAP: &str = "java/util/Hashtable";
const STR: &str = "java/lang/String";
const EMPTY: BlockType = BlockType::Empty;
const INSTALLED: &str = "()[Ljavax/swing/UIManager$LookAndFeelInfo;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let manager = m.class == MANAGER;
    let count = l.signature(desc)?.params.len() as u32;
    let next = count + u32::from(!manager);
    let mut locals = vec![];
    let mut c = vec![];
    if !manager {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), matches!($t, LAZY | ACTIVE))?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! raw {
        ($k:expr,$d:expr) => {
            l.special_call(class, &method(MAP, $k, $d), false)?.0
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! global {
        ($k:expr,$ty:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: MANAGER.into(),
                    name: $k.into(),
                    descriptor: $ty.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    macro_rules! static_call {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(MANAGER, $k, $d), false)?)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("UI defaults dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    if m.class == LAYERS {
        let id = slot(l, class, m, LAYERS, "tables", TABLES)?;
        let array = l.classes.load(TABLES)?;
        if key == "<init>" {
            let parent = l.classes.load(DEFAULTS)?;
            let init = l
                .construct(class, &method(DEFAULTS, "<init>", "()V"), parent, class)?
                .context("UIDefaults parent")?;
            c.extend([LocalGet(0), Call(init), LocalGet(0), cast(class)]);
            if count == 1 {
                c.push(LocalGet(1));
            } else {
                c.extend([I32Const(0), l.new_array(array)]);
            }
            c.push(store(class, id));
        } else {
            let op = match key {
                "get" if count == 2 => 1,
                "get" => 0,
                "remove" => 2,
                "clear" => 3,
                _ => bail!("unknown defaults layer operation"),
            };
            let base = l
                .special_call(class, &method(DEFAULTS, key, desc), false)?
                .0;
            c.push(LocalGet(0));
            field(class, id, 0, &mut c);
            c.extend([
                cast(array),
                if count >= 1 {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                if count == 2 {
                    LocalGet(2)
                } else {
                    RefNull(NULL_REF)
                },
                I32Const(op),
                RefFunc(base),
                RefFunc(vf!(DEFAULTS, key, desc)),
                Call(l.import(Import::SwingDefaultsLookup)),
            ]);
            if op == 3 {
                c.push(Drop);
            }
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if key.contains("PropertyChange") {
        let support = if manager {
            global!("changeSupport", PROP_DESC)
        } else {
            slot(l, class, m, DEFAULTS, "changeSupport", PROP_DESC)?
        };
        if manager {
            c.push(GlobalGet(support))
        } else {
            field(class, support, 0, &mut c)
        }
        c.extend([RefIsNull, If(EMPTY)]);
        if key.starts_with("add") {
            locals.push(PAYLOAD);
            init!(
                SUPPORT_EDT,
                "(Ljava/lang/Object;)V",
                next,
                if manager {
                    Call(l.class_mirror(class).1)
                } else {
                    LocalGet(0)
                }
            );
            if manager {
                c.extend([LocalGet(next), GlobalSet(support)]);
            } else {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(next),
                    store(class, support),
                ]);
            }
        } else {
            if key.starts_with("get") {
                let array = l.classes.load("[Ljava/beans/PropertyChangeListener;")?;
                c.extend([I32Const(0), l.new_array(array)]);
            }
            c.push(Return);
        }
        c.push(End);
        if manager {
            c.push(GlobalGet(support))
        } else {
            field(class, support, 0, &mut c)
        }
        c.extend((u32::from(!manager)..next).map(LocalGet));
        c.push(call!(PROPS, key, desc));
    } else if manager {
        match key {
            "<init>" => {}
            "createLookAndFeel" => {
                nonnull(0, l, &mut c);
                locals.push(PAYLOAD);
                for (name, ty) in [("Metal", METAL), ("Nimbus", NIMBUS)] {
                    c.extend([
                        LocalGet(0),
                        lit!(name),
                        call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ]);
                    init!(ty, "()V", 1);
                    c.extend([LocalGet(1), Return, End]);
                }
                init!(UNSUPPORTED, "(Ljava/lang/String;)V", 1, LocalGet(0));
                c.extend([LocalGet(1), Throw(TAG)]);
            }
            "installLookAndFeel" if count == 2 => {
                locals.push(PAYLOAD);
                init!(
                    INFO,
                    "(Ljava/lang/String;Ljava/lang/String;)V",
                    2,
                    LocalGet(0),
                    LocalGet(1)
                );
                c.extend([
                    LocalGet(2),
                    static_call!(key, "(Ljavax/swing/UIManager$LookAndFeelInfo;)V"),
                ]);
            }
            "installLookAndFeel" | "setInstalledLookAndFeels" | "getInstalledLookAndFeels" => {
                let installed = global!("installed", INFO_ARRAY);
                let array = l.classes.load(INFO_ARRAY)?;
                let from = next;
                let to = next + 1;
                let n = next + 2;
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                match key {
                    "getInstalledLookAndFeels" => {
                        c.extend([
                            GlobalGet(installed),
                            RefIsNull,
                            If(EMPTY),
                            I32Const(unjw_swing::INSTALLED.len() as i32),
                            l.new_array(array),
                            GlobalSet(installed),
                        ]);
                        for (i, theme) in unjw_swing::INSTALLED.into_iter().enumerate() {
                            let name = lit!(theme.name());
                            let class_name = lit!(theme.class());
                            init!(
                                INFO,
                                "(Ljava/lang/String;Ljava/lang/String;)V",
                                from,
                                name,
                                class_name
                            );
                            c.extend([
                                GlobalGet(installed),
                                cast(array),
                                I32Const(i as i32),
                                LocalGet(from),
                                ArraySet(array),
                            ]);
                        }
                        c.extend([End, GlobalGet(installed)]);
                    }
                    "setInstalledLookAndFeels" => {
                        nonnull(0, l, &mut c);
                        c.push(LocalGet(0));
                    }
                    _ => c.push(static_call!("getInstalledLookAndFeels", INSTALLED)),
                }
                c.extend([LocalTee(from), cast(array), ArrayLen, LocalTee(n)]);
                if key == "installLookAndFeel" {
                    c.extend([I32Const(1), I32Add]);
                }
                c.extend([
                    l.new_array(array),
                    LocalTee(to),
                    cast(array),
                    I32Const(0),
                    LocalGet(from),
                    cast(array),
                    I32Const(0),
                    LocalGet(n),
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    },
                ]);
                if key == "installLookAndFeel" {
                    c.extend([
                        LocalGet(to),
                        cast(array),
                        LocalGet(n),
                        LocalGet(0),
                        ArraySet(array),
                    ]);
                }
                c.push(LocalGet(to));
                if key != "getInstalledLookAndFeels" {
                    c.push(GlobalSet(installed));
                }
            }
            _ => {
                c.push(static_call!("getDefaults", GET_DEFAULTS));
                c.extend((0..count).map(LocalGet));
                c.push(call!(DEFAULTS, key, desc));
            }
        }
    } else {
        match key {
            "<init>" | "putDefaults" => {
                if key == "<init>" {
                    let parent = l.classes.load(MAP)?;
                    let sig = if desc == PAIRS { "()V" } else { desc };
                    if let Some(init) =
                        l.construct(class, &method(MAP, "<init>", sig), parent, class)?
                    {
                        c.push(LocalGet(0));
                        if sig == "(IF)V" {
                            c.extend([LocalGet(1), LocalGet(2)]);
                        }
                        c.push(Call(init));
                    }
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        Call(l.call(
                            class,
                            &method("java/util/Locale", "getDefault", "()Ljava/util/Locale;"),
                            false,
                        )?),
                        store(class, slot(l, class, m, DEFAULTS, "locale", LOCALE)?),
                    ]);
                }
                if desc == PAIRS {
                    nonnull(1, l, &mut c);
                    locals.extend([ValType::I32, ValType::I32, PAYLOAD, PAYLOAD]);
                    let array = "java/lang/reflect/Array";
                    let get = l.call(
                        class,
                        &method(array, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                        false,
                    )?;
                    c.extend([
                        LocalGet(1),
                        Call(l.call(
                            class,
                            &method(array, "getLength", "(Ljava/lang/Object;)I"),
                            false,
                        )?),
                        LocalSet(2),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(3),
                        LocalGet(2),
                        I32GeS,
                        BrIf(1),
                        LocalGet(1),
                        LocalGet(3),
                        Call(get),
                        LocalSet(4),
                        LocalGet(1),
                        LocalGet(3),
                        I32Const(1),
                        I32Add,
                        Call(get),
                        LocalSet(5),
                    ]);
                    if key == "putDefaults" {
                        c.extend([
                            LocalGet(5),
                            RefIsNull,
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(4),
                            Call(raw!("remove", GET)),
                            Drop,
                            Else,
                        ]);
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(4),
                        LocalGet(5),
                        Call(raw!("put", PUT)),
                        Drop,
                    ]);
                    if key == "putDefaults" {
                        c.push(End);
                    }
                    c.extend([
                        LocalGet(3),
                        I32Const(2),
                        I32Add,
                        LocalSet(3),
                        Br(0),
                        End,
                        End,
                    ]);
                    if key == "putDefaults" {
                        c.extend([
                            LocalGet(0),
                            lit!("UIDefaults"),
                            RefNull(NULL_REF),
                            RefNull(NULL_REF),
                            call!(DEFAULTS, "firePropertyChange", CHANGE),
                        ]);
                    }
                }
            }
            "getDefaultLocale" => field(
                class,
                slot(l, class, m, DEFAULTS, "locale", LOCALE)?,
                0,
                &mut c,
            ),
            "setDefaultLocale" => c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, DEFAULTS, "locale", LOCALE)?),
            ]),
            "put" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    LocalGet(1),
                    Call(raw!("remove", GET)),
                    Else,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(raw!("put", PUT)),
                    End,
                    LocalSet(3),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(3),
                    LocalGet(2),
                    call!(DEFAULTS, "firePropertyChange", CHANGE),
                    End,
                    LocalGet(3),
                ]);
            }
            "get" => {
                locals.push(PAYLOAD);
                let lazy = l.classes.load(LAZY)?;
                let active = l.classes.load(ACTIVE)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.class_mirror(lazy).1),
                    Call(l.class_mirror(active).1),
                    RefFunc(vf!(
                        "java/lang/Class",
                        "isInstance",
                        "(Ljava/lang/Object;)Z"
                    )),
                    RefFunc(raw!("get", GET)),
                    RefFunc(raw!("put", PUT)),
                    RefFunc(raw!("remove", GET)),
                    RefFunc(vf!(LAZY, "createValue", CREATE)),
                    RefFunc(vf!(ACTIVE, "createValue", CREATE)),
                    Call(l.import(Import::SwingDefaultValue)),
                    LocalTee(next),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    LocalGet(1),
                    if count == 2 {
                        LocalGet(2)
                    } else {
                        RefNull(NULL_REF)
                    },
                    Call(
                        l.special_call(class, &method(DEFAULTS, "lookupBundle", LOCALIZED), false)?
                            .0,
                    ),
                    Else,
                    LocalGet(next),
                    End,
                ]);
            }
            _ => {
                let &(_, ty, name) = TYPES
                    .iter()
                    .find(|(n, _, _)| *n == key)
                    .context("typed UI default")?;
                locals.push(PAYLOAD);
                c.extend((0..next).map(LocalGet));
                c.extend([
                    call!(DEFAULTS, "get", if count == 1 { GET } else { LOCALIZED }),
                    LocalTee(next),
                ]);
                let id = l.classes.load(name)?;
                l.type_test(id, &mut c);
                if matches!(ty, "I" | "Z") {
                    let (op, sig) = if ty == "I" {
                        ("intValue", "()I")
                    } else {
                        ("booleanValue", "()Z")
                    };
                    c.extend([
                        If(BlockType::Result(ValType::I32)),
                        LocalGet(next),
                        call!(name, op, sig),
                        Else,
                        I32Const(0),
                        End,
                    ]);
                } else {
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(next),
                        Else,
                        RefNull(NULL_REF),
                        End,
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
