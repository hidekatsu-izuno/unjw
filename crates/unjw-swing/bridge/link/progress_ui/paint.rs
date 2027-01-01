//! Share the inner rectangle and axis calculations across all three delegates.
//! Synth paints via its painter and Metal overlays the Basic fill.
use super::*;
mod text;
const COLOR: &str = "(Ljava/awt/Color;)V";
const BOX: &str = "(IIII)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let synth = m.class == p::SYNTH;
    let metal = m.class == p::METAL;
    if matches!(k, "paintString" | "paintText") {
        return text::bind(l, class, m);
    }
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let [
        bar,
        ins,
        r,
        painter,
        x,
        y,
        w,
        h,
        amount,
        a,
        b,
        len,
        space,
        vert,
        ltr,
        pad,
    ] = std::array::from_fn::<_, 16, _>(|i| 3 + i as u32);
    let g = if synth { 2 } else { 1 };
    let mut locals = vec![PAYLOAD; 4];
    locals.extend([I; 12]);
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! theme {
        ($key:expr) => {
            c.extend([
                LocalGet(g),
                Call(l.call(
                    class,
                    &method(laf::METAL, $key, "()Ljavax/swing/plaf/ColorUIResource;"),
                    false,
                )?),
                call!(G, "setColor", COLOR),
            ])
        };
    }
    get!("progressBar", p::BAR_REF);
    c.push(LocalSet(bar));
    if k == "paint" && !synth {
        c.extend([
            LocalGet(bar),
            call!(BAR, "isIndeterminate", "()Z"),
            If(E),
            LocalGet(0),
            LocalGet(g),
            LocalGet(2),
            call!(UI, "paintIndeterminate", b::PAINT),
            Else,
            LocalGet(0),
            LocalGet(g),
            LocalGet(2),
            call!(UI, "paintDeterminate", b::PAINT),
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if metal {
        c.extend([
            LocalGet(0),
            LocalGet(g),
            LocalGet(2),
            Call(l.special_call(class, &method(UI, k, b::PAINT), false)?.0),
            LocalGet(bar),
            call!(BAR, "isBorderPainted", "()Z"),
            LocalGet(g),
            RefTestNonNull(HeapType::Concrete(l.classes.load("java/awt/Graphics2D")?)),
            I32And,
            I32Eqz,
            If(E),
            Return,
            End,
        ]);
    }
    if synth {
        read!(p::SYNTH, 0, "progressPadding");
        c.push(LocalSet(pad));
    }
    c.extend([
        LocalGet(bar),
        call!(JC, "getInsets", GET_INS),
        LocalSet(ins),
        LocalGet(bar),
        call!(BAR, "getOrientation", "()I"),
        LocalSet(vert),
        LocalGet(bar),
        call!(AWT, "getComponentOrientation", GET_ORIENT),
        call!(ORIENT, "isLeftToRight", "()Z"),
        LocalSet(ltr),
    ]);
    for (origin, size, begin, end, get) in [
        (x, w, "left", "right", "getWidth"),
        (y, h, "top", "bottom", "getHeight"),
    ] {
        read!(INS, ins, begin);
        c.extend([
            LocalGet(pad),
            I32Add,
            LocalSet(origin),
            LocalGet(bar),
            call!(AWT, get, "()I"),
            LocalGet(origin),
            I32Sub,
        ]);
        read!(INS, ins, end);
        c.extend([
            I32Sub,
            LocalGet(pad),
            I32Sub,
            LocalTee(size),
            I32Const(0),
            I32LeS,
            If(E),
            Return,
            End,
        ]);
    }
    if synth {
        c.extend([LocalGet(bar), call!(BAR, "isIndeterminate", "()Z"), If(E)]);
    }
    if synth || k == "paintIndeterminate" {
        if metal {
            c.extend([
                LocalGet(0),
                LocalGet(ins),
                LocalGet(w),
                LocalGet(h),
                call!(UI, "getAmountFull", p::AMOUNT),
                W::Drop,
                LocalGet(0),
                RefNull(NULL_REF),
            ]);
        } else {
            c.push(LocalGet(0));
            get!("boxRect", p::RECT);
        }
        c.extend([
            call!(UI, "getBox", p::BOX),
            LocalTee(r),
            RefIsNull,
            If(E),
            Return,
            End,
        ]);
        if !metal {
            c.extend([
                LocalGet(0),
                cast(ui),
                LocalGet(r),
                store(ui, slot(l, class, m, UI, "boxRect", p::RECT)?),
            ]);
        }
        for (key, j) in [("x", a), ("y", b)] {
            read!(RECT, r, key);
            c.push(LocalSet(j));
        }
        read!(RECT, r, "height");
        read!(RECT, r, "width");
        c.extend([LocalGet(vert), Select, LocalSet(amount)]);
        if synth {
            for pos in [a, b] {
                c.extend([LocalGet(pos), LocalGet(pad), I32Add, LocalSet(pos)]);
            }
            c.extend([
                LocalGet(amount),
                LocalGet(pad),
                I32Const(2),
                I32Mul,
                I32Sub,
                LocalSet(amount),
                Else,
            ]);
        }
    }
    if synth || k == "paintDeterminate" {
        if synth {
            c.extend([
                LocalGet(h),
                LocalGet(w),
                LocalGet(vert),
                Select,
                F64ConvertI32S,
                LocalGet(bar),
                call!(BAR, "getPercentComplete", "()D"),
                F64Mul,
                I32TruncSatF64S,
            ]);
        } else {
            c.extend([
                LocalGet(0),
                LocalGet(ins),
                LocalGet(w),
                LocalGet(h),
                call!(UI, "getAmountFull", p::AMOUNT),
            ]);
        }
        c.extend([
            LocalSet(amount),
            LocalGet(x),
            LocalGet(w),
            LocalGet(amount),
            I32Sub,
            I32Const(0),
            LocalGet(vert),
            I32Eqz,
            LocalGet(ltr),
            I32Eqz,
            I32And,
            Select,
            I32Add,
            LocalSet(a),
            LocalGet(y),
            LocalGet(h),
            LocalGet(amount),
            I32Sub,
            I32Const(0),
            LocalGet(vert),
            Select,
            I32Add,
            LocalSet(b),
        ]);
        if synth {
            c.extend([
                LocalGet(vert),
                LocalGet(ltr),
                I32Eq,
                If(E),
                LocalGet(vert),
                If(E),
                LocalGet(b),
            ]);
            read!(p::SYNTH, 0, "glowWidth");
            c.extend([I32Sub, LocalSet(b), Else, LocalGet(a)]);
            read!(p::SYNTH, 0, "glowWidth");
            c.extend([
                I32Sub,
                LocalSet(a),
                End,
                End,
                LocalGet(bar),
                call!(BAR, "getPercentComplete", "()D"),
                F64Const(0f64.into()),
                F64Eq,
                If(E),
            ]);
            for i in [a, b, w, h] {
                c.extend([I32Const(0), LocalSet(i)]);
            }
            c.extend([End, End]);
        }
    }
    if synth {
        let (tile, step, stop, saved) = (len, space, pad, ins);
        c.extend([
            LocalGet(w),
            LocalGet(amount),
            LocalGet(vert),
            Select,
            LocalSet(w),
            LocalGet(amount),
            LocalGet(h),
            LocalGet(vert),
            Select,
            LocalSet(h),
            LocalGet(1),
            call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
            LocalGet(1),
            call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
            LocalTee(painter),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        read!(p::SYNTH, 0, "tileWidth");
        c.extend([LocalTee(tile), I32Const(0), I32GtS]);
        field(
            class,
            read_slot(l, class, m, p::SYNTH, "tileWhenIndeterminate", "Z")?,
            0,
            &mut c,
        );
        c.extend([
            I32And,
            LocalGet(bar),
            call!(BAR, "isIndeterminate", "()Z"),
            I32And,
            If(E),
            LocalGet(g),
            call!(G, "getClip", "()Ljava/awt/Shape;"),
            LocalSet(saved),
            LocalGet(g),
            LocalGet(a),
            LocalGet(b),
            LocalGet(w),
            LocalGet(h),
            call!(G, "clipRect", BOX),
            LocalGet(0),
            call!(UI, "getAnimationIndex", "()I"),
            F64ConvertI32S,
            LocalGet(0),
            call!(UI, "getFrameCount", "()I"),
            F64ConvertI32S,
            F64Div,
            LocalGet(tile),
            F64ConvertI32S,
            F64Mul,
            I32TruncSatF64S,
            LocalSet(step),
            LocalGet(vert),
            If(E),
        ]);
        for vertical in [true, false] {
            let (origin, limit) = if vertical { (b, h) } else { (a, w) };
            if vertical {
                c.extend([
                    LocalGet(origin),
                    LocalGet(step),
                    I32Sub,
                    LocalSet(origin),
                    LocalGet(limit),
                    LocalGet(tile),
                    I32Add,
                    I32Const(1),
                    I32Sub,
                    LocalSet(stop),
                ]);
            } else {
                c.extend([
                    Else,
                    LocalGet(origin),
                    LocalGet(tile),
                    I32Sub,
                    LocalGet(step),
                    I32Add,
                    LocalSet(origin),
                    LocalGet(limit),
                    LocalSet(stop),
                ]);
            }
            c.extend([
                LocalGet(tile),
                LocalSet(limit),
                Block(E),
                Loop(E),
                LocalGet(origin),
                LocalGet(stop),
                I32GtS,
                BrIf(1),
                LocalGet(painter),
                LocalGet(1),
                LocalGet(g),
                LocalGet(a),
                LocalGet(b),
                LocalGet(w),
                LocalGet(h),
                LocalGet(vert),
                call!(sy::PAINTER, "paintProgressBarForeground", sy::ORIENT),
                LocalGet(origin),
                I32Const(i32::MAX),
                LocalGet(tile),
                I32Sub,
                I32GtS,
                BrIf(1),
                LocalGet(origin),
                LocalGet(tile),
                I32Add,
                LocalSet(origin),
                Br(0),
                End,
                End,
            ]);
        }
        c.extend([
            End,
            LocalGet(g),
            LocalGet(saved),
            call!(G, "setClip", "(Ljava/awt/Shape;)V"),
            Else,
        ]);
        field(
            class,
            read_slot(l, class, m, p::SYNTH, "minBarSize", "Ljava/awt/Dimension;")?,
            0,
            &mut c,
        );
        c.extend([
            LocalTee(r),
            RefIsNull,
            If(BlockType::Result(I)),
            I32Const(1),
            Else,
            LocalGet(w),
        ]);
        read!(DIM, r, "width");
        c.extend([I32GeS, LocalGet(h)]);
        read!(DIM, r, "height");
        c.extend([
            I32GeS,
            I32And,
            End,
            If(E),
            LocalGet(painter),
            LocalGet(1),
            LocalGet(g),
            LocalGet(a),
            LocalGet(b),
            LocalGet(w),
            LocalGet(h),
            LocalGet(vert),
            call!(sy::PAINTER, "paintProgressBarForeground", sy::ORIENT),
            End,
            End,
            End,
            LocalGet(bar),
            call!(BAR, "isStringPainted", "()Z"),
            If(E),
            LocalGet(0),
            LocalGet(1),
            LocalGet(g),
            LocalGet(bar),
            call!(BAR, "getString", GET_TEXT),
            call!(p::SYNTH, "paintText", p::TEXT),
            End,
        ]);
    } else if metal {
        let stroke = "java/awt/BasicStroke";
        let id = l.allocate(class, stroke)?;
        let init = l
            .construct(class, &method(stroke, "<init>", "(F)V"), id, id)?
            .context("progress highlight stroke")?;
        c.extend([
            LocalGet(g),
            l.new_object(id),
            LocalTee(painter),
            F32Const(1f32.into()),
            Call(init),
            LocalGet(painter),
            call!("java/awt/Graphics2D", "setStroke", "(Ljava/awt/Stroke;)V"),
        ]);
        // Keep the light source fixed at the top left, even for RTL bars.
        let (right, bottom) = (len, space);
        for (origin, extent, end) in [(x, w, right), (y, h, bottom)] {
            c.extend([
                LocalGet(origin),
                LocalGet(extent),
                I32Add,
                I32Const(1),
                I32Sub,
                LocalSet(end),
            ]);
        }
        macro_rules! line {
            ($x:expr,$y:expr,$end_x:expr,$end_y:expr) => {
                c.extend([
                    LocalGet(g),
                    LocalGet($x),
                    LocalGet($y),
                    LocalGet($end_x),
                    LocalGet($end_y),
                    call!(G, "drawLine", BOX),
                ])
            };
        }
        theme!("getControlShadow");
        c.extend([LocalGet(vert), If(E)]);
        line!(x, y, x, bottom);
        if k == "paintDeterminate" {
            c.extend([LocalGet(amount), I32Const(0), I32GtS, If(E)]);
            theme!("getPrimaryControlDarkShadow");
            line!(x, bottom, x, b);
            c.push(End);
            theme!("getControlShadow");
            c.extend([
                LocalGet(bar),
                call!(BAR, "getPercentComplete", "()D"),
                F64Const(1f64.into()),
                F64Eq,
                If(E),
            ]);
            theme!("getPrimaryControlDarkShadow");
            c.push(End);
        }
        line!(x, y, right, y);
        if k == "paintIndeterminate" {
            theme!("getPrimaryControlDarkShadow");
            c.extend([
                LocalGet(b),
                LocalGet(amount),
                I32Add,
                I32Const(1),
                I32Sub,
                LocalSet(bottom),
            ]);
            line!(x, b, x, bottom);
        }
        c.push(Else);
        line!(x, y, right, y);
        if k == "paintDeterminate" {
            c.extend([LocalGet(amount), I32Const(0), I32GtS, If(E)]);
            theme!("getPrimaryControlDarkShadow");
            c.extend([
                LocalGet(ltr),
                If(E),
                LocalGet(a),
                LocalGet(amount),
                I32Add,
                I32Const(1),
                I32Sub,
                LocalSet(right),
            ]);
            line!(x, y, right, y);
            c.push(Else);
            line!(right, y, a, y);
            c.extend([
                LocalGet(bar),
                call!(BAR, "getPercentComplete", "()D"),
                F64Const(1f64.into()),
                F64Ne,
                If(E),
            ]);
            theme!("getControlShadow");
            c.extend([End, End, End]);
        }
        line!(x, y, x, bottom);
        if k == "paintIndeterminate" {
            theme!("getPrimaryControlDarkShadow");
            c.extend([
                LocalGet(a),
                LocalGet(amount),
                I32Add,
                I32Const(1),
                I32Sub,
                LocalSet(right),
            ]);
            line!(a, y, right, y);
        }
        c.push(End);
    } else {
        c.extend([
            LocalGet(g),
            LocalGet(bar),
            call!(AWT, "getForeground", "()Ljava/awt/Color;"),
            call!(G, "setColor", COLOR),
        ]);
        if k == "paintDeterminate" {
            c.extend([
                LocalGet(0),
                call!(UI, "getCellSpacing", "()I"),
                LocalSet(space),
                LocalGet(0),
                call!(UI, "getCellLength", "()I"),
                LocalSet(len),
                LocalGet(space),
                I32Const(0),
                I32LeS,
                LocalGet(len),
                I32Const(0),
                I32LeS,
                I32Or,
                If(E),
                LocalGet(amount),
                LocalSet(len),
                I32Const(0),
                LocalSet(space),
                End,
            ]);
        } else {
            c.extend([LocalGet(amount), LocalSet(len)]);
        }
        c.extend([
            I32Const(0),
            LocalSet(pad),
            Block(E),
            Loop(E),
            LocalGet(pad),
            LocalGet(amount),
            I32GeS,
            BrIf(1),
            LocalGet(amount),
            LocalGet(pad),
            I32Sub,
            LocalGet(len),
            I32LtS,
            If(E),
            LocalGet(amount),
            LocalGet(pad),
            I32Sub,
            LocalSet(len),
            End,
            LocalGet(g),
            LocalGet(a),
            I32Const(0),
            LocalGet(pad),
            LocalGet(amount),
            LocalGet(pad),
            I32Sub,
            LocalGet(len),
            I32Sub,
            LocalGet(ltr),
            Select,
            LocalGet(vert),
            Select,
            I32Add,
            LocalGet(b),
            LocalGet(amount),
            LocalGet(pad),
            I32Sub,
            LocalGet(len),
            I32Sub,
            I32Const(0),
            LocalGet(vert),
            Select,
            I32Add,
            LocalGet(w),
            LocalGet(len),
            LocalGet(vert),
            Select,
            LocalGet(len),
            LocalGet(h),
            LocalGet(vert),
            Select,
            call!(G, "fillRect", BOX),
            LocalGet(pad),
            LocalGet(len),
            I32Add,
            LocalGet(space),
            I32Add,
            LocalTee(pad),
            I32Const(0),
            I32GtS,
            BrIf(0),
            End,
            End,
            LocalGet(bar),
            call!(BAR, "isStringPainted", "()Z"),
            If(E),
            LocalGet(0),
            LocalGet(g),
            LocalGet(x),
            LocalGet(y),
            LocalGet(w),
            LocalGet(h),
            LocalGet(amount),
            LocalGet(ins),
            call!(UI, "paintString", p::DRAW),
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
