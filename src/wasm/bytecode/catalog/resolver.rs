use super::*;

pub(super) fn emit<R: Read + Seek>(
    sig: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if sig == OBJECT_ENTITY {
        for i in 0..=4 {
            c.push(W::LocalGet(i));
        }
        c.push(W::Call(virtual_call(
            Builtin::Catalog(Resolver),
            "resolveEntity",
            STAX,
            l,
        )?));
        return Ok(vec![]);
    }
    let (id, aux, result) = match sig {
        SOURCE => (1, 2, 3),
        LS => (4, 3, 6),
        STAX => (2, 1, 5),
        _ => (2, 1, 3),
    };
    let temp = result + 1;
    if sig != LS {
        nonnull(id, l, c);
    }
    if sig == SOURCE {
        c.extend([
            W::LocalGet(id),
            W::Call(word("", l)),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
    }
    let lookup = manager::helper("lookup", LOOKUP, l)?;
    field(class, 0, 0, c);
    if sig == LS {
        // LSResourceResolver allows a missing system ID. Only public
        // entries can match in that case, even with prefer="system".
        c.extend([
            W::I32Const(8),
            W::I32Const(3),
            W::LocalGet(id),
            W::RefIsNull,
            W::Select,
        ]);
    } else {
        c.push(W::I32Const(if sig == SOURCE { 4 } else { 3 }));
    }
    c.extend([
        W::LocalGet(id),
        W::LocalGet(aux),
        W::I32Const(0),
        W::Call(lookup),
        W::LocalTee(result),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    field(class, 1, 0, c);
    c.extend([
        W::Call(word("strict", l)),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    fail(l, c);
    c.push(W::End);
    if sig == SAX || sig == SOURCE {
        field(class, 1, 0, c);
        c.extend([
            W::Call(word("ignore", l)),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
        ]);
        let (reader, init) = collections::constructor(
            class,
            Builtin::Document(Doc::StringReader),
            "(Ljava/lang/String;)V",
            l,
        )?;
        c.extend([
            W::StructNewDefault(reader),
            W::LocalTee(temp),
            W::Call(word("", l)),
            W::Call(init),
        ]);
        input(sig, temp, result, true, l, c);
        c.extend([W::Return, W::End]);
    }
    if sig == SOURCE {
        field(class, 0, 0, c);
        c.extend([
            W::I32Const(5),
            W::LocalGet(id),
            W::LocalGet(aux),
            W::I32Const(0),
            W::Call(lookup),
            W::LocalTee(result),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        fail(l, c);
        c.push(W::End);
    } else {
        c.extend([W::RefNull(NULL_REF), W::Return]);
    }
    c.push(W::End);
    match sig {
        STAX => {
            exceptions::open_catch(c);
            c.push(W::LocalGet(result));
            manager::open(class, l, c)?;
            c.push(W::Return);
            exceptions::close_catch(c);
            c.push(W::Drop);
            field(class, 1, 0, c);
            c.extend([
                W::Call(word("strict", l)),
                W::Call(l.string_equals()),
                W::If(BlockType::Empty),
            ]);
            fail(l, c);
            c.extend([W::End, W::RefNull(NULL_REF)]);
        }
        LS => {
            let input = l.builtin_instance(Builtin::Document(Doc::InputImpl));
            c.extend([W::StructNewDefault(input), W::LocalSet(temp)]);
            store(input, temp, 3, W::LocalGet(result), c);
            c.push(W::LocalGet(temp));
        }
        _ => input(sig, temp, result, false, l, c),
    }
    Ok(vec![PAYLOAD; 2])
}

fn input<R: Read + Seek>(
    sig: &str,
    reader: u32,
    id: u32,
    ignore: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    if sig == SOURCE {
        c.push(if ignore {
            W::RefNull(NULL_REF)
        } else {
            W::StructNewDefault(l.builtin_instance(Builtin::Document(Doc::SaxReaderImpl)))
        });
    }
    c.extend([
        W::RefNull(NULL_REF),
        if ignore {
            W::LocalGet(reader)
        } else {
            W::RefNull(NULL_REF)
        },
        W::LocalGet(id),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(l.builtin_instance(Builtin::Document(Doc::InputSource))),
    ]);
    if sig == SOURCE {
        c.push(W::StructNew(
            l.builtin_instance(Builtin::Document(Doc::SaxSource)),
        ));
    }
}
