//! Menu item layout carriers, column keys and shared client properties.
use super::*;
use u::{ALIGN, HELPER as H, RESULT, SIZE};
use unjw_swing::api::painting as p;
use unjw_swing::api::{
    action::STROKE,
    component::{COMPONENT as JC, MENU_ITEM as ITEM},
    laf::MANAGER,
    menu::SUBMENU as MENU,
    menu_layout as u,
};
mod arrange;
mod measure;
const STR: &str = "java/lang/String";
const INT: &str = "java/lang/Integer";
const RECT: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
const KEY: &str = "java/awt/event/KeyEvent";
const ICON: &str = "javax/swing/Icon";
const FM: &str = "java/awt/FontMetrics";
const APPEND: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
fn lit<R: Read + Seek>(l: &mut Linker<R>, key: &str) -> W<'static> {
    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1)
}
fn static_field<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    n: &str,
    key: &str,
    d: &str,
    write: bool,
) -> Result<W<'static>> {
    let idx = l
        .field(
            class,
            m,
            &FieldRef {
                class: n.into(),
                name: key.into(),
                descriptor: d.into(),
            },
            true,
            write,
        )?
        .index;
    Ok(if write {
        GlobalSet(idx)
    } else {
        GlobalGet(idx)
    })
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let static_method = k == "<clinit>"
        || n == H
            && (matches!(
                k,
                "max"
                    | "addWidth"
                    | "addMaxWidth"
                    | "clearUsedClientProperties"
                    | "clearUsedParentClientProperties"
                    | "createMaxRect"
            ) || !d.starts_with("()")
                && matches!(
                    k,
                    "isColumnLayout" | "getMenuItemParent" | "useCheckAndArrow"
                ));
    if !static_method {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! init{($o:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$o)?;let ctor=l.construct(class,&method($o,"<init>",$d),id,id)?.context("menu layout value")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    if !static_method {
        for (key, ty) in u::fields(n) {
            let field = u::property(&key);
            if k == u::getter(&key, ty) {
                get!(&field, ty);
                c.push(End);
                return Ok(Body::new(locals, c));
            }
            if k == format!("set{key}") {
                put!(&field, ty, LocalGet(1));
                c.push(End);
                return Ok(Body::new(locals, c));
            }
        }
    }
    match (n, k) {
        (u::KEY, "<init>") => put!("key", u::STR, LocalGet(1)),
        (u::KEY, "toString") => get!("key", u::STR),
        (ALIGN | RESULT | SIZE, "<init>") => {
            if d == "()V" {
                if n == RESULT {
                    locals.push(PAYLOAD);
                    for (name, ty) in u::fields(RESULT) {
                        init!(RECT, "()V", 1);
                        put!(&u::property(&name), ty, LocalGet(1));
                    }
                }
            } else {
                for (i, (name, ty)) in u::fields(n).into_iter().enumerate() {
                    put!(&u::property(&name), ty, LocalGet(i as u32 + 1));
                }
            }
        }
        (ALIGN, "<clinit>") => {
            locals.push(PAYLOAD);
            for (key, v) in [("LEFT_ALIGNMENT", 2), ("RIGHT_ALIGNMENT", 4)] {
                init!(
                    n,
                    "(IIIII)V",
                    0,
                    I32Const(v),
                    I32Const(v),
                    I32Const(v),
                    I32Const(v),
                    I32Const(v)
                );
                c.extend([
                    LocalGet(0),
                    static_field(l, class, m, n, key, u::ALIGN_REF, true)?,
                ]);
            }
        }
        (SIZE, "toString") => {
            c.push(lit(l, ""));
            for (prefix, key) in [
                ("[w=", "width"),
                (",h=", "height"),
                (",ow=", "origWidth"),
                (",mw=", "maxWidth"),
            ] {
                c.extend([lit(l, prefix), call!(STR, "concat", APPEND)]);
                get!(key, "I");
                c.extend([
                    stat!(INT, "toString", "(I)Ljava/lang/String;"),
                    call!(STR, "concat", APPEND),
                ]);
            }
            c.extend([lit(l, "]"), call!(STR, "concat", APPEND)]);
        }
        (RESULT, "getAllRects") => {
            locals.push(PAYLOAD);
            let map = "java/util/HashMap";
            init!(map, "()V", 1);
            for i in [3, 0, 1, 2, 4, 5] {
                let key = u::property(&format!("{}Rect", u::NAMES[i]));
                c.extend([LocalGet(1), lit(l, &key)]);
                get!(&key, u::RECT);
                c.extend([
                    call!(
                        map,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    W::Drop,
                ]);
            }
            c.push(LocalGet(1));
        }
        (H, "<clinit>") => {
            locals.push(PAYLOAD);
            for (key, name) in u::KEYS.into_iter().zip(u::NAMES) {
                init!(
                    u::KEY,
                    "(Ljava/lang/String;)V",
                    0,
                    lit(l, &format!("max{name}Width"))
                );
                c.extend([
                    LocalGet(0),
                    static_field(l, class, m, n, key, u::KEY_REF, true)?,
                ]);
            }
        }
        (H, "<init>") => {
            if d != "()V" {
                c.extend((0..=11).map(LocalGet));
                c.push(call!(H, "reset", u::ROW));
            }
        }
        (H, "isColumnLayout") => {
            if d == "(ZIII)Z" {
                c.push(LocalGet(3));
                c.push(I32Eqz);
                for (i, def, ltr, rtl) in [(1, 10, 2, 4), (2, 11, 4, 2)] {
                    c.extend([
                        LocalGet(i),
                        I32Const(def),
                        I32Eq,
                        LocalGet(i),
                        I32Const(ltr),
                        I32Const(rtl),
                        LocalGet(0),
                        Select,
                        I32Eq,
                        I32Or,
                        I32And,
                    ]);
                }
            } else {
                c.push(LocalGet(0));
                for key in [
                    "getHorizontalAlignment",
                    "getHorizontalTextPosition",
                    "getVerticalTextPosition",
                ] {
                    c.extend([LocalGet(1), call!(ITEM, key, "()I")]);
                }
                c.push(stat!(H, k, "(ZIII)Z"));
            }
        }
        (H, "useCheckAndArrow") => c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
            If(BlockType::Result(I)),
            LocalGet(0),
            call!(MENU, "isTopLevelMenu", "()Z"),
            I32Eqz,
            Else,
            I32Const(1),
            End,
        ]),
        (H, "getMenuItemParent") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(ITEM, "getParent", "()Ljava/awt/Container;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
                LocalGet(0),
                stat!(H, "useCheckAndArrow", u::USE),
                I32And,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        (H, "clearUsedParentClientProperties") => c.extend([
            LocalGet(0),
            stat!(H, "getMenuItemParent", u::PARENT),
            stat!(
                H,
                "clearUsedClientProperties",
                "(Ljavax/swing/JComponent;)V"
            ),
        ]),
        (H, "clearUsedClientProperties") => {
            // Popup layout and UI removal can clear the width keys before
            // the first menu item has been measured.
            c.extend([
                Call(l.initialize(class)),
                LocalGet(0),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            let [icon, text, accelerator, check, arrow, label] = u::KEYS;
            for key in [arrow, check, accelerator, text, icon, label] {
                c.extend([
                    LocalGet(0),
                    static_field(l, class, m, H, key, u::KEY_REF, false)?,
                    RefNull(NULL_REF),
                    call!(JC, "putClientProperty", PUT),
                ]);
            }
            let helpers = l.classes.load(p::UTILS)?;
            c.extend([
                Call(l.initialize(helpers)),
                LocalGet(0),
                static_field(l, class, m, p::UTILS, p::TEXT_KEY, u::KEY_REF, false)?,
                RefNull(NULL_REF),
                call!(JC, "putClientProperty", PUT),
                End,
            ]);
        }
        (H, "max") => {
            nonnull(0, l, &mut c);
            locals.extend([I; 3]);
            let arr = l.classes.load("[I")?;
            c.extend([
                I32Const(i32::MIN),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(1),
                LocalGet(0),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(0),
                cast(arr),
                LocalGet(1),
                ArrayGet(arr),
                LocalTee(3),
                LocalGet(2),
                I32GtS,
                If(E),
                LocalGet(3),
                LocalSet(2),
                End,
                LocalGet(1),
                I32Const(1),
                I32Add,
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(2),
            ]);
        }
        (H, "createMaxRect") => {
            locals.push(PAYLOAD);
            init!(
                RECT,
                "(IIII)V",
                0,
                I32Const(0),
                I32Const(0),
                I32Const(i32::MAX),
                I32Const(i32::MAX)
            );
            c.push(LocalGet(0));
        }
        (H, "addMaxWidth") => c.extend([
            LocalGet(0),
            call!(SIZE, "getMaxWidth", "()I"),
            LocalGet(1),
            LocalGet(2),
            stat!(H, "addWidth", u::ADD),
        ]),
        (H, "addWidth") => {
            let dim = l.classes.load(DIM)?;
            c.extend([
                LocalGet(0),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(2),
                cast(dim),
            ]);
            field(dim, read_slot(l, class, m, DIM, "width", "I")?, 2, &mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Add,
                I32Add,
                store(dim, slot(l, class, m, DIM, "width", "I")?),
                End,
            ]);
        }
        (H, "getLTRColumnAlignment" | "getRTLColumnAlignment") => {
            let ty = l.classes.load(ALIGN)?;
            c.extend([
                Call(l.initialize(ty)),
                static_field(
                    l,
                    class,
                    m,
                    ALIGN,
                    if k == "getLTRColumnAlignment" {
                        "LEFT_ALIGNMENT"
                    } else {
                        "RIGHT_ALIGNMENT"
                    },
                    u::ALIGN_REF,
                    false,
                )?,
            ]);
        }
        (H, "getParentIntProperty") => {
            locals.push(PAYLOAD);
            get!("menuItemParent", "Ljavax/swing/JComponent;");
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(JC, "getClientProperty", GET),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(INT)?)),
                If(E),
                LocalGet(2),
                call!(INT, "intValue", "()I"),
                Return,
                End,
                End,
                I32Const(0),
            ]);
        }
        (H, "calcMaxValue") => {
            locals.extend([I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(H, "getParentIntProperty", u::INT_PROP),
                LocalTee(3),
                LocalGet(2),
                I32LtS,
                If(E),
            ]);
            get!("menuItemParent", "Ljavax/swing/JComponent;");
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                stat!(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                call!(JC, "putClientProperty", PUT),
                End,
                LocalGet(2),
                Return,
                End,
                LocalGet(3),
            ]);
        }
        (H, "calcMaxWidth") => c.extend([
            LocalGet(1),
            LocalGet(0),
            LocalGet(2),
            LocalGet(1),
            call!(SIZE, "getWidth", "()I"),
            call!(H, "calcMaxValue", u::MAX_VALUE),
            call!(SIZE, "setMaxWidth", "(I)V"),
        ]),
        (H, "layoutMenuItem" | "layoutIconAndTextInLabelRect" | "prepareForLayout") => {
            return arrange::bind(l, class, m, c);
        }
        (H, _) => return measure::bind(l, class, m, c),
        _ => bail!("unexpected menu layout method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
