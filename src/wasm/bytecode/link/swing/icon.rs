//! AWT Toolkit, observer and MediaTracker bindings for ImageIcon.
use super::*;
use crate::java::classfile::swing::icon::*;
const EMPTY: BlockType = BlockType::Empty;
const AWT_IMAGE: &str = "java/awt/Image";
const TOOLKIT: &str = "java/awt/Toolkit";
const TEXT: &str = "()Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    macro_rules! prop {
        ($field:expr,$ty:expr) => {
            slot(l, class, m, &m.class, $field, $ty)?
        };
    }
    macro_rules! get {
        ($field:expr,$ty:expr) => {
            field(class, prop!($field, $ty), 0, &mut c)
        };
    }
    macro_rules! put {
        ($field:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, prop!($field, $ty)),
            ])
        };
    }
    macro_rules! invoke {
        ($ty:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($ty, $k, $d), false)?.0
        };
    }
    macro_rules! init {
        ($ty:expr,$d:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", $d), id, id)?
                .context("image icon constructor")?;
            (l.new_object(id), Call(init))
        }};
    }
    macro_rules! global {
        ($ty:expr,$name:expr,$d:expr,$write:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $ty.into(),
                    name: $name.into(),
                    descriptor: $d.into(),
                },
                true,
                $write,
            )?
            .index
        };
    }
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    if m.class == IMAGE_RESOURCE {
        let id = l.classes.load(IMAGE_ICON)?;
        let parent = l
            .construct(class, &method(IMAGE_ICON, "<init>", desc), id, class)?
            .context("UI icon")?;
        c.extend([LocalGet(0), LocalGet(1), Call(parent), End]);
        return Ok(Body::new(locals, c));
    }
    if matches!(m.class.as_str(), GRAY | OCEAN) {
        let ocean = m.class == OCEAN;
        const RGB: &str = "java/awt/image/RGBImageFilter";
        const SOURCE: &str = "java/awt/image/FilteredImageSource";
        const VARIANTS: &str = "java/awt/image/MultiResolutionImage";
        const MULTI: &str = "java/awt/image/BaseMultiResolutionImage";
        match key {
            "<init>" => {
                let id = l.classes.load(RGB)?;
                if let Some(parent) =
                    l.construct(class, &method(RGB, "<init>", "()V"), id, class)?
                {
                    c.extend([LocalGet(0), Call(parent)]);
                }
                if ocean {
                    put!("minimum", "I", LocalGet(1));
                    put!("maximum", "I", LocalGet(2));
                } else {
                    put!("brighter", "Z", LocalGet(1));
                    put!("percent", "I", LocalGet(2));
                }
                let palette = slot(l, class, m, RGB, "canFilterIndexColorModel", "Z")?;
                c.extend([LocalGet(0), cast(class), I32Const(1), store(class, palette)]);
            }
            "filterRGB" if ocean => {
                get!("minimum", "I");
                get!("maximum", "I");
                c.extend([LocalGet(3), Call(l.import(Import::SwingOceanPixel))]);
            }
            "filterRGB" => {
                get!("brighter", "Z");
                get!("percent", "I");
                c.extend([LocalGet(3), Call(l.import(Import::SwingGrayPixel))]);
            }
            "createDisabledImage" => {
                let single =
                    l.call(class, &method(GRAY, "createDisabledImageImpl", desc), false)?;
                if l.classes.target_release() >= 9 {
                    let variants = l.classes.load(VARIANTS)?;
                    let images = l.classes.load("[Ljava/awt/Image;")?;
                    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
                    c.push(LocalGet(0));
                    l.type_test(variants, &mut c);
                    let (new, ctor) = init!(MULTI, "([Ljava/awt/Image;)V");
                    c.extend([
                        If(EMPTY),
                        LocalGet(0),
                        Call(
                            l.virtual_call(
                                class,
                                &method(VARIANTS, "getResolutionVariants", "()Ljava/util/List;"),
                                true,
                            )?
                            .0,
                        ),
                        LocalTee(1),
                        Call(
                            l.virtual_call(class, &method("java/util/List", "size", "()I"), true)?
                                .0,
                        ),
                        l.new_array(images),
                        LocalSet(2),
                        LocalGet(1),
                        LocalGet(2),
                        cast(images),
                        RefFunc(
                            l.virtual_call(
                                class,
                                &method("java/util/List", "get", "(I)Ljava/lang/Object;"),
                                true,
                            )?
                            .0,
                        ),
                        RefFunc(single),
                        Call(l.import(Import::SwingGrayVariants)),
                        new,
                        LocalTee(3),
                        LocalGet(2),
                        ctor,
                        LocalGet(3),
                        Return,
                        End,
                    ]);
                }
                c.extend([LocalGet(0), Call(single)]);
            }
            "createDisabledImageImpl" => {
                let filter = unjw_swing::colorchooser::GrayFilter::DISABLED;
                let (new, ctor) = if ocean {
                    init!(OCEAN, "(II)V")
                } else {
                    init!(GRAY, "(ZI)V")
                };
                let (source, init_source) = init!(
                    SOURCE,
                    "(Ljava/awt/image/ImageProducer;Ljava/awt/image/ImageFilter;)V"
                );
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    new,
                    LocalTee(1),
                    I32Const(if ocean { 180 } else { filter.brighter as i32 }),
                    I32Const(if ocean { 215 } else { filter.percent }),
                    ctor,
                    source,
                    LocalTee(2),
                    LocalGet(0),
                    Call(invoke!(
                        AWT_IMAGE,
                        "getSource",
                        "()Ljava/awt/image/ImageProducer;"
                    )),
                    LocalGet(1),
                    init_source,
                    Call(l.call(
                        class,
                        &method(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                        false,
                    )?),
                    LocalGet(2),
                    Call(invoke!(
                        TOOLKIT,
                        "createImage",
                        "(Ljava/awt/image/ImageProducer;)Ljava/awt/Image;"
                    )),
                ]);
            }
            _ => bail!("unhandled gray filter {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if m.class == ACCESS_ICON {
        match key {
            "<init>" => put!("this$0", ICON_TYPE, LocalGet(1)),
            "getAccessibleRole" => {
                let ty = "javax/accessibility/AccessibleRole";
                let id = l.classes.load(ty)?;
                c.extend([
                    Call(l.initialize(id)),
                    GlobalGet(global!(
                        ty,
                        "ICON",
                        "Ljavax/accessibility/AccessibleRole;",
                        false
                    )),
                ]);
            }
            "getAccessibleIndexInParent" => c.push(I32Const(-1)),
            "getAccessibleChildrenCount" => c.push(I32Const(0)),
            "getAccessibleIconDescription"
            | "setAccessibleIconDescription"
            | "getAccessibleIconWidth"
            | "getAccessibleIconHeight" => {
                get!("this$0", ICON_TYPE);
                if key.starts_with("set") {
                    c.push(LocalGet(1));
                }
                let method_name = key
                    .replace("AccessibleIconDescription", "Description")
                    .replace("AccessibleIcon", "Icon");
                c.push(Call(invoke!(IMAGE_ICON, &method_name, desc)));
            }
            _ => c.push(RefNull(NULL_REF)),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let component = global!(
        IMAGE_ICON,
        "component",
        "Ljava/awt/Component;",
        key == "<clinit>"
    );
    if let Some((name, _, ty)) = IMAGE_PROPERTIES
        .into_iter()
        .find(|(_, prop, _)| key.get(3..) == Some(*prop))
    {
        if key.starts_with("get") {
            get!(name, ty);
        } else {
            put!(name, ty, LocalGet(1));
            if ty == IMAGE {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(invoke!(IMAGE_ICON, "loadImage", "(Ljava/awt/Image;)V")),
                ]);
            }
        }
    } else {
        match key {
            "<clinit>" => {
                let tracker = global!(IMAGE_ICON, "tracker", "Ljava/awt/MediaTracker;", true);
                let (canvas, new_canvas) = init!("java/awt/Canvas", "()V");
                let (value, ctor) = init!(TRACKER, "(Ljava/awt/Component;)V");
                locals.push(PAYLOAD);
                c.extend([
                    canvas,
                    LocalTee(0),
                    new_canvas,
                    LocalGet(0),
                    GlobalSet(component),
                    value,
                    LocalTee(0),
                    GlobalGet(component),
                    ctor,
                    LocalGet(0),
                    GlobalSet(tracker),
                ]);
            }
            "<init>" => {
                put!("width", "I", I32Const(-1));
                put!("height", "I", I32Const(-1));
                let n = l.signature(desc)?.params.len() as u32;
                if n > 0 {
                    let raw = desc.starts_with("(Ljava/awt/Image;");
                    let bytes = desc.starts_with("([B");
                    let url = desc.starts_with("(Ljava/net/URL;");
                    let img = n + 1;
                    let comment = n + 2;
                    locals.extend([PAYLOAD, PAYLOAD]);
                    if raw {
                        nonnull(1, l, &mut c);
                        c.extend([LocalGet(1), LocalSet(img)]);
                    } else {
                        let (method_name, signature) = if bytes {
                            ("createImage", "([B)Ljava/awt/Image;")
                        } else if url {
                            ("getImage", "(Ljava/net/URL;)Ljava/awt/Image;")
                        } else {
                            ("getImage", "(Ljava/lang/String;)Ljava/awt/Image;")
                        };
                        c.extend([
                            Call(l.call(
                                class,
                                &method(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                                false,
                            )?),
                            LocalGet(1),
                            Call(invoke!(TOOLKIT, method_name, signature)),
                            LocalTee(img),
                            RefIsNull,
                            If(EMPTY),
                            Return,
                            End,
                        ]);
                    }
                    put!("image", IMAGE, LocalGet(img));
                    if raw || bytes && n == 1 {
                        c.extend([LocalGet(img),Call(l.string_literal(&"comment".encode_utf16().collect::<Vec<_>>()).1),RefNull(NULL_REF),
                        Call(invoke!(AWT_IMAGE,"getProperty","(Ljava/lang/String;Ljava/awt/image/ImageObserver;)Ljava/lang/Object;")),LocalTee(comment),
                        RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/String")?)),If(EMPTY)]);
                        put!("description", LABEL, LocalGet(comment));
                        c.push(End);
                    } else if n == 2 {
                        put!("description", LABEL, LocalGet(2));
                    } else if url {
                        c.extend([
                            LocalGet(1),
                            Call(invoke!("java/net/URL", "toExternalForm", TEXT)),
                            LocalSet(comment),
                        ]);
                        put!("description", LABEL, LocalGet(comment));
                    } else {
                        put!("description", LABEL, LocalGet(1));
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(img),
                        Call(invoke!(IMAGE_ICON, "loadImage", "(Ljava/awt/Image;)V")),
                    ]);
                    if raw && n == 2 {
                        put!("description", LABEL, LocalGet(2));
                    }
                }
            }
            "loadImage" => {
                let (value, ctor) = init!(TRACKER, "(Ljava/awt/Component;)V");
                locals.extend([PAYLOAD, ValType::I32, ValType::I32, ValType::I32]);
                c.extend([
                    value,
                    LocalTee(2),
                    GlobalGet(component),
                    ctor,
                    LocalGet(2),
                    LocalGet(1),
                ]);
                get!("imageObserver", OBSERVER);
                for (ty, k, d) in [
                    (TRACKER, "addImage", "(Ljava/awt/Image;I)V"),
                    (TRACKER, "waitForID", "(IJ)Z"),
                    (TRACKER, "statusID", "(IZ)I"),
                    (TRACKER, "removeImage", "(Ljava/awt/Image;I)V"),
                    (AWT_IMAGE, "getWidth", "(Ljava/awt/image/ImageObserver;)I"),
                    (AWT_IMAGE, "getHeight", "(Ljava/awt/image/ImageObserver;)I"),
                ] {
                    c.push(RefFunc(invoke!(ty, k, d)));
                }
                c.extend([
                    Call(l.import(Import::SwingTrackImage)),
                    LocalSet(5),
                    LocalSet(4),
                    LocalSet(3),
                ]);
                put!("loadStatus", "I", LocalGet(3));
                put!("width", "I", LocalGet(4));
                put!("height", "I", LocalGet(5));
            }
            "getIconWidth" => get!("width", "I"),
            "getIconHeight" => get!("height", "I"),
            "getImageLoadStatus" => get!("loadStatus", "I"),
            "paintIcon" => {
                locals.push(PAYLOAD);
                c.push(LocalGet(2));
                get!("image", IMAGE);
                c.extend([LocalGet(3), LocalGet(4)]);
                get!("imageObserver", OBSERVER);
                c.extend([
                    LocalTee(5),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    Else,
                    LocalGet(5),
                    End,
                    Call(invoke!(
                        "java/awt/Graphics",
                        "drawImage",
                        "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z"
                    )),
                    Drop,
                ]);
            }
            "toString" => {
                locals.push(PAYLOAD);
                get!("description", LABEL);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    Call(
                        l.special_call(
                            class,
                            &method("java/lang/Object", "toString", TEXT),
                            false,
                        )?
                        .0,
                    ),
                    Else,
                    LocalGet(1),
                    End,
                ]);
            }
            "getAccessibleContext" => {
                locals.push(PAYLOAD);
                let (obj, ctor) = init!(ACCESS_ICON, "(Ljavax/swing/ImageIcon;)V");
                get!("accessibleContext", CONTEXT);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    obj,
                    LocalTee(1),
                    LocalGet(0),
                    ctor,
                ]);
                put!("accessibleContext", CONTEXT, LocalGet(1));
                c.extend([End, LocalGet(1)]);
            }
            _ => bail!("unknown image icon method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
