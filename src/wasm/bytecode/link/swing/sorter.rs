//! Row sorter keys, previous view snapshots, and listener delivery.
use super::*;
use crate::java::classfile::swing::events::REGISTRY;
use crate::java::classfile::swing::sorter::*;
const EMPTY: BlockType = BlockType::Empty;
const STRING: &str = "java/lang/String";
const ENUM_BASE: &str = "java/lang/Enum";
pub(super) fn enum_field<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: format!("L{owner};"),
        },
        true,
        m.name == "<clinit>",
    )?
    .index)
}
fn enumeration<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    variants: &[&str],
) -> Result<Body> {
    let name = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    // The native adapter reads constant globals directly. The first call can
    // be values() or valueOf() with no prior getstatic in the application.
    if m.name != "<clinit>" {
        c.push(Call(l.initialize(class)));
    }
    match m.name.as_str() {
        "<clinit>" => {
            l.allocate(class, name)?;
            let base = l.classes.load(ENUM_BASE)?;
            let init = l
                .construct(
                    class,
                    &method(ENUM_BASE, "<init>", "(Ljava/lang/String;I)V"),
                    base,
                    class,
                )?
                .context("enum base")?;
            locals.push(PAYLOAD);
            for (ordinal, &key) in variants.iter().enumerate() {
                let index = enum_field(l, class, m, name, key)?;
                c.extend([
                    l.new_object(class),
                    LocalTee(0),
                    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                    I32Const(ordinal as i32),
                    Call(init),
                    LocalGet(0),
                    GlobalSet(index),
                ]);
            }
        }
        "values" => {
            let arr = l.classes.load(&format!("[L{name};"))?;
            locals.push(PAYLOAD);
            c.extend([
                I32Const(variants.len() as i32),
                l.new_array(arr),
                LocalSet(0),
            ]);
            for (i, &key) in variants.iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    cast(arr),
                    I32Const(i as i32),
                    GlobalGet(enum_field(l, class, m, name, key)?),
                    ArraySet(arr),
                ]);
            }
            c.push(LocalGet(0));
        }
        "valueOf" => {
            nonnull(0, l, &mut c);
            let equals = l
                .virtual_call(
                    class,
                    &method(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    false,
                )?
                .0;
            for &key in variants {
                c.extend([
                    LocalGet(0),
                    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                    Call(equals),
                    If(EMPTY),
                    GlobalGet(enum_field(l, class, m, name, key)?),
                    Return,
                    End,
                ]);
            }
            throw(Builtin::IllegalArgumentException, l, &mut c);
        }
        _ => bail!("unknown enum operation"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    if let Some(variants) = constants(name) {
        return enumeration(l, class, m, variants);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == SORT_LISTENER)?
                    .0,
            )
        };
    }
    macro_rules! checked {
        ($local:expr) => {{
            c.extend([LocalGet($local), RefIsNull, If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    macro_rules! sorted {
        ($kind:expr) => {{
            let ty = l.classes.load(SORT_TYPE)?;
            let index = enum_field(l, class, m, SORT_TYPE, $kind)?;
            c.extend([Call(l.initialize(ty)), GlobalGet(index)]);
        }};
    }
    if name == KEY {
        let col = slot(l, class, m, name, "column", "I")?;
        let order = slot(l, class, m, name, "sortOrder", ORDER_TYPE)?;
        match key {
            "<init>" => {
                checked!(2);
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, col),
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, order),
                ]);
            }
            "getColumn" => field(class, col, 0, &mut c),
            "getSortOrder" => field(class, order, 0, &mut c),
            "hashCode" => {
                field(class, col, 0, &mut c);
                c.extend([I32Const(17 * 37), I32Add, I32Const(37), I32Mul]);
                field(class, order, 0, &mut c);
                c.extend([call!("java/lang/Object", "hashCode", "()I"), I32Add]);
            }
            "equals" => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(class)),
                    I32Eqz,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                ]);
                for i in [0, 1] {
                    field(class, col, i, &mut c);
                }
                c.push(I32Eq);
                for i in [0, 1] {
                    field(class, order, i, &mut c);
                }
                c.extend([RefEq, I32And]);
            }
            _ => bail!("unknown sort key operation"),
        }
    } else if name == SORT_EVENT {
        let kind = slot(l, class, m, name, "type", TYPE_DESC)?;
        let rows = slot(l, class, m, name, "oldViewToModel", "[I")?;
        let base = "java/util/EventObject";
        match key {
            "<init>" => {
                let id = l.classes.load(base)?;
                let init = l
                    .construct(
                        class,
                        &method(base, key, "(Ljava/lang/Object;)V"),
                        id,
                        class,
                    )?
                    .context("sorter event")?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                ]);
                if m.descriptor == ORDER_INIT {
                    sorted!("SORT_ORDER_CHANGED");
                } else {
                    checked!(2);
                    c.push(LocalGet(2));
                }
                c.push(store(class, kind));
                if m.descriptor == SORT_INIT {
                    c.extend([LocalGet(0), cast(class), LocalGet(3), store(class, rows)]);
                }
            }
            "getSource" => c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(base, key, "()Ljava/lang/Object;"), false)?
                        .0,
                ),
            ]),
            "getType" => field(class, kind, 0, &mut c),
            _ => {
                let count = key == "getPreviousRowCount";
                let tmp = if count { 1 } else { 2 };
                let array = l.classes.load("[I")?;
                locals.push(PAYLOAD);
                field(class, rows, 0, &mut c);
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(if count { 0 } else { -1 }),
                    Return,
                    End,
                ]);
                if !count {
                    c.push(LocalGet(1));
                }
                c.extend([LocalGet(tmp), cast(array), ArrayLen]);
                if !count {
                    c.extend([
                        I32GeU,
                        If(EMPTY),
                        I32Const(-1),
                        Return,
                        End,
                        LocalGet(tmp),
                        cast(array),
                        LocalGet(1),
                        ArrayGet(array),
                    ]);
                }
            }
        }
    } else {
        let listeners = slot(
            l,
            class,
            m,
            SORTER,
            "listenerList",
            "Ljavax/swing/event/EventListenerList;",
        )?;
        let ty = l.classes.load(SORT_LISTENER)?;
        match key {
            "<init>" => {
                let id = l.allocate(class, REGISTRY)?;
                let init = l
                    .construct(class, &method(REGISTRY, key, "()V"), id, id)?
                    .context("sorter listeners")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, listeners),
                ]);
            }
            "addRowSorterListener" | "removeRowSorterListener" => {
                field(class, listeners, 0, &mut c);
                c.extend([
                    Call(l.class_mirror(ty).1),
                    LocalGet(1),
                    call!(
                        REGISTRY,
                        if key.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]);
            }
            _ if m.descriptor == NOTIFY => {
                let array = l.classes.load("[Ljava/lang/Object;")?;
                locals.extend([PAYLOAD, ValType::I32]);
                field(class, listeners, 0, &mut c);
                c.extend([
                    call!(REGISTRY, "getListenerList", "()[Ljava/lang/Object;"),
                    LocalTee(2),
                    cast(array),
                    ArrayLen,
                    LocalSet(3),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(3),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(2),
                    cast(array),
                    LocalGet(3),
                    I32Const(2),
                    I32Sub,
                    LocalTee(3),
                    ArrayGet(array),
                    Call(l.class_mirror(ty).1),
                    RefEq,
                    If(EMPTY),
                    LocalGet(2),
                    cast(array),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    ArrayGet(array),
                    LocalGet(1),
                    call!(SORT_LISTENER, "sorterChanged", NOTIFY),
                    End,
                    Br(0),
                    End,
                    End,
                ]);
            }
            _ => {
                let order = key == "fireSortOrderChanged";
                let tmp = if order { 1 } else { 2 };
                let id = l.allocate(class, SORT_EVENT)?;
                let init = l
                    .construct(
                        class,
                        &method(
                            SORT_EVENT,
                            "<init>",
                            if order { ORDER_INIT } else { SORT_INIT },
                        ),
                        id,
                        id,
                    )?
                    .context("sort notification")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalTee(tmp), LocalGet(0)]);
                if !order {
                    sorted!("SORTED");
                    c.push(LocalGet(1));
                }
                c.extend([
                    Call(init),
                    LocalGet(0),
                    LocalGet(tmp),
                    call!(SORTER, "fireRowSorterChanged", NOTIFY),
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
