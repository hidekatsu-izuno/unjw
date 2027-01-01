use super::*;

pub(in crate::wasm::bytecode::desktop::widgets) fn render<R: Read + Seek>(
    node: u32,
    mask: u32,
    scratch: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let d = l.browser.unwrap();
    let class = l.classes.load_builtin(COMPONENT);
    routing::enabled(class, node, WHEEL, l, c);
    c.extend([I32Const(1536), I32Mul, LocalSet(mask)]);
    for (slot, bit) in [
        (super::super::input::MOUSE, 1 | 2048),
        (super::super::input::MOTION, 2 | 2048),
        (super::super::input::KEYS, 4 | 2048),
    ] {
        routing::enabled(class, node, slot, l, c);
        c.extend([
            If(E),
            LocalGet(mask),
            I32Const(bit),
            I32Or,
            LocalSet(mask),
            End,
        ]);
    }
    legacy::subscriptions(node, mask, l, c);
    field(class, MODE, node, c);
    c.extend([
        I32Const(2),
        I32Eq,
        If(E),
        LocalGet(mask),
        I32Const(32),
        I32Or,
        LocalSet(mask),
        Else,
        GlobalGet(d.track_focus),
        If(E),
    ]);
    traversal::candidate(class, node, l, c);
    routing::enabled(class, node, LISTENERS, l, c);
    field(class, ROOT, node, c);
    c.extend([
        I32Or,
        I32Or,
        // The initial component of an empty frame can be the frame itself.
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::Desktop(Window)),
        )),
        I32Or,
        If(E),
        LocalGet(mask),
        I32Const(64 | 128),
        I32Const(64),
        GlobalGet(d.custom_order),
        GlobalGet(d.custom_keys),
        I32Or,
        Select,
        I32Or,
        LocalSet(mask),
        End,
        End,
        End,
    ]);
    c.extend([LocalGet(mask), I32Const(64), I32And, If(E)]);
    key_dispatch::subscriptions(scratch, mask, l, c)?;
    c.push(End);
    // A TextField needs the Enter modifiers even without a KeyListener.
    let text = l.classes.load_builtin(Builtin::Desktop(TextField));
    let list = l.classes.load_builtin(Builtin::Desktop(AwtList));
    c.extend([
        LocalGet(mask),
        I32Const(4),
        I32And,
        If(BlockType::Result(ValType::I32)),
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(text)),
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(list)),
        I32Or,
        Else,
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(text)),
    ]);
    routing::enabled(class, node, super::super::LISTENERS, l, c);
    c.extend([
        I32And,
        End,
        If(E),
        LocalGet(mask),
        I32Const(8192 | 2048),
        I32Or,
        LocalSet(mask),
        End,
    ]);
    // Suppress native Tab navigation without consuming the key event.
    // Keep the configured bindings intact for re-enabling traversal.
    field(class, TRAVERSAL_DISABLED, node, c);
    c.extend([
        If(E),
        LocalGet(mask),
        I32Const(!128),
        I32And,
        I32Const(256),
        I32Or,
        LocalSet(mask),
        End,
        LocalGet(mask),
        If(E),
        literal("input\t", l),
    ]);
    field(class, ID, node, c);
    c.extend([
        Call(number),
        literal("\t", l),
        LocalGet(mask),
        Call(number),
        Call(l.concatenate_strings(4)),
        GlobalGet(d.custom_keys),
        LocalGet(mask),
        I32Const(128),
        I32And,
        I32Eqz,
        I32Eqz,
        I32And,
        If(BlockType::Result(PAYLOAD)),
        literal("\t", l),
    ]);
    keys::bindings(node, scratch, l, c)?;
    c.extend([
        Call(l.concatenate_strings(2)),
        Else,
        literal("", l),
        End,
        Call(l.concatenate_strings(2)),
    ]);
    display::send(to_chars, exchange, c);
    c.extend([
        End,
        GlobalGet(d.request_focus),
        LocalGet(node),
        RefEq,
        If(E),
        NIL,
        GlobalSet(d.request_focus),
        literal("focus\t", l),
    ]);
    field(class, ID, node, c);
    c.extend([
        Call(number),
        literal("\trestore", l),
        literal("", l),
        GlobalGet(d.restoring_focus),
        TypedSelect(PAYLOAD),
        Call(l.concatenate_strings(3)),
    ]);
    display::send(to_chars, exchange, c);
    c.push(End);
    Ok(())
}

pub(in crate::wasm::bytecode::desktop::widgets) fn receive<R: Read + Seek>(
    d: display::Display,
    node: u32,
    op: u32,
    buffer: u32,
    length: u32,
    tmp: u32,
    window_tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = l.classes.load_builtin(COMPONENT);
    let chars = l.classes.load("[C")?;
    let [code, other, _, _, _, id] = [0, 1, 2, 3, 4, 5].map(|i| tmp + i);
    let word = |n| [LocalGet(buffer), cast(chars), I32Const(n), ArrayGetU(chars)];
    c.extend([
        Block(E),
        LocalGet(op),
        I32Const(6),
        I32Ne,
        BrIf(0),
        LocalGet(length),
        I32Const(3),
        I32LtU,
        BrIf(0),
    ]);
    field(class, MODE, node, c);
    c.extend([I32Const(2), I32Eq, BrIf(0)]);
    c.extend(word(2));
    c.extend([
        LocalTee(code),
        I32Const(9),
        I32Eq,
        If(E),
        LocalGet(length),
        I32Const(4),
        I32LtU,
        BrIf(1),
    ]);
    field(class, TRAVERSAL_DISABLED, node, c);
    c.push(BrIf(1));
    c.extend(word(3));
    c.push(LocalSet(code));
    for (direction, method) in [
        "focusNextComponent",
        "focusPreviousComponent",
        "upFocusCycle",
        "downFocusCycle",
    ]
    .into_iter()
    .enumerate()
    {
        c.extend([LocalGet(code), I32Const(direction as i32), I32Eq, If(E)]);
        let descriptor = if direction == 3 {
            let container = l.classes.load_builtin(CONTAINER);
            c.extend([
                LocalGet(node),
                RefTestNonNull(HeapType::Concrete(container)),
                I32Eqz,
                BrIf(2),
            ]);
            "(Ljava/awt/Container;)V"
        } else {
            "(Ljava/awt/Component;)V"
        };
        c.extend([
            Call(static_call(
                class,
                MANAGER,
                "getCurrentKeyboardFocusManager",
                "()Ljava/awt/KeyboardFocusManager;",
                l,
            )?),
            LocalGet(node),
            Call(virtual_call(MANAGER, method, descriptor, l)?),
            End,
        ]);
    }
    c.extend([
        Br(1),
        End,
        LocalGet(code),
        I32Const(1004),
        I32Eq,
        If(E),
        LocalGet(node),
        GlobalSet(d.focus),
    ]);
    cycle::gained(node, other, l, c)?;
    c.extend([
        Else,
        LocalGet(code),
        I32Const(1005),
        I32Ne,
        BrIf(1),
        GlobalGet(d.focus),
        LocalGet(node),
        RefEq,
        I32Eqz,
        BrIf(1),
        NIL,
        GlobalSet(d.focus),
        End,
    ]);
    c.extend([
        NIL,
        LocalSet(other),
        LocalGet(length),
        I32Const(5),
        I32GeU,
        If(E),
    ]);
    // The browser splits the related control's id into two bytes.
    c.extend(word(3));
    c.extend(word(4));
    c.extend([
        I32Const(8),
        I32Shl,
        I32Or,
        LocalTee(id),
        If(E),
        GlobalGet(d.roots),
        LocalSet(other),
        Block(E),
        Loop(E),
        LocalGet(other),
        RefIsNull,
        BrIf(1),
    ]);
    field(class, ID, other, c);
    c.extend([LocalGet(id), I32Eq, BrIf(1)]);
    field(class, FIRST, other, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(class, FIRST, other, c);
    c.extend([LocalSet(other), Br(1), End]);
    traversal::advance(class, other, None, c);
    c.extend([Br(0), End, End, End, End]);
    // Focus transfers within a single window only notify the controls.
    let win = l.classes.load_builtin(Builtin::Desktop(Window));
    let current = window_tmp;
    let opposite = current + 1;
    for (source, root) in [(node, current), (other, opposite)] {
        c.extend([
            LocalGet(source),
            LocalSet(root),
            Block(E),
            Loop(E),
            LocalGet(root),
            RefIsNull,
            BrIf(1),
            LocalGet(root),
            RefTestNonNull(HeapType::Concrete(win)),
            BrIf(1),
        ]);
        field(class, PARENT, root, c);
        c.extend([LocalSet(root), Br(0), End, End]);
    }
    c.extend([
        LocalGet(current),
        RefIsNull,
        I32Eqz,
        LocalGet(code),
        I32Const(1004),
        I32Eq,
        I32And,
        If(E),
    ]);
    put(win, current, window::RECENT, LocalGet(node), c);
    // Retain the ID, not a reference to a potentially disposed owned window.
    put(win, current, window::LAST_CHILD, I32Const(0), c);
    field(win, window::BARE, current, c);
    c.push(If(E));
    field(win, window::OWNER, current, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(win, window::OWNER, current, c);
    c.push(cast(win));
    field(win, ID, current, c);
    c.extend([store(win, window::LAST_CHILD), End, End]);
    c.extend([
        End,
        LocalGet(current),
        RefIsNull,
        I32Eqz,
        LocalGet(current),
        LocalGet(opposite),
        RefEq,
        I32Eqz,
        I32And,
        If(E),
        LocalGet(code),
        I32Const(1004),
        I32Eq,
        If(E),
    ]);
    window::change(current, opposite, 207, l, c)?;
    c.push(Else);
    window::change(current, opposite, 208, l, c)?;
    c.extend([End, End]);
    c.extend([
        LocalGet(node),
        LocalGet(node),
        LocalGet(code),
        I32Const(0),
        LocalGet(other),
        GlobalGet(d.focus_cause),
        NIL,
        GlobalGet(d.focus_target),
        LocalGet(node),
        RefEq,
        GlobalGet(d.focus_target),
        LocalGet(other),
        RefEq,
        I32Or,
        TypedSelect(PAYLOAD),
        StructNew(l.builtin_instance(Builtin::Desktop(FocusEvent))),
        LocalGet(code),
        I32Const(1004),
        I32Eq,
        If(E),
        NIL,
        GlobalSet(d.focus_target),
        NIL,
        GlobalSet(d.focus_cause),
        End,
        Call(routing::send(l)?),
        End,
    ]);
    Ok(())
}
