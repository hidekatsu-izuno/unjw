//! The current cycle belongs to the application, even when callers use
//! different KeyboardFocusManager instances.
use super::*;

const ANCESTOR: &str = "()Ljava/awt/Container;";
const SET_ROOT: &str = "(Ljava/awt/Container;)V";

pub(super) fn slot<R: Read + Seek>(l: &mut Linker<R>) -> u32 {
    l.object_constant(CONTAINER, "currentFocusCycleRoot").index
}

pub(super) fn set<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let current = slot(l);
    c.extend([
        LocalGet(0),
        literal("currentFocusCycleRoot", l),
        GlobalGet(current),
        LocalGet(1),
        GlobalSet(current),
        LocalGet(1),
        Call(virtual_call_from(
            class,
            MANAGER,
            "firePropertyChange",
            property::OBJECT,
            l,
        )?),
    ]);
    Ok(())
}

pub(super) fn select<R: Read + Seek>(
    node: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = l.classes.load_builtin(COMPONENT);
    c.extend([
        Call(static_call(
            class,
            MANAGER,
            "getCurrentKeyboardFocusManager",
            "()Ljava/awt/KeyboardFocusManager;",
            l,
        )?),
        LocalGet(node),
        Call(virtual_call(
            MANAGER,
            "setGlobalCurrentFocusCycleRoot",
            SET_ROOT,
            l,
        )?),
    ]);
    Ok(())
}

// A focused nested root can belong to either cycle. Preserve an explicit
// choice made by up/down traversal when the browser confirms focus.
pub(super) fn gained<R: Read + Seek>(
    node: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let current = slot(l);
    let win = l.classes.load_builtin(Builtin::Desktop(Window));
    c.extend([
        Block(E),
        GlobalGet(current),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(node),
        GlobalGet(current),
        Call(virtual_call(
            COMPONENT,
            "isFocusCycleRoot",
            "(Ljava/awt/Container;)Z",
            l,
        )?),
        BrIf(1),
        End,
        LocalGet(node),
        Call(virtual_call(
            COMPONENT,
            "getFocusCycleRootAncestor",
            ANCESTOR,
            l,
        )?),
        LocalTee(tmp),
        RefIsNull,
        If(E),
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(win)),
        I32Eqz,
        BrIf(1),
        LocalGet(node),
        LocalSet(tmp),
        End,
    ]);
    select(tmp, l, c)?;
    c.push(End);
    Ok(())
}

pub(super) fn up<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let ancestor = virtual_call(COMPONENT, "getFocusCycleRootAncestor", ANCESTOR, l)?;
    let win = l.classes.load_builtin(Builtin::Desktop(Window));
    c.extend([
        LocalGet(0),
        LocalSet(1),
        Block(E),
        Loop(E),
        LocalGet(1),
        Call(ancestor),
        LocalTee(1),
        RefIsNull,
        BrIf(1),
        // A Window has no enclosing cycle. Use its default component below.
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(win)),
        BrIf(1),
    ]);
    for check in ["isShowing", "isFocusable", "isEnabled"] {
        c.extend([
            LocalGet(1),
            Call(virtual_call(COMPONENT, check, "()Z", l)?),
            I32Eqz,
            BrIf(0),
        ]);
    }
    c.extend([
        LocalGet(1),
        Call(ancestor),
        LocalTee(2),
        RefIsNull,
        If(E),
        LocalGet(1),
        LocalSet(2),
        End,
    ]);
    select(2, l, c)?;
    c.extend([
        LocalGet(1),
        Call(virtual_call(COMPONENT, "requestFocus", "()V", l)?),
        Return,
        End,
        End,
    ]);
    // At the top level return to the containing window's default control.
    let component = l.classes.load_builtin(COMPONENT);
    c.extend([
        LocalGet(0),
        LocalSet(1),
        Loop(E),
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(win)),
        If(E),
        LocalGet(1),
        Call(virtual_call(
            CONTAINER,
            "getFocusTraversalPolicy",
            GET_POLICY,
            l,
        )?),
        LocalGet(1),
        Call(virtual_call(POLICY_TYPE, "getDefaultComponent", EDGE, l)?),
        LocalTee(2),
        RefIsNull,
        If(E),
        Return,
        End,
    ]);
    select(1, l, c)?;
    c.extend([
        LocalGet(2),
        Call(virtual_call(COMPONENT, "requestFocus", "()V", l)?),
        Return,
        End,
    ]);
    field(component, PARENT, 1, c);
    c.extend([LocalTee(1), RefIsNull, I32Eqz, BrIf(0), End]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn manager<R: Read + Seek>(
    down: bool,
    explicit: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if !explicit {
        c.extend([
            LocalGet(0),
            Call(virtual_call(
                MANAGER,
                "getFocusOwner",
                "()Ljava/awt/Component;",
                l,
            )?),
            LocalSet(1),
        ]);
    }
    c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
    if !explicit {
        if down {
            let container = l.classes.load_builtin(CONTAINER);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(container)),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
        }
        let (name, desc) = if down {
            ("downFocusCycle", SET_ROOT)
        } else {
            ("upFocusCycle", "(Ljava/awt/Component;)V")
        };
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(virtual_call(MANAGER, name, desc, l)?),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    if down {
        c.extend([
            LocalGet(1),
            Call(virtual_call(CONTAINER, "isFocusCycleRoot", "()Z", l)?),
            If(E),
            LocalGet(1),
            Call(virtual_call(CONTAINER, "transferFocusDownCycle", "()V", l)?),
            End,
        ]);
    } else {
        c.extend([
            LocalGet(1),
            Call(virtual_call(COMPONENT, "transferFocusUpCycle", "()V", l)?),
        ]);
    }
    Ok(vec![])
}

// Install before notifying either side. A listener may query (or replace)
// the new manager. Clearing it allows the next lookup to create a fresh one.
pub(super) fn replace_manager<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let slot = l.object_constant(MANAGER, "currentFocusManager").index;
    let boolean = static_call(
        class,
        Builtin::Wrapper(Primitive::Boolean),
        "valueOf",
        "(Z)Ljava/lang/Boolean;",
        l,
    )?;
    let fire = virtual_call_from(class, MANAGER, "firePropertyChange", property::OBJECT, l)?;
    c.extend([
        Call(static_call(
            class,
            MANAGER,
            "getCurrentKeyboardFocusManager",
            "()Ljava/awt/KeyboardFocusManager;",
            l,
        )?),
        LocalSet(1),
        LocalGet(0),
        GlobalSet(slot),
    ]);
    if let Some(d) = l.browser {
        // Route traversal through Java even when the replacement uses the
        // standard key bindings but overrides the directional methods.
        c.extend([
            I32Const(1),
            GlobalSet(d.track_focus),
            I32Const(1),
            GlobalSet(d.custom_keys),
        ]);
    }
    for manager in [1, 0] {
        if manager == 0 {
            c.extend([LocalGet(0), RefIsNull, If(E), Return, End]);
        }
        c.extend([
            LocalGet(manager),
            literal("managingFocus", l),
            I32Const(manager as i32),
            Call(boolean),
            I32Const(1 - manager as i32),
            Call(boolean),
            Call(fire),
        ]);
    }
    Ok(vec![PAYLOAD])
}
