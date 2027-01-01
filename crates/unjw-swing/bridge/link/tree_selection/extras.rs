//! Protected selection hooks, detached copies and compatibility events.
use super::*;
use unjw_swing::api::tree_selection::extras::*;
const OBJ: &str = "java/lang/Object";
const VECTOR: &str = "java/util/Vector";
const SET: &str = "java/util/HashSet";
const STR: &str = "java/lang/String";
const TEXT: &str = "()Ljava/lang/String;";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let paths = l.classes.load(PATHS_TYPE)?;
    let ints = l.classes.load("[I")?;
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, CHOICE, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($id:expr,$key:expr,$ty:expr,$arg:expr) => {
            c.extend([
                LocalGet($id),
                cast(class),
                $arg,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MAPPER)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! alloc{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree selection helper")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
}}}
    match k {
        "<init>" => {
            put!(0, "path", PATH_TYPE, LocalGet(1));
            put!(0, "isNew", "Z", LocalGet(2));
        }
        "clone" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(OBJ, k, "()Ljava/lang/Object;"), false)?
                        .0,
                ),
                LocalSet(1),
                LocalGet(0),
                call!(CHOICE, "getSelectionPaths", GET_PATHS),
                LocalSet(2),
            ]);
            put!(1, "selection", PATHS_TYPE, LocalGet(2));
            get!("listSelectionModel", LIST_MODEL);
            c.extend([call!(SELECTION, k, "()Ljava/lang/Object;"), LocalSet(2)]);
            put!(1, "listSelectionModel", LIST_MODEL, LocalGet(2));
            for (ty, key, desc) in [
                (PATH_SET, "uniquePaths", PATH_SET_DESC),
                (PATH_SET, "lastPaths", PATH_SET_DESC),
                (REGISTRY, "listenerList", REG_DESC),
            ] {
                alloc!(ty, "()V", 2);
                put!(1, key, desc, LocalGet(2));
            }
            alloc!(SUPPORT_EDT, "(Ljava/lang/Object;)V", 2, LocalGet(1));
            put!(1, "changeSupport", PROP_DESC, LocalGet(2));
            c.push(LocalGet(1));
        }
        "toString" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            macro_rules! concat {
                () => {
                    call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
                };
            }
            macro_rules! decimal {
                () => {
                    Call(l.call(
                        class,
                        &method(STR, "valueOf", "(I)Ljava/lang/String;"),
                        false,
                    )?)
                };
            }
            get!("selection", PATHS_TYPE);
            c.push(LocalSet(1));
            get!("rowMapper", MAP_DESC);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(MAPPER, "getRowsForPaths", MAP_ROWS),
                LocalSet(3),
                End,
                LocalGet(0),
                call!(CHOICE, "getSelectionCount", "()I"),
                LocalSet(5),
                LocalGet(0),
                call!(OBJ, "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", TEXT),
                lit!(" "),
                concat!(),
                LocalGet(0),
                call!(OBJ, "hashCode", "()I"),
                decimal!(),
                concat!(),
                lit!(" [ "),
                concat!(),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(2),
                LocalGet(1),
                cast(paths),
                LocalGet(4),
                ArrayGet(paths),
                call!(OBJ, "toString", TEXT),
                concat!(),
                LocalSet(2),
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                lit!("@"),
                concat!(),
                LocalGet(3),
                cast(ints),
                LocalGet(4),
                ArrayGet(ints),
                decimal!(),
                concat!(),
                LocalSet(2),
                End,
                LocalGet(2),
                lit!(" "),
                concat!(),
                LocalSet(2),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(2),
                lit!("]"),
                concat!(),
            ]);
        }
        "notifyPathChange" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            let flags = l.classes.load("[Z")?;
            let placeholder = l.classes.load(PLACE)?;
            c.extend([
                LocalGet(1),
                call!(VECTOR, "size", "()I"),
                LocalTee(6),
                l.new_array(paths),
                LocalSet(3),
                LocalGet(6),
                l.new_array(flags),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(7),
                LocalGet(6),
                I32GeS,
                BrIf(1),
                LocalGet(1),
                LocalGet(7),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                LocalTee(5),
                RefIsNull,
                If(E),
            ]);
            throw(Builtin::NullPointerException, l, &mut c);
            c.extend([
                End,
                LocalGet(5),
                RefTestNonNull(HeapType::Concrete(placeholder)),
                I32Eqz,
                If(E),
            ]);
            throw(Builtin::ClassCastException, l, &mut c);
            c.push(End);
            for (arr, slot_id, key, ty) in [(paths, 3, "path", PATH_TYPE), (flags, 4, "isNew", "Z")]
            {
                c.extend([LocalGet(slot_id), cast(arr), LocalGet(7)]);
                field(
                    placeholder,
                    read_slot(l, class, m, PLACE, key, ty)?,
                    5,
                    &mut c,
                );
                c.push(ArraySet(arr));
            }
            c.extend([
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
            ]);
            get!("leadPath", PATH_TYPE);
            c.push(LocalSet(1));
            alloc!(
                TREE_CHOICE,
                CHOICE_INIT,
                5,
                LocalGet(0),
                LocalGet(3),
                LocalGet(4),
                LocalGet(2),
                LocalGet(1)
            );
            c.extend([
                LocalGet(0),
                LocalGet(5),
                call!(CHOICE, "fireValueChanged", FIRE),
            ]);
        }
        "arePathsContiguous" | "canPathsBeAdded" | "canPathsBeRemoved" => {
            const BITS: &str = "java/util/BitSet";
            let add = k == "canPathsBeAdded";
            let remove = k == "canPathsBeRemoved";
            locals.extend([PAYLOAD; 7]);
            locals.extend([I; 3]);
            get!("rowMapper", MAP_DESC);
            c.extend([LocalTee(2), RefIsNull, If(E), I32Const(1), Return, End]);
            if add || remove {
                get!("selectionMode", "I");
                c.extend([I32Const(4), I32Eq]);
                get!("selection", PATHS_TYPE);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Or,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            if add {
                c.extend([LocalGet(1), RefIsNull, If(E), I32Const(1), Return, End]);
            }
            nonnull(1, l, &mut c);
            if !remove {
                c.extend([
                    LocalGet(1),
                    cast(paths),
                    ArrayLen,
                    I32Const(if add { 1 } else { 2 }),
                    I32LtS,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            alloc!(BITS, "()V", 4);
            if add {
                get!("listSelectionModel", LIST_MODEL);
                c.extend([
                    LocalTee(3),
                    call!(SELECTION, "getMinSelectionIndex", "()I"),
                    LocalSet(9),
                    LocalGet(3),
                    call!(SELECTION, "getMaxSelectionIndex", "()I"),
                    LocalSet(10),
                    Block(E),
                    Loop(E),
                    LocalGet(9),
                    I32Const(0),
                    I32LtS,
                    BrIf(1),
                    LocalGet(9),
                    LocalGet(10),
                    I32GtS,
                    BrIf(1),
                    LocalGet(3),
                    LocalGet(9),
                    call!(SELECTION, "isSelectedIndex", "(I)Z"),
                    If(E),
                    LocalGet(4),
                    LocalGet(9),
                    call!(BITS, "set", "(I)V"),
                    End,
                    LocalGet(9),
                    I32Const(1),
                    I32Add,
                    LocalSet(9),
                    Br(0),
                    End,
                    End,
                ]);
            }
            if remove {
                alloc!(SET, "()V", 5);
                c.extend([
                    LocalGet(1),
                    cast(paths),
                    ArrayLen,
                    LocalSet(9),
                    Block(E),
                    Loop(E),
                    LocalGet(9),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(5),
                    LocalGet(1),
                    cast(paths),
                    LocalGet(9),
                    I32Const(1),
                    I32Sub,
                    LocalTee(9),
                    ArrayGet(paths),
                    call!(SET, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                    Br(0),
                    End,
                    End,
                    LocalGet(3),
                    LocalSet(1),
                ]);
            }
            c.extend([
                I32Const(1),
                l.new_array(paths),
                LocalSet(6),
                LocalGet(1),
                cast(paths),
                ArrayLen,
                LocalSet(10),
                I32Const(0),
                LocalSet(9),
                Block(E),
                Loop(E),
                LocalGet(9),
                LocalGet(10),
                I32GeS,
                BrIf(1),
                Block(E),
                LocalGet(1),
                cast(paths),
            ]);
            if add || remove {
                c.extend([LocalGet(10), I32Const(1), I32Sub, LocalGet(9), I32Sub]);
            } else {
                c.push(LocalGet(9));
            }
            c.extend([ArrayGet(paths), LocalTee(7), RefIsNull, BrIf(0)]);
            if remove {
                c.extend([
                    LocalGet(5),
                    LocalGet(7),
                    call!(SET, "contains", "(Ljava/lang/Object;)Z"),
                    BrIf(0),
                ]);
            }
            c.extend([
                LocalGet(6),
                cast(paths),
                I32Const(0),
                LocalGet(7),
                ArraySet(paths),
                LocalGet(2),
                LocalGet(6),
                call!(MAPPER, "getRowsForPaths", MAP_ROWS),
                LocalTee(8),
                RefIsNull,
            ]);
            if remove {
                c.push(BrIf(0));
            } else {
                c.extend([If(E), I32Const(0), Return, End]);
            }
            c.extend([LocalGet(8), cast(ints), ArrayLen, I32Eqz, If(E)]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.extend([
                End,
                LocalGet(8),
                cast(ints),
                I32Const(0),
                ArrayGet(ints),
                LocalTee(11),
                I32Const(-1),
                I32Eq,
            ]);
            if remove {
                c.push(BrIf(0));
            } else {
                c.extend([If(E), I32Const(0), Return, End]);
            }
            c.extend([
                LocalGet(4),
                LocalGet(11),
                call!(BITS, "set", "(I)V"),
                End,
                LocalGet(9),
                I32Const(1),
                I32Add,
                LocalSet(9),
                Br(0),
                End,
                End,
                LocalGet(4),
                call!(BITS, "cardinality", "()I"),
                LocalTee(9),
                I32Eqz,
                If(E),
                I32Const(1),
                Return,
                End,
                LocalGet(4),
                I32Const(0),
                call!(BITS, "nextSetBit", "(I)I"),
                LocalGet(9),
                I32Add,
                LocalGet(4),
                call!(BITS, "length", "()I"),
                I32Eq,
            ]);
        }
        _ => bail!("unknown selection hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
