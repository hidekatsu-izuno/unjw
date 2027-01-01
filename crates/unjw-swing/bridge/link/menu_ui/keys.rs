//! Install accelerator, mnemonic and focus actions below application maps.
use super::*;
use unjw_swing::api::{
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
    timer::TIMER,
};
const KEY: &str = "(IIZ)Ljavax/swing/KeyStroke;";
const PUT: &str = "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V";
const COMPONENT_MAP: &str = "javax/swing/plaf/ComponentInputMapUIResource";

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let bar = n == ui::BAR;
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! component {
        () => {
            if bar {
                get!("menuBar", ui::BAR_TYPE)
            } else {
                get!("menuItem", ui::ITEM)
            }
        };
    }
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
   let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("menu action")?;
   c.extend([l.new_object(id),LocalTee($i),$($v,)* Call(ctor)]);
 }}}
    macro_rules! put_action {
        ($name:expr,$index:expr) => {{
            new!(
                ui::ACTION,
                3,
                ui::ACTION_INIT,
                lit!($name),
                I32Const($index),
                RefNull(NULL_REF)
            );
            c.extend([
                LocalGet(2),
                lit!($name),
                LocalGet(3),
                call!(
                    ACTION_MAP,
                    "put",
                    "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                ),
            ]);
        }};
    }
    match k {
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            component!();
            c.push(LocalSet(1));
            new!("javax/swing/plaf/ActionMapUIResource", 2, "()V");
            if bar {
                put_action!("takeFocus", 1);
                new!(COMPONENT_MAP, 3, button::UI_ARG, LocalGet(1));
                c.extend([
                    LocalGet(3),
                    I32Const(121),
                    I32Const(0),
                    I32Const(0),
                    stat!(STROKE, "getKeyStroke", KEY),
                    lit!("takeFocus"),
                    call!(INPUT, "put", PUT),
                    LocalGet(1),
                    I32Const(2),
                    LocalGet(3),
                    utility!(2),
                ]);
            } else {
                put_action!("doClick", 0);
                if n == ui::MENU {
                    put_action!("selectMenu", 2);
                }
                c.extend([LocalGet(0), call!(BASE, "updateAcceleratorBinding", "()V")]);
            }
            c.extend([LocalGet(1), LocalGet(2), utility!(3)]);
        }
        "uninstallKeyboardActions" => {
            component!();
            c.extend([RefNull(NULL_REF), utility!(3)]);
            component!();
            c.extend([I32Const(2), RefNull(NULL_REF), utility!(2)]);
        }
        "updateAcceleratorBinding" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            component!();
            c.extend([
                LocalTee(1),
                call!(ITEM, "getAccelerator", "()Ljavax/swing/KeyStroke;"),
                LocalSet(3),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                If(E),
                LocalGet(1),
                call!(B, "getMnemonic", "()I"),
                LocalSet(4),
                End,
                LocalGet(1),
                I32Const(2),
                utility!(0),
                LocalTee(2),
                RefIsNull,
                If(E),
                LocalGet(3),
                RefIsNull,
                LocalGet(4),
                I32Eqz,
                I32And,
                If(E),
                Return,
                End,
            ]);
            new!(COMPONENT_MAP, 2, button::UI_ARG, LocalGet(1));
            c.extend([
                LocalGet(1),
                I32Const(2),
                LocalGet(2),
                utility!(2),
                Else,
                LocalGet(2),
                call!(INPUT, "clear", "()V"),
                End,
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(3),
                lit!("doClick"),
                call!(INPUT, "put", PUT),
                LocalGet(3),
                call!(STROKE, "getModifiers", "()I"),
                LocalTee(5),
                I32Const(512 | 8192),
                I32And,
                If(E),
            ]);
            // Either Alt key may report the AltGraph modifier. Bind both
            // normalized strokes while retaining any other modifiers.
            for mask in [512, 512 | 8192] {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    call!(STROKE, "getKeyCode", "()I"),
                    LocalGet(5),
                    I32Const(!(8192 | 32)),
                    I32And,
                    I32Const(mask),
                    I32Or,
                    LocalGet(3),
                    call!(STROKE, "isOnKeyRelease", "()Z"),
                    stat!(STROKE, "getKeyStroke", KEY),
                    lit!("doClick"),
                    call!(INPUT, "put", PUT),
                ]);
            }
            c.extend([End, End, LocalGet(4), If(E)]);
            for mask in [8, 40] {
                c.extend([
                    LocalGet(2),
                    LocalGet(4),
                    I32Const(mask),
                    I32Const(0),
                    stat!(STROKE, "getKeyStroke", KEY),
                    lit!("selectMenu"),
                    call!(INPUT, "put", PUT),
                ]);
            }
            c.push(End);
        }
        "setupPostTimer" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            new!(
                ui::ACTION,
                2,
                ui::ACTION_INIT,
                lit!("selectMenu"),
                I32Const(3),
                LocalGet(1)
            );
            new!(
                TIMER,
                3,
                "(ILjava/awt/event/ActionListener;)V",
                LocalGet(1),
                call!(MENU, "getDelay", "()I"),
                LocalGet(2)
            );
            c.extend([
                LocalGet(3),
                I32Const(0),
                call!(TIMER, "setRepeats", "(Z)V"),
                LocalGet(3),
                call!(TIMER, "start", "()V"),
            ]);
        }
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(ACTION, k, "(Ljava/lang/String;)V"),
                    base,
                    class,
                )?
                .context("menu action superclass")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            for (i, name, d) in [(2, "command", "I"), (3, "menu", ui::MENU_TYPE)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, n, name, d)?),
                ]);
            }
        }
        "actionPerformed" => {
            // 2 command, 3 source, 4 menu, 5 menu bar, 6 popup, 7 path, 8 children, 9 count.
            locals.extend([I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I]);
            let arr = l.classes.load(MENU_PATH)?;
            get!("command", "I");
            c.extend([
                LocalSet(2),
                LocalGet(1),
                call!(
                    "java/awt/event/ActionEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                LocalSet(3),
                LocalGet(2),
                I32Eqz,
                If(E),
            ]);
            global(l, class, &mut c)?;
            c.extend([
                call!(MENUS, "clearSelectedPath", "()V"),
                LocalGet(3),
                call!(B, "doClick", "()V"),
                Return,
                End,
                LocalGet(2),
                I32Const(3),
                I32Eq,
                If(E),
            ]);
            get!("menu", ui::MENU_TYPE);
            c.push(LocalSet(4));
            global(l, class, &mut c)?;
            c.extend([
                call!(MENUS, "getSelectedPath", GET_MENU),
                LocalTee(7),
                cast(arr),
                ArrayLen,
                LocalTee(9),
                If(E),
                LocalGet(7),
                cast(arr),
                LocalGet(9),
                I32Const(1),
                I32Sub,
                ArrayGet(arr),
                LocalGet(4),
                RefEq,
                If(E),
                LocalGet(4),
                call!(MENU, "getPopupMenu", GET_POPUP),
                LocalSet(6),
            ]);
            super::events::append(l, class, &mut c, 7, 9, 6, 8)?;
            c.extend([
                End,
                End,
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Eq,
                If(E),
                LocalGet(3),
                LocalTee(5),
                I32Const(0),
                call!(BAR, "getMenu", GET_ITEM),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                Else,
                LocalGet(3),
                LocalTee(4),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BAR)?)),
                I32Eqz,
                If(E),
                Return,
                End,
                End,
                LocalGet(4),
                call!(MENU, "getPopupMenu", GET_POPUP),
                LocalTee(6),
                call!(POPUP, "getSubElements", GET_MENU),
                LocalTee(8),
                cast(arr),
                ArrayLen,
                I32Const(0),
                I32GtU,
                LocalGet(2),
                I32Const(2),
                I32Eq,
                I32And,
                LocalTee(9),
                I32Const(3),
                I32Add,
                l.new_array(arr),
                LocalSet(7),
            ]);
            for (i, v) in [(0, 5), (1, 4), (2, 6)] {
                c.extend([
                    LocalGet(7),
                    cast(arr),
                    I32Const(i),
                    LocalGet(v),
                    ArraySet(arr),
                ]);
            }
            c.extend([
                LocalGet(9),
                If(E),
                LocalGet(7),
                cast(arr),
                I32Const(3),
                LocalGet(8),
                cast(arr),
                I32Const(0),
                ArrayGet(arr),
                ArraySet(arr),
                End,
            ]);
            global(l, class, &mut c)?;
            c.extend([LocalGet(7), call!(MENUS, "setSelectedPath", SET_MENU)]);
        }
        _ => bail!("unknown menu keyboard method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
