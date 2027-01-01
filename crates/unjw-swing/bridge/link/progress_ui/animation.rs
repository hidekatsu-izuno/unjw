//! The index travels through two equal half-cycles. Timers run only while
//! the bar is displayable, while manual advancement works headlessly.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    bar: u32,
) -> Result<Body> {
    let ui = l.classes.load(UI)?;
    let [
        r,
        frames,
        index,
        origin,
        major,
        minor,
        length,
        limit,
        offset,
        vert,
    ] = std::array::from_fn::<_, 10, _>(|i| bar + 1 + i as u32);
    let mut locals = vec![PAYLOAD; 2];
    locals.extend([I; 9]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(ui),
                $v,
                store(ui, slot(l, class, m, UI, $key, $d)?),
            ])
        };
    }
    macro_rules! read {
        ($k:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $k, "I")?,
                r,
                &mut c,
            )
        };
    }
    macro_rules! round {
        () => {
            c.extend([F64Const(0.5f64.into()), F64Add, F64Floor, I32TruncSatF64S])
        };
    }
    macro_rules! init {
        ($o:expr,$d:expr) => {{
            let id = l.allocate(class, $o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", $d), id, id)?
                .context("progress animation")?;
            c.extend([l.new_object(id), LocalTee(r)]);
            ctor
        }};
    }
    let k = m.name.as_str();
    if m.class == p::SYNTH {
        if k == "getBox" {
            field(
                class,
                read_slot(l, class, m, p::SYNTH, "tileWhenIndeterminate", "Z")?,
                0,
                &mut c,
            );
            c.extend([
                If(E),
                LocalGet(bar),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        unjw_swing::api::UTILITIES,
                        "calculateInnerArea",
                        "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
                    ),
                    false,
                )?),
                Return,
                End,
            ]);
        }
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(UI, k, &m.descriptor), false)?
                    .0,
            ),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    match k {
        "initIndeterminateValues" | "cleanUpIndeterminateValues" => {
            let install = k == "initIndeterminateValues";
            if install {
                for (name, local, default) in
                    [("repaintInterval", minor, 50), ("cycleTime", major, 3000)]
                {
                    c.extend([
                        lit(l, &format!("ProgressBar.{name}")),
                        Call(l.call(class, &method(MANAGER, "get", GET), false)?),
                        LocalTee(r),
                        RefIsNull,
                        If(BlockType::Result(I)),
                        I32Const(default),
                        Else,
                        LocalGet(r),
                        call!("java/lang/Integer", "intValue", "()I"),
                        End,
                        LocalSet(local),
                    ]);
                }
                c.extend([
                    LocalGet(minor),
                    I32Const(0),
                    I32LeS,
                    If(E),
                    I32Const(100),
                    LocalSet(minor),
                    End,
                    LocalGet(major),
                    LocalGet(minor),
                    I32LtS,
                    If(BlockType::Result(I)),
                    I32Const(20),
                    Else,
                    LocalGet(major),
                    F64ConvertI32S,
                    LocalGet(minor),
                    F64ConvertI32S,
                    F64Div,
                    F64Const(2f64.into()),
                    F64Div,
                    F64Ceil,
                    I32TruncSatF64S,
                    I32Const(2),
                    I32Mul,
                    End,
                    LocalSet(frames),
                ]);
                put!("repaintInterval", "I", LocalGet(minor));
                put!("numFrames", "I", LocalGet(frames));
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    LocalGet(frames),
                    I32Const(2),
                    I32DivS,
                    LocalGet(bar),
                    call!(BAR, "getOrientation", "()I"),
                    I32Eqz,
                    LocalGet(bar),
                    call!(AWT, "getComponentOrientation", GET_ORIENT),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    I32And,
                    Select,
                    call!(UI, "setAnimationIndex", "(I)V"),
                ]);
                let ctor = init!(RECT, "()V");
                c.push(Call(ctor));
                put!("boxRect", p::RECT, LocalGet(r));
            } else {
                c.extend([
                    LocalGet(bar),
                    call!(AWT, "isDisplayable", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(UI, "stopAnimationTimer", "()V"),
                    End,
                ]);
                for key in ["numFrames", "animationIndex", "repaintInterval"] {
                    put!(key, "I", I32Const(0));
                }
                put!("boxRect", p::RECT, RefNull(NULL_REF));
                put!("timer", p::TIMER, RefNull(NULL_REF));
            }
            c.push(LocalGet(bar));
            get!("changeListener", RELAY);
            c.push(call!(
                AWT,
                if install {
                    "addHierarchyListener"
                } else {
                    "removeHierarchyListener"
                },
                "(Ljava/awt/event/HierarchyListener;)V"
            ));
            if install {
                c.extend([
                    LocalGet(bar),
                    call!(AWT, "isDisplayable", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(UI, "startAnimationTimer", "()V"),
                    End,
                ]);
            }
        }
        "startAnimationTimer" | "stopAnimationTimer" => {
            get!("timer", p::TIMER);
            c.extend([LocalTee(r), RefIsNull, If(E)]);
            if k == "startAnimationTimer" {
                let ctor = init!(TIMER, "(ILjava/awt/event/ActionListener;)V");
                get!("repaintInterval", "I");
                get!("changeListener", RELAY);
                c.push(Call(ctor));
                put!("timer", p::TIMER, LocalGet(r));
            } else {
                c.push(Return);
            }
            c.extend([
                End,
                LocalGet(r),
                call!(
                    TIMER,
                    if k == "startAnimationTimer" {
                        "start"
                    } else {
                        "stop"
                    },
                    "()V"
                ),
            ]);
        }
        "incrementAnimationIndex" => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(UI, "getAnimationIndex", "()I"),
                I32Const(1),
                I32Add,
                LocalTee(index),
                I32Const(0),
                LocalGet(index),
            ]);
            get!("numFrames", "I");
            c.extend([I32LtS, Select, call!(UI, "setAnimationIndex", "(I)V")]);
        }
        "setAnimationIndex" => {
            get!("animationIndex", "I");
            c.extend([LocalGet(1), I32Ne, If(E)]);
            put!("animationIndex", "I", LocalGet(1));
            c.extend([LocalGet(bar), call!(AWT, "repaint", "()V"), End]);
        }
        "getBoxLength" => {
            c.extend([LocalGet(1), F64ConvertI32S, F64Const(6f64.into()), F64Div]);
            round!();
        }
        "getBox" => {
            c.extend([
                LocalGet(bar),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        unjw_swing::api::UTILITIES,
                        "calculateInnerArea",
                        "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
                    ),
                    false,
                )?),
                LocalSet(r),
            ]);
            get!("numFrames", "I");
            c.extend([
                I32Const(2),
                I32DivS,
                LocalTee(frames),
                I32Const(0),
                I32LeS,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(UI, "getAnimationIndex", "()I"),
                LocalSet(index),
                LocalGet(bar),
                call!(BAR, "getOrientation", "()I"),
                LocalSet(vert),
            ]);
            for (target, a, b) in [
                (major, "height", "width"),
                (minor, "width", "height"),
                (origin, "y", "x"),
            ] {
                read!(a);
                read!(b);
                c.extend([LocalGet(vert), Select, LocalSet(target)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(major),
                LocalGet(minor),
                call!(UI, "getBoxLength", "(II)I"),
                LocalTee(length),
                I32Const(0),
                I32LtS,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(origin),
                LocalGet(major),
                I32Add,
                LocalGet(length),
                I32Sub,
                LocalTee(limit),
                F64ConvertI32S,
                LocalGet(frames),
                F64ConvertI32S,
                F64Div,
                LocalGet(index),
                LocalGet(index),
                LocalGet(frames),
                I32Sub,
                LocalGet(index),
                LocalGet(frames),
                I32LtS,
                Select,
                F64ConvertI32S,
                F64Mul,
            ]);
            round!();
            c.extend([
                LocalSet(offset),
                LocalGet(origin),
                LocalGet(offset),
                I32Add,
                LocalGet(limit),
                LocalGet(offset),
                I32Sub,
                LocalGet(index),
                LocalGet(frames),
                I32LtS,
                Select,
                LocalSet(origin),
                LocalGet(r),
            ]);
            read!("x");
            c.extend([LocalGet(origin), LocalGet(vert), Select, LocalGet(origin)]);
            read!("y");
            c.extend([
                LocalGet(vert),
                Select,
                LocalGet(minor),
                LocalGet(length),
                LocalGet(vert),
                Select,
                LocalGet(length),
                LocalGet(minor),
                LocalGet(vert),
                Select,
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(r),
            ]);
        }
        _ => bail!("unsupported progress animation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
