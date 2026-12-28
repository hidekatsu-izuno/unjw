//! The source context is per display. External drags can offer plain text
//! only. The browser never receives references to Java transfer objects.
use super::*;
use crate::wasm::bytecode::documents::{nonnull, throw};
use W::*;
mod input;
pub(super) use input::{receive, render};
const SOURCE: u32 = 61;
pub(super) const TARGET: u32 = 62;
pub(super) const CURSOR: u32 = 63;
const E: BlockType = BlockType::Empty;
const REF: BlockType = BlockType::Result(PAYLOAD);
const I: ValType = ValType::I32;
const DS: Builtin = Builtin::Desktop(DragSource);
const DT: Builtin = Builtin::Desktop(DropTarget);
const REC: Builtin = Builtin::Desktop(DragGestureRecognizer);
const GESTURE: Builtin = Builtin::Desktop(DragGestureEvent);
const CTX: Builtin = Builtin::Desktop(DragSourceContext);
const POINTER: Builtin = Builtin::Desktop(AwtCursor);
const DATA: Builtin = Builtin::Desktop(Transferable);
const NAMES: [&str; 14] = [
    "Default Cursor",
    "Crosshair Cursor",
    "Text Cursor",
    "Wait Cursor",
    "Southwest Resize Cursor",
    "Southeast Resize Cursor",
    "Northwest Resize Cursor",
    "Northeast Resize Cursor",
    "North Resize Cursor",
    "South Resize Cursor",
    "West Resize Cursor",
    "East Resize Cursor",
    "Hand Cursor",
    "Move Cursor",
];
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Cursor(u32),
    Inherited,
    CursorSet,
    Source(bool),
    Images,
    Recognizer,
    Move,
    Gesture(u32),
    Context(u32),
    Start(bool),
    Target(u32),
    Attach(bool),
    TargetOwner,
    Forward(i32),
    Flavors,
    Supports,
    Accept(bool),
    Reject,
    Complete,
}

pub(in crate::wasm::bytecode) fn cursor<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
        If(REF),
        NIL,
        Else,
        I32Const(if name.ends_with("NoDrop") {
            0
        } else if name.starts_with("DefaultMove") {
            13
        } else {
            12
        }),
        literal(name, l),
        StructNew(l.builtin_instance(POINTER)),
        End,
    ]);
    Ok(())
}
fn check_display<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
        If(E),
    ]);
    throw(HEADLESS, l, c);
    c.push(End);
    Ok(())
}
fn invalid<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    throw(Builtin::Desktop(InvalidDnDOperationException), l, c);
    c.push(End);
}
fn callback(phase: i32) -> (&'static str, &'static str) {
    match phase {
        4 => ("dragExit", "(Ljava/awt/dnd/DropTargetEvent;)V"),
        5 => ("drop", "(Ljava/awt/dnd/DropTargetDropEvent;)V"),
        _ => (
            match phase {
                2 => "dragEnter",
                3 => "dragOver",
                _ => "dropActionChanged",
            },
            "(Ljava/awt/dnd/DropTargetDragEvent;)V",
        ),
    }
}

impl Op {
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Cursor(1 | 2) | Self::Source(true) | Self::Images => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let component = l.classes.load_builtin(COMPONENT);
        let target = l.classes.load_builtin(DT);
        let rec = l.classes.load_builtin(REC);
        let gesture = l.classes.load_builtin(GESTURE);
        match self {
            Self::Cursor(mode) => {
                if mode == 1 {
                    c.extend([
                        I32Const(0),
                        Call(static_call(
                            class,
                            POINTER,
                            "getPredefinedCursor",
                            "(I)Ljava/awt/Cursor;",
                            l,
                        )?),
                    ]);
                } else {
                    for (value, name) in NAMES.iter().enumerate() {
                        c.extend([
                            LocalGet(if mode == 0 { 1 } else { 0 }),
                            I32Const(value as i32),
                            I32Eq,
                            If(E),
                        ]);
                        if mode == 0 {
                            put(class, 0, 0, LocalGet(1), c);
                            put(class, 0, 1, literal(name, l), c);
                        } else {
                            let slot = l.object_constant(POINTER, name).index;
                            c.extend([
                                GlobalGet(slot),
                                RefIsNull,
                                If(E),
                                LocalGet(0),
                                literal(name, l),
                                StructNew(l.builtin_instance(POINTER)),
                                GlobalSet(slot),
                                End,
                                GlobalGet(slot),
                            ]);
                        }
                        c.extend([Return, End]);
                    }
                    throw(Builtin::IllegalArgumentException, l, c);
                }
            }
            Self::CursorSet => {
                field(component, CURSOR, 0, c);
                c.extend([RefIsNull, I32Eqz]);
            }
            Self::Inherited => {
                c.extend([LocalGet(0), LocalSet(1), Loop(E)]);
                field(component, CURSOR, 1, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Return,
                    End,
                ]);
                field(component, PARENT, 1, c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    BrIf(0),
                    End,
                    Call(static_call(
                        class,
                        POINTER,
                        "getDefaultCursor",
                        "()Ljava/awt/Cursor;",
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Images => c.push(I32Const(0)),
            Self::Source(singleton) => {
                check_display(class, l, c)?;
                if singleton {
                    let slot = l.object_constant(DS, "currentDragSource").index;
                    c.extend([
                        GlobalGet(slot),
                        RefIsNull,
                        If(E),
                        StructNewDefault(l.builtin_instance(DS)),
                        GlobalSet(slot),
                        End,
                        GlobalGet(slot),
                    ]);
                }
            }
            Self::Recognizer => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(0x40000003),
                    I32And,
                    LocalGet(3),
                    StructNew(l.builtin_instance(Builtin::Desktop(BrowserGestureRecognizer))),
                    LocalSet(4),
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                put(component, 1, SOURCE, LocalGet(4), c);
                c.extend([End, LocalGet(4)]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Move => {
                field(rec, 1, 0, c);
                c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
                field(component, SOURCE, 2, c);
                c.extend([LocalGet(0), RefEq, If(E)]);
                put(component, 2, SOURCE, NIL, c);
                c.extend([End, End]);
                put(rec, 0, 1, LocalGet(1), c);
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
                put(component, 1, SOURCE, LocalGet(0), c);
                c.push(End);
                return Ok(vec![PAYLOAD]);
            }
            Self::Gesture(slot) | Self::Context(slot) => {
                field(class, 0, 0, c);
                if matches!(self, Self::Context(_)) {
                    c.extend([
                        cast(gesture),
                        StructGet {
                            struct_type_index: gesture,
                            field_index: 0,
                        },
                    ]);
                }
                c.extend([
                    cast(rec),
                    StructGet {
                        struct_type_index: rec,
                        field_index: slot,
                    },
                ]);
            }
            Self::Start(listener) => {
                nonnull(2, l, c);
                if let Some(d) = l.browser {
                    c.extend([
                        GlobalGet(d.gesture),
                        LocalGet(0),
                        RefEq,
                        I32Eqz,
                        GlobalGet(d.drag),
                        RefIsNull,
                        I32Eqz,
                        I32Or,
                    ]);
                    invalid(l, c);
                    c.extend([
                        LocalGet(0),
                        LocalGet(2),
                        if listener { LocalGet(3) } else { NIL },
                        LocalGet(1),
                        StructNew(l.builtin_instance(CTX)),
                        GlobalSet(d.drag),
                    ]);
                } else {
                    throw(Builtin::Desktop(InvalidDnDOperationException), l, c);
                }
            }
            Self::Target(n) => {
                check_display(class, l, c)?;
                put(
                    target,
                    0,
                    1,
                    if n >= 3 { LocalGet(2) } else { I32Const(3) },
                    c,
                );
                if n >= 2 {
                    put(target, 0, 2, LocalGet(n.min(3)), c);
                }
                put(
                    target,
                    0,
                    3,
                    if n == 4 { LocalGet(4) } else { I32Const(1) },
                    c,
                );
                c.extend([
                    LocalGet(0),
                    cast(target),
                    LocalGet(0),
                    StructNew(l.builtin_instance(Builtin::Desktop(DropTargetContext))),
                    store(target, 4),
                ]);
                if n > 0 {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        Call(virtual_call(
                            DT,
                            "setComponent",
                            "(Ljava/awt/Component;)V",
                            l,
                        )?),
                    ]);
                }
            }
            Self::Attach(component_first) => {
                let (node, drop) = if component_first { (0, 1) } else { (1, 0) };
                // Maintain the one-to-one association even when either side replaces
                // an existing component or target.
                for (a, b, i, j, obj) in [
                    (component, target, TARGET, 0, node),
                    (target, component, 0, TARGET, drop),
                ] {
                    c.extend([LocalGet(obj), RefIsNull, I32Eqz, If(E)]);
                    field(a, i, obj, c);
                    c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
                    put(b, 2, j, NIL, c);
                    c.extend([End, End]);
                }
                for (a, i, obj, other) in [(component, TARGET, node, drop), (target, 0, drop, node)]
                {
                    c.extend([LocalGet(obj), RefIsNull, I32Eqz, If(E)]);
                    put(a, obj, i, LocalGet(other), c);
                    c.push(End);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::TargetOwner => {
                field(class, 0, 0, c);
                c.push(Call(virtual_call(
                    DT,
                    "getComponent",
                    "()Ljava/awt/Component;",
                    l,
                )?));
            }
            Self::Forward(phase) => {
                let (name, desc) = callback(phase);
                field(target, 3, 0, c);
                field(target, 2, 0, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(
                        Builtin::Desktop(DropTargetListener),
                        name,
                        desc,
                        l,
                    )?),
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Flavors | Self::Supports => {
                field(class, 5, 0, c);
                if matches!(self, Self::Supports) {
                    c.extend([
                        LocalGet(1),
                        Call(virtual_call(
                            DATA,
                            "isDataFlavorSupported",
                            "(Ljava/awt/datatransfer/DataFlavor;)Z",
                            l,
                        )?),
                    ]);
                } else {
                    c.push(Call(virtual_call(
                        DATA,
                        "getTransferDataFlavors",
                        "()[Ljava/awt/datatransfer/DataFlavor;",
                        l,
                    )?));
                }
            }
            Self::Accept(drop) => {
                if drop {
                    field(class, 7, 0, c);
                    invalid(l, c);
                }
                field(class, 4, 0, c);
                c.extend([LocalGet(1), I32And, I32Eqz]);
                invalid(l, c);
                if drop {
                    // Keep the gesture's requested action for getDropAction().
                    // The source must receive the action accepted by the target.
                    put(class, 0, 8, LocalGet(1), c);
                }
                put(class, 0, 7, I32Const(1), c);
            }
            Self::Reject => put(class, 0, 7, I32Const(-1), c),
            Self::Complete => {
                field(class, 7, 0, c);
                c.extend([I32Const(1), I32Ne]);
                invalid(l, c);
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(2),
                    I32Const(-1),
                    LocalGet(1),
                    Select,
                    store(class, 7),
                ]);
            }
        }
        Ok(vec![])
    }
}
