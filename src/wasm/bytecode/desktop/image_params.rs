//! WasmGC state and validation for ImageIO parameter objects.
use super::*;
use crate::wasm::bytecode::{
    documents::{cast, field},
    link::NULL_REF,
};

const I: ValType = ValType::I32;
pub(super) const BASE: &[ValType] = &[
    PAYLOAD, I, I, I, I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
];
pub(super) const READ: &[ValType] = &[PAYLOAD, I, I, PAYLOAD, I, PAYLOAD];
pub(super) const WRITE: &[ValType] = &[
    PAYLOAD,
    I,
    I,
    PAYLOAD,
    ValType::F32,
    I,
    I,
    I,
    I,
    I,
    I,
    I,
    I,
    PAYLOAD,
    I,
    I,
    PAYLOAD,
    I,
    I,
];
// Two private slots after ImageWriteParam's protected fields.
pub(super) const CODEC_FLAG: u32 = 27;
pub(super) const CODEC: u32 = 28;
pub(super) const GIF_CODEC: i32 = 5;
type Fields = &'static [(u16, &'static str, &'static str)];
pub(in crate::wasm::bytecode) fn declared(k: Class) -> (Fields, usize) {
    match k {
        IIOParam => (
            &[
                (PROTECTED, "sourceRegion", "Ljava/awt/Rectangle;"),
                (PROTECTED, "sourceXSubsampling", "I"),
                (PROTECTED, "sourceYSubsampling", "I"),
                (PROTECTED, "subsamplingXOffset", "I"),
                (PROTECTED, "subsamplingYOffset", "I"),
                (PROTECTED, "sourceBands", "[I"),
                (
                    PROTECTED,
                    "destinationType",
                    "Ljavax/imageio/ImageTypeSpecifier;",
                ),
                (PROTECTED, "destinationOffset", "Ljava/awt/Point;"),
                (
                    PROTECTED,
                    "controller",
                    "Ljavax/imageio/IIOParamController;",
                ),
                (
                    PROTECTED,
                    "defaultController",
                    "Ljavax/imageio/IIOParamController;",
                ),
            ],
            0,
        ),
        ImageReadParam => (
            &[
                (PROTECTED, "destinationBands", "[I"),
                (PROTECTED, "minProgressivePass", "I"),
                (PROTECTED, "numProgressivePasses", "I"),
                (PROTECTED, "destination", "Ljava/awt/image/BufferedImage;"),
                (PROTECTED, "canSetSourceRenderSize", "Z"),
                (PROTECTED, "sourceRenderSize", "Ljava/awt/Dimension;"),
            ],
            BASE.len(),
        ),
        ImageWriteParam => (
            &[
                (PROTECTED, "locale", "Ljava/util/Locale;"),
                (PROTECTED, "progressiveMode", "I"),
                (PROTECTED, "compressionMode", "I"),
                (PROTECTED, "compressionType", "Ljava/lang/String;"),
                (PROTECTED, "compressionQuality", "F"),
                (PROTECTED, "canWriteTiles", "Z"),
                (PROTECTED, "tilingMode", "I"),
                (PROTECTED, "tileWidth", "I"),
                (PROTECTED, "tileHeight", "I"),
                (PROTECTED, "tileGridXOffset", "I"),
                (PROTECTED, "tileGridYOffset", "I"),
                (PROTECTED, "canOffsetTiles", "Z"),
                (PROTECTED, "tilingSet", "Z"),
                (PROTECTED, "preferredTileSizes", "[Ljava/awt/Dimension;"),
                (PROTECTED, "canWriteProgressive", "Z"),
                (PROTECTED, "canWriteCompressed", "Z"),
                (PROTECTED, "compressionTypes", "[Ljava/lang/String;"),
            ],
            BASE.len(),
        ),
        _ => unreachable!(),
    }
}
const TIFF: &[&str] = &[
    "CCITT RLE",
    "CCITT T.4",
    "CCITT T.6",
    "LZW",
    "JPEG",
    "ZLib",
    "PackBits",
    "Deflate",
    "Exif JPEG",
];
const BMP: &[&str] = &[
    "BI_RGB",
    "BI_RLE8",
    "BI_RLE4",
    "BI_BITFIELDS",
    "BI_JPEG",
    "BI_PNG",
];
const QT: &str = "[Ljavax/imageio/plugins/jpeg/JPEGQTable;";
const HT: &str = "[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;";
const TABLES: &str = "([Ljavax/imageio/plugins/jpeg/JPEGQTable;[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;)V";
const NULL: W<'static> = W::RefNull(NULL_REF);
const BAD: Builtin = Builtin::IllegalArgumentException;
const STATE: Builtin = Builtin::IllegalStateException;
const UNSUPPORTED: Builtin = Builtin::UnsupportedOperationException;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init(Class, bool),
    Tiling(usize),
    RenderSize(bool),
    Get(u32),
    Set(u32),

    SourceRegion(bool),
    Offset(bool),
    Bands(u32, bool),
    Sample,
    Passes,
    MaxPass,
    DestinationType,
    HasController,
    Activate,
    Abstract,
    Compressed,
    Progressive,
    ProgressMode(bool),
    Mode(bool),
    Types,
    CompressionType(bool),
    Localized,
    Unset,
    Quality(bool),
    Lossless,
    Rate,
    Descriptions,
    Values,
    HasTables(u32),
    Tables(u32, bool),
    Table(u32, &'static str),
}
// JPEG subclasses append three arrays after their inherited fields.
fn start(c: Class) -> u32 {
    (BASE.len()
        + if c == JPEGImageReadParam {
            READ.len()
        } else {
            WRITE.len()
        }) as u32
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (IIOParam | ImageReadParam | ImageWriteParam | BMPImageWriteParam | JPEGImageReadParam, "<init>", "()V") => Self::Init(class, false),
        (ImageWriteParam | BMPImageWriteParam | JPEGImageWriteParam, "<init>", "(Ljava/util/Locale;)V") => Self::Init(class, true),
        (IIOParam, "getSourceRegion", "()Ljava/awt/Rectangle;") => Self::SourceRegion(false),
        (IIOParam, "setSourceRegion", "(Ljava/awt/Rectangle;)V") => Self::SourceRegion(true),
        (IIOParam, "setSourceSubsampling", "(IIII)V") => Self::Sample,
        (IIOParam, "getSourceXSubsampling", "()I") => Self::Get(1),
        (IIOParam, "getSourceYSubsampling", "()I") => Self::Get(2),
        (IIOParam, "getSubsamplingXOffset", "()I") => Self::Get(3),
        (IIOParam, "getSubsamplingYOffset", "()I") => Self::Get(4),
        (IIOParam, "getSourceBands", "()[I") => Self::Bands(5, false),
        (IIOParam, "setSourceBands", "([I)V") => Self::Bands(5, true),
        (IIOParam, "getDestinationType", "()Ljavax/imageio/ImageTypeSpecifier;") => Self::Get(6),
        (IIOParam, "setDestinationType", "(Ljavax/imageio/ImageTypeSpecifier;)V") => Self::Set(6),
        (IIOParam, "getDestinationOffset", "()Ljava/awt/Point;") => Self::Offset(false),
        (IIOParam, "setDestinationOffset", "(Ljava/awt/Point;)V") => Self::Offset(true),
        (IIOParam, "getController", "()Ljavax/imageio/IIOParamController;") => Self::Get(8),
        (IIOParam, "setController", "(Ljavax/imageio/IIOParamController;)V") => Self::Set(8),
        (IIOParam, "getDefaultController", "()Ljavax/imageio/IIOParamController;") => Self::Get(9),
        (IIOParam, "hasController", "()Z") => Self::HasController,
        (IIOParam, "activateController", "()Z") => Self::Activate,
        (IIOParamController, "activate", "(Ljavax/imageio/IIOParam;)Z") => Self::Abstract,
        (ImageReadParam, "setDestinationType", "(Ljavax/imageio/ImageTypeSpecifier;)V") => Self::DestinationType,
        (ImageReadParam, "setDestination", "(Ljava/awt/image/BufferedImage;)V") => Self::Set(13),
        (ImageReadParam, "getDestination", "()Ljava/awt/image/BufferedImage;") => Self::Get(13),
        (ImageReadParam, "getDestinationBands", "()[I") => Self::Bands(10, false),
        (ImageReadParam, "setDestinationBands", "([I)V") => Self::Bands(10, true),
        (ImageReadParam, "setSourceProgressivePasses", "(II)V") => Self::Passes,
        (ImageReadParam, "getSourceMinProgressivePass", "()I") => Self::Get(11),
        (ImageReadParam, "getSourceNumProgressivePasses", "()I") => Self::Get(12),
        (ImageReadParam, "getSourceMaxProgressivePass", "()I") => Self::MaxPass,
        (ImageReadParam, "canSetSourceRenderSize", "()Z")  => Self::Get(14),
        (ImageReadParam, "getSourceRenderSize", "()Ljava/awt/Dimension;") => Self::RenderSize(false),
        (ImageReadParam, "setSourceRenderSize", "(Ljava/awt/Dimension;)V") => Self::RenderSize(true),
        (TiffWriteParam,"<init>","()V")=>Self::Init(class,false),
        (ImageWriteParam,"canWriteTiles","()Z")=>Self::Get(15),
        (ImageWriteParam,"canOffsetTiles","()Z")=>Self::Get(21),
        (ImageWriteParam,"getPreferredTileSizes","()[Ljava/awt/Dimension;")=>Self::Tiling(8),
        (ImageWriteParam,"getTilingMode","()I")=>Self::Tiling(0),
        (ImageWriteParam,"setTilingMode","(I)V")=>Self::Tiling(1),
        (ImageWriteParam,"setTiling","(IIII)V")=>Self::Tiling(2),
        (ImageWriteParam,"unsetTiling","()V")=>Self::Tiling(3),
        (ImageWriteParam,"getTileWidth","()I")=>Self::Tiling(4),
        (ImageWriteParam,"getTileHeight","()I")=>Self::Tiling(5),
        (ImageWriteParam,"getTileGridXOffset","()I")=>Self::Tiling(6),
        (ImageWriteParam,"getTileGridYOffset","()I")=>Self::Tiling(7),
        (ImageWriteParam, "getLocale", "()Ljava/util/Locale;") => Self::Get(10),
        (ImageWriteParam, "canWriteProgressive", "()Z") => Self::Progressive,
        (ImageWriteParam, "getProgressiveMode", "()I") => Self::ProgressMode(false),
        (ImageWriteParam, "setProgressiveMode", "(I)V") => Self::ProgressMode(true),
        (ImageWriteParam, "canWriteCompressed", "()Z") => Self::Compressed,
        (ImageWriteParam, "getCompressionMode", "()I") => Self::Mode(false),
        (ImageWriteParam, "setCompressionMode", "(I)V") => Self::Mode(true),
        (ImageWriteParam, "getCompressionTypes", "()[Ljava/lang/String;") => Self::Types,
        (ImageWriteParam, "getCompressionType", STRING) => Self::CompressionType(false),
        (ImageWriteParam, "setCompressionType", "(Ljava/lang/String;)V") => Self::CompressionType(true),
        (ImageWriteParam, "getLocalizedCompressionTypeName", STRING) => Self::Localized,
        (ImageWriteParam | JPEGImageWriteParam, "unsetCompression", "()V") => Self::Unset,
        (ImageWriteParam | JPEGImageWriteParam, "isCompressionLossless", "()Z") => Self::Lossless,
        (ImageWriteParam, "getCompressionQuality", "()F") => Self::Quality(false),
        (ImageWriteParam, "setCompressionQuality", "(F)V") => Self::Quality(true),
        (ImageWriteParam, "getBitRate", "(F)F") => Self::Rate,
        (ImageWriteParam | JPEGImageWriteParam, "getCompressionQualityDescriptions", "()[Ljava/lang/String;") => Self::Descriptions,
        (ImageWriteParam | JPEGImageWriteParam, "getCompressionQualityValues", "()[F") => Self::Values,
        (BMPImageWriteParam, "isTopDown", "()Z") => Self::Get(CODEC_FLAG),
        (BMPImageWriteParam, "setTopDown", "(Z)V") => Self::Set(CODEC_FLAG),
        (JPEGImageWriteParam, "getOptimizeHuffmanTables", "()Z") => Self::Get(CODEC_FLAG),
        (JPEGImageWriteParam, "setOptimizeHuffmanTables", "(Z)V") => Self::Set(CODEC_FLAG),
        (JPEGImageReadParam | JPEGImageWriteParam, "areTablesSet", "()Z") => Self::HasTables(start(class)),
        (JPEGImageReadParam, "setDecodeTables", TABLES) => Self::Tables(start(class), true),
        (JPEGImageWriteParam, "setEncodeTables", TABLES) => Self::Tables(start(class), true),
        (JPEGImageReadParam, "unsetDecodeTables", "()V") => Self::Tables(start(class), false),
        (JPEGImageWriteParam, "unsetEncodeTables", "()V") => Self::Tables(start(class), false),
        (JPEGImageReadParam | JPEGImageWriteParam, "getQTables", "()[Ljavax/imageio/plugins/jpeg/JPEGQTable;") => Self::Table(start(class), QT),
        (JPEGImageReadParam | JPEGImageWriteParam, "getDCHuffmanTables", "()[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;") => Self::Table(start(class) + 1, HT),
        (JPEGImageReadParam | JPEGImageWriteParam, "getACHuffmanTables", "()[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;") => Self::Table(start(class) + 2, HT),
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Init(IIOParam | ImageWriteParam, false) => PROTECTED,
            Self::Abstract => PUBLIC | ABSTRACT,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        c: u32,
        l: &mut Linker<R>,
        b: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use self::Method::*;
        let mut locals = vec![];
        match self {
            Tiling(op) => tiling(op, c, l, b, &mut locals)?,
            Init(owner, locale) => {
                set(c, 1, W::I32Const(1), b);
                set(c, 2, W::I32Const(1), b);
                set(
                    c,
                    7,
                    W::StructNewDefault(l.builtin_instance(Builtin::Desktop(Point))),
                    b,
                );
                if matches!(owner, ImageReadParam | JPEGImageReadParam) {
                    set(c, 12, W::I32Const(i32::MAX), b);
                }
                if locale {
                    set(c, 10, W::LocalGet(1), b);
                }
                if matches!(
                    owner,
                    ImageWriteParam | BMPImageWriteParam | JPEGImageWriteParam | TiffWriteParam
                ) {
                    for i in [11, 12, 16] {
                        set(c, i, W::I32Const(3), b);
                    }
                    set(c, 14, float(1.), b);
                    if owner != ImageWriteParam {
                        let (codec, names) = match owner {
                            TiffWriteParam => (3, TIFF),
                            BMPImageWriteParam => (1, BMP),
                            _ => (2, &["JPEG"][..]),
                        };
                        set(c, CODEC, W::I32Const(codec), b);
                        set(c, 25, W::I32Const(1), b);
                        b.extend([W::LocalGet(0), cast(c)]);
                        strings(names, l, b)?;
                        b.push(put(c, 26));
                        if owner == TiffWriteParam {
                            set(c, 15, W::I32Const(1), b);
                        } else {
                            set(c, 13, literal(names[0], l), b);
                        }
                        if owner == JPEGImageWriteParam {
                            set(c, 24, W::I32Const(1), b);
                            set(c, 11, W::I32Const(0), b);
                            set(c, 14, float(0.75), b);
                        }
                    }
                }
            }
            Get(n) => field(c, n, 0, b),
            Set(n) => set(c, n, W::LocalGet(1), b),
            Abstract => b.push(W::Unreachable),
            DestinationType => {
                set(c, 6, W::LocalGet(1), b);
                set(c, 13, NULL, b);
            }
            HasController | HasTables(_) => {
                field(c, if let HasTables(n) = self { n } else { 8 }, 0, b);
                b.extend([W::RefIsNull, W::I32Eqz]);
            }
            Activate => {
                invoke_param(IIOParam, "hasController", "()Z", l, b)?;
                b.push(W::I32Eqz);
                check(STATE, "hasController() == false!", l, b);
                invoke_param(
                    IIOParam,
                    "getController",
                    "()Ljavax/imageio/IIOParamController;",
                    l,
                    b,
                )?;
                locals.push(PAYLOAD);
                b.extend([W::LocalTee(1), W::RefIsNull]);
                check(Builtin::NullPointerException, "Controller is null", l, b);
                b.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Desktop(IIOParamController),
                        "activate",
                        "(Ljavax/imageio/IIOParam;)Z",
                        l,
                    )?),
                ]);
            }
            Sample => {
                for (axis, m) in [
                    (1, "sourceXSubsampling <= 0!"),
                    (2, "sourceYSubsampling <= 0!"),
                ] {
                    b.extend([W::LocalGet(axis), W::I32Const(0), W::I32LeS]);
                    check(BAD, m, l, b);
                }
                for (axis, m) in [
                    (1, "subsamplingXOffset out of range!"),
                    (2, "subsamplingYOffset out of range!"),
                ] {
                    b.extend([W::LocalGet(axis + 2), W::LocalGet(axis), W::I32GeU]);
                    check(BAD, m, l, b);
                }
                field(c, 0, 0, b);
                b.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                let rect = l.builtin_instance(Builtin::Desktop(Rectangle));
                for n in 2..=3 {
                    field(c, 0, 0, b);
                    b.extend([cast(rect), get(rect, n), W::LocalGet(n + 1), W::I32LeS]);
                    check(STATE, "region contains no pixels!", l, b);
                }
                b.push(W::End);
                for n in 1..=4 {
                    set(c, n, W::LocalGet(n), b);
                }
            }
            Passes => {
                b.extend([W::LocalGet(1), W::I32Const(0), W::I32LtS]);
                check(BAD, "minPass < 0!", l, b);
                b.extend([W::LocalGet(2), W::I32Const(0), W::I32LeS]);
                check(BAD, "numPasses <= 0!", l, b);
                b.extend([
                    W::LocalGet(2),
                    W::I32Const(i32::MAX),
                    W::I32Ne,
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::I32Add,
                    W::I32Const(1),
                    W::I32Sub,
                    W::I32Const(0),
                    W::I32LtS,
                    W::I32And,
                ]);
                check(BAD, "minPass + numPasses - 1 > INTEGER.MAX_VALUE!", l, b);
                set(c, 11, W::LocalGet(1), b);
                set(c, 12, W::LocalGet(2), b);
            }
            MaxPass => {
                field(c, 12, 0, b);
                b.extend([
                    W::I32Const(i32::MAX),
                    W::I32Eq,
                    W::If(BlockType::Result(I)),
                    W::I32Const(i32::MAX),
                    W::Else,
                ]);
                field(c, 11, 0, b);
                field(c, 12, 0, b);
                b.extend([W::I32Add, W::I32Const(1), W::I32Sub, W::End]);
            }
            SourceRegion(setter) | Offset(setter) | RenderSize(setter) => {
                let region = matches!(self, SourceRegion(_));
                let render = matches!(self, RenderSize(_));
                let (kind, index) = if region {
                    (Rectangle, 0)
                } else if render {
                    (Dimension, 15)
                } else {
                    (Point, 7)
                };
                let t = l.builtin_instance(Builtin::Desktop(kind));
                if render && setter {
                    invoke_param(ImageReadParam, "canSetSourceRenderSize", "()Z", l, b)?;
                    b.push(W::I32Eqz);
                    check(UNSUPPORTED, "Can't set source render size!", l, b);
                }
                if setter {
                    b.extend([W::LocalGet(1), W::RefIsNull]);
                    if region || render {
                        b.extend([W::If(BlockType::Empty)]);
                        set(c, index, NULL, b);
                        b.extend([W::Return, W::End]);
                        if render {
                            for i in 0..2 {
                                field(t, i, 1, b);
                                b.extend([W::I32Const(0), W::I32LeS]);
                                check(BAD, "width or height <= 0!", l, b);
                            }
                        } else {
                            for (n, m) in [
                                (0, "sourceRegion.x < 0!"),
                                (1, "sourceRegion.y < 0!"),
                                (2, "sourceRegion.width <= 0!"),
                                (3, "sourceRegion.height <= 0!"),
                            ] {
                                field(t, n, 1, b);
                                b.extend([
                                    W::I32Const(0),
                                    if n < 2 { W::I32LtS } else { W::I32LeS },
                                ]);
                                check(BAD, m, l, b);
                            }
                            for (n, m) in [
                                (2, "sourceRegion.width <= subsamplingXOffset!"),
                                (3, "sourceRegion.height <= subsamplingYOffset!"),
                            ] {
                                field(t, n, 1, b);
                                field(c, n + 1, 0, b);
                                b.push(W::I32LeS);
                                check(STATE, m, l, b);
                            }
                        }
                    } else {
                        check(BAD, "destinationOffset == null!", l, b);
                    }
                    b.extend([W::LocalGet(0), cast(c)]);
                } else {
                    field(c, index, 0, b);
                    b.extend([
                        W::LocalTee(1),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        NULL,
                        W::Return,
                        W::End,
                    ]);
                    locals.push(PAYLOAD);
                }
                for n in 0..if region { 4 } else { 2 } {
                    field(t, n, 1, b);
                }
                b.push(W::StructNew(t));
                if setter {
                    b.push(put(c, index));
                }
            }
            Bands(n, true) => {
                let a = l.classes.load("[I")?;
                locals.extend([PAYLOAD, I, I]);
                validate_bands(a, l, b);
                b.extend([W::LocalGet(0), cast(c)]);
                copy_array(a, 1, 2, b);
                b.push(put(c, n));
            }
            Bands(_, false) | Table(_, _) => {
                let (n, kind) = match self {
                    Bands(n, _) => (n, "[I"),
                    Table(n, k) => (n, k),
                    _ => unreachable!(),
                };
                locals.extend([PAYLOAD, PAYLOAD]);
                field(c, n, 0, b);
                b.push(W::LocalSet(1));
                copy_array(l.classes.load(kind)?, 1, 2, b);
            }
            Tables(base, setter) => {
                if setter {
                    let q = l.classes.load(QT)?;
                    let h = l.classes.load(HT)?;
                    for (n, a) in [(1, q), (2, h), (3, h)] {
                        b.extend([W::LocalGet(n), W::RefIsNull]);
                        check(BAD, "Invalid JPEG table arrays", l, b);
                        b.extend([
                            W::LocalGet(n),
                            cast(a),
                            W::ArrayLen,
                            W::I32Const(4),
                            W::I32GtU,
                        ]);
                        check(BAD, "Invalid JPEG table arrays", l, b);
                    }
                    b.extend([
                        W::LocalGet(2),
                        cast(h),
                        W::ArrayLen,
                        W::LocalGet(3),
                        cast(h),
                        W::ArrayLen,
                        W::I32Ne,
                    ]);
                    check(BAD, "Invalid JPEG table arrays", l, b);
                    locals.push(PAYLOAD);
                    for (n, a) in [(1, q), (2, h), (3, h)] {
                        b.extend([W::LocalGet(0), cast(c)]);
                        copy_array(a, n, 4, b);
                        b.push(put(c, base + n - 1));
                    }
                } else {
                    for n in 0..3 {
                        set(c, base + n, NULL, b);
                    }
                }
            }
            _ => self.compression(c, l, b, &mut locals)?,
        }
        Ok(locals)
    }

    fn compression<R: Read + Seek>(
        self,
        c: u32,
        l: &mut Linker<R>,
        b: &mut Vec<W<'static>>,
        locals: &mut Vec<ValType>,
    ) -> Result<()> {
        use self::Method::*;
        match self {
            Compressed => {
                field(c, 25, 0, b);
                return Ok(());
            }
            Progressive => {
                field(c, 24, 0, b);
                return Ok(());
            }
            ProgressMode(setter) => {
                invoke_param(ImageWriteParam, "canWriteProgressive", "()Z", l, b)?;
                b.push(W::I32Eqz);
                check(UNSUPPORTED, "Progressive output not supported", l, b);
                if setter {
                    validate_mode(l, b);
                    b.extend([W::LocalGet(1), W::I32Const(2), W::I32Eq]);
                    check(
                        BAD,
                        "MODE_EXPLICIT not supported for progressive output",
                        l,
                        b,
                    );
                    set(c, 11, W::LocalGet(1), b);
                } else {
                    field(c, 11, 0, b);
                }
                return Ok(());
            }
            _ => {}
        }
        invoke_param(ImageWriteParam, "canWriteCompressed", "()Z", l, b)?;
        b.push(W::I32Eqz);
        let unsupported = match self {
            Types | CompressionType(true) | Unset | Lossless | Quality(true) => {
                "Compression not supported"
            }
            _ => "Compression not supported.",
        };
        check(UNSUPPORTED, unsupported, l, b);
        match self {
            Mode(setter) => {
                if setter {
                    is_gif(c, b);
                    is_jpeg(c, b);
                    b.extend([W::I32Or, W::LocalGet(1), W::I32Eqz, W::I32And]);
                    check(UNSUPPORTED, "MODE_DISABLED is not supported.", l, b);
                    validate_mode(l, b);
                    set(c, 12, W::LocalGet(1), b);
                    b.extend([
                        W::LocalGet(1),
                        W::I32Const(2),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    // ImageIO plug-ins may supply their own explicit-mode defaults.
                    // The override must already observe the new compressionMode.
                    invoke_param(ImageWriteParam, "unsetCompression", "()V", l, b)?;
                    b.push(W::End);
                } else {
                    field(c, 12, 0, b);
                }
                return Ok(());
            }
            Types => {
                locals.extend([PAYLOAD, PAYLOAD]);
                field(c, 26, 0, b);
                b.push(W::LocalSet(1));
                copy_array(l.classes.load("[Ljava/lang/String;")?, 1, 2, b);
                return Ok(());
            }
            _ => {}
        }
        invoke_param(ImageWriteParam, "getCompressionMode", "()I", l, b)?;
        b.extend([W::I32Const(2), W::I32Ne]);
        check(STATE, "Compression mode not MODE_EXPLICIT!", l, b);
        match self {
            CompressionType(true) => {
                locals.extend([PAYLOAD, I]);
                let a = l.classes.load("[Ljava/lang/String;")?;
                invoke_param(
                    ImageWriteParam,
                    "getCompressionTypes",
                    "()[Ljava/lang/String;",
                    l,
                    b,
                )?;
                b.extend([W::LocalTee(2), W::RefIsNull]);
                check(UNSUPPORTED, "No settable compression types", l, b);
                b.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    cast(a),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    cast(a),
                    W::LocalGet(3),
                    W::ArrayGet(a),
                    W::Call(l.string_equals()),
                    W::BrIf(2),
                    W::LocalGet(3),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(3),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
                fail(BAD, "Unknown compression type!", l, b);
                b.push(W::End);
                set(c, 13, W::LocalGet(1), b);
                return Ok(());
            }
            CompressionType(false) => {
                field(c, 13, 0, b);
                return Ok(());
            }
            Unset => {
                reset(c, l, b);
                return Ok(());
            }
            Lossless => {
                is_jpeg(c, b);
                b.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
            }
            _ => {}
        }
        if !matches!(self, Localized) {
            invoke_param(
                ImageWriteParam,
                "getCompressionTypes",
                "()[Ljava/lang/String;",
                l,
                b,
            )?;
            b.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        }
        invoke_param(
            ImageWriteParam,
            "getCompressionType",
            "()Ljava/lang/String;",
            l,
            b,
        )?;
        b.push(W::RefIsNull);
        check(STATE, "No compression type set!", l, b);
        if !matches!(self, Localized) {
            b.push(W::End);
        }
        match self {
            Localized => invoke_param(
                ImageWriteParam,
                "getCompressionType",
                "()Ljava/lang/String;",
                l,
                b,
            )?,
            Lossless => b.push(W::I32Const(1)),
            Quality(false) => field(c, 14, 0, b),
            Quality(true) | Rate => {
                b.extend([
                    W::LocalGet(1),
                    float(0.),
                    W::F32Lt,
                    W::LocalGet(1),
                    float(1.),
                    W::F32Gt,
                    W::I32Or,
                ]);
                let message = if l.classes.target_release() == 8 {
                    "Quality out-of-bounds!"
                } else {
                    "Quality out of bounds!"
                };
                check(BAD, message, l, b);
                if matches!(self, Rate) {
                    b.push(float(-1.));
                } else {
                    set(c, 14, W::LocalGet(1), b);
                }
            }
            Descriptions | Values => {
                is_jpeg(c, b);
                is_png(c, b);
                b.push(W::I32Or);
                b.push(W::If(BlockType::Result(PAYLOAD)));
                if matches!(self, Values) {
                    b.extend([
                        float(0.),
                        float(0.3),
                        float(0.75),
                        float(1.),
                        W::ArrayNewFixed {
                            array_type_index: l.classes.load("[F")?,
                            array_size: 4,
                        },
                    ]);
                } else {
                    is_png(c, b);
                    b.push(W::If(BlockType::Result(PAYLOAD)));
                    strings(
                        &["High compression", "Medium compression", "Low compression"],
                        l,
                        b,
                    )?;
                    b.push(W::Else);
                    strings(
                        &["Low quality", "Medium quality", "Visually lossless"],
                        l,
                        b,
                    )?;
                    b.push(W::End);
                }
                b.extend([W::Else, NULL, W::End]);
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

fn get(c: u32, n: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: c,
        field_index: n,
    }
}
fn put(c: u32, n: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: c,
        field_index: n,
    }
}
fn set(c: u32, n: u32, v: W<'static>, b: &mut Vec<W<'static>>) {
    b.extend([W::LocalGet(0), cast(c), v, put(c, n)]);
}
fn float(v: f32) -> W<'static> {
    W::F32Const(v.into())
}
fn fail<R: Read + Seek>(kind: Builtin, m: &str, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    exceptions::throw_new_with_message(l.exception(kind), literal(m, l), b);
}
fn check<R: Read + Seek>(kind: Builtin, m: &str, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.push(W::If(BlockType::Empty));
    fail(kind, m, l, b);
    b.push(W::End);
}
fn is_jpeg(c: u32, b: &mut Vec<W<'static>>) {
    field(c, CODEC, 0, b);
    b.extend([W::I32Const(2), W::I32Eq]);
}
fn is_png(c: u32, b: &mut Vec<W<'static>>) {
    field(c, CODEC, 0, b);
    b.extend([W::I32Const(4), W::I32Eq]);
}
fn gif_types(release: u16) -> &'static [&'static str] {
    if release == 8 {
        &["LZW", "lzw"]
    } else {
        &["LZW"]
    }
}
fn is_gif(c: u32, b: &mut Vec<W<'static>>) {
    field(c, CODEC, 0, b);
    b.extend([W::I32Const(GIF_CODEC), W::I32Eq]);
}
pub(super) fn init_web_codec<R: Read + Seek>(
    gif: bool,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::threads::store;
    let c = l.classes.load_builtin(Builtin::Desktop(ImageWriteParam));
    store(c, 1, CODEC, W::I32Const(if gif { GIF_CODEC } else { 4 }), b);
    store(c, 1, 24, W::I32Const(1), b);
    if gif || l.classes.target_release() != 8 {
        store(c, 1, 25, W::I32Const(1), b);
        b.extend([W::LocalGet(1), cast(c)]);
        strings(
            if gif {
                gif_types(l.classes.target_release())
            } else {
                &["Deflate"]
            },
            l,
            b,
        )?;
        b.push(put(c, 26));
        if !gif {
            store(c, 1, 12, W::I32Const(1), b);
            store(c, 1, 13, literal("Deflate", l), b);
            store(c, 1, 14, float(0.5), b);
        }
    }
    Ok(())
}
fn reset<R: Read + Seek>(c: u32, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    is_png(c, b);
    b.push(W::If(BlockType::Empty));
    set(c, 13, literal("Deflate", l), b);
    set(c, 14, float(0.5), b);
    b.push(W::Else);
    is_jpeg(c, b);
    b.push(W::If(BlockType::Empty));
    set(c, 14, float(0.75), b);
    b.push(W::Else);
    set(c, 13, NULL, b);
    set(c, 14, float(1.), b);
    b.extend([W::End, W::End]);
}
fn strings<R: Read + Seek>(
    names: &[&str],
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    for n in names {
        b.push(literal(n, l));
    }
    b.push(W::ArrayNewFixed {
        array_type_index: l.classes.load("[Ljava/lang/String;")?,
        array_size: names.len() as u32,
    });
    Ok(())
}
fn validate_mode<R: Read + Seek>(l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.extend([W::LocalGet(1), W::I32Const(3), W::I32GtU]);
    check(BAD, "Illegal value for mode!", l, b);
}
fn copy_array(a: u32, from: u32, tmp: u32, b: &mut Vec<W<'static>>) {
    b.extend([
        W::LocalGet(from),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NULL,
        W::Else,
        W::LocalGet(from),
        cast(a),
        W::ArrayLen,
        W::ArrayNewDefault(a),
        W::LocalTee(tmp),
        cast(a),
        W::I32Const(0),
        W::LocalGet(from),
        cast(a),
        W::I32Const(0),
        W::LocalGet(from),
        cast(a),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_dst: a,
            array_type_index_src: a,
        },
        W::LocalGet(tmp),
        W::End,
    ]);
}
fn validate_bands<R: Read + Seek>(a: u32, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    const OUTER: u32 = 3;
    const INNER: u32 = 4;
    b.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(OUTER),
        W::LocalGet(1),
        cast(a),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        cast(a),
        W::LocalGet(OUTER),
        W::ArrayGet(a),
        W::I32Const(0),
        W::I32LtS,
    ]);
    check(BAD, "Band value < 0!", l, b);
    b.extend([
        W::I32Const(0),
        W::LocalSet(INNER),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INNER),
        W::LocalGet(OUTER),
        W::I32GeU,
        W::BrIf(1),
    ]);
    for n in [OUTER, INNER] {
        b.extend([W::LocalGet(1), cast(a), W::LocalGet(n), W::ArrayGet(a)]);
    }
    b.push(W::I32Eq);
    check(BAD, "Duplicate band value!", l, b);
    for n in [INNER, OUTER] {
        b.extend([
            W::LocalGet(n),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(n),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    b.push(W::End);
}

// ImageIO plug-ins can override the capability checks and the state accessors.
fn invoke_param<R: Read + Seek>(
    class: Class,
    name: &'static str,
    descriptor: &'static str,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    b.extend([
        W::LocalGet(0),
        W::Call(virtual_call(Builtin::Desktop(class), name, descriptor, l)?),
    ]);
    Ok(())
}

fn tiling<R: Read + Seek>(
    op: usize,
    c: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
    locals: &mut Vec<ValType>,
) -> Result<()> {
    invoke_param(ImageWriteParam, "canWriteTiles", "()Z", l, b)?;
    b.push(W::I32Eqz);
    check(
        UNSUPPORTED,
        if op == 0 || op == 8 {
            "Tiling not supported"
        } else {
            "Tiling not supported!"
        },
        l,
        b,
    );
    if op == 0 {
        field(c, 16, 0, b);
        return Ok(());
    }
    if op == 8 {
        let a = l.classes.load("[Ljava/awt/Dimension;")?;
        let d = l.builtin_instance(Builtin::Desktop(Dimension));
        locals.extend([PAYLOAD, PAYLOAD, I, PAYLOAD]);
        field(c, 23, 0, b);
        b.extend([
            W::LocalTee(1),
            W::RefIsNull,
            W::If(BlockType::Empty),
            NULL,
            W::Return,
            W::End,
            W::LocalGet(1),
            cast(a),
            W::ArrayLen,
            W::ArrayNewDefault(a),
            W::LocalSet(2),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(3),
            W::LocalGet(1),
            cast(a),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(1),
            cast(a),
            W::LocalGet(3),
            W::ArrayGet(a),
            W::LocalSet(4),
            W::LocalGet(2),
            cast(a),
            W::LocalGet(3),
        ]);
        field(d, 0, 4, b);
        field(d, 1, 4, b);
        b.extend([
            W::StructNew(d),
            W::ArraySet(a),
            W::LocalGet(3),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(3),
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(2),
        ]);
        return Ok(());
    }
    if op == 1 {
        validate_mode(l, b);
        set(c, 16, W::LocalGet(1), b);
        b.extend([
            W::LocalGet(1),
            W::I32Const(2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        invoke_param(ImageWriteParam, "unsetTiling", "()V", l, b)?;
        b.push(W::End);
        return Ok(());
    }
    invoke_param(ImageWriteParam, "getTilingMode", "()I", l, b)?;
    b.extend([W::I32Const(2), W::I32Ne]);
    check(STATE, "Tiling mode not MODE_EXPLICIT!", l, b);
    match op {
        3 => {
            for n in [17, 18, 19, 20, 22] {
                set(c, n, W::I32Const(0), b);
            }
        }
        2 => {
            for n in [1, 2] {
                b.extend([W::LocalGet(n), W::I32Const(0), W::I32LeS]);
                check(BAD, "tile dimensions are non-positive!", l, b);
            }
            invoke_param(ImageWriteParam, "canOffsetTiles", "()Z", l, b)?;
            b.extend([
                W::I32Eqz,
                W::LocalGet(3),
                W::LocalGet(4),
                W::I32Or,
                W::I32Eqz,
                W::I32Eqz,
                W::I32And,
            ]);
            check(UNSUPPORTED, "Can't offset tiles!", l, b);
            let a = l.classes.load("[Ljava/awt/Dimension;")?;
            let d = l.builtin_instance(Builtin::Desktop(Dimension));
            locals.extend([PAYLOAD, I, PAYLOAD]);
            field(c, 23, 0, b);
            b.extend([
                W::LocalTee(5),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(6),
                W::LocalGet(5),
                cast(a),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
            ]);
            for cmp in [W::I32LtS, W::I32GtS] {
                b.extend([
                    W::LocalGet(6),
                    W::LocalGet(5),
                    cast(a),
                    W::ArrayLen,
                    W::I32GeU,
                ]);
                check(
                    Builtin::ArrayIndexOutOfBoundsException,
                    "Missing tile size",
                    l,
                    b,
                );
                b.extend([
                    W::LocalGet(5),
                    cast(a),
                    W::LocalGet(6),
                    W::ArrayGet(a),
                    W::LocalSet(7),
                ]);
                for n in [1, 2] {
                    b.push(W::LocalGet(n));
                    field(d, n - 1, 7, b);
                    b.push(cmp.clone());
                    check(BAD, "Illegal tile size!", l, b);
                }
                b.extend([W::LocalGet(6), W::I32Const(1), W::I32Add, W::LocalSet(6)]);
            }
            b.extend([W::Br(0), W::End, W::End, W::End]);
            set(c, 22, W::I32Const(1), b);
            for i in 1..=4 {
                set(c, 16 + i, W::LocalGet(i), b);
            }
        }
        _ => {
            field(c, 22, 0, b);
            b.push(W::I32Eqz);
            check(STATE, "Tiling parameters not set!", l, b);
            field(c, 13 + op as u32, 0, b);
        }
    }
    Ok(())
}
