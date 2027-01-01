//! Class-level image handles and a separate cache for resolution variants.
use super::*;
const VOLATILE: &str = "java/awt/image/VolatileImage";
const IMAGE_GRAPHICS: &str = "()Ljava/awt/Graphics;";
const CONFIG_GET: &str = "()Ljava/awt/GraphicsConfiguration;";
const COMP: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    // MultiResolutionImage and its abstract base are available since Java 9.
    // A Java 8 guest caches the original-size raster itself.
    let multi = l.classes.target_release() >= 9;
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! cache {
        () => {
            Call(
                l.special_call(
                    class,
                    &method(cp::PAINTER, "getCache", cp::CLASS_CACHE),
                    false,
                )?
                .0,
            )
        };
    }
    macro_rules! alloc{($name:expr,$sig:expr,$idx:expr $(,$arg:expr)*)=>{{
        let id=l.allocate(class,$name)?;
        let ctor=l.construct(class,&method($name,"<init>",$sig),id,id)?.context("cached painter resource")?;
        c.extend([l.new_object(id),LocalTee($idx),$($arg,)*Call(ctor),LocalGet($idx)]);
    }};}
    macro_rules! config {
        () => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(OBJ),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                call!(COMP, "getGraphicsConfiguration", CONFIG_GET),
                End,
            ])
        };
    }
    match (n, k) {
        (cp::MULTI, "<init>") => {
            let parent = "java/awt/image/AbstractMultiResolutionImage";
            let ty = l.classes.load(parent)?;
            c.extend([
                LocalGet(0),
                Call(
                    l.construct(class, &method(parent, "<init>", "()V"), ty, class)?
                        .context("multiple resolution painter")?,
                ),
            ]);
            put!("this$0", cp::PAINTER_TYPE, LocalGet(1));
            put!("baseWidth", "I", LocalGet(2));
            put!("baseHeight", "I", LocalGet(3));
        }
        (cp::MULTI, "setParams") => {
            put!("component", cp::COMPONENT, LocalGet(1));
            put!("args", cp::ARGS, LocalGet(2));
        }
        (cp::MULTI, "getWidth") => get!("baseWidth", "I"),
        (cp::MULTI, "getHeight") => get!("baseHeight", "I"),
        (cp::MULTI, "getBaseImage") => {
            c.push(LocalGet(0));
            get!("baseWidth", "I");
            c.push(F64ConvertI32S);
            get!("baseHeight", "I");
            c.extend([
                F64ConvertI32S,
                call!(n, "getResolutionVariant", cp::VARIANT),
            ]);
        }
        (cp::MULTI, "getResolutionVariant") => {
            get!("this$0", cp::PAINTER_TYPE);
            get!("component", cp::COMPONENT);
            get!("baseWidth", "I");
            get!("baseHeight", "I");
            for id in [1, 2] {
                c.extend([
                    LocalGet(id),
                    F64Const(0.5.into()),
                    F64Add,
                    F64Floor,
                    I32TruncSatF64S,
                ]);
            }
            get!("args", cp::ARGS);
            c.push(call!(cp::PAINTER, "getImage", cp::RASTER));
        }
        (cp::MULTI, "getResolutionVariants") => {
            let arr = l.classes.load(cp::ARGS)?;
            c.extend([
                LocalGet(0),
                call!(n, "getBaseImage", cp::BASE),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                static_call!(
                    "java/util/Arrays",
                    "asList",
                    "([Ljava/lang/Object;)Ljava/util/List;"
                ),
            ]);
        }
        (_, "<clinit>") => {
            locals.push(PAYLOAD);
            make!(HASH, 0);
            c.push(GlobalSet(global!("cacheMap", cp::MAP)));
            if multi {
                alloc!(cp::CACHE, "(I)V", 0, I32Const(32));
                c.push(GlobalSet(global!("rasters", cp::CACHE_TYPE)));
            }
        }
        (_, "<init>") => c.extend([
            LocalGet(0),
            cache!(),
            LocalGet(1),
            call!(cp::CACHE, "setMaxCount", "(I)V"),
        ]),
        (_, "getCache") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let map = global!("cacheMap", cp::MAP);
            c.extend([
                GlobalGet(map),
                LocalGet(0),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                LocalTee(1),
                call!(HASH, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                GlobalGet(map),
                LocalGet(1),
            ]);
            alloc!(cp::CACHE, "(I)V", 2, I32Const(1));
            c.extend([
                call!(
                    HASH,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                End,
                LocalGet(2),
            ]);
        }
        (_, "flush") => c.extend([LocalGet(0), cache!(), call!(cp::CACHE, "flush", "()V")]),
        (_, "paint") => {
            locals.extend([PAYLOAD; 3]);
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
            ]);
            if multi {
                c.extend([LocalGet(0), cache!(), LocalSet(8)]);
                config!();
                c.push(LocalSet(9));
                macro_rules! key {
                    () => {
                        c.extend([
                            LocalGet(8),
                            LocalGet(0),
                            LocalGet(9),
                            LocalGet(5),
                            LocalGet(6),
                            LocalGet(7),
                        ])
                    };
                }
                key!();
                c.extend([
                    call!(cp::CACHE, "getImage", cp::GET),
                    LocalTee(10),
                    RefIsNull,
                    If(EMPTY),
                ]);
                key!();
                alloc!(
                    cp::MULTI,
                    cp::MULTI_CTOR,
                    10,
                    LocalGet(0),
                    LocalGet(5),
                    LocalGet(6)
                );
                c.extend([
                    call!(cp::CACHE, "setImage", cp::SET),
                    End,
                    LocalGet(10),
                    LocalGet(1),
                    LocalGet(7),
                    call!(cp::MULTI, "setParams", cp::PARAMS),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(7),
                    call!(cp::PAINTER, "getImage", cp::RASTER),
                    LocalSet(10),
                ]);
            }
            c.extend((0..=6).map(LocalGet));
            c.extend([
                LocalGet(10),
                LocalGet(7),
                call!(cp::PAINTER, "paintImage", cp::DRAW),
            ]);
        }
        (_, "paintImage") => {
            c.extend([LocalGet(2), LocalGet(7)]);
            if multi {
                c.extend([
                    RefTestNonNull(HeapType::Concrete(l.classes.load(cp::MULTI)?)),
                    If(OBJ),
                    LocalGet(7),
                    call!(cp::MULTI, "getBaseImage", cp::BASE),
                    Else,
                    LocalGet(7),
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(4),
                RefNull(NULL_REF),
                call!(GRAPHICS, "drawImage", DRAW),
                Drop,
            ]);
        }
        (_, "getImage") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            let cache = if multi {
                Some(global!("rasters", cp::CACHE_TYPE))
            } else {
                None
            };
            let volatile = l.classes.load(VOLATILE)?;
            config!();
            c.push(LocalSet(7));
            macro_rules! key {
                () => {{
                    if let Some(index) = cache {
                        c.push(GlobalGet(index));
                    } else {
                        c.extend([LocalGet(0), cache!()]);
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(7),
                        LocalGet(4),
                        LocalGet(5),
                        LocalGet(6),
                    ])
                }};
            }
            key!();
            c.extend([
                call!(cp::CACHE, "getImage", cp::GET),
                LocalSet(8),
                Block(EMPTY),
                Loop(EMPTY),
                I32Const(0),
                LocalSet(10),
                LocalGet(8),
                RefTestNonNull(HeapType::Concrete(volatile)),
                If(EMPTY),
                LocalGet(8),
                LocalGet(7),
                call!(VOLATILE, "validate", "(Ljava/awt/GraphicsConfiguration;)I"),
                LocalTee(10),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(8),
                call!(IMAGE, "flush", "()V"),
                RefNull(NULL_REF),
                LocalSet(8),
                End,
                End,
            ]);
            c.extend([
                LocalGet(8),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(7),
                LocalGet(6),
                call!(n, "createImage", cp::CREATE),
                LocalSet(8),
            ]);
            key!();
            c.extend([
                LocalGet(8),
                call!(cp::CACHE, "setImage", cp::SET),
                I32Const(1),
                LocalSet(10),
                End,
            ]);
            c.extend([
                LocalGet(10),
                If(EMPTY),
                LocalGet(8),
                call!(IMAGE, "getGraphics", IMAGE_GRAPHICS),
                LocalSet(9),
                LocalGet(9),
            ]);
            for (size, base) in [(4, 2), (5, 3)] {
                c.extend([
                    LocalGet(size),
                    F64ConvertI32S,
                    LocalGet(base),
                    F64ConvertI32S,
                    F64Div,
                ]);
            }
            c.extend([
                call!("java/awt/Graphics2D", "scale", "(DD)V"),
                LocalGet(0),
                LocalGet(1),
                LocalGet(8),
                LocalGet(9),
                LocalGet(2),
                LocalGet(3),
                LocalGet(6),
                call!(n, "paintToImage", cp::TO_IMAGE),
                LocalGet(9),
                call!(GRAPHICS, "dispose", "()V"),
                End,
            ]);
            c.extend([
                LocalGet(8),
                RefTestNonNull(HeapType::Concrete(volatile)),
                I32Eqz,
                BrIf(1),
                LocalGet(8),
                call!(VOLATILE, "contentsLost", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(11),
                I32Const(1),
                I32Add,
                LocalTee(11),
                I32Const(3),
                I32LtS,
                BrIf(0),
                End,
                End,
                LocalGet(8),
            ]);
        }
        _ => bail!("unsupported cached painting {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
