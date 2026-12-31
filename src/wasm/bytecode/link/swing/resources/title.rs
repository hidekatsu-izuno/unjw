//! AWT measurements are passed to the same TitleMetrics as the Rust painter.
use super::*;
use crate::java::classfile::swing::laf::MANAGER;
const COMPONENT: &str = "java/awt/Component";
const GRAPHICS: &str = "java/awt/Graphics";
const METRICS: &str = "java/awt/FontMetrics";
const STRING: &str = "java/lang/String";
const EMPTY: BlockType = BlockType::Empty;

fn literal<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn resize<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>, name: &str) {
    let owner = Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
    let id = l.classes.load_builtin(owner);
    c.extend([
        Call(l.initialize(id)),
        GlobalGet(l.object_constant(owner, name).index),
    ]);
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    args: u32,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! invoke {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $name, $desc), $ty == BORDER)?
                    .0,
            )
        };
    }
    macro_rules! ui {
        ($name:expr,$desc:expr) => {
            Call(l.call(class, &method(MANAGER, $name, $desc), false)?)
        };
    }
    macro_rules! prop {
        ($i:expr) => {{
            let (field, _, ty) = TITLE_PROPS[$i];
            slot(l, class, m, TITLED, field, ty)?
        }};
    }
    macro_rules! put {
        ($i:expr,$v:expr) => {
            c.extend([LocalGet(0), cast(class), $v, store(class, prop!($i))])
        };
    }
    if m.class == FACTORY {
        let id = l.allocate(class, TITLED)?;
        let init = l
            .construct(
                class,
                &method(
                    TITLED,
                    "<init>",
                    &format!("{})V", m.descriptor.split_once(')').unwrap().0),
                ),
                id,
                id,
            )?
            .context("title border")?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalTee(args)]);
        c.extend((0..args).map(LocalGet));
        c.extend([Call(init), LocalGet(args)]);
    } else {
        nonnull(0, l, &mut c);
        if key == "<init>" {
            if m.descriptor == TITLE_ARGS[0] {
                put!(0, LocalGet(1));
            } else {
                put!(1, LocalGet(1));
                put!(
                    0,
                    if args > 1 {
                        LocalGet(2)
                    } else {
                        literal(l, "")
                    }
                );
            }
            if args >= 5 {
                put!(4, LocalGet(5));
            }
            if args >= 6 {
                put!(5, LocalGet(6));
            }
            for (setter, arg, default) in
                [("setTitleJustification", 3, 4), ("setTitlePosition", 4, 0)]
            {
                c.extend([
                    LocalGet(0),
                    if args >= arg {
                        LocalGet(arg)
                    } else {
                        I32Const(default)
                    },
                    invoke!(TITLED, setter, "(I)V"),
                ]);
            }
        } else if let Some(i) = TITLE_PROPS
            .iter()
            .position(|(_, p, _)| key.get(3..) == Some(*p))
        {
            if key.starts_with("set") {
                if i == 2 || i == 3 {
                    let (max, msg) = if i == 2 {
                        (6, " is not a valid title position.")
                    } else {
                        (5, " is not a valid title justification.")
                    };
                    c.extend([LocalGet(1), I32Const(max), I32GtU, If(EMPTY)]);
                    exceptions::throw_new_with_detail(
                        l.exception(Builtin::IllegalArgumentException),
                        [
                            LocalGet(1),
                            Call(l.call(
                                class,
                                &method("java/lang/Integer", "toString", "(I)Ljava/lang/String;"),
                                false,
                            )?),
                            literal(l, msg),
                            invoke!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        ],
                        &mut c,
                    );
                    c.push(End);
                }
                put!(i, LocalGet(1));
            } else {
                field(class, prop!(i), 0, &mut c);
                if let Some((name, get)) = match i {
                    1 => Some(("border", "getBorder")),
                    4 => Some(("font", "getFont")),
                    5 => Some(("titleColor", "getColor")),
                    _ => None,
                } {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        literal(l, &format!("TitledBorder.{name}")),
                        ui!(get, &format!("(Ljava/lang/Object;){}", TITLE_PROPS[i].2)),
                        Else,
                        LocalGet(1),
                        End,
                    ]);
                }
            }
        } else if key == "getFont" {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!(TITLED, "getTitleFont", "()Ljava/awt/Font;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                invoke!(COMPONENT, "getFont", "()Ljava/awt/Font;"),
                LocalSet(2),
                End,
                End,
                LocalGet(2),
            ]);
        } else if key == "isBorderOpaque" {
            c.push(I32Const(0));
        } else {
            geometry(l, class, m, args, &mut locals, &mut c)?;
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn geometry<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    args: u32,
    locals: &mut Vec<ValType>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let key = m.name.as_str();
    let paint = key == "paintBorder";
    macro_rules! invoke {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $name, $desc), $ty == BORDER)?
                    .0,
            )
        };
    }
    let mut local = |ty| {
        locals.push(ty);
        args + locals.len() as u32
    };
    let mut reference = || local(PAYLOAD);
    let border = reference();
    let title = reference();
    let font = reference();
    let metrics = reference();
    let inset = reference();
    let tmp = reference();
    let mut int = || local(ValType::I32);
    let pos = int();
    let tw = int();
    let th = int();
    let ascent = int();
    let result = [int(), int(), int(), int(), int(), int(), int(), int()];
    if key == "getBaseline" {
        c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::NullPointerException),
            literal(l, "Must supply non-null component"),
            c,
        );
        c.push(End);
        for (arg, msg) in [(2, "Width must be >= 0"), (3, "Height must be >= 0")] {
            c.extend([LocalGet(arg), I32Const(0), I32LtS, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                literal(l, msg),
                c,
            );
            c.push(End);
        }
    }
    if key == "getBaselineResizeBehavior" {
        nonnull(1, l, c);
    }
    c.extend([
        LocalGet(0),
        invoke!(TITLED, "getTitlePosition", "()I"),
        LocalTee(pos),
        I32Eqz,
        If(EMPTY),
        literal(l, "TitledBorder.position"),
        Call(l.call(
            class,
            &method(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
            false,
        )?),
        LocalTee(tmp),
        RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Integer")?)),
        If(EMPTY),
        LocalGet(tmp),
        invoke!("java/lang/Integer", "intValue", "()I"),
        LocalSet(pos),
        Else,
        LocalGet(tmp),
        RefTestNonNull(HeapType::Concrete(l.classes.load(STRING)?)),
        If(EMPTY),
    ]);
    for (value, name) in [
        "ABOVE_TOP",
        "TOP",
        "BELOW_TOP",
        "ABOVE_BOTTOM",
        "BOTTOM",
        "BELOW_BOTTOM",
    ]
    .iter()
    .enumerate()
    {
        c.extend([
            LocalGet(tmp),
            literal(l, name),
            invoke!(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
            If(EMPTY),
            I32Const(value as i32 + 1),
            LocalSet(pos),
            End,
        ]);
    }
    c.extend([
        End,
        End,
        End,
        LocalGet(pos),
        I32Const(1),
        I32Sub,
        I32Const(6),
        I32GeU,
        If(EMPTY),
        I32Const(2),
        LocalSet(pos),
        End,
    ]);
    if key == "getBaselineResizeBehavior" {
        c.extend([
            LocalGet(pos),
            I32Const(3),
            I32LeS,
            If(BlockType::Result(PAYLOAD)),
        ]);
        resize(l, c, "CONSTANT_ASCENT");
        c.push(Else);
        resize(l, c, "CONSTANT_DESCENT");
        c.push(End);
        return Ok(());
    }
    let id = l.classes.load(AWT_INSETS)?;
    c.extend([
        LocalGet(0),
        invoke!(TITLED, "getBorder", "()Ljavax/swing/border/Border;"),
        LocalSet(border),
        LocalGet(0),
        invoke!(TITLED, "getTitle", "()Ljava/lang/String;"),
        LocalTee(title),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(title),
        invoke!(STRING, "isEmpty", "()Z"),
        End,
        If(EMPTY),
    ]);
    if paint {
        c.extend([
            LocalGet(border),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(border),
        ]);
        c.extend((1..=6).map(LocalGet));
        c.extend([invoke!(BORDER, "paintBorder", PAINT_EDGE), End, Return]);
    } else if key == "getBaseline" {
        c.extend([I32Const(-1), Return]);
    }
    c.extend([I32Const(-1), LocalSet(th), Else]);
    nonnull(1, l, c);
    c.extend([
        LocalGet(0),
        LocalGet(1),
        invoke!(TITLED, "getFont", "(Ljava/awt/Component;)Ljava/awt/Font;"),
        LocalSet(font),
        LocalGet(1),
        LocalGet(font),
        invoke!(
            COMPONENT,
            "getFontMetrics",
            "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
        ),
        LocalTee(metrics),
        invoke!(METRICS, "getHeight", "()I"),
        LocalSet(th),
        LocalGet(metrics),
        invoke!(METRICS, "getAscent", "()I"),
        LocalSet(ascent),
        LocalGet(metrics),
        LocalGet(title),
        invoke!(METRICS, "stringWidth", "(Ljava/lang/String;)I"),
        LocalSet(tw),
        End,
        LocalGet(border),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(border),
        LocalGet(1),
        invoke!(BORDER, "getBorderInsets", GET_INSETS),
        LocalSet(inset),
        End,
    ]);
    for side in SIDES {
        let index = slot(l, class, m, AWT_INSETS, side, "I")?;
        c.extend([
            LocalGet(inset),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(0),
            Else,
        ]);
        field(id, index, inset, c);
        c.push(End);
    }
    c.extend([
        LocalGet(border),
        RefTestNonNull(HeapType::Concrete(l.classes.load(TITLED)?)),
        LocalGet(pos),
    ]);
    if paint {
        c.extend([
            LocalGet(0),
            invoke!(TITLED, "getTitleJustification", "()I"),
            LocalGet(1),
            invoke!(
                COMPONENT,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            invoke!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
        ]);
    } else {
        c.extend([I32Const(0), I32Const(1)]);
    }
    c.extend([LocalGet(tw), LocalGet(th), LocalGet(ascent)]);
    if paint {
        c.extend((3..=6).map(LocalGet));
    } else {
        c.extend([
            I32Const(0),
            I32Const(0),
            I32Const(0),
            if key == "getBaseline" {
                LocalGet(3)
            } else {
                I32Const(0)
            },
        ]);
    }
    c.extend([
        I32Const(paint as i32),
        Call(l.import(Import::SwingTitleGeometry)),
    ]);
    c.extend(result.into_iter().rev().map(LocalSet));
    match key {
        "getBorderInsets" => {
            nonnull(2, l, c);
            c.extend([
                LocalGet(2),
                LocalGet(result[0]),
                LocalGet(result[1]),
                LocalGet(result[2]),
                LocalGet(result[3]),
                invoke!(AWT_INSETS, "set", "(IIII)V"),
                LocalGet(2),
            ]);
        }
        "getMinimumSize" => {
            let dimension = "java/awt/Dimension";
            let id = l.allocate(class, dimension)?;
            let init = l
                .construct(class, &method(dimension, "<init>", "(II)V"), id, id)?
                .context("title size")?;
            c.extend([
                l.new_object(id),
                LocalTee(tmp),
                LocalGet(result[4]),
                LocalGet(result[5]),
                Call(init),
                LocalGet(tmp),
            ]);
        }
        "getBaseline" => c.push(LocalGet(result[6])),
        "paintBorder" => {
            let [x, y, w, h, tx, ty, tw, th] = result;
            c.extend([
                LocalGet(border),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                invoke!(GRAPHICS, "create", "()Ljava/awt/Graphics;"),
                LocalSet(tmp),
            ]);
            clip(l, class, c, local, tmp, pos, result)?;
            c.extend([
                LocalGet(border),
                LocalGet(1),
                LocalGet(tmp),
                LocalGet(x),
                LocalGet(y),
                LocalGet(w),
                LocalGet(h),
                invoke!(BORDER, "paintBorder", PAINT_EDGE),
                LocalGet(tmp),
                invoke!(GRAPHICS, "dispose", "()V"),
                End,
                // JLabel.paint sets the original graphics' foreground and font
                // before creating the copy used to draw the component.
                LocalGet(2),
                LocalGet(0),
                invoke!(TITLED, "getTitleColor", COLOR_GET),
                LocalTee(tmp),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                invoke!(COMPONENT, "getForeground", COLOR_GET),
                Else,
                LocalGet(tmp),
                End,
                invoke!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(2),
                LocalGet(font),
                invoke!(GRAPHICS, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(2),
                LocalGet(tx),
                LocalGet(ty),
                LocalGet(tw),
                LocalGet(th),
                invoke!(GRAPHICS, "create", "(IIII)Ljava/awt/Graphics;"),
                LocalSet(tmp),
                LocalGet(tmp),
                LocalGet(title),
                I32Const(0),
                LocalGet(ascent),
                invoke!(GRAPHICS, "drawString", "(Ljava/lang/String;II)V"),
                LocalGet(tmp),
                invoke!(GRAPHICS, "dispose", "()V"),
            ]);
        }
        _ => bail!("unknown title operation {key}"),
    }
    Ok(())
}

fn clip<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    mut local: impl FnMut(ValType) -> u32,
    g: u32,
    pos: u32,
    bounds: [u32; 8],
) -> Result<()> {
    let [x, y, w, h, tx, ty, tw, th] = bounds;
    let graphics2d = "java/awt/Graphics2D";
    let area = "java/awt/geom/Area";
    let rect = "java/awt/Rectangle";
    let outer = local(PAYLOAD);
    let inner = local(PAYLOAD);
    let r = local(PAYLOAD);
    let a = l.allocate(class, area)?;
    let b = l.allocate(class, rect)?;
    let rectangle = l
        .construct(class, &method(rect, "<init>", "(IIII)V"), b, b)?
        .context("title clip bounds")?;
    let shape = l
        .construct(class, &method(area, "<init>", "(Ljava/awt/Shape;)V"), a, a)?
        .context("title clip area")?;
    c.extend([
        LocalGet(pos),
        I32Const(2),
        I32Eq,
        LocalGet(pos),
        I32Const(5),
        I32Eq,
        I32Or,
        LocalGet(g),
        RefTestNonNull(HeapType::Concrete(l.classes.load(graphics2d)?)),
        I32And,
        If(EMPTY),
    ]);
    for (key, rx, ry, rw, rh, padding) in [(outer, x, y, w, h, 0), (inner, tx, ty, tw, th, 2)] {
        c.extend([
            l.new_object(b),
            LocalTee(r),
            LocalGet(rx),
            I32Const(padding),
            I32Sub,
            LocalGet(ry),
            LocalGet(rw),
            I32Const(padding * 2),
            I32Add,
            LocalGet(rh),
            Call(rectangle),
            l.new_object(a),
            LocalTee(key),
            LocalGet(r),
            Call(shape),
        ]);
    }
    c.extend([
        LocalGet(outer),
        LocalGet(inner),
        Call(
            l.virtual_call(
                class,
                &method(area, "subtract", "(Ljava/awt/geom/Area;)V"),
                false,
            )?
            .0,
        ),
        LocalGet(g),
        LocalGet(outer),
        Call(
            l.virtual_call(
                class,
                &method(graphics2d, "clip", "(Ljava/awt/Shape;)V"),
                false,
            )?
            .0,
        ),
        End,
    ]);
    Ok(())
}

pub(super) fn lowered<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use unjw_swing::plaf::nimbus::LoweredBorder;
    const SIDE: i32 = LoweredBorder::SIDE;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    match m.name.as_str() {
        "<init>" => {}
        "isBorderOpaque" => c.push(I32Const(0)),
        "getBorderInsets" => {
            let id = l.allocate(class, AWT_INSETS)?;
            let init = l
                .construct(class, &method(AWT_INSETS, "<init>", "(IIII)V"), id, id)?
                .context("Nimbus border insets")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(2)]);
            c.extend((0..4).map(|_| I32Const(LoweredBorder::INSET)));
            c.extend([Call(init), LocalGet(2)]);
        }
        "paintBorder" => {
            let image = "java/awt/image/BufferedImage";
            let id = l.allocate(class, image)?;
            let init = l
                .construct(class, &method(image, "<init>", "(III)V"), id, id)?
                .context("Nimbus border image")?;
            let array = l.classes.load("[I")?;
            let component = l.classes.load("javax/swing/JComponent")?;
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                l.new_object(id),
                LocalTee(7),
                I32Const(SIDE),
                I32Const(SIDE),
                I32Const(2),
                Call(init),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(component)),
                If(EMPTY),
                LocalGet(1),
                Call(
                    l.virtual_call(class, &method(COMPONENT, "getBackground", COLOR_GET), false)?
                        .0,
                ),
                LocalSet(8),
                End,
                LocalGet(2),
                LocalGet(8),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0xff000000u32 as i32),
                Else,
                LocalGet(8),
                Call(
                    l.virtual_call(class, &method("java/awt/Color", "getRGB", "()I"), false)?
                        .0,
                ),
                End,
            ]);
            c.extend((3..=6).map(LocalGet));
            c.extend([
                LocalGet(7),
                I32Const(SIDE * SIDE),
                l.new_array(array),
                cast(array),
                RefFunc(
                    l.virtual_call(class, &method(image, "setRGB", "(IIII[III)V"), false)?
                        .0,
                ),
                RefFunc(
                    l.virtual_call(
                        class,
                        &method(
                            GRAPHICS,
                            "drawImage",
                            "(Ljava/awt/Image;IIIIIIIILjava/awt/image/ImageObserver;)Z",
                        ),
                        false,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingLoweredBorder)),
            ]);
        }
        _ => bail!("unknown Nimbus border operation"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
