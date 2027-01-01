//! Resolve equality and map paths through application callbacks. The Rust
//! selection model operates on indices into the resulting distinct path pool.
use super::*;
mod extras;
use unjw_swing::TreeSelectionEdit as Edit;
use unjw_swing::api::{
    column::PROPS,
    events::{CHOICE_INIT, PATH_TYPE, PATHS_TYPE, REGISTRY, TREE_CHOICE},
    menu::SUPPORT_EDT,
    tree_selection::*,
};
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const PATH_SET: &str = "java/util/Hashtable";
const PATH_SET_DESC: &str = "Ljava/util/Hashtable;";
const POOL: &str = "java/util/ArrayList";
const GET_REG: &str = "(Ljava/lang/Class;)[Ljava/util/EventListener;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if unjw_swing::api::tree_selection::extras::handles(&m.class, &m.name) {
        return extras::bind(l, class, m);
    }
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let arr = l.classes.load(PATHS_TYPE)?;
    let ints = l.classes.load("[I")?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MAPPER | PATH_LISTENER),
                )?
                .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(CHOICE, $k, $d)
        };
    }
    macro_rules! private {
        ($k:expr,$d:expr) => {
            Call(l.special_call(class, &method(CHOICE, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, CHOICE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,CHOICE,$k,$d)?)])}}
    macro_rules! selection {
        () => {
            get!("selection", PATHS_TYPE)
        };
    }
    macro_rules! selected_count {
        () => {
            c.extend([LocalGet(0), own!("getSelectionCount", "()I")])
        };
    }
    macro_rules! edit {
        ($op:expr) => {
            c.extend([
                LocalGet(0),
                I32Const($op as i32),
                RefNull(NULL_REF),
                private!("editSelection", TREE_EDIT),
            ])
        };
    }
    nonnull(0, l, &mut c);
    match key {
        "<init>" => {
            locals.push(PAYLOAD);
            for (owner, k, ty) in [
                (PATH_SET, "uniquePaths", PATH_SET_DESC),
                (PATH_SET, "lastPaths", PATH_SET_DESC),
                (REGISTRY, "listenerList", REG_DESC),
                (SELECTION, "listSelectionModel", LIST_MODEL),
                (SUPPORT_EDT, "changeSupport", PROP_DESC),
            ] {
                let obj = l.allocate(class, owner)?;
                let d = if owner == SUPPORT_EDT {
                    "(Ljava/lang/Object;)V"
                } else {
                    "()V"
                };
                let init = l
                    .construct(class, &method(owner, key, d), obj, obj)?
                    .context("tree selection state")?;
                c.extend([l.new_object(obj), LocalTee(1)]);
                if owner == SUPPORT_EDT {
                    c.push(LocalGet(0));
                }
                c.push(Call(init));
                put!(k, ty, LocalGet(1));
            }
            put!("selectionMode", "I", I32Const(4));
            put!("leadIndex", "I", I32Const(-1));
            put!("leadRow", "I", I32Const(-1));
            put!("selection", PATHS_TYPE, I32Const(0), l.new_array(arr));
        }
        "getSelectionMode" => get!("selectionMode", "I"),
        "setSelectionMode" => {
            locals.push(INT);
            get!("selectionMode", "I");
            c.extend([
                LocalSet(2),
                LocalGet(1),
                I32Const(1),
                I32Ne,
                LocalGet(1),
                I32Const(2),
                I32Ne,
                I32And,
                If(EMPTY),
                I32Const(4),
                LocalSet(1),
                End,
                LocalGet(1),
                LocalGet(2),
                I32Eq,
                If(EMPTY),
                Return,
                End,
            ]);
            put!("selectionMode", "I", LocalGet(1));
            get!("changeSupport", PROP_DESC);
            c.extend([
                Call(
                    l.string_literal(&"selectionMode".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(PROPS, "firePropertyChange", "(Ljava/lang/String;II)V"),
            ]);
        }
        "addPropertyChangeListener"
        | "removePropertyChangeListener"
        | "getPropertyChangeListeners" => {
            get!("changeSupport", PROP_DESC);
            if !key.starts_with("get") {
                c.push(LocalGet(1));
            }
            c.push(call!(PROPS, key, &m.descriptor));
        }
        "getRowMapper" => get!("rowMapper", MAP_DESC),
        "setRowMapper" => {
            put!("rowMapper", MAP_DESC, LocalGet(1));
            c.extend([LocalGet(0), own!("resetRowSelection", "()V")]);
        }
        "getLeadSelectionPath" => get!("leadPath", PATH_TYPE),
        "getLeadSelectionRow" => get!("leadRow", "I"),
        "getSelectionCount" => {
            selection!();
            c.extend([cast(arr), ArrayLen]);
        }
        "isSelectionEmpty" => {
            selected_count!();
            c.push(I32Eqz);
        }
        "getSelectionPath" => {
            selected_count!();
            c.extend([I32Eqz, If(EMPTY), RefNull(NULL_REF), Return, End]);
            selection!();
            c.extend([cast(arr), I32Const(0), ArrayGet(arr)]);
        }
        "getSelectionPaths" => {
            locals.push(PAYLOAD);
            selected_count!();
            c.extend([l.new_array(arr), LocalTee(1), cast(arr), I32Const(0)]);
            selection!();
            c.extend([
                cast(arr),
                I32Const(0),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(1),
            ]);
        }
        "isPathSelected" | "updateLeadIndex" => {
            let update = key == "updateLeadIndex";
            if update {
                locals.push(PAYLOAD);
                get!("leadPath", PATH_TYPE);
                c.push(LocalSet(1));
                put!("leadIndex", "I", I32Const(-1));
            }
            locals.push(INT);
            c.extend([
                Block(EMPTY),
                LocalGet(1),
                RefIsNull,
                BrIf(0),
                Loop(EMPTY),
                LocalGet(2),
            ]);
            selected_count!();
            c.extend([I32GeU, BrIf(1), LocalGet(1)]);
            selection!();
            c.extend([
                cast(arr),
                LocalGet(2),
                ArrayGet(arr),
                call!(PATH, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
            ]);
            if update {
                put!("leadIndex", "I", LocalGet(2));
            } else {
                c.push(I32Const(1));
            }
            c.extend([
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            if !update {
                c.push(I32Const(0));
            }
        }
        "getMinSelectionRow" | "getMaxSelectionRow" | "isRowSelected" => {
            get!("listSelectionModel", LIST_MODEL);
            let k = match key {
                "getMinSelectionRow" => "getMinSelectionIndex",
                "getMaxSelectionRow" => "getMaxSelectionIndex",
                _ => {
                    c.push(LocalGet(1));
                    "isSelectedIndex"
                }
            };
            c.push(call!(SELECTION, k, &m.descriptor));
        }
        "getSelectionRows" => {
            locals.push(PAYLOAD);
            get!("rowMapper", MAP_DESC);
            c.push(RefIsNull);
            selected_count!();
            c.extend([
                I32Eqz,
                I32Or,
                If(EMPTY),
                I32Const(0),
                l.new_array(ints),
                Return,
                End,
            ]);
            get!("rowMapper", MAP_DESC);
            selection!();
            c.extend([
                call!(MAPPER, "getRowsForPaths", MAP_ROWS),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                cast(ints),
                Call(l.import(Import::SwingVisibleRows)),
            ]);
        }
        "refreshRows" => {
            locals.extend([PAYLOAD, INT, INT]);
            get!("listSelectionModel", LIST_MODEL);
            c.push(call!(SELECTION, "clearSelection", "()V"));
            put!("leadRow", "I", I32Const(-1));
            get!("rowMapper", MAP_DESC);
            c.push(RefIsNull);
            selected_count!();
            c.extend([I32Eqz, I32Or, If(EMPTY), Return, End]);
            get!("rowMapper", MAP_DESC);
            selection!();
            c.extend([
                call!(MAPPER, "getRowsForPaths", MAP_ROWS),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(ints),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(1),
                cast(ints),
                LocalGet(2),
                ArrayGet(ints),
                LocalTee(3),
                I32Const(0),
                I32GeS,
                If(EMPTY),
            ]);
            get!("listSelectionModel", LIST_MODEL);
            c.extend([
                LocalGet(3),
                LocalGet(3),
                call!(SELECTION, "addSelectionInterval", "(II)V"),
                End,
                LocalGet(2),
            ]);
            get!("leadIndex", "I");
            c.extend([I32Eq, If(EMPTY)]);
            put!("leadRow", "I", LocalGet(3));
            c.extend([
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
        "resetRowSelection" => {
            c.extend([
                LocalGet(0),
                private!("refreshRows", "()V"),
                LocalGet(0),
                own!("insureRowContinuity", "()V"),
            ]);
        }
        "insureRowContinuity" => {
            get!("selectionMode", "I");
            c.extend([I32Const(4), I32Ne, If(EMPTY)]);
            edit!(Edit::Reset);
            c.push(End);
        }
        "insureUniqueness" => {} // The Rust selection model already removes duplicates.
        "clearSelection" => edit!(Edit::Clear),
        "setSelectionPath" | "addSelectionPath" | "removeSelectionPath" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            if key == "setSelectionPath" {
                edit!(Edit::Replace);
            }
            c.extend([
                Return,
                End,
                I32Const(1),
                l.new_array(arr),
                LocalTee(2),
                cast(arr),
                I32Const(0),
                LocalGet(1),
                ArraySet(arr),
                LocalGet(0),
                LocalGet(2),
                own!(&format!("{key}s"), "([Ljavax/swing/tree/TreePath;)V"),
            ]);
        }
        "setSelectionPaths" | "addSelectionPaths" | "removeSelectionPaths" => {
            let op = match key {
                "addSelectionPaths" => Edit::Add,
                "removeSelectionPaths" => Edit::Remove,
                _ => Edit::Replace,
            };
            c.extend([
                LocalGet(0),
                I32Const(op as i32),
                LocalGet(1),
                private!("editSelection", TREE_EDIT),
            ]);
        }
        "editSelection" => {
            // 3 previous lead, 4 old count, 5 distinct path list, 6 requested IDs,
            // 7 loop, 8 path, 9 ID, 10 typed pool, 11 rows, 12 result, 13 delta,
            // 14 flags, 15 lead, 16 event.
            locals.extend([
                PAYLOAD, INT, PAYLOAD, PAYLOAD, INT, PAYLOAD, INT, PAYLOAD, PAYLOAD, PAYLOAD,
                PAYLOAD, PAYLOAD, INT, PAYLOAD,
            ]);
            let list = l.allocate(class, POOL)?;
            let init = l
                .construct(class, &method(POOL, "<init>", "()V"), list, list)?
                .context("tree path pool")?;
            let bits = l.classes.load("[Z")?;
            get!("leadPath", PATH_TYPE);
            c.push(LocalSet(3));
            selected_count!();
            c.extend([
                LocalSet(4),
                l.new_object(list),
                LocalTee(5),
                Call(init),
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(arr),
                LocalSet(2),
                End,
                LocalGet(2),
                cast(arr),
                ArrayLen,
                l.new_array(ints),
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(4),
                I32GeU,
                BrIf(1),
                LocalGet(5),
            ]);
            selection!();
            c.extend([
                cast(arr),
                LocalGet(7),
                ArrayGet(arr),
                call!(POOL, "add", "(Ljava/lang/Object;)Z"),
                Drop,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                I32Const(0),
                LocalSet(7),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                I32Const(-1),
                LocalSet(9),
                LocalGet(2),
                cast(arr),
                LocalGet(7),
                ArrayGet(arr),
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                LocalGet(8),
                call!(POOL, "indexOf", "(Ljava/lang/Object;)I"),
                LocalTee(9),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(5),
                call!(POOL, "size", "()I"),
                LocalSet(9),
                LocalGet(5),
                LocalGet(8),
                call!(POOL, "add", "(Ljava/lang/Object;)Z"),
                Drop,
                End,
                End,
                LocalGet(6),
                cast(ints),
                LocalGet(7),
                LocalGet(9),
                ArraySet(ints),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                LocalGet(5),
                call!(POOL, "size", "()I"),
                l.new_array(arr),
                LocalSet(10),
                I32Const(0),
                LocalSet(7),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(10),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(10),
                cast(arr),
                LocalGet(7),
                LocalGet(5),
                LocalGet(7),
                call!(POOL, "get", "(I)Ljava/lang/Object;"),
                ArraySet(arr),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
            ]);
            get!("selectionMode", "I");
            c.extend([I32Const(2), I32Eq]);
            get!("rowMapper", MAP_DESC);
            c.extend([
                RefIsNull,
                I32Eqz,
                I32And,
                LocalGet(10),
                cast(arr),
                ArrayLen,
                I32Eqz,
                I32Eqz,
                I32And,
                If(EMPTY),
            ]);
            get!("rowMapper", MAP_DESC);
            c.extend([
                LocalGet(10),
                call!(MAPPER, "getRowsForPaths", MAP_ROWS),
                LocalSet(11),
                End,
                LocalGet(10),
                cast(arr),
                LocalGet(6),
                cast(ints),
                LocalGet(11),
                RefCastNullable(HeapType::Concrete(ints)),
                I32Const(0),
                l.new_array(bits),
                LocalGet(1),
            ]);
            get!("selectionMode", "I");
            c.push(LocalGet(4));
            get!("leadIndex", "I");
            // Reuse the two Hashtable instances across replacements, including
            // their bucket counts after a previous large selection.
            c.extend([
                LocalGet(1),
                I32Const(Edit::Replace as i32),
                I32Eq,
                If(EMPTY),
            ]);
            get!("uniquePaths", PATH_SET_DESC);
            c.push(LocalSet(8));
            get!("lastPaths", PATH_SET_DESC);
            c.push(LocalSet(16));
            put!("uniquePaths", PATH_SET_DESC, LocalGet(16));
            put!("lastPaths", PATH_SET_DESC, LocalGet(8));
            c.push(End);
            get!("uniquePaths", PATH_SET_DESC);
            get!("lastPaths", PATH_SET_DESC);
            for (name, desc) in [
                ("clear", "()V"),
                (
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                ),
                ("remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                ("keys", "()Ljava/util/Enumeration;"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(PATH_SET, name, desc), false)?
                        .0,
                ));
            }
            c.extend([
                RefFunc(
                    l.virtual_call(
                        class,
                        &method(
                            "java/util/Enumeration",
                            "nextElement",
                            "()Ljava/lang/Object;",
                        ),
                        true,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingTreeSelection)),
                LocalSet(15),
                LocalSet(14),
                LocalSet(13),
                LocalSet(12),
                LocalGet(1),
                I32Const(Edit::Replace as i32),
                I32Ne,
                LocalGet(13),
                cast(arr),
                ArrayLen,
                I32Eqz,
                I32And,
                If(EMPTY),
                Return,
                End,
            ]);
            put!("selection", PATHS_TYPE, LocalGet(12));
            put!("leadIndex", "I", LocalGet(15));
            c.extend([LocalGet(15), I32Const(0), I32LtS, If(EMPTY)]);
            put!("leadPath", PATH_TYPE, RefNull(NULL_REF));
            c.push(Else);
            put!(
                "leadPath",
                PATH_TYPE,
                LocalGet(12),
                cast(arr),
                LocalGet(15),
                ArrayGet(arr)
            );
            c.push(End);
            c.extend([
                LocalGet(0),
                own!("insureUniqueness", "()V"),
                LocalGet(0),
                private!("refreshRows", "()V"),
                LocalGet(13),
                cast(arr),
                ArrayLen,
                If(EMPTY),
            ]);
            let event = l.allocate(class, TREE_CHOICE)?;
            let ctor = l
                .construct(
                    class,
                    &method(TREE_CHOICE, "<init>", CHOICE_INIT),
                    event,
                    event,
                )?
                .context("tree selection event")?;
            c.extend([
                l.new_object(event),
                LocalTee(16),
                LocalGet(0),
                LocalGet(13),
                LocalGet(14),
                LocalGet(3),
            ]);
            get!("leadPath", PATH_TYPE);
            c.extend([
                Call(ctor),
                LocalGet(0),
                LocalGet(16),
                own!("fireValueChanged", FIRE),
                End,
            ]);
        }
        "getListeners"
        | "getTreeSelectionListeners"
        | "addTreeSelectionListener"
        | "removeTreeSelectionListener" => {
            let ty = l.classes.load(PATH_LISTENER)?;
            get!("listenerList", REG_DESC);
            c.push(if key == "getListeners" {
                LocalGet(1)
            } else {
                Call(l.class_mirror(ty).1)
            });
            if key.starts_with("get") {
                c.push(call!(REGISTRY, "getListeners", GET_REG));
            } else {
                c.extend([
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
        }
        "fireValueChanged" => {
            let obj = l.classes.load("[Ljava/lang/Object;")?;
            locals.extend([PAYLOAD, INT]);
            get!("listenerList", REG_DESC);
            c.extend([
                call!(REGISTRY, "getListenerList", "()[Ljava/lang/Object;"),
                LocalTee(2),
                cast(obj),
                ArrayLen,
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                cast(obj),
                LocalGet(3),
                I32Const(2),
                I32Sub,
                LocalTee(3),
                I32Const(1),
                I32Add,
                ArrayGet(obj),
                LocalGet(1),
                call!(PATH_LISTENER, "valueChanged", FIRE),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown tree selection method {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
