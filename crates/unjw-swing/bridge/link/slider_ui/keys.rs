//! Input maps are installed below application mappings. Component direction
//! affects left/right keys independently of the slider's inverted setting.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION as BASE, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const ACTIONS: [(&str, i32, i32); 6] = [
    ("positiveUnitIncrement", 1, 0),
    ("negativeUnitIncrement", -1, 0),
    ("positiveBlockIncrement", 1, 1),
    ("negativeBlockIncrement", -1, 1),
    ("minScroll", -2, 0),
    ("maxScroll", 2, 0),
];
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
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
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! new{($o:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$o)?;let ctor=l.construct(class,&method($o,"<init>",$d),id,id)?.context("slider keyboard")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    if m.name == "uninstallKeyboardActions" {
        c.extend([
            LocalGet(1),
            RefNull(NULL_REF),
            utility!(3),
            LocalGet(1),
            I32Const(0),
            RefNull(NULL_REF),
            utility!(2),
        ]);
    } else {
        locals.extend([PAYLOAD; 3]);
        c.extend([
            lit(l, "Slider.focusInputMap"),
            stat!(MANAGER, "get", GET),
            LocalTee(2),
            RefIsNull,
            If(E),
        ]);
        new!("javax/swing/plaf/InputMapUIResource", 2, "()V");
        macro_rules! binding {
            ($i:expr,$key:expr,$op:expr) => {
                c.extend([
                    LocalGet($i),
                    I32Const($key),
                    I32Const(0),
                    I32Const(0),
                    stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                    lit(l, ACTIONS[$op].0),
                    call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                ])
            };
        }
        for (key, idx) in [
            (39, 0),
            (227, 0),
            (40, 1),
            (225, 1),
            (34, 3),
            (37, 1),
            (226, 1),
            (38, 0),
            (224, 0),
            (33, 2),
            (36, 4),
            (35, 5),
        ] {
            binding!(2, key, idx);
        }
        c.extend([
            End,
            LocalGet(1),
            call!(AWT, "getComponentOrientation", GET_ORIENT),
            call!(ORIENT, "isLeftToRight", "()Z"),
            I32Eqz,
            If(E),
            lit(l, "Slider.focusInputMap.RightToLeft"),
            stat!(MANAGER, "get", GET),
            LocalTee(3),
            RefIsNull,
            If(E),
        ]);
        new!("javax/swing/plaf/InputMapUIResource", 3, "()V");
        for (key, idx) in [(39, 1), (227, 1), (37, 0), (226, 0)] {
            binding!(3, key, idx);
        }
        c.extend([
            End,
            LocalGet(3),
            LocalGet(2),
            call!(INPUT, "setParent", "(Ljavax/swing/InputMap;)V"),
            LocalGet(3),
            LocalSet(2),
            End,
            LocalGet(1),
            I32Const(0),
            LocalGet(2),
            utility!(2),
        ]);
        new!("javax/swing/plaf/ActionMapUIResource", 3, "()V");
        for (name, dir, block) in ACTIONS {
            new!(
                u::ACTION,
                4,
                u::ACTION_INIT,
                LocalGet(0),
                LocalGet(1),
                I32Const(dir),
                I32Const(block)
            );
            c.extend([
                LocalGet(4),
                lit(l, "Name"),
                lit(l, name),
                call!(BASE, "putValue", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                LocalGet(3),
                lit(l, name),
                LocalGet(4),
                call!(
                    ACTION_MAP,
                    "put",
                    "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                ),
            ]);
        }
        c.extend([LocalGet(1), LocalGet(3), utility!(3)]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
