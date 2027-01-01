//! Recognize a single inserted/removed run using a common prefix and suffix.
//! Replacements retain the complete new snapshot and fire contentsChanged.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    if m.name == "sameEntry" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(FILE, "equals", "(Ljava/lang/Object;)Z"),
            If(BlockType::Result(INT)),
            LocalGet(0),
            call!(FILE, "getName", GET_TEXT),
            LocalGet(1),
            call!(FILE, "getName", GET_TEXT),
            call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
            Else,
            I32Const(0),
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    // 1 replacement, 2 old cache, 3/4 sizes, 5 first change, 6/7 end indices.
    locals.extend([PAYLOAD, INT, INT, INT, INT, INT]);
    let cache = slot(l, class, m, MODEL, "fileCache", LIST)?;
    field(class, cache, 0, &mut c);
    c.extend([
        LocalTee(2),
        call!(VECTOR, "size", "()I"),
        LocalTee(3),
        LocalSet(6),
        LocalGet(1),
        call!(VECTOR, "size", "()I"),
        LocalTee(4),
        LocalSet(7),
    ]);
    let same = l.call(class, &method(MODEL, "sameEntry", spec::TWO_FILES), false)?;
    for prefix in [true, false] {
        c.extend([
            Block(E),
            Loop(E),
            LocalGet(5),
            LocalGet(6),
            I32GeS,
            BrIf(1),
            LocalGet(5),
            LocalGet(7),
            I32GeS,
            BrIf(1),
        ]);
        for (vec, end) in [(2, 6), (1, 7)] {
            c.push(LocalGet(vec));
            if prefix {
                c.push(LocalGet(5));
            } else {
                c.extend([LocalGet(end), I32Const(1), I32Sub]);
            }
            c.push(call!(VECTOR, "get", AT));
        }
        c.extend([Call(same), I32Eqz, BrIf(1)]);
        if prefix {
            c.extend([LocalGet(5), I32Const(1), I32Add, LocalSet(5)]);
        } else {
            for id in [6, 7] {
                c.extend([LocalGet(id), I32Const(1), I32Sub, LocalSet(id)]);
            }
        }
        c.extend([Br(0), End, End]);
    }
    c.extend([
        LocalGet(5),
        LocalGet(6),
        I32Eq,
        LocalGet(5),
        LocalGet(7),
        I32Eq,
        I32And,
        If(E),
        Return,
        End,
        LocalGet(0),
        cast(class),
        LocalGet(1),
        store(class, cache),
    ]);
    for key in ["files", "directories"] {
        c.extend([
            LocalGet(0),
            cast(class),
            RefNull(NULL_REF),
            store(class, slot(l, class, m, MODEL, key, LIST)?),
        ]);
    }
    for (start, end, op) in [(6, 7, "fireIntervalAdded"), (7, 6, "fireIntervalRemoved")] {
        c.extend([LocalGet(5), LocalGet(start), I32Eq]);
        if start == 7 {
            // A trailing truncation uses the full contents notification unless empty.
            c.extend([
                LocalGet(5),
                LocalGet(4),
                I32LtS,
                LocalGet(4),
                I32Eqz,
                I32Or,
                I32And,
            ]);
        }
        c.extend([
            If(E),
            LocalGet(0),
            LocalGet(0),
            LocalGet(5),
            LocalGet(end),
            I32Const(1),
            I32Sub,
            call!(list_api::BASE, op, list_api::FIRE_DESC),
            Return,
            End,
        ]);
    }
    c.extend([LocalGet(0), call!(MODEL, "fireContentsChanged", "()V"), End]);
    Ok(Body::new(locals, c))
}
