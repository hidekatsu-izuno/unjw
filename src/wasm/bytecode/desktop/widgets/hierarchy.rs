//! Hierarchy changes keep the same changed component and parent while
//! notifying the listeners on descendants before those on the subtree root.
use super::*;
use W::*;

pub(super) const CHANGE: u32 = 79;
pub(super) const BOUNDS: u32 = 80;
const E: BlockType = BlockType::Empty;
const DESC: &str = "(Ljava/awt/Component;ILjava/awt/Component;Ljava/awt/Container;J)V";

fn dispatch<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    let owner = l.classes.load_builtin(COMPONENT);
    static_call(owner, COMPONENT, "dispatchHierarchy", DESC, l)
}

pub(super) fn parent_changed<R: Read + Seek>(
    child: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    changed(child, 1, l, c)
}

pub(super) fn changed<R: Read + Seek>(
    child: u32,
    flags: i64,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        LocalGet(child),
        I32Const(1400),
        LocalGet(child),
        LocalGet(0),
        I64Const(flags),
        Call(dispatch(l)?),
    ]);
    Ok(())
}

pub(super) fn bounds_changed<R: Read + Seek>(
    node: u32,
    flags: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = l.classes.load_builtin(COMPONENT);
    let notify = dispatch(l)?;
    field(owner, FIRST, node, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    for (mask, id) in [(1, 1402), (2, 1401)] {
        c.extend([
            LocalGet(flags),
            I32Const(mask),
            I32And,
            If(E),
            LocalGet(node),
            I32Const(id),
            LocalGet(node),
        ]);
        c.extend([
            LocalGet(node),
            Call(virtual_call(
                COMPONENT,
                "getParent",
                "()Ljava/awt/Container;",
                l,
            )?),
        ]);
        c.extend([I64Const(0), Call(notify), End]);
    }
    c.push(End);
    Ok(())
}

pub(super) fn snapshot<R: Read + Seek>(tmp: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<u32> {
    let owner = l.classes.load_builtin(COMPONENT);
    // Snapshot the children before a listener can mutate their sibling links.
    field(owner, FIRST, 0, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    let array = l.classes.load("[Ljava/awt/Component;")?;
    field(owner, COUNT, 0, c);
    // The peer registry also uses the index local before addNotify.
    c.extend([ArrayNewDefault(array), LocalSet(tmp), I32Const(0), LocalSet(tmp + 1)]);
    field(owner, FIRST, 0, c);
    c.extend([
        LocalSet(tmp + 2),
        Loop(E),
        LocalGet(tmp),
        cast(array),
        LocalGet(tmp + 1),
        LocalGet(tmp + 2),
        ArraySet(array),
        LocalGet(tmp + 1),
        I32Const(1),
        I32Add,
        LocalSet(tmp + 1),
    ]);
    field(owner, NEXT, tmp + 2, c);
    c.extend([LocalTee(tmp + 2), RefIsNull, I32Eqz, BrIf(0), End]);
    Ok(array)
}

pub(super) fn emit<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let owner = l.classes.load_builtin(COMPONENT);
    let array = snapshot(5, l, c)?;
    c.extend([
        I32Const(0),
        LocalSet(6),
        Block(E),
        Loop(E),
        LocalGet(6),
        LocalGet(5),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(5),
        cast(array),
        LocalGet(6),
        ArrayGet(array),
        LocalGet(1),
        LocalGet(2),
        LocalGet(3),
        LocalGet(4),
        Call(dispatch(l)?),
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(6),
        Br(0),
        End,
        End,
        End,
        LocalGet(1),
        I32Const(1400),
        I32Eq,
        If(BlockType::Result(ValType::I32)),
    ]);
    routing::enabled(owner, 0, CHANGE, l, c);
    c.extend([Else, LocalGet(0), LocalGet(2), RefEq, If(E), Return, End]);
    routing::enabled(owner, 0, BOUNDS, l, c);
    c.extend([
        End,
        I32Eqz,
        If(E),
        Return,
        End,
        LocalGet(0),
        LocalGet(0),
        LocalGet(1),
        LocalGet(2),
        LocalGet(3),
        LocalGet(4),
        StructNew(l.builtin_instance(Builtin::Desktop(HierarchyEvent))),
        Call(virtual_call(
            COMPONENT,
            "dispatchEvent",
            "(Ljava/awt/AWTEvent;)V",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

pub(super) const PEER: u32 = 81;

pub(super) fn child_peer<R: Read + Seek>(
    child: u32,
    add: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(l.classes.load_builtin(COMPONENT), PEER, 0, c);
    c.extend([
        If(E),
        LocalGet(child),
        Call(virtual_call(
            COMPONENT,
            if add { "addNotify" } else { "removeNotify" },
            "()V",
            l,
        )?),
        End,
    ]);
    Ok(())
}

fn children<R: Read + Seek>(add: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let array = snapshot(1, l, c)?;
    // Install in component order, tear down in reverse order.
    if add {
        c.extend([I32Const(0), LocalSet(2)]);
    }
    c.extend([Block(E), Loop(E), LocalGet(2)]);
    if add {
        c.extend([LocalGet(1), cast(array), ArrayLen, I32GeU, BrIf(1)]);
    } else {
        c.extend([
            I32Eqz,
            BrIf(1),
            LocalGet(2),
            I32Const(1),
            I32Sub,
            LocalSet(2),
        ]);
    }
    c.extend([
        LocalGet(1),
        cast(array),
        LocalGet(2),
        ArrayGet(array),
        LocalSet(3),
    ]);
    // A listener on an earlier child may have reparented this one.
    field(l.classes.load_builtin(COMPONENT), PARENT, 3, c);
    c.extend([LocalGet(0), RefEq, If(E)]);
    c.extend([
        LocalGet(3),
        Call(virtual_call(
            COMPONENT,
            if add { "addNotify" } else { "removeNotify" },
            "()V",
            l,
        )?),
    ]);
    c.push(End);
    if add {
        c.extend([LocalGet(2), I32Const(1), I32Add, LocalSet(2)]);
    }
    c.extend([Br(0), End, End, End]);
    Ok(())
}

pub(super) fn peer<R: Read + Seek>(
    add: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let owner = l.classes.load_builtin(COMPONENT);
    if !add {
        children(false, l, c)?;
        canvas::direct::detach(owner, 0, c);
    }
    put(owner, 0, validation::STATE, I32Const(0), c);
    put(owner, 0, PEER, I32Const(i32::from(add)), c);
    let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD, ValType::I32];
    if let Some(display) = l.browser {
        window::registry::update_peers(display, l, c)?;
        locals.push(PAYLOAD);
    }
    routing::enabled(owner, 0, CHANGE, l, c);
    // JDK tests visibility up the ancestor chain independently of peers.
    // Even a repeated explicit addNotify/removeNotify sends a change.
    c.extend([If(E), LocalGet(0), LocalSet(3), Loop(E)]);
    field(owner, HIDDEN, 3, c);
    c.extend([LocalGet(4), I32Or, LocalSet(4)]);
    field(owner, PARENT, 3, c);
    c.extend([
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
        LocalGet(0),
        LocalGet(0),
        I32Const(1400),
        LocalGet(0),
    ]);
    c.push(LocalGet(0));
    c.push(Call(virtual_call(
        COMPONENT,
        "getParent",
        "()Ljava/awt/Container;",
        l,
    )?));
    c.extend([
        I64Const(2),
        I64Const(6),
        LocalGet(4),
        Select,
        StructNew(l.builtin_instance(Builtin::Desktop(HierarchyEvent))),
        Call(virtual_call(
            COMPONENT,
            "dispatchEvent",
            "(Ljava/awt/AWTEvent;)V",
            l,
        )?),
        End,
    ]);
    if add {
        children(true, l, c)?;
    }
    Ok(locals)
}

pub(super) fn showing<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let owner = l.classes.load_builtin(COMPONENT);
    field(owner, PEER, 0, c);
    c.extend([If(E), LocalGet(0), I32Const(1400), LocalGet(0)]);
    c.push(LocalGet(0));
    c.push(Call(virtual_call(
        COMPONENT,
        "getParent",
        "()Ljava/awt/Container;",
        l,
    )?));
    c.extend([I64Const(4), Call(dispatch(l)?), End]);
    Ok(())
}

// Plain Component and Container subclasses use lightweight peers. AWT
// controls keep their native-peer semantics even when presented as HTML.
pub(super) fn lightweight<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = l.classes.load_builtin(COMPONENT);
    field(owner, PEER, 0, c);
    // HeadlessToolkit uses the lightweight fallback even for Canvas and Panel.
    c.extend([
        Call(static_call(owner, ENVIRONMENT, "isHeadless", "()Z", l)?),
        I32Eqz,
        If(E),
    ]);
    for kind in [
        Canvas,
        Window,
        ScrollPane,
        Button,
        Label,
        Checkbox,
        Choice,
        AwtList,
        Scrollbar,
        TextComponent,
    ]
    .map(Builtin::Desktop)
    .into_iter()
    .chain([Builtin::Beans(beans::Class::Panel)])
    {
        let class = l.classes.load_builtin(kind);
        c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(class)),
            If(E),
            I32Const(0),
            Return,
            End,
        ]);
    }
    c.push(End);
    Ok(())
}

pub(super) fn opaque<R: Read + Seek>(
    window: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if window {
        c.extend([
            LocalGet(0),
            Call(virtual_call(
                COMPONENT,
                "getBackground",
                "()Ljava/awt/Color;",
                l,
            )?),
            LocalTee(1),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(1),
            Else,
            LocalGet(1),
            Call(virtual_call(color::CLASS, "getAlpha", "()I", l)?),
            I32Const(255),
            I32Eq,
            End,
        ]);
        return Ok(vec![PAYLOAD]);
    }
    field(l.classes.load_builtin(COMPONENT), PEER, 0, c);
    c.extend([
        If(BlockType::Result(ValType::I32)),
        LocalGet(0),
        Call(virtual_call(COMPONENT, "isLightweight", "()Z", l)?),
        I32Eqz,
        Else,
        I32Const(0),
        End,
    ]);
    Ok(vec![])
}
