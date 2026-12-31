//! Application-defined state snapshots and nested update groups.
use super::*;
const VECTOR: &str = "java/util/Vector";
const TABLE_MAP: &str = "java/util/Hashtable";
const SET_VIEW: &str = "java/util/Set";

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let owner = m.class.as_str();
    let mut locals = vec![];
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$ty:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $ty),
                    matches!($owner, STATEFUL | UNDO_LISTENER | SET_VIEW),
                )?
                .0,
            )
        };
    }
    macro_rules! new {
        ($owner:expr,$tmp:expr) => {{
            let id = l.allocate(class, $owner)?;
            let init = l
                .construct(class, &method($owner, "<init>", "()V"), id, id)?
                .context("edit storage")?;
            c.extend([l.new_object(id), LocalTee($tmp), Call(init)]);
        }};
    }
    if owner == STATE_EDIT {
        match key {
            "<init>" => {
                let id = l.classes.load(BASE_EDIT)?;
                let init = l
                    .construct(class, &method(BASE_EDIT, key, "()V"), id, class)?
                    .context("abstract edit")?;
                c.extend([
                    LocalGet(0),
                    Call(init),
                    LocalGet(0),
                    LocalGet(1),
                    if m.descriptor == STATE_INIT {
                        LocalGet(2)
                    } else {
                        RefNull(NULL_REF)
                    },
                    call!(STATE_EDIT, "init", STATE_INIT),
                ]);
            }
            "init" | "end" => {
                let starting = key == "init";
                let tmp = if starting { 3 } else { 1 };
                locals.push(PAYLOAD);
                if starting {
                    put!("object", STATE_TARGET, LocalGet(1));
                }
                new!(TABLE_MAP, tmp);
                put!(
                    if starting { "preState" } else { "postState" },
                    STATE_MAP,
                    LocalGet(tmp)
                );
                get!("object", STATE_TARGET);
                c.extend([LocalGet(tmp), call!(STATEFUL, "storeState", STATE_CALL)]);
                if starting {
                    put!("postState", STATE_MAP, RefNull(NULL_REF));
                    put!("undoRedoName", "Ljava/lang/String;", LocalGet(2));
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(STATE_EDIT, "removeRedundantState", "()V"),
                    ]);
                }
            }
            "getPresentationName" => get!("undoRedoName", "Ljava/lang/String;"),
            "undo" | "redo" => {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method(BASE_EDIT, key, "()V"), false)?
                            .0,
                    ),
                ]);
                get!("object", STATE_TARGET);
                get!(
                    if key == "undo" {
                        "preState"
                    } else {
                        "postState"
                    },
                    STATE_MAP
                );
                c.push(call!(STATEFUL, "restoreState", STATE_CALL));
            }
            "removeRedundantState" => {
                // Iterate a snapshot because both maps lose unchanged keys.
                let array = l.classes.load("[Ljava/lang/Object;")?;
                locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
                get!("preState", STATE_MAP);
                c.extend([
                    call!(TABLE_MAP, "keySet", "()Ljava/util/Set;"),
                    call!(SET_VIEW, "toArray", "()[Ljava/lang/Object;"),
                    LocalSet(1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(1),
                    cast(array),
                    LocalGet(2),
                    ArrayGet(array),
                    LocalSet(3),
                ]);
                get!("postState", STATE_MAP);
                c.extend([
                    LocalGet(3),
                    call!(TABLE_MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(4),
                ]);
                get!("preState", STATE_MAP);
                c.extend([
                    LocalGet(3),
                    call!(TABLE_MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                for prop in ["preState", "postState"] {
                    get!(prop, STATE_MAP);
                    c.extend([
                        LocalGet(3),
                        call!(
                            TABLE_MAP,
                            "remove",
                            "(Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Drop,
                    ]);
                }
                c.extend([
                    End,
                    End,
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                ]);
            }
            _ => bail!("unknown state edit {key}"),
        }
    } else {
        let level = slot(l, class, m, SUPPORT, "updateLevel", "I")?;
        let group = slot(l, class, m, SUPPORT, "compoundEdit", COMPOUND_TYPE)?;
        match key {
            "<init>" => {
                let arg = m.descriptor != "()V";
                let tmp = if arg { 2 } else { 1 };
                locals.push(PAYLOAD);
                if arg {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        LocalSet(1),
                        End,
                    ]);
                }
                put!("realSource", OBJ, LocalGet(if arg { 1 } else { 0 }));
                new!(VECTOR, tmp);
                put!("listeners", "Ljava/util/Vector;", LocalGet(tmp));
            }
            "addUndoableEditListener" | "removeUndoableEditListener" => {
                get!("listeners", "Ljava/util/Vector;");
                c.extend([
                    LocalGet(1),
                    call!(
                        VECTOR,
                        if key.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Object;)Z"
                    ),
                    Drop,
                ]);
            }
            "getUndoableEditListeners" => {
                let array = l.classes.load(UNDO_ARRAY)?;
                get!("listeners", "Ljava/util/Vector;");
                c.extend([
                    I32Const(0),
                    l.new_array(array),
                    call!(
                        VECTOR,
                        "toArray",
                        "([Ljava/lang/Object;)[Ljava/lang/Object;"
                    ),
                ]);
            }
            "getUpdateLevel" => field(class, level, 0, &mut c),
            "createCompoundEdit" => {
                locals.push(PAYLOAD);
                new!(COMPOUND, 1);
                c.push(LocalGet(1));
            }
            "postEdit" => {
                field(class, level, 0, &mut c);
                c.push(If(EMPTY));
                field(class, group, 0, &mut c);
                c.extend([
                    LocalGet(1),
                    call!(COMPOUND, "addEdit", ADD_EDIT),
                    Drop,
                    Else,
                    LocalGet(0),
                    LocalGet(1),
                    call!(SUPPORT, "_postEdit", POST_EDIT),
                    End,
                ]);
            }
            "_postEdit" => {
                let array = l.classes.load(UNDO_ARRAY)?;
                let event = l.allocate(class, UNDO_EVENT)?;
                let ctor = l
                    .construct(
                        class,
                        &method(UNDO_EVENT, "<init>", UNDO_INIT),
                        event,
                        event,
                    )?
                    .context("undo notification")?;
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                c.extend([l.new_object(event), LocalTee(2)]);
                get!("realSource", OBJ);
                c.extend([
                    LocalGet(1),
                    Call(ctor),
                    LocalGet(0),
                    call!(SUPPORT, "getUndoableEditListeners", GET_UNDO_LISTENERS),
                    LocalSet(3),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(4),
                    LocalGet(3),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(3),
                    cast(array),
                    LocalGet(4),
                    ArrayGet(array),
                    LocalGet(2),
                    call!(UNDO_LISTENER, "undoableEditHappened", UNDO_CALLBACK),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
            }
            "beginUpdate" | "endUpdate" => {
                let begin = key == "beginUpdate";
                if begin {
                    field(class, level, 0, &mut c);
                    c.extend([
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(SUPPORT, "createCompoundEdit", CREATE_GROUP),
                        store(class, group),
                        End,
                    ]);
                }
                c.extend([LocalGet(0), cast(class)]);
                field(class, level, 0, &mut c);
                c.extend([
                    I32Const(if begin { 1 } else { -1 }),
                    I32Add,
                    store(class, level),
                ]);
                if !begin {
                    field(class, level, 0, &mut c);
                    c.extend([I32Eqz, If(EMPTY)]);
                    field(class, group, 0, &mut c);
                    c.extend([call!(COMPOUND, "end", "()V"), LocalGet(0)]);
                    field(class, group, 0, &mut c);
                    c.push(call!(SUPPORT, "_postEdit", POST_EDIT));
                    put!("compoundEdit", COMPOUND_TYPE, RefNull(NULL_REF));
                    c.push(End);
                }
            }
            _ => bail!("unknown edit support {key}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
