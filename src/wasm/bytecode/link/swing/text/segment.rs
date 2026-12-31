use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let array = slot(l, class, m, SEGMENT, "array", "[C")?;
    let offset = slot(l, class, m, SEGMENT, "offset", "I")?;
    let count = slot(l, class, m, SEGMENT, "count", "I")?;
    let partial = slot(l, class, m, SEGMENT, "partialReturn", "Z")?;
    let pos = slot(l, class, m, SEGMENT, "pos", "I")?;
    let chars = l.classes.load("[C")?;
    let mut locals = vec![];
    macro_rules! get {
        ($idx:expr) => {
            field(class, $idx, 0, &mut c)
        };
    }
    macro_rules! end_index {
        () => {{
            get!(offset);
            get!(count);
            c.push(I32Add);
        }};
    }
    match key {
        "<init>" => {
            if m.descriptor != "()V" {
                for (idx, arg) in [(array, 1), (offset, 2), (count, 3)] {
                    c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, idx)]);
                }
            }
        }
        "getBeginIndex" => get!(offset),
        "getEndIndex" => end_index!(),
        "getIndex" => get!(pos),
        "length" => get!(count),
        "isPartialReturn" => get!(partial),
        "setPartialReturn" => {
            c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, partial)])
        }
        "toString" => {
            get!(array);
            c.extend([RefIsNull, If(EMPTY), literal(l, ""), Return, End]);
            get!(array);
            get!(offset);
            get!(count);
            c.push(Call(l.call(
                class,
                &method(STRING, "valueOf", "([CII)Ljava/lang/String;"),
                false,
            )?));
        }
        "clone" | "subSequence" => {
            let sub = key == "subSequence";
            let tmp = if sub { 3 } else { 1 };
            if sub {
                c.extend([LocalGet(1), I32Const(0), I32LtS, LocalGet(2)]);
                get!(count);
                c.extend([
                    I32GtS,
                    I32Or,
                    LocalGet(1),
                    LocalGet(2),
                    I32GtS,
                    I32Or,
                    If(EMPTY),
                ]);
                throw(Builtin::StringIndexOutOfBoundsException, l, &mut c);
                c.push(End);
            }
            l.allocate(class, SEGMENT)?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(class), LocalSet(tmp)]);
            for idx in [array, offset, count, partial, pos] {
                if sub && (idx == partial || idx == pos) {
                    continue;
                }
                c.extend([LocalGet(tmp), cast(class)]);
                if sub && idx == count {
                    c.extend([LocalGet(2), LocalGet(1), I32Sub]);
                } else {
                    get!(idx);
                    if sub && idx == offset {
                        c.extend([LocalGet(1), I32Add]);
                    }
                }
                c.push(store(class, idx));
            }
            c.push(LocalGet(tmp));
        }
        "charAt" => {
            c.push(LocalGet(1));
            get!(count);
            c.extend([I32GeU, If(EMPTY)]);
            throw(Builtin::StringIndexOutOfBoundsException, l, &mut c);
            c.push(End);
            get!(array);
            c.push(cast(chars));
            get!(offset);
            c.extend([LocalGet(1), I32Add, ArrayGetU(chars)]);
        }
        _ => {
            let tmp = if key == "setIndex" { 2 } else { 1 };
            locals.push(ValType::I32);
            match key {
                "setIndex" => {
                    c.push(LocalGet(1));
                    get!(offset);
                    c.extend([I32LtS, LocalGet(1)]);
                    end_index!();
                    c.extend([I32GtS, I32Or, If(EMPTY)]);
                    throw(Builtin::IllegalArgumentException, l, &mut c);
                    c.extend([End, LocalGet(1)]);
                }
                "first" => get!(offset),
                "last" => {
                    end_index!();
                    get!(count);
                    c.extend([I32Eqz, I32Eqz, I32Sub]);
                }
                "previous" => {
                    get!(pos);
                    get!(offset);
                    c.extend([I32Eq, If(EMPTY), I32Const(65535), Return, End]);
                    get!(pos);
                    c.extend([I32Const(1), I32Sub]);
                }
                "next" => {
                    get!(pos);
                    c.extend([I32Const(1), I32Add, LocalTee(tmp)]);
                    end_index!();
                    c.extend([I32GtS, If(BlockType::Result(ValType::I32))]);
                    end_index!();
                    c.extend([Else, LocalGet(tmp), End]);
                }
                "current" => get!(pos),
                _ => bail!("unknown segment operation"),
            }
            c.extend([
                LocalSet(tmp),
                LocalGet(0),
                cast(class),
                LocalGet(tmp),
                store(class, pos),
            ]);
            get!(count);
            c.extend([I32Eqz, LocalGet(tmp)]);
            end_index!();
            c.extend([I32GeS, I32Or, If(EMPTY), I32Const(65535), Return, End]);
            get!(array);
            c.extend([cast(chars), LocalGet(tmp), ArrayGetU(chars)]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
