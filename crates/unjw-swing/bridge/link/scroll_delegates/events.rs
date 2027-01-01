use super::*;
const EVENT: &str = "java/beans/PropertyChangeEvent";
const WHEEL: &str = "java/awt/event/MouseWheelEvent";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    let base = l.classes.load(s::BASIC)?;
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $key, $d), false)?.0)
        };
    }
    macro_rules! pane {
        () => {
            field(
                base,
                read_slot(l, class, m, s::BASIC, "scrollpane", s::PANE_TYPE)?,
                if a::binding(n) { 2 } else { 0 },
                &mut c,
            )
        };
    }
    if k == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, n, "this$0", s::UI_TYPE)?),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if a::binding(n) {
        locals.push(PAYLOAD);
        field(
            class,
            read_slot(l, class, m, n, "this$0", s::UI_TYPE)?,
            0,
            &mut c,
        );
        c.push(LocalSet(2));
    }
    match k {
        "stateChanged" | "propertyChange" => {
            field(
                base,
                read_slot(l, class, m, s::BASIC, "handler", s::HANDLER_TYPE)?,
                2,
                &mut c,
            );
            c.extend([LocalGet(1), call!(s::HANDLER, k, &m.descriptor)]);
        }
        "mouseWheelMoved" => {
            locals.extend([PAYLOAD, PAYLOAD, I, I, I, I, I]);
            pane!();
            c.extend([
                call!(s::PANE, "isWheelScrollingEnabled", "()Z"),
                I32Eqz,
                LocalGet(1),
                call!(WHEEL, "getWheelRotation", "()I"),
                LocalTee(5),
                I32Eqz,
                I32Or,
                If(E),
                Return,
                End,
                I32Const(-1),
                I32Const(1),
                LocalGet(5),
                I32Const(0),
                I32LtS,
                Select,
                LocalSet(6),
            ]);
            pane!();
            c.extend([
                call!(s::PANE, "getVerticalScrollBar", s::GET_BAR),
                LocalTee(3),
                RefIsNull,
                If(INT),
                I32Const(1),
                Else,
                LocalGet(3),
                call!(AWT, "isVisible", "()Z"),
                I32Eqz,
                End,
                LocalGet(1),
                call!("java/awt/event/InputEvent", "isShiftDown", "()Z"),
                LocalTee(7),
                I32Or,
                If(E),
            ]);
            pane!();
            c.extend([
                call!(s::PANE, "getHorizontalScrollBar", s::GET_BAR),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(4),
                call!(AWT, "isVisible", "()Z"),
                If(E),
                LocalGet(4),
                LocalSet(3),
                Else,
                LocalGet(7),
                If(E),
                Return,
                End,
                End,
                End,
                LocalGet(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!("java/awt/event/InputEvent", "consume", "()V"),
            ]);
            c.extend([
                LocalGet(3),
                LocalGet(6),
                call!(BAR, "getBlockIncrement", "(I)I"),
                LocalSet(8),
                LocalGet(1),
                call!(WHEEL, "getScrollType", "()I"),
                I32Eqz,
                If(E),
            ]);
            pane!();
            c.extend([
                call!(s::PANE, "getViewport", s::GET_VIEWPORT),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                LocalGet(6),
                call!(BAR, "getUnitIncrement", "(I)I"),
                LocalGet(1),
                call!(WHEEL, "getUnitsToScroll", "()I"),
                LocalGet(6),
                I32Mul,
                I32Mul,
                LocalSet(9),
                LocalGet(9),
                LocalGet(8),
                LocalGet(5),
                LocalGet(6),
                I32Eq,
                LocalGet(9),
                LocalGet(8),
                I32GtS,
                I32And,
                If(INT),
                I32Const(0),
                Else,
                I32Const(1),
                End,
                Select,
                LocalSet(8),
                End,
            ]);
            c.extend([
                LocalGet(3),
                LocalGet(3),
                call!(BAR, "getValue", "()I"),
                I64ExtendI32S,
                LocalGet(8),
                I64ExtendI32S,
                LocalGet(6),
                I64ExtendI32S,
                I64Mul,
                I64Add,
                F64ConvertI64S,
                I32TruncSatF64S,
                call!(BAR, "setValue", "(I)V"),
            ]);
        }
        "updateScrollBarDisplayPolicy" => {
            pane!();
            c.push(call!(JC, "revalidate", "()V"));
            pane!();
            c.push(call!(AWT, "repaint", "()V"));
        }
        "updateViewport" | "updateColumnHeader" | "updateRowHeader" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            let point = l.classes.load("java/awt/Point")?;
            let dim = l.classes.load(DIM)?;
            macro_rules! xy {
                ($i:expr,$key:expr) => {
                    field(
                        point,
                        read_slot(l, class, m, "java/awt/Point", $key, "I")?,
                        $i,
                        &mut c,
                    )
                };
            }
            macro_rules! save {
                ($key:expr) => {
                    c.push(store(
                        point,
                        slot(l, class, m, "java/awt/Point", $key, "I")?,
                    ))
                };
            }
            macro_rules! minzero {
                () => {
                    c.extend([
                        LocalTee(5),
                        I32Const(0),
                        LocalGet(5),
                        I32Const(0),
                        I32GtS,
                        Select,
                    ])
                };
            }
            if k == "updateViewport" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(EVENT, "getOldValue", "()Ljava/lang/Object;"),
                    I32Const(0),
                    I32Const(0),
                    call!(s::BASIC, "attach", s::ATTACH),
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(v::VIEW, "getViewPosition", v::GET_POINT),
                LocalSet(3),
            ]);
            if k == "updateViewport" {
                for op in ["getViewSize", "getExtentSize"] {
                    c.extend([LocalGet(2), call!(v::VIEW, op, v::GET_SIZE), LocalSet(4)]);
                    field(dim, read_slot(l, class, m, DIM, "width", "I")?, 4, &mut c);
                }
                c.extend([I32Sub, LocalSet(6), LocalGet(3), cast(point)]);
                xy!(3, "x");
                minzero!();
                c.push(LocalSet(5));
                pane!();
                c.extend([
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    If(INT),
                    LocalGet(5),
                    Else,
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(5),
                    LocalGet(6),
                    I32LtS,
                    Select,
                    End,
                ]);
                save!("x");
                c.extend([LocalGet(3), cast(point)]);
                xy!(3, "y");
                minzero!();
                save!("y");
            } else {
                let axis = if k == "updateColumnHeader" { "x" } else { "y" };
                c.extend([LocalGet(3), cast(point)]);
                pane!();
                c.extend([
                    call!(s::PANE, "getViewport", s::GET_VIEWPORT),
                    LocalTee(4),
                    RefIsNull,
                    If(INT),
                    I32Const(0),
                    Else,
                    LocalGet(4),
                    call!(v::VIEW, "getViewPosition", v::GET_POINT),
                    LocalSet(4),
                ]);
                xy!(4, axis);
                if axis == "x" {
                    minzero!();
                }
                c.push(End);
                save!(axis);
            }
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(v::VIEW, "setViewPosition", v::SET_POINT),
            ]);
            if k == "updateViewport" {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    I32Const(0),
                    I32Const(1),
                    call!(s::BASIC, "attach", s::ATTACH),
                ]);
            }
        }
        _ => bail!("unsupported scroll event {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
