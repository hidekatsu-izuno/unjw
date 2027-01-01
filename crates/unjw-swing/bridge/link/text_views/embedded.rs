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
    let icon = n == tv::ICON;
    ops!(l, class, m, n, c);
    match k {
        "createComponent" => c.extend([
            LocalGet(0),
            call!(VIEW, "getAttributes", tv::ATTR),
            stat!(
                attrs::STYLE,
                "getComponent",
                "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Component;"
            ),
        ]),
        "getComponent" => get!("component", attrs::COMPONENT),
        "setParent" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(VIEW, k, v::SET_PARENT),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
            ]);
            put!("component", attrs::COMPONENT, RefNull(NULL_REF));
            c.extend([
                Else,
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                LocalGet(0),
                call!(n, "createComponent", "()Ljava/awt/Component;"),
                store(class, slot(l, class, m, n, "component", attrs::COMPONENT)?),
                End,
                End,
            ]);
        }
        "getPreferredSpan" | "getMaximumSpan" | "getMinimumSpan" => {
            invalid_axis!();
            if icon {
                get!("icon", attrs::ICON);
                c.push(call!("javax/swing/Icon", "getIconWidth", "()I"));
                get!("icon", attrs::ICON);
                c.push(call!("javax/swing/Icon", "getIconHeight", "()I"));
            } else {
                locals.push(PAYLOAD);
                get!("component", attrs::COMPONENT);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    F32Const(0f32.into()),
                    Return,
                    End,
                    LocalGet(2),
                    call!(AWT, &k.replace("Span", "Size"), "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                ]);
                let dim = "java/awt/Dimension";
                for prop in ["width", "height"] {
                    field(
                        l.classes.load(dim)?,
                        read_slot(l, class, m, dim, prop, "I")?,
                        2,
                        &mut c,
                    );
                }
            }
            c.extend([LocalGet(1), I32Eqz, Select, F32ConvertI32S]);
        }
        "getAlignment" => c.extend([
            F32Const(if icon { 1f32 } else { 0.5f32 }.into()),
            F32Const(0.5f32.into()),
            LocalGet(1),
            I32Const(1),
            I32Eq,
            Select,
        ]),
        "paint" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(2), call!(SHAPE, "getBounds", BOUNDS), LocalSet(3)]);
            if icon {
                get!("icon", attrs::ICON);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getContainer", v::HOST),
                    LocalGet(1),
                ]);
                rect!(3, "x");
                rect!(3, "y");
                c.push(call!(
                    "javax/swing/Icon",
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ));
            } else {
                get!("component", attrs::COMPONENT);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                get!("component", attrs::COMPONENT);
                c.extend([
                    LocalGet(3),
                    call!(AWT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            }
        }
        "modelToView" => {
            locals.extend([PAYLOAD, I]);
            let ty = l.allocate(class, BAD)?;
            let ctor = l
                .construct(
                    class,
                    &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                    ty,
                    ty,
                )?
                .context("embedded bounds")?;
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                I32LtS,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                LocalTee(5),
                I32GtS,
                I32Or,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(4),
                lit!("not in range"),
                LocalGet(1),
                Call(ctor),
                LocalGet(4),
                Throw(exceptions::TAG),
                End,
                LocalGet(2),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(4),
                LocalGet(1),
                LocalGet(5),
                I32Eq,
                If(EMPTY),
            ]);
            let r = l.classes.load(RECT)?;
            c.extend([LocalGet(4), cast(r)]);
            rect!(4, "x");
            rect!(4, "width");
            c.extend([
                I32Add,
                store(r, slot(l, class, m, RECT, "x", "I")?),
                End,
                LocalGet(4),
                cast(r),
                I32Const(0),
                store(r, slot(l, class, m, RECT, "width", "I")?),
                LocalGet(4),
            ]);
        }
        "viewToModel" => {
            c.push(LocalGet(1));
            rect!(3, "x");
            rect!(3, "width");
            c.extend([
                I32Const(2),
                I32DivS,
                I32Add,
                F32ConvertI32S,
                F32Lt,
                If(EMPTY),
            ]);
            let arr = l.classes.load(v::BIASES)?;
            for (bias, get) in [("Forward", "getStartOffset"), ("Backward", "getEndOffset")] {
                c.extend([LocalGet(4), cast(arr), I32Const(0)]);
                bias!(bias);
                c.extend([ArraySet(arr), LocalGet(0), call!(VIEW, get, "()I"), Return]);
                if bias == "Forward" {
                    c.push(End);
                }
            }
        }
        _ => bail!("embedded view {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
