//! Drag selection and repeated scrolling through a guest Swing Timer.
use super::*;
use unjw_swing::api::{UTILITIES, hierarchy};
const POINT: &str = "java/awt/Point";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, POPUP, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, POPUP, $k, $d)?),
            ])
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("popup scroll")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match key {
        "stopAutoScrolling" => {
            locals.push(PAYLOAD);
            put!("isAutoScrolling", "Z", I32Const(0));
            get!("autoscrollTimer", TIMER);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(timer::TIMER, "stop", "()V"),
            ]);
            put!("autoscrollTimer", TIMER, RefNull(NULL_REF));
            c.push(End);
        }
        "startAutoScrolling" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            get!("isAutoScrolling", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                call!(POPUP, "stopAutoScrolling", "()V"),
                End,
            ]);
            put!("isAutoScrolling", "Z", I32Const(1));
            put!("scrollDirection", "I", LocalGet(1));
            get!("scroller", scroll::PANE_TYPE);
            c.push(LocalSet(2));
            get!("list", jlist::LTYPE);
            c.push(LocalSet(3));
            c.extend([
                LocalGet(1),
                If(BlockType::Result(INT)),
                LocalGet(2),
                call!(scroll::PANE, "getHeight", "()I"),
                I32Const(3),
                I32Sub,
                Else,
                I32Const(1),
                End,
                LocalSet(5),
            ]);
            new!(POINT, "(II)V", 4, I32Const(1), LocalGet(5));
            c.extend([
                LocalGet(3),
                LocalGet(3),
                LocalGet(2),
                LocalGet(4),
                LocalGet(3),
                Call(l.call(
                    class,
                    &method(UTILITIES, "convertPoint", hierarchy::CONVERT),
                    false,
                )?),
                call!(jlist::WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
            ]);
            new!(spec::SCROLL, spec::SCROLL_INIT, 2, LocalGet(0), LocalGet(1));
            new!(
                timer::TIMER,
                "(ILjava/awt/event/ActionListener;)V",
                3,
                I32Const(100),
                LocalGet(2)
            );
            put!("autoscrollTimer", TIMER, LocalGet(3));
            c.extend([LocalGet(3), call!(timer::TIMER, "start", "()V")]);
        }
        "autoScrollUp" | "autoScrollDown" => {
            locals.extend([PAYLOAD, INT]);
            get!("list", jlist::LTYPE);
            c.extend([
                LocalTee(1),
                call!(jlist::WIDGET, "getSelectedIndex", "()I"),
                I32Const(if key == "autoScrollUp" { -1 } else { 1 }),
                I32Add,
                LocalTee(2),
                I32Const(0),
                I32GeS,
                LocalGet(2),
            ]);
            get!("comboBox", BOX_TYPE);
            c.extend([call!(BOX, "getItemCount", "()I"), I32LtS, I32And, If(EMPTY)]);
            for k in ["setSelectedIndex", "ensureIndexIsVisible"] {
                c.extend([LocalGet(1), LocalGet(2), call!(jlist::WIDGET, k, "(I)V")]);
            }
            c.push(End);
        }
        "updateListBoxSelectionForEvent" => {
            locals.extend([PAYLOAD, INT]);
            get!("list", jlist::LTYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                call!(jlist::WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                LocalTee(4),
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(INT)),
                I32Const(0),
                Else,
            ]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "getItemCount", "()I"),
                I32Const(1),
                I32Sub,
                End,
                LocalSet(4),
                End,
                LocalGet(3),
                call!(jlist::WIDGET, "getSelectedIndex", "()I"),
                LocalGet(4),
                I32Ne,
                If(EMPTY),
                LocalGet(3),
                LocalGet(4),
                call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                LocalGet(2),
                If(EMPTY),
                LocalGet(3),
                LocalGet(4),
                call!(jlist::WIDGET, "ensureIndexIsVisible", "(I)V"),
                End,
                End,
            ]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
