//! Keep model references and callbacks in the application heap. Only integer
//! row mappings cross the host boundary for stable sorting and inversion.
use super::*;
use crate::java::classfile::swing::{
    filter::{FILTER, INCLUDE},
    rows::*,
    sorter::{KEY, ORDER, SORTER},
};
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const LIST_API: &str = "java/util/List";
const ARRAY_LIST: &str = "java/util/ArrayList";
const COLLECTIONS: &str = "java/util/Collections";
const NAT: &str = "java/lang/Comparable";
const COLLATOR: &str = "java/text/Collator";
const GET_MODEL: &str = "()Ljava/lang/Object;";
const GET_ORDER: &str = "()Ljavax/swing/SortOrder;";
const GET: &str = "(I)Ljava/lang/Object;";
const COMPARATORS: &str = "[Ljava/util/Comparator;";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TM | NAT | CMP | LIST_API),
                )?
                .0,
            )
        };
    }
    macro_rules! special {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! read {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, name, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,name,$k,$d)?)])}}
    macro_rules! reject {
        ($e:ident) => {{
            c.push(If(EMPTY));
            throw(Builtin::$e, l, &mut c);
            c.push(End);
        }};
    }
    macro_rules! order {
        ($k:expr) => {
            GlobalGet(super::sorter::enum_field(l, class, m, ORDER, $k)?)
        };
    }
    macro_rules! collator {
        () => {
            stat!(COLLATOR, "getInstance", "()Ljava/text/Collator;")
        };
    }
    macro_rules! base_init {
        ($t:expr) => {{
            let parent = l.classes.load($t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "()V"), parent, class)?
                .context("row sorter parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }};
    }
    nonnull(0, l, &mut c);
    match (name, key) {
        (CONVERTER | WRAP, "<init>") => {}
        (NATURAL, "compare") => c.extend([
            LocalGet(1),
            LocalGet(2),
            call!(NAT, "compareTo", "(Ljava/lang/Object;)I"),
        ]),
        (ITEM, _) => {
            read!("wrapper", WD);
            if !matches!(key, "getModel" | "getValueCount") {
                read!("row", "I");
            }
            if matches!(key, "getValue" | "getStringValue") {
                c.push(LocalGet(1));
            }
            let (k, d) = match key {
                "getModel" => (key, GET_MODEL),
                "getValueCount" => ("getColumnCount", "()I"),
                "getValue" => ("getValueAt", VALUE),
                "getStringValue" => ("getStringValueAt", STRVAL),
                _ => (key, GET),
            };
            c.push(call!(WRAP, k, d));
        }
        (TW, "getIdentifier") => c.extend([
            LocalGet(1),
            stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
        ]),
        (TW, "getModel") => read!("table", TD),
        (TW, "getRowCount" | "getColumnCount") => {
            read!("table", TD);
            c.extend([RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            read!("table", TD);
            c.push(call!(TM, key, "()I"));
        }
        (TW, "getValueAt") => {
            read!("table", TD);
            c.extend([LocalGet(1), LocalGet(2), call!(TM, key, VALUE)]);
        }
        (TW | WRAP, "getStringValueAt") => {
            locals.push(PAYLOAD);
            let empty = Call(l.string_literal(&[]).1);
            if name == TW {
                read!("owner", "Ljavax/swing/table/TableRowSorter;");
                c.extend([
                    call!(
                        TS,
                        "getStringConverter",
                        "()Ljavax/swing/table/TableStringConverter;"
                    ),
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    special!(WRAP, key, STRVAL),
                    Return,
                    End,
                    LocalGet(3),
                ]);
                read!("table", TD);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(CONVERTER, "toString", CONVERT),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(WRAP, "getValueAt", VALUE),
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                    empty.clone(),
                    Return,
                    End,
                    LocalGet(3),
                    call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                ]);
            }
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                empty,
                Return,
                End,
                LocalGet(3),
            ]);
        }
        (TS, "<init>" | "setModel") => {
            if key == "<init>" {
                base_init!(DEFAULT);
            }
            let w = l.allocate(class, TW)?;
            let local = if m.descriptor == "()V" { 1 } else { 2 };
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(w),
                LocalTee(local),
                cast(w),
                LocalGet(0),
                store(
                    w,
                    slot(
                        l,
                        class,
                        m,
                        TW,
                        "owner",
                        "Ljavax/swing/table/TableRowSorter;",
                    )?,
                ),
            ]);
            if local == 2 {
                c.extend([
                    LocalGet(local),
                    cast(w),
                    LocalGet(1),
                    store(w, slot(l, class, m, TW, "table", TD)?),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(local),
                call!(DEFAULT, "setModelWrapper", SET_WRAP),
            ]);
        }
        (TS, "setStringConverter") => put!("converter", CD, LocalGet(1)),
        (TS, "getStringConverter") => read!("converter", CD),
        (TS, "getComparator" | "useToString") => {
            let string = l.classes.load("java/lang/String")?;
            let comparable = l.classes.load(NAT)?;
            let get = key == "getComparator";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                special!(DEFAULT, "getComparator", GET_CMP),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                if get { LocalGet(2) } else { I32Const(0) },
                Return,
                End,
                LocalGet(0),
                call!(DEFAULT, "getModel", GET_MODEL),
                LocalGet(1),
                call!(TM, "getColumnClass", "(I)Ljava/lang/Class;"),
                LocalTee(2),
                Call(l.class_mirror(string).1),
                RefEq,
                If(EMPTY),
                if get { collator!() } else { I32Const(0) },
                Return,
                End,
                Call(l.class_mirror(comparable).1),
                LocalGet(2),
                call!(
                    "java/lang/Class",
                    "isAssignableFrom",
                    "(Ljava/lang/Class;)Z"
                ),
            ]);
            if get {
                let nat = l.allocate(class, NATURAL)?;
                c.extend([If(EMPTY), l.new_object(nat), Return, End, collator!()]);
            } else {
                c.push(I32Eqz);
            }
        }
        (DEFAULT, "<init>") => {
            base_init!(SORTER);
            put!("limit", "I", I32Const(3));
            put!(
                "keys",
                LD,
                stat!(COLLECTIONS, "emptyList", "()Ljava/util/List;")
            );
        }
        (DEFAULT, "getModelWrapper") => read!("wrapper", WD),
        (DEFAULT, "getModel" | "getModelRowCount") => {
            read!("wrapper", WD);
            c.push(if key == "getModel" {
                call!(WRAP, key, GET_MODEL)
            } else {
                call!(WRAP, "getRowCount", "()I")
            });
        }
        (DEFAULT, "setModelWrapper") => {
            locals.push(INT);
            c.extend([LocalGet(1), RefIsNull]);
            reject!(IllegalArgumentException);
            read!("wrapper", WD);
            c.extend([RefIsNull, LocalSet(2)]);
            put!("wrapper", WD, LocalGet(1));
            c.extend([LocalGet(2), If(EMPTY)]);
            put!("count", "I", LocalGet(1), call!(WRAP, "getRowCount", "()I"));
            c.extend([
                Else,
                LocalGet(0),
                call!(DEFAULT, "modelStructureChanged", "()V"),
                End,
            ]);
        }
        (DEFAULT, "getMaxSortKeys") => read!("limit", "I"),
        (DEFAULT, "setMaxSortKeys") => {
            c.extend([LocalGet(1), I32Const(1), I32LtS]);
            reject!(IllegalArgumentException);
            put!("limit", "I", LocalGet(1));
        }
        (DEFAULT, "getSortsOnUpdates") => read!("updates", "Z"),
        (DEFAULT, "setSortsOnUpdates") => put!("updates", "Z", LocalGet(1)),
        (DEFAULT, "getRowFilter") => read!("filter", FD),
        (DEFAULT, "setRowFilter") => {
            put!("filter", FD, LocalGet(1));
            c.extend([LocalGet(0), call!(DEFAULT, "sort", "()V")]);
        }
        (DEFAULT, "getSortKeys") => read!("keys", LD),
        (DEFAULT, "checkColumn") => {
            c.push(LocalGet(1));
            read!("wrapper", WD);
            c.extend([call!(WRAP, "getColumnCount", "()I"), I32GeU]);
            reject!(IndexOutOfBoundsException);
        }
        (DEFAULT, "useToString") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(DEFAULT, "getComparator", GET_CMP),
            RefIsNull,
        ]),
        (DEFAULT, "setComparator" | "getComparator" | "setSortable" | "isSortable") => {
            let cmp = key.ends_with("Comparator");
            let (k, d) = if cmp {
                ("comparators", COMPARATORS)
            } else {
                ("disabled", "[Z")
            };
            let arr = l.classes.load(d)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                special!(DEFAULT, "checkColumn", "(I)V"),
            ]);
            read!(k, d);
            c.extend([RefIsNull, If(EMPTY)]);
            if key.starts_with("set") {
                c.extend([LocalGet(0), cast(class)]);
                read!("wrapper", WD);
                c.extend([
                    call!(WRAP, "getColumnCount", "()I"),
                    l.new_array(arr),
                    store(class, slot(l, class, m, name, k, d)?),
                    End,
                ]);
                read!(k, d);
                c.extend([cast(arr), LocalGet(1), LocalGet(2)]);
                if !cmp {
                    c.push(I32Eqz);
                }
                c.push(ArraySet(arr));
            } else {
                c.extend([
                    if cmp { RefNull(NULL_REF) } else { I32Const(1) },
                    Return,
                    End,
                ]);
                read!(k, d);
                c.extend([cast(arr), LocalGet(1)]);
                if cmp {
                    c.push(ArrayGet(arr));
                } else {
                    c.extend([ArrayGetU(arr), I32Eqz]);
                }
            }
        }
        (DEFAULT, "getViewRowCount") => {
            read!("view", "[I");
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(DEFAULT, "getModelRowCount", "()I"),
                Return,
                End,
            ]);
            read!("view", "[I");
            c.extend([cast(l.classes.load("[I")?), ArrayLen]);
        }
        (DEFAULT, "convertRowIndexToView" | "convertRowIndexToModel") => {
            let k = if key.ends_with("View") {
                "inverse"
            } else {
                "view"
            };
            let arr = l.classes.load("[I")?;
            read!(k, "[I");
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(DEFAULT, "getModelRowCount", "()I"),
                I32GeU,
            ]);
            reject!(IndexOutOfBoundsException);
            c.extend([LocalGet(1), Return, End, LocalGet(1)]);
            read!(k, "[I");
            c.extend([cast(arr), ArrayLen, I32GeU]);
            reject!(ArrayIndexOutOfBoundsException);
            read!(k, "[I");
            c.extend([cast(arr), LocalGet(1), ArrayGet(arr)]);
        }
        (DEFAULT, "modelStructureChanged") => {
            for (k, d) in [
                ("view", "[I"),
                ("inverse", "[I"),
                ("disabled", "[Z"),
                ("comparators", COMPARATORS),
            ] {
                put!(k, d, RefNull(NULL_REF));
            }
            put!(
                "count",
                "I",
                LocalGet(0),
                call!(DEFAULT, "getModelRowCount", "()I")
            );
            read!("keys", LD);
            c.extend([
                call!(LIST_API, "size", "()I"),
                If(EMPTY),
                LocalGet(0),
                RefNull(NULL_REF),
                call!(DEFAULT, "setSortKeys", SET_KEYS),
                Else,
                LocalGet(0),
                call!(DEFAULT, "sort", "()V"),
                End,
            ]);
        }
        (DEFAULT, "rowsInserted" | "rowsDeleted" | "rowsUpdated" | "allRowsChanged") => {
            if m.descriptor == "(III)V" {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    special!(DEFAULT, "checkColumn", "(I)V"),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(DEFAULT, "rowsUpdated", "(II)V"),
                ]);
            } else {
                if key != "allRowsChanged" {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        I32LtS,
                        LocalGet(1),
                        LocalGet(2),
                        I32GtS,
                        I32Or,
                        LocalGet(1),
                    ]);
                    read!("count", "I");
                    c.extend([I32GtS, I32Or, LocalGet(2)]);
                    if key == "rowsInserted" {
                        c.extend([LocalGet(0), call!(DEFAULT, "getModelRowCount", "()I")]);
                    } else {
                        read!("count", "I");
                    }
                    c.extend([I32GeS, I32Or]);
                    reject!(IndexOutOfBoundsException);
                }
                if key == "rowsUpdated" {
                    read!("updates", "Z");
                    c.extend([I32Eqz, If(EMPTY), Return, End]);
                }
                put!(
                    "count",
                    "I",
                    LocalGet(0),
                    call!(DEFAULT, "getModelRowCount", "()I")
                );
                c.extend([LocalGet(0), call!(DEFAULT, "sort", "()V")]);
            }
        }
        (DEFAULT, "toggleSortOrder" | "setSortKeys") => {
            // 2 is a defensive copy, 3 the source list, 4 the current key, 5 its index.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, PAYLOAD]);
            let list = l.allocate(class, ARRAY_LIST)?;
            let init = l
                .construct(class, &method(ARRAY_LIST, "<init>", "()V"), list, list)?
                .context("sort keys")?;
            let toggle = key == "toggleSortOrder";
            if toggle {
                let ord = l.classes.load(ORDER)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(DEFAULT, "isSortable", "(I)Z"),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    Call(l.initialize(ord)),
                    order!("ASCENDING"),
                    LocalSet(6),
                ]);
                read!("keys", LD);
            } else {
                c.push(LocalGet(1));
            }
            c.extend([
                LocalSet(3),
                l.new_object(list),
                LocalTee(2),
                Call(init),
                Block(EMPTY),
                LocalGet(3),
                RefIsNull,
                BrIf(0),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(3),
                call!(LIST_API, "size", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(3),
                LocalGet(5),
                call!(LIST_API, "get", GET),
                LocalSet(4),
            ]);
            if toggle {
                c.extend([
                    LocalGet(4),
                    call!(KEY, "getColumn", "()I"),
                    LocalGet(1),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(5),
                    I32Eqz,
                    LocalGet(4),
                    call!(KEY, "getSortOrder", GET_ORDER),
                    order!("ASCENDING"),
                    RefEq,
                    I32And,
                    If(EMPTY),
                    order!("DESCENDING"),
                    LocalSet(6),
                    End,
                    Else,
                    LocalGet(2),
                    call!(ARRAY_LIST, "size", "()I"),
                    I32Const(1),
                    I32Add,
                ]);
                read!("limit", "I");
                c.extend([I32LtS, If(EMPTY)]);
            } else {
                c.extend([LocalGet(4), RefIsNull]);
                reject!(IllegalArgumentException);
                c.extend([LocalGet(4), call!(KEY, "getColumn", "()I")]);
                read!("wrapper", WD);
                c.extend([call!(WRAP, "getColumnCount", "()I"), I32GeU]);
                reject!(IllegalArgumentException);
            }
            c.extend([
                LocalGet(2),
                LocalGet(4),
                call!(ARRAY_LIST, "add", "(Ljava/lang/Object;)Z"),
                Drop,
            ]);
            if toggle {
                c.extend([End, End]);
            }
            c.extend([
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
            ]);
            if toggle {
                let ty = l.allocate(class, KEY)?;
                let init = l
                    .construct(
                        class,
                        &method(KEY, "<init>", "(ILjavax/swing/SortOrder;)V"),
                        ty,
                        ty,
                    )?
                    .context("new sort key")?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(4),
                    LocalGet(1),
                    LocalGet(6),
                    Call(init),
                    LocalGet(2),
                    I32Const(0),
                    LocalGet(4),
                    call!(ARRAY_LIST, "add", "(ILjava/lang/Object;)V"),
                    LocalGet(0),
                    LocalGet(2),
                    call!(DEFAULT, "setSortKeys", SET_KEYS),
                ]);
            } else {
                c.push(LocalGet(2));
                read!("keys", LD);
                c.extend([
                    call!(ARRAY_LIST, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    Return,
                    End,
                ]);
                put!(
                    "keys",
                    LD,
                    LocalGet(2),
                    stat!(
                        COLLECTIONS,
                        "unmodifiableList",
                        "(Ljava/util/List;)Ljava/util/List;"
                    )
                );
                c.extend([
                    LocalGet(0),
                    call!(SORTER, "fireSortOrderChanged", "()V"),
                    LocalGet(0),
                    call!(DEFAULT, "sort", "()V"),
                ]);
            }
        }
        (DEFAULT, "compareRows") => {
            // 3 keys, 4 index, 5 key, 6 column, 7 useToString, 8/9 values, 10 comparator, 11 result
            locals.extend([
                PAYLOAD, INT, PAYLOAD, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD, INT,
            ]);
            read!("keys", LD);
            c.extend([
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(3),
                call!(LIST_API, "size", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(3),
                LocalGet(4),
                call!(LIST_API, "get", GET),
                LocalTee(5),
                call!(KEY, "getSortOrder", GET_ORDER),
                order!("UNSORTED"),
                RefEq,
                BrIf(1),
                LocalGet(5),
                call!(KEY, "getColumn", "()I"),
                LocalSet(6),
                LocalGet(0),
                LocalGet(6),
                call!(DEFAULT, "useToString", "(I)Z"),
                LocalSet(7),
            ]);
            for i in 1..=2 {
                c.extend([LocalGet(7), If(EMPTY)]);
                read!("wrapper", WD);
                c.extend([
                    LocalGet(i),
                    LocalGet(6),
                    call!(WRAP, "getStringValueAt", STRVAL),
                    LocalSet(i + 7),
                    Else,
                ]);
                read!("wrapper", WD);
                c.extend([
                    LocalGet(i),
                    LocalGet(6),
                    call!(WRAP, "getValueAt", VALUE),
                    LocalSet(i + 7),
                    End,
                ]);
            }
            c.extend([
                LocalGet(8),
                RefIsNull,
                LocalGet(9),
                RefIsNull,
                I32Or,
                If(EMPTY),
                LocalGet(9),
                RefIsNull,
                LocalGet(8),
                RefIsNull,
                I32Sub,
                LocalSet(11),
                Else,
                LocalGet(0),
                LocalGet(6),
                call!(DEFAULT, "getComparator", GET_CMP),
                LocalTee(10),
                RefIsNull,
                If(EMPTY),
                collator!(),
                LocalSet(10),
                End,
                LocalGet(10),
                LocalGet(8),
                LocalGet(9),
                call!(CMP, "compare", COMPARE),
                LocalSet(11),
                End,
                LocalGet(11),
                If(EMPTY),
                LocalGet(5),
                call!(KEY, "getSortOrder", GET_ORDER),
                order!("DESCENDING"),
                RefEq,
                If(EMPTY),
                I32Const(0),
                LocalGet(11),
                I32Sub,
                Return,
                End,
                LocalGet(11),
                Return,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                I32Const(0),
            ]);
        }
        (DEFAULT, "sort") => {
            // Immutable previous view for the event. The current mappings are published
            // only after all filter and comparator callbacks return successfully.
            locals.extend([
                PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT,
                INT, INT, INT, INT,
            ]);
            let arr = l.classes.load("[I")?;
            let ord = l.classes.load(ORDER)?;
            c.push(Call(l.initialize(ord)));
            read!("view", "[I");
            c.push(LocalSet(1));
            read!("filter", FD);
            c.push(LocalSet(2));
            c.extend([LocalGet(2), RefIsNull, If(EMPTY), Block(EMPTY)]);
            read!("keys", LD);
            c.extend([call!(LIST_API, "size", "()I"), If(EMPTY)]);
            read!("keys", LD);
            c.extend([
                I32Const(0),
                call!(LIST_API, "get", GET),
                call!(KEY, "getSortOrder", GET_ORDER),
                order!("UNSORTED"),
                RefEq,
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            put!("view", "[I", RefNull(NULL_REF));
            put!("inverse", "[I", RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(SORTER, "fireRowSorterChanged", "([I)V"),
                Return,
                End,
                End,
            ]);
            let item = l.allocate(class, ITEM)?;
            c.extend([
                LocalGet(0),
                call!(DEFAULT, "getModelRowCount", "()I"),
                LocalTee(4),
                l.new_array(arr),
                LocalSet(7),
                l.new_object(item),
                LocalTee(3),
                cast(item),
            ]);
            read!("wrapper", WD);
            c.extend([
                store(item, slot(l, class, m, ITEM, "wrapper", WD)?),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(4),
                I32GeU,
                BrIf(1),
                Block(EMPTY),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                cast(item),
                LocalGet(5),
                store(item, slot(l, class, m, ITEM, "row", "I")?),
                LocalGet(2),
                LocalGet(3),
                call!(FILTER, "include", INCLUDE),
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(7),
                cast(arr),
                LocalGet(6),
                LocalGet(5),
                ArraySet(arr),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                End,
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
                LocalGet(6),
                l.new_array(arr),
                LocalTee(8),
                cast(arr),
                I32Const(0),
                LocalGet(7),
                cast(arr),
                I32Const(0),
                LocalGet(6),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(7),
                LocalSet(9),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(8),
                cast(arr),
                LocalGet(9),
                cast(arr),
                LocalGet(10),
                LocalGet(11),
                LocalGet(12),
                LocalGet(13),
                LocalGet(16),
                Call(l.import(Import::SwingSortStep)),
                LocalSet(15),
                LocalSet(14),
                LocalSet(13),
                LocalSet(12),
                LocalSet(11),
                LocalTee(10),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                LocalGet(14),
                LocalGet(15),
                special!(DEFAULT, "compareRows", "(II)I"),
                LocalSet(16),
                Br(0),
                End,
                End,
            ]);
            put!("view", "[I", LocalGet(8));
            put!("inverse", "[I", LocalGet(9));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(SORTER, "fireRowSorterChanged", "([I)V"),
            ]);
        }
        _ => bail!("unsupported row operation {name}.{key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
