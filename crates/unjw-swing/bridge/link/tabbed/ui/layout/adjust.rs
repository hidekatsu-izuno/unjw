//! Adjustment hooks for protected TabbedPaneLayout methods.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = LAYOUT;
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    // Reserve up to four parameters, leaving common scratch slots across hooks.
    if matches!(k, "rotateTabRuns" | "padSelectedTab") {
        locals.extend([ValType::I32; 2]);
    }
    locals.extend([
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::F32,
    ]);
    let rect = l.classes.load(RECT)?;
    let ints = l.classes.load("[I")?;
    let rects = l.classes.load(spec::RECTS)?;
    let basic = l.classes.load(BASIC)?;
    get!("delegate", BASIC_TYPE);
    c.push(LocalSet(5));
    field(
        basic,
        read_slot(l, class, m, BASIC, "tabRuns", "[I")?,
        5,
        &mut c,
    );
    c.push(LocalSet(6));
    field(
        basic,
        read_slot(l, class, m, BASIC, "rects", spec::RECTS)?,
        5,
        &mut c,
    );
    c.push(LocalSet(7));
    read!(BASIC, 5, "runCount");
    c.push(LocalSet(9));
    macro_rules! at {
        ($idx:expr) => {
            c.extend([
                LocalGet(7),
                cast(rects),
                LocalGet($idx),
                ArrayGet(rects),
                LocalSet(8),
            ])
        };
    }
    macro_rules! assign {
        ($key:expr) => {
            store(rect, slot(l, class, m, RECT, $key, "I")?)
        };
    }
    macro_rules! step {
        ($idx:expr) => {
            c.extend([LocalGet($idx), I32Const(1), I32Add, LocalSet($idx)])
        };
    }
    macro_rules! end_of {
        ($pos:expr,$len:expr) => {{
            read!(RECT, 8, $pos);
            read!(RECT, 8, $len);
            c.push(I32Add);
        }};
    }
    match k {
        "rotateTabRuns" => {
            c.extend([
                LocalGet(9),
                I32Const(2),
                I32LtS,
                If(EMPTY),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(10),
                LocalGet(2),
                I32GeS,
                BrIf(1),
                LocalGet(6),
                cast(ints),
                I32Const(0),
                ArrayGet(ints),
                LocalSet(11),
                LocalGet(6),
                cast(ints),
                I32Const(0),
                LocalGet(6),
                cast(ints),
                I32Const(1),
                LocalGet(9),
                I32Const(1),
                I32Sub,
                W::ArrayCopy {
                    array_type_index_dst: ints,
                    array_type_index_src: ints,
                },
                LocalGet(6),
                cast(ints),
                LocalGet(9),
                I32Const(1),
                I32Sub,
                LocalGet(11),
                ArraySet(ints),
            ]);
            step!(10);
            c.extend([Br(0), End, End]);
        }
        "padSelectedTab" => {
            c.extend([LocalGet(2), I32Const(0), I32LtS, If(EMPTY), Return, End]);
            at!(2);
            c.extend([
                LocalGet(5),
                LocalGet(1),
                call!(BASIC, "getSelectedTabPadInsets", spec::GET_INSETS),
                LocalSet(6),
            ]);
            for (pos, len, a, b) in [
                ("x", "width", "left", "right"),
                ("y", "height", "top", "bottom"),
            ] {
                c.extend([LocalGet(8), cast(rect)]);
                read!(RECT, 8, pos);
                read!(INS, 6, a);
                c.extend([I32Sub, assign!(pos), LocalGet(8), cast(rect)]);
                read!(RECT, 8, len);
                read!(INS, 6, a);
                read!(INS, 6, b);
                c.extend([I32Add, I32Add, assign!(len)]);
            }
            field(
                basic,
                read_slot(l, class, m, BASIC, "tabPane", OWNER)?,
                5,
                &mut c,
            );
            c.extend([
                LocalTee(7),
                call!(PANE, "getTabLayoutPolicy", "()I"),
                If(EMPTY),
                Return,
                End,
                LocalGet(7),
                call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(6),
                LocalGet(1),
                I32Const(1),
                I32And,
                If(EMPTY),
            ]);
            for (pos, len, a, b, extent) in [
                ("x", "width", "left", "right", "getWidth"),
                ("y", "height", "top", "bottom", "getHeight"),
            ] {
                if pos == "y" {
                    c.push(Else);
                }
                end_of!(pos, len);
                c.extend([LocalGet(7), call!(AWT, extent, "()I")]);
                read!(INS, 6, b);
                c.extend([
                    I32Sub,
                    static_call!("java/lang/Math", "min", "(II)I"),
                    LocalSet(10),
                    LocalGet(8),
                    cast(rect),
                ]);
                read!(RECT, 8, pos);
                read!(INS, 6, a);
                c.extend([
                    static_call!("java/lang/Math", "max", "(II)I"),
                    assign!(pos),
                    LocalGet(8),
                    cast(rect),
                    LocalGet(10),
                ]);
                read!(RECT, 8, pos);
                c.extend([I32Sub, assign!(len)]);
            }
            c.push(End);
        }
        "padTabRun" | "normalizeTabRuns" => {
            c.extend([LocalGet(1), I32Const(1), I32And, If(EMPTY)]);
            for (pos, len, max) in [
                ("x", "width", "maxTabWidth"),
                ("y", "height", "maxTabHeight"),
            ] {
                if pos == "y" {
                    c.push(Else);
                }
                if k == "padTabRun" {
                    at!(3);
                    end_of!(pos, len);
                    c.push(LocalSet(10));
                    at!(2);
                    read!(RECT, 8, pos);
                    c.extend([
                        LocalSet(11),
                        LocalGet(4),
                        LocalGet(10),
                        I32Sub,
                        F32ConvertI32S,
                        LocalGet(10),
                        LocalGet(11),
                        I32Sub,
                        F32ConvertI32S,
                        F32Div,
                        LocalSet(15),
                        LocalGet(2),
                        LocalSet(12),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(12),
                        LocalGet(3),
                        I32GtS,
                        BrIf(1),
                    ]);
                    at!(12);
                    c.extend([
                        LocalGet(8),
                        cast(rect),
                        LocalGet(11),
                        assign!(pos),
                        LocalGet(8),
                        cast(rect),
                        LocalGet(12),
                        LocalGet(3),
                        I32Eq,
                        If(INT),
                        LocalGet(4),
                        LocalGet(11),
                        I32Sub,
                        Else,
                    ]);
                    read!(RECT, 8, len);
                    read!(RECT, 8, len);
                    c.extend([
                        F32ConvertI32S,
                        LocalGet(15),
                        F32Mul,
                        static_call!("java/lang/Math", "round", "(F)I"),
                        I32Add,
                        End,
                        assign!(len),
                    ]);
                    end_of!(pos, len);
                    c.push(LocalSet(11));
                    step!(12);
                    c.extend([Br(0), End, End]);
                } else {
                    c.extend([
                        LocalGet(9),
                        I32Const(1),
                        I32LeS,
                        If(EMPTY),
                        Return,
                        End,
                        LocalGet(9),
                        I32Const(1),
                        I32Sub,
                        LocalSet(10),
                        I32Const(5),
                        LocalSet(11),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(5),
                        LocalGet(2),
                        LocalGet(10),
                        call!(BASIC, "lastTabInRun", "(II)I"),
                        LocalSet(12),
                        LocalGet(5),
                        LocalGet(2),
                        LocalGet(10),
                        I32Const(1),
                        I32Sub,
                        call!(BASIC, "lastTabInRun", "(II)I"),
                        LocalSet(13),
                    ]);
                    at!(12);
                    c.push(LocalGet(4));
                    end_of!(pos, len);
                    c.push(I32Sub);
                    read!(BASIC, 5, max);
                    c.extend([
                        LocalGet(11),
                        I32Mul,
                        I32Const(if pos == "x" { 4 } else { 2 }),
                        I32DivS,
                        I32GtS,
                        LocalGet(13),
                        LocalGet(6),
                        cast(ints),
                        LocalGet(10),
                        I32Const(1),
                        I32Sub,
                        ArrayGet(ints),
                        I32GtS,
                        I32And,
                        If(EMPTY),
                        LocalGet(6),
                        cast(ints),
                        LocalGet(10),
                        LocalGet(13),
                        ArraySet(ints),
                        LocalGet(3),
                        LocalSet(14),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(13),
                        LocalGet(12),
                        I32GtS,
                        BrIf(1),
                    ]);
                    at!(13);
                    c.extend([LocalGet(8), cast(rect), LocalGet(14), assign!(pos)]);
                    end_of!(pos, len);
                    c.push(LocalSet(14));
                    step!(13);
                    c.extend([
                        Br(0),
                        End,
                        End,
                        Else,
                        LocalGet(10),
                        LocalGet(9),
                        I32Const(1),
                        I32Sub,
                        I32Eq,
                        BrIf(2),
                        End,
                        LocalGet(10),
                        I32Const(1),
                        I32Sub,
                        LocalTee(10),
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(9),
                        I32Const(1),
                        I32Sub,
                        LocalSet(10),
                    ]);
                    step!(11);
                    c.extend([End, Br(0), End, End]);
                }
            }
            c.push(End);
        }
        _ => bail!("unsupported tab layout hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
