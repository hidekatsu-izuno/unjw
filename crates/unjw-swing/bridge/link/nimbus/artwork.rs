use super::*;
use nb::artwork as a;
const BUFFER: &str = "java/awt/image/BufferedImage";

pub(in super::super) fn emit<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for (tag, name, sig, last) in [(20, a::BUILTIN, "(I)V", 2), (21, a::ICON, "(III)V", 4)] {
        let ty = l.allocate(class, name)?;
        let init = l
            .construct(class, &method(name, "<init>", sig), ty, ty)?
            .context("Nimbus artwork")?;
        c.extend([
            LocalGet(0),
            I32Const(tag),
            I32Eq,
            If(EMPTY),
            l.new_object(ty),
            LocalTee(8),
        ]);
        c.extend((2..=last).map(LocalGet));
        c.extend([Call(init), LocalGet(8), Return, End]);
    }
    Ok(())
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match k {
        "<init>" => {
            put!("artwork", "I", LocalGet(1));
            if n == a::ICON {
                put!("width", "I", LocalGet(2));
                put!("height", "I", LocalGet(3));
            }
        }
        "getPaintContext" => c.push(RefNull(NULL_REF)),
        "doPaint" => {
            get!("artwork", "I");
            c.extend([
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                I32Const(0),
                LocalGet(3),
                LocalGet(4),
                I32Const(1),
                static_call!(n, "render", a::RENDER),
            ]);
        }
        "getIconWidth" | "getIconHeight" => {
            let key = if k == "getIconWidth" {
                "width"
            } else {
                "height"
            };
            if m.descriptor == a::CONTEXT_SIZE {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                    lit!("JComponent.sizeVariant"),
                    call!(COMPONENT, CLIENT, READ),
                    LocalSet(2),
                ]);
                for (name, scale) in [("large", 1.15), ("small", 0.857), ("mini", 0.784)] {
                    c.extend([
                        lit!(name),
                        LocalGet(2),
                        call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ]);
                    get!(key, "I");
                    c.extend([
                        F64ConvertI32S,
                        F64Const(scale.into()),
                        F64Mul,
                        I32TruncSatF64S,
                        Return,
                        End,
                    ]);
                }
                c.push(End);
            }
            get!(key, "I");
        }
        "paintIcon" => {
            get!("artwork", "I");
            c.push(LocalGet(2));
            if m.descriptor == a::PLAIN_ICON {
                c.extend([LocalGet(1), LocalGet(3), LocalGet(4)]);
                get!("width", "I");
                get!("height", "I");
                c.push(I32Const(1));
            } else {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                    End,
                ]);
                c.extend((3..=6).map(LocalGet));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(I)),
                    I32Const(1),
                    Else,
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponentState", "()I"),
                    End,
                ]);
            }
            c.push(static_call!(a::BUILTIN, "render", a::RENDER));
        }
        "render" => {
            let ty = l.allocate(class, BUFFER)?;
            let arr = l.classes.load("[I")?;
            let init = l
                .construct(class, &method(BUFFER, "<init>", "(III)V"), ty, ty)?
                .context("Nimbus paint buffer")?;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(5),
                I32Const(0),
                I32LeS,
                LocalGet(6),
                I32Const(0),
                I32LeS,
                I32Or,
                If(EMPTY),
                Return,
                End,
                l.new_object(ty),
                LocalTee(8),
                LocalGet(5),
                LocalGet(6),
                I32Const(2),
                Call(init),
                LocalGet(5),
                LocalGet(6),
                I32Mul,
                l.new_array(arr),
                LocalSet(9),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!("java/awt/Component", "getBackground", "()Ljava/awt/Color;"),
                LocalTee(10),
            ]);
            let resource = l.classes.load(resources::RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([
                If(EMPTY),
                RefNull(NULL_REF),
                LocalSet(10),
                End,
                End,
                LocalGet(0),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(10),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(10),
                call!(COLOR, "getRGB", "()I"),
                End,
                LocalGet(10),
                RefIsNull,
                I32Eqz,
                lit!("scale"),
                static_call!(laf::MANAGER, "get", READ),
                LocalTee(10),
                RefIsNull,
                If(BlockType::Result(ValType::F32)),
                F32Const(1f32.into()),
                Else,
                LocalGet(10),
                call!("java/lang/Number", "floatValue", "()F"),
                End,
                LocalGet(9),
                cast(arr),
                Call(l.import(Import::SwingNimbusPixels)),
                LocalGet(8),
                I32Const(0),
                I32Const(0),
                LocalGet(5),
                LocalGet(6),
                LocalGet(9),
                I32Const(0),
                LocalGet(5),
                call!(BUFFER, "setRGB", "(IIII[III)V"),
                LocalGet(1),
                LocalGet(8),
                LocalGet(3),
                LocalGet(4),
                RefNull(NULL_REF),
                call!(
                    "java/awt/Graphics",
                    "drawImage",
                    "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z"
                ),
                Drop,
            ]);
        }
        _ => bail!("unknown Nimbus artwork {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
