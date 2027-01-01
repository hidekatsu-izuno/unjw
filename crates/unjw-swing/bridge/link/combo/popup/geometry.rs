//! Popup measurements and conversion between source and list coordinates.
use super::*;
use unjw_swing::api::{UTILITIES, hierarchy};
const POINT: &str = "java/awt/Point";
const DIM: &str = "java/awt/Dimension";
const INS: &str = "java/awt/Insets";
const RECT: &str = "java/awt/Rectangle";
const BORDER: &str = "javax/swing/border/Border";
const CELL: &str = "javax/swing/ListCellRenderer";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    let pt = l.classes.load(POINT)?;
    let dim = l.classes.load(DIM)?;
    let ins = l.classes.load(INS)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, BORDER | CELL | jlist::MODEL_API),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, POPUP, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($class:expr,$t:expr,$i:expr,$k:expr) => {
            field($class, read_slot(l, class, m, $t, $k, "I")?, $i, &mut c)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("popup geometry")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match key {
        "convertMouseEvent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getSource", GET),
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
            ]);
            get!("list", jlist::LTYPE);
            c.extend([
                stat!(UTILITIES, "convertPoint", hierarchy::CONVERT),
                LocalSet(2),
            ]);
            let ty = l.allocate(class, MOUSE)?;
            let ctor = l
                .construct(
                    class,
                    &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                    ty,
                    ty,
                )?
                .context("converted mouse event")?;
            c.extend([
                l.new_object(ty),
                LocalTee(3),
                LocalGet(1),
                call!(MOUSE, "getSource", GET),
                LocalGet(1),
                call!(MOUSE, "getID", "()I"),
                LocalGet(1),
                call!(MOUSE, "getWhen", "()J"),
                LocalGet(1),
                call!(MOUSE, "getModifiers", "()I"),
            ]);
            read!(pt, POINT, 2, "x");
            read!(pt, POINT, 2, "y");
            for k in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                c.extend([LocalGet(1), call!(MOUSE, k, "()I")]);
            }
            c.extend([
                LocalGet(1),
                call!(MOUSE, "isPopupTrigger", "()Z"),
                I32Const(0),
                Call(ctor),
                LocalGet(3),
            ]);
        }
        "getPopupHeightForRowCount" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            get!("list", jlist::LTYPE);
            c.extend([
                LocalTee(2),
                call!(
                    jlist::WIDGET,
                    "getCellRenderer",
                    "()Ljavax/swing/ListCellRenderer;"
                ),
                LocalSet(3),
            ]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                LocalTee(4),
                call!(BOX, "getItemCount", "()I"),
                LocalGet(1),
                I32LtS,
                If(EMPTY),
                LocalGet(4),
                call!(BOX, "getItemCount", "()I"),
                LocalSet(1),
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(1),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(2),
                LocalGet(2),
                call!(jlist::WIDGET, "getModel", jlist::READ_MODEL),
                LocalGet(7),
                call!(jlist::MODEL_API, "getElementAt", AT),
                LocalGet(7),
                I32Const(0),
                I32Const(0),
                call!(CELL, "getListCellRendererComponent", jlist::RENDER),
                call!(
                    "java/awt/Component",
                    "getPreferredSize",
                    "()Ljava/awt/Dimension;"
                ),
                LocalSet(5),
                LocalGet(8),
            ]);
            read!(dim, DIM, 5, "height");
            c.extend([
                I32Add,
                LocalSet(8),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                LocalGet(8),
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                call!(BOX, "getHeight", "()I"),
                LocalSet(8),
                End,
            ]);
            for k in ["getViewportBorder", "getBorder"] {
                get!("scroller", scroll::PANE_TYPE);
                c.extend([
                    call!(scroll::PANE, k, "()Ljavax/swing/border/Border;"),
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(5),
                    RefNull(NULL_REF),
                    call!(
                        BORDER,
                        "getBorderInsets",
                        "(Ljava/awt/Component;)Ljava/awt/Insets;"
                    ),
                    LocalSet(6),
                    LocalGet(8),
                ]);
                read!(ins, INS, 6, "top");
                c.push(I32Add);
                read!(ins, INS, 6, "bottom");
                c.extend([I32Add, LocalSet(8), End]);
            }
            c.push(LocalGet(8));
        }
        "computePopupBounds" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT]);
            new!(POINT, "()V", 5);
            c.push(LocalGet(5));
            get!("comboBox", BOX_TYPE);
            c.extend([
                stat!(
                    UTILITIES,
                    "convertPointFromScreen",
                    "(Ljava/awt/Point;Ljava/awt/Component;)V"
                ),
                stat!(
                    "java/awt/Toolkit",
                    "getDefaultToolkit",
                    "()Ljava/awt/Toolkit;"
                ),
                call!(
                    "java/awt/Toolkit",
                    "getScreenSize",
                    "()Ljava/awt/Dimension;"
                ),
                LocalSet(6),
                LocalGet(0),
                call!(POPUP_MENU, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(7),
            ]);
            read!(pt, POINT, 5, "y");
            c.push(LocalSet(8));
            read!(ins, INS, 7, "top");
            read!(ins, INS, 7, "bottom");
            c.extend([I32Add, LocalSet(9)]);
            read!(dim, DIM, 6, "height");
            c.extend([
                LocalGet(9),
                I32Sub,
                LocalSet(10),
                LocalGet(2),
                LocalGet(4),
                I32Add,
                LocalGet(8),
                LocalGet(10),
                I32Add,
                I32GtS,
                If(EMPTY),
                LocalGet(4),
                I32Const(0),
                LocalGet(8),
                I32Sub,
                LocalGet(9),
                I32Sub,
                I32LeS,
                If(EMPTY),
                I32Const(0),
                LocalGet(4),
                I32Sub,
                LocalGet(9),
                I32Sub,
                LocalSet(2),
                Else,
                LocalGet(4),
                LocalGet(10),
                I32GtS,
                If(EMPTY),
                LocalGet(10),
                LocalSet(4),
                End,
                LocalGet(8),
                LocalGet(10),
                LocalGet(4),
                I32Sub,
                I32Const(2),
                I32DivS,
                I32Add,
                LocalSet(2),
                End,
                End,
            ]);
            new!(
                RECT,
                "(IIII)V",
                7,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4)
            );
            c.push(LocalGet(7));
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
