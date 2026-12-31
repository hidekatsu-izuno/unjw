use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    const RECT: &str = "java/awt/Rectangle";
    let mut c = vec![];
    let mut locals = vec![];
    let op = match m.name.as_str() {
        "isRectangleContainingRectangle" => 0,
        "computeIntersection" => 1,
        "computeUnion" => 2,
        "computeDifference" => 3,
        _ => bail!("unknown rectangle operation"),
    };
    let pair = op == 0 || op == 3;
    let n = if pair { 2 } else { 5 };
    let dst = n - 1;
    let id = l.classes.load(RECT)?;
    let mut indices = [0; 4];
    for (i, key) in ["x", "y", "width", "height"].into_iter().enumerate() {
        indices[i] = slot(l, class, m, RECT, key, "I")?;
    }
    let mut array = 0;
    if op == 3 {
        array = l.classes.load("[Ljava/awt/Rectangle;")?;
        c.extend([
            LocalGet(1),
            RefIsNull,
            If(BlockType::Empty),
            I32Const(0),
            l.new_array(array),
            Return,
            End,
        ]);
        locals.extend([
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
        ]);
    }
    if pair {
        nonnull(0, l, &mut c);
    }
    nonnull(dst, l, &mut c);
    if op == 3 {
        c.push(Loop(BlockType::Empty));
    }
    c.extend([
        I32Const(op),
        if op == 3 {
            LocalGet(n + 5)
        } else {
            I32Const(0)
        },
    ]);
    if pair {
        for index in indices {
            field(id, index, 0, &mut c);
        }
    } else {
        c.extend((0..4).map(LocalGet));
    }
    for index in indices {
        field(id, index, dst, &mut c);
    }
    c.push(Call(l.import(Import::SwingRectangle)));
    if op == 3 {
        let rect = l.allocate(class, RECT)?;
        let init = l
            .construct(class, &method(RECT, "<init>", "(IIII)V"), rect, rect)?
            .context("difference rectangle")?;
        for i in (n..n + 5).rev() {
            c.push(LocalSet(i));
        }
        c.extend([
            LocalGet(n + 5),
            I32Eqz,
            If(BlockType::Empty),
            LocalGet(n + 4),
            l.new_array(array),
            LocalSet(n + 6),
            LocalGet(n + 4),
            I32Eqz,
            If(BlockType::Empty),
            LocalGet(n + 6),
            Return,
            End,
            End,
            l.new_object(rect),
            LocalTee(n + 7),
            LocalGet(n),
            LocalGet(n + 1),
            LocalGet(n + 2),
            LocalGet(n + 3),
            Call(init),
            LocalGet(n + 6),
            cast(array),
            LocalGet(n + 5),
            LocalGet(n + 7),
            ArraySet(array),
            LocalGet(n + 5),
            I32Const(1),
            I32Add,
            LocalTee(n + 5),
            LocalGet(n + 4),
            I32LtU,
            BrIf(0),
            End,
            LocalGet(n + 6),
        ]);
    } else if op == 0 {
        locals.push(ValType::I32);
        c.extend([LocalSet(n), Drop, Drop, Drop, Drop, LocalGet(n)]);
    } else {
        c.extend([Drop, LocalSet(3), LocalSet(2), LocalSet(1), LocalSet(0)]);
        for (i, index) in indices.into_iter().enumerate() {
            c.extend([
                LocalGet(dst),
                cast(id),
                LocalGet(i as u32),
                store(id, index),
            ]);
        }
        c.push(LocalGet(dst));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
