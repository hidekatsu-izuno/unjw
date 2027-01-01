//! Title dragging and eight-way border resizing use the active desktop manager.
use super::*;
const MOUSE: &str = "java/awt/event/MouseEvent";
const INS: &str = "java/awt/Insets";
const I: BlockType = BlockType::Result(INT);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(s::BASIC)?;
    let ins = l.classes.load(INS)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MANAGER)?.0)
        };
    }
    macro_rules! flag {
        ($k:expr) => {
            c.extend([LocalGet(3), call!(FRAME, $k, "()Z")])
        };
    }
    macro_rules! side {
        ($k:expr) => {
            field(ins, read_slot(l, class, m, INS, $k, "I")?, 4, &mut c)
        };
    }
    macro_rules! get {
        ($key:expr,$t:expr) => {
            field(
                class,
                read_slot(l, class, m, s::BORDER, $key, $t)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {($key:expr,$t:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,s::BORDER,$key,$t)?)])};}
    macro_rules! manage {
        () => {
            c.extend([
                LocalGet(2),
                call!(s::BASIC, "getDesktopManager", desk::GET_MANAGER),
                LocalGet(3),
            ])
        };
    }
    macro_rules! source {
        () => {
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getSource", GET),
                LocalGet(2),
                call!(s::BASIC, "getNorthPane", s::READ_PANE),
                RefEq,
            ])
        };
    }
    field(
        class,
        read_slot(l, class, m, s::BORDER, "this$0", s::TYPE)?,
        0,
        &mut c,
    );
    c.push(LocalSet(2));
    field(
        basic,
        read_slot(l, class, m, s::BASIC, "frame", desk::TYPE)?,
        2,
        &mut c,
    );
    c.extend([LocalTee(3), RefIsNull, If(E), Return, End]);
    match k {
        "mouseClicked" => {
            source!();
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getClickCount", "()I"),
                I32Const(1),
                I32GtS,
                I32And,
                If(E),
            ]);
            flag!("isIconifiable");
            flag!("isIcon");
            c.extend([
                I32And,
                If(E),
                LocalGet(3),
                I32Const(0),
                call!(FRAME, "setIcon", "(Z)V"),
                Else,
            ]);
            flag!("isMaximizable");
            c.extend([If(E), LocalGet(3)]);
            flag!("isMaximum");
            c.extend([I32Eqz, call!(FRAME, "setMaximum", "(Z)V"), End, End, End]);
        }
        "mousePressed" => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "isLeftMouseButton",
                        "(Ljava/awt/event/MouseEvent;)Z",
                    ),
                    false,
                )?),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(3),
                I32Const(1),
                call!(FRAME, "setSelected", "(Z)V"),
            ]);
            put!("dragging", "Z", I32Const(0));
            put!("resizeDir", "I", I32Const(0));
            for (key, attr) in [
                ("originX", "getX"),
                ("originY", "getY"),
                ("startWidth", "getWidth"),
                ("startHeight", "getHeight"),
            ] {
                put!(key, "I", LocalGet(3), call!(FRAME, attr, "()I"));
            }
            for (key, attr) in [("startX", "getXOnScreen"), ("startY", "getYOnScreen")] {
                put!(key, "I", LocalGet(1), call!(MOUSE, attr, "()I"));
            }
            source!();
            c.push(If(E));
            manage!();
            c.push(call!(MANAGER, "beginDraggingFrame", desk::INSTALL));
            put!("dragging", "Z", I32Const(1));
            c.extend([Return, End]);
            flag!("isResizable");
            c.extend([
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(FRAME, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            for (i, getter, start, end, attr) in [
                (5, "getX", "left", "right", "getWidth"),
                (6, "getY", "top", "bottom", "getHeight"),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, getter, "()I"),
                    LocalSet(i),
                    LocalGet(i),
                ]);
                side!(start);
                c.extend([
                    I32LeS,
                    If(I),
                    I32Const(-1),
                    Else,
                    LocalGet(i),
                    LocalGet(3),
                    call!(FRAME, attr, "()I"),
                ]);
                side!(end);
                c.extend([
                    I32Sub,
                    I32GeS,
                    If(I),
                    I32Const(1),
                    Else,
                    I32Const(0),
                    End,
                    End,
                    LocalSet(i + 2),
                ]);
            }
            for (i, coord, attr) in [(7, 5, "getWidth"), (8, 6, "getHeight")] {
                c.extend([
                    LocalGet(i),
                    I32Eqz,
                    LocalGet(if i == 7 { 8 } else { 7 }),
                    I32Eqz,
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(coord),
                    I32Const(16),
                    I32LtS,
                    If(I),
                    I32Const(-1),
                    Else,
                    LocalGet(coord),
                    LocalGet(3),
                    call!(FRAME, attr, "()I"),
                    I32Const(16),
                    I32Sub,
                    I32GtS,
                    End,
                    LocalSet(i),
                    End,
                ]);
            }
            for (id, (x, y)) in [
                (0, -1),
                (1, -1),
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
            ]
            .into_iter()
            .enumerate()
            {
                c.extend([
                    LocalGet(7),
                    I32Const(x),
                    I32Eq,
                    LocalGet(8),
                    I32Const(y),
                    I32Eq,
                    I32And,
                    If(E),
                ]);
                put!("resizeDir", "I", I32Const(id as i32 + 1));
                manage!();
                c.extend([
                    I32Const(id as i32 + 1),
                    call!(
                        MANAGER,
                        "beginResizingFrame",
                        "(Ljavax/swing/JComponent;I)V"
                    ),
                    Return,
                    End,
                ]);
            }
        }
        "mouseDragged" => {
            for (i, key, attr) in [(5, "startX", "getXOnScreen"), (6, "startY", "getYOnScreen")] {
                c.extend([LocalGet(1), call!(MOUSE, attr, "()I")]);
                get!(key, "I");
                c.extend([I32Sub, LocalSet(i)]);
            }
            for (i, key) in [
                (7, "originX"),
                (8, "originY"),
                (9, "startWidth"),
                (10, "startHeight"),
            ] {
                get!(key, "I");
                c.push(LocalSet(i));
            }
            get!("dragging", "Z");
            c.push(If(E));
            flag!("isMaximum");
            c.extend([I32Eqz, If(E)]);
            manage!();
            c.extend([
                LocalGet(7),
                LocalGet(5),
                I32Add,
                LocalGet(8),
                LocalGet(6),
                I32Add,
                call!(MANAGER, "dragFrame", "(Ljavax/swing/JComponent;II)V"),
                End,
                Return,
                End,
            ]);
            get!("resizeDir", "I");
            c.extend([LocalTee(11), I32Eqz, If(E), Return, End]);
            let dim = l.classes.load(DIM)?;
            c.extend([
                LocalGet(3),
                call!(FRAME, "getMinimumSize", SIZE),
                LocalSet(4),
            ]);
            for (i, ids, subtract) in [
                (5, [6, 7, 8], true),
                (5, [2, 3, 4], false),
                (6, [1, 2, 8], true),
                (6, [4, 5, 6], false),
            ] {
                c.push(I32Const(0));
                for id in ids {
                    c.extend([LocalGet(11), I32Const(id), I32Eq, I32Or]);
                }
                c.push(If(E));
                field(
                    dim,
                    read_slot(
                        l,
                        class,
                        m,
                        DIM,
                        if i == 5 { "width" } else { "height" },
                        "I",
                    )?,
                    4,
                    &mut c,
                );
                c.extend([
                    LocalSet(12),
                    LocalGet(i + 4),
                    LocalGet(i),
                    if subtract { I32Sub } else { I32Add },
                    LocalTee(13),
                    LocalGet(12),
                    I32LtS,
                    If(E),
                    LocalGet(12),
                    LocalSet(13),
                    End,
                ]);
                if subtract {
                    c.extend([
                        LocalGet(i + 2),
                        LocalGet(i + 4),
                        I32Add,
                        LocalGet(13),
                        I32Sub,
                        LocalSet(i + 2),
                    ]);
                }
                c.extend([LocalGet(13), LocalSet(i + 4), End]);
            }
            manage!();
            c.extend([
                LocalGet(7),
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                call!(MANAGER, "resizeFrame", "(Ljavax/swing/JComponent;IIII)V"),
            ]);
        }
        "mouseReleased" => {
            for (key, ty, end) in [
                ("dragging", "Z", "endDraggingFrame"),
                ("resizeDir", "I", "endResizingFrame"),
            ] {
                get!(key, ty);
                c.push(If(E));
                manage!();
                c.push(call!(MANAGER, end, desk::INSTALL));
                put!(key, ty, I32Const(0));
                c.push(End);
            }
        }
        _ => {}
    }
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([INT; 9]);
    c.push(End);
    Ok(Body::new(locals, c))
}
