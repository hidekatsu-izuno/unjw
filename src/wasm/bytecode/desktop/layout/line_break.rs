//! LineBreakMeasurer keeps the caller's paragraph offsets when asking the
//! supplied BreakIterator for boundaries, even after an edit.
use super::*;

const EMPTY: BlockType = BlockType::Empty;
const ITER: u32 = 3;
const CURSOR: u32 = 5;

pub(super) fn reset<R: Read + Seek>(
    class: u32,
    tl: u32,
    update: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let cursor = l.builtin_instance(Builtin::Text(TextClass::CharArrayIterator));
    if !update {
        c.extend([
            LocalGet(0),
            cast(class),
            StructNewDefault(cursor),
            store(class, CURSOR),
        ]);
    }
    // Reuse the iterator on insert/delete. A BreakIterator may retain a
    // reference to it. The text is the private, numerically shaped copy.
    for slot in 0..4 {
        field(class, CURSOR, 0, c);
        c.push(cast(cursor));
        if slot == 0 {
            read_layout(class, tl, 2, c);
            let string = l.classes.load_builtin(Builtin::String);
            c.extend([
                cast(string),
                StructGet {
                    struct_type_index: string,
                    field_index: 0,
                },
            ]);
        } else {
            field(class, 1, 0, c);
            if slot == 2 {
                read_layout(class, tl, 0, c);
                c.push(I32Add);
            }
        }
        c.push(store(cursor, slot));
    }
    field(class, ITER, 0, c);
    field(class, CURSOR, 0, c);
    c.push(Call(virtual_call(
        BI,
        "setText",
        "(Ljava/text/CharacterIterator;)V",
        l,
    )?));
    Ok(())
}

pub(super) fn next<R: Read + Seek>(
    class: u32,
    tl: u32,
    layout: bool,
    full: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let start = if full { 4 } else { 2 };
    let end = start + 1;
    let limit = start + 2;
    let scratch = start + 3;
    field(class, 2, 0, c);
    c.push(LocalSet(start));
    read_layout(class, tl, 0, c);
    field(class, 1, 0, c);
    c.extend([
        I32Add,
        LocalSet(limit),
        LocalGet(start),
        LocalSet(end),
        LocalGet(start),
        LocalGet(limit),
        I32LtS,
        If(EMPTY),
    ]);
    if full {
        c.extend([LocalGet(2), LocalGet(start), I32LeS]);
        invalid("offsetLimit must be after current position", l, c);
    }
    break_index(class, tl, start, 1, l, c);
    c.extend([LocalTee(end), LocalGet(limit), I32LtS, If(EMPTY)]);
    read_layout(class, tl, 2, c);
    c.push(LocalGet(end));
    field(class, 1, 0, c);
    c.extend([
        I32Sub,
        Call(virtual_call(Builtin::String, "charAt", "(I)C", l)?),
        Call(static_call(
            class,
            Builtin::by_name("java/lang/Character").unwrap(),
            "isWhitespace",
            "(C)Z",
            l,
        )?),
        If(EMPTY),
    ]);
    // Whitespace can extend the line beyond the measured advance. The
    // iterator decides whether to include one space or an entire sequence.
    field(class, ITER, 0, c);
    c.extend([
        LocalGet(end),
        Call(virtual_call(BI, "following", "(I)I", l)?),
        LocalSet(end),
        Else,
        LocalGet(end),
        I32Const(1),
        I32Add,
        LocalGet(limit),
        I32Eq,
        If(BlockType::Result(I)),
    ]);
    field(class, ITER, 0, c);
    c.extend([Call(virtual_call(BI, "last", "()I", l)?), Drop]);
    field(class, ITER, 0, c);
    c.extend([Call(virtual_call(BI, "previous", "()I", l)?), Else]);
    field(class, ITER, 0, c);
    c.extend([
        LocalGet(end),
        I32Const(1),
        I32Add,
        Call(virtual_call(BI, "preceding", "(I)I", l)?),
        End,
        LocalTee(limit),
        LocalGet(start),
        I32GtS,
        If(EMPTY),
        LocalGet(limit),
        LocalSet(end),
        Else,
    ]);
    if full {
        c.extend([LocalGet(3), If(EMPTY), LocalGet(start), LocalSet(end), Else]);
    }
    c.extend([
        LocalGet(end),
        LocalGet(start),
        I32LeS,
        If(EMPTY),
        // A forced break must consume a character, even when its advance
        // exceeds the line width. Keep the caller's line iterator untouched.
        Call(static_call(
            class,
            BI,
            "getCharacterInstance",
            "()Ljava/text/BreakIterator;",
            l,
        )?),
        LocalTee(scratch),
    ]);
    read_layout(class, tl, 2, c);
    c.extend([
        Call(virtual_call(BI, "setText", "(Ljava/lang/String;)V", l)?),
        LocalGet(scratch),
        LocalGet(start),
    ]);
    // The snapshot is zero-based, the source iterator need not be.
    field(class, 1, 0, c);
    c.extend([I32Sub, Call(virtual_call(BI, "following", "(I)I", l)?)]);
    field(class, 1, 0, c);
    c.extend([I32Add, LocalSet(end), End]);
    if full {
        c.push(End);
    }
    c.extend([End, End, End, End]);
    if layout {
        c.extend([
            LocalGet(start),
            LocalGet(end),
            I32Eq,
            If(EMPTY),
            NIL,
            Return,
            End,
        ]);
    }
    if full {
        c.extend([
            LocalGet(end),
            LocalGet(2),
            I32GtS,
            If(EMPTY),
            LocalGet(2),
            LocalSet(end),
            End,
        ]);
    }
    if layout {
        runs::range(class, tl, start, end, scratch, l, c)?;
        c.extend([LocalGet(0), cast(class), LocalGet(end), store(class, 2)]);
    } else {
        c.push(LocalGet(end));
    }
    Ok(vec![I, I, I, PAYLOAD])
}
