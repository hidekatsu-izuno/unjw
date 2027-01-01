//! AWT graphics environment for deployments without a display backend.

pub(super) mod attributes;
mod affine;
pub(super) use affine::CACHE as AFFINE_TYPE_CACHE;
mod image_op;
mod volatile;
mod path2d;
pub(super) mod arc;
pub(super) mod widgets;
pub(super) mod color;
pub(super) mod color_space;
mod data_buffer;
pub(super) mod font;
mod graphics;
mod layout;
mod image;
pub(super) mod priority;
mod image_io;
pub(super) use image_io::lookup::{can_encode, sniff};
pub(super) mod job;
pub(super) mod image_params;
pub(super) mod jpeg;
pub(super) mod curve;
mod curve_roots;
pub(super) mod line;
pub(super) mod point;
pub(super) mod metrics;
mod toolkit;
mod stroke;
mod paint;
mod gradient;
pub(super) mod numeric;
pub(super) mod alpha;
pub(super) mod rectangle;
mod polygon;
mod tracker;
mod tiff;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, PROTECTED, PUBLIC, STATIC};

use super::{
    documents::virtual_call,
    exceptions::{self, Builtin, DETAIL_FIELD, PAYLOAD},
    instant::static_call,
    link::Linker,
};

use Class::*;

const ENVIRONMENT: Builtin = Builtin::Desktop(Class::GraphicsEnvironment);
const HEADLESS: Builtin = Builtin::Desktop(Class::HeadlessException);
const AWT_ERROR: Builtin = Builtin::Desktop(Class::AwtError);
const STRING: &str = "()Ljava/lang/String;";
const PAINT_CONTEXT: &str = "(Ljava/awt/image/ColorModel;Ljava/awt/Rectangle;Ljava/awt/geom/Rectangle2D;Ljava/awt/geom/AffineTransform;Ljava/awt/RenderingHints;)Ljava/awt/PaintContext;";
const NO_MESSAGE: i32 = 1;
const DEFAULT_HEADLESS: i32 = 2;

fn enum_constant<R: Read + Seek>(
    kind: Class,
    name: &'static str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let value = l.object_constant(Builtin::Desktop(kind), name);
    c.extend([W::Call(l.initialize(value.owner)), W::GlobalGet(value.index)]);
}
const RASTER_FIELDS: &[ValType] = &[
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD, // shared DataBuffer, initialized on first access
    ValType::I32, // numBands
    ValType::I32, // numDataElements
];
const IMAGE_FIELDS: &[ValType] = &[
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD, // cached OffScreenImageSource
    PAYLOAD, // copied image properties
    ValType::I32, // initial color format for caller-supplied rasters
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    AttributeValue,
    PageAttributes,
    PageColorType,
    PageMediaType,
    PageOrientationRequestedType,
    PageOriginType,
    PagePrintQualityType,
    Font,
    JobAttributes,
    JobDefaultSelectionType,
    JobDestinationType,
    JobDialogType,
    JobMultipleDocumentHandlingType,
    JobSidesType,
    FontFormatException,
    FontMetrics,
    BrowserFontMetrics,
    FontDesignMetrics,
    FontRenderContext,
    GlyphVector,
    MultipleMaster,
    OpenType,
    TextHitInfo,
    TransformAttribute,
    GraphicAttribute,
    ImageGraphicAttribute,
    ShapeGraphicAttribute,
    GlyphMetrics,
    GlyphJustificationInfo,
    LayoutPath,
    SegmentPath,
    LineMetrics,
    FontLineMetrics,
    TextLayout,
    TextMeasurer,
    LineBreakMeasurer,
    CaretPolicy,
    GlyphRun,
    JPEGQTable,
    JPEGHuffmanTable,
    RenderingHints,
    HintKey,
    SunHintKey,
    SunHintValue,
    IllegalPathStateException,
    NoninvertibleTransformException,
    AffineTransform,
    GraphicsEnvironment,
    Toolkit,
    HeadlessToolkit,
    HeadlessEnvironment,
    Component,
    Frame,
    Button,
    TextComponent,
    TextField,
    Checkbox,
    Label,
    LayoutManager,
    FlowLayout,
    GridLayout,
    BorderLayout,
    LayoutManager2,
    GridBagConstraints,
    GridBagLayout,
    CardLayout,
    OldEvent,
    AWTEvent,
    AWTEventListener,
    AWTEventListenerProxy,
    ActionEvent,
    ActionListener,
    ClipboardNotification,
    AccessibleClick,
    AWTEventMulticaster,
    HierarchyEvent,
    HierarchyListener,
    HierarchyBoundsListener,
    HierarchyBoundsAdapter,
    ActionLink,
    MenuComponent,
    MenuContainer,
    MenuBar,
    Menu,
    MenuItem,
    CheckboxMenuItem,
    MenuShortcut,
    PopupMenu,
    ItemSelectable,
    ItemListener,
    ItemEvent,
    MouseWheelEvent,
    MouseInfo,
    PointerInfo,
    MouseEvent,
    InputEvent,
    MouseWheelListener,
    Canvas,
    EventQueue,
    Scrollbar,
    AwtList,
    Choice,
    CheckboxGroup,
    TextEvent,
    TextListener,
    TextArea,
    AdjustmentListener,
    AdjustmentEvent,
    ComponentOrientation,
    ScrollPaneAdjustable,
    Adjustable,
    ScrollPane,
    WindowType,
    ModalityType,
    ModalExclusionType,
    Window,
    Dialog,
    WindowListener,
    WindowFocusListener,
    WindowStateListener,
    WindowAdapter,
    WindowEvent,
    ComponentEvent,
    ComponentAdapter,
    AWTKeyStroke,
    FocusTraversalPolicy,
    ContainerOrderFocusTraversalPolicy,
    DefaultFocusTraversalPolicy,
    KeyEventDispatcher,
    KeyEventPostProcessor,
    KeyboardFocusManager,
    DefaultKeyboardFocusManager,
    FocusEvent,
    FocusCause,
    MouseListener,
    MouseMotionListener,
    MouseAdapter,
    MouseMotionAdapter,
    KeyEvent,
    KeyListener,
    KeyAdapter,
    InputMethodListener,
    InputMethodEvent,
    InputMethodRequests,
    InputContext,
    InputSubset,
    InputMethodHighlight,
    EditorRequests,
    Clipboard,
    ClipboardOwner,
    DataFlavor,
    FlavorEvent,
    FlavorListener,
    FlavorMap,
    FlavorTable,
    StringSelection,
    SystemFlavorMap,
    Transferable,
    UnsupportedFlavorException,
    AwtCursor,
    DnDConstants,
    DragSource,
    DragGestureEvent,
    DragGestureListener,
    DragGestureRecognizer,
    MouseDragGestureRecognizer,
    BrowserGestureRecognizer,
    DragSourceContext,
    DragSourceEvent,
    DragSourceDragEvent,
    DragSourceDropEvent,
    DragSourceListener,
    DragSourceMotionListener,
    DragSourceAdapter,
    DropTarget,
    DropTargetContext,
    DropTargetEvent,
    DropTargetDragEvent,
    DropTargetDropEvent,
    DropTargetListener,
    DropTargetAdapter,
    InvalidDnDOperationException,
    FocusListener,
    FocusAdapter,
    ContainerAdapter,
    ContainerListener,
    ContainerEvent,
    ComponentListener,
    Container,
    LightweightDispatcher,
    VolatileImage,
    SunVolatileImage,
    DisplayMode,
    BufferCapabilities,
    FlipContents,
    BufferStrategy,
    SoftwareStrategy,
    WindowTranslucency,
    ScreenDevice,
    ScreenConfig,
    ImageCapabilities,
    BufferConfig,
    BufferDevice,
    AwtException,
    GraphicsConfiguration,
    GraphicsDevice,
    GraphicsConfigTemplate,
    Graphics,
    Graphics2D,
    SunGraphics2D,
    IllegalComponentStateException,
    HeadlessException,
    AwtError,
    Point,
    Point2D,
    Point2DFloat,
    Point2DDouble,
    Rectangle,
    Polygon,
    PolygonIterator,
    MediaTracker,
    MediaEntry,
    TiffTag,
    TiffTagSet,
    TiffField,
    BaselineTiffTagSet,
    ExifGpsTagSet,
    ExifInteroperabilityTagSet,
    ExifParentTiffTagSet,
    ExifTiffTagSet,
    FaxTiffTagSet,
    GeoTiffTagSet,
    TiffReadParam,
    TiffDirectory,
    TiffMetadata,
    TiffStreamMetadata,
    TiffRenderedImage,
    DeviceClip,
    PathIterator,
    FlatteningPathIterator,
    CurveBranch,
    PathCursor,
    ClipShape,
    Area,
    Path2D,
    PathFloat,
    PathDouble,
    GeneralPath,
    Arc2D,
    ArcFloat,
    ArcDouble,
    RoundRectangle2D,
    RoundFloat,
    RoundDouble,
    ArcIterator,
    RoundIterator,
    Ellipse2D,
    EllipseFloat,
    EllipseDouble,
    EllipseIterator,
    QuadCurve2D,
    QuadFloat,
    QuadDouble,
    QuadIterator,
    CubicCurve2D,
    CubicFloat,
    CubicDouble,
    CubicIterator,
    Line2D,
    LineFloat,
    LineDouble,
    LineIterator,
    RectangleFloat,
    RectangleDouble,
    Rectangle2D,
    RectangularShape,
    Shape,
    Stroke,
    BasicStroke,
    AlphaComposite,
    XorComposite,
    AlphaContext,
    Image,
    ImageIo,
    PngMetadata,
    CodecReader,
    ReaderIterator,
    TranscoderIterator,
    CodecWriter,
    WriterIterator,
    TiffWriteParam,
    IIOParam,
    IIOParamController,
    ImageReadParam,
    ImageWriteParam,
    BMPImageWriteParam,
    JPEGImageReadParam,
    JPEGImageWriteParam,
    ImageTypeSpecifier,
    Dimension,
    Dimension2D,
    Insets,
    ImageIoException,
    ImageObserver,
    TileObserver,
    RenderedImage,
    WritableRenderedImage,
    Transparency,
    BufferedImage,
    ColorModel,
    Color,
    SystemColor,
    Paint,
    Composite,
    CompositeContext,
    PaintContext,
    ColorPaintContext,
    GradientPaint,
    MultipleGradientPaint,
    NumericShaper,
    NumericRange,
    BaselineResizeBehavior,
    GradientCycle,
    GradientSpace,
    LinearGradientPaint,
    RadialGradientPaint,
    MultiContext,
    TexturePaint,
    GradientContext,
    TextureContext,
    PrintJob,
    PrintGraphics,
    ColorSpace,
    IccColorSpace,
    CmmException,
    ProfileDataException,
    IccProfile,
    IccProfileRgb,
    IccProfileGray,
    LookupTable,
    ByteLookupTable,
    ShortLookupTable,
    MultiResolutionImage,
    AbstractMultiResolutionImage,
    BaseMultiResolutionImage,
    RasterOp,
    BufferedImageOp,
    ConvolveOp,
    AffineTransformOp,
    ColorConvertOp,
    RescaleOp,
    LookupOp,
    BandCombineOp,
    ImagingOpException,
    Kernel,
    DataBuffer,
    DataBufferByte,
    DataBufferUShort,
    DataBufferShort,
    DataBufferInt,
    DataBufferFloat,
    DataBufferDouble,
    SimpleCmykColorSpace,
    PackedColorModel,
    DirectColorModel,
    ComponentColorModel,
    IndexColorModel,
    SampleModel,
    ComponentSampleModel,
    BandedSampleModel,
    PixelInterleavedSampleModel,
    SinglePixelPackedSampleModel,
    MultiPixelPackedSampleModel,
    Raster,
    RasterFormatException,
    WritableRaster,
    SunWritableRaster,
    IntegerComponentRaster,
    IntegerInterleavedRaster,
    ByteComponentRaster,
    ByteInterleavedRaster,
    BytePackedRaster,
    ShortComponentRaster,
    ShortInterleavedRaster,
    ImageColors,
    WbmpMetadata,
    GifStreamMetadata,
    GifImageMetadata,
}

impl Class {
    pub const ALL: &'static [Self] = &[
        Self::AttributeValue,
        Self::PageAttributes,
        Self::PageColorType,
        Self::PageMediaType,
        Self::PageOrientationRequestedType,
        Self::PageOriginType,
        Self::PagePrintQualityType,
        Self::Font,
        Self::JobAttributes,
        Self::JobDefaultSelectionType,
        Self::JobDestinationType,
        Self::JobDialogType,
        Self::JobMultipleDocumentHandlingType,
        Self::JobSidesType,
        Self::FontFormatException,
        Self::FontMetrics,
        Self::BrowserFontMetrics,
        Self::FontDesignMetrics,
        Self::FontRenderContext,
        Self::GlyphVector,
        Self::MultipleMaster,
        Self::OpenType,
        Self::TextHitInfo,
        Self::TransformAttribute,
        Self::GraphicAttribute,
        Self::ImageGraphicAttribute,
        Self::ShapeGraphicAttribute,
        Self::GlyphMetrics,
        Self::GlyphJustificationInfo,
        Self::LayoutPath,
        Self::SegmentPath,
        Self::LineMetrics,
        Self::FontLineMetrics,
        Self::TextLayout,
        Self::TextMeasurer,
        Self::LineBreakMeasurer,
        Self::CaretPolicy,
        Self::GlyphRun,
        Self::JPEGQTable,
        Self::JPEGHuffmanTable,
        Self::RenderingHints,
        Self::HintKey,
        Self::SunHintKey,
        Self::SunHintValue,
        Self::IllegalPathStateException,
        Self::NoninvertibleTransformException,
        Self::AffineTransform,
        Self::GraphicsEnvironment,
        Self::Toolkit,
        Self::HeadlessToolkit,
        Self::HeadlessEnvironment,
        Self::Component,
        Self::Frame,
        Self::Button,
        Self::TextComponent,
        Self::TextField,
        Self::Checkbox,
        Self::Label,
        Self::LayoutManager,
        Self::FlowLayout,
        Self::GridLayout,
        Self::BorderLayout,
        Self::LayoutManager2,
        Self::GridBagConstraints,
        Self::GridBagLayout,
        Self::CardLayout,
        Self::OldEvent,
        Self::AWTEvent,
        Self::AWTEventListener,
        Self::AWTEventListenerProxy,
        Self::ActionEvent,
        Self::ActionListener,
        Self::ClipboardNotification,
        Self::AccessibleClick,
        Self::AWTEventMulticaster,
        Self::HierarchyEvent,
        Self::HierarchyListener,
        Self::HierarchyBoundsListener,
        Self::HierarchyBoundsAdapter,
        Self::ActionLink,
        Self::MenuComponent,
        Self::MenuContainer,
        Self::MenuBar,
        Self::Menu,
        Self::MenuItem,
        Self::CheckboxMenuItem,
        Self::MenuShortcut,
        Self::PopupMenu,
        Self::ItemSelectable,
        Self::ItemListener,
        Self::ItemEvent,
        Self::MouseWheelEvent,
        Self::MouseInfo,
        Self::PointerInfo,
        Self::MouseEvent,
        Self::InputEvent,
        Self::MouseWheelListener,
        Self::Canvas,
        Self::EventQueue,
        Self::Scrollbar,
        Self::AwtList,
        Self::Choice,
        Self::CheckboxGroup,
        Self::TextEvent,
        Self::TextListener,
        Self::TextArea,
        Self::AdjustmentListener,
        Self::AdjustmentEvent,
        Self::ComponentOrientation,
        Self::ScrollPaneAdjustable,
        Self::Adjustable,
        Self::ScrollPane,
        Self::WindowType,
        Self::ModalityType,
        Self::ModalExclusionType,
        Self::Window,
        Self::Dialog,
        Self::WindowListener,
        Self::WindowFocusListener,
        Self::WindowStateListener,
        Self::WindowAdapter,
        Self::WindowEvent,
        Self::ComponentEvent,
        Self::ComponentAdapter,
        Self::AWTKeyStroke,
        Self::FocusTraversalPolicy,
        Self::ContainerOrderFocusTraversalPolicy,
        Self::DefaultFocusTraversalPolicy,
        Self::KeyEventDispatcher,
        Self::KeyEventPostProcessor,
        Self::KeyboardFocusManager,
        Self::DefaultKeyboardFocusManager,
        Self::FocusEvent,
        Self::FocusCause,
        Self::MouseListener,
        Self::MouseMotionListener,
        Self::MouseAdapter,
        Self::MouseMotionAdapter,
        Self::KeyEvent,
        Self::KeyListener,
        Self::KeyAdapter,
        Self::InputMethodListener,
        Self::InputMethodEvent,
        Self::InputMethodRequests,
        Self::InputContext,
        Self::InputSubset,
        Self::InputMethodHighlight,
        Self::EditorRequests,
        Self::Clipboard,
        Self::ClipboardOwner,
        Self::DataFlavor,
        Self::FlavorEvent,
        Self::FlavorListener,
        Self::FlavorMap,
        Self::FlavorTable,
        Self::StringSelection,
        Self::SystemFlavorMap,
        Self::Transferable,
        Self::UnsupportedFlavorException,
        Self::AwtCursor,
        Self::DnDConstants,
        Self::DragSource,
        Self::DragGestureEvent,
        Self::DragGestureListener,
        Self::DragGestureRecognizer,
        Self::MouseDragGestureRecognizer,
        Self::BrowserGestureRecognizer,
        Self::DragSourceContext,
        Self::DragSourceEvent,
        Self::DragSourceDragEvent,
        Self::DragSourceDropEvent,
        Self::DragSourceListener,
        Self::DragSourceMotionListener,
        Self::DragSourceAdapter,
        Self::DropTarget,
        Self::DropTargetContext,
        Self::DropTargetEvent,
        Self::DropTargetDragEvent,
        Self::DropTargetDropEvent,
        Self::DropTargetListener,
        Self::DropTargetAdapter,
        Self::InvalidDnDOperationException,
        Self::FocusListener,
        Self::FocusAdapter,
        Self::ContainerAdapter,
        Self::ContainerListener,
        Self::ContainerEvent,
        Self::ComponentListener,
        Self::Container,
        Self::LightweightDispatcher,
        Self::VolatileImage,
        Self::SunVolatileImage,
        Self::DisplayMode,
        Self::BufferCapabilities,
        Self::FlipContents,
        Self::BufferStrategy,
        Self::SoftwareStrategy,
        Self::WindowTranslucency,
        Self::ScreenDevice,
        Self::ScreenConfig,
        Self::ImageCapabilities,
        Self::BufferConfig,
        Self::BufferDevice,
        Self::AwtException,
        Self::GraphicsConfiguration,
        Self::GraphicsDevice,
        Self::GraphicsConfigTemplate,
        Self::Graphics,
        Self::Graphics2D,
        Self::SunGraphics2D,
        Self::IllegalComponentStateException,
        Self::HeadlessException,
        Self::AwtError,
        Self::Point,
        Self::Point2D,
        Self::Point2DFloat,
        Self::Point2DDouble,
        Self::Rectangle,
        Self::Polygon,
        Self::PolygonIterator,
        Self::MediaTracker,
        Self::MediaEntry,
        Self::TiffTag,
        Self::TiffTagSet,
        Self::TiffField,
        Self::BaselineTiffTagSet,
        Self::ExifGpsTagSet,
        Self::ExifInteroperabilityTagSet,
        Self::ExifParentTiffTagSet,
        Self::ExifTiffTagSet,
        Self::FaxTiffTagSet,
        Self::GeoTiffTagSet,
        Self::TiffReadParam,
        Self::TiffDirectory,
        Self::TiffMetadata,
        Self::TiffStreamMetadata,
        Self::TiffRenderedImage,
        Self::DeviceClip,
        Self::PathIterator,
        Self::FlatteningPathIterator,
        Self::CurveBranch,
        Self::PathCursor,
        Self::ClipShape,
        Self::Area,
        Self::Path2D,
        Self::PathFloat,
        Self::PathDouble,
        Self::GeneralPath,
        Self::Arc2D,
        Self::ArcFloat,
        Self::ArcDouble,
        Self::RoundRectangle2D,
        Self::RoundFloat,
        Self::RoundDouble,
        Self::ArcIterator,
        Self::RoundIterator,
        Self::Ellipse2D,
        Self::EllipseFloat,
        Self::EllipseDouble,
        Self::EllipseIterator,
        Self::QuadCurve2D,
        Self::QuadFloat,
        Self::QuadDouble,
        Self::QuadIterator,
        Self::CubicCurve2D,
        Self::CubicFloat,
        Self::CubicDouble,
        Self::CubicIterator,
        Self::Line2D,
        Self::LineFloat,
        Self::LineDouble,
        Self::LineIterator,
        Self::RectangleFloat,
        Self::RectangleDouble,
        Self::Rectangle2D,
        Self::RectangularShape,
        Self::Shape,
        Self::Stroke,
        Self::BasicStroke,
        Self::AlphaComposite,
        Self::XorComposite,
        Self::AlphaContext,
        Self::Image,
        Self::ImageIo,
        Self::PngMetadata,
        Self::CodecReader,
        Self::ReaderIterator,
        Self::TranscoderIterator,
        Self::CodecWriter,
        Self::WriterIterator,
        Self::TiffWriteParam,
        Self::IIOParam,
        Self::IIOParamController,
        Self::ImageReadParam,
        Self::ImageWriteParam,
        Self::BMPImageWriteParam,
        Self::JPEGImageReadParam,
        Self::JPEGImageWriteParam,
        Self::ImageTypeSpecifier,
        Self::Dimension,
        Self::Dimension2D,
        Self::Insets,
        Self::ImageIoException,
        Self::ImageObserver,
        Self::TileObserver,
        Self::RenderedImage,
        Self::WritableRenderedImage,
        Self::Transparency,
        Self::BufferedImage,
        Self::ColorModel,
        Self::Color,
        Self::SystemColor,
        Self::Paint,
        Self::Composite,
        Self::CompositeContext,
        Self::PaintContext,
        Self::ColorPaintContext,
        Self::GradientPaint,
        Self::MultipleGradientPaint,
        Self::NumericShaper,
        Self::NumericRange,
        Self::BaselineResizeBehavior,
        Self::GradientCycle,
        Self::GradientSpace,
        Self::LinearGradientPaint,
        Self::RadialGradientPaint,
        Self::MultiContext,
        Self::TexturePaint,
        Self::GradientContext,
        Self::TextureContext,
        Self::PrintJob,
        Self::PrintGraphics,
        Self::ColorSpace,
        Self::IccColorSpace,
        Self::CmmException,
        Self::ProfileDataException,
        Self::IccProfile,
        Self::IccProfileRgb,
        Self::IccProfileGray,
        Self::LookupTable,
        Self::ByteLookupTable,
        Self::ShortLookupTable,
        Self::MultiResolutionImage,
        Self::AbstractMultiResolutionImage,
        Self::BaseMultiResolutionImage,
        Self::RasterOp,
        Self::BufferedImageOp,
        Self::ConvolveOp,
        Self::AffineTransformOp,
        Self::ColorConvertOp,
        Self::RescaleOp,
        Self::LookupOp,
        Self::BandCombineOp,
        Self::ImagingOpException,
        Self::Kernel,
        Self::DataBuffer,
        Self::DataBufferByte,
        Self::DataBufferUShort,
        Self::DataBufferShort,
        Self::DataBufferInt,
        Self::DataBufferFloat,
        Self::DataBufferDouble,
        Self::SimpleCmykColorSpace,
        Self::PackedColorModel,
        Self::DirectColorModel,
        Self::ComponentColorModel,
        Self::IndexColorModel,
        Self::SampleModel,
        Self::ComponentSampleModel,
        Self::BandedSampleModel,
        Self::PixelInterleavedSampleModel,
        Self::SinglePixelPackedSampleModel,
        Self::MultiPixelPackedSampleModel,
        Self::Raster,
        Self::RasterFormatException,
        Self::WritableRaster,
        Self::SunWritableRaster,
        Self::IntegerComponentRaster,
        Self::IntegerInterleavedRaster,
        Self::ByteComponentRaster,
        Self::ByteInterleavedRaster,
        Self::BytePackedRaster,
        Self::ShortComponentRaster,
        Self::ShortInterleavedRaster,
        Self::ImageColors,
        Self::WbmpMetadata,
        Self::GifStreamMetadata,
        Self::GifImageMetadata,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::AttributeValue => "java/awt/AttributeValue",
            Self::PageAttributes => "java/awt/PageAttributes",
            Self::PageColorType => "java/awt/PageAttributes$ColorType",
            Self::PageMediaType => "java/awt/PageAttributes$MediaType",
            Self::PageOrientationRequestedType => "java/awt/PageAttributes$OrientationRequestedType",
            Self::PageOriginType => "java/awt/PageAttributes$OriginType",
            Self::PagePrintQualityType => "java/awt/PageAttributes$PrintQualityType",
            Self::Font => "java/awt/Font",
            Self::JobAttributes => "java/awt/JobAttributes",
            Self::JobDefaultSelectionType => "java/awt/JobAttributes$DefaultSelectionType",
            Self::JobDestinationType => "java/awt/JobAttributes$DestinationType",
            Self::JobDialogType => "java/awt/JobAttributes$DialogType",
            Self::JobMultipleDocumentHandlingType => "java/awt/JobAttributes$MultipleDocumentHandlingType",
            Self::JobSidesType => "java/awt/JobAttributes$SidesType",
            Self::FontFormatException => "java/awt/FontFormatException",
            Self::FontMetrics => "java/awt/FontMetrics",
            Self::BrowserFontMetrics => "unjw/internal/BrowserFontMetrics",
            Self::FontDesignMetrics => "sun/font/FontDesignMetrics",
            Self::FontRenderContext => "java/awt/font/FontRenderContext",
            Self::GlyphVector => "java/awt/font/GlyphVector",
            Self::MultipleMaster => "java/awt/font/MultipleMaster",
            Self::OpenType => "java/awt/font/OpenType",
            Self::TextHitInfo => "java/awt/font/TextHitInfo",
            Self::TransformAttribute => "java/awt/font/TransformAttribute",
            Self::GraphicAttribute => "java/awt/font/GraphicAttribute",
            Self::ShapeGraphicAttribute => "java/awt/font/ShapeGraphicAttribute",
            Self::ImageGraphicAttribute => "java/awt/font/ImageGraphicAttribute",
            Self::GlyphMetrics => "java/awt/font/GlyphMetrics",
            Self::GlyphJustificationInfo => "java/awt/font/GlyphJustificationInfo",
            Self::SegmentPath => "unjw/internal/SegmentPath",
            Self::LayoutPath => "java/awt/font/LayoutPath",
            Self::LineMetrics => "java/awt/font/LineMetrics",
            Self::FontLineMetrics => "sun/font/FontLineMetrics",
            Self::TextLayout => "java/awt/font/TextLayout",
            Self::TextMeasurer => "java/awt/font/TextMeasurer",
            Self::LineBreakMeasurer => "java/awt/font/LineBreakMeasurer",
            Self::CaretPolicy => "java/awt/font/TextLayout$CaretPolicy",
            Self::GlyphRun => "unjw/internal/GlyphRun",
            Self::JPEGQTable => "javax/imageio/plugins/jpeg/JPEGQTable",
            Self::JPEGHuffmanTable => "javax/imageio/plugins/jpeg/JPEGHuffmanTable",
            Self::RenderingHints => "java/awt/RenderingHints",
            Self::HintKey => "java/awt/RenderingHints$Key",
            Self::SunHintKey => "sun/awt/SunHints$Key",
            Self::SunHintValue => "sun/awt/SunHints$Value",
            Self::IllegalPathStateException => "java/awt/geom/IllegalPathStateException",
            Self::NoninvertibleTransformException => {
                "java/awt/geom/NoninvertibleTransformException"
            }
            Self::AffineTransform => "java/awt/geom/AffineTransform",
            Self::GraphicsEnvironment => "java/awt/GraphicsEnvironment",
            Self::Toolkit => "java/awt/Toolkit",
            Self::HeadlessToolkit => "sun/awt/HeadlessToolkit",
            Self::HeadlessEnvironment => "sun/java2d/HeadlessGraphicsEnvironment",
            Self::Component => "java/awt/Component",
            Self::Frame => "java/awt/Frame",
            Self::Button => "java/awt/Button",
            Self::TextComponent => "java/awt/TextComponent",
            Self::TextField => "java/awt/TextField",
            Self::Checkbox => "java/awt/Checkbox",
            Self::Label => "java/awt/Label",
            Self::LayoutManager => "java/awt/LayoutManager",
            Self::FlowLayout => "java/awt/FlowLayout",
            Self::GridLayout => "java/awt/GridLayout",
            Self::BorderLayout => "java/awt/BorderLayout",
            Self::LayoutManager2 => "java/awt/LayoutManager2",
            Self::GridBagConstraints => "java/awt/GridBagConstraints",
            Self::GridBagLayout => "java/awt/GridBagLayout",
            Self::CardLayout => "java/awt/CardLayout",
            Self::OldEvent => "java/awt/Event",
            Self::AWTEvent => "java/awt/AWTEvent",
            Self::AWTEventListener => "java/awt/event/AWTEventListener",
            Self::AWTEventListenerProxy => "java/awt/event/AWTEventListenerProxy",
            Self::ActionEvent => "java/awt/event/ActionEvent",
            Self::ActionListener => "java/awt/event/ActionListener",
            Self::AccessibleClick => "unjw/internal/AccessibleClick",
            Self::ClipboardNotification => "unjw/internal/ClipboardNotification",
            Self::AWTEventMulticaster => "java/awt/AWTEventMulticaster",
            Self::HierarchyEvent => "java/awt/event/HierarchyEvent",
            Self::HierarchyListener => "java/awt/event/HierarchyListener",
            Self::HierarchyBoundsListener => "java/awt/event/HierarchyBoundsListener",
            Self::HierarchyBoundsAdapter => "java/awt/event/HierarchyBoundsAdapter",
            Self::ActionLink => "unjw/internal/ActionLink",
            Self::MenuComponent => "java/awt/MenuComponent",
            Self::MenuContainer => "java/awt/MenuContainer",
            Self::MenuBar => "java/awt/MenuBar",
            Self::Menu => "java/awt/Menu",
            Self::MenuItem => "java/awt/MenuItem",
            Self::CheckboxMenuItem => "java/awt/CheckboxMenuItem",
            Self::MenuShortcut => "java/awt/MenuShortcut",
            Self::PopupMenu => "java/awt/PopupMenu",
            Self::ItemSelectable => "java/awt/ItemSelectable",
            Self::ItemListener => "java/awt/event/ItemListener",
            Self::ItemEvent => "java/awt/event/ItemEvent",
            Self::MouseWheelEvent => "java/awt/event/MouseWheelEvent",
            Self::MouseInfo => "java/awt/MouseInfo",
            Self::PointerInfo => "java/awt/PointerInfo",
            Self::MouseEvent => "java/awt/event/MouseEvent",
            Self::InputEvent => "java/awt/event/InputEvent",
            Self::MouseWheelListener => "java/awt/event/MouseWheelListener",
            Self::Canvas => "java/awt/Canvas",
            Self::EventQueue => "java/awt/EventQueue",
            Self::Scrollbar => "java/awt/Scrollbar",
            Self::AwtList => "java/awt/List",
            Self::Choice => "java/awt/Choice",
            Self::CheckboxGroup => "java/awt/CheckboxGroup",
            Self::TextEvent => "java/awt/event/TextEvent",
            Self::TextListener => "java/awt/event/TextListener",
            Self::TextArea => "java/awt/TextArea",
            Self::AdjustmentListener => "java/awt/event/AdjustmentListener",
            Self::AdjustmentEvent => "java/awt/event/AdjustmentEvent",
            Self::ComponentOrientation => "java/awt/ComponentOrientation",
            Self::ScrollPaneAdjustable => "java/awt/ScrollPaneAdjustable",
            Self::Adjustable => "java/awt/Adjustable",
            Self::ScrollPane => "java/awt/ScrollPane",
            Self::VolatileImage => "java/awt/image/VolatileImage",
            Self::SunVolatileImage => "sun/awt/image/SunVolatileImage",
            Self::DisplayMode => "java/awt/DisplayMode",
            Self::BufferCapabilities => "java/awt/BufferCapabilities",
            Self::FlipContents => "java/awt/BufferCapabilities$FlipContents",
            Self::BufferStrategy => "java/awt/image/BufferStrategy",
            Self::SoftwareStrategy => "unjw/internal/SoftwareStrategy",
            Self::WindowTranslucency => "java/awt/GraphicsDevice$WindowTranslucency",
            Self::ScreenDevice => "unjw/internal/ScreenDevice",
            Self::ScreenConfig => "unjw/internal/ScreenConfig",
            Self::ImageCapabilities => "java/awt/ImageCapabilities",
            Self::BufferConfig => "sun/awt/image/BufferedImageGraphicsConfig",
            Self::BufferDevice => "sun/awt/image/BufferedImageDevice",
            Self::AwtException => "java/awt/AWTException",
            Self::GraphicsConfiguration => "java/awt/GraphicsConfiguration",
            Self::Container => "java/awt/Container",
            Self::LightweightDispatcher => "java/awt/LightweightDispatcher",
            Self::WindowType => "java/awt/Window$Type",
            Self::ModalityType => "java/awt/Dialog$ModalityType",
            Self::ModalExclusionType => "java/awt/Dialog$ModalExclusionType",
            Self::Window => "java/awt/Window",
            Self::Dialog => "java/awt/Dialog",
            Self::WindowListener => "java/awt/event/WindowListener",
            Self::WindowFocusListener => "java/awt/event/WindowFocusListener",
            Self::WindowStateListener => "java/awt/event/WindowStateListener",
            Self::WindowAdapter => "java/awt/event/WindowAdapter",
            Self::WindowEvent => "java/awt/event/WindowEvent",
            Self::ComponentEvent => "java/awt/event/ComponentEvent",
            Self::ComponentAdapter => "java/awt/event/ComponentAdapter",
            Self::AWTKeyStroke => "java/awt/AWTKeyStroke",
            Self::FocusTraversalPolicy => "java/awt/FocusTraversalPolicy",
            Self::ContainerOrderFocusTraversalPolicy => "java/awt/ContainerOrderFocusTraversalPolicy",
            Self::DefaultFocusTraversalPolicy => "java/awt/DefaultFocusTraversalPolicy",
            Self::KeyEventDispatcher => "java/awt/KeyEventDispatcher",
            Self::KeyEventPostProcessor => "java/awt/KeyEventPostProcessor",
            Self::KeyboardFocusManager => "java/awt/KeyboardFocusManager",
            Self::DefaultKeyboardFocusManager => "java/awt/DefaultKeyboardFocusManager",
            Self::FocusEvent => "java/awt/event/FocusEvent",
            Self::FocusCause => "java/awt/event/FocusEvent$Cause",
            Self::MouseListener => "java/awt/event/MouseListener",
            Self::MouseMotionListener => "java/awt/event/MouseMotionListener",
            Self::MouseAdapter => "java/awt/event/MouseAdapter",
            Self::MouseMotionAdapter => "java/awt/event/MouseMotionAdapter",
            Self::KeyEvent => "java/awt/event/KeyEvent",
            Self::KeyListener => "java/awt/event/KeyListener",
            Self::KeyAdapter => "java/awt/event/KeyAdapter",
            Self::InputMethodListener => "java/awt/event/InputMethodListener",
            Self::InputMethodEvent => "java/awt/event/InputMethodEvent",
            Self::InputMethodRequests => "java/awt/im/InputMethodRequests",
            Self::InputContext => "java/awt/im/InputContext",
            Self::InputSubset => "java/awt/im/InputSubset",
            Self::InputMethodHighlight => "java/awt/im/InputMethodHighlight",
            Self::EditorRequests => "unjw/internal/EditorRequests",

            Self::Clipboard => "java/awt/datatransfer/Clipboard",
            Self::ClipboardOwner => "java/awt/datatransfer/ClipboardOwner",
            Self::DataFlavor => "java/awt/datatransfer/DataFlavor",
            Self::FlavorEvent => "java/awt/datatransfer/FlavorEvent",
            Self::FlavorListener => "java/awt/datatransfer/FlavorListener",
            Self::FlavorMap => "java/awt/datatransfer/FlavorMap",
            Self::FlavorTable => "java/awt/datatransfer/FlavorTable",
            Self::StringSelection => "java/awt/datatransfer/StringSelection",
            Self::SystemFlavorMap => "java/awt/datatransfer/SystemFlavorMap",
            Self::Transferable => "java/awt/datatransfer/Transferable",
            Self::UnsupportedFlavorException => "java/awt/datatransfer/UnsupportedFlavorException",
            Self::AwtCursor => "java/awt/Cursor",
            Self::DnDConstants => "java/awt/dnd/DnDConstants",
            Self::DragSource => "java/awt/dnd/DragSource",
            Self::DragGestureEvent => "java/awt/dnd/DragGestureEvent",
            Self::DragGestureListener => "java/awt/dnd/DragGestureListener",
            Self::DragGestureRecognizer => "java/awt/dnd/DragGestureRecognizer",
            Self::MouseDragGestureRecognizer => "java/awt/dnd/MouseDragGestureRecognizer",
            Self::BrowserGestureRecognizer => "unjw/internal/BrowserGestureRecognizer",
            Self::DragSourceContext => "java/awt/dnd/DragSourceContext",
            Self::DragSourceEvent => "java/awt/dnd/DragSourceEvent",
            Self::DragSourceDragEvent => "java/awt/dnd/DragSourceDragEvent",
            Self::DragSourceDropEvent => "java/awt/dnd/DragSourceDropEvent",
            Self::DragSourceListener => "java/awt/dnd/DragSourceListener",
            Self::DragSourceMotionListener => "java/awt/dnd/DragSourceMotionListener",
            Self::DragSourceAdapter => "java/awt/dnd/DragSourceAdapter",
            Self::DropTarget => "java/awt/dnd/DropTarget",
            Self::DropTargetContext => "java/awt/dnd/DropTargetContext",
            Self::DropTargetEvent => "java/awt/dnd/DropTargetEvent",
            Self::DropTargetDragEvent => "java/awt/dnd/DropTargetDragEvent",
            Self::DropTargetDropEvent => "java/awt/dnd/DropTargetDropEvent",
            Self::DropTargetListener => "java/awt/dnd/DropTargetListener",
            Self::DropTargetAdapter => "java/awt/dnd/DropTargetAdapter",
            Self::InvalidDnDOperationException => "java/awt/dnd/InvalidDnDOperationException",
            Self::FocusListener => "java/awt/event/FocusListener",
            Self::FocusAdapter => "java/awt/event/FocusAdapter",
            Self::ContainerAdapter => "java/awt/event/ContainerAdapter",
            Self::ContainerListener => "java/awt/event/ContainerListener",
            Self::ContainerEvent => "java/awt/event/ContainerEvent",
            Self::ComponentListener => "java/awt/event/ComponentListener",
            Self::GraphicsDevice => "java/awt/GraphicsDevice",
            Self::GraphicsConfigTemplate => "java/awt/GraphicsConfigTemplate",
            Self::Graphics => "java/awt/Graphics",
            Self::Graphics2D => "java/awt/Graphics2D",
            Self::SunGraphics2D => "sun/java2d/SunGraphics2D",
            Self::IllegalComponentStateException => "java/awt/IllegalComponentStateException",
            Self::HeadlessException => "java/awt/HeadlessException",
            Self::AwtError => "java/awt/AWTError",
            Self::Point => "java/awt/Point",
            Self::Point2D => "java/awt/geom/Point2D",
            Self::Point2DFloat => "java/awt/geom/Point2D$Float",
            Self::Point2DDouble => "java/awt/geom/Point2D$Double",
            Self::Rectangle => "java/awt/Rectangle",
            Self::Polygon => "java/awt/Polygon",
            Self::PolygonIterator => "java/awt/Polygon$PolygonPathIterator",
            Self::MediaTracker => "java/awt/MediaTracker",
            Self::MediaEntry => "java/awt/ImageMediaEntry",
            Self::TiffTag => "javax/imageio/plugins/tiff/TIFFTag",
            Self::TiffTagSet => "javax/imageio/plugins/tiff/TIFFTagSet",
            Self::TiffField => "javax/imageio/plugins/tiff/TIFFField",
            Self::BaselineTiffTagSet => "javax/imageio/plugins/tiff/BaselineTIFFTagSet",
            Self::ExifGpsTagSet => "javax/imageio/plugins/tiff/ExifGPSTagSet",
            Self::ExifInteroperabilityTagSet => {
                "javax/imageio/plugins/tiff/ExifInteroperabilityTagSet"
            }
            Self::ExifParentTiffTagSet => "javax/imageio/plugins/tiff/ExifParentTIFFTagSet",
            Self::ExifTiffTagSet => "javax/imageio/plugins/tiff/ExifTIFFTagSet",
            Self::FaxTiffTagSet => "javax/imageio/plugins/tiff/FaxTIFFTagSet",
            Self::GeoTiffTagSet => "javax/imageio/plugins/tiff/GeoTIFFTagSet",
            Self::TiffReadParam => "javax/imageio/plugins/tiff/TIFFImageReadParam",
            Self::TiffRenderedImage => "com/sun/imageio/plugins/tiff/TIFFRenderedImage",
            Self::TiffStreamMetadata => "com/sun/imageio/plugins/tiff/TIFFStreamMetadata",
            Self::TiffMetadata => "com/sun/imageio/plugins/tiff/TIFFImageMetadata",
            Self::TiffDirectory => "javax/imageio/plugins/tiff/TIFFDirectory",
            Self::DeviceClip => "unjw/internal/DeviceClip",
            Self::FlatteningPathIterator => "java/awt/geom/FlatteningPathIterator",
            Self::CurveBranch => "unjw/internal/CurveBranch",
            Self::PathCursor => "unjw/internal/PathCursor",
            Self::PathIterator => "java/awt/geom/PathIterator",
            Self::ClipShape => "unjw/internal/ClipShape",
            Self::Area => "java/awt/geom/Area",
            Self::Path2D => "java/awt/geom/Path2D",
            Self::PathFloat => "java/awt/geom/Path2D$Float",
            Self::PathDouble => "java/awt/geom/Path2D$Double",
            Self::GeneralPath => "java/awt/geom/GeneralPath",
            Self::Arc2D => "java/awt/geom/Arc2D",
            Self::ArcFloat => "java/awt/geom/Arc2D$Float",
            Self::ArcDouble => "java/awt/geom/Arc2D$Double",
            Self::RoundRectangle2D => "java/awt/geom/RoundRectangle2D",
            Self::RoundFloat => "java/awt/geom/RoundRectangle2D$Float",
            Self::RoundDouble => "java/awt/geom/RoundRectangle2D$Double",
            Self::ArcIterator => "java/awt/geom/ArcIterator",
            Self::RoundIterator => "java/awt/geom/RoundRectIterator",
            Self::Ellipse2D => "java/awt/geom/Ellipse2D",
            Self::EllipseFloat => "java/awt/geom/Ellipse2D$Float",
            Self::EllipseDouble => "java/awt/geom/Ellipse2D$Double",
            Self::EllipseIterator => "java/awt/geom/EllipseIterator",
            Self::QuadCurve2D => "java/awt/geom/QuadCurve2D",
            Self::QuadFloat => "java/awt/geom/QuadCurve2D$Float",
            Self::QuadDouble => "java/awt/geom/QuadCurve2D$Double",
            Self::QuadIterator => "java/awt/geom/QuadIterator",
            Self::CubicCurve2D => "java/awt/geom/CubicCurve2D",
            Self::CubicFloat => "java/awt/geom/CubicCurve2D$Float",
            Self::CubicDouble => "java/awt/geom/CubicCurve2D$Double",
            Self::CubicIterator => "java/awt/geom/CubicIterator",
            Self::Line2D => "java/awt/geom/Line2D",
            Self::LineFloat => "java/awt/geom/Line2D$Float",
            Self::LineDouble => "java/awt/geom/Line2D$Double",
            Self::LineIterator => "java/awt/geom/LineIterator",
            Self::RectangleDouble => "java/awt/geom/Rectangle2D$Double",
            Self::RectangleFloat => "java/awt/geom/Rectangle2D$Float",
            Self::Rectangle2D => "java/awt/geom/Rectangle2D",
            Self::RectangularShape => "java/awt/geom/RectangularShape",
            Self::Shape => "java/awt/Shape",
            Self::Stroke => "java/awt/Stroke",
            Self::BasicStroke => "java/awt/BasicStroke",
            Self::AlphaComposite => "java/awt/AlphaComposite",
            Self::XorComposite => "sun/java2d/loops/XORComposite",
            Self::AlphaContext => "sun/java2d/SunCompositeContext",
            Self::Image => "java/awt/Image",
            Self::WriterIterator => "unjw/internal/WriterIterator",
            Self::PngMetadata => "com/sun/imageio/plugins/png/PNGMetadata",
            Self::GifStreamMetadata => "com/sun/imageio/plugins/gif/GIFStreamMetadata",
            Self::GifImageMetadata => "com/sun/imageio/plugins/gif/GIFImageMetadata",
            Self::WbmpMetadata => "com/sun/imageio/plugins/wbmp/WBMPMetadata",
            Self::CodecReader => "unjw/internal/CodecReader",
            Self::TranscoderIterator => "unjw/internal/TranscoderIterator",
            Self::ReaderIterator => "unjw/internal/ReaderIterator",
            Self::CodecWriter => "unjw/internal/CodecWriter",
            Self::TiffWriteParam => "com/sun/imageio/plugins/tiff/TIFFImageWriteParam",
            Self::ImageIo => "javax/imageio/ImageIO",
            Self::IIOParam => "javax/imageio/IIOParam",
            Self::IIOParamController => "javax/imageio/IIOParamController",
            Self::ImageReadParam => "javax/imageio/ImageReadParam",
            Self::ImageWriteParam => "javax/imageio/ImageWriteParam",
            Self::BMPImageWriteParam => "javax/imageio/plugins/bmp/BMPImageWriteParam",
            Self::JPEGImageReadParam => "javax/imageio/plugins/jpeg/JPEGImageReadParam",
            Self::JPEGImageWriteParam => "javax/imageio/plugins/jpeg/JPEGImageWriteParam",
            Self::ImageTypeSpecifier => "javax/imageio/ImageTypeSpecifier",
            Self::Dimension => "java/awt/Dimension",
            Self::Dimension2D => "java/awt/geom/Dimension2D",
            Self::Insets => "java/awt/Insets",
            Self::ImageIoException => "javax/imageio/IIOException",
            Self::ImageObserver => "java/awt/image/ImageObserver",
            Self::TileObserver => "java/awt/image/TileObserver",
            Self::RenderedImage => "java/awt/image/RenderedImage",
            Self::WritableRenderedImage => "java/awt/image/WritableRenderedImage",
            Self::Transparency => "java/awt/Transparency",
            Self::BufferedImage => "java/awt/image/BufferedImage",
            Self::ColorModel => "java/awt/image/ColorModel",
            Self::Color => "java/awt/Color",
            Self::SystemColor => "java/awt/SystemColor",
            Self::Paint => "java/awt/Paint",
            Self::Composite => "java/awt/Composite",
            Self::CompositeContext => "java/awt/CompositeContext",
            Self::PaintContext => "java/awt/PaintContext",
            Self::ColorPaintContext => "java/awt/ColorPaintContext",
            Self::GradientPaint => "java/awt/GradientPaint",
            Self::MultipleGradientPaint => "java/awt/MultipleGradientPaint",
            Self::NumericShaper => "java/awt/font/NumericShaper",
            Self::NumericRange => "java/awt/font/NumericShaper$Range",
            Self::BaselineResizeBehavior => "java/awt/Component$BaselineResizeBehavior",
            Self::GradientCycle => "java/awt/MultipleGradientPaint$CycleMethod",
            Self::GradientSpace => "java/awt/MultipleGradientPaint$ColorSpaceType",
            Self::LinearGradientPaint => "java/awt/LinearGradientPaint",
            Self::RadialGradientPaint => "java/awt/RadialGradientPaint",
            Self::MultiContext => "sun/java2d/MultipleGradientContext",
            Self::TexturePaint => "java/awt/TexturePaint",
            Self::GradientContext => "java/awt/GradientPaintContext",
            Self::TextureContext => "java/awt/TexturePaintContext",
            Self::PrintJob => "java/awt/PrintJob",
            Self::PrintGraphics => "java/awt/PrintGraphics",
            Self::ColorSpace => "java/awt/color/ColorSpace",
            Self::IccColorSpace => "java/awt/color/ICC_ColorSpace",
            Self::CmmException => "java/awt/color/CMMException",
            Self::ProfileDataException => "java/awt/color/ProfileDataException",
            Self::IccProfile => "java/awt/color/ICC_Profile",
            Self::IccProfileRgb => "java/awt/color/ICC_ProfileRGB",
            Self::IccProfileGray => "java/awt/color/ICC_ProfileGray",
            Self::LookupTable => "java/awt/image/LookupTable",
            Self::ByteLookupTable => "java/awt/image/ByteLookupTable",
            Self::ShortLookupTable => "java/awt/image/ShortLookupTable",
            Self::MultiResolutionImage => "java/awt/image/MultiResolutionImage",
            Self::AbstractMultiResolutionImage => "java/awt/image/AbstractMultiResolutionImage",
            Self::BaseMultiResolutionImage => "java/awt/image/BaseMultiResolutionImage",
            Self::RasterOp => "java/awt/image/RasterOp",
            Self::BufferedImageOp => "java/awt/image/BufferedImageOp",
            Self::ConvolveOp => "java/awt/image/ConvolveOp",
            Self::AffineTransformOp => "java/awt/image/AffineTransformOp",
            Self::ColorConvertOp => "java/awt/image/ColorConvertOp",
            Self::RescaleOp => "java/awt/image/RescaleOp",
            Self::LookupOp => "java/awt/image/LookupOp",
            Self::BandCombineOp => "java/awt/image/BandCombineOp",
            Self::ImagingOpException => "java/awt/image/ImagingOpException",
            Self::Kernel => "java/awt/image/Kernel",
            Self::DataBuffer => "java/awt/image/DataBuffer",
            Self::DataBufferByte => "java/awt/image/DataBufferByte",
            Self::DataBufferUShort => "java/awt/image/DataBufferUShort",
            Self::DataBufferShort => "java/awt/image/DataBufferShort",
            Self::DataBufferInt => "java/awt/image/DataBufferInt",
            Self::DataBufferFloat => "java/awt/image/DataBufferFloat",
            Self::DataBufferDouble => "java/awt/image/DataBufferDouble",
            Self::SimpleCmykColorSpace => "com/sun/imageio/plugins/common/SimpleCMYKColorSpace",
            Self::PackedColorModel => "java/awt/image/PackedColorModel",
            Self::DirectColorModel => "java/awt/image/DirectColorModel",
            Self::ComponentColorModel => "java/awt/image/ComponentColorModel",
            Self::IndexColorModel => "java/awt/image/IndexColorModel",
            Self::SampleModel => "java/awt/image/SampleModel",
            Self::ComponentSampleModel => "java/awt/image/ComponentSampleModel",
            Self::BandedSampleModel => "java/awt/image/BandedSampleModel",
            Self::PixelInterleavedSampleModel => "java/awt/image/PixelInterleavedSampleModel",
            Self::SinglePixelPackedSampleModel => "java/awt/image/SinglePixelPackedSampleModel",
            Self::MultiPixelPackedSampleModel => "java/awt/image/MultiPixelPackedSampleModel",
            Self::Raster => "java/awt/image/Raster",
            Self::RasterFormatException => "java/awt/image/RasterFormatException",
            Self::WritableRaster => "java/awt/image/WritableRaster",
            Self::SunWritableRaster => "sun/awt/image/SunWritableRaster",
            Self::IntegerComponentRaster => "sun/awt/image/IntegerComponentRaster",
            Self::IntegerInterleavedRaster => "sun/awt/image/IntegerInterleavedRaster",
            Self::ByteComponentRaster => "sun/awt/image/ByteComponentRaster",
            Self::ByteInterleavedRaster => "sun/awt/image/ByteInterleavedRaster",
            Self::BytePackedRaster => "sun/awt/image/BytePackedRaster",
            Self::ShortComponentRaster => "sun/awt/image/ShortComponentRaster",
            Self::ShortInterleavedRaster => "sun/awt/image/ShortInterleavedRaster",
            Self::ImageColors => "unjw/internal/HeadlessColorConversions",
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::ImageGraphicAttribute | Self::ShapeGraphicAttribute => Builtin::Desktop(Self::GraphicAttribute),
            Self::PageColorType | Self::PageMediaType | Self::PageOrientationRequestedType | Self::PageOriginType | Self::PagePrintQualityType => Builtin::Desktop(Self::AttributeValue),
            Self::FocusCause | Self::WindowType | Self::ModalityType | Self::ModalExclusionType | Self::WindowTranslucency | Self::NumericRange | Self::BaselineResizeBehavior | Self::GradientCycle | Self::GradientSpace => Builtin::Enum,
            Self::LinearGradientPaint | Self::RadialGradientPaint => Builtin::Desktop(Self::MultipleGradientPaint),
            Self::SystemColor => Builtin::Desktop(Self::Color),
            Self::BrowserFontMetrics | Self::FontDesignMetrics => Builtin::Desktop(Self::FontMetrics),
            Self::SegmentPath => Builtin::Desktop(Self::LayoutPath),
            Self::FontLineMetrics => Builtin::Desktop(Self::LineMetrics),
            Self::GlyphRun => Builtin::Desktop(Self::GlyphVector),
            Self::JobDefaultSelectionType | Self::JobDestinationType | Self::JobDialogType | Self::JobMultipleDocumentHandlingType | Self::JobSidesType => Builtin::Desktop(Self::AttributeValue),
            Self::SunHintKey => Builtin::Desktop(Self::HintKey),
            Self::IllegalPathStateException | Self::ImagingOpException => Builtin::RuntimeException,
            Self::SunVolatileImage => Builtin::Desktop(Self::VolatileImage),
            Self::VolatileImage => Builtin::Desktop(Self::Image),
            Self::FlipContents => Builtin::Desktop(Self::AttributeValue),
            Self::ScreenDevice => Builtin::Desktop(Self::BufferDevice),
            Self::ScreenConfig => Builtin::Desktop(Self::BufferConfig),
            Self::BufferConfig => Builtin::Desktop(Self::GraphicsConfiguration),
            Self::BufferDevice => Builtin::Desktop(Self::GraphicsDevice),
            Self::InvalidDnDOperationException | Self::IllegalComponentStateException => Builtin::IllegalStateException,
            Self::DragSourceDragEvent | Self::DragSourceDropEvent => Builtin::Desktop(Self::DragSourceEvent),
            Self::DropTargetDragEvent | Self::DropTargetDropEvent => Builtin::Desktop(Self::DropTargetEvent),
            Self::BrowserGestureRecognizer => Builtin::Desktop(Self::MouseDragGestureRecognizer),
            Self::MouseDragGestureRecognizer => Builtin::Desktop(Self::DragGestureRecognizer),
            Self::DragGestureEvent | Self::DragSourceEvent | Self::DropTargetEvent | Self::FlavorEvent => Builtin::Beans(super::beans::Class::EventObject),
            Self::UnsupportedFlavorException | Self::AwtException | Self::NoninvertibleTransformException | Self::FontFormatException => Builtin::Exception,
            Self::ImageIoException => Builtin::IOException,
            Self::CodecReader => Builtin::ImageSpi(super::imagespi::Class::ImageReader),
            Self::CodecWriter => Builtin::ImageSpi(super::imagespi::Class::ImageWriter),
            Self::PngMetadata | Self::WbmpMetadata | Self::GifStreamMetadata | Self::GifImageMetadata | Self::TiffStreamMetadata | Self::TiffMetadata => Builtin::ImageMeta(super::imagemeta::Class::Metadata),
            Self::TiffWriteParam => Builtin::Desktop(Self::ImageWriteParam),
            Self::ImageReadParam | Self::ImageWriteParam => Builtin::Desktop(Self::IIOParam),
            Self::JPEGImageReadParam => Builtin::Desktop(Self::ImageReadParam),
            Self::JPEGImageWriteParam | Self::BMPImageWriteParam => {
                Builtin::Desktop(Self::ImageWriteParam)
            }
            Self::HeadlessToolkit => Builtin::Desktop(Self::Toolkit),
            Self::HeadlessEnvironment => ENVIRONMENT,
            Self::Graphics2D => Builtin::Desktop(Self::Graphics),
            Self::SunGraphics2D => Builtin::Desktop(Self::Graphics2D),
            Self::Frame | Self::Dialog => Builtin::Desktop(Self::Window),
            Self::DefaultFocusTraversalPolicy => Builtin::Desktop(Self::ContainerOrderFocusTraversalPolicy),
            Self::ContainerOrderFocusTraversalPolicy => Builtin::Desktop(Self::FocusTraversalPolicy),
            Self::DefaultKeyboardFocusManager => Builtin::Desktop(Self::KeyboardFocusManager),
            Self::FocusEvent | Self::InputEvent | Self::WindowEvent | Self::ContainerEvent => Builtin::Desktop(Self::ComponentEvent),
            Self::KeyEvent | Self::MouseEvent => Builtin::Desktop(Self::InputEvent),
            Self::MouseWheelEvent => Builtin::Desktop(Self::MouseEvent),
            Self::SoftwareStrategy => Builtin::Desktop(Self::BufferStrategy),
            Self::Canvas => Builtin::Desktop(Self::Component),
            Self::InputSubset => Builtin::Language(super::language::Class::CharacterSubset),
            Self::HierarchyEvent | Self::ComponentEvent | Self::InputMethodEvent => Builtin::Desktop(Self::AWTEvent),
            Self::Choice | Self::AwtList | Self::Scrollbar | Self::Button | Self::Label | Self::Checkbox | Self::TextComponent => Builtin::Desktop(Self::Component),
            Self::TextField | Self::TextArea => Builtin::Desktop(Self::TextComponent),
            Self::AWTEventListenerProxy => Builtin::Beans(super::beans::Class::EventListenerProxy),
            Self::AWTEvent => Builtin::Beans(super::beans::Class::EventObject),
            Self::MenuBar | Self::MenuItem => Builtin::Desktop(Self::MenuComponent),
            Self::Menu | Self::CheckboxMenuItem => Builtin::Desktop(Self::MenuItem),
            Self::PopupMenu => Builtin::Desktop(Self::Menu),
            Self::TextEvent | Self::AdjustmentEvent | Self::ItemEvent | Self::ActionEvent => Builtin::Desktop(Self::AWTEvent),
            Self::ScrollPane | Self::Window => Builtin::Desktop(Self::Container),
            Self::Container => Builtin::Desktop(Self::Component),
            Self::HeadlessException => Builtin::UnsupportedOperationException,
            Self::AwtError => Builtin::Error,
            Self::Dimension => Builtin::Desktop(Self::Dimension2D),
            Self::Point | Self::Point2DFloat | Self::Point2DDouble => {
                Builtin::Desktop(Self::Point2D)
            }
            Self::PathFloat | Self::PathDouble => Builtin::Desktop(Self::Path2D),
            Self::GeneralPath => Builtin::Desktop(Self::PathFloat),
            Self::ArcFloat | Self::ArcDouble => Builtin::Desktop(Self::Arc2D),
            Self::RoundFloat | Self::RoundDouble => Builtin::Desktop(Self::RoundRectangle2D),
            Self::EllipseFloat | Self::EllipseDouble => Builtin::Desktop(Self::Ellipse2D),
            Self::QuadFloat | Self::QuadDouble => Builtin::Desktop(QuadCurve2D),
            Self::CubicFloat | Self::CubicDouble => Builtin::Desktop(CubicCurve2D),
            Self::LineFloat | Self::LineDouble => Builtin::Desktop(Self::Line2D),
            Self::Rectangle | Self::RectangleDouble | Self::RectangleFloat => {
                Builtin::Desktop(Self::Rectangle2D)
            }
            Self::BaselineTiffTagSet
            | Self::ExifGpsTagSet
            | Self::ExifInteroperabilityTagSet
            | Self::ExifParentTiffTagSet
            | Self::ExifTiffTagSet
            | Self::FaxTiffTagSet
            | Self::GeoTiffTagSet => Builtin::Desktop(Self::TiffTagSet),
            Self::TiffReadParam => Builtin::Desktop(Self::ImageReadParam),
            Self::DeviceClip => Builtin::Desktop(Self::Rectangle),
            Self::Arc2D | Self::RoundRectangle2D | Self::Ellipse2D | Self::Rectangle2D => Builtin::Desktop(Self::RectangularShape),
            Self::BaseMultiResolutionImage => Builtin::Desktop(Self::AbstractMultiResolutionImage),
            Self::AbstractMultiResolutionImage | Self::BufferedImage => Builtin::Desktop(Self::Image),
            Self::PackedColorModel | Self::ComponentColorModel | Self::IndexColorModel => {
                Builtin::Desktop(Self::ColorModel)
            }
            Self::DirectColorModel => Builtin::Desktop(Self::PackedColorModel),
            Self::DataBufferByte | Self::DataBufferUShort | Self::DataBufferShort | Self::DataBufferInt | Self::DataBufferFloat | Self::DataBufferDouble => Builtin::Desktop(Self::DataBuffer),
            Self::IccProfileRgb | Self::IccProfileGray => Builtin::Desktop(Self::IccProfile),
            Self::IccColorSpace | Self::SimpleCmykColorSpace => Builtin::Desktop(Self::ColorSpace),
            Self::CmmException | Self::ProfileDataException | Self::RasterFormatException => Builtin::RuntimeException,
            Self::ComponentSampleModel | Self::SinglePixelPackedSampleModel | Self::MultiPixelPackedSampleModel => Builtin::Desktop(Self::SampleModel),
            Self::ByteLookupTable | Self::ShortLookupTable => Builtin::Desktop(Self::LookupTable),
            Self::BandedSampleModel | Self::PixelInterleavedSampleModel => Builtin::Desktop(Self::ComponentSampleModel),
            Self::WritableRaster => Builtin::Desktop(Self::Raster),
            Self::SunWritableRaster => Builtin::Desktop(Self::WritableRaster),
            Self::IntegerComponentRaster
            | Self::ByteComponentRaster
            | Self::ShortComponentRaster
            | Self::BytePackedRaster => Builtin::Desktop(Self::SunWritableRaster),
            Self::IntegerInterleavedRaster => Builtin::Desktop(Self::IntegerComponentRaster),
            Self::ByteInterleavedRaster => Builtin::Desktop(Self::ByteComponentRaster),
            Self::ShortInterleavedRaster => Builtin::Desktop(Self::ShortComponentRaster),
            _ => Builtin::Object,
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Component | Self::MenuComponent => widgets::FIELDS,
            Self::Window => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32,
                ValType::I32, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD,
                ValType::I32, ValType::I32, ValType::F32, ValType::I32, ValType::I32, PAYLOAD,
                ValType::I32, PAYLOAD, PAYLOAD, // locationByPlatform, icons and title bar pixels
                ValType::I32, ValType::I32, PAYLOAD, // focusableWindowState, autoRequestFocus, last focus owner
                ValType::I32], // last focused owned window ID
            Self::Frame => &[PAYLOAD], // maximizedBounds
            Self::ContainerEvent => &[PAYLOAD],
            Self::FocusEvent => &[ValType::I32, PAYLOAD, PAYLOAD],
            Self::AWTKeyStroke => &[ValType::I32; 4],
            Self::KeyboardFocusManager => &[PAYLOAD; 12], // policy, key sets, bindings, properties, key handlers
            Self::DefaultKeyboardFocusManager => &[ValType::I32], // consume next typed event
            Self::ContainerOrderFocusTraversalPolicy => &[ValType::I32],
            Self::WindowEvent => &[ValType::I32, ValType::I32, PAYLOAD],
            Self::MenuShortcut => &[ValType::I32;2],
            Self::ItemEvent => &[PAYLOAD, ValType::I32],
            Self::FlowLayout => &[ValType::I32; 5], // gaps, alignment, baseline, stream alignment
            Self::GridLayout => &[ValType::I32; 4],
            Self::BorderLayout => &[ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::CardLayout => &[ValType::I32, ValType::I32, PAYLOAD],
            Self::GridBagLayout => &[PAYLOAD; 6],
            Self::ComponentOrientation => &[ValType::I32],
            Self::AdjustmentEvent => &[ValType::I32;3],
            Self::ScrollPane => widgets::scroll::PANE_FIELDS,
            Self::ScrollPaneAdjustable => widgets::scroll::AXIS_FIELDS,
            Self::Scrollbar => &[ValType::I32; 8],
            Self::TextComponent => &[ValType::I32; 5],
            Self::TextArea => &[ValType::I32; 2],
            Self::Checkbox => &[PAYLOAD],
            Self::InputEvent => &[ValType::I32, ValType::I64, ValType::I32], // modifiers, when, consumed
            Self::KeyEvent => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD], // code, char, location, dispatch target
            Self::PointerInfo => &[PAYLOAD, ValType::I32, ValType::I32],
            Self::MouseEvent => &[ValType::I32; 7],
            Self::MouseWheelEvent => &[ValType::I32,ValType::I32,ValType::I32,ValType::F64],
            Self::CheckboxGroup => &[PAYLOAD,ValType::I32],
            Self::Choice | Self::AwtList => &[PAYLOAD,PAYLOAD,ValType::I32],
            Self::GridBagConstraints => &[
                ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::F64, ValType::F64,
                ValType::I32, ValType::I32, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD,
                // Non-transient JDK grid positions and minimum sizes in object streams.
                ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32,
            ],
            Self::OldEvent => &[PAYLOAD, ValType::I64, ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32],
            Self::AWTEvent => &[ValType::I32],
            Self::InputMethodEvent => &[ValType::I64, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32],
            Self::InputMethodHighlight => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD],
            Self::EditorRequests => &[PAYLOAD],
            Self::AwtCursor => &[ValType::I32, PAYLOAD],
            Self::DragGestureRecognizer => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            Self::DragGestureEvent => &[PAYLOAD, ValType::I32, PAYLOAD],
            Self::DragSourceContext => &[PAYLOAD;4],
            Self::DragSourceEvent => &[ValType::I32;3],
            Self::DragSourceDropEvent => &[ValType::I32;2],
            Self::DragSourceDragEvent => &[ValType::I32;3],
            Self::DropTarget => &[PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, PAYLOAD],
            Self::DropTargetContext | Self::DropTargetEvent => &[PAYLOAD],
            Self::DropTargetDragEvent => &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, ValType::I32, ValType::I32],
            Self::DropTargetDropEvent => &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            Self::AccessibleClick => &[PAYLOAD],
            Self::ClipboardNotification => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::Clipboard => &[PAYLOAD; 4],
            Self::StringSelection => &[PAYLOAD],
            Self::DataFlavor => &[PAYLOAD; 6],
            Self::ActionEvent => &[PAYLOAD, ValType::I64, ValType::I32],
            Self::HierarchyEvent => &[PAYLOAD, PAYLOAD, ValType::I64],
            Self::AWTEventMulticaster | Self::ActionLink => &[PAYLOAD; 2],
            Self::IIOParam => image_params::BASE,
            Self::ImageReadParam => image_params::READ,
            Self::ImageWriteParam => image_params::WRITE,
            Self::ImageTypeSpecifier => &[ValType::I32, PAYLOAD, PAYLOAD],
            Self::WbmpMetadata => &[ValType::I32; 2],
            Self::GifStreamMetadata => &[ValType::Ref(wasm_encoder::RefType::EXTERNREF)],
            Self::GifImageMetadata => &[ValType::Ref(wasm_encoder::RefType::EXTERNREF), ValType::I32],
            Self::PngMetadata => &[
                ValType::I32, ValType::I32, ValType::I32, // size and packed IHDR with unit
                ValType::I32, ValType::I32, PAYLOAD, // pHYs densities, PLTE/tRNS snapshot
                ValType::Ref(wasm_encoder::RefType::EXTERNREF), // PNG text independent of the reader
                ValType::I32, ValType::I32, ValType::I32, // tEXt, iTXt and zTXt counts
            ],
            Self::CodecReader => &[
                PAYLOAD,
                ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                ValType::I32,
                ValType::I32,
                ValType::I32, // image count after a search
                PAYLOAD, // lazily materialized image metadata
            ],
            Self::ReaderIterator | Self::WriterIterator | Self::CodecWriter => &[PAYLOAD],
            Self::TranscoderIterator => &[PAYLOAD; 4],
            Self::JPEGImageReadParam | Self::JPEGImageWriteParam => &[PAYLOAD; 3],
            Self::AttributeValue => &[ValType::I32, PAYLOAD],
            Self::PageAttributes => attributes::FIELDS,
            Self::Font => font::FONT,
            Self::JobAttributes => job::FIELDS,
            Self::RenderingHints => &[PAYLOAD],
            Self::HintKey => &[ValType::I32],
            Self::SunHintKey => &[PAYLOAD],
            Self::SunHintValue => &[ValType::I32, PAYLOAD],
            Self::BrowserFontMetrics => &[ValType::I32,ValType::I32,PAYLOAD,ValType::I32,PAYLOAD],
            Self::FontMetrics => &[PAYLOAD],
            Self::FontDesignMetrics => &[PAYLOAD, ValType::I32], // context, stream version
            Self::FontRenderContext => font::CONTEXT,
            Self::AffineTransform => affine::FIELDS,
            Self::TextHitInfo => &[ValType::I32; 2],
            Self::TransformAttribute => &[PAYLOAD],
            Self::GraphicAttribute => &[ValType::I32],
            Self::ShapeGraphicAttribute => &[PAYLOAD, ValType::I32, PAYLOAD],
            Self::ImageGraphicAttribute => &[PAYLOAD, ValType::F32, ValType::F32, ValType::F32, ValType::F32],
            Self::GlyphMetrics => font::METRICS,
            Self::GlyphJustificationInfo => &[ValType::F32, ValType::I32, ValType::I32, ValType::F32, ValType::F32,
                ValType::I32, ValType::I32, ValType::F32, ValType::F32],
            Self::SegmentPath => font::PATH,
            Self::FontLineMetrics => font::LAYOUT,
            Self::TextLayout => layout::FIELDS,
            Self::TextMeasurer => layout::MEASURER,
            Self::LineBreakMeasurer => layout::LINE_MEASURER,
            Self::GlyphRun => font::RUN,
            Self::JPEGQTable => &[PAYLOAD],
            Self::JPEGHuffmanTable => &[PAYLOAD, PAYLOAD],
            Self::SinglePixelPackedSampleModel => &[ValType::I32, PAYLOAD, PAYLOAD],
            Self::MultiPixelPackedSampleModel => &[ValType::I32; 4],
            Self::ComponentSampleModel => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32],
            Self::SampleModel => &[ValType::I32, ValType::I32, ValType::I32, ValType::I32, PAYLOAD, ValType::I32],
            Self::Raster => RASTER_FIELDS,
            Self::BaseMultiResolutionImage => &[ValType::I32, PAYLOAD],
            Self::VolatileImage | Self::ImageCapabilities => &[ValType::I32],
            Self::SunVolatileImage => &[PAYLOAD, ValType::I32],
            Self::SoftwareStrategy => widgets::strategy::FIELDS,
            Self::DisplayMode => &[ValType::I32; 4],
            Self::BufferCapabilities => &[PAYLOAD; 3],
            Self::GraphicsDevice => &[PAYLOAD; 2], // full-screen window and previous bounds
            Self::BufferConfig => &[PAYLOAD, PAYLOAD],
            Self::BufferDevice => &[PAYLOAD],
            Self::HeadlessEnvironment => &[PAYLOAD],
            Self::Image => &[ValType::F32],
            Self::BufferedImage => IMAGE_FIELDS,
            Self::MultipleGradientPaint => gradient::FIELDS,
            Self::MultiContext => &[PAYLOAD, PAYLOAD],
            Self::GradientPaint => &[ValType::F64,ValType::F64,ValType::F64,ValType::F64,PAYLOAD,PAYLOAD,ValType::I32],
            Self::TexturePaint => &[ValType::F64,ValType::F64,ValType::F64,ValType::F64,PAYLOAD],
            Self::GradientContext | Self::TextureContext => &[PAYLOAD, PAYLOAD],
            Self::Toolkit => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32], // listeners, properties, change support, dynamic layout request
            Self::HeadlessToolkit => &[PAYLOAD],
            Self::AWTEventListenerProxy => &[ValType::I64, PAYLOAD], // mask, internal per-bit counts
            Self::ColorPaintContext => &[ValType::I32],
            Self::AlphaComposite => &[ValType::I32, ValType::F32],
            Self::XorComposite => &[ValType::I32],
            Self::AlphaContext => &[PAYLOAD, PAYLOAD, PAYLOAD],
            Self::Color => color::FIELDS,
            Self::SystemColor => &[ValType::I32],
            Self::SunGraphics2D => graphics::FIELDS,
            Self::Rectangle => rectangle::FIELDS,
            Self::Polygon => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::MediaTracker => &[PAYLOAD;2],
            Self::MediaEntry => &[PAYLOAD,PAYLOAD,ValType::I32,ValType::I32,ValType::I32,ValType::I32,ValType::I32],
            Self::ArcIterator => &[ValType::F64, ValType::F64, ValType::F64, ValType::F64, ValType::F64, ValType::F64, ValType::I32, ValType::I32, PAYLOAD],
            Self::RoundIterator => &[ValType::F64, ValType::F64, ValType::F64, ValType::F64, PAYLOAD, ValType::I32, ValType::F64, ValType::F64],
            Self::RoundFloat => &[ValType::F32; 6],
            Self::Area | Self::Path2D => &[ValType::Ref(wasm_encoder::RefType::EXTERNREF)],
            Self::Arc2D => &[ValType::I32],
            Self::ArcFloat => &[ValType::F32; 6],
            Self::ArcDouble => &[ValType::F64; 6],
            Self::RoundDouble => &[ValType::F64; 6],
            Self::EllipseIterator => &[ValType::F64, ValType::F64, ValType::F64, ValType::F64, PAYLOAD, ValType::I32],
            Self::QuadIterator => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::QuadFloat => &[ValType::F32; 6],
            Self::QuadDouble => &[ValType::F64; 6],
            Self::CubicIterator => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::CubicFloat => &[ValType::F32; 8],
            Self::CubicDouble => &[ValType::F64; 8],
            Self::PolygonIterator | Self::LineIterator => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::EllipseDouble | Self::LineDouble | Self::RectangleDouble => &[ValType::F64; 4],
            Self::EllipseFloat | Self::LineFloat | Self::RectangleFloat => &[ValType::F32; 4],
            Self::FlatteningPathIterator => graphics::clip::flatten::FIELDS,
            Self::CurveBranch => graphics::clip::flatten::BRANCH_FIELDS,
            Self::PathCursor => &[
                ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // live transform on Path2D and Area iterators
                PAYLOAD, // reusable double coordinate buffer
            ],
            Self::ClipShape => &[
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                ValType::I32,
            ],
            Self::TiffField => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
            ],
            Self::TiffTag => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ],
            Self::TiffTagSet => &[PAYLOAD, PAYLOAD],
            Self::TiffReadParam => &[PAYLOAD, ValType::I32],
            Self::TiffDirectory => &[PAYLOAD; 3],
            Self::TiffStreamMetadata => &[ValType::I32],
            Self::TiffMetadata => &[PAYLOAD],
            Self::TiffRenderedImage => &[PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, ValType::I32, ValType::I32, ValType::I32, PAYLOAD],
            Self::DeviceClip => &[ValType::Ref(wasm_encoder::RefType::EXTERNREF), ValType::I32],
            Self::Point | Self::Dimension => point::FIELDS,
            Self::Insets => &[ValType::I32; 4],
            Self::Point2DFloat => &[ValType::F32; 2],
            Self::NumericShaper => numeric::FIELDS,
            Self::BasicStroke => &[ValType::F32, ValType::I32, ValType::I32, ValType::F32, PAYLOAD, ValType::F32],
            Self::Point2DDouble => &[ValType::F64; 2],
            Self::DataBuffer => data_buffer::FIELDS,
            Self::DataBufferByte => &[PAYLOAD], // padding bits of packed raster rows
            Self::LookupTable => &[ValType::I32; 2],
            Self::ByteLookupTable | Self::ShortLookupTable => &[PAYLOAD],
            Self::ConvolveOp => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::AffineTransformOp => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::ColorConvertOp => &[PAYLOAD; 4],
            Self::RescaleOp => &[PAYLOAD, PAYLOAD, PAYLOAD],
            Self::LookupOp => &[PAYLOAD, PAYLOAD],
            Self::BandCombineOp => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::Kernel => &[ValType::I32, ValType::I32, PAYLOAD],
            Self::ColorModel => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::ColorSpace => &[ValType::I32; 3],
            Self::IccProfile => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            Self::IccColorSpace => color_space::ICC_FIELDS,
            Self::DirectColorModel => &[ValType::I32, PAYLOAD],
            Self::ComponentColorModel => &[ValType::I32],
            Self::IndexColorModel => &[PAYLOAD, PAYLOAD],
            _ => &[],
        }
    }

    pub fn access(self) -> u16 {
        if self == Self::LightweightDispatcher { return 0; }
        if self == Self::MediaEntry { return FINAL; }
        if self == Self::AttributeValue { return ABSTRACT; }
        if matches!(self, Self::FocusCause | Self::WindowType | Self::ModalityType | Self::ModalExclusionType | Self::WindowTranslucency | Self::NumericRange | Self::BaselineResizeBehavior | Self::GradientCycle | Self::GradientSpace) {
            return PUBLIC | FINAL | crate::java::classfile::ENUM;
        }
        if matches!(self, Self::MultiContext | Self::GradientContext | Self::TextureContext | Self::ColorPaintContext) { return FINAL; }
        PUBLIC
            | match self {
                Self::JobAttributes | Self::JobDefaultSelectionType | Self::JobDestinationType | Self::JobDialogType | Self::JobMultipleDocumentHandlingType | Self::JobSidesType => FINAL,
                Self::PageAttributes | Self::PageColorType | Self::PageMediaType | Self::PageOrientationRequestedType | Self::PageOriginType | Self::PagePrintQualityType => FINAL,
                Self::MouseInfo | Self::DisplayMode | Self::FlipContents | Self::SystemColor | Self::BandedSampleModel => FINAL,
                Self::MultipleGradientPaint => ABSTRACT,
                Self::LinearGradientPaint | Self::RadialGradientPaint | Self::AlphaComposite => FINAL,
                Self::IIOParam
                | Self::HintKey
                | Self::GraphicAttribute
                | Self::LayoutPath
                | Self::FontMetrics
                | Self::LineMetrics
                | Self::GlyphVector
                | Self::Toolkit
                | Self::GraphicsEnvironment
                | Self::PrintJob
                | Self::VolatileImage
                | Self::BufferStrategy
                | Self::GraphicsConfiguration
                | Self::Component
                | Self::MenuComponent
                | Self::AWTEvent
                | Self::HierarchyBoundsAdapter
                | Self::WindowAdapter
                | Self::ComponentAdapter
                | Self::DropTargetAdapter | Self::DragSourceAdapter | Self::DragGestureRecognizer | Self::MouseDragGestureRecognizer
                | Self::MouseAdapter | Self::MouseMotionAdapter | Self::KeyAdapter
                | Self::FocusTraversalPolicy | Self::KeyboardFocusManager | Self::FocusAdapter
                | Self::ContainerAdapter
                | Self::GraphicsDevice
                | Self::GraphicsConfigTemplate
                | Self::Graphics
                | Self::Graphics2D
                | Self::Point2D
                | Self::Dimension2D
                | Self::Path2D
                | Self::Arc2D
                | Self::RoundRectangle2D
                | Self::Ellipse2D
                | Self::QuadCurve2D
                | Self::CubicCurve2D
                | Self::Line2D
                | Self::Rectangle2D
                | Self::RectangularShape
                | Self::LookupTable
                | Self::SampleModel
                | Self::ColorModel
                | Self::DataBuffer
                | Self::ColorSpace
                | Self::PackedColorModel
                | Self::AbstractMultiResolutionImage
                | Self::Image => ABSTRACT,
                Self::DragGestureListener | Self::DragSourceListener | Self::DragSourceMotionListener | Self::DropTargetListener
                | Self::ClipboardOwner | Self::FlavorListener | Self::FlavorMap | Self::FlavorTable | Self::Transferable
                | Self::HierarchyListener | Self::HierarchyBoundsListener
                | Self::AWTEventListener | Self::KeyEventDispatcher | Self::KeyEventPostProcessor
                | Self::InputMethodRequests | Self::InputMethodListener
                | Self::MouseListener | Self::MouseMotionListener | Self::KeyListener | Self::FocusListener | Self::ComponentListener | Self::ContainerListener | Self::MouseWheelListener | Self::TextListener | Self::Adjustable | Self::AdjustmentListener | Self::WindowListener | Self::WindowFocusListener | Self::WindowStateListener | Self::ItemListener | Self::ItemSelectable | Self::MenuContainer | Self::ActionListener | Self::LayoutManager | Self::LayoutManager2 | Self::IIOParamController
                | Self::PathIterator
                | Self::Shape
                | Self::Stroke
                | Self::MultiResolutionImage
                | Self::RasterOp
                | Self::BufferedImageOp
                | Self::ImageObserver
                | Self::TileObserver
                | Self::RenderedImage
                | Self::WritableRenderedImage
                | Self::Composite
                | Self::CompositeContext
                | Self::PaintContext
                | Self::PrintGraphics
                | Self::MultipleMaster
                | Self::OpenType
                | Self::Paint
                | Self::Transparency => ABSTRACT | INTERFACE,
                Self::InputSubset
                | Self::GeneralPath
                | Self::TiffReadParam
                | Self::TiffField
                | Self::BaselineTiffTagSet
                | Self::ExifGpsTagSet
                | Self::ExifInteroperabilityTagSet
                | Self::ExifParentTiffTagSet
                | Self::ExifTiffTagSet
                | Self::FaxTiffTagSet
                | Self::GeoTiffTagSet => FINAL,
                Self::DataBufferByte | Self::DataBufferUShort | Self::DataBufferShort | Self::DataBufferInt | Self::DataBufferFloat | Self::DataBufferDouble => FINAL,
                Self::ImageIo
                | Self::NumericShaper
                | Self::TextHitInfo
                | Self::TransformAttribute
                | Self::ShapeGraphicAttribute
                | Self::ImageGraphicAttribute
                | Self::GlyphMetrics
                | Self::GlyphJustificationInfo
                | Self::TextLayout
                | Self::TextMeasurer
                | Self::LineBreakMeasurer
                | Self::HeadlessToolkit
                | Self::HeadlessEnvironment
                | Self::SimpleCmykColorSpace
                | Self::ImageColors => FINAL,
                // PrinterGraphics preserves this surface and attaches its PrinterJob.
                Self::AccessibleClick | Self::ClipboardNotification | Self::ActionLink | Self::SunGraphics2D => 0,
                _ => 0,
            }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            Self::Component => &[Builtin::Desktop(Self::ImageObserver), Builtin::Desktop(Self::MenuContainer), Builtin::Serializable],
            Self::OldEvent | Self::MenuComponent | Self::MenuShortcut => &[Builtin::Serializable],
            Self::MenuBar | Self::Menu => &[Builtin::Desktop(Self::MenuContainer), Builtin::Accessibility(super::accessibility::Class::Accessible)],
            Self::Choice | Self::AwtList | Self::CheckboxMenuItem | Self::Checkbox => &[Builtin::Desktop(Self::ItemSelectable), Builtin::Accessibility(super::accessibility::Class::Accessible)],
            Self::Canvas | Self::ScrollPane | Self::Button | Self::Label | Self::MenuItem | Self::TextComponent | Self::Window | Self::Frame | Self::Dialog => &[Builtin::Accessibility(super::accessibility::Class::Accessible)],
            Self::ContainerAdapter => &[Builtin::Desktop(Self::ContainerListener)],
            Self::AccessibleClick | Self::ClipboardNotification => &[Builtin::Sam(super::sam::RUNNABLE)],
            Self::DropTargetAdapter => &[Builtin::Desktop(Self::DropTargetListener)],
            Self::DropTarget => &[Builtin::Desktop(Self::DropTargetListener),Builtin::Serializable],
            Self::DragSourceAdapter => &[Builtin::Desktop(Self::DragSourceListener),Builtin::Desktop(Self::DragSourceMotionListener)],
            Self::DragSourceContext => &[Builtin::Desktop(Self::DragSourceListener),Builtin::Desktop(Self::DragSourceMotionListener),Builtin::Serializable],
            Self::MouseDragGestureRecognizer => &[Builtin::Desktop(Self::MouseListener),Builtin::Desktop(Self::MouseMotionListener)],
            Self::AwtCursor | Self::DragSource | Self::DragGestureRecognizer | Self::DropTargetContext => &[Builtin::Serializable],
            Self::DragGestureListener | Self::DragSourceListener | Self::DragSourceMotionListener | Self::DropTargetListener | Self::FlavorListener => &[Builtin::Beans(super::beans::Class::EventListener)],
            Self::StringSelection => &[Builtin::Desktop(Self::Transferable), Builtin::Desktop(Self::ClipboardOwner)],
            Self::DataFlavor => &[Builtin::Cloneable, Builtin::Document(super::documents::Class::Externalizable)],
            Self::SystemFlavorMap => &[Builtin::Desktop(Self::FlavorMap), Builtin::Desktop(Self::FlavorTable)],
            Self::FlavorTable => &[Builtin::Desktop(Self::FlavorMap)],
            Self::MouseAdapter => &[Builtin::Desktop(Self::MouseListener), Builtin::Desktop(Self::MouseMotionListener), Builtin::Desktop(Self::MouseWheelListener)],
            Self::MouseMotionAdapter => &[Builtin::Desktop(Self::MouseMotionListener)],
            Self::KeyboardFocusManager => &[Builtin::Desktop(Self::KeyEventDispatcher), Builtin::Desktop(Self::KeyEventPostProcessor)],
            Self::KeyAdapter => &[Builtin::Desktop(Self::KeyListener)],
            Self::FocusAdapter => &[Builtin::Desktop(Self::FocusListener)],
            Self::LightweightDispatcher => &[Builtin::Serializable, Builtin::Desktop(Self::AWTEventListener)],
            Self::AWTKeyStroke | Self::ContainerOrderFocusTraversalPolicy => &[Builtin::Serializable],
            Self::ComponentAdapter => &[Builtin::Desktop(Self::ComponentListener)],
            Self::WindowAdapter => &[Builtin::Desktop(Self::WindowListener), Builtin::Desktop(Self::WindowStateListener), Builtin::Desktop(Self::WindowFocusListener)],
            Self::PageAttributes => &[Builtin::Cloneable],
            Self::ComponentOrientation => &[Builtin::Serializable],
            Self::ScrollPaneAdjustable => &[Builtin::Desktop(Self::Adjustable), Builtin::Serializable],
            Self::Scrollbar => &[Builtin::Desktop(Self::Adjustable), Builtin::Accessibility(super::accessibility::Class::Accessible)],
            Self::CheckboxGroup => &[Builtin::Serializable],
            Self::EditorRequests => &[Builtin::Desktop(Self::InputMethodRequests)],
            Self::AWTEventMulticaster => widgets::multicast::INTERFACES,
            Self::HierarchyBoundsAdapter => &[Builtin::Desktop(Self::HierarchyBoundsListener)],
            Self::AWTEventListenerProxy => &[Builtin::Desktop(Self::AWTEventListener)],
            Self::AWTEventListener | Self::HierarchyListener | Self::HierarchyBoundsListener | Self::InputMethodListener | Self::MouseListener | Self::MouseMotionListener | Self::KeyListener | Self::FocusListener | Self::ComponentListener | Self::ContainerListener | Self::MouseWheelListener | Self::TextListener | Self::AdjustmentListener | Self::WindowListener | Self::WindowFocusListener | Self::WindowStateListener | Self::ItemListener | Self::ActionListener => &[Builtin::Beans(super::beans::Class::EventListener)],
            Self::LayoutManager2 => &[Builtin::Desktop(Self::LayoutManager)],
            Self::CardLayout | Self::GridBagLayout | Self::BorderLayout => &[Builtin::Desktop(Self::LayoutManager2), Builtin::Serializable],
            Self::GridBagConstraints => &[Builtin::Cloneable, Builtin::Serializable],
            Self::FlowLayout | Self::GridLayout => &[Builtin::Desktop(Self::LayoutManager), Builtin::Serializable],
            Self::TiffField | Self::TiffDirectory => &[Builtin::Cloneable],
            Self::ReaderIterator | Self::WriterIterator | Self::TranscoderIterator => {
                &[Builtin::Collections(super::collections::Class::Iterator)]
            }
            Self::FlatteningPathIterator | Self::ArcIterator | Self::RoundIterator | Self::EllipseIterator | Self::QuadIterator | Self::CubicIterator | Self::LineIterator | Self::PolygonIterator | Self::PathCursor => &[Builtin::Desktop(Self::PathIterator)],
            Self::ClipShape => &[Builtin::Desktop(Self::Shape)],
            Self::FontMetrics => &[Builtin::Serializable],
            Self::Polygon => &[Builtin::Desktop(Self::Shape), Builtin::Serializable],
            Self::MediaTracker => &[Builtin::Serializable],
            Self::MediaEntry => &[Builtin::Desktop(Self::ImageObserver), Builtin::Serializable],
            Self::BasicStroke => &[Builtin::Desktop(Self::Stroke)],
            Self::AlphaComposite | Self::XorComposite => &[Builtin::Desktop(Self::Composite)],
            Self::AlphaContext => &[Builtin::Desktop(Self::CompositeContext)],
            Self::RenderingHints => &[
                Builtin::Collections(super::collections::Class::Map),
                Builtin::Cloneable,
            ],
            Self::TextLayout | Self::TextMeasurer | Self::FontLineMetrics | Self::GlyphVector => &[Builtin::Cloneable],
            Self::AffineTransform | Self::Insets => &[Builtin::Cloneable, Builtin::Serializable],
            Self::Font
            | Self::GraphicsConfigTemplate
            | Self::NumericShaper
            | Self::TransformAttribute
            | Self::Point
            | Self::Dimension
            | Self::Point2DFloat
            | Self::Point2DDouble
            | Self::RoundFloat
            | Self::PathFloat
            | Self::PathDouble
            | Self::ArcFloat
            | Self::ArcDouble
            | Self::RoundDouble
            | Self::EllipseFloat
            | Self::EllipseDouble
            | Self::QuadFloat
            | Self::QuadDouble
            | Self::CubicFloat
            | Self::CubicDouble
            | Self::LineFloat
            | Self::LineDouble
            | Self::RectangleFloat
            | Self::RectangleDouble
            | Self::Rectangle => &[Builtin::Serializable],
            Self::Point2D | Self::Dimension2D => &[Builtin::Cloneable],
            Self::QuadCurve2D | Self::CubicCurve2D | Self::Line2D | Self::Area | Self::Path2D | Self::RectangularShape => &[Builtin::Desktop(Self::Shape), Builtin::Cloneable],
            Self::TiffRenderedImage | Self::WritableRenderedImage => &[Builtin::Desktop(Self::RenderedImage)],
            Self::BufferCapabilities | Self::ImageCapabilities => &[Builtin::Cloneable],
            Self::VolatileImage | Self::ColorModel => &[Builtin::Desktop(Self::Transparency)],
            Self::Color => &[Builtin::Desktop(Self::Paint), Builtin::Serializable],
            Self::SystemColor => &[Builtin::Serializable],
            Self::MultipleGradientPaint | Self::GradientPaint | Self::TexturePaint => &[Builtin::Desktop(Self::Paint)],
            Self::MultiContext | Self::GradientContext | Self::TextureContext | Self::ColorPaintContext => &[Builtin::Desktop(Self::PaintContext)],
            Self::Paint => &[Builtin::Desktop(Self::Transparency)],
            Self::AbstractMultiResolutionImage => &[Builtin::Desktop(Self::MultiResolutionImage)],
            Self::AffineTransformOp | Self::ConvolveOp | Self::ColorConvertOp | Self::RescaleOp | Self::LookupOp => &[Builtin::Desktop(Self::BufferedImageOp), Builtin::Desktop(Self::RasterOp)],
            Self::BandCombineOp => &[Builtin::Desktop(Self::RasterOp)],
            Self::JobAttributes => &[Builtin::Cloneable],
            Self::Kernel => &[Builtin::Cloneable],
            Self::ColorSpace | Self::IccProfile => &[Builtin::Serializable],
            Self::BufferedImage => &[
                Builtin::Desktop(Self::WritableRenderedImage),
                Builtin::Desktop(Self::Transparency),
            ],
            _ => &[],
        }
    }

    pub fn is_interface(self) -> bool {
        self.access() & INTERFACE != 0
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Constructor,
    EndPrintJob,
    SolidDispose,
    SolidPaint,
    SolidModel,
    SolidRaster,
    Headless(bool),
    Environment,
    CheckHeadless,

    Message,
    TiffDir(tiff::directory::Method),
    Tiff(Class, tiff::Method),
    Affine(affine::Method),
    FontOp(Class, font::Method),
    LayoutOp(Class, layout::Method),
    Jpeg(jpeg::Method),
    ImageIoOp(image_io::Method),
    Params(image_params::Method),
    Image(image::Method),
    Graphics(graphics::Method),
    Clip(graphics::clip::Method),
    PathOp(Class, path2d::Method),
    Surface(volatile::Method),
    ImageOp(image_op::Method),
    Arc(arc::Method),
    Curve(curve::Method),
    Line(line::Method),
    Rectangle(rectangle::Method),
    Polygon(polygon::Method),
    Tracker(tracker::Method),
    Job(job::Method),
    Widget(widgets::Method),
    Point(Class, point::Method),
    Metrics(metrics::Method),
    ToolkitOp(toolkit::Method),
    Stroke(stroke::Method),
    PaintOp(paint::Method),
    NumericOp(numeric::Method),
    GradientOp(gradient::Method),
    Alpha(alpha::Method),
    Tile(image::tiles::Method),
    Page(attributes::Method),
    Color(color::Method),
    ColorSpace(color_space::Method),
    Buffer(Class, data_buffer::Method),
    ColorModel(Class, image::color_model::Method),
    Raster(Class, image::raster::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Toolkit, "getColorModel", "()Ljava/awt/image/ColorModel;") => Self::Abstract,
        (Toolkit, "getScreenSize", "()Ljava/awt/Dimension;") => Self::Abstract,
        (Toolkit, "getScreenResolution", "()I") => Self::Abstract,
        (Toolkit, "getFontList", "()[Ljava/lang/String;") => Self::Abstract,
        (Toolkit, "getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;") => Self::Abstract,
        (Toolkit, "createImage" | "getImage", "(Ljava/lang/String;)Ljava/awt/Image;" | "(Ljava/net/URL;)Ljava/awt/Image;") => Self::Abstract,
        (Toolkit, "createImage", "(Ljava/awt/image/ImageProducer;)Ljava/awt/Image;" | "([BII)Ljava/awt/Image;") => Self::Abstract,
        (Toolkit, "prepareImage", "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z") => Self::Abstract,
        (Toolkit, "checkImage", "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)I") => Self::Abstract,
        (PrintJob, "<init>", "()V") => Self::Constructor,
        (PrintJob, "getGraphics", "()Ljava/awt/Graphics;") => Self::Abstract,
        (PrintJob, "getPageDimension", "()Ljava/awt/Dimension;") => Self::Abstract,
        (PrintJob, "getPageResolution", "()I") => Self::Abstract,
        (PrintJob, "lastPageFirst", "()Z") => Self::Abstract,
        (PrintJob, "end", "()V") => Self::Abstract,
        (PrintJob, "finalize", "()V") => Self::EndPrintJob,
        (PrintGraphics, "getPrintJob", "()Ljava/awt/PrintJob;") => Self::Abstract,
        (MultipleMaster, "getNumDesignAxes", "()I") => Self::Abstract,
        (MultipleMaster, "getDesignAxisRanges" | "getDesignAxisDefaults", "()[F") => Self::Abstract,
        (MultipleMaster, "getDesignAxisNames", "()[Ljava/lang/String;") => Self::Abstract,
        (MultipleMaster, "deriveMMFont", "([F)Ljava/awt/Font;" | "([FFFFF)Ljava/awt/Font;") => Self::Abstract,
        (OpenType, "getVersion", "()I") => Self::Abstract,
        (OpenType, "getFontTable", "(I)[B" | "(Ljava/lang/String;)[B" | "(III)[B" | "(Ljava/lang/String;II)[B") => Self::Abstract,
        (OpenType, "getFontTableSize", "(I)I" | "(Ljava/lang/String;)I") => Self::Abstract,
        (Composite, "createContext", "(Ljava/awt/image/ColorModel;Ljava/awt/image/ColorModel;Ljava/awt/RenderingHints;)Ljava/awt/CompositeContext;") => Self::Abstract,
        (CompositeContext, "compose", "(Ljava/awt/image/Raster;Ljava/awt/image/Raster;Ljava/awt/image/WritableRaster;)V") => Self::Abstract,
        (CompositeContext | PaintContext, "dispose", "()V") => Self::Abstract,
        (PaintContext, "getColorModel", "()Ljava/awt/image/ColorModel;") => Self::Abstract,
        (PaintContext, "getRaster", "(IIII)Ljava/awt/image/Raster;") => Self::Abstract,
        (Paint, "createContext", PAINT_CONTEXT) => Self::Abstract,
        (Color, "createContext", PAINT_CONTEXT) => Self::SolidPaint,
        (MultiContext | GradientContext | TextureContext | ColorPaintContext, "getColorModel", "()Ljava/awt/image/ColorModel;") => Self::SolidModel,
        (ColorPaintContext, "getRaster", "(IIII)Ljava/awt/image/Raster;") => Self::SolidRaster,
        (MultiContext | GradientContext | TextureContext | ColorPaintContext, "dispose", "()V") => Self::SolidDispose,
        (GraphicsEnvironment | GraphicsDevice | Point2D | Dimension2D | RoundRectangle2D | Ellipse2D | QuadCurve2D | CubicCurve2D | Line2D | Rectangle2D | RectangularShape | Image, "<init>", "()V") => Self::Constructor,
        (GraphicsEnvironment, "getLocalGraphicsEnvironment", "()Ljava/awt/GraphicsEnvironment;") => Self::Environment,
        (GraphicsEnvironment, "isHeadless", "()Z") => Self::Headless(true),
        (GraphicsEnvironment, "isHeadlessInstance", "()Z") => Self::Headless(false),
        (GraphicsEnvironment, "checkHeadless", "()V") => Self::CheckHeadless,
        (GraphicsEnvironment, "getScreenDevices", "()[Ljava/awt/GraphicsDevice;") => Self::Abstract,
        (GraphicsEnvironment, "getDefaultScreenDevice", "()Ljava/awt/GraphicsDevice;") => Self::Abstract,
        (HeadlessException, "getMessage", STRING) => Self::Message,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| {
                layout::Method::operation(class, name, descriptor).map(|m| Self::LayoutOp(class, m))
            })
            .or_else(|| {
                font::Method::operation(class, name, descriptor).map(|m| Self::FontOp(class, m))
            })
            .or_else(|| {
                tiff::Method::operation(class, name, descriptor).map(|m| Self::Tiff(class, m))
            })
            .or_else(|| {
                tiff::directory::Method::operation(class, name, descriptor).map(Self::TiffDir)
            })
            .or_else(|| affine::Method::operation(class, name, descriptor).map(Self::Affine))
            .or_else(|| jpeg::Method::operation(class, name, descriptor).map(Self::Jpeg))
            .or_else(|| image_params::Method::operation(class, name, descriptor).map(Self::Params))
            .or_else(|| image_io::Method::operation(class, name, descriptor).map(Self::ImageIoOp))
            .or_else(|| data_buffer::Method::operation(class, name, descriptor).map(|m| Self::Buffer(class, m)))
            .or_else(|| image::Method::operation(class, name, descriptor).map(Self::Image))
            .or_else(|| graphics::Method::operation(class, name, descriptor).map(Self::Graphics))
            .or_else(|| graphics::clip::Method::operation(class, name, descriptor).map(Self::Clip))
            .or_else(|| job::Method::operation(class, name, descriptor).map(Self::Job))
            .or_else(|| widgets::multicast::operation(class, name, descriptor).map(Self::Widget))
            .or_else(|| widgets::Method::operation(class, name, descriptor).map(Self::Widget))
            .or_else(|| path2d::Method::operation(class, name, descriptor).map(|method| Self::PathOp(class,method)))
            .or_else(|| volatile::Method::operation(class, name, descriptor).map(Self::Surface))
            .or_else(|| image_op::Method::operation(class, name, descriptor).map(Self::ImageOp))
            .or_else(|| arc::Method::operation(class, name, descriptor).map(Self::Arc))
            .or_else(|| curve::Method::operation(class, name, descriptor).map(Self::Curve))
            .or_else(|| line::Method::operation(class, name, descriptor).map(Self::Line))
            .or_else(|| numeric::Method::operation(class, name, descriptor).map(Self::NumericOp))
            .or_else(|| gradient::Method::operation(class, name, descriptor).map(Self::GradientOp))
            .or_else(|| paint::Method::operation(class, name, descriptor).map(Self::PaintOp))
            .or_else(|| metrics::Method::operation(class, name, descriptor).map(Self::Metrics))
            .or_else(|| toolkit::Method::operation(class, name, descriptor).map(Self::ToolkitOp))
            .or_else(|| stroke::Method::operation(class, name, descriptor).map(Self::Stroke))
            .or_else(|| alpha::Method::operation(class, name, descriptor).map(Self::Alpha))
            .or_else(|| rectangle::Method::operation(class, name, descriptor).map(Self::Rectangle))
            .or_else(|| polygon::Method::operation(class, name, descriptor).map(Self::Polygon))
            .or_else(|| tracker::Method::operation(class, name, descriptor).map(Self::Tracker))
            .or_else(|| {
                point::Method::operation(class, name, descriptor)
                    .map(|method| Self::Point(class, method))
            })
            .or_else(|| image::tiles::Method::operation(class, name, descriptor).map(Self::Tile))
            .or_else(|| attributes::Method::operation(class, name, descriptor).map(Self::Page))
            .or_else(|| color::Method::operation(class, name, descriptor).map(Self::Color))
            .or_else(|| {
                color_space::Method::operation(class, name, descriptor).map(Self::ColorSpace)
            })
            .or_else(|| {
                image::color_model::Method::operation(class, name, descriptor)
                    .map(|method| Self::ColorModel(class, method))
            })
            .or_else(|| {
                image::raster::Method::operation(class, name, descriptor)
                    .map(|method| Self::Raster(class, method))
            })
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(affine::Method::operation_signatures(class))
            .chain(font::Method::operation_signatures(class))
            .chain(layout::Method::operation_signatures(class))
            .chain(jpeg::Method::operation_signatures(class))
            .chain(image_params::Method::operation_signatures(class))
            .chain(image_io::Method::operation_signatures(class))
            .chain(tiff::directory_signatures(class))
            .chain(tiff::Method::operation_signatures(class))
            .chain(data_buffer::Method::operation_signatures(class))
            .chain(image::Method::operation_signatures(class))
            .chain(graphics::Method::operation_signatures(class))
            .chain(graphics::clip_signatures(class))
            .chain(path2d::Method::operation_signatures(class))
            .chain(volatile::Method::operation_signatures(class))
            .chain(image_op::Method::operation_signatures(class))
            .chain(arc::Method::operation_signatures(class))
            .chain(curve::Method::operation_signatures(class))
            .chain(line::Method::operation_signatures(class))
            .chain(rectangle::Method::operation_signatures(class))
            .chain(polygon::Method::operation_signatures(class))
            .chain(tracker::Method::operation_signatures(class))
            .chain(job::Method::operation_signatures(class))
            .chain(widgets::multicast::signatures(class))
            .chain(widgets::Method::operation_signatures(class))
            .chain(point::Method::operation_signatures(class))
            .chain(numeric::Method::operation_signatures(class))
            .chain(gradient::Method::operation_signatures(class))
            .chain(paint::Method::operation_signatures(class))
            .chain(metrics::Method::operation_signatures(class))
            .chain(toolkit::Method::operation_signatures(class))
            .chain(stroke::Method::operation_signatures(class))
            .chain(alpha::Method::operation_signatures(class))
            .chain(image::tile_signatures(class))
            .chain(attributes::Method::operation_signatures(class))
            .chain(color::Method::operation_signatures(class))
            .chain(color_space::Method::operation_signatures(class))
            .chain(image::color_model_signatures(class))
            .chain(image::raster_signatures(class))
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Constructor => PROTECTED,
            Self::CheckHeadless => STATIC,
            Self::Headless(true) | Self::Environment => PUBLIC | STATIC,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::TiffDir(m) => m.access(),
            Self::Tiff(_, m) => m.access(),
            Self::Affine(m) => m.access(),
            Self::FontOp(owner, m) => m.access(owner),
            Self::LayoutOp(_, m) => m.access(),
            Self::ImageIoOp(method) => method.access(),
            Self::Params(m) => m.access(),
            Self::Buffer(_, method) => method.access(),
            Self::Image(method) => method.access(),
            Self::Graphics(method) => method.access(),
            Self::Clip(method) => method.access(),
            Self::PathOp(Area, _) => PUBLIC,
            Self::PathOp(_, method) => method.access(),
            Self::Surface(method) => method.access(),
            Self::ImageOp(method) => method.access(),
            Self::Arc(method) => method.access(),
            Self::Curve(method) => method.access(),
            Self::Line(method) => method.access(),
            Self::Rectangle(method) => method.access(),
            Self::Widget(method) => method.access(),
            Self::Point(_, method) => method.access(),
            Self::Metrics(method) => method.access(),
            Self::NumericOp(method) => method.access(),
            Self::GradientOp(method) => method.access(),
            Self::ToolkitOp(method) => method.access(),
            Self::Stroke(method) => method.access(),
            Self::Alpha(method) => method.access(),
            Self::Tile(method) => method.access(),
            Self::Color(method) => method.access(),
            Self::ColorSpace(method) => method.access(),
            Self::ColorModel(class, method) => method.access(class),
            Self::Raster(class, method) => method.access(class),
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<super::Body> {
        if matches!(self,Self::Constructor) && linker.classes.builtin(class)==Some(Builtin::Desktop(Image))
            || matches!(self,Self::Surface(volatile::Method::Init)) {
            priority::initialize(0,linker,&mut code);
        }
        let locals = match self {
            Self::Abstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::Constructor | Self::SolidDispose => Vec::new(),
            Self::EndPrintJob => {
                code.extend([W::LocalGet(0), W::Call(virtual_call(Builtin::Desktop(PrintJob), "end", "()V", linker)?)]);
                Vec::new()
            }
            Self::SolidPaint => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(color::CLASS, "getRGB", "()I", linker)?),
                    W::StructNew(linker.builtin_instance(Builtin::Desktop(ColorPaintContext))),
                ]);
                Vec::new()
            }
            Self::SolidModel | Self::SolidRaster => {
                color::solid_context(class, matches!(self, Self::SolidRaster), linker, &mut code)?
            }
            Self::Headless(static_method) => {
                headless_status(class, if static_method { 0 } else { 1 }, linker, &mut code)?;
                code.extend([W::I32Const(0), W::I32Ne]);
                vec![PAYLOAD]
            }
            Self::Environment => environment(class, linker, &mut code)?,
            Self::CheckHeadless => {
                headless_status(class, 0, linker, &mut code)?;
                code.push(W::If(BlockType::Empty));
                code.extend(exceptions::throw_new(linker.exception(HEADLESS)));
                code.push(W::End);
                vec![PAYLOAD]
            }
            Self::Message => message(class, linker, &mut code)?,
            Self::TiffDir(m) => m.emit(class, linker, &mut code)?,
            Self::Tiff(owner, m) => m.emit(owner, class, linker, &mut code)?,
            Self::Affine(m) => m.emit(class, linker, &mut code)?,
            Self::FontOp(owner, m) => m.emit(owner, class, linker, &mut code)?,
            Self::LayoutOp(owner, m) => m.emit(owner, class, linker, &mut code)?,
            Self::Jpeg(m) => m.emit(class, linker, &mut code)?,
            Self::Params(m) => m.emit(class, linker, &mut code)?,
            Self::ImageIoOp(method) => method.emit(class, linker, &mut code)?,
            Self::Buffer(owner, method) => method.emit(owner, class, linker, &mut code)?,
            Self::Image(method) => method.emit(class, linker, &mut code)?,
            Self::Graphics(method) => method.emit(class, linker, &mut code)?,
            Self::Clip(method) => method.emit(class, linker, &mut code)?,
            Self::PathOp(_, method) => method.emit(class, linker, &mut code)?,
            Self::Surface(method) => method.emit(class, linker, &mut code)?,
            Self::ImageOp(method) => method.emit(class, linker, &mut code)?,
            Self::Arc(method) => method.emit(class, linker, &mut code)?,
            Self::Curve(method) => method.emit(class, linker, &mut code)?,
            Self::Line(method) => method.emit(class, linker, &mut code)?,
            Self::Rectangle(method) => method.emit(class, linker, &mut code)?,
            Self::Polygon(method) => method.emit(class, linker, &mut code)?,
            Self::Tracker(method) => method.emit(class, linker, &mut code)?,
            Self::Job(method) => method.emit(class, linker, &mut code)?,
            Self::Widget(method) => method.emit(class, linker, &mut code)?,
            Self::Point(owner, method) => method.emit(owner, class, linker, &mut code)?,
            Self::NumericOp(method) => method.emit(class, linker, &mut code)?,
            Self::GradientOp(method) => method.emit(class, linker, &mut code)?,
            Self::PaintOp(method) => method.emit(class, linker, &mut code)?,
            Self::Metrics(method) => method.emit(class, linker, &mut code)?,
            Self::ToolkitOp(method) => method.emit(class, linker, &mut code)?,
            Self::Stroke(method) => method.emit(class, linker, &mut code)?,
            Self::Alpha(method) => method.emit(class, linker, &mut code)?,
            Self::Tile(method) => method.emit(class, linker, &mut code)?,
            Self::Page(method) => method.emit(class, linker, &mut code)?,
            Self::Color(method) => method.emit(class, linker, &mut code)?,
            Self::ColorSpace(method) => method.emit(class, linker, &mut code)?,
            Self::ColorModel(owner, method) => method.emit(class, owner, linker, &mut code)?,
            Self::Raster(_, method) => method.emit(class, linker, &mut code)?,
        };
        code.push(W::End);
        priority::resolve(linker, &mut code);
        Ok(super::Body::new(locals, code))
    }
}

fn headless_status<R: Read + Seek>(
    caller: u32,
    temporary: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let cache = linker.object_constant(ENVIRONMENT, "headlessState").index;
    let property = static_call(
        caller,
        Builtin::System,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let matches = virtual_call(
        Builtin::String,
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        literal("java.awt.headless", linker),
        W::Call(property),
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(DEFAULT_HEADLESS),
        W::Else,
        literal("true", linker),
        W::LocalGet(temporary),
        W::Call(matches),
        W::End,
        W::RefI31,
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        W::RefCastNonNull(HeapType::I31),
        W::I31GetU,
    ]);
    Ok(())
}

fn environment<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    headless_status(caller, 0, linker, code)?;
    // The same module can run headless or serve a browser session.
    // Probe the active display without consuming input or sending a frame.
    use crate::wasm::{archive_runtime::Import, bytecode::arrays::ARRAY_HEAP};
    code.extend([W::I32Eqz, W::If(BlockType::Empty),
        W::RefNull(ARRAY_HEAP), W::RefNull(ARRAY_HEAP), W::RefNull(ARRAY_HEAP),
        W::Call(linker.import(Import::BrowserExchange)), W::I32Const(0), W::I32LtS,
        W::If(BlockType::Empty)]);
    let getenv = static_call(
        caller,
        Builtin::System,
        "getenv",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        literal("Can't connect to X11 window server using '", linker),
        literal("DISPLAY", linker),
        W::Call(getenv),
        W::LocalTee(0),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        literal(":0.0", linker),
        W::Else,
        W::LocalGet(0),
        W::End,
        literal("' as the value of the DISPLAY variable.", linker),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(0),
    ]);
    exceptions::throw_new_with_message(linker.exception(AWT_ERROR), W::LocalGet(0), code);
    code.extend([W::End, W::End]);

    let instance = linker.builtin_instance(Builtin::Desktop(Class::HeadlessEnvironment));
    let cache = linker
        .object_constant(ENVIRONMENT, "localGraphicsEnvironment")
        .index;
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(instance),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(vec![PAYLOAD])
}

fn message<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let throwable = linker.builtin_instance(Builtin::Throwable);
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(throwable)),
        W::StructGet {
            struct_type_index: throwable,
            field_index: DETAIL_FIELD,
        },
        W::LocalSet(1),
    ]);
    headless_status(caller, 2, linker, code)?;
    code.extend([
        W::I32Const(NO_MESSAGE),
        W::I32LeU,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    let reason = if linker.classes.target_release() < 17 {
        "\nNo X11 DISPLAY variable was set, but this program performed an operation which requires it."
    } else {
        "\nNo X11 DISPLAY variable was set,\nor no headful library support was found,\nbut this program performed an operation which requires it."
    };
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        literal(reason, linker),
        W::Return,
        W::End,
        W::LocalGet(1),
        literal(reason, linker),
        W::Call(linker.concatenate_strings(2)),
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn literal<R: Read + Seek>(text: &str, linker: &mut Linker<R>) -> W<'static> {
    W::Call(
        linker
            .string_literal(&text.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}
