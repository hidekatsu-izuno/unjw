//! Named cards belong to the manager, while cyclic navigation follows
//! container order. Replacing a name does not remove the previous child.
use super::*;
use crate::wasm::bytecode::documents::nonnull;
use W::*;

const OWNER: Builtin = Builtin::Desktop(CardLayout);
const HEAD: u32 = 2;
const E: BlockType = BlockType::Empty;
// Each private Object[] entry holds a name, component and next entry.
const NAME: i32 = 0;
const PAGE: i32 = 1;
const LINK: i32 = 2;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Add(bool),
    Remove,
    First,
    Last,
    Next,
    Previous,
    Show,
}

fn read(array: u32, entry: u32, slot: i32, c: &mut Vec<W<'static>>) {
    c.extend([
        LocalGet(entry),
        cast(array),
        I32Const(slot),
        ArrayGet(array),
    ]);
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let component = l.classes.load_builtin(COMPONENT);
        let manager = l.classes.load_builtin(OWNER);
        let array = l.classes.load("[Ljava/lang/Object;")?;
        let visible = virtual_call(COMPONENT, "isVisible", "()Z", l)?;
        let set = virtual_call(COMPONENT, "setVisible", "(Z)V", l)?;
        match self {
            Self::Add(false) => {
                nonnull(1, l, c);
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(E),
                    literal("", l),
                    LocalSet(2),
                    End,
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.runtime_string())),
                    I32Eqz,
                    If(E),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(
                        OWNER,
                        "addLayoutComponent",
                        "(Ljava/lang/String;Ljava/awt/Component;)V",
                        l,
                    )?),
                ]);
                return Ok(vec![]);
            }
            Self::Add(true) => {
                nonnull(2, l, c);
                put(component, 2, CARD_NAME, LocalGet(1), c);
                field(manager, HEAD, 0, c);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    I32Const(0),
                    Call(set),
                    Loop(E),
                ]);
                read(array, 3, NAME, c);
                c.extend([
                    LocalGet(1),
                    Call(l.string_equals()),
                    If(E),
                    LocalGet(3),
                    cast(array),
                    I32Const(PAGE),
                    LocalGet(2),
                    ArraySet(array),
                    Return,
                    End,
                ]);
                read(array, 3, LINK, c);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    BrIf(0),
                    End,
                    End,
                    LocalGet(0),
                    cast(manager),
                    LocalGet(1),
                    LocalGet(2),
                ]);
                field(manager, HEAD, 0, c);
                c.extend([
                    ArrayNewFixed {
                        array_type_index: array,
                        array_size: 3,
                    },
                    store(manager, HEAD),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Remove => {
                nonnull(1, l, c);
                field(manager, HEAD, 0, c);
                c.extend([
                    LocalSet(2),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    RefIsNull,
                    BrIf(1),
                ]);
                read(array, 2, PAGE, c);
                c.extend([LocalGet(1), RefEq, If(E), LocalGet(1), Call(visible)]);
                field(component, PARENT, 1, c);
                c.extend([RefIsNull, I32Eqz, I32And, If(E)]);
                // next() would hide and then show the sole remaining card.
                field(component, PARENT, 1, c);
                c.extend([
                    Call(virtual_call(Builtin::Desktop(Container), "getComponentCount", "()I", l)?),
                    I32Const(1),
                    I32GtS,
                    If(E),
                    LocalGet(0),
                ]);
                field(component, PARENT, 1, c);
                c.extend([
                    Call(virtual_call(OWNER, "next", "(Ljava/awt/Container;)V", l)?),
                    End,
                    End,
                    LocalGet(3),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    cast(manager),
                ]);
                read(array, 2, LINK, c);
                c.extend([
                    store(manager, HEAD),
                    Else,
                    LocalGet(3),
                    cast(array),
                    I32Const(LINK),
                ]);
                read(array, 2, LINK, c);
                c.extend([ArraySet(array), End]);
                put(component, 1, CARD_NAME, NIL, c);
                c.extend([Return, End, LocalGet(2), LocalSet(3)]);
                read(array, 2, LINK, c);
                c.extend([LocalSet(2), Br(0), End, End]);
                return Ok(vec![PAYLOAD; 2]);
            }
            _ => {}
        }
        let child = if matches!(self, Self::Show) { 3 } else { 2 };
        let selected = child + 1;
        nonnull(1, l, c);
        field(component, LAYOUT, 1, c);
        c.extend([LocalGet(0), RefEq, I32Eqz, If(E)]);
        c.extend(exceptions::throw_new(
            l.exception(Builtin::IllegalArgumentException),
        ));
        c.push(End);
        if matches!(self, Self::Show) {
            field(manager, HEAD, 0, c);
            c.extend([
                LocalSet(child),
                Block(E),
                Loop(E),
                LocalGet(child),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            read(array, child, NAME, c);
            c.extend([LocalGet(2), Call(l.string_equals()), BrIf(1)]);
            read(array, child, LINK, c);
            c.extend([LocalSet(child), Br(0), End, End]);
            read(array, child, PAGE, c);
            c.extend([LocalTee(selected), Call(visible), If(E), Return, End]);
        } else {
            field(
                component,
                if matches!(self, Self::Last | Self::Previous) {
                    LAST
                } else {
                    FIRST
                },
                1,
                c,
            );
            c.extend([LocalTee(selected), RefIsNull, If(E), Return, End]);
        }
        field(component, FIRST, 1, c);
        c.extend([
            LocalSet(child),
            Block(E),
            Loop(E),
            LocalGet(child),
            RefIsNull,
            If(E),
        ]);
        if matches!(self, Self::Previous) {
            field(component, FIRST, 1, c);
            c.push(LocalSet(selected));
        }
        c.extend([
            Br(2),
            End,
            LocalGet(child),
            Call(visible),
            If(E),
            LocalGet(child),
            I32Const(0),
            Call(set),
        ]);
        if matches!(self, Self::Next) {
            field(component, NEXT, child, c);
            c.extend([
                LocalTee(child),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(child),
                LocalSet(selected),
                End,
            ]);
        }
        c.extend([Br(2), End]);
        if matches!(self, Self::Previous) {
            c.extend([LocalGet(child), LocalSet(selected)]);
        }
        field(component, NEXT, child, c);
        c.extend([
            LocalSet(child),
            Br(0),
            End,
            End,
            LocalGet(selected),
            I32Const(1),
            Call(set),
        ]);
        Ok(vec![PAYLOAD; 2])
    }
}
