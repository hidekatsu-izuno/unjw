//! Application-wide key dispatch. Each stage takes a fresh snapshot so
//! changes in a dispatcher can affect post-processing of the same event.
use super::*;
use crate::wasm::bytecode::collections::{self, Class as C};
use W::*;

const E: BlockType = BlockType::Empty;
const MANAGER: Builtin = Builtin::Desktop(KeyboardFocusManager);
const KEY: Builtin = Builtin::Desktop(KeyEvent);
const LIST: Builtin = Builtin::Collections(C::LinkedList);
const ITER: Builtin = Builtin::Collections(C::Iterator);
const HANDLER: &str = "(Ljava/awt/event/KeyEvent;)Z";
const PROCESS: &str = "(Ljava/awt/Component;Ljava/awt/event/KeyEvent;)V";
const REDISPATCH: &str = "(Ljava/awt/Component;Ljava/awt/AWTEvent;)V";
const TYPED: u32 = 12;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Edit(bool, bool),
    Snapshot(bool),
    Component,
    Event,
    Key,
    Redispatch,
    Process,
    ActionKey,
}

fn current<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(static_call(
        class,
        MANAGER,
        "getCurrentKeyboardFocusManager",
        "()Ljava/awt/KeyboardFocusManager;",
        l,
    )?))
}

// Redispatched events still pass through traversal processing. Only the
// outer dispatcher's chain is bypassed.
pub(super) fn process_component<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let key = l.classes.load_builtin(KEY);
    c.extend([LocalGet(1), RefTestNonNull(HeapType::Concrete(key)), If(E)]);
    field(key, 4, 1, c);
    c.extend([
        I32Eqz,
        If(E),
        current(class, l)?,
        LocalGet(0),
        LocalGet(1),
        Call(virtual_call(MANAGER, "processKeyEvent", PROCESS, l)?),
    ]);
    field(key, 4, 1, c);
    c.extend([If(E), Return, End, End]);
    if l.browser.is_some() {
        // A dispatcher can stop delivery without consuming the key, or
        // redispatch it to another component. Only the recipient may act.
        put(key, 1, super::input::DELIVERED_TO, LocalGet(0), c);
    }
    c.push(End);
    Ok(())
}

fn callbacks<R: Read + Seek>(
    class: u32,
    post: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (getter, interface, method) = if post {
        (
            "getKeyEventPostProcessors",
            KeyEventPostProcessor,
            "postProcessKeyEvent",
        )
    } else {
        (
            "getKeyEventDispatchers",
            KeyEventDispatcher,
            "dispatchKeyEvent",
        )
    };
    c.extend([
        LocalGet(0),
        Call(virtual_call_from(
            class,
            MANAGER,
            getter,
            "()Ljava/util/List;",
            l,
        )?),
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(2),
        Call(virtual_call(
            Builtin::Collections(C::List),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(2),
        Block(E),
        Loop(E),
        LocalGet(2),
        Call(virtual_call(ITER, "hasNext", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(2),
        Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
        LocalGet(1),
        Call(virtual_call(
            Builtin::Desktop(interface),
            method,
            HANDLER,
            l,
        )?),
        If(E),
        I32Const(1),
        Return,
        End,
        Br(0),
        End,
        End,
        End,
        LocalGet(0),
        LocalGet(1),
        Call(virtual_call(MANAGER, method, HANDLER, l)?),
    ]);
    if post {
        c.extend([Drop, I32Const(1)]);
    }
    Ok(())
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let key = l.classes.load_builtin(KEY);
        match self {
            Self::Edit(post, add) => {
                let slot = 10 + u32::from(post);
                c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
                field(class, slot, 0, c);
                c.extend([RefIsNull, If(E)]);
                if add {
                    let (list, init) = collections::constructor(class, LIST, "()V", l)?;
                    put(class, 0, slot, StructNewDefault(list), c);
                    field(class, slot, 0, c);
                    c.push(Call(init));
                } else {
                    c.push(Return);
                }
                c.push(End);
                field(class, slot, 0, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        LIST,
                        if add { "add" } else { "remove" },
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    Drop,
                ]);
                if add && let Some(d) = l.browser {
                    c.extend([
                        I32Const(1),
                        GlobalSet(d.track_focus),
                        I32Const(1),
                        GlobalSet(d.custom_keys),
                    ]);
                }
            }
            Self::Snapshot(post) => {
                field(class, 10 + u32::from(post), 0, c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                    NIL,
                    Return,
                    End,
                    LocalGet(1),
                    Call(virtual_call(LIST, "clone", "()Ljava/lang/Object;", l)?),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Component => {
                event_queue::record(class, l, c)?;
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(key)),
                    If(E),
                    current(class, l)?,
                    LocalGet(1),
                    Call(virtual_call(
                        MANAGER,
                        "dispatchEvent",
                        "(Ljava/awt/AWTEvent;)Z",
                        l,
                    )?),
                    If(E),
                    Return,
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call_from(
                        class,
                        COMPONENT,
                        "dispatchEventImpl",
                        routing::EVENT,
                        l,
                    )?),
                ]);
            }
            Self::Redispatch => {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    Call(virtual_call_from(
                        class,
                        COMPONENT,
                        "dispatchEventImpl",
                        routing::EVENT,
                        l,
                    )?),
                ]);
            }
            Self::Event => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(key)),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
                callbacks(class, false, l, c)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Key => {
                c.push(Block(E));
                field(key, 0, 1, c);
                c.extend([LocalTee(2), RefIsNull, BrIf(0)]);
                for name in ["isShowing", "isEnabled", "isFocusable", "isDisplayable"] {
                    c.extend([
                        LocalGet(2),
                        Call(virtual_call(COMPONENT, name, "()Z", l)?),
                        I32Eqz,
                        BrIf(0),
                    ]);
                }
                field(key, 4, 1, c);
                c.extend([
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(MANAGER, "redispatchEvent", REDISPATCH, l)?),
                    End,
                ]);
                callbacks(class, true, l, c)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Process => return process(class, key, l, c),
            Self::ActionKey => {
                field(key, 5, 0, c);
                c.extend([LocalSet(1), I32Const(0)]);
                // Navigation, function keys, locks, input methods and editing keys.
                for (lo, hi) in [
                    (0x21, 0x28),
                    (0xe0, 0xe3),
                    (0x70, 0x7b),
                    (0xf000, 0xf00b),
                    (0x90, 0x91),
                    (0x9a, 0x9c),
                    (0x13, 0x15),
                    (0x18, 0x19),
                    (0x1c, 0x1f),
                    (0xf0, 0xf5),
                    (0x100, 0x107),
                    (0x20c, 0x20d),
                    (0xffc8, 0xffcb),
                    (0xffcf, 0xffd1),
                ] {
                    c.extend([
                        LocalGet(1),
                        I32Const(lo),
                        I32Sub,
                        I32Const(hi - lo),
                        I32LeU,
                        I32Or,
                    ]);
                }
                for code in [0xff58, 0xffcd] {
                    c.extend([LocalGet(1), I32Const(code), I32Eq, I32Or]);
                }
                return Ok(vec![ValType::I32]);
            }
        }
        Ok(vec![])
    }
}

fn process<R: Read + Seek>(
    class: u32,
    key: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let stroke = Builtin::Desktop(AWTKeyStroke);
    let ks = l.classes.load_builtin(stroke);
    let consume = virtual_call(Builtin::Desktop(InputEvent), "consume", "()V", l)?;
    field(key, 1, 2, c);
    c.extend([LocalTee(6), I32Const(400), I32Eq, If(E)]);
    field(class, TYPED, 0, c);
    c.extend([If(E), LocalGet(2), Call(consume)]);
    put(class, 0, TYPED, I32Const(0), c);
    c.extend([
        End,
        Return,
        End,
        LocalGet(1),
        Call(virtual_call(
            COMPONENT,
            "getFocusTraversalKeysEnabled",
            "()Z",
            l,
        )?),
        I32Eqz,
    ]);
    field(key, 4, 2, c);
    c.extend([
        I32Or,
        If(E),
        Return,
        End,
        LocalGet(2),
        Call(static_call(
            class,
            stroke,
            "getAWTKeyStrokeForEvent",
            "(Ljava/awt/event/KeyEvent;)Ljava/awt/AWTKeyStroke;",
            l,
        )?),
        LocalSet(3),
    ]);
    for i in 1..=3 {
        field(ks, i, 3, c);
    }
    c.extend([
        I32Eqz,
        Call(static_call(
            class,
            stroke,
            "getAWTKeyStroke",
            "(IIZ)Ljava/awt/AWTKeyStroke;",
            l,
        )?),
        LocalSet(4),
    ]);
    let contains = virtual_call(
        Builtin::Collections(C::Set),
        "contains",
        "(Ljava/lang/Object;)Z",
        l,
    )?;
    for (id, name) in [
        "focusNextComponent",
        "focusPreviousComponent",
        "upFocusCycle",
        "downFocusCycle",
    ]
    .into_iter()
    .enumerate()
    {
        let desc = if id == 3 {
            let container = Builtin::Desktop(Container);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(container))),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                Call(virtual_call(container, "isFocusCycleRoot", "()Z", l)?),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            "(Ljava/awt/Container;)V"
        } else {
            "(Ljava/awt/Component;)V"
        };
        // Both halves of a traversal stroke are consumed. Only the bound
        // half changes focus, including bindings that act on key release.
        c.extend([
            LocalGet(1),
            I32Const(id as i32),
            Call(virtual_call(
                COMPONENT,
                "getFocusTraversalKeys",
                "(I)Ljava/util/Set;",
                l,
            )?),
            LocalTee(5),
            LocalGet(3),
            Call(contains),
            LocalTee(7),
            LocalGet(5),
            LocalGet(4),
            Call(contains),
            I32Or,
            If(E),
            LocalGet(2),
            Call(consume),
            LocalGet(0),
            cast(class),
            LocalGet(6),
            I32Const(401),
            I32Eq,
            LocalGet(2),
            Call(virtual_call(KEY, "isActionKey", "()Z", l)?),
            I32Eqz,
            I32And,
            store(class, TYPED),
            LocalGet(7),
            If(E),
            LocalGet(0),
            LocalGet(1),
            Call(virtual_call(MANAGER, name, desc, l)?),
            End,
            Return,
            End,
        ]);
        if id == 0 {
            c.extend([LocalGet(6), I32Const(401), I32Eq, If(E)]);
            put(class, 0, TYPED, I32Const(0), c);
            c.push(End);
        }
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

pub(super) fn subscriptions<R: Read + Seek>(
    scratch: u32,
    mask: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let manager = l.classes.load_builtin(MANAGER);
    let slot = l.object_constant(MANAGER, "currentFocusManager").index;
    c.extend([
        GlobalGet(slot),
        LocalTee(scratch),
        RefIsNull,
        I32Eqz,
        If(E),
        Block(E),
    ]);
    for i in [10, 11] {
        field(manager, i, scratch, c);
        c.extend([RefIsNull, I32Eqz, If(E)]);
        field(manager, i, scratch, c);
        c.extend([
            Call(virtual_call(LIST, "isEmpty", "()Z", l)?),
            I32Eqz,
            If(E),
            LocalGet(mask),
            I32Const(4 | 2048 | 4096),
            I32Or,
            LocalSet(mask),
            Br(2),
            End,
            End,
        ]);
    }
    c.extend([End, End]);
    Ok(())
}
