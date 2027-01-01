//! Server-side window lifecycle. Modal setVisible enters the same Wasm
//! event loop as the launcher, keeping the caller's Java stack suspended.
pub(super) mod registry;
use super::*;
use W::*;
const E: BlockType = BlockType::Empty;
const WIN: Builtin = Builtin::Desktop(Window);
pub(super) const FOCUS: u32 = OWNER + 9;
const DISPOSING: u32 = OWNER + 10;
pub(super) const BARE: u32 = OWNER + 11;
pub(super) const OPACITY: u32 = OWNER + 12;
const SHOW_WITH_OWNER: u32 = OWNER + 13;
pub(super) const ALWAYS_ON_TOP: u32 = OWNER + 14;
const TYPE: u32 = OWNER + 15;
pub(super) const PLATFORM: u32 = OWNER + 16;
pub(super) const FOCUSABLE: u32 = icons::PIXELS + 1;
pub(super) const AUTO_REQUEST: u32 = FOCUSABLE + 1;
pub(super) const RECENT: u32 = AUTO_REQUEST + 1;
pub(super) const LAST_CHILD: u32 = RECENT + 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Filter {
    All,
    Frames,
    Owned,
    Ownerless,
}

pub(super) const OWNER: u32 = FIELDS.len() as u32;
pub(super) const LISTENERS: u32 = OWNER + 1;
pub(super) const FIXED: u32 = OWNER + 2;
const OPENED: u32 = OWNER + 3;
pub(super) const RANK: u32 = OWNER + 4;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Mode {
    Absent,
    Boolean,
    Type,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    Init(bool, Mode),
    Configured(Class, &'static str, u32),
    GetModality,
    SetModality,
    GetExclusion,
    AddNotify,
    Pack,
    Minimum,
    Reshape,
    Platform,
    GetType,
    SetType,
    Decorate,
    Opacity,
    List(Filter),
    Order(bool),
    AlwaysOnTop,
    IsAlwaysOnTop,
    Active(bool),
    Focused,
    Show,
    Hide,
    Dispose,
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::List(filter) => return registry::list(filter, l, c),
            Self::IsAlwaysOnTop => field(class, ALWAYS_ON_TOP, 0, c),
            Self::AlwaysOnTop => {
                field(class, ALWAYS_ON_TOP, 0, c);
                c.extend([LocalGet(1), I32Ne, If(E)]);
                put(class, 0, ALWAYS_ON_TOP, LocalGet(1), c);
                field(class, HIDDEN, 0, c);
                c.extend([I32Eqz, If(E)]);
                let locals = order(Some(true), false, 2, l, c)?;
                c.extend([
                    End,
                    LocalGet(0),
                    literal("alwaysOnTop", l),
                    LocalGet(1),
                    I32Eqz,
                    LocalGet(1),
                    Call(virtual_call_from(
                        class,
                        COMPONENT,
                        "firePropertyChange",
                        property::BOOL,
                        l,
                    )?),
                    End,
                ]);
                // Reapply even if this owner was unchanged. A child can
                // independently have left the top group through toBack().
                owned(ChildAction::AlwaysOnTop, 2, l, c)?;
                return Ok(locals);
            }
            Self::Order(front) => {
                if !front {
                    field(class, ALWAYS_ON_TOP, 0, c);
                    c.extend([
                        If(E),
                        LocalGet(0),
                        I32Const(0),
                        Call(virtual_call(WIN, "setAlwaysOnTop", "(Z)V", l)?),
                        End,
                    ]);
                }
                field(class, HIDDEN, 0, c);
                c.extend([If(E), Return, End]);
                return order(Some(front), true, 1, l, c);
            }
            Self::Focused => {
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(
                        WIN,
                        "getFocusOwner",
                        "()Ljava/awt/Component;",
                        l,
                    )?),
                    RefIsNull,
                    I32Eqz,
                ]);
            }
            Self::Active(manager) => {
                c.push(l.browser.map_or(NIL, |d| GlobalGet(d.active)));
                if !manager {
                    c.extend([LocalGet(0), RefEq]);
                }
            }
            Self::GetModality => {
                field(class, CHECKED, 0, c);
                c.push(If(BlockType::Result(PAYLOAD)));
                enum_constant(ModalityType, "APPLICATION_MODAL", l, c);
                c.push(Else);
                enum_constant(ModalityType, "MODELESS", l, c);
                c.push(End);
            }
            Self::SetModality => set_modality(class, 1, l, c),
            // HTML modal dialogs block all other windows in the session.
            Self::GetExclusion => enum_constant(ModalExclusionType, "NO_EXCLUDE", l, c),
            Self::Platform => {
                c.extend([
                    LocalGet(1),
                    If(E),
                    LocalGet(0),
                    Call(virtual_call(COMPONENT, "isShowing", "()Z", l)?),
                ]);
                invalid_state("The window is showing on screen.", l, c);
                c.push(End);
                put(class, 0, PLATFORM, LocalGet(1), c);
            }
            Self::GetType => {
                field(class, TYPE, 0, c);
                c.extend([RefIsNull, If(BlockType::Result(PAYLOAD))]);
                enum_constant(WindowType, "NORMAL", l, c);
                c.push(Else);
                field(class, TYPE, 0, c);
                c.push(End);
            }
            Self::SetType => {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("type should not be null.", l),
                    c,
                );
                c.push(End);
                field(class, hierarchy::PEER, 0, c);
                invalid_state("The window is displayable.", l, c);
                put(class, 0, TYPE, LocalGet(1), c);
            }
            Self::Decorate => {
                let dialog = class == l.classes.load_builtin(Builtin::Desktop(Dialog));
                field(class, hierarchy::PEER, 0, c);
                invalid_state(
                    if dialog {
                        "The dialog is displayable."
                    } else {
                        "The frame is displayable."
                    },
                    l,
                    c,
                );
                field(class, OPACITY, 0, c);
                c.extend([F32Const(1f32.into()), F32Lt, LocalGet(1), I32Eqz, I32And]);
                invalid_state(
                    if dialog {
                        "The dialog is not opaque"
                    } else {
                        "The frame is not opaque"
                    },
                    l,
                    c,
                );
                put(class, 0, BARE, LocalGet(1), c);
            }
            Self::Opacity => {
                field(class, BARE, 0, c);
                c.extend([I32Eqz, LocalGet(1), F32Const(1f32.into()), F32Lt, I32And]);
                invalid_state(
                    if class == l.classes.load_builtin(Builtin::Desktop(Dialog)) {
                        "The dialog is decorated"
                    } else {
                        "The frame is decorated"
                    },
                    l,
                    c,
                );
                c.extend([
                    LocalGet(1),
                    F32Const(0f32.into()),
                    F32Lt,
                    LocalGet(1),
                    F32Const(1f32.into()),
                    F32Gt,
                    I32Or,
                    If(E),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal(
                        "The value of opacity should be in the range [0.0f .. 1.0f].",
                        l,
                    ),
                    c,
                );
                c.push(End);
                put(class, 0, OPACITY, LocalGet(1), c);
            }
            Self::Configured(owner, descriptor, arg) => {
                // Reject non-screen devices before registering a browser root.
                // Headless execution must fail without consulting the device.
                c.extend([
                    Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                    If(E),
                ]);
                c.extend(exceptions::throw_new(l.exception(HEADLESS)));
                c.extend([End, LocalGet(arg), RefIsNull, I32Eqz, If(E), LocalGet(arg)]);
                c.push(Call(virtual_call(
                    Builtin::Desktop(GraphicsConfiguration),
                    "getDevice",
                    "()Ljava/awt/GraphicsDevice;",
                    l,
                )?));
                c.extend([
                    Call(virtual_call(Builtin::Desktop(GraphicsDevice), "getType", "()I", l)?),
                    If(E),
                ]);
                c.extend(exceptions::throw_new(l.exception(Builtin::IllegalArgumentException)));
                c.extend([End, End]);
                let (_, init) = crate::wasm::bytecode::collections::constructor(
                    class, Builtin::Desktop(owner), descriptor, l,
                )?;
                c.extend((0..arg).map(LocalGet));
                c.push(Call(init));
                put(class, 0, GRAPHICS_CONFIG, LocalGet(arg), c);
            }
            Self::Init(title, modal) => {
                Method::Init(false, false).emit(class, l, c)?;
                window_defaults(class, l, c)?;
                put(class, 0, OWNER, W::LocalGet(1), c);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    cast(class),
                ]);
                field(l.classes.load_builtin(WIN), ALWAYS_ON_TOP, 1, c);
                c.extend([store(class, ALWAYS_ON_TOP), End]);
                put(class, 0, OPACITY, F32Const(1f32.into()), c);
                if class == l.classes.load_builtin(WIN) {
                    put(class, 0, BARE, I32Const(1), c);
                    put(class, 0, FIXED, I32Const(1), c);
                }
                if title {
                    put(class, 0, TEXT, W::LocalGet(2), c);
                }
                let arg = if title { 3 } else { 2 };
                match modal {
                    Mode::Absent => {}
                    Mode::Boolean => put(class, 0, CHECKED, LocalGet(arg), c),
                    Mode::Type => set_modality(class, arg, l, c),
                }
                put(class, 0, HIDDEN, W::I32Const(1), c);
                put(
                    class,
                    0,
                    LAYOUT,
                    W::StructNewDefault(l.builtin_instance(Builtin::Desktop(BorderLayout))),
                    c,
                );
                if let Some(d) = l.browser {
                    let first = arg + u32::from(!matches!(modal, Mode::Absent));
                    return registry::register(d, first, l, c);
                }
            }
            Self::AddNotify => {
                // A window can have a hidden owner. Install its peer first.
                field(class, OWNER, 0, c);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
                realize(1, l, c)?;
                c.push(End);
                return hierarchy::peer(true, l, c);
            }
            Self::Minimum => {
                Property::Set(MINIMUM, "minimumSize").emit(class, l, c)?;
                // Listeners may have changed or cleared the minimum.
                field(class, MINIMUM, 0, c);
                c.extend([LocalTee(1), RefIsNull, If(E), Return, End]);
                for axis in [WIDTH, HEIGHT] {
                    geometry::value(0, axis, l, c);
                    c.push(LocalSet(2 + axis - WIDTH));
                }
                enforce_minimum(1, 2, l, c);
                events::changed(0, WIDTH, 2, |i, c| c.push(LocalGet(2 + i)), l, c);
                c.extend([
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(3),
                    Call(virtual_call(COMPONENT, "setSize", "(II)V", l)?),
                    End,
                ]);
                return Ok(vec![ValType::I32; 2]);
            }
            Self::Reshape => {
                // Clamp before Component.reshape compares bounds and emits events.
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(COMPONENT, "isMinimumSizeSet", "()Z", l)?),
                    If(E),
                    LocalGet(0),
                    Call(virtual_call(COMPONENT, "getMinimumSize", "()Ljava/awt/Dimension;", l)?),
                    LocalSet(6),
                ]);
                enforce_minimum(6, 3, l, c);
                c.push(End);
                let mut locals = EventOp::Reshape.emit(class, l, c)?;
                locals.push(PAYLOAD);
                return Ok(locals);
            }
            Self::Pack => {
                realize(0, l, c)?;
                // With no explicit size the HTML container uses its content size.
                for axis in [WIDTH, HEIGHT] {
                    put(class, 0, axis, W::I32Const(0), c);
                }
                validation::tree(0, l, c)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Show => {
                field(class, HIDDEN, 0, c);
                c.extend([
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    Call(virtual_call(WIN, "toFront", "()V", l)?),
                    Return,
                    End,
                ]);
                realize(0, l, c)?;
                put(class, 0, HIDDEN, W::I32Const(0), c);
                // Reuse the first reference and two integer locals of order().
                place(class, 1, 6, 7, l, c)?;
                validation::tree(0, l, c)?;
                events::visibility(true, l, c)?;
                let locals = order(Some(true), true, 1, l, c)?;
                owned(ChildAction::Restore, 1, l, c)?;
                field(class, OPENED, 0, c);
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                put(class, 0, OPENED, W::I32Const(1), c);
                dispatch(0, 200, l, c)?;
                c.push(W::End);
                if l.browser.is_some() {
                    // Restore all sibling dialogs before waiting on a modal
                    // child. Otherwise the first modal blocks the next show.
                    field(class, CHECKED, 0, c);
                    field(class, SHOW_WITH_OWNER, 0, c);
                    c.extend([I32Const(2), I32Ne, I32And]);
                    field(class, HIDDEN, 0, c);
                    c.extend([
                        W::I32Eqz,
                        W::I32And,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::I32Const(0),
                        W::Call(l.browser_loop()),
                        W::End,
                    ]);
                }
                return Ok(locals);
            }
            Self::Hide => {
                owned(ChildAction::Hide, 1, l, c)?;
                hide(class, l, c)?;
                return order(None, true, 1, l, c);
            }
            Self::Dispose => {
                put(class, 0, SHOW_WITH_OWNER, I32Const(0), c);
                field(class, hierarchy::PEER, 0, c);
                c.extend([I32Eqz, If(E), Return, End]);
                field(class, DISPOSING, 0, c);
                c.extend([If(E), Return, End]);
                put(class, 0, DISPOSING, I32Const(1), c);
                owned(ChildAction::Dispose, 1, l, c)?;
                hide(class, l, c)?;
                c.extend([LocalGet(0), Call(virtual_call(COMPONENT, "removeNotify", "()V", l)?)]);
                put(class, 0, DISPOSING, I32Const(0), c);
                let locals = order(None, true, 1, l, c)?;
                field(class, OPENED, 0, c);
                c.push(W::If(BlockType::Empty));
                put(class, 0, OPENED, W::I32Const(0), c);
                dispatch(0, 202, l, c)?;
                c.push(W::End);
                return Ok(locals);
            }
        }
        Ok(vec![])
    }
}

enum ChildAction {
    AlwaysOnTop,
    Hide,
    Restore,
    Dispose,
}

// Take a snapshot before invoking child callbacks. Children added from a
// listener are outside this pass. The temporaries are shared with order().
fn owned<R: Read + Seek>(
    action: ChildAction,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (list, node, index) = (base, base + 1, base + 5);
    let win = l.classes.load_builtin(WIN);
    let array = l.classes.load("[Ljava/awt/Window;")?;
    c.extend([
        LocalGet(0),
        Call(virtual_call(
            WIN,
            "getOwnedWindows",
            "()[Ljava/awt/Window;",
            l,
        )?),
        LocalSet(list),
        I32Const(0),
        LocalSet(index),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(list),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(list),
        cast(array),
        LocalGet(index),
        ArrayGet(array),
        LocalSet(node),
    ]);
    match action {
        ChildAction::AlwaysOnTop => c.extend([
            LocalGet(node),
            LocalGet(1),
            Call(virtual_call(WIN, "setAlwaysOnTop", "(Z)V", l)?),
        ]),
        ChildAction::Dispose => c.extend([
            LocalGet(node),
            Call(virtual_call(WIN, "dispose", "()V", l)?),
        ]),
        ChildAction::Hide | ChildAction::Restore => {
            let show = matches!(action, ChildAction::Restore);
            if show {
                field(win, SHOW_WITH_OWNER, node, c);
            } else {
                field(win, HIDDEN, node, c);
                c.push(I32Eqz);
            }
            c.push(If(E));
            put(win, node, SHOW_WITH_OWNER, I32Const(if show { 2 } else { 1 }), c);
            c.extend([
                LocalGet(node),
                I32Const(i32::from(show)),
                Call(virtual_call(WIN, "setVisible", "(Z)V", l)?),
                End,
            ]);
        }
    }
    c.extend([
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
    ]);
    if matches!(action, ChildAction::Restore) {
        // The last shown modal is the first to take input. Callbacks may
        // already have hidden or disposed another child in this snapshot.
        c.extend([
            Block(E), Loop(E), LocalGet(index), I32Eqz, BrIf(1),
            LocalGet(list), cast(array), LocalGet(index), I32Const(1), I32Sub,
            LocalTee(index), ArrayGet(array), LocalSet(node),
        ]);
        field(win, SHOW_WITH_OWNER, node, c);
        c.extend([I32Const(2), I32Ne, BrIf(0)]);
        put(win, node, SHOW_WITH_OWNER, I32Const(0), c);
        if l.browser.is_some() {
            field(win, CHECKED, node, c);
            field(win, HIDDEN, node, c);
            c.extend([I32Eqz, I32And, If(E), LocalGet(node),
                I32Const(0), Call(l.browser_loop()), End]);
        }
        c.extend([Br(0), End, End]);
    }
    Ok(())
}

// Only APPLICATION_MODAL is supported. Null and unsupported modes
// fall back to MODELESS as in Dialog.setModalityType.
fn set_modality<R: Read + Seek>(class: u32, arg: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([LocalGet(0), cast(class), LocalGet(arg)]);
    enum_constant(ModalityType, "APPLICATION_MODAL", l, c);
    c.extend([RefEq, store(class, CHECKED)]);
}

fn invalid_state<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    exceptions::throw_new_with_message(
        l.exception(Builtin::Desktop(IllegalComponentStateException)),
        literal(message, l),
        c,
    );
    c.push(End);
}

// Capture the property once for the session, shared by all window classes.
pub(super) fn window_defaults<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    put(class, 0, FOCUSABLE, I32Const(1), c);
    put(class, 0, AUTO_REQUEST, I32Const(1), c);
    // The manager's default applies to newly created top-level windows.
    // Existing windows keep their policy when the manager changes it.
    let manager = Builtin::Desktop(KeyboardFocusManager);
    c.extend([
        LocalGet(0),
        cast(class),
        Call(static_call(
            class,
            manager,
            "getCurrentKeyboardFocusManager",
            "()Ljava/awt/KeyboardFocusManager;",
            l,
        )?),
        Call(virtual_call(
            manager,
            "getDefaultFocusTraversalPolicy",
            "()Ljava/awt/FocusTraversalPolicy;",
            l,
        )?),
        store(class, focus::POLICY),
    ]);
    let cache = l.object_constant(WIN, "locationByPlatformProp").index;
    c.extend([
        GlobalGet(cache),
        RefIsNull,
        If(E),
        literal("true", l),
        literal("java.awt.Window.locationByPlatform", l),
        Call(static_call(class, Builtin::System, "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", l)?),
        Call(virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?),
        RefI31,
        GlobalSet(cache),
        End,
        LocalGet(0),
        cast(class),
        GlobalGet(cache),
        RefCastNonNull(HeapType::I31),
        I31GetU,
        store(class, PLATFORM),
    ]);
    Ok(())
}

// Start at the viewport origin and cascade by one title bar per visible
// window. Wrap after eight positions or when the requested size won't fit.
fn place<R: Read + Seek>(
    class: u32,
    node: u32,
    offset: u32,
    flags: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let Some(display) = l.browser else { return Ok(()) };
    let component = l.classes.load_builtin(COMPONENT);
    field(class, PLATFORM, 0, c);
    c.push(If(E));
    put(class, 0, PLATFORM, I32Const(0), c);
    c.extend([
        I32Const(0), LocalSet(offset),
        GlobalGet(display.roots), LocalSet(node),
        Block(E), Loop(E),
        LocalGet(node), RefIsNull, BrIf(1),
        LocalGet(node), RefTestNonNull(HeapType::Concrete(class)),
        LocalGet(node), LocalGet(0), RefEq, I32Eqz, I32And, If(E),
    ]);
    field(class, HIDDEN, node, c);
    c.extend([I32Eqz, LocalGet(offset), I32Add, LocalSet(offset), End]);
    field(component, NEXT, node, c);
    c.extend([
        LocalSet(node), Br(0), End, End,
        LocalGet(offset), I32Const(7), I32And, I32Const(24), I32Mul,
        LocalTee(offset), If(E),
        LocalGet(0), Call(virtual_call(COMPONENT, "getToolkit", "()Ljava/awt/Toolkit;", l)?),
        Call(virtual_call(Builtin::Desktop(Toolkit), "getScreenSize", "()Ljava/awt/Dimension;", l)?),
        LocalSet(node),
    ]);
    let dim = l.classes.load_builtin(point::DIMENSION);
    for axis in [WIDTH, HEIGHT] {
        field(dim, axis - WIDTH, node, c);
        geometry::value(0, axis, l, c);
        c.extend([I32Sub, LocalGet(offset), I32LtS, If(E), I32Const(0), LocalSet(offset), End]);
    }
    c.push(End);
    events::changed(0, X, 2, |_, c| c.push(LocalGet(offset)), l, c);
    c.push(LocalSet(flags));
    put(class, 0, frame::RELATIVE, I32Const(0), c);
    put(class, 0, POSITIONED, I32Const(1), c);
    put(class, 0, MEASURED, NIL, c);
    for axis in [X, Y] {
        put(class, 0, axis, LocalGet(offset), c);
    }
    events::dispatch(0, flags, l, c)?;
    c.push(End);
    Ok(())
}

fn enforce_minimum<R: Read + Seek>(
    minimum: u32,
    width: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let dim = l.classes.load_builtin(point::DIMENSION);
    for axis in 0..2 {
        c.push(LocalGet(width + axis));
        field(dim, axis, minimum, c);
        c.extend([I32LtS, If(E)]);
        field(dim, axis, minimum, c);
        c.extend([LocalSet(width + axis), End]);
    }
}

fn realize<R: Read + Seek>(node: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    field(l.classes.load_builtin(WIN), hierarchy::PEER, node, c);
    c.extend([I32Eqz, If(E), LocalGet(node), Call(virtual_call(COMPONENT, "addNotify", "()V", l)?), End]);
    Ok(())
}

fn hide<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    put(class, 0, PLATFORM, I32Const(0), c);
    field(class, HIDDEN, 0, c);
    c.extend([I32Eqz, If(E)]);
    put(class, 0, HIDDEN, I32Const(1), c);
    events::visibility(false, l, c)?;
    c.push(End);
    Ok(())
}

pub(super) fn dispatch<R: Read + Seek>(
    node: u32,
    id: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // Dispatch also handles AWT 1.0 conversion. Closing is a request, and
    // only application code decides whether to hide or dispose the window.
    c.extend([LocalGet(node), LocalGet(node), I32Const(id), I32Const(0),
        I32Const(0), NIL, StructNew(l.builtin_instance(Builtin::Desktop(WindowEvent))),
        Call(routing::send(l)?)]);
    Ok(())
}

// Ranks are contiguous: hidden (zero), ordinary windows, always-on-top
// windows. Raising an ordinary window activates it below the top group.
// Changing groups alone does not transfer keyboard activation.
fn order<R: Read + Seek>(
    front: Option<bool>,
    activate: bool,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ];
    let Some(d) = l.browser else {
        return Ok(locals);
    };
    let win = l.classes.load_builtin(WIN);
    let component = l.classes.load_builtin(COMPONENT);
    let insert = base + 7;
    let [_, _, node, old, top, rank, max] = [0, 1, 2, 3, 4, 5, 6].map(|i| base + i);
    c.extend([
        GlobalGet(d.active),
        LocalSet(old),
        NIL,
        LocalSet(top),
        I32Const(0),
        LocalSet(max),
        I32Const(1),
        LocalSet(insert),
    ]);
    field(win, RANK, 0, c);
    c.push(LocalSet(rank));
    put(win, 0, RANK, I32Const(0), c);
    // Raising an owner must not cover its visible dialogs. Find the
    // lowest owned peer in the same group before changing any ranks.
    let ceiling = base + locals.len() as u32;
    if front == Some(true) && activate {
        locals.push(ValType::I32);
        c.extend([
            I32Const(i32::MAX), LocalSet(ceiling),
            GlobalGet(d.roots), LocalSet(node),
            Block(E), Loop(E), LocalGet(node), RefIsNull, BrIf(1),
            LocalGet(node), RefTestNonNull(HeapType::Concrete(win)), If(E),
        ]);
        field(win, OWNER, node, c);
        c.extend([LocalGet(0), RefEq]);
        field(win, ALWAYS_ON_TOP, node, c);
        field(win, ALWAYS_ON_TOP, 0, c);
        c.extend([I32Eq, I32And, If(E)]);
        field(win, RANK, node, c);
        c.extend([LocalTee(max), If(E), LocalGet(max), LocalGet(ceiling), I32LtU, If(E),
            LocalGet(max), LocalSet(ceiling), End, End, End, End]);
        field(component, NEXT, node, c);
        c.extend([LocalSet(node), Br(0), End, End, I32Const(0), LocalSet(max)]);
    }
    c.extend([
        GlobalGet(d.roots),
        LocalSet(node),
        Block(E),
        Loop(E),
        LocalGet(node),
        RefIsNull,
        BrIf(1),
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(win)),
        If(E),
    ]);
    field(win, RANK, node, c);
    c.extend([If(E), LocalGet(node), cast(win)]);
    field(win, RANK, node, c);
    field(win, RANK, node, c);
    c.extend([
        LocalGet(rank),
        I32GtU,
        LocalGet(rank),
        I32Eqz,
        I32Eqz,
        I32And,
        I32Sub,
    ]);
    if front == Some(true) {
        // Keep pinned peers above a normal insertion. Count all other
        // visible peers below the new position while compacting ranks.
        field(win, ALWAYS_ON_TOP, node, c);
        field(win, ALWAYS_ON_TOP, 0, c);
        c.push(I32GtU);
        if activate {
            field(win, RANK, node, c);
            c.extend([LocalGet(ceiling), I32GeU, I32Or]);
        }
        c.extend([
            If(BlockType::Result(ValType::I32)),
            I32Const(1),
            Else,
            LocalGet(insert),
            I32Const(1),
            I32Add,
            LocalSet(insert),
            I32Const(0),
            End,
            I32Add,
        ]);
    } else if front == Some(false) {
        c.extend([I32Const(1), I32Add]);
    }
    c.push(store(win, RANK));
    field(win, RANK, node, c);
    c.extend([LocalGet(max), I32GtU, If(E)]);
    field(win, RANK, node, c);
    c.extend([LocalSet(max), LocalGet(node), LocalSet(top), End, End, End]);
    field(component, NEXT, node, c);
    c.extend([LocalSet(node), Br(0), End, End]);
    match front {
        Some(true) => c.extend([
            LocalGet(0),
            cast(win),
            LocalGet(insert),
            store(win, RANK),
            LocalGet(0),
            LocalSet(top),
        ]),
        Some(false) => {
            put(win, 0, RANK, I32Const(1), c);
            c.extend([
                LocalGet(top),
                RefIsNull,
                If(E),
                LocalGet(0),
                LocalSet(top),
                End,
            ]);
        }
        None => {
            // Closing an inactive palette must leave the active editor alone.
            c.extend([
                LocalGet(old),
                RefIsNull,
                I32Eqz,
                LocalGet(old),
                LocalGet(0),
                RefEq,
                I32Eqz,
                I32And,
                If(E),
                LocalGet(old),
                LocalSet(top),
                End,
            ]);
            c.extend([
                GlobalGet(d.auto_focus_window), LocalGet(0), RefEq,
                If(E), NIL, GlobalSet(d.auto_focus_window), End,
            ]);
            // A frame shown behind an application-modal dialog can only
            // accept focus once that dialog has left the input tree.
            field(win, CHECKED, 0, c);
            c.extend([LocalGet(top), RefIsNull, I32Eqz, I32And, If(E)]);
            field(win, AUTO_REQUEST, top, c);
            c.extend([If(E), LocalGet(top), GlobalSet(d.auto_focus_window), End, End]);
            release_focus(true, base, l, c)?;
        }
    }
    if !activate {
        return Ok(locals);
    }
    if front == Some(true) {
        // Distinguish Java toFront/show from DOM focusin or pointerdown.
        // Clear the marker before dispatching reentrant activation listeners.
        c.extend([
            GlobalGet(d.browser_activation),
            LocalGet(0),
            RefEq,
            If(E),
            NIL,
            GlobalSet(d.browser_activation),
            Else,
        ]);
        schedule_focus(win, d, c);
        c.push(End);
    }
    c.extend([
        LocalGet(old),
        LocalGet(top),
        RefEq,
        I32Eqz,
        If(E),
        LocalGet(top),
        GlobalSet(d.active),
    ]);
    for (target, other, id) in [(old, top, 206), (top, old, 205)] {
        c.extend([
            LocalGet(target),
            RefIsNull,
            I32Eqz,
            GlobalGet(d.active),
            LocalGet(top),
            RefEq,
            I32And,
            If(E),
        ]);
        change(target, other, id, l, c)?;
        c.push(End);
    }
    c.push(End);
    Ok(locals)
}

pub(super) fn schedule_focus(win: u32, d: display::Display, c: &mut Vec<W<'static>>) {
    field(win, AUTO_REQUEST, 0, c);
    field(win, FOCUSABLE, 0, c);
    c.extend([
        I32And,
        If(E),
        LocalGet(0),
        GlobalSet(d.auto_focus_window),
        End,
    ]);
}

// Keep the minimized frame in the stacking order. Transfer keyboard
// focus only if one of its controls currently owns it.
pub(super) fn iconify<R: Read + Seek>(
    node: u32, rank: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>,
) -> Result<()> {
    let Some(d) = l.browser else { return Ok(()) };
    let win = l.classes.load_builtin(WIN);
    let component = l.classes.load_builtin(COMPONENT);
    root(component, d.focus, node, c);
    c.extend([
        LocalGet(node), LocalGet(0), RefEq, If(E),
        I32Const(0), LocalSet(rank), GlobalGet(d.roots), LocalSet(node),
        Block(E), Loop(E), LocalGet(node), RefIsNull, BrIf(1),
        LocalGet(node), RefTestNonNull(HeapType::Concrete(win)), If(E),
    ]);
    field(win, RANK, node, c);
    c.extend([LocalGet(rank), I32GtU]);
    field(win, frame::STATE, node, c);
    c.extend([I32Const(1), I32And, I32Eqz, I32And]);
    field(win, DISABLED, node, c);
    c.extend([I32Eqz, I32And, If(E), LocalGet(node),
        Call(virtual_call(WIN, "isFocusableWindow", "()Z", l)?), If(E)]);
    field(win, RANK, node, c);
    c.extend([LocalSet(rank), LocalGet(node), GlobalSet(d.auto_focus_window), End, End, End]);
    field(component, NEXT, node, c);
    c.extend([LocalSet(node), Br(0), End, End, End]);
    Ok(())
}

// Resolve the last automatic request after the Java handler finishes. A
// later explicit request, including one made by windowOpened, takes priority.
pub(super) fn auto_focus<R: Read + Seek>(
    d: display::Display,
    node: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let win = l.classes.load_builtin(WIN);
    c.extend([
        Block(E),
        GlobalGet(d.auto_focus_window),
        LocalSet(node),
        NIL,
        GlobalSet(d.auto_focus_window),
        LocalGet(node),
        RefIsNull,
        BrIf(0),
        GlobalGet(d.request_focus),
        RefIsNull,
        I32Eqz,
        BrIf(0),
    ]);
    field(win, HIDDEN, node, c);
    c.push(BrIf(0));
    field(win, frame::STATE, node, c);
    c.extend([
        I32Const(1),
        I32And,
        BrIf(0),
        LocalGet(node),
        Call(virtual_call(WIN, "isFocusableWindow", "()Z", l)?),
        I32Eqz,
        BrIf(0),
        LocalGet(node),
        Call(virtual_call(WIN, "getMostRecentFocusOwner", "()Ljava/awt/Component;", l)?),
        LocalTee(node),
        RefIsNull,
        BrIf(0),
        LocalGet(node),
        Call(virtual_call(COMPONENT, "requestFocusInWindow", "()Z", l)?),
        Drop,
        End,
    ]);
    Ok(())
}

// Keep focus on an explicitly requested destination. Otherwise walk the
// owner chain and try the last confirmed control in each surviving window.
pub(super) fn release_focus<R: Read + Seek>(
    closing: bool,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let Some(d) = l.browser else { return Ok(()) };
    let component = l.classes.load_builtin(COMPONENT);
    let win = l.classes.load_builtin(WIN);
    let (node, owner) = (base, base + 1);
    root(component, d.request_focus, node, c);
    c.extend([
        LocalGet(node),
        LocalGet(0),
        RefEq,
        If(E),
        NIL,
        GlobalSet(d.request_focus),
        NIL,
        GlobalSet(d.focus_target),
        NIL,
        GlobalSet(d.focus_cause),
        End,
    ]);
    root(component, d.focus, node, c);
    c.extend([LocalGet(node), LocalGet(0), RefEq, If(E)]);
    // A hidden window leaves the input tree, so no blur will reach it.
    // A disabled window still receives the DOM blur and its FocusEvent.
    if closing {
        c.extend([NIL, GlobalSet(d.focus)]);
    }
    c.extend([
        GlobalGet(d.request_focus),
        RefIsNull,
        If(E),
        LocalGet(0),
        LocalSet(owner),
        Block(E),
        Loop(E),
    ]);
    field(win, OWNER, owner, c);
    c.extend([LocalTee(owner), RefIsNull, BrIf(1)]);
    field(win, RECENT, owner, c);
    c.extend([LocalTee(node), RefIsNull, BrIf(0)]);
    // Do not follow a remembered control that moved into another window.
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(node),
        LocalGet(owner),
        RefEq,
        BrIf(1),
    ]);
    field(component, PARENT, node, c);
    c.extend([LocalTee(node), RefIsNull, BrIf(2), Br(0), End, End]);
    field(win, RECENT, owner, c);
    c.extend([
        Call(virtual_call(COMPONENT, "requestFocusInWindow", "()Z", l)?),
        I32Eqz,
        BrIf(0),
        I32Const(1),
        GlobalSet(d.restoring_focus),
        End,
        End,
        End,
        End,
    ]);
    Ok(())
}

fn root(component: u32, global: u32, node: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        GlobalGet(global),
        LocalTee(node),
        RefIsNull,
        I32Eqz,
        If(E),
        Block(E),
        Loop(E),
    ]);
    field(component, PARENT, node, c);
    c.extend([RefIsNull, BrIf(1)]);
    field(component, PARENT, node, c);
    c.extend([LocalSet(node), Br(0), End, End, End]);
}
pub(super) fn change<R: Read + Seek>(
    node: u32,
    other: u32,
    id: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([LocalGet(node), LocalGet(node), I32Const(id), I32Const(0),
        I32Const(0), LocalGet(other), StructNew(l.builtin_instance(Builtin::Desktop(WindowEvent))),
        Call(routing::send(l)?)]);
    Ok(())
}
