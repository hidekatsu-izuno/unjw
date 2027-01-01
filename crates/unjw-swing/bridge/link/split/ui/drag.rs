//! Divider drag sessions. Mouse coordinates are normalized to the pane before clamping.
use super::*;
const EXT: &str = "(Ljava/awt/event/MouseEvent;I)V";
const SOURCE: &str = "()Ljava/lang/Object;";
const POSITION: &str = "(Ljava/awt/event/MouseEvent;)I";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    macro_rules! reject {
        () => {
            c.extend([If(EMPTY), Return, End])
        };
    }
    if n == BASIC {
        match k {
            "startDragging" => {
                c.extend([LocalGet(0), cast(class), LocalGet(0)]);
                pane!();
                c.push(call!(BASIC, "getDividerLocation", LOCATION));
                c.push(set!("beginDragDividerLocation", "I"));
                c.push(LocalGet(0));
                get!("beginDragDividerLocation", "I");
                c.push(call!(BASIC, "setLastDragLocation", "(I)V"));
                c.extend([LocalGet(0), cast(class)]);
                get!("orientation", "I");
                c.push(If(INT));
                get!("divider", DIV_TYPE);
                c.extend([call!(AWT, "getWidth", "()I"), Else]);
                get!("divider", DIV_TYPE);
                c.extend([
                    call!(AWT, "getHeight", "()I"),
                    End,
                    set!("dividerSize", "I"),
                ]);
                locals.push(PAYLOAD);
                put!("draggingHW", "Z", I32Const(0));
                for child in ["getLeftComponent", "getRightComponent"] {
                    pane!();
                    c.extend([
                        call!(PANE, child, GET),
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(1),
                        call!(AWT, "isDisplayable", "()Z"),
                        LocalGet(1),
                        call!(AWT, "isLightweight", "()Z"),
                        I32Eqz,
                        I32And,
                        If(EMPTY),
                    ]);
                    put!("draggingHW", "Z", I32Const(1));
                    c.extend([End, End]);
                }
            }
            "dragDividerTo" => {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "getLastDragLocation", "()I"),
                    LocalGet(1),
                    I32Eq,
                ]);
                reject!();
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "isContinuousLayout", "()Z"),
                    If(EMPTY),
                ]);
                pane!();
                c.extend([LocalGet(1), call!(PANE, "setDividerLocation", "(I)V"), Else]);
                get!("draggingHW", "Z");
                c.push(If(EMPTY));
                get!("nonContinuousLayoutDivider", COMPONENT_TYPE);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                get!("nonContinuousLayoutDivider", COMPONENT_TYPE);
                c.extend([LocalGet(1), I32Const(0)]);
                get!("orientation", "I");
                c.extend([Select, I32Const(0), LocalGet(1)]);
                get!("orientation", "I");
                c.extend([Select, call!(AWT, "setLocation", "(II)V"), End, Else]);
                pane!();
                c.extend([
                    call!(AWT, "repaint", "()V"),
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "setLastDragLocation", "(I)V"),
                ]);
            }
            "finishDraggingTo" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "dragDividerTo", "(I)V"),
                    LocalGet(0),
                    I32Const(-1),
                    call!(BASIC, "setLastDragLocation", "(I)V"),
                    LocalGet(0),
                    call!(BASIC, "isContinuousLayout", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                pane!();
                c.extend([LocalGet(1), call!(PANE, "setDividerLocation", "(I)V"), End]);
            }
            _ => unreachable!(),
        }
    } else if n == sp::MOUSE {
        match k {
            "<init>" => put!("this$0", DIV_TYPE, LocalGet(1)),
            "mouseMoved" => {}
            _ => {
                get!("this$0", DIV_TYPE);
                let code = match k {
                    "mousePressed" => 0,
                    "mouseDragged" => 1,
                    "mouseReleased" => 2,
                    "mouseEntered" => 3,
                    "mouseExited" => 4,
                    _ => unreachable!(),
                };
                c.extend([
                    LocalGet(1),
                    I32Const(code),
                    call!(DIVIDER, "mouseEvent", EXT),
                ]);
            }
        }
    } else if n == DIVIDER {
        if k == "mouseEvent" {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                I32Const(3),
                I32GeS,
                If(EMPTY),
                LocalGet(1),
                call!(MOUSE, "getSource", SOURCE),
                LocalGet(0),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                I32Const(3),
                I32Eq,
                call!(DIVIDER, "setMouseOver", "(Z)V"),
                End,
                Return,
                End,
                LocalGet(2),
                I32Eqz,
                If(EMPTY),
            ]);
            get!("dragger", sp::DRAG_TYPE);
            c.extend([RefIsNull, I32Eqz]);
            reject!();
            pane!();
            c.extend([call!(AWT, "isEnabled", "()Z"), I32Eqz]);
            reject!();
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getSource", SOURCE),
                LocalTee(3),
                LocalGet(0),
                RefEq,
                LocalGet(3),
            ]);
            pane!();
            c.extend([RefEq, I32Or, I32Eqz]);
            reject!();
            for child in ["getLeftComponent", "getRightComponent"] {
                pane!();
                c.extend([call!(PANE, child, GET), RefIsNull]);
                reject!();
            }
            get!("orientation", "I");
            c.push(If(EMPTY));
            for ty in [sp::DRAG, sp::DRAG_V] {
                if ty == sp::DRAG_V {
                    c.push(Else);
                }
                let id = l.allocate(class, ty)?;
                c.extend([
                    l.new_object(id),
                    LocalTee(3),
                    LocalGet(0),
                    LocalGet(1),
                    ctor!(ty, sp::DRAG_INIT, id),
                ]);
            }
            c.extend([
                End,
                LocalGet(3),
                call!(sp::DRAG, "isValid", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(MOUSE, "consume", "()V"),
                Return,
                End,
            ]);
            put!("dragger", sp::DRAG_TYPE, LocalGet(3));
            c.extend([
                LocalGet(0),
                call!(DIVIDER, "prepareForDragging", "()V"),
                End,
            ]);
            get!("dragger", sp::DRAG_TYPE);
            c.extend([LocalTee(3), RefIsNull]);
            reject!();
            c.extend([
                LocalGet(2),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(3),
                LocalGet(1),
                call!(sp::DRAG, "completeDrag", sp::MOUSE_CALLBACK),
            ]);
            put!("dragger", sp::DRAG_TYPE, RefNull(NULL_REF));
            c.extend([
                Else,
                LocalGet(3),
                LocalGet(1),
                call!(sp::DRAG, "continueDrag", sp::MOUSE_CALLBACK),
                End,
                LocalGet(1),
                call!(MOUSE, "consume", "()V"),
            ]);
        } else {
            get!("splitPaneUI", BASIC_TYPE);
            if k == "prepareForDragging" {
                c.push(call!(BASIC, "startDragging", "()V"));
            } else {
                c.extend([LocalGet(1), call!(BASIC, k, "(I)V")]);
            }
        }
    } else {
        let vertical = n == sp::DRAG_V;
        let key = if vertical { "getY" } else { "getX" };
        let ty = l.classes.load(sp::DRAG)?;
        macro_rules! set_drag {
            ($key:expr) => {
                store(ty, slot(l, class, m, sp::DRAG, $key, "I")?)
            };
        }
        match k {
            "<init>" => {
                if vertical {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                        ctor!(sp::DRAG, sp::DRAG_INIT, class),
                    ]);
                } else {
                    put!("this$0", DIV_TYPE, LocalGet(1));
                }
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(
                        DIVIDER,
                        "getBasicSplitPaneUI",
                        "()Ljavax/swing/plaf/basic/BasicSplitPaneUI;"
                    ),
                    call!(BASIC, "getSplitPane", GET_PANE),
                    LocalSet(3),
                    LocalGet(0),
                    cast(ty),
                    LocalGet(1),
                    call!(AWT, key, "()I"),
                    set_drag!("initialX"),
                    LocalGet(0),
                    cast(ty),
                    LocalGet(2),
                    call!(MOUSE, key, "()I"),
                    LocalGet(2),
                    call!(MOUSE, "getSource", SOURCE),
                    LocalGet(1),
                    RefEq,
                    I32Eqz,
                    If(INT),
                ]);
                object!(sp::DRAG, 0, "initialX");
                c.extend([Else, I32Const(0), End, I32Sub, set_drag!("offset")]);
                for (key, field) in [
                    ("getMinimumDividerLocation", "minX"),
                    ("getMaximumDividerLocation", "maxX"),
                ] {
                    c.extend([
                        LocalGet(0),
                        cast(ty),
                        LocalGet(3),
                        call!(PANE, key, "()I"),
                        set_drag!(field),
                    ]);
                }
                object!(sp::DRAG, 0, "offset");
                c.extend([I32Const(-1), I32LtS]);
                object!(sp::DRAG, 0, "offset");
                c.extend([
                    LocalGet(1),
                    call!(AWT, if vertical { "getHeight" } else { "getWidth" }, "()I"),
                    if vertical { I32GtS } else { I32GeS },
                    I32Or,
                    If(EMPTY),
                    LocalGet(0),
                    cast(ty),
                    I32Const(-1),
                    set_drag!("maxX"),
                    End,
                ]);
            }
            "isValid" => {
                get!("maxX", "I");
                c.extend([I32Const(0), I32GtS]);
            }
            "getNeededLocation" | "positionForMouseEvent" => {
                object!(sp::DRAG, 0, "maxX");
                object!(sp::DRAG, 0, "minX");
                if k == "getNeededLocation" {
                    c.push(LocalGet(if vertical { 2 } else { 1 }));
                } else {
                    c.extend([
                        LocalGet(1),
                        call!(MOUSE, key, "()I"),
                        LocalGet(1),
                        call!(MOUSE, "getSource", SOURCE),
                    ]);
                    read!(sp::DRAG, 0, "this$0", DIV_TYPE);
                    c.extend([RefEq, If(INT)]);
                    read!(sp::DRAG, 0, "this$0", DIV_TYPE);
                    c.extend([call!(AWT, key, "()I"), Else, I32Const(0), End, I32Add]);
                }
                object!(sp::DRAG, 0, "offset");
                c.extend([
                    I32Sub,
                    static_call!("java/lang/Math", "max", "(II)I"),
                    static_call!("java/lang/Math", "min", "(II)I"),
                ]);
            }
            "continueDrag" | "completeDrag" => {
                get!("this$0", DIV_TYPE);
                c.extend([LocalGet(0), LocalGet(1)]);
                if m.descriptor == sp::MOUSE_CALLBACK {
                    c.push(call!(sp::DRAG, "positionForMouseEvent", POSITION));
                } else {
                    c.extend([LocalGet(2), call!(sp::DRAG, "getNeededLocation", "(II)I")]);
                }
                c.push(call!(
                    DIVIDER,
                    if k == "continueDrag" {
                        "dragDividerTo"
                    } else {
                        "finishDraggingTo"
                    },
                    "(I)V"
                ));
            }
            _ => bail!("unsupported split drag {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
