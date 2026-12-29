//! Software-backed volatile surfaces for headless graphics configurations.
//! The configuration keeps only the color model and its device, never the
//! original pixel storage. Snapshots must own a separate array.
use super::*;
mod environment;
mod device;
use device::Op as Dev;
use environment::Op as Env;
use crate::wasm::bytecode::{
    concat,
    documents::{cast, nonnull, throw},
    link::NULL_REF,
};
use W::*;
const EMPTY: BlockType = BlockType::Empty;
const BI: Builtin = Builtin::Desktop(BufferedImage);
const VI: Builtin = Builtin::Desktop(VolatileImage);
const GC: Builtin = Builtin::Desktop(GraphicsConfiguration);
const CAPS: Builtin = Builtin::Desktop(ImageCapabilities);
const CM: Builtin = Builtin::Desktop(ColorModel);
const MODEL: &str = "()Ljava/awt/image/ColorModel;";
const CONFIG: &str = "()Ljava/awt/GraphicsConfiguration;";
const SNAP: &str = "()Ljava/awt/image/BufferedImage;";
const PRODUCER: &str = "()Ljava/awt/image/ImageProducer;";
const CREATE: &str = "()Ljava/awt/Graphics2D;";
const CAP: &str = "()Ljava/awt/ImageCapabilities;";
const DIM: &str = "(Ljava/awt/image/ImageObserver;)I";
const PROPERTY: &str = "(Ljava/lang/String;Ljava/awt/image/ImageObserver;)Ljava/lang/Object;";
const VALIDATE: &str = "(Ljava/awt/GraphicsConfiguration;)I";
const TX: &str = "()Ljava/awt/geom/AffineTransform;";
const DEVICE: &str = "()Ljava/awt/GraphicsDevice;";
const DEVICES: &str = "()[Ljava/awt/GraphicsConfiguration;";
const SELECT: &str = "(I)Ljava/awt/image/ColorModel;";
const COMPAT: &str = "(III)Ljava/awt/image/BufferedImage;";
const OFFSCREEN: &str = "(II)Ljava/awt/Image;";
const VOLATILE: &str = "(II)Ljava/awt/image/VolatileImage;";
const FROM_PRODUCER: &str = "(Ljava/awt/image/ImageProducer;)Ljava/awt/Image;";
const SURFACE: u32 = 1;
const STATE: u32 = 2;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Env(Env),
    Dev(Dev),
    TranslucencyEnum(bool),
    Init,
    Base,
    Flush(bool),
    Caps,
    Capabilities,
    Copy,
    Read(u32),
    Int(i32),
    Source,
    Graphics(bool),
    Snapshot,
    Validate,
    Lost,
    Property,
    Dimension(bool),
    Configuration,
    Device,
    DeviceName,
    Configurations,
    Identity,
    Bounds,
    Select,
    Compatible(bool),
    Allocate(bool, bool),
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (Image,"flush","()V")=>Self::Flush(false),
        (Image,"getCapabilities","(Ljava/awt/GraphicsConfiguration;)Ljava/awt/ImageCapabilities;")=>Self::Capabilities,
        (ImageCapabilities,"<init>","(Z)V")=>Self::Caps,
        (ImageCapabilities,"isAccelerated","()Z")=>Self::Read(0),
        (ImageCapabilities,"isTrueVolatile","()Z")=>Self::Int(0),
        (ImageCapabilities,"clone","()Ljava/lang/Object;")=>Self::Copy,
        (Graphics2D,"getDeviceConfiguration",CONFIG)=>Self::Abstract,
        (SunGraphics2D,"getDeviceConfiguration",CONFIG)=>Self::Configuration,
        (GraphicsConfiguration,"<init>","()V")=>Self::Base,
        (GraphicsConfiguration,"getDevice",DEVICE)=>Self::Abstract,
        (GraphicsConfiguration,"getColorModel",MODEL|SELECT)=>Self::Abstract,
        (GraphicsConfiguration,"getDefaultTransform"|"getNormalizingTransform",TX)=>Self::Abstract,
        (GraphicsConfiguration,"getBounds","()Ljava/awt/Rectangle;")=>Self::Abstract,
        (DisplayMode,"<init>","(IIII)V")=>Self::Dev(Dev::NewMode),
        (DisplayMode,"getWidth","()I")=>Self::Read(0),
        (DisplayMode,"getHeight","()I")=>Self::Read(1),
        (DisplayMode,"getBitDepth","()I")=>Self::Read(2),
        (DisplayMode,"getRefreshRate","()I")=>Self::Read(3),
        (DisplayMode,"equals","(Ljava/awt/DisplayMode;)Z"|"(Ljava/lang/Object;)Z")=>Self::Dev(Dev::Equal),
        (DisplayMode,"hashCode","()I")=>Self::Dev(Dev::Hash),
        (DisplayMode,"toString",STRING)=>Self::Dev(Dev::Text),
        (BufferCapabilities,"<init>","(Ljava/awt/ImageCapabilities;Ljava/awt/ImageCapabilities;Ljava/awt/BufferCapabilities$FlipContents;)V")=>Self::Dev(Dev::NewCaps),
        (BufferCapabilities,"getFrontBufferCapabilities",CAP)=>Self::Read(0),
        (BufferCapabilities,"getBackBufferCapabilities",CAP)=>Self::Read(1),
        (BufferCapabilities,"getFlipContents","()Ljava/awt/BufferCapabilities$FlipContents;")=>Self::Read(2),
        (BufferCapabilities,"isPageFlipping","()Z")=>Self::Dev(Dev::Flipping),
        (BufferCapabilities,"isFullScreenRequired"|"isMultiBufferAvailable","()Z")=>Self::Int(0),
        (BufferCapabilities,"clone","()Ljava/lang/Object;")=>Self::Copy,
        (BufferStrategy,"<init>","()V")=>Self::Base,
        (BufferStrategy,"getCapabilities","()Ljava/awt/BufferCapabilities;")=>Self::Abstract,
        (BufferStrategy,"getDrawGraphics","()Ljava/awt/Graphics;")=>Self::Abstract,
        (BufferStrategy,"contentsLost"|"contentsRestored","()Z")=>Self::Abstract,
        (BufferStrategy,"show","()V")=>Self::Abstract,
        (BufferStrategy,"dispose","()V")=>Self::Env(Env::Init),
        (GraphicsConfiguration,"getImageCapabilities",CAP)=>Self::Dev(Dev::DefaultCaps(false)),
        (GraphicsConfiguration,"getBufferCapabilities","()Ljava/awt/BufferCapabilities;")=>Self::Dev(Dev::DefaultCaps(true)),
        (GraphicsConfiguration,"isTranslucencyCapable","()Z")=>Self::Int(0),
        (GraphicsDevice,"isFullScreenSupported"|"isDisplayChangeSupported","()Z")=>Self::Int(0),
        (GraphicsDevice,"setFullScreenWindow","(Ljava/awt/Window;)V")=>Self::Dev(Dev::FullScreen),
        (GraphicsDevice,"getFullScreenWindow","()Ljava/awt/Window;")=>Self::Read(0),
        (GraphicsDevice,"getDisplayMode","()Ljava/awt/DisplayMode;")=>Self::Dev(Dev::Mode),
        (GraphicsDevice,"getDisplayModes","()[Ljava/awt/DisplayMode;")=>Self::Dev(Dev::Modes),
        (GraphicsDevice,"setDisplayMode","(Ljava/awt/DisplayMode;)V")=>Self::Dev(Dev::Change),
        (WindowTranslucency,"values","()[Ljava/awt/GraphicsDevice$WindowTranslucency;")=>Self::TranslucencyEnum(false),
        (WindowTranslucency,"valueOf","(Ljava/lang/String;)Ljava/awt/GraphicsDevice$WindowTranslucency;")=>Self::TranslucencyEnum(true),
        (GraphicsDevice,"isWindowTranslucencySupported","(Ljava/awt/GraphicsDevice$WindowTranslucency;)Z")=>Self::Dev(Dev::Translucency),
        (HeadlessEnvironment,"getScreenDevices","()[Ljava/awt/GraphicsDevice;")=>Self::Dev(Dev::Devices),
        (HeadlessEnvironment,"getDefaultScreenDevice",DEVICE)=>Self::Dev(Dev::Screen),
        (GraphicsEnvironment|HeadlessEnvironment,"getCenterPoint","()Ljava/awt/Point;")=>Self::Dev(Dev::Center),
        (GraphicsEnvironment|HeadlessEnvironment,"getMaximumWindowBounds","()Ljava/awt/Rectangle;")=>Self::Dev(Dev::Maximum),
        (ScreenConfig,"getBounds","()Ljava/awt/Rectangle;")=>Self::Dev(Dev::Viewport),
        (ScreenDevice,"getType","()I")=>Self::Int(0),
        (ScreenDevice,"getIDstring",STRING)=>Self::Dev(Dev::Name),
        (Component,"getColorModel",MODEL)=>Self::Dev(Dev::ComponentModel),
        (Component,"createImage",FROM_PRODUCER)=>Self::Dev(Dev::FromProducer),
        (Component,"createImage",OFFSCREEN)=>Self::Dev(Dev::Offscreen(false)),
        (Component,"createVolatileImage",VOLATILE)=>Self::Dev(Dev::Offscreen(true)),
        (Component,"createVolatileImage","(IILjava/awt/ImageCapabilities;)Ljava/awt/image/VolatileImage;")=>Self::Dev(Dev::WithCaps),
        (Component,"getGraphicsConfiguration",CONFIG)=>Self::Dev(Dev::ComponentConfig),
        (GraphicsConfiguration,"createCompatibleImage","(II)Ljava/awt/image/BufferedImage;")=>Self::Compatible(false),
        (GraphicsConfiguration,"createCompatibleImage",COMPAT)=>Self::Compatible(true),
        (GraphicsConfiguration,"createCompatibleVolatileImage","(II)Ljava/awt/image/VolatileImage;")=>Self::Allocate(false,false),
        (GraphicsConfiguration,"createCompatibleVolatileImage","(III)Ljava/awt/image/VolatileImage;")=>Self::Allocate(false,true),
        (GraphicsConfiguration,"createCompatibleVolatileImage","(IILjava/awt/ImageCapabilities;)Ljava/awt/image/VolatileImage;")=>Self::Allocate(true,false),
        (GraphicsConfiguration,"createCompatibleVolatileImage","(IILjava/awt/ImageCapabilities;I)Ljava/awt/image/VolatileImage;")=>Self::Allocate(true,true),
        (BufferConfig,"getDevice",DEVICE)=>Self::Device,
        (BufferConfig,"getColorModel",MODEL)=>Self::Read(0),
        (BufferConfig,"getColorModel",SELECT)=>Self::Select,
        (BufferConfig,"getDefaultTransform"|"getNormalizingTransform",TX)=>Self::Identity,
        (BufferConfig,"getBounds","()Ljava/awt/Rectangle;")=>Self::Bounds,
        (GraphicsConfigTemplate,"<init>","()V")=>Self::Env(Env::Init),
        (GraphicsConfigTemplate,"getBestConfiguration","([Ljava/awt/GraphicsConfiguration;)Ljava/awt/GraphicsConfiguration;")=>Self::Abstract,
        (GraphicsConfigTemplate,"isGraphicsConfigSupported","(Ljava/awt/GraphicsConfiguration;)Z")=>Self::Abstract,
        (GraphicsDevice,"getBestConfiguration","(Ljava/awt/GraphicsConfigTemplate;)Ljava/awt/GraphicsConfiguration;")=>Self::Env(Env::Best),
        (GraphicsDevice,"getAvailableAcceleratedMemory","()I")=>Self::Int(-1),
        (GraphicsEnvironment,"createGraphics","(Ljava/awt/image/BufferedImage;)Ljava/awt/Graphics2D;")=>Self::Abstract,
        (HeadlessEnvironment,"createGraphics","(Ljava/awt/image/BufferedImage;)Ljava/awt/Graphics2D;")=>Self::Env(Env::Graphics),
        (GraphicsEnvironment,"getAllFonts","()[Ljava/awt/Font;")=>Self::Abstract,
        (GraphicsEnvironment,"getAvailableFontFamilyNames","()[Ljava/lang/String;"|"(Ljava/util/Locale;)[Ljava/lang/String;")=>Self::Abstract,
        (HeadlessEnvironment,"getAllFonts","()[Ljava/awt/Font;")=>Self::Env(Env::Fonts(false,false)),
        (HeadlessEnvironment,"getAvailableFontFamilyNames","()[Ljava/lang/String;"|"(Ljava/util/Locale;)[Ljava/lang/String;")=>Self::Env(Env::Fonts(true,descriptor.starts_with("(L"))),
        (GraphicsEnvironment,"registerFont","(Ljava/awt/Font;)Z")=>Self::Env(Env::Register),
        (GraphicsEnvironment,"preferLocaleFonts"|"preferProportionalFonts","()V")=>Self::Env(Env::Init),
        (GraphicsDevice,"getType","()I")=>Self::Abstract,
        (GraphicsDevice,"getIDstring",STRING)=>Self::Abstract,
        (GraphicsDevice,"getConfigurations",DEVICES)=>Self::Abstract,
        (GraphicsDevice,"getDefaultConfiguration",CONFIG)=>Self::Abstract,
        (BufferDevice,"getType","()I")=>Self::Int(2),
        (BufferDevice,"getIDstring",STRING)=>Self::DeviceName,
        (BufferDevice,"getConfigurations",DEVICES)=>Self::Configurations,
        (BufferDevice,"getDefaultConfiguration",CONFIG)=>Self::Read(2),
        (VolatileImage,"<init>","()V")=>Self::Init,
        (VolatileImage,"getTransparency","()I")=>Self::Read(0),
        (VolatileImage,"getGraphics","()Ljava/awt/Graphics;")=>Self::Graphics(false),
        (VolatileImage,"getSource",PRODUCER)=>Self::Source,
        (VolatileImage,"getSnapshot",SNAP)=>Self::Abstract,
        (VolatileImage,"getWidth"|"getHeight","()I")=>Self::Abstract,
        (VolatileImage,"createGraphics",CREATE)=>Self::Abstract,
        (VolatileImage,"validate",VALIDATE)=>Self::Abstract,
        (VolatileImage,"contentsLost","()Z")=>Self::Abstract,
        (VolatileImage,"getCapabilities",CAP)=>Self::Abstract,
        (SunVolatileImage,"getCapabilities",CAP)=>Self::Capabilities,
        (SunVolatileImage,"getWidth"|"getHeight","()I"|DIM)=>Self::Dimension(name=="getWidth"),
        (SunVolatileImage,"getProperty",PROPERTY)=>Self::Property,
        (SunVolatileImage,"getSnapshot",SNAP)=>Self::Snapshot,
        (SunVolatileImage,"createGraphics",CREATE)=>Self::Graphics(true),
        (SunVolatileImage,"validate",VALIDATE)=>Self::Validate,
        (SunVolatileImage,"contentsLost","()Z")=>Self::Lost,
        (SunVolatileImage,"flush","()V")=>Self::Flush(true),
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Init | Self::Base => PROTECTED,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::TranslucencyEnum(_) => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<T: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<T>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let get = |slot, c: &mut Vec<W<'static>>| rectangle::get(class, 0, slot, c);
        match self {
            Self::Abstract => c.push(Unreachable),
            Self::TranslucencyEnum(by_name) => {
                use crate::wasm::bytecode::enums;
                let ty = Builtin::Desktop(WindowTranslucency);
                if by_name { enums::value_of(ty, l, c); } else { enums::values(ty, l, c)?; }
            }
            Self::Dev(op) => return device::emit(op,class,l,c),
            Self::Env(op) => return environment::emit(op,class,l,c),
            Self::Init => c.extend([LocalGet(0), cast(class), I32Const(3), set(class, 0)]),
            Self::Base | Self::Flush(false) => {}
            Self::Flush(true) => {
                c.extend([LocalGet(0), cast(class), I32Const(2), set(class, STATE)])
            }
            Self::Read(slot) => get(slot, c),
            Self::Int(n) => c.push(I32Const(n)),
            Self::Copy => c.extend([LocalGet(0), Call(l.object_clone())]),
            Self::Caps => c.extend([LocalGet(0), cast(class), LocalGet(1), set(class, 0)]),
            Self::Capabilities => c.push(StructNewDefault(l.builtin_instance(CAPS))),
            Self::Identity => affine::identity(l, c),
            Self::Bounds => c.extend([
                I32Const(0),
                I32Const(0),
                I32Const(i32::MAX),
                I32Const(i32::MAX),
                StructNew(l.builtin_instance(Builtin::Desktop(Rectangle))),
            ]),
            Self::Configuration => return device::configuration(class, l, c),
            Self::Device => {
                get(1, c);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    cast(class),
                    RefNull(NULL_REF), RefNull(NULL_REF), LocalGet(0),
                    StructNew(l.builtin_instance(Builtin::Desktop(BufferDevice))),
                    set(class, 1),
                    End,
                ]);
                get(1, c);
            }
            Self::DeviceName => c.push(Call(concat::word("BufferedImage", l))),
            Self::Configurations => {
                get(2, c);
                c.push(ArrayNewFixed {
                    array_type_index: l.classes.load("[Ljava/awt/GraphicsConfiguration;")?,
                    array_size: 1,
                });
            }
            Self::Select => {
                get(0, c);
                c.extend([
                    Call(virtual_call(CM, "getTransparency", "()I", l)?),
                    LocalGet(1),
                    I32Eq,
                    If(EMPTY),
                ]);
                get(0, c);
                c.extend([
                    Return,
                    End,
                    LocalGet(1),
                    I32Const(1),
                    I32Eq,
                    If(EMPTY),
                    I32Const(1),
                ]);
                image::color_model::base::defaults(c);
                c.extend([
                    I32Const(0),
                    RefNull(NULL_REF),
                    StructNew(l.builtin_instance(Builtin::Desktop(DirectColorModel))),
                    Return,
                    End,
                    LocalGet(1),
                    I32Const(2),
                    I32Eq,
                    If(EMPTY),
                    I32Const(image::BITMASK),
                ]);
                image::color_model::base::defaults(c);
                c.extend([
                    I32Const(0),
                    RefNull(NULL_REF),
                    StructNew(l.builtin_instance(Builtin::Desktop(DirectColorModel))),
                    Return,
                    End,
                    LocalGet(1),
                    I32Const(3),
                    I32Eq,
                    If(EMPTY),
                    Call(static_call(class, CM, "getRGBdefault", MODEL, l)?),
                    Return,
                    End,
                    RefNull(NULL_REF),
                ]);
            }
            Self::Compatible(explicit) => {
                let model = if explicit { 4 } else { 3 };
                c.push(LocalGet(0));
                if explicit {
                    c.push(LocalGet(3));
                }
                c.extend([
                    Call(virtual_call(
                        GC,
                        "getColorModel",
                        if explicit { SELECT } else { MODEL },
                        l,
                    )?),
                    LocalTee(model),
                    RefIsNull,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, c);
                c.extend([
                    End,
                    LocalGet(model),
                    LocalGet(1),
                    LocalGet(2),
                    Call(virtual_call(
                        CM,
                        "createCompatibleWritableRaster",
                        "(II)Ljava/awt/image/WritableRaster;",
                        l,
                    )?),
                    LocalSet(model + 1),
                ]);
                let raster = l.classes.load_builtin(Builtin::Desktop(Raster));
                c.push(F32Const(0.5.into()));
                for slot in 0..6 {
                    rectangle::get(raster, model + 1, slot, c);
                }
                c.extend([
                    LocalGet(model + 1),
                    LocalGet(model),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF),
                    I32Const(0),
                    StructNew(l.builtin_instance(BI)),
                ]);
                return Ok(vec![PAYLOAD, PAYLOAD]);
            }
            Self::Allocate(caps, explicit) => {
                let mode = if explicit {
                    LocalGet(if caps { 4 } else { 3 })
                } else {
                    I32Const(1)
                };
                for arg in [1, 2] {
                    c.extend([LocalGet(arg), I32Const(0), I32LeS, If(EMPTY)]);
                    throw(Builtin::IllegalArgumentException, l, c);
                    c.push(End);
                }
                c.extend([
                    F32Const(0.5.into()),
                    mode.clone(),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    mode,
                    Call(virtual_call(GC, "createCompatibleImage", COMPAT, l)?),
                    I32Const(1),
                    StructNew(l.builtin_instance(Builtin::Desktop(SunVolatileImage))),
                ]);
                if caps {
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(3),
                        Call(virtual_call(CAPS, "isAccelerated", "()Z", l)?),
                        If(EMPTY),
                    ]);
                    let msg = Call(concat::word(
                        "Supplied image capabilities could not be met by this graphics configuration.",
                        l,
                    ));
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::Desktop(AwtException)),
                        msg,
                        c,
                    );
                    c.extend([End, End]);
                }
                let result = 3 + u32::from(caps) + u32::from(explicit);
                c.push(LocalSet(result));
                clear(result, l, c)?;
                c.push(LocalGet(result));
                return Ok(vec![PAYLOAD]);
            }
            Self::Source => c.extend([
                LocalGet(0),
                Call(virtual_call(VI, "getSnapshot", SNAP, l)?),
                Call(virtual_call(BI, "getSource", PRODUCER, l)?),
            ]),
            Self::Graphics(false) => c.extend([
                LocalGet(0),
                Call(virtual_call(VI, "createGraphics", CREATE, l)?),
            ]),
            Self::Graphics(true) => {
                get(SURFACE, c);
                c.extend([
                    Call(virtual_call(BI, "createGraphics", CREATE, l)?),
                    LocalSet(1),
                ]);
                for (name, color) in [("setColor", "black"), ("setBackground", "white")] {
                    c.extend([
                        LocalGet(1),
                        GlobalGet(l.object_constant(color::CLASS, color).index),
                        Call(virtual_call(
                            Builtin::Desktop(if name == "setColor" {
                                Graphics
                            } else {
                                Graphics2D
                            }),
                            name,
                            "(Ljava/awt/Color;)V",
                            l,
                        )?),
                    ]);
                }
                c.push(LocalGet(1));
                return Ok(vec![PAYLOAD]);
            }
            Self::Property => {
                nonnull(1, l, c);
                let owner = Builtin::Desktop(Image);
                let ty = l.classes.load_builtin(owner);
                c.extend([
                    Call(l.initialize(ty)),
                    GlobalGet(l.object_constant(owner, "UndefinedProperty").index),
                ]);
            }
            Self::Dimension(width) => {
                get(SURFACE, c);
                c.push(Call(virtual_call(
                    BI,
                    if width { "getWidth" } else { "getHeight" },
                    "()I",
                    l,
                )?));
            }
            Self::Lost => {
                get(STATE, c);
                c.extend([I32Const(2), I32Eq]);
            }
            Self::Validate => {
                get(STATE, c);
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    cast(class),
                    I32Const(0),
                    set(class, STATE),
                ]);
                clear(0, l, c)?;
                c.push(I32Const(1));
            }
            Self::Snapshot => {
                let image = l.builtin_instance(BI);
                let array = l.classes.load("[I")?;
                get(SURFACE, c);
                c.push(LocalSet(1));
                rectangle::get(image, 1, 3, c);
                c.extend([
                    LocalTee(2),
                    cast(array),
                    ArrayLen,
                    ArrayNewDefault(array),
                    LocalTee(3),
                    cast(array),
                    I32Const(0),
                    LocalGet(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(2),
                    cast(array),
                    ArrayLen,
                    ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    },
                ]);
                c.push(F32Const(0.5.into()));
                for slot in 0..3 {
                    rectangle::get(image, 1, slot, c);
                }
                c.push(LocalGet(3));
                rectangle::get(image, 1, 0, c);
                c.extend([I32Const(0), RefNull(NULL_REF)]);
                rectangle::get(image, 1, 7, c);
                c.extend([RefNull(NULL_REF), RefNull(NULL_REF), I32Const(0), StructNew(image)]);
                return Ok(vec![PAYLOAD; 3]);
            }
        }
        Ok(vec![])
    }
}
fn set(struct_type_index: u32, field_index: u32) -> W<'static> {
    StructSet {
        struct_type_index,
        field_index,
    }
}

// Restoring a software surface clears it with the volatile graphics
// background, including on the first successful validate().
fn clear<T: Read + Seek>(obj: u32, l: &mut Linker<T>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        LocalGet(obj),
        Call(virtual_call(VI, "createGraphics", CREATE, l)?),
        I32Const(0),
        I32Const(0),
    ]);
    for method in ["getWidth", "getHeight"] {
        c.extend([LocalGet(obj), Call(virtual_call(VI, method, "()I", l)?)]);
    }
    c.push(Call(virtual_call(
        Builtin::Desktop(Graphics),
        "clearRect",
        "(IIII)V",
        l,
    )?));
    Ok(())
}
