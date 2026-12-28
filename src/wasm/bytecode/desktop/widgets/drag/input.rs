use super::*;

pub(in crate::wasm::bytecode::desktop::widgets) fn render<R: Read + Seek>(
    node: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let component = l.classes.load_builtin(COMPONENT);
    let rec = l.classes.load_builtin(REC);
    let dt = l.classes.load_builtin(DT);
    field(component, SOURCE, node, c);
    c.push(RefIsNull);
    field(component, TARGET, node, c);
    c.extend([RefIsNull, I32And, I32Eqz, If(E), literal("drag\t", l)]);
    field(component, ID, node, c);
    c.push(Call(number));
    for (slot, ty, actions) in [(SOURCE, rec, 2), (TARGET, dt, 1)] {
        c.push(literal("\t", l));
        field(component, slot, node, c);
        c.extend([RefIsNull, If(BlockType::Result(I)), I32Const(0), Else]);
        field(component, slot, node, c);
        c.extend([
            cast(ty),
            StructGet {
                struct_type_index: ty,
                field_index: actions,
            },
            I32Const(3),
            I32And,
            I32Const(0),
        ]);
        field(component, slot, node, c);
        c.extend([
            cast(ty),
            StructGet {
                struct_type_index: ty,
                field_index: 3,
            },
        ]);
        if slot == SOURCE {
            c.extend([RefIsNull, I32Eqz]);
        }
        c.extend([Select, End, Call(number)]);
    }
    c.push(Call(l.concatenate_strings(6)));
    display::send(to_chars, exchange, c);
    c.push(End);
}

fn finish<R: Read + Seek>(
    d: display::Display,
    peer: u32,
    success: u32,
    action: W<'static>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let context = l.classes.load_builtin(CTX);
    // Clear the context before invoking user code, including on cancelled
    // gestures. A later DOM dragend cannot complete the same drop twice.
    c.extend([
        GlobalGet(d.drag),
        LocalTee(peer),
        RefIsNull,
        I32Eqz,
        If(E),
        NIL,
        GlobalSet(d.drag),
    ]);
    field(context, 2, peer, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(context, 2, peer, c);
    c.extend([
        LocalGet(peer),
        I32Const(0),
        I32Const(0),
        I32Const(0),
        action,
        I32Const(0),
        LocalGet(success),
        Select,
        LocalGet(success),
        StructNew(l.builtin_instance(Builtin::Desktop(DragSourceDropEvent))),
        Call(virtual_call(
            Builtin::Desktop(DragSourceListener),
            "dragDropEnd",
            "(Ljava/awt/dnd/DragSourceDropEvent;)V",
            l,
        )?),
        End,
        End,
    ]);
    Ok(())
}
pub(in crate::wasm::bytecode::desktop::widgets) fn receive<R: Read + Seek>(
    d: display::Display,
    node: u32,
    op: u32,
    buffer: u32,
    length: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let component = l.classes.load_builtin(COMPONENT);
    let rec = l.classes.load_builtin(REC);
    let dt = l.classes.load_builtin(DT);
    let ctx = l.classes.load_builtin(CTX);
    let chars = l.classes.load("[C")?;
    let point = l.builtin_instance(point::OWNER);
    let [phase, peer, data, event, actions, success] = [0, 1, 2, 3, 4, 5].map(|x| tmp + x);
    let word = |i| [LocalGet(buffer), cast(chars), I32Const(i), ArrayGetU(chars)];
    c.extend([
        Block(E),
        LocalGet(op),
        I32Const(16),
        I32Ne,
        BrIf(0),
        LocalGet(length),
        I32Const(7),
        I32LtU,
        BrIf(0),
        I32Const(0),
        LocalSet(success),
    ]);
    c.extend(word(2));
    c.extend([
        LocalTee(phase),
        I32Const(6),
        I32Eq,
        If(E),
        GlobalGet(d.drag),
        RefIsNull,
        BrIf(1),
        GlobalGet(d.drag),
        Call(virtual_call(
            CTX,
            "getComponent",
            "()Ljava/awt/Component;",
            l,
        )?),
        LocalGet(node),
        RefEq,
        I32Eqz,
        BrIf(1),
    ]);
    finish(d, peer, success, I32Const(0), l, c)?;
    c.extend([Br(1), End]);
    c.extend(word(5));
    c.extend([I32Eqz, BrIf(0), LocalGet(phase), I32Const(1), I32Eq, If(E)]);
    field(component, SOURCE, node, c);
    c.extend([
        LocalTee(peer),
        RefIsNull,
        BrIf(1),
        GlobalGet(d.drag),
        RefIsNull,
        I32Eqz,
        BrIf(1),
    ]);
    field(rec, 2, peer, c);
    c.extend(word(5));
    c.extend([I32And, I32Eqz, BrIf(1)]);
    field(rec, 3, peer, c);
    c.extend([RefIsNull, BrIf(1)]);
    field(rec, 3, peer, c);
    c.push(LocalGet(peer));
    c.extend(word(3));
    c.extend(word(4));
    c.push(StructNew(point));
    c.extend(word(5));
    // A browser drag starts from a primary-button mouse gesture.
    c.extend([
        LocalGet(node),
        I32Const(506),
        I32Const(1024),
        Call(static_call(
            component,
            Builtin::System,
            "currentTimeMillis",
            "()J",
            l,
        )?),
        I32Const(0),
    ]);
    c.extend(word(3));
    c.extend(word(4));
    c.extend([const { I32Const(0) }; 5]);
    c.extend([
        StructNew(l.builtin_instance(Builtin::Desktop(MouseEvent))),
        StructNew(l.builtin_instance(GESTURE)),
        GlobalSet(d.gesture),
        GlobalGet(d.gesture),
        Call(virtual_call(
            Builtin::Desktop(DragGestureListener),
            "dragGestureRecognized",
            "(Ljava/awt/dnd/DragGestureEvent;)V",
            l,
        )?),
        NIL,
        GlobalSet(d.gesture),
        Br(1),
        End,
    ]);

    field(component, TARGET, node, c);
    c.extend([LocalTee(peer), RefIsNull, BrIf(0)]);
    field(dt, 3, peer, c);
    c.extend([I32Eqz, BrIf(0)]);
    field(dt, 1, peer, c);
    c.extend(word(5));
    c.extend([I32And, I32Eqz, BrIf(0)]);
    c.extend(word(6));
    c.extend([
        If(E),
        GlobalGet(d.drag),
        RefIsNull,
        BrIf(1),
        GlobalGet(d.drag),
        LocalSet(event),
    ]);
    field(ctx, 1, event, c);
    c.extend([
        LocalSet(data),
        LocalGet(event),
        Call(virtual_call(CTX, "getSourceActions", "()I", l)?),
        LocalSet(actions),
        Else,
        I32Const(1),
        LocalSet(actions),
        LocalGet(buffer),
        I32Const(7),
        LocalGet(length),
        I32Const(7),
        I32Sub,
        Call(static_call(
            component,
            Builtin::String,
            "valueOf",
            "([CII)Ljava/lang/String;",
            l,
        )?),
        StructNew(l.builtin_instance(Builtin::Desktop(StringSelection))),
        LocalSet(data),
        End,
        LocalGet(actions),
    ]);
    c.extend(word(5));
    c.extend([I32And, I32Eqz, BrIf(0)]);
    for (id, kind) in [
        (2, DropTargetDragEvent),
        (3, DropTargetDragEvent),
        (4, DropTargetEvent),
        (5, DropTargetDropEvent),
        (7, DropTargetDragEvent),
    ] {
        let ty = l.builtin_instance(Builtin::Desktop(kind));
        let (name, desc) = callback(id);
        c.extend([
            LocalGet(phase),
            I32Const(id),
            I32Eq,
            If(E),
            LocalGet(peer),
            LocalGet(peer),
        ]);
        field(dt, 4, peer, c);
        if id != 4 {
            c.extend(word(3));
            c.extend(word(4));
            c.push(StructNew(point));
            c.extend(word(5));
            c.extend([LocalGet(actions), LocalGet(data)]);
            c.extend(word(6));
            c.push(I32Const(0));
            if id == 5 {
                c.push(I32Const(0));
            }
        }
        c.extend([
            StructNew(ty),
            LocalTee(event),
            Call(virtual_call(DT, name, desc, l)?),
        ]);
        if id == 5 {
            c.extend(word(6));
            c.push(If(E));
            field(ty, 7, event, c);
            c.extend([I32Const(2), I32Eq, LocalSet(success)]);
            field(ty, 8, event, c);
            c.push(LocalSet(actions));
            finish(d, peer, success, LocalGet(actions), l, c)?;
            c.push(End);
        }
        c.extend([Br(1), End]);
    }
    c.push(End);
    Ok(())
}
