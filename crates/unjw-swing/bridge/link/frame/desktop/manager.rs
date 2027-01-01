use super::*;
const R: &str = "java/awt/Rectangle";
const SET_NORMAL: &str = "(Ljava/awt/Rectangle;)V";
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, MANAGER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, MANAGER, $k, $d)?),
            ])
        };
    }
    macro_rules! apply {
        ($id:expr) => {{
            c.extend([LocalGet(0), LocalGet(1)]);
            for key in ["x", "y", "width", "height"] {
                field(
                    l.classes.load(R)?,
                    read_slot(l, class, m, R, key, "I")?,
                    $id,
                    &mut c,
                );
            }
            c.push(call!(MANAGER, "setBoundsForFrame", SET_BOUNDS));
        }};
    }
    macro_rules! fill {
        ($id:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet($id),
                call!(COMP, "getWidth", "()I"),
                LocalGet($id),
                call!(COMP, "getHeight", "()I"),
                call!(MANAGER, "setBoundsForFrame", SET_BOUNDS),
            ])
        };
    }
    match k {
        "activateFrame" | "deactivateFrame" => {
            let active = k == "activateFrame";
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(FRAME, "getDesktopPane", GET_PANE),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(PANE, "getSelectedFrame", GET),
                LocalTee(3),
                LocalGet(1),
                RefEq,
            ]);
            if active {
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    call!(FRAME, "isSelected", "()Z"),
                    If(EMPTY),
                    LocalGet(3),
                    I32Const(0),
                    call!(FRAME, "setSelected", "(Z)V"),
                    End,
                    End,
                ]);
            } else {
                c.push(If(EMPTY));
            }
            c.extend([
                LocalGet(2),
                if active {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                call!(PANE, "setSelectedFrame", ARG),
                End,
                End,
            ]);
            if active {
                c.extend([LocalGet(1), call!(FRAME, "moveToFront", "()V")]);
            }
        }
        "setBoundsForFrame" => c.extend([
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            call!(COMP, "setBounds", "(IIII)V"),
            LocalGet(1),
            call!(COMPONENT, "revalidate", "()V"),
        ]),
        "beginDraggingFrame" | "beginResizingFrame" => {
            let id = if k == "beginDraggingFrame" { 2 } else { 3 };
            locals.push(PAYLOAD);
            put!("outline", "Z", I32Const(0));
            put!("pending", RECT, RefNull(NULL_REF));
            c.extend([
                LocalGet(1),
                LocalSet(id),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(id),
                call!(COMP, "getParent", PARENT),
                LocalTee(id),
                RefIsNull,
                BrIf(1),
                LocalGet(id),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(id),
                call!(PANE, "getDragMode", "()I"),
                I32Const(1),
                I32Eq,
                If(EMPTY),
            ]);
            put!("outline", "Z", I32Const(1));
            c.extend([End, End, End]);
        }
        "dragFrame" | "resizeFrame" => {
            let drag = k == "dragFrame";
            let id = if drag { 4 } else { 6 };
            locals.push(PAYLOAD);
            let r = l.allocate(class, R)?;
            let init = l
                .construct(class, &method(R, "<init>", "(IIII)V"), r, r)?
                .context("drag rectangle")?;
            get!("outline", "Z");
            c.extend([
                If(EMPTY),
                l.new_object(r),
                LocalTee(id),
                LocalGet(2),
                LocalGet(3),
            ]);
            if drag {
                c.extend([
                    LocalGet(1),
                    call!(COMP, "getWidth", "()I"),
                    LocalGet(1),
                    call!(COMP, "getHeight", "()I"),
                ]);
            } else {
                c.extend([LocalGet(4), LocalGet(5)]);
            }
            c.push(Call(init));
            put!("pending", RECT, LocalGet(id));
            c.extend([Else, LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(3)]);
            if drag {
                c.extend([
                    LocalGet(1),
                    call!(COMP, "getWidth", "()I"),
                    LocalGet(1),
                    call!(COMP, "getHeight", "()I"),
                ]);
            } else {
                c.extend([LocalGet(4), LocalGet(5)]);
            }
            c.extend([call!(MANAGER, "setBoundsForFrame", SET_BOUNDS), End]);
        }
        "endDraggingFrame" | "endResizingFrame" => {
            locals.push(PAYLOAD);
            get!("pending", RECT);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            apply!(2);
            put!("pending", RECT, RefNull(NULL_REF));
            c.push(End);
        }
        "maximizeFrame" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FRAME, "isIcon", "()Z"),
                If(EMPTY),
                LocalGet(1),
                I32Const(0),
                call!(FRAME, "setIcon", "(Z)V"),
                Else,
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                LocalGet(1),
                call!(COMP, "getBounds", BOUNDS),
                call!(FRAME, "setNormalBounds", SET_NORMAL),
            ]);
            fill!(2);
            c.extend([
                End,
                LocalGet(1),
                I32Const(1),
                call!(FRAME, "setSelected", "(Z)V"),
            ]);
        }
        "minimizeFrame" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FRAME, "isIcon", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(MANAGER, "iconifyFrame", ARG),
                Return,
                End,
                LocalGet(1),
                call!(FRAME, "getNormalBounds", BOUNDS),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                RefNull(NULL_REF),
                call!(FRAME, "setNormalBounds", SET_NORMAL),
                LocalGet(1),
                I32Const(1),
                call!(FRAME, "setSelected", "(Z)V"),
            ]);
            apply!(2);
        }
        "removeIconFor" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(FRAME, "getDesktopIcon", GET_ICON),
                LocalTee(2),
                call!(COMP, "getParent", PARENT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                LocalGet(2),
                call!(CONT, "remove", MOVE),
                End,
            ]);
        }
        "closeFrame" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FRAME, "getDesktopPane", GET_PANE),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(1),
                call!(CONT, "remove", MOVE),
                End,
                LocalGet(0),
                LocalGet(1),
                call!(MANAGER, "removeIconFor", ARG),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(FRAME, "setNormalBounds", SET_NORMAL),
            ]);
        }
        "openFrame" | "deiconifyFrame" | "iconifyFrame" => {
            let iconify = k == "iconifyFrame";
            locals.extend([PAYLOAD, PAYLOAD]);
            if iconify {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(MANAGER, "wasIcon", "(Ljavax/swing/JInternalFrame;)Z"),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(FRAME, "getDesktopIcon", GET_ICON),
                    LocalTee(2),
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        MANAGER,
                        "getBoundsForIconOf",
                        "(Ljavax/swing/JInternalFrame;)Ljava/awt/Rectangle;"
                    ),
                    call!(COMP, "setBounds", "(Ljava/awt/Rectangle;)V"),
                    LocalGet(2),
                    call!(ICON, "revalidate", "()V"),
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                    call!(
                        MANAGER,
                        "setWasIcon",
                        "(Ljavax/swing/JInternalFrame;Ljava/lang/Boolean;)V"
                    ),
                    End,
                ]);
            }
            if k != "openFrame" {
                c.extend([
                    LocalGet(1),
                    call!(FRAME, "getDesktopPane", GET_PANE),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(FRAME, "getDesktopIcon", GET_ICON),
                LocalSet(2),
                LocalGet(if iconify { 1 } else { 2 }),
                call!(COMP, "getParent", PARENT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            if iconify {
                c.extend([
                    LocalGet(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(LAYERS)?)),
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(FRAME, "getLayer", "()I"),
                    Call(l.call(
                        class,
                        &method(LAYERS, "putLayer", "(Ljavax/swing/JComponent;I)V"),
                        false,
                    )?),
                    End,
                    LocalGet(3),
                    LocalGet(1),
                    call!(CONT, "remove", MOVE),
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(if iconify { 2 } else { 1 }),
                call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
            ]);
            if k == "deiconifyFrame" {
                c.extend([LocalGet(1), call!(FRAME, "isMaximum", "()Z"), If(EMPTY)]);
                fill!(3);
                c.push(End);
            }
            if !iconify {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(MANAGER, "removeIconFor", ARG),
                ]);
            }
            if k == "deiconifyFrame" {
                c.extend([
                    LocalGet(1),
                    call!(FRAME, "isSelected", "()Z"),
                    If(EMPTY),
                    LocalGet(1),
                    call!(FRAME, "moveToFront", "()V"),
                    Else,
                    LocalGet(1),
                    I32Const(1),
                    call!(FRAME, "setSelected", "(Z)V"),
                    End,
                ]);
            }
        }
        _ => bail!("unknown manager method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
