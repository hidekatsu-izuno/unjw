//! Keyboard focus belongs to one display. The DOM confirms focus changes
//! before Java callbacks observe the new owner.
use super::*;
use W::*;
mod cycle;
mod input;
mod traversal;
pub(super) use input::{receive, render};
pub(super) const LISTENERS: u32 = 45;
pub(super) const MODE: u32 = 46;
pub(super) const POLICY: u32 = 47;
pub(super) const ROOT: u32 = 48;
pub(super) const PROVIDER: u32 = 49;
pub(super) const TRAVERSAL_DISABLED: u32 = 89;
const E: BlockType = BlockType::Empty;
const CONTAINER: Builtin = Builtin::Desktop(Container);
const POLICY_TYPE: Builtin = Builtin::Desktop(FocusTraversalPolicy);
const MANAGER: Builtin = Builtin::Desktop(KeyboardFocusManager);
const GET_POLICY: &str = "()Ljava/awt/FocusTraversalPolicy;";
const EDGE: &str = "(Ljava/awt/Container;)Ljava/awt/Component;";
const STEP: &str = "(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    New(u32),
    Has,
    Showing,
    Displayable,
    Focusable(bool),
    TraversalEnabled(bool),
    InCycle(bool),
    FocusableWindow,
    Request(bool, bool),
    Cause,
    Move(bool),
    Ancestor,
    Down,
    Up,
    ManagerCycle(bool, bool),
    CurrentRoot(bool),
    SetRoot,
    Root,
    PolicySet,
    Policy,
    WindowOwner,
    Recent,
    Manager,
    SetManager,
    Owner,
    Window,
    Default,
    SetDefault,
    ManagerMove(bool, bool),
    Initial,
    Accept(bool),
    DefaultItem,
    Order(bool, bool),
}
fn owner<R: Read + Seek>(l: &Linker<R>) -> W<'static> {
    l.browser.map_or(NIL, |d| GlobalGet(d.focus))
}
pub(super) fn root(class: u32, node: u32, window: u32, c: &mut Vec<W<'static>>) {
    field(class, ROOT, node, c);
    c.extend([
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(window)),
        I32Or,
    ]);
}
fn require<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalArgumentException),
    ));
    c.push(End);
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let component = l.classes.load_builtin(COMPONENT);
        let window = l.classes.load_builtin(Builtin::Desktop(Window));
        match self {
            Self::New(count) => {
                c.extend([LocalGet(1), RefIsNull]);
                require(l, c);
                for i in 0..count {
                    put(class, 0, i, LocalGet(i + 1), c);
                }
            }
            Self::Cause => {
                field(class, 4, 0, c);
                c.extend([RefIsNull, If(BlockType::Result(PAYLOAD))]);
                enum_constant(FocusCause, "UNKNOWN", l, c);
                c.push(Else);
                field(class, 4, 0, c);
                c.push(End);
            }
            Self::Displayable => field(component, hierarchy::PEER, 0, c),
            Self::Showing => {
                c.extend([LocalGet(0), LocalSet(1), Loop(E)]);
                field(component, HIDDEN, 1, c);
                field(component, hierarchy::PEER, 1, c);
                c.extend([I32Eqz, I32Or, If(E), I32Const(0), Return, End]);
                field(component, PARENT, 1, c);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, BrIf(0), End, I32Const(1)]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Has => c.extend([LocalGet(0), owner(l), RefEq]),
            Self::TraversalEnabled(set) => {
                if set {
                    c.extend([LocalGet(0), literal("focusTraversalKeysEnabled", l)]);
                }
                // A freshly allocated component enables traversal by default.
                field(component, TRAVERSAL_DISABLED, 0, c);
                c.push(I32Eqz);
                if set {
                    c.extend([
                        LocalGet(0),
                        cast(component),
                        LocalGet(1),
                        I32Eqz,
                        store(component, TRAVERSAL_DISABLED),
                        LocalGet(1),
                        Call(virtual_call_from(
                            class, COMPONENT, "firePropertyChange", property::BOOL, l,
                        )?),
                    ]);
                }
            }
            Self::InCycle(container) => {
                // A nested root belongs both to its own cycle and its parent's.
                if container {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        RefEq,
                        If(E),
                        LocalGet(0),
                        Call(virtual_call(CONTAINER, "isFocusCycleRoot", "()Z", l)?),
                        If(E),
                        I32Const(1),
                        Return,
                        End,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(
                        COMPONENT, "getFocusCycleRootAncestor", "()Ljava/awt/Container;", l,
                    )?),
                    LocalGet(1),
                    RefEq,
                ]);
            }
            Self::Focusable(true) => {
                c.extend([LocalGet(0), literal("focusable", l)]);
                field(class, MODE, 0, c);
                c.extend([
                    I32Const(2), I32Ne,
                    LocalGet(0),
                    cast(class),
                    I32Const(1),
                    I32Const(2),
                    LocalGet(1),
                    Select,
                    store(class, MODE),
                    LocalGet(1),
                    Call(virtual_call_from(class, COMPONENT, "firePropertyChange", property::BOOL, l)?),
                ]);
                if let Some(d) = l.browser {
                    c.extend([I32Const(1), GlobalSet(d.track_focus)]);
                }
            }
            Self::Focusable(false) => {
                field(class, MODE, 0, c);
                c.extend([I32Const(2), I32Ne]);
            }
            Self::FocusableWindow => {
                let win = Builtin::Desktop(Window);
                let frame = l.classes.load_builtin(Builtin::Desktop(Frame));
                let dialog = l.classes.load_builtin(Builtin::Desktop(Dialog));
                let decorated = |node| {
                    [
                        LocalGet(node),
                        RefTestNonNull(HeapType::Concrete(frame)),
                        LocalGet(node),
                        RefTestNonNull(HeapType::Concrete(dialog)),
                        I32Or,
                    ]
                };
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(win, "getFocusableWindowState", "()Z", l)?),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
                c.extend(decorated(0));
                c.extend([
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(0),
                    Call(virtual_call(
                        CONTAINER,
                        "getFocusTraversalPolicy",
                        GET_POLICY,
                        l,
                    )?),
                    LocalGet(0),
                    Call(virtual_call(POLICY_TYPE, "getDefaultComponent", EDGE, l)?),
                    RefIsNull,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    Call(virtual_call(win, "getOwner", "()Ljava/awt/Window;", l)?),
                    LocalTee(1),
                    RefIsNull,
                    BrIf(1),
                ]);
                c.extend(decorated(1));
                c.extend([
                    I32Eqz,
                    BrIf(0),
                    LocalGet(1),
                    Call(virtual_call(COMPONENT, "isShowing", "()Z", l)?),
                    Return,
                    End,
                    End,
                    I32Const(0),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Request(result, with_cause) => {
                if let Some(d) = l.browser {
                    c.extend([
                        LocalGet(0),
                        Call(virtual_call(COMPONENT, "isFocusable", "()Z", l)?),
                        I32Eqz,
                        If(E),
                    ]);
                    if result {
                        c.push(I32Const(0));
                    }
                    c.extend([Return, End]);
                    // Keep the supplied cause until the browser confirms the transfer.
                    if with_cause {
                        c.extend([LocalGet(1), LocalSet(2)]);
                    }
                    c.extend([LocalGet(0), LocalSet(1), Block(E), Loop(E)]);
                    field(component, HIDDEN, 1, c);
                    field(component, DISABLED, 1, c);
                    c.extend([
                        I32Or,
                        BrIf(1),
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(window)),
                        If(E),
                    ]);
                    field(window, frame::STATE, 1, c);
                    c.extend([
                        I32Const(1),
                        I32And,
                        BrIf(2),
                        LocalGet(1),
                        Call(virtual_call(Builtin::Desktop(Window), "isFocusableWindow", "()Z", l)?),
                        I32Eqz,
                        BrIf(2),
                        End,
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(window)),
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(APPLET))),
                        I32Or,
                        If(E),
                        LocalGet(0),
                        GlobalSet(d.request_focus),
                        LocalGet(0),
                        GlobalSet(d.focus_target),
                        if with_cause { LocalGet(2) } else { NIL },
                        GlobalSet(d.focus_cause),
                        I32Const(0),
                        GlobalSet(d.restoring_focus),
                        I32Const(1),
                        GlobalSet(d.track_focus),
                    ]);
                    if result {
                        c.push(I32Const(1));
                    }
                    c.extend([Return, End]);
                    field(component, PARENT, 1, c);
                    c.extend([LocalTee(1), RefIsNull, I32Eqz, BrIf(0), End, End]);
                }
                if result {
                    c.push(I32Const(0));
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::SetManager => return cycle::replace_manager(class, l, c),
            Self::Manager => {
                let slot = l.object_constant(MANAGER, "currentFocusManager").index;
                c.extend([
                    GlobalGet(slot),
                    RefIsNull,
                    If(E),
                    StructNewDefault(
                        l.builtin_instance(Builtin::Desktop(DefaultKeyboardFocusManager)),
                    ),
                    GlobalSet(slot),
                    End,
                    GlobalGet(slot),
                ]);
            }
            Self::Owner => c.push(owner(l)),
            Self::Window | Self::WindowOwner => {
                c.extend([
                    owner(l),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(1),
                ]);
                if matches!(self, Self::Window) {
                    c.extend([
                        RefTestNonNull(HeapType::Concrete(window)),
                        If(E),
                        LocalGet(1),
                    ]);
                } else {
                    c.extend([LocalGet(0), RefEq, If(E), owner(l)]);
                }
                c.extend([Return, End]);
                field(component, PARENT, 1, c);
                c.extend([LocalSet(1), Br(0), End, End, NIL]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Default => {
                field(class, 0, 0, c);
                c.extend([RefIsNull, If(E)]);
                put(
                    class,
                    0,
                    0,
                    StructNewDefault(
                        l.builtin_instance(Builtin::Desktop(DefaultFocusTraversalPolicy)),
                    ),
                    c,
                );
                c.push(End);
                field(class, 0, 0, c);
            }
            Self::SetDefault => {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("default focus traversal policy cannot be null", l),
                    c,
                );
                c.extend([End, LocalGet(0), literal("defaultFocusTraversalPolicy", l),
                    LocalGet(0), Call(virtual_call(MANAGER, "getDefaultFocusTraversalPolicy", GET_POLICY, l)?)]);
                put(class, 0, 0, LocalGet(1), c);
                if let Some(d) = l.browser {
                    c.extend([I32Const(1), GlobalSet(d.track_focus), I32Const(1), GlobalSet(d.custom_keys)]);
                }
                c.extend([LocalGet(1), Call(virtual_call_from(
                    class, MANAGER, "firePropertyChange", property::OBJECT, l,
                )?)]);
            }
            Self::Root => root(component, 0, window, c),
            Self::Ancestor => {
                c.extend([LocalGet(0), LocalSet(1), Block(E), Loop(E)]);
                field(component, PARENT, 1, c);
                c.extend([LocalTee(1), RefIsNull, BrIf(1)]);
                root(component, 1, window, c);
                c.extend([I32Eqz, BrIf(0), End, End, LocalGet(1)]);
                return Ok(vec![PAYLOAD]);
            }
            Self::PolicySet => {
                field(class, POLICY, 0, c);
                c.extend([RefIsNull, I32Eqz]);
            }
            Self::Policy => {
                root(component, 0, window, c);
                field(class, PROVIDER, 0, c);
                c.extend([
                    I32Or,
                    I32Eqz,
                    If(E),
                    NIL,
                    Return,
                    End,
                    LocalGet(0),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                ]);
                field(component, POLICY, 1, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(1),
                    Call(virtual_call(
                        COMPONENT,
                        "getFocusCycleRootAncestor",
                        "()Ljava/awt/Container;",
                        l,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    BrIf(0),
                    End,
                    End,
                    Call(static_call(
                        class,
                        MANAGER,
                        "getCurrentKeyboardFocusManager",
                        "()Ljava/awt/KeyboardFocusManager;",
                        l,
                    )?),
                    Call(virtual_call(
                        MANAGER,
                        "getDefaultFocusTraversalPolicy",
                        GET_POLICY,
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Recent => {
                if let Some(d) = l.browser {
                    c.extend([I32Const(1), GlobalSet(d.track_focus)]);
                }
                let win = Builtin::Desktop(Window);
                field(window, window::RECENT, 0, c);
                // Reparenting can leave the remembered control in another window.
                c.extend([
                    LocalTee(1),
                    LocalSet(2),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(2),
                    LocalGet(0),
                    RefEq,
                    If(E),
                    LocalGet(1),
                    Return,
                    End,
                ]);
                field(component, PARENT, 2, c);
                c.extend([LocalSet(2), Br(0), End, End]);
                put(window, 0, window::RECENT, NIL, c);
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(win, "isFocusableWindow", "()Z", l)?),
                    I32Eqz,
                    If(E),
                    NIL,
                    Return,
                    End,
                    LocalGet(0),
                    Call(virtual_call(
                        CONTAINER,
                        "getFocusTraversalPolicy",
                        GET_POLICY,
                        l,
                    )?),
                    LocalGet(0),
                    Call(virtual_call(
                        POLICY_TYPE,
                        "getInitialComponent",
                        "(Ljava/awt/Window;)Ljava/awt/Component;",
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Initial => {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("window cannot be equal to null.", l),
                    c,
                );
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call(POLICY_TYPE, "getDefaultComponent", EDGE, l)?),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    LocalGet(1),
                    Call(virtual_call(
                        Builtin::Desktop(Window),
                        "isFocusableWindow",
                        "()Z",
                        l,
                    )?),
                    If(E),
                    LocalGet(1),
                    Return,
                    End,
                    End,
                    LocalGet(2),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::CurrentRoot(_) => c.push(GlobalGet(cycle::slot(l))),
            Self::SetRoot => cycle::set(class, l, c)?,
            Self::Up => return cycle::up(l, c),
            Self::ManagerCycle(down, explicit) => return cycle::manager(down, explicit, l, c),
            Self::ManagerMove(back, explicit) => {
                if !explicit {
                    c.extend([
                        LocalGet(0),
                        Call(virtual_call(MANAGER, "getFocusOwner", "()Ljava/awt/Component;", l)?),
                        LocalTee(1), RefIsNull, If(E), Return, End,
                        LocalGet(0), LocalGet(1),
                        Call(virtual_call(MANAGER, if back { "focusPreviousComponent" } else { "focusNextComponent" },
                            "(Ljava/awt/Component;)V", l)?),
                    ]);
                    return Ok(vec![PAYLOAD]);
                }
                c.extend([
                    LocalGet(1), RefIsNull, If(E), Return, End,
                    LocalGet(1),
                    Call(virtual_call(COMPONENT, if back { "transferFocusBackward" } else { "transferFocus" }, "()V", l)?),
                ]);
            }
            Self::Down | Self::Move(_) => {
                if matches!(self, Self::Down) {
                    c.extend([
                        LocalGet(0), Call(virtual_call(CONTAINER, "isFocusCycleRoot", "()Z", l)?),
                        I32Eqz, If(E), Return, End,
                    ]);
                    cycle::select(0, l, c)?;
                    c.push(LocalGet(0));
                } else {
                    c.extend([
                        LocalGet(0),
                        GlobalGet(cycle::slot(l)),
                        RefEq,
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(0),
                        Else,
                        LocalGet(0),
                        Call(virtual_call(
                            COMPONENT,
                            "getFocusCycleRootAncestor",
                            "()Ljava/awt/Container;",
                            l,
                        )?),
                        End,
                    ]);
                }
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    Call(virtual_call(
                        CONTAINER,
                        "getFocusTraversalPolicy",
                        GET_POLICY,
                        l,
                    )?),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                ]);
                if let Self::Move(back) = self {
                    c.extend([
                        LocalGet(0),
                        Call(virtual_call(
                            POLICY_TYPE,
                            if back {
                                "getComponentBefore"
                            } else {
                                "getComponentAfter"
                            },
                            STEP,
                            l,
                        )?),
                    ]);
                } else {
                    c.push(Call(virtual_call(
                        POLICY_TYPE,
                        "getDefaultComponent",
                        EDGE,
                        l,
                    )?));
                }
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Call(virtual_call(COMPONENT, "requestFocusInWindow", "()Z", l)?),
                    Drop,
                    End,
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Accept(default) => return traversal::accept(default, l, c),
            Self::DefaultItem => c.extend([
                LocalGet(0), LocalGet(1),
                Call(virtual_call(POLICY_TYPE, "getFirstComponent", EDGE, l)?),
            ]),
            Self::Order(back, step) => return traversal::emit(back, step, l, c),
        }
        Ok(vec![])
    }
}

// Native Tab order is sufficient unless an active root or provider has
// changed traversal. Recompute after reparenting or disabling providers.
pub(super) fn scan(d: display::Display, class: u32, node: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        I32Const(0),
        GlobalSet(d.custom_order),
        GlobalGet(d.track_focus),
        If(E),
        GlobalGet(d.roots),
        LocalSet(node),
        Block(E),
        Loop(E),
        LocalGet(node),
        RefIsNull,
        BrIf(1),
    ]);
    field(class, PROVIDER, node, c);
    field(class, ROOT, node, c);
    c.push(I32Or);
    field(class, PARENT, node, c);
    c.extend([RefIsNull, I32Or]);
    field(class, POLICY, node, c);
    c.extend([
        RefIsNull,
        I32Eqz,
        I32And,
    ]);
    // Native Tab order does not wrap at nested cycle boundaries.
    field(class, ROOT, node, c);
    c.extend([
        I32Or,
        If(E),
        I32Const(1),
        GlobalSet(d.custom_order),
        Br(2),
        End,
    ]);
    field(class, FIRST, node, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(class, FIRST, node, c);
    c.extend([LocalSet(node), Br(1), End]);
    traversal::advance(class, node, None, c);
    c.extend([Br(0), End, End, End]);
}
