//! AWT selection offsets, like HTML input offsets, count UTF-16 units.
use super::*;
use crate::wasm::bytecode::documents::throw;
use W::*;
const EMPTY: BlockType = BlockType::Empty;
const EDITOR: Builtin = Builtin::Desktop(TextComponent);
pub(super) const START: u32 = BASE;
pub(super) const END: u32 = BASE + 1;
pub(super) const CARET: u32 = BASE + 2;
pub(super) const READ_ONLY: u32 = BASE + 3;
pub(super) const BACKGROUND_SET: u32 = BASE + 4;
pub(super) const ROWS: u32 = BASE + 5;
pub(super) const BARS: u32 = BASE + 6;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Select,
    All,
    Caret,
    Boundary(bool),
    Selected,
    Editable(bool),
    Replace(bool),
    Set,
}

pub(super) fn normalize<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([
        LocalGet(1),
        RefIsNull,
        If(EMPTY),
        literal("", l),
        LocalSet(1),
        End,
    ]);
}
impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let len = virtual_call(Builtin::String, "length", "()I", l)?;
        let select = virtual_call(EDITOR, "select", "(II)V", l)?;
        match self {
            Self::Select => {
                field(class, TEXT, 0, c);
                c.extend([Call(len), LocalSet(3)]);
                for (arg, min) in [(1, I32Const(0)), (2, LocalGet(1))] {
                    c.extend([
                        LocalGet(arg),
                        min.clone(),
                        LocalGet(arg),
                        min,
                        I32GtS,
                        Select,
                        LocalTee(arg),
                        LocalGet(3),
                        LocalGet(arg),
                        LocalGet(3),
                        I32LtS,
                        Select,
                        LocalSet(arg),
                    ]);
                }
                for (slot, arg) in [(START, 1), (END, 2), (CARET, 2)] {
                    put(class, 0, slot, LocalGet(arg), c);
                }
                return Ok(vec![ValType::I32]);
            }
            Self::All => {
                c.extend([LocalGet(0), I32Const(0)]);
                field(class, TEXT, 0, c);
                c.extend([Call(len), Call(select)]);
            }
            Self::Boundary(start) => {
                c.push(LocalGet(0));
                if start {
                    c.push(LocalGet(1));
                    field(class, END, 0, c);
                } else {
                    field(class, START, 0, c);
                    c.push(LocalGet(1));
                }
                c.push(Call(select));
            }
            Self::Caret => {
                c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                throw(Builtin::IllegalArgumentException, l, c);
                c.extend([End, LocalGet(0), LocalGet(1), LocalGet(1), Call(select)]);
            }
            Self::Selected => {
                for slot in [TEXT, START, END] {
                    field(class, slot, 0, c);
                }
                c.push(Call(virtual_call(
                    Builtin::String,
                    "substring",
                    "(II)Ljava/lang/String;",
                    l,
                )?));
            }
            Self::Editable(write) => {
                if write {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        I32Eqz,
                        store(class, READ_ONLY),
                    ]);
                } else {
                    field(class, READ_ONLY, 0, c);
                    c.push(I32Eqz);
                }
            }
            Self::Set => {
                normalize(l, c);
                put(class, 0, TEXT, LocalGet(1), c);
                c.push(LocalGet(0));
                field(class, START, 0, c);
                field(class, END, 0, c);
                c.push(Call(select));
            }
            Self::Replace(insert) => {
                c.push(LocalGet(0));
                field(class, TEXT, 0, c);
                c.extend([
                    I32Const(0),
                    LocalGet(2),
                    Call(virtual_call(
                        Builtin::String,
                        "substring",
                        "(II)Ljava/lang/String;",
                        l,
                    )?),
                    LocalGet(1),
                ]);
                field(class, TEXT, 0, c);
                c.extend([
                    LocalGet(if insert { 2 } else { 3 }),
                    Call(virtual_call(
                        Builtin::String,
                        "substring",
                        "(I)Ljava/lang/String;",
                        l,
                    )?),
                    Call(l.concatenate_strings(3)),
                    Call(virtual_call(EDITOR, "setText", "(Ljava/lang/String;)V", l)?),
                ]);
            }
        }
        Ok(vec![])
    }
}

pub(super) fn render<R: Read + Seek>(
    node: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let text = l.classes.load_builtin(EDITOR);
    let area = l.classes.load_builtin(Builtin::Desktop(TextArea));
    c.extend([
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(text)),
        If(EMPTY),
        literal("edit\t", l),
    ]);
    field(text, ID, node, c);
    c.extend([Call(number), literal("\tfalse", l), literal("\ttrue", l)]);
    field(text, READ_ONLY, node, c);
    c.push(TypedSelect(PAYLOAD));
    for slot in [ROWS, BARS, START, END, CARET] {
        c.push(literal("\t", l));
        if slot >= ROWS {
            c.extend([
                LocalGet(node),
                RefTestNonNull(HeapType::Concrete(area)),
                If(BlockType::Result(ValType::I32)),
            ]);
            field(area, slot, node, c);
            c.extend([Else, I32Const(0), End]);
        } else {
            field(text, slot, node, c);
        }
        c.push(Call(number));
    }
    c.push(Call(l.concatenate_strings(13)));
    display::send(to_chars, exchange, c);
    ime::render(text,node,number,to_chars,exchange,l,c);
    c.push(End);
}

pub(super) fn receive<R: Read + Seek>(
    node: u32,
    op: u32,
    buffer: u32,
    length: u32,
    listener: u32,
    event: u32,
    tmp: u32,
    value: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let text = l.classes.load_builtin(EDITOR);
    let chars = l.classes.load("[C")?;
    // Selection-only updates must not fire TextEvents. Apply the new state
    // before invoking either listener so callbacks see a consistent snapshot.
    c.extend([
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(text)),
        If(EMPTY),
    ]);
    ime::receive(text,node,op,buffer,length,event,listener,value,l,c)?;
    for rich in [false, true] {
        let action = if rich { 14 } else { 1 };
        c.extend([
            LocalGet(op),
            I32Const(action),
            I32Sub,
            I32Const(1),
            I32LeU,
            If(EMPTY),
            LocalGet(buffer),
            I32Const(if rich { 5 } else { 2 }),
            LocalGet(length),
            I32Const(if rich { 5 } else { 2 }),
            I32Sub,
            Call(value),
            LocalSet(event),
        ]);
        field(text, READ_ONLY, node, c);
        c.extend([If(EMPTY)]);
        field(text, TEXT, node, c);
        c.extend([LocalSet(event), End]);
        if rich {
            // Reject out-of-date selection offsets if the read-only field
            // was replaced on the server while an edit was in flight.
            c.extend([
                LocalGet(node),
                LocalGet(buffer),
                cast(chars),
                I32Const(2),
                ArrayGetU(chars),
                LocalGet(buffer),
                cast(chars),
                I32Const(3),
                ArrayGetU(chars),
            ]);
        }
        field(text, TEXT, node, c);
        c.extend([
            LocalGet(event),
            Call(l.string_equals()),
            I32Eqz,
            LocalSet(tmp),
        ]);
        put(text, node, TEXT, LocalGet(event), c);
        if rich {
            c.push(Call(virtual_call(EDITOR, "select", "(II)V", l)?));
            c.extend([
                LocalGet(buffer),
                cast(chars),
                I32Const(4),
                ArrayGetU(chars),
                If(EMPTY),
                LocalGet(node),
                cast(text),
            ]);
            field(text, START, node, c);
            c.extend([store(text, CARET), End]);
        } else {
            c.extend([
                LocalGet(node),
                I32Const(i32::MAX),
                I32Const(i32::MAX),
                Call(virtual_call(EDITOR, "select", "(II)V", l)?),
            ]);
        }
        c.extend([LocalGet(tmp), If(EMPTY)]);
        access::text::changed(text, node, l, c)?;
        controls::text_event(node, l, c)?;
        c.extend([End, LocalGet(op), I32Const(action), I32Eq, If(EMPTY)]);
        display::notify(text, node, false, l, c)?;
        c.extend([End, End]);
    }
    c.push(End);
    Ok(())
}
