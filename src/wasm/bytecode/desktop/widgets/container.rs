//! Container mutation and synchronous notification of the updated tree.
use super::*;
use crate::wasm::bytecode::documents::virtual_call_from;
use W::*;
const E: BlockType = BlockType::Empty;
const OWNER: Builtin = Builtin::Desktop(Container);
pub(super) const MOVE: &str = "(Ljava/awt/Container;Ljava/awt/Component;Ljava/lang/Object;I)V";
pub(super) const DETACH: &str = "(Ljava/awt/Container;Ljava/awt/Component;)V";
const REMOVE: &str = "(Ljava/awt/Component;)V";
pub(super) const LISTENERS: u32 = 44;
pub(super) const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;I)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Add(bool, bool, bool),
    Insert,
    Count,
    SetOrder,
    Move,
    Ancestor,
    All,
    Clear,
    New,
    Order,
}

pub(super) fn notify<R: Read + Seek>(
    added: bool,
    child: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = l.classes.load_builtin(OWNER);
    routing::enabled(class, 0, LISTENERS, l, c);
    c.extend([
        If(E),
        LocalGet(0),
        LocalGet(0),
        I32Const(if added { 300 } else { 301 }),
        LocalGet(child),
        StructNew(l.builtin_instance(Builtin::Desktop(ContainerEvent))),
        Call(routing::send(l)?),
        End,
    ]);
    hierarchy::parent_changed(child, l, c)
}

fn reject<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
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
        match self {
            Self::New => {
                c.extend([LocalGet(1), RefIsNull]);
                reject(l, c);
                for slot in 0..3 {
                    put(class, 0, slot, LocalGet(slot + 1), c);
                }
            }
            Self::Add(named, constraint, indexed) => {
                let child = if named { 2 } else { 1 };
                c.extend([
                    LocalGet(0),
                    LocalGet(child),
                    if named {
                        LocalGet(1)
                    } else if constraint {
                        LocalGet(2)
                    } else {
                        NIL
                    },
                    if indexed {
                        LocalGet(if constraint { 3 } else { 2 })
                    } else {
                        I32Const(-1)
                    },
                    Call(virtual_call_from(class, OWNER, "addImpl", ADD, l)?),
                ]);
                if !constraint || named {
                    c.push(LocalGet(child));
                }
            }
            Self::Count => c.extend([
                LocalGet(0),
                Call(virtual_call(OWNER, "countComponents", "()I", l)?),
            ]),
            Self::SetOrder => c.extend([
                LocalGet(0),
                LocalGet(1),
                NIL,
                LocalGet(2),
                Call(static_call(class, OWNER, "moveChild", MOVE, l)?),
            ]),
            Self::Insert | Self::Move => {
                let moving = matches!(self, Self::Move);
                null_check(l, c);
                c.extend([
                    LocalGet(3),
                    I32Const(if moving { 0 } else { -1 }),
                    I32LtS,
                    LocalGet(3),
                ]);
                field(component, COUNT, 0, c);
                c.extend([
                    I32GtS,
                    I32Or,
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load_builtin(Builtin::Desktop(Window)),
                    )),
                    I32Or,
                ]);
                reject(l, c);
                // Reject cycles before detaching from an existing parent.
                c.extend([
                    LocalGet(0),
                    LocalSet(4),
                    Loop(E),
                    LocalGet(4),
                    LocalGet(1),
                    RefEq,
                ]);
                reject(l, c);
                field(component, PARENT, 4, c);
                c.extend([LocalTee(4), RefIsNull, I32Eqz, BrIf(0), End]);
                if moving {
                    reorder(component, l, c)?;
                }
                let remove = virtual_call(OWNER, "remove", REMOVE, l)?;
                field(component, PARENT, 1, c);
                c.extend([LocalTee(4), RefIsNull, I32Eqz, If(E)]);
                // CardLayout.next hides the outgoing card during removal.
                // Moving it to a different container should not hide it there.
                field(component, LAYOUT, 4, c);
                c.push(RefTestNonNull(HeapType::Concrete(
                    l.classes.load_builtin(Builtin::Desktop(CardLayout)),
                )));
                field(component, HIDDEN, 1, c);
                c.extend([I32Eqz, I32And, LocalGet(4), LocalGet(0), RefEq, I32Eqz, I32And]);
                if moving {
                    // The server can retain the peer and its browser ID across a
                    // reparent within one display. Detach it only when necessary.
                    field(component, hierarchy::PEER, 1, c);
                    field(component, hierarchy::PEER, 0, c);
                    c.extend([
                        I32Eqz,
                        I32And,
                        If(E),
                        LocalGet(1),
                        Call(virtual_call(COMPONENT, "removeNotify", "()V", l)?),
                        End,
                        LocalGet(4),
                        LocalGet(1),
                        Call(static_call(class, OWNER, "detachChild", DETACH, l)?),
                    ]);
                } else {
                    c.extend([LocalGet(4), LocalGet(1), Call(remove)]);
                }
                c.push(If(E));
                put(component, 1, HIDDEN, I32Const(0), c);
                c.extend([End, LocalGet(3)]);
                field(component, COUNT, 0, c);
                c.push(I32GtS);
                reject(l, c);
                c.push(End);
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load_builtin(Builtin::Desktop(ScrollPane)),
                    )),
                    If(E),
                ]);
                field(component, FIRST, 0, c);
                c.extend([
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(4),
                    Call(remove),
                    End,
                    I32Const(-1),
                    LocalSet(3),
                    End,
                ]);
                put(component, 1, CARD_NAME, NIL, c);
                put(component, 1, MEASURED, NIL, c);
                for axis in 0..2 {
                    put(component, 1, SCREEN_OFFSET + axis, I32Const(0), c);
                }
                layout::register(true, 1, 4, l, c)?;
                put(component, 1, PARENT, LocalGet(0), c);
                insert(component, c);
                c.extend([LocalGet(0), cast(component)]);
                field(component, COUNT, 0, c);
                c.extend([I32Const(1), I32Add, store(component, COUNT)]);
                if moving {
                    field(component, hierarchy::PEER, 1, c);
                    c.extend([I32Eqz, If(E)]);
                }
                hierarchy::child_peer(1, true, l, c)?;
                if moving {
                    c.push(End);
                }
                custom::child(true, moving, 1, 4, l, c)?;
                notify(true, 1, l, c)?;
                return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
            }
            Self::Clear => {
                c.extend([Block(E), Loop(E)]);
                field(component, LAST, 0, c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call(OWNER, "remove", REMOVE, l)?),
                    Br(0),
                    End,
                    End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Ancestor => {
                c.extend([Block(E), Loop(E), LocalGet(1), RefIsNull, BrIf(1)]);
                field(component, PARENT, 1, c);
                c.extend([
                    LocalTee(1),
                    LocalGet(0),
                    RefEq,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                    Br(0),
                    End,
                    End,
                    I32Const(0),
                ]);
            }
            Self::All | Self::Order => {
                let array = l.classes.load("[Ljava/awt/Component;")?;
                if matches!(self, Self::All) {
                    field(component, COUNT, 0, c);
                    c.extend([ArrayNewDefault(array), LocalSet(1)]);
                }
                field(component, FIRST, 0, c);
                c.extend([
                    LocalSet(2),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(1),
                ]);
                if matches!(self, Self::All) {
                    c.extend([cast(array), LocalGet(3), LocalGet(2), ArraySet(array)]);
                } else {
                    c.extend([LocalGet(2), RefEq, If(E), LocalGet(3), Return, End]);
                }
                field(component, NEXT, 2, c);
                c.extend([
                    LocalSet(2),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
                if matches!(self, Self::All) {
                    c.push(LocalGet(1));
                    return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
                }
                c.push(I32Const(-1));
                return Ok(vec![PAYLOAD, ValType::I32]);
            }
        }
        Ok(vec![])
    }
}

// Both addImpl and moveChild receive the child in local 1 and index in 3.
// Locals 4 and 5 are scratch references to adjacent siblings.
fn insert(component: u32, c: &mut Vec<W<'static>>) {
    c.push(NIL);
    c.push(LocalSet(5));
    // A negative index appends in constant time. For insertion, find
    // the predecessor and retain both links before overwriting them.
    c.extend([LocalGet(3), I32Const(-1), I32Eq, If(E)]);
    field(component, LAST, 0, c);
    c.extend([LocalSet(4), Else, NIL, LocalSet(4)]);
    field(component, FIRST, 0, c);
    c.extend([
        LocalSet(5),
        Block(E),
        Loop(E),
        LocalGet(3),
        I32Eqz,
        BrIf(1),
        LocalGet(5),
        LocalSet(4),
    ]);
    field(component, NEXT, 5, c);
    c.extend([
        LocalSet(5),
        LocalGet(3),
        I32Const(1),
        I32Sub,
        LocalSet(3),
        Br(0),
        End,
        End,
        End,
    ]);
    put(component, 1, NEXT, LocalGet(5), c);
    c.extend([LocalGet(4), RefIsNull, If(E)]);
    put(component, 0, FIRST, LocalGet(1), c);
    c.push(Else);
    put(component, 4, NEXT, LocalGet(1), c);
    c.extend([End, LocalGet(5), RefIsNull, If(E)]);
    put(component, 0, LAST, LocalGet(1), c);
    c.push(End);
}

fn reorder<R: Read + Seek>(
    component: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // Find each enclosing Window. Two detached trees both have a null window.
    let window = l.classes.load_builtin(Builtin::Desktop(Window));
    for node in [0, 1] {
        let tmp = 4 + node;
        c.extend([
            LocalGet(node),
            LocalSet(tmp),
            Block(E),
            Loop(E),
            LocalGet(tmp),
            RefTestNonNull(HeapType::Concrete(window)),
            BrIf(1),
        ]);
        field(component, PARENT, tmp, c);
        c.extend([LocalTee(tmp), RefIsNull, I32Eqz, BrIf(0), End, End]);
    }
    c.extend([LocalGet(4), LocalGet(5), RefEq, I32Eqz]);
    reject(l, c);
    field(component, PARENT, 1, c);
    c.extend([LocalGet(0), RefEq, If(E)]);
    field(component, COUNT, 0, c);
    c.extend([LocalGet(3), I32Eq]);
    reject(l, c);
    // Relink in place. Keep layout constraints, peer and child count intact.
    c.extend([NIL, LocalSet(4)]);
    field(component, FIRST, 0, c);
    c.extend([
        LocalSet(5),
        Block(E),
        Loop(E),
        LocalGet(5),
        LocalGet(1),
        RefEq,
        BrIf(1),
        LocalGet(5),
        LocalSet(4),
    ]);
    field(component, NEXT, 5, c);
    c.extend([
        LocalSet(5),
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(6),
        Br(0),
        End,
        End,
        LocalGet(6),
        LocalGet(3),
        I32Eq,
        If(E),
        Return,
        End,
    ]);
    field(component, NEXT, 1, c);
    c.extend([LocalSet(5), LocalGet(4), RefIsNull, If(E)]);
    put(component, 0, FIRST, LocalGet(5), c);
    c.push(Else);
    put(component, 4, NEXT, LocalGet(5), c);
    c.extend([End, LocalGet(5), RefIsNull, If(E)]);
    put(component, 0, LAST, LocalGet(4), c);
    c.push(End);
    insert(component, c);
    put(component, 0, LAYOUT_VALID, I32Const(0), c);
    validation::if_valid(0, l, c)?;
    hierarchy::changed(1, 1400, l, c)?;
    c.extend([Return, End]);
    Ok(())
}
