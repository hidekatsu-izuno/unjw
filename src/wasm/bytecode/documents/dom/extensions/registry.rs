use super::*;

pub(super) fn provider<R: Read + Seek>(i: usize, l: &mut Linker<R>, c: &mut Code) {
    let class = instance(DomProvider, l);
    let g = if let Some(g) = l.dom_providers[i] {
        g
    } else {
        let key = format!("org/w3c/dom/bootstrap/DOMImplementationRegistry/provider/{i}");
        let g = l.builtin_global(&key, Value::Ref(class));
        l.dom_providers[i] = Some(g);
        g
    };
    c.extend([
        W::GlobalGet(g),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(1 << i),
        W::StructNew(class),
        W::GlobalSet(g),
        W::End,
        W::GlobalGet(g),
    ]);
}

// Concatenate two snapshots. Each registry owns its source list.
fn grow(a: u32, dst: u32, size: W<'static>, tmp: u32, c: &mut Code) {
    c.extend([
        W::LocalGet(dst),
        cast(a),
        W::ArrayLen,
        size,
        W::I32Add,
        W::ArrayNewDefault(a),
        W::LocalTee(tmp),
        cast(a),
        W::I32Const(0),
        W::LocalGet(dst),
        cast(a),
        W::I32Const(0),
        W::LocalGet(dst),
        cast(a),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_dst: a,
            array_type_index_src: a,
        },
    ]);
}
pub(super) fn emit<R: Read + Seek>(
    action: Action,
    k: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let a = l.classes.load("[Ljava/lang/Object;")?;
    let mut locals = vec![];
    match action {
        Action::Feature(get) => {
            string_chars(1, true, l, c)?;
            string_chars(2, true, l, c)?;
            c.extend([W::I32Const(0), W::Call(l.import(Import::DomFeatures))]);
            field(k, 0, 0, c);
            c.extend([W::I32And, W::I32Eqz, W::I32Eqz]);
            if get {
                c.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(0),
                    W::Else,
                    NULL,
                    W::End,
                ]);
            }
        }
        Action::List(item) => {
            field(k, 0, 0, c);
            c.extend([cast(a), W::ArrayLen]);
            if item {
                c.extend([
                    W::LocalGet(1),
                    W::I32LeU,
                    W::If(BlockType::Empty),
                    NULL,
                    W::Return,
                    W::End,
                ]);
                field(k, 0, 0, c);
                c.extend([cast(a), W::LocalGet(1), W::ArrayGet(a)]);
            }
        }
        Action::AddSource | Action::Registry(_) => {
            locals.extend([
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ]);
            const SOURCES: u32 = 2;
            const I: u32 = 3;
            const ITEMS: u32 = 4;
            const LEN: u32 = 5;
            const MASK: u32 = 6;
            const PART: u32 = 7;
            const TMP: u32 = 8;
            const J: u32 = 9;
            const COUNT: u32 = 10;
            field(k, 0, 0, c);
            c.extend([
                W::LocalTee(SOURCES),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::ArrayNewDefault(a),
                W::LocalSet(SOURCES),
                W::End,
            ]);
            let list = matches!(action, Action::Registry(true));
            if let Action::Registry(_) = action {
                string_chars(1, true, l, c)?;
                c.extend([
                    NULL_CHARS,
                    W::I32Const(1),
                    W::Call(l.import(Import::DomFeatures)),
                    W::LocalSet(MASK),
                ]);
                if l.classes.target_release() == 8 {
                    // The Java 8 PSVI provider does not expose traversal or events.
                    c.extend([
                        W::LocalGet(MASK),
                        W::I32Const(6),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::I32Const(2),
                        W::LocalSet(MASK),
                        W::End,
                    ]);
                }
                if list {
                    c.extend([
                        W::LocalGet(MASK),
                        W::I32Popcnt,
                        W::ArrayNewDefault(a),
                        W::LocalSet(ITEMS),
                    ]);
                }
                for i in 0..4 {
                    c.extend([
                        W::LocalGet(MASK),
                        W::I32Const(1 << i),
                        W::I32And,
                        W::If(BlockType::Empty),
                    ]);
                    if list {
                        c.extend([W::LocalGet(ITEMS), cast(a), W::LocalGet(LEN)]);
                    }
                    provider(i, l, c);
                    if list {
                        c.extend([
                            W::ArraySet(a),
                            W::LocalGet(LEN),
                            W::I32Const(1),
                            W::I32Add,
                            W::LocalSet(LEN),
                        ]);
                    } else {
                        c.push(W::Return);
                    }
                    c.push(W::End);
                }
            } else {
                nonnull(1, l, c);
            }
            c.extend([
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(I),
                W::LocalGet(SOURCES),
                cast(a),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(SOURCES),
                cast(a),
                W::LocalGet(I),
                W::ArrayGet(a),
                W::LocalGet(1),
            ]);
            if matches!(action, Action::AddSource) {
                c.extend([W::RefEq, W::If(BlockType::Empty), W::Return, W::End]);
            } else if !list {
                c.extend([
                    call(
                        DOMImplementationSource,
                        "getDOMImplementation",
                        "(Ljava/lang/String;)Lorg/w3c/dom/DOMImplementation;",
                        l,
                    )?,
                    W::LocalTee(PART),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(PART),
                    W::Return,
                    W::End,
                ]);
            } else {
                c.extend([
                    call(
                        DOMImplementationSource,
                        "getDOMImplementationList",
                        "(Ljava/lang/String;)Lorg/w3c/dom/DOMImplementationList;",
                        l,
                    )?,
                    W::LocalTee(PART),
                    call(DOMImplementationList, "getLength", "()I", l)?,
                    W::LocalSet(COUNT),
                ]);
                grow(a, ITEMS, W::LocalGet(COUNT), TMP, c);
                c.extend([
                    W::LocalGet(TMP),
                    W::LocalSet(ITEMS),
                    W::I32Const(0),
                    W::LocalSet(J),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(J),
                    W::LocalGet(COUNT),
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(ITEMS),
                    cast(a),
                    W::LocalGet(LEN),
                    W::LocalGet(PART),
                    W::LocalGet(J),
                    call(
                        DOMImplementationList,
                        "item",
                        "(I)Lorg/w3c/dom/DOMImplementation;",
                        l,
                    )?,
                    W::ArraySet(a),
                    W::LocalGet(LEN),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(LEN),
                    W::LocalGet(J),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(J),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
            c.extend([
                W::LocalGet(I),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(I),
                W::Br(0),
                W::End,
                W::End,
            ]);
            if matches!(action, Action::AddSource) {
                grow(a, SOURCES, W::I32Const(1), TMP, c);
                c.extend([
                    W::LocalGet(TMP),
                    cast(a),
                    W::LocalGet(I),
                    W::LocalGet(1),
                    W::ArraySet(a),
                ]);
                put(k, 0, W::LocalGet(TMP), c);
            } else if list {
                c.extend([W::LocalGet(ITEMS), W::StructNew(instance(ProviderList, l))]);
            } else {
                c.push(NULL);
            }
        }
        _ => unreachable!(),
    }
    Ok(locals)
}
