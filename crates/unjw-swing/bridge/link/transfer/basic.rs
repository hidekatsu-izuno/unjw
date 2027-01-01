//! The shared UI handlers copy selected table cells and list items. BasicTransferable
//! exposes fresh flavor arrays and creates a new reader for each request.
use super::*;
mod drag;
use unjw_swing::{
    api::{
        jlist::WIDGET,
        transfer::{DATA, basic::*},
        views::TABLE,
    },
    transfer::basic::FLAVORS as FORMATS,
};
const LIST: &str = "[Ljava/awt/datatransfer/DataFlavor;";
const FLAVOR: &str = "java/awt/datatransfer/DataFlavor";
const STR: &str = "java/lang/String";
const TEXT: &str = "()Ljava/lang/String;";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    if unjw_swing::api::transfer::basic::drag::binding(owner) {
        return drag::bind(l, class, m);
    }
    let key = m.name.as_str();
    if !matches!(key, "install" | "formats" | "flavorId") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! global {
        ($name:expr,$ty:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: owner.into(),
                    name: $name.into(),
                    descriptor: $ty.into(),
                },
                true,
                false,
            )?
            .index
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("basic transfer dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! getter {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(BASIC, $k, $d)])
        };
    }
    macro_rules! contains {
        ($list:expr,$idx:expr,$arr:expr,$found:expr) => {
            c.extend([
                LocalSet($list),
                Block(E),
                LocalGet($list),
                RefIsNull,
                BrIf(0),
                Loop(E),
                LocalGet($idx),
                LocalGet($list),
                cast($arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet($list),
                cast($arr),
                LocalGet($idx),
                ArrayGet($arr),
                LocalGet(if key == "flavorId" { 0 } else { 1 }),
                call!(FLAVOR, "equals", "(Ljava/awt/datatransfer/DataFlavor;)Z"),
                If(E),
                $found,
                Return,
                End,
                LocalGet($idx),
                I32Const(1),
                I32Add,
                LocalSet($idx),
                Br(0),
                End,
                End,
            ])
        };
    }
    match (owner, key) {
        (TABLE_HANDLER | LIST_HANDLER, "<init>") => {}
        (TABLE_HANDLER | LIST_HANDLER, "install") => {
            let shared = global!("shared", HANDLER_TYPE);
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getTransferHandler", GET),
                LocalTee(2),
            ]);
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            l.type_test(resource, &mut c);
            c.extend([
                LocalGet(2),
                RefIsNull,
                LocalGet(1),
                I32And,
                I32Or,
                If(E),
                LocalGet(1),
                If(E),
                GlobalGet(shared),
                RefIsNull,
                If(E),
            ]);
            init!(owner, "()V", 2);
            c.extend([
                LocalGet(2),
                GlobalSet(shared),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(shared),
                Else,
                RefNull(NULL_REF),
                End,
                call!(
                    COMPONENT,
                    "setTransferHandler",
                    "(Ljavax/swing/TransferHandler;)V"
                ),
                End,
            ]);
        }
        (TABLE_HANDLER | LIST_HANDLER, "getSourceActions") => {
            c.push(I32Const(unjw_swing::transfer::COPY))
        }
        (LIST_HANDLER, "createTransferable") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(WIDGET)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(WIDGET, "getSelectedValues", "()[Ljava/lang/Object;"),
                I32Const(0),
                l.new_array(chars),
                RefFunc(vf!("java/lang/Object", "toString", TEXT)),
                RefFunc(vf!(STR, "toCharArray", "()[C")),
                Call(l.import(Import::SwingListTransfer)),
                LocalSet(3),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            init!(
                BASIC,
                TEXT_INIT,
                4,
                LocalGet(2),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
                LocalGet(3),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;")
            );
            c.push(LocalGet(4));
        }
        (TABLE_HANDLER, "createTransferable") => {
            locals.extend([PAYLOAD, PAYLOAD, INT, INT, PAYLOAD]);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(TABLE)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(TABLE, "getRowSelectionAllowed", "()Z"),
                LocalSet(4),
                LocalGet(1),
                call!(TABLE, "getColumnSelectionAllowed", "()Z"),
                LocalSet(5),
                LocalGet(4),
                LocalGet(5),
                I32Or,
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            for (i, axis) in [(2, "Row"), (3, "Column")] {
                c.extend([
                    LocalGet(i + 2),
                    If(E),
                    LocalGet(1),
                    call!(TABLE, &format!("getSelected{axis}s"), "()[I"),
                    LocalSet(i),
                    I32Const(-1),
                    LocalSet(i + 2),
                    Else,
                    LocalGet(1),
                    call!(TABLE, &format!("get{axis}Count"), "()I"),
                    LocalSet(i + 2),
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                I32Const(0),
                l.new_array(chars),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                RefFunc(vf!(TABLE, "getValueAt", "(II)Ljava/lang/Object;")),
                RefFunc(vf!("java/lang/Object", "toString", TEXT)),
                RefFunc(vf!(STR, "toCharArray", "()[C")),
                Call(l.import(Import::SwingTableTransfer)),
                LocalSet(3),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            init!(
                BASIC,
                TEXT_INIT,
                6,
                LocalGet(2),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
                LocalGet(3),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;")
            );
            c.push(LocalGet(6));
        }
        (BASIC, "<init>") => {
            for (i, k) in [(1, "plainData"), (2, "htmlData")] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, BASIC, k, STRING)?),
                ]);
            }
        }
        (BASIC, "getPlainData" | "getHTMLData" | "isPlainSupported" | "isHTMLSupported") => {
            let name = if key.contains("HTML") {
                "htmlData"
            } else {
                "plainData"
            };
            field(
                class,
                read_slot(l, class, m, BASIC, name, STRING)?,
                0,
                &mut c,
            );
            if key.starts_with("is") {
                c.extend([RefIsNull, I32Eqz]);
            }
        }
        (BASIC, "getRicherFlavors" | "getRicherData") => c.push(RefNull(NULL_REF)),
        (BASIC, "formats") => {
            let cache = global!("flavors", LIST);
            let arr = l.classes.load(LIST)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                GlobalGet(cache),
                RefIsNull,
                If(E),
                I32Const(FORMATS.len() as i32),
                l.new_array(arr),
                LocalSet(0),
            ]);
            for (i, mime) in FORMATS.into_iter().enumerate() {
                init!(FLAVOR, "(Ljava/lang/String;)V", 1, lit!(mime));
                c.extend([
                    LocalGet(0),
                    cast(arr),
                    I32Const(i as i32),
                    LocalGet(1),
                    ArraySet(arr),
                ]);
            }
            c.extend([LocalGet(0), GlobalSet(cache), End, GlobalGet(cache)]);
        }
        (BASIC, "getTransferDataFlavors") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT]);
            let arr = l.classes.load(LIST)?;
            let copy = || W::ArrayCopy {
                array_type_index_dst: arr,
                array_type_index_src: arr,
            };
            getter!("getRicherFlavors", FLAVORS);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                LocalSet(4),
                End,
            ]);
            getter!("isHTMLSupported", "()Z");
            c.extend([I32Const(3), I32Mul, LocalSet(5)]);
            getter!("isPlainSupported", "()Z");
            c.extend([
                I32Const(5),
                I32Mul,
                LocalSet(6),
                LocalGet(4),
                LocalGet(5),
                I32Add,
                LocalGet(6),
                I32Add,
                l.new_array(arr),
                LocalSet(2),
                stat!(BASIC, "formats", FLAVORS),
                LocalSet(3),
                LocalGet(4),
                If(E),
                LocalGet(2),
                cast(arr),
                I32Const(0),
                LocalGet(1),
                cast(arr),
                I32Const(0),
                LocalGet(4),
                copy(),
                End,
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                LocalGet(3),
                cast(arr),
                I32Const(0),
                LocalGet(5),
                copy(),
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                LocalGet(5),
                I32Add,
                LocalGet(3),
                cast(arr),
                I32Const(3),
                LocalGet(6),
                copy(),
                LocalGet(2),
            ]);
        }
        (BASIC, "isRicherFlavor" | "isDataFlavorSupported") => {
            locals.extend([PAYLOAD, INT]);
            let arr = l.classes.load(LIST)?;
            getter!(
                if key == "isRicherFlavor" {
                    "getRicherFlavors"
                } else {
                    "getTransferDataFlavors"
                },
                FLAVORS
            );
            contains!(2, 3, arr, I32Const(1));
            c.push(I32Const(0));
        }
        (BASIC, "flavorId") => {
            locals.extend([PAYLOAD, INT]);
            let arr = l.classes.load(LIST)?;
            c.push(stat!(BASIC, "formats", FLAVORS));
            contains!(1, 2, arr, LocalGet(2));
            c.push(I32Const(-1));
        }
        (BASIC, "isHTMLFlavor" | "isPlainFlavor" | "isStringFlavor") => {
            let (base, n) = match key {
                "isHTMLFlavor" => (0, 3),
                "isPlainFlavor" => (3, 3),
                _ => (6, 2),
            };
            c.extend([
                LocalGet(1),
                stat!(BASIC, "flavorId", FLAVOR_ID),
                I32Const(base),
                I32Sub,
                I32Const(n),
                I32LtU,
            ]);
        }
        (BASIC, "getTransferData") => {
            locals.extend([INT, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "isRicherFlavor", TEST),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "getRicherData", DATA),
                Return,
                End,
                LocalGet(1),
                stat!(BASIC, "flavorId", FLAVOR_ID),
                LocalTee(2),
                I32Const(0),
                I32LtS,
                If(E),
            ]);
            init!(
                "java/awt/datatransfer/UnsupportedFlavorException",
                "(Ljava/awt/datatransfer/DataFlavor;)V",
                4,
                LocalGet(1)
            );
            c.extend([
                LocalGet(4),
                Throw(exceptions::TAG),
                End,
                LocalGet(2),
                I32Const(3),
                I32LtU,
                If(BlockType::Result(PAYLOAD)),
            ]);
            getter!("getHTMLData", TEXT);
            c.push(Else);
            getter!("getPlainData", TEXT);
            c.extend([
                End,
                LocalTee(3),
                RefIsNull,
                If(E),
                lit!(""),
                LocalSet(3),
                End,
            ]);
            for (html, plain) in [(1, 4), (2, 5)] {
                c.extend([
                    LocalGet(2),
                    I32Const(html),
                    I32Eq,
                    LocalGet(2),
                    I32Const(plain),
                    I32Eq,
                    I32Or,
                    If(E),
                ]);
                if html == 1 {
                    init!(
                        "java/io/StringReader",
                        "(Ljava/lang/String;)V",
                        4,
                        LocalGet(3)
                    );
                } else {
                    init!(
                        "java/io/ByteArrayInputStream",
                        "([B)V",
                        4,
                        LocalGet(3),
                        lit!("UTF-16"),
                        call!(STR, "getBytes", "(Ljava/lang/String;)[B")
                    );
                }
                c.extend([LocalGet(4), Return, End]);
            }
            c.push(LocalGet(3));
        }
        _ => bail!("unexpected basic transfer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
