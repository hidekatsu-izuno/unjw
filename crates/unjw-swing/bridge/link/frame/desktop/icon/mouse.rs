//! The drag anchor is retained in screen coordinates, even when the desktop
//! manager moves the icon as each event arrives.
use super::*;
const UTIL: &str = "javax/swing/SwingUtilities";
const EVENT: &str = "java/util/EventObject";
const POINT: &str = "java/awt/Point";
const BOUNDS_CLASS: &str = "java/awt/Rectangle";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MGR)?.0)
        };
    }
    macro_rules! stat {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(UTIL, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, s::MOUSE, $key, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {($key:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,s::MOUSE,$key,$d)?)])};}
    let rect = l.classes.load(BOUNDS_CLASS)?;
    match k {
        "<init>" => {
            put!("this$0", s::OWNER, LocalGet(1));
            let parent = "javax/swing/event/MouseInputAdapter";
            let id = l.classes.load(parent)?;
            if let Some(ctor) = l.construct(class, &method(parent, k, "()V"), id, class)? {
                c.extend([LocalGet(0), Call(ctor)]);
            }
        }
        "mouseMoved" => {}
        "moveAndRepaint" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), call!(COMP, "getBounds", BOUNDS), LocalSet(6)]);
            c.extend((1..=5).map(LocalGet));
            c.push(call!(COMP, "setBounds", "(IIII)V"));
            c.extend((2..=6).map(LocalGet));
            c.extend([
                stat!(
                    "computeUnion",
                    "(IIIILjava/awt/Rectangle;)Ljava/awt/Rectangle;"
                ),
                Drop,
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
            ]);
            for key in ["x", "y", "width", "height"] {
                field(
                    rect,
                    read_slot(l, class, m, BOUNDS_CLASS, key, "I")?,
                    6,
                    &mut c,
                );
            }
            c.push(call!(COMP, "repaint", "(IIII)V"));
        }
        _ => {
            // 2 UI, 3 icon, 4 frame, 5 manager, 6 parent, 7 point, 8 insets, 9 start, 10 x, 11 y, 12 limit
            locals.extend([PAYLOAD; 8]);
            locals.extend([I; 3]);
            get!("this$0", s::OWNER);
            c.push(LocalSet(2));
            let ui = l.classes.load(s::BASIC)?;
            for (key, d, i) in [("desktopIcon", ICON_TYPE, 3), ("frame", TYPE, 4)] {
                field(ui, read_slot(l, class, m, s::BASIC, key, d)?, 2, &mut c);
                c.push(LocalSet(i));
            }
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(ICON, "getDesktopPane", GET_PANE),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                call!(PANE, "getDesktopManager", GET_MANAGER),
                LocalSet(5),
                End,
            ]);
            if k != "mouseReleased" {
                c.extend([
                    LocalGet(3),
                    call!(COMP, "getParent", PARENT),
                    LocalSet(6),
                    LocalGet(1),
                    call!(EVENT, "getSource", "()Ljava/lang/Object;"),
                    LocalGet(1),
                    call!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getY", "()I"),
                    RefNull(NULL_REF),
                    stat!(
                        "convertPoint",
                        "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;"
                    ),
                    LocalSet(7),
                ]);
            }
            let point = l.classes.load(POINT)?;
            if k == "mouseDragged" {
                get!("startingBounds", s::RECT);
                c.extend([
                    LocalTee(9),
                    RefIsNull,
                    LocalGet(6),
                    RefIsNull,
                    I32Or,
                    If(E),
                    Return,
                    End,
                    LocalGet(3),
                    call!(ICON, "getInsets", GET_INS),
                    LocalSet(8),
                ]);
                let ins = l.classes.load(INS)?;
                for (axis, abs, rel, min, max, size, i) in [
                    ("x", "_x", "__x", "left", "right", "getWidth", 10),
                    ("y", "_y", "__y", "top", "bottom", "getHeight", 11),
                ] {
                    field(
                        rect,
                        read_slot(l, class, m, BOUNDS_CLASS, axis, "I")?,
                        9,
                        &mut c,
                    );
                    field(point, read_slot(l, class, m, POINT, axis, "I")?, 7, &mut c);
                    get!(abs, "I");
                    c.extend([I32Sub, I32Add, LocalSet(i)]);
                    for (side, lower) in [(min, true), (max, false)] {
                        if lower {
                            c.push(I32Const(0));
                        } else {
                            c.extend([LocalGet(6), call!(COMP, size, "()I")]);
                        }
                        get!(rel, "I");
                        c.push(I32Sub);
                        field(ins, read_slot(l, class, m, INS, side, "I")?, 8, &mut c);
                        c.extend([
                            I32Sub,
                            LocalTee(12),
                            LocalGet(i),
                            if lower { I32GtS } else { I32LtS },
                            If(E),
                            LocalGet(12),
                            LocalSet(i),
                            End,
                        ]);
                    }
                }
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(10),
                    LocalGet(11),
                    LocalGet(3),
                    call!(COMP, "getWidth", "()I"),
                    LocalGet(3),
                    call!(COMP, "getHeight", "()I"),
                    call!(s::MOUSE, "moveAndRepaint", s::MOVE),
                    Else,
                    LocalGet(5),
                    LocalGet(3),
                    LocalGet(10),
                    LocalGet(11),
                    call!(MGR, "dragFrame", "(Ljavax/swing/JComponent;II)V"),
                    End,
                ]);
            } else {
                let press = k == "mousePressed";
                if press {
                    put!(
                        "startingBounds",
                        s::RECT,
                        LocalGet(3),
                        call!(COMP, "getBounds", BOUNDS)
                    );
                    for (axis, abs, rel, read) in
                        [("x", "_x", "__x", "getX"), ("y", "_y", "__y", "getY")]
                    {
                        field(point, read_slot(l, class, m, POINT, axis, "I")?, 7, &mut c);
                        c.push(LocalSet(10));
                        put!(abs, "I", LocalGet(10));
                        put!(rel, "I", LocalGet(1), call!(MOUSE, read, "()I"));
                    }
                } else {
                    put!("startingBounds", s::RECT, RefNull(NULL_REF));
                    for key in ["_x", "_y", "__x", "__y"] {
                        put!(key, "I", I32Const(0));
                    }
                }
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(5),
                    LocalGet(3),
                    call!(
                        MGR,
                        if press {
                            "beginDraggingFrame"
                        } else {
                            "endDraggingFrame"
                        },
                        INSTALL
                    ),
                    End,
                ]);
                if press {
                    c.extend([
                        LocalGet(2),
                        I32Const(1),
                        I32Const(1),
                        call!(s::BASIC, "setFrameState", CHANGE_ARG),
                        LocalGet(6),
                    ]);
                    let pane = l.classes.load(LAYERS)?;
                    l.type_test(pane, &mut c);
                    c.extend([
                        If(E),
                        LocalGet(6),
                        LocalGet(3),
                        call!(LAYERS, "moveToFront", "(Ljava/awt/Component;)V"),
                        End,
                        LocalGet(1),
                        call!(MOUSE, "getClickCount", "()I"),
                        I32Const(1),
                        I32GtS,
                        LocalGet(4),
                        call!(FRAME, "isIconifiable", "()Z"),
                        I32And,
                        LocalGet(4),
                        call!(FRAME, "isIcon", "()Z"),
                        I32And,
                        If(E),
                        LocalGet(2),
                        call!(s::BASIC, "deiconize", "()V"),
                        End,
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
