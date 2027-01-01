use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let utility = n == b::GRAPHICS;
    let g = if utility { 0 } else { 2 };
    let next = if utility {
        l.signature(&m.descriptor)?.params.len() as u32
    } else {
        7
    };
    let saved = next;
    let mode = next + 1;
    locals.extend([PAYLOAD, I, PAYLOAD]);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MODEL)?.0)
        };
    }
    macro_rules! model {
        ($k:expr) => {
            c.extend([
                LocalGet(1),
                call!(BUTTON, "getModel", GET_MODEL),
                call!(MODEL, $k, "()Z"),
            ])
        };
    }
    macro_rules! get {
        ($key:expr) => {{
            let owner = if matches!(n, b::RADIO | b::ROLLOVER | b::TOGGLE) {
                b::BUTTON
            } else {
                n
            };
            field(
                l.classes.load(owner)?,
                read_slot(l, class, m, owner, $key, COLOR)?,
                0,
                &mut c,
            )
        }};
    }
    match n {
        b::GRAPHICS if k == "drawBezel" => c.extend([
            LocalGet(5),
            LocalGet(6),
            I32Const(1),
            I32Shl,
            I32Or,
            LocalSet(mode),
        ]),
        b::GRAPHICS => c.extend([
            I32Const(match k {
                "drawEtchedRect" => op::ETCHED,
                "drawLoweredBezel" => op::LOWERED,
                _ => op::GROOVE,
            }),
            LocalSet(mode),
        ]),
        b::BAR | b::FIELD => c.extend([
            I32Const(if n == b::BAR { op::MENU } else { op::ETCHED }),
            LocalSet(mode),
        ]),
        b::TOGGLE => {}
        b::ROLLOVER => {
            model!("isRollover");
            model!("isPressed");
            c.push(I32Eqz);
            model!("isArmed");
            c.extend([I32Or, I32And]);
            model!("isSelected");
            c.extend([I32Or, I32Eqz, If(E), Return, End]);
            model!("isPressed");
            model!("isArmed");
            c.push(I32And);
            model!("isSelected");
            c.extend([
                I32Or,
                If(BlockType::Result(I)),
                I32Const(op::ROLL_DOWN),
                Else,
                I32Const(op::ROLL),
                End,
                LocalSet(mode),
            ]);
            get!("shadow");
            c.extend([
                LocalSet(next + 2),
                LocalGet(1),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(saved),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(saved),
                call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                LocalGet(next + 2),
                call!("java/awt/Color", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ]);
            get!("darkShadow");
            c.extend([LocalSet(next + 2), End, End]);
        }
        b::BUTTON | b::RADIO => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                If(E),
            ]);
            model!("isPressed");
            model!("isArmed");
            c.push(I32And);
            if n == b::BUTTON {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                    If(BlockType::Result(I)),
                    LocalGet(1),
                    call!(PUSH, "isDefaultButton", "()Z"),
                    Else,
                    I32Const(0),
                    End,
                    I32Const(1),
                    I32Shl,
                    I32Or,
                ]);
            } else {
                model!("isSelected");
                c.extend([
                    I32Or,
                    If(BlockType::Result(I)),
                    I32Const(op::LOWERED),
                    Else,
                    LocalGet(1),
                    call!(BUTTON, "isFocusPainted", "()Z"),
                    LocalGet(1),
                    call!(AWT, "hasFocus", "()Z"),
                    I32And,
                    I32Const(1),
                    I32Shl,
                    End,
                ]);
            }
            c.extend([LocalSet(mode), End]);
        }
        _ => bail!("unknown basic painter {m:?}"),
    }
    c.extend([
        LocalGet(g),
        call!(G, "getColor", "()Ljava/awt/Color;"),
        LocalSet(saved),
        LocalGet(g),
        LocalGet(mode),
    ]);
    c.extend((g + 1..=g + 4).map(LocalGet));
    if utility {
        let first = if k == "drawBezel" { 7 } else { 5 };
        c.extend((first..next).map(LocalGet));
        if k == "drawGroove" {
            c.extend([RefNull(NULL_REF), RefNull(NULL_REF)]);
        }
    } else if n == b::BAR {
        get!("shadow");
        get!("highlight");
        c.extend([RefNull(NULL_REF), RefNull(NULL_REF)]);
    } else {
        for key in b::COLORS {
            if n == b::ROLLOVER && key == "shadow" {
                c.push(LocalGet(next + 2));
            } else {
                get!(key);
            }
        }
    }
    for (key, d) in [
        ("setColor", "(Ljava/awt/Color;)V"),
        ("drawLine", "(IIII)V"),
        ("drawRect", "(IIII)V"),
    ] {
        c.push(RefFunc(l.virtual_call(class, &method(G, key, d), false)?.0));
    }
    c.push(Call(l.import(Import::SwingBasicBorder)));
    // drawLoweredBezel itself leaves the highlight color installed. Only
    // drawBezel saves and restores it.
    if k != "drawLoweredBezel" && n != b::RADIO {
        c.extend([
            LocalGet(g),
            LocalGet(saved),
            call!(G, "setColor", "(Ljava/awt/Color;)V"),
        ]);
    } else if n == b::RADIO {
        c.extend([
            LocalGet(mode),
            I32Const(op::LOWERED),
            I32Ne,
            If(E),
            LocalGet(g),
            LocalGet(saved),
            call!(G, "setColor", "(Ljava/awt/Color;)V"),
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
