use super::*;
const URL: &str = "java/net/URL";
const GET_URL: &str = "()Ljava/net/URL;";
const IMAGE: &str = "()Ljava/awt/Image;";
const TOOLKIT: &str = "java/awt/Toolkit";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! rect {
        ($id:expr,$key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! integer {
        ($name:expr,$fallback:expr) => {{
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getAttributes", tv::ATTR),
            ]);
            key!(h::ATTRIBUTE, $name, h::ATTRIBUTE_TYPE);
            c.extend([
                I32Const($fallback),
                stat!(h::HTML, "getIntegerAttributeValue", h::INTEGER),
            ]);
        }};
    }
    match k {
        "getAltText" | "getToolTipText" => html!("ALT"),
        "getLoadsSynchronously" => get!("sync", "Z"),
        "setLoadsSynchronously" => put!("sync", "Z", LocalGet(1)),
        "getNoImageIcon" | "getLoadingImageIcon" => {
            let icon = if k == "getNoImageIcon" {
                "html.missingImage"
            } else {
                "html.pendingImage"
            };
            c.extend([
                stat!(
                    "javax/swing/UIManager",
                    "getLookAndFeelDefaults",
                    "()Ljavax/swing/UIDefaults;"
                ),
                lit!(icon),
                call!("javax/swing/UIDefaults", "get", a::GET),
            ]);
        }
        "getImageURL" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            html!("SRC");
            let ty = l.allocate(class, URL)?;
            let init = l
                .construct(
                    class,
                    &method(URL, "<init>", "(Ljava/net/URL;Ljava/lang/String;)V"),
                    ty,
                    ty,
                )?
                .context("HTML image URL")?;
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                call!(kit::DOC, "getBase", GET_URL),
                LocalGet(1),
                Call(init),
                LocalGet(2),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/net/MalformedURLException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getImage" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(n, "getImageURL", GET_URL),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                lit!("imageCache"),
                Call(
                    l.virtual_call(
                        class,
                        &method("javax/swing/text/Document", "getProperty", a::GET),
                        true,
                    )?
                    .0,
                ),
                LocalTee(2),
                RefIsNull,
                If(E),
                stat!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                LocalGet(1),
                call!(TOOLKIT, "createImage", "(Ljava/net/URL;)Ljava/awt/Image;"),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                call!("java/util/Dictionary", "get", a::GET),
            ]);
        }
        "getAlignment" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                I32Eqz,
                If(E),
                F32Const(0.5f32.into()),
                Return,
                End,
            ]);
            html!("ALIGN");
            c.push(LocalSet(2));
            for (s, y) in [("top", 0f32), ("middle", 0.5f32)] {
                c.extend([
                    lit!(s),
                    LocalGet(2),
                    call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                    If(E),
                    F32Const(y.into()),
                    Return,
                    End,
                ]);
            }
            c.push(F32Const(1f32.into()));
        }
        "getPreferredSpan" => {
            axis!();
            c.extend([LocalGet(1), I32Eqz, If(BlockType::Result(I))]);
            if n == hv::HR {
                c.extend([I32Const(1), Else]);
                integer!("SIZE", 2);
                c.extend([I32Const(6), I32Add]);
            } else {
                integer!("WIDTH", 38);
                integer!("HSPACE", 0);
                c.extend([I32Const(2), I32Mul, I32Add, Else]);
                integer!("HEIGHT", 38);
                integer!("VSPACE", 0);
                c.extend([I32Const(2), I32Mul, I32Add]);
            }
            c.extend([End, F32ConvertI32S]);
        }
        "breakView" => c.push(RefNull(NULL_REF)),
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                call!(SHAPE, "getBounds", GET_BOUNDS),
                LocalSet(3),
            ]);
            if n == hv::HR {
                c.push(LocalGet(1));
                rect!(3, "x");
                rect!(3, "y");
                c.extend([I32Const(3), I32Add]);
                rect!(3, "width");
                integer!("SIZE", 2);
                c.push(call!(G, "fillRect", "(IIII)V"));
            } else {
                c.extend([
                    LocalGet(0),
                    call!(n, "getImage", IMAGE),
                    LocalTee(4),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    call!(n, "getAltText", "()Ljava/lang/String;"),
                    LocalTee(4),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(4),
                ]);
                rect!(3, "x");
                rect!(3, "y");
                c.extend([
                    I32Const(14),
                    I32Add,
                    call!(G, "drawString", "(Ljava/lang/String;II)V"),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(4),
                ]);
                for key in ["x", "y", "width", "height"] {
                    rect!(3, key);
                }
                c.extend([
                    RefNull(NULL_REF),
                    call!(
                        G,
                        "drawImage",
                        "(Ljava/awt/Image;IIIILjava/awt/image/ImageObserver;)Z"
                    ),
                    Drop,
                ]);
            }
        }
        "modelToView" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                call!(SHAPE, "getBounds", GET_BOUNDS),
                LocalSet(4),
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32Eq,
                If(E),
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
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(3),
                call!(SHAPE, "getBounds", GET_BOUNDS),
                LocalSet(5),
                LocalGet(1),
            ]);
            rect!(5, "x");
            rect!(5, "width");
            c.extend([I32Const(2), I32DivS, I32Add, F32ConvertI32S, F32Lt, If(E)]);
            let arr = l.classes.load(v::BIASES)?;
            for (bias, get) in [("Forward", "getStartOffset"), ("Backward", "getEndOffset")] {
                c.extend([LocalGet(4), cast(arr), I32Const(0)]);
                key!(BIAS, bias, "Ljavax/swing/text/Position$Bias;");
                c.extend([ArraySet(arr), LocalGet(0), call!(VIEW, get, "()I"), Return]);
                if bias == "Forward" {
                    c.push(End);
                }
            }
        }
        _ => bail!("unknown HTML image or rule view {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
