//! AWT objects live in the server's WasmGC instance. Only presentation data
//! and component IDs cross the WebSocket boundary.
use super::*;
use crate::wasm::bytecode::{
    NIL, Value, beans, boxing::Primitive,
    documents::{cast, field, virtual_call_from},
};
pub(in crate::wasm::bytecode) mod bag;
mod canvas;
mod icons;
pub(in crate::wasm::bytecode) mod repaint;
mod painting;
pub(super) mod strategy;
pub(in crate::wasm::bytecode) use canvas::paintable;
mod controls;
mod editor;
use editor::Op as Edit;
mod container;
use container::{Op as Tree, MOVE, DETACH};
mod display;
mod event_queue;
mod events;
mod hierarchy;
pub(super) mod multicast;
mod input;
mod routing;
mod observers;
use observers::Op as Observer;
pub(in crate::wasm::bytecode) mod legacy;
mod ime;
use ime::Op as Ime;
mod style;
use style::Op as Style;
pub(in crate::wasm::bytecode) mod drag;
use drag::Op as Drag;
pub(in crate::wasm::bytecode) mod transfer;
use transfer::Op as Transfer;
mod shortcut;
mod keys;
use keys::Op as Keys;
use input::Op as Input;
mod focus;
mod key_dispatch;
use key_dispatch::Op as Dispatch;
use focus::Op as Focus;
mod frame;
use frame::Op as FrameOp;
pub(in crate::wasm::bytecode) mod access;
use events::Op as EventOp;
mod options;
use controls::Operation as Control;
use options::Operation as Options;
const BASE: u32 = FIELDS.len() as u32;
mod geometry;
mod sizing;
mod custom;
mod validation;
mod layout;
pub(in crate::wasm::bytecode) mod stream;
pub(in crate::wasm::bytecode) mod layout_stream;
mod border;
mod card;
mod measurement;
mod menu;
pub(super) mod scroll;
mod window;
mod property;
use property::Op as Property;
pub(in crate::wasm::bytecode) use display::Display;
#[cfg(feature = "swing")]
pub(in crate::wasm::bytecode) use display::HeadlessEvents;
use geometry::Operation as Geo;
pub(in crate::wasm::bytecode) use layout::init_panel;
use scroll::Operation as Scroll;

const COMPONENT: Builtin = Builtin::Desktop(Component);
pub(in crate::wasm::bytecode) const ACTIVE: u32 = FIELDS.len() as u32 + 1;
const APPLET: Builtin = Builtin::Beans(beans::Class::Applet);
const LINK: Builtin = Builtin::Desktop(ActionLink);
const WINDOW_EVENT: &str = "(Ljava/awt/event/WindowEvent;)V";
const ACTION: &str = "(Ljava/awt/event/ActionEvent;)V";
const TEXT: u32 = 0;
const PARENT: u32 = 1;
const FIRST: u32 = 2;
const LAST: u32 = 3;
const NEXT: u32 = 4;
const LISTENERS: u32 = 5;
const COMMAND: u32 = 6;
pub(super) const ID: u32 = 7;
const X: u32 = 8;
const Y: u32 = 9;
const WIDTH: u32 = 10;
const HEIGHT: u32 = 11;
const HIDDEN: u32 = 12;
const DISABLED: u32 = 13;
const LAYOUT: u32 = 14;
pub(in crate::wasm::bytecode) const CONTEXT: u32 = 15;
const CHECKED: u32 = 16;
const COLUMNS: u32 = 17;
const COUNT: u32 = 19;
const BAR: u32 = 20;
const POPUP: u32 = 21;
const ITEMS: u32 = 22;
const SHORTCUT: u32 = 23;
const POSITIONED: u32 = 24;
const CARD_NAME: u32 = 25;
const MEASURED: u32 = 26;
const PREFERRED: u32 = 27;
const MINIMUM: u32 = 28;
const ORIENTATION: u32 = 29;
const WHEEL: u32 = 30;
const FONT: u32 = 31;
const NAME: u32 = 71;
const NAME_SET: u32 = 72;
const MAXIMUM: u32 = 73;
const LAYOUT_VALID: u32 = 74;
const IGNORE_REPAINT: u32 = 75;
pub(super) const GRAPHICS_CONFIG: u32 = 76;
const SCREEN_OFFSET: u32 = 77;
const STRATEGY: u32 = 18;
const MENU: Builtin = Builtin::Desktop(MenuComponent);
const ITEM: &str = "(Ljava/awt/event/ItemEvent;)V";
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD, // layout
    PAYLOAD, // accessible context
    ValType::I32,
    ValType::I32,
    PAYLOAD,      // buffer strategy
    ValType::I32, // number of children
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32, // explicit location
    PAYLOAD,      // card name
    PAYLOAD,      // measured rectangle, independent of requested CSS size
    PAYLOAD,      // preferred dimension
    PAYLOAD,      // minimum dimension
    PAYLOAD,      // orientation
    PAYLOAD,      // mouse wheel listeners
    PAYLOAD,      // font
    PAYLOAD,      // last painted ARGB pixels
    ValType::I32, // display pass
    ValType::I32, // surface width
    ValType::I32, // surface height
    ValType::I32, // invalidation mode
    ValType::I32, // clip x
    ValType::I32, // clip y
    ValType::I32, // clip width
    ValType::I32, // clip height
    ValType::I64, // repaint deadline in monotonic milliseconds
    PAYLOAD, // component listeners
    ValType::I32, // pending layout notifications
    PAYLOAD, // container listeners
    PAYLOAD, // focus listeners
    ValType::I32, // focusability (0 default, 1 yes, 2 no)
    PAYLOAD, // traversal policy
    ValType::I32, // focus cycle root
    ValType::I32, // traversal policy provider
    PAYLOAD, // mouse listeners
    PAYLOAD, // motion listeners
    PAYLOAD, // key listeners
    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, // focus traversal key sets
    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, // serialized bindings
    PAYLOAD, // drag recognizer
    PAYLOAD, // drop target
    PAYLOAD, // cursor
    PAYLOAD, // foreground
    PAYLOAD, // background
    PAYLOAD, // input method listeners
    ValType::I32, // input methods disabled
    PAYLOAD, // input context on a display root
    PAYLOAD, // text input requests
    PAYLOAD, // property change support
    PAYLOAD, // component or menu name
    ValType::I32, // name explicitly assigned (including null)
    PAYLOAD, // maximum size
    ValType::I32, // application layout up to date
    ValType::I32, // ignore native repaint events
    PAYLOAD, // explicit graphics configuration
    ValType::I32, ValType::I32, // local origin relative to the parent border
    PAYLOAD, PAYLOAD, // hierarchy and hierarchy bounds listeners
    ValType::I32, // component peer is installed
    ValType::I64, // explicitly enabled AWT event masks
    ValType::I32, // use the listener-based event model
    ValType::I32, // pending move or resize during virtual setBounds
    PAYLOAD, // explicit component locale
    ValType::I32, // component validation state
    ValType::I32, // suppress child painting for print and HTML layers
    PAYLOAD, // live ARGB pixels shared by Component.getGraphics contexts
    ValType::I32, // focus traversal keys disabled
    PAYLOAD, // most recent pointer event while inside this component
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    OrientationBit(i32),
    Init(bool, bool),
    TextInit(bool),
    Edit(Edit),
    Click,
    CheckInit,
    Accessible(&'static str),
    Empty,
    Abstract,
    Tree(Tree),
    Listen(u32),
    MenuOp(menu::Operation),
    Shortcut(shortcut::Op),
    Flow(u32),
    Grid(u32),
    GridAxis(u32),
    Card(card::Op),
    LayoutString,
    Bag(bag::Operation),
    WindowOp(window::Operation),
    Icons(icons::Op),
    Strategy(strategy::Op),
    Property(Property),
    LayoutSize(bool),
    LayoutBounds,
    Border(border::Op),
    Baseline,
    ResizeBehavior,
    WidgetEnum(Class, bool),
    Insets(bool),
    Set(u32, u32),
    Get(u32),
    Geometry(Geo),
    Scroll(Scroll),
    Control(Control),
    Options(Options),
    Synchronize,
    DoLayout,
    Layout,
    Invalidate,
    Validation(validation::Op),
    Repaint(repaint::Op),
    GetGraphics,
    Painting(painting::Op),
    Units,
    Transfer(Transfer),
    Drag(Drag),
    Style(Style),
    Input(Input),
    Route(routing::Op),
    Observer(Observer),
    Legacy(legacy::Op),
    Ime(Ime),
    Keys(Keys),
    Later,
    InvokeAndWait,
    DispatchThread,
    EventContext(bool),
    Measure(measurement::Query),
    Constant(i32),
    Focus(Focus),
    Dispatch(Dispatch),
    Event(EventOp),
    Multi(multicast::Op),
    Hierarchy,
    Peer(bool),
    Lightweight,
    Opaque(bool),
    Enabled(Class, Option<bool>, bool),
    Listeners(bool),
    FrameOp(FrameOp),
    Flag(u32, bool),
    ActionCommand,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode::desktop) fn] class, name, descriptor => Self;
        (AwtCursor, "<init>", "(I)V") => Self::Drag(Drag::Cursor(0)),
        (AwtCursor, "getDefaultCursor", "()Ljava/awt/Cursor;") => Self::Drag(Drag::Cursor(1)),
        (AwtCursor, "getPredefinedCursor", "(I)Ljava/awt/Cursor;") => Self::Drag(Drag::Cursor(2)),
        (AwtCursor, "getName", STRING) => Self::Get(1),
        (AwtCursor, "getType", "()I") => Self::Get(0),
        (Component, "setCursor", "(Ljava/awt/Cursor;)V") => Self::Set(drag::CURSOR,1),
        (Component, "getCursor", "()Ljava/awt/Cursor;") => Self::Drag(Drag::Inherited),
        (Component, "isCursorSet", "()Z") => Self::Drag(Drag::CursorSet),
        (Component, "getDropTarget", "()Ljava/awt/dnd/DropTarget;") => Self::Get(drag::TARGET),
        (Component, "setDropTarget", "(Ljava/awt/dnd/DropTarget;)V") => Self::Drag(Drag::Attach(true)),
        (DragSource, "<init>", "()V") => Self::Drag(Drag::Source(false)),
        (DragSource, "getDefaultDragSource", "()Ljava/awt/dnd/DragSource;") => Self::Drag(Drag::Source(true)),
        (DragSource, "isDragImageSupported", "()Z") => Self::Drag(Drag::Images),
        (DragSource, "createDefaultDragGestureRecognizer", "(Ljava/awt/Component;ILjava/awt/dnd/DragGestureListener;)Ljava/awt/dnd/DragGestureRecognizer;") => Self::Drag(Drag::Recognizer),
        (DragGestureListener, "dragGestureRecognized", "(Ljava/awt/dnd/DragGestureEvent;)V") => Self::Abstract,
        (DragGestureRecognizer, "getComponent", "()Ljava/awt/Component;") => Self::Get(1),
        (DragGestureRecognizer, "getDragSource", "()Ljava/awt/dnd/DragSource;") => Self::Get(0),
        (DragGestureRecognizer, "getSourceActions", "()I") => Self::Get(2),
        (DragGestureRecognizer, "setSourceActions", "(I)V") => Self::Set(2,1),
        (DragGestureRecognizer, "setComponent", "(Ljava/awt/Component;)V") => Self::Drag(Drag::Move),
        (DragGestureEvent, "getSourceAsDragGestureRecognizer", "()Ljava/awt/dnd/DragGestureRecognizer;") => Self::Get(0),
        (DragGestureEvent, "getDragOrigin", "()Ljava/awt/Point;") => Self::Get(1),
        (DragGestureEvent, "getDragAction", "()I") => Self::Get(2),
        (DragGestureEvent, "getTriggerEvent", "()Ljava/awt/event/InputEvent;") => Self::Get(3),
        (DragGestureEvent, "getComponent", "()Ljava/awt/Component;") => Self::Drag(Drag::Gesture(1)),
        (DragGestureEvent, "getDragSource", "()Ljava/awt/dnd/DragSource;") => Self::Drag(Drag::Gesture(0)),
        (DragGestureEvent, "startDrag", "(Ljava/awt/Cursor;Ljava/awt/datatransfer/Transferable;)V") => Self::Drag(Drag::Start(false)),
        (DragGestureEvent, "startDrag", "(Ljava/awt/Cursor;Ljava/awt/datatransfer/Transferable;Ljava/awt/dnd/DragSourceListener;)V") => Self::Drag(Drag::Start(true)),
        (DragSourceContext, "getComponent", "()Ljava/awt/Component;") => Self::Drag(Drag::Context(1)),
        (DragSourceContext, "getDragSource", "()Ljava/awt/dnd/DragSource;") => Self::Drag(Drag::Context(0)),
        (DragSourceContext, "getSourceActions", "()I") => Self::Drag(Drag::Context(2)),
        (DragSourceContext, "getTrigger", "()Ljava/awt/dnd/DragGestureEvent;") => Self::Get(0),
        (DragSourceContext, "getTransferable", "()Ljava/awt/datatransfer/Transferable;") => Self::Get(1),
        (DragSourceContext, "getCursor", "()Ljava/awt/Cursor;") => Self::Get(3),
        (DragSourceContext, "setCursor", "(Ljava/awt/Cursor;)V") => Self::Set(3,1),
        (DragSourceAdapter | DropTargetAdapter, "<init>", "()V") => Self::Empty,
        (DragSourceListener, "dragDropEnd", "(Ljava/awt/dnd/DragSourceDropEvent;)V") => Self::Abstract,
        (DragSourceListener, "dragEnter" | "dragOver" | "dropActionChanged", "(Ljava/awt/dnd/DragSourceDragEvent;)V") => Self::Abstract,
        (DragSourceListener, "dragExit", "(Ljava/awt/dnd/DragSourceEvent;)V") => Self::Abstract,
        (DragSourceMotionListener, "dragMouseMoved", "(Ljava/awt/dnd/DragSourceDragEvent;)V") => Self::Abstract,
        (DragSourceAdapter, "dragDropEnd", "(Ljava/awt/dnd/DragSourceDropEvent;)V") => Self::Empty,
        (DragSourceAdapter, "dragEnter" | "dragOver" | "dropActionChanged" | "dragMouseMoved", "(Ljava/awt/dnd/DragSourceDragEvent;)V") => Self::Empty,
        (DragSourceAdapter, "dragExit", "(Ljava/awt/dnd/DragSourceEvent;)V") => Self::Empty,
        (DragSourceEvent, "getDragSourceContext", "()Ljava/awt/dnd/DragSourceContext;") => Self::Get(0),
        (DragSourceEvent, "getX", "()I") => Self::Get(1),
        (DragSourceEvent, "getY", "()I") => Self::Get(2),
        (DragSourceDropEvent, "getDropAction", "()I") => Self::Get(4),
        (DragSourceDropEvent, "getDropSuccess", "()Z") => Self::Get(5),
        (DropTarget, "<init>", "()V") => Self::Drag(Drag::Target(0)),
        (DropTarget, "<init>", "(Ljava/awt/Component;Ljava/awt/dnd/DropTargetListener;)V") => Self::Drag(Drag::Target(2)),
        (DropTarget, "<init>", "(Ljava/awt/Component;ILjava/awt/dnd/DropTargetListener;)V") => Self::Drag(Drag::Target(3)),
        (DropTarget, "<init>", "(Ljava/awt/Component;ILjava/awt/dnd/DropTargetListener;Z)V") => Self::Drag(Drag::Target(4)),
        (DropTarget, "getComponent", "()Ljava/awt/Component;") => Self::Get(0),
        (DropTarget, "setComponent", "(Ljava/awt/Component;)V") => Self::Drag(Drag::Attach(false)),
        (DropTarget, "getDefaultActions", "()I") => Self::Get(1),
        (DropTarget, "setDefaultActions", "(I)V") => Self::Set(1,1),
        (DropTarget, "setActive", "(Z)V") => Self::Set(3,1),
        (DropTarget, "isActive", "()Z") => Self::Get(3),
        (DropTarget, "getDropTargetContext", "()Ljava/awt/dnd/DropTargetContext;") => Self::Get(4),
        (DropTargetContext, "getDropTarget", "()Ljava/awt/dnd/DropTarget;") => Self::Get(0),
        (DropTargetContext, "getComponent", "()Ljava/awt/Component;") => Self::Drag(Drag::TargetOwner),
        (DropTargetListener, "dragEnter" | "dragOver" | "dropActionChanged", "(Ljava/awt/dnd/DropTargetDragEvent;)V") => Self::Abstract,
        (DropTargetListener, "dragExit", "(Ljava/awt/dnd/DropTargetEvent;)V") => Self::Abstract,
        (DropTargetListener, "drop", "(Ljava/awt/dnd/DropTargetDropEvent;)V") => Self::Abstract,
        (DropTargetAdapter, "dragEnter" | "dragOver" | "dropActionChanged", "(Ljava/awt/dnd/DropTargetDragEvent;)V") => Self::Empty,
        (DropTargetAdapter, "dragExit", "(Ljava/awt/dnd/DropTargetEvent;)V") => Self::Empty,
        (DropTarget, "dragEnter" | "dragOver" | "dropActionChanged", "(Ljava/awt/dnd/DropTargetDragEvent;)V") => Self::Drag(Drag::Forward(if name=="dragEnter"{2}else if name=="dragOver"{3}else{7})),
        (DropTarget, "dragExit", "(Ljava/awt/dnd/DropTargetEvent;)V") => Self::Drag(Drag::Forward(4)),
        (DropTarget, "drop", "(Ljava/awt/dnd/DropTargetDropEvent;)V") => Self::Drag(Drag::Forward(5)),
        (DropTargetEvent, "getDropTargetContext", "()Ljava/awt/dnd/DropTargetContext;") => Self::Get(1),
        (DropTargetDragEvent | DropTargetDropEvent, "getLocation", "()Ljava/awt/Point;") => Self::Get(2),
        (DropTargetDragEvent | DropTargetDropEvent, "getDropAction", "()I") => Self::Get(3),
        (DropTargetDragEvent | DropTargetDropEvent, "getSourceActions", "()I") => Self::Get(4),
        (DropTargetDragEvent | DropTargetDropEvent, "getTransferable", "()Ljava/awt/datatransfer/Transferable;") => Self::Get(5),
        (DropTargetDragEvent | DropTargetDropEvent, "getCurrentDataFlavors", "()[Ljava/awt/datatransfer/DataFlavor;") => Self::Drag(Drag::Flavors),
        (DropTargetDragEvent | DropTargetDropEvent, "isDataFlavorSupported", "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Drag(Drag::Supports),
        (DropTargetDropEvent, "isLocalTransfer", "()Z") => Self::Get(6),
        (DropTargetDropEvent, "acceptDrop", "(I)V") => Self::Drag(Drag::Accept(true)),
        (DropTargetDragEvent, "acceptDrag", "(I)V") => Self::Drag(Drag::Accept(false)),
        (DropTargetDropEvent, "rejectDrop", "()V") => Self::Drag(Drag::Reject),
        (DropTargetDragEvent, "rejectDrag", "()V") => Self::Drag(Drag::Reject),
        (DropTargetDropEvent, "dropComplete", "(Z)V") => Self::Drag(Drag::Complete),
        (ActionEvent, "getWhen", "()J") => Self::Get(3),
        (ActionEvent, "getModifiers", "()I") => Self::Get(4),
        (ActionEvent, "<init>", "(Ljava/lang/Object;ILjava/lang/String;)V") => Self::Transfer(Transfer::Action(3)),
        (ActionEvent, "<init>", "(Ljava/lang/Object;ILjava/lang/String;I)V") => Self::Transfer(Transfer::Action(4)),
        (ActionEvent, "<init>", "(Ljava/lang/Object;ILjava/lang/String;JI)V") => Self::Transfer(Transfer::Action(5)),
        (AccessibleClick, "run", "()V") => Self::Click,
        (ClipboardNotification, "run", "()V") => Self::Transfer(Transfer::Notify),
        (Clipboard, "<init>", "(Ljava/lang/String;)V") => Self::Set(0,1),
        (Clipboard, "getName", STRING) => Self::Get(0),
        (Clipboard, "getContents", "(Ljava/lang/Object;)Ljava/awt/datatransfer/Transferable;") => Self::Get(1),
        (Clipboard, "setContents", "(Ljava/awt/datatransfer/Transferable;Ljava/awt/datatransfer/ClipboardOwner;)V") => Self::Transfer(Transfer::Replace),
        (Clipboard, "getAvailableDataFlavors", "()[Ljava/awt/datatransfer/DataFlavor;") => Self::Transfer(Transfer::Available),
        (Clipboard, "isDataFlavorAvailable", "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Transfer(Transfer::Read(false)),
        (Clipboard, "getData", "(Ljava/awt/datatransfer/DataFlavor;)Ljava/lang/Object;") => Self::Transfer(Transfer::Read(true)),
        (Clipboard, "addFlavorListener", "(Ljava/awt/datatransfer/FlavorListener;)V") => Self::Listen(3),
        (Clipboard, "removeFlavorListener", "(Ljava/awt/datatransfer/FlavorListener;)V") => Self::Event(EventOp::Remove(3)),
        (Clipboard, "getFlavorListeners", "()[Ljava/awt/datatransfer/FlavorListener;") => Self::Event(EventOp::List(3,"[Ljava/awt/datatransfer/FlavorListener;")),
        (FlavorEvent, "<init>", "(Ljava/awt/datatransfer/Clipboard;)V") => Self::Transfer(Transfer::Event),
        (FlavorListener, "flavorsChanged", "(Ljava/awt/datatransfer/FlavorEvent;)V") => Self::Abstract,
        (ClipboardOwner, "lostOwnership", "(Ljava/awt/datatransfer/Clipboard;Ljava/awt/datatransfer/Transferable;)V") => Self::Abstract,
        (StringSelection, "lostOwnership", "(Ljava/awt/datatransfer/Clipboard;Ljava/awt/datatransfer/Transferable;)V") => Self::Empty,
        (Transferable, "getTransferDataFlavors", "()[Ljava/awt/datatransfer/DataFlavor;") => Self::Abstract,
        (Transferable, "isDataFlavorSupported", "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Abstract,
        (Transferable, "getTransferData", "(Ljava/awt/datatransfer/DataFlavor;)Ljava/lang/Object;") => Self::Abstract,
        (StringSelection, "<init>", "(Ljava/lang/String;)V") => Self::Set(0,1),
        (StringSelection, "getTransferDataFlavors", "()[Ljava/awt/datatransfer/DataFlavor;") => Self::Transfer(Transfer::Flavors),
        (StringSelection, "isDataFlavorSupported", "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Transfer(Transfer::Selection(false)),
        (StringSelection, "getTransferData", "(Ljava/awt/datatransfer/DataFlavor;)Ljava/lang/Object;") => Self::Transfer(Transfer::Selection(true)),
        (UnsupportedFlavorException, "<init>", "(Ljava/awt/datatransfer/DataFlavor;)V") => Self::Transfer(Transfer::Exception),
        (DataFlavor, "<init>", "(Ljava/lang/Class;Ljava/lang/String;)V") => Self::Transfer(Transfer::Class),
        (DataFlavor, "<init>", "(Ljava/lang/String;)V" | "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Transfer(Transfer::Mime(descriptor == "(Ljava/lang/String;)V")),
        (DataFlavor, "getRepresentationClass", "()Ljava/lang/Class;") => Self::Get(0),
        (DataFlavor, "getHumanPresentableName", STRING) => Self::Get(2),
        (DataFlavor, "setHumanPresentableName", "(Ljava/lang/String;)V") => Self::Set(2,1),
        (DataFlavor, "getMimeType", STRING) => Self::Get(3),
        (DataFlavor, "getParameter", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Transfer(Transfer::Parameter),
        (DataFlavor, "getPrimaryType" | "getSubType", STRING) => Self::Transfer(Transfer::Part(name=="getPrimaryType")),
        (DataFlavor, "equals", "(Ljava/lang/Object;)Z" | "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Transfer(Transfer::Equal),
        (DataFlavor, "match", "(Ljava/awt/datatransfer/DataFlavor;)Z") => Self::Transfer(Transfer::Equal),
        (DataFlavor, "hashCode", "()I") => Self::Transfer(Transfer::Hash),
        (DataFlavor, "isFlavorTextType", "()Z") => Self::Transfer(Transfer::Text),
        (DataFlavor, "getReaderForText", "(Ljava/awt/datatransfer/Transferable;)Ljava/io/Reader;") => Self::Transfer(Transfer::Reader),
        (DataFlavor, "clone", "()Ljava/lang/Object;") => Self::Transfer(Transfer::Clone),
        (SystemFlavorMap, "encodeJavaMIMEType", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Transfer(Transfer::Encode(false)),
        (SystemFlavorMap, "encodeDataFlavor", "(Ljava/awt/datatransfer/DataFlavor;)Ljava/lang/String;") => Self::Transfer(Transfer::Encode(true)),
        (SystemFlavorMap, "isJavaMIMEType", "(Ljava/lang/String;)Z") => Self::Transfer(Transfer::IsJava),
        (SystemFlavorMap, "decodeJavaMIMEType", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Transfer(Transfer::Decode(false)),
        (SystemFlavorMap, "decodeDataFlavor", "(Ljava/lang/String;)Ljava/awt/datatransfer/DataFlavor;") => Self::Transfer(Transfer::Decode(true)),
        (SystemFlavorMap, "getDefaultFlavorMap", "()Ljava/awt/datatransfer/FlavorMap;") => Self::Transfer(Transfer::NativeMap),
        (Toolkit, "getSystemClipboard" | "getSystemSelection", "()Ljava/awt/datatransfer/Clipboard;") => Self::Transfer(Transfer::System),
        (AWTKeyStroke, "<init>", "()V") => Self::Keys(Keys::New(false)),
        (AWTKeyStroke, "<init>", "(CIIZ)V") => Self::Keys(Keys::New(true)),
        (AWTKeyStroke, "getAWTKeyStroke", "(C)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Typed),
        (AWTKeyStroke, "getAWTKeyStroke", "(Ljava/lang/Character;I)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Boxed),
        (AWTKeyStroke, "getAWTKeyStroke", "(II)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Code(false)),
        (AWTKeyStroke, "getAWTKeyStroke", "(IIZ)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Code(true)),
        (AWTKeyStroke, "getAWTKeyStroke", "(Ljava/lang/String;)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Parse),
        (AWTKeyStroke, "getAWTKeyStrokeForEvent", "(Ljava/awt/event/KeyEvent;)Ljava/awt/AWTKeyStroke;") => Self::Keys(Keys::Event),
        (AWTKeyStroke, "getKeyChar", "()C") => Self::Get(0),
        (AWTKeyStroke, "getKeyCode", "()I") => Self::Get(1),
        (AWTKeyStroke, "getModifiers", "()I") => Self::Get(2),
        (AWTKeyStroke, "isOnKeyRelease", "()Z") => Self::Get(3),
        (AWTKeyStroke, "getKeyEventType", "()I") => Self::Keys(Keys::Type),
        (AWTKeyStroke, "hashCode", "()I") => Self::Keys(Keys::Hash),
        (AWTKeyStroke, "equals", "(Ljava/lang/Object;)Z") => Self::Keys(Keys::Equal),
        (AWTKeyStroke, "toString", "()Ljava/lang/String;") => Self::Keys(Keys::String),
        (Component, "areFocusTraversalKeysSet", "(I)Z") => Self::Keys(Keys::IsSet),
        (Component, "getFocusTraversalKeysEnabled", "()Z") => Self::Focus(Focus::TraversalEnabled(false)),
        (Component, "setFocusTraversalKeysEnabled", "(Z)V") => Self::Focus(Focus::TraversalEnabled(true)),
        (Component, "getFocusTraversalKeys", "(I)Ljava/util/Set;") => Self::Keys(Keys::Get(false)),
        (Component, "setFocusTraversalKeys", "(ILjava/util/Set;)V") => Self::Keys(Keys::Set(false)),
        (KeyboardFocusManager, "getDefaultFocusTraversalKeys", "(I)Ljava/util/Set;") => Self::Keys(Keys::Get(true)),
        (KeyboardFocusManager, "setDefaultFocusTraversalKeys", "(ILjava/util/Set;)V") => Self::Keys(Keys::Set(true)),
        (FocusAdapter | FocusTraversalPolicy | ContainerOrderFocusTraversalPolicy | DefaultFocusTraversalPolicy | KeyboardFocusManager | DefaultKeyboardFocusManager,"<init>","()V") => Self::Empty,
        (FocusListener,"focusGained" | "focusLost","(Ljava/awt/event/FocusEvent;)V") => Self::Abstract,
        (FocusAdapter,"focusGained" | "focusLost","(Ljava/awt/event/FocusEvent;)V") => Self::Empty,
        (FocusEvent,"<init>","(Ljava/awt/Component;I)V") => Self::Focus(Focus::New(2)),
        (FocusEvent,"<init>","(Ljava/awt/Component;IZ)V") => Self::Focus(Focus::New(3)),
        (FocusEvent,"<init>","(Ljava/awt/Component;IZLjava/awt/Component;)V") => Self::Focus(Focus::New(4)),
        (FocusEvent,"<init>","(Ljava/awt/Component;IZLjava/awt/Component;Ljava/awt/event/FocusEvent$Cause;)V") => Self::Focus(Focus::New(5)),
        (FocusEvent,"getCause","()Ljava/awt/event/FocusEvent$Cause;") => Self::Focus(Focus::Cause),
        (FocusEvent,"isTemporary","()Z") => Self::Get(2),
        (FocusEvent,"getOppositeComponent","()Ljava/awt/Component;") => Self::Get(3),
        (Component,"addFocusListener","(Ljava/awt/event/FocusListener;)V") => Self::Listen(focus::LISTENERS),
        (Component,"removeFocusListener","(Ljava/awt/event/FocusListener;)V") => Self::Event(EventOp::Remove(focus::LISTENERS)),
        (Component,"getFocusListeners","()[Ljava/awt/event/FocusListener;") => Self::Event(EventOp::List(focus::LISTENERS,"[Ljava/awt/event/FocusListener;")),
        (Component | MenuItem, "getListeners", "(Ljava/lang/Class;)[Ljava/util/EventListener;") => Self::Listeners(class == MenuItem),
        (Component | Window, "getLocale", "()Ljava/util/Locale;") => Self::Property(Property::Locale(class == Window)),
        (Component, "setLocale", "(Ljava/util/Locale;)V") => Self::Property(Property::Set(property::LOCALE, "locale")),
        (Component, "isDoubleBuffered", "()Z") => Self::Constant(0),
        (Component | Window, "isOpaque", "()Z") => Self::Opaque(class == Window),
        (Container, "isValidateRoot", "()Z") => Self::Constant(0),
        (Window, "isValidateRoot", "()Z") => Self::Constant(1),
        (Component, "isLightweight", "()Z") => Self::Lightweight,
        (Window, "addNotify", "()V") => Self::WindowOp(window::Operation::AddNotify),
        (Component, "addNotify", "()V") => Self::Peer(true),
        (Component, "removeNotify", "()V") => Self::Peer(false),
        (Component,"isDisplayable","()Z") => Self::Focus(Focus::Displayable),
        (Component,"isShowing","()Z") => Self::Focus(Focus::Showing),
        (Component,"hasFocus" | "isFocusOwner","()Z") => Self::Focus(Focus::Has),
        (Component,"isFocusable" | "isFocusTraversable","()Z") => Self::Focus(Focus::Focusable(false)),
        (Component,"setFocusable","(Z)V") => Self::Focus(Focus::Focusable(true)),
        (Component,"requestFocusInWindow","()Z") => Self::Focus(Focus::Request(true, false)),
        (Component,"requestFocus","()V") => Self::Focus(Focus::Request(false, false)),
        (Component,"requestFocusInWindow","(Ljava/awt/event/FocusEvent$Cause;)Z") => Self::Focus(Focus::Request(true, true)),
        (Component,"requestFocus","(Ljava/awt/event/FocusEvent$Cause;)V") => Self::Focus(Focus::Request(false, true)),
        (Component,"transferFocus" | "nextFocus","()V") => Self::Focus(Focus::Move(false)),
        (Component,"transferFocusBackward","()V") => Self::Focus(Focus::Move(true)),
        (Component,"getFocusCycleRootAncestor","()Ljava/awt/Container;") => Self::Focus(Focus::Ancestor),
        (Component,"transferFocusUpCycle","()V") => Self::Focus(Focus::Up),
        (KeyboardFocusManager,"getCurrentFocusCycleRoot" | "getGlobalCurrentFocusCycleRoot","()Ljava/awt/Container;") => Self::Focus(Focus::CurrentRoot(name.starts_with("getGlobal"))),
        (KeyboardFocusManager,"setGlobalCurrentFocusCycleRoot","(Ljava/awt/Container;)V") => Self::Focus(Focus::SetRoot),
        (KeyboardFocusManager,"upFocusCycle" | "downFocusCycle","()V") => Self::Focus(Focus::ManagerCycle(name == "downFocusCycle", false)),
        (KeyboardFocusManager,"upFocusCycle" | "focusNextComponent" | "focusPreviousComponent","(Ljava/awt/Component;)V") => Self::Abstract,
        (KeyboardFocusManager,"downFocusCycle","(Ljava/awt/Container;)V") => Self::Abstract,
        (DefaultKeyboardFocusManager,"upFocusCycle","(Ljava/awt/Component;)V") => Self::Focus(Focus::ManagerCycle(false, true)),
        (DefaultKeyboardFocusManager,"downFocusCycle","(Ljava/awt/Container;)V") => Self::Focus(Focus::ManagerCycle(true, true)),
        (Container,"transferFocusDownCycle","()V") => Self::Focus(Focus::Down),
        (Container,"isFocusCycleRoot","()Z") => Self::Focus(Focus::Root),
        (Component | Container,"isFocusCycleRoot","(Ljava/awt/Container;)Z") => Self::Focus(Focus::InCycle(class == Container)),
        (Window,"setFocusCycleRoot","(Z)V") => Self::Empty,
        (Container,"setFocusCycleRoot","(Z)V") => Self::Property(Property::Set(focus::ROOT,"focusCycleRoot")),
        (Container,"isFocusTraversalPolicyProvider","()Z") => Self::Get(focus::PROVIDER),
        (Container,"setFocusTraversalPolicyProvider","(Z)V") => Self::Property(Property::Set(focus::PROVIDER,"focusTraversalPolicyProvider")),
        (Container,"setFocusTraversalPolicy","(Ljava/awt/FocusTraversalPolicy;)V") => Self::Property(Property::Set(focus::POLICY,"focusTraversalPolicy")),
        (Container,"isFocusTraversalPolicySet","()Z") => Self::Focus(Focus::PolicySet),
        (Container,"getFocusTraversalPolicy","()Ljava/awt/FocusTraversalPolicy;") => Self::Focus(Focus::Policy),
        (Window,"getMostRecentFocusOwner","()Ljava/awt/Component;") => Self::Focus(Focus::Recent),
        (Window,"getFocusOwner","()Ljava/awt/Component;") => Self::Focus(Focus::WindowOwner),
        (KeyboardFocusManager,"addKeyEventDispatcher" | "removeKeyEventDispatcher","(Ljava/awt/KeyEventDispatcher;)V") => Self::Dispatch(Dispatch::Edit(false, name.starts_with("add"))),
        (KeyboardFocusManager,"addKeyEventPostProcessor" | "removeKeyEventPostProcessor","(Ljava/awt/KeyEventPostProcessor;)V") => Self::Dispatch(Dispatch::Edit(true, name.starts_with("add"))),
        (KeyboardFocusManager,"getKeyEventDispatchers" | "getKeyEventPostProcessors","()Ljava/util/List;") => Self::Dispatch(Dispatch::Snapshot(name == "getKeyEventPostProcessors")),
        (KeyEventDispatcher | KeyboardFocusManager,"dispatchKeyEvent","(Ljava/awt/event/KeyEvent;)Z") => Self::Abstract,
        (KeyEventPostProcessor | KeyboardFocusManager,"postProcessKeyEvent","(Ljava/awt/event/KeyEvent;)Z") => Self::Abstract,
        (KeyboardFocusManager,"dispatchEvent","(Ljava/awt/AWTEvent;)Z") => Self::Abstract,
        (KeyboardFocusManager,"processKeyEvent","(Ljava/awt/Component;Ljava/awt/event/KeyEvent;)V") => Self::Abstract,
        (KeyboardFocusManager,"redispatchEvent","(Ljava/awt/Component;Ljava/awt/AWTEvent;)V") => Self::Dispatch(Dispatch::Redispatch),
        (DefaultKeyboardFocusManager,"dispatchEvent","(Ljava/awt/AWTEvent;)Z") => Self::Dispatch(Dispatch::Event),
        (DefaultKeyboardFocusManager,"dispatchKeyEvent","(Ljava/awt/event/KeyEvent;)Z") => Self::Dispatch(Dispatch::Key),
        (DefaultKeyboardFocusManager,"postProcessKeyEvent","(Ljava/awt/event/KeyEvent;)Z") => Self::Constant(1),
        (DefaultKeyboardFocusManager,"processKeyEvent","(Ljava/awt/Component;Ljava/awt/event/KeyEvent;)V") => Self::Dispatch(Dispatch::Process),
        (KeyboardFocusManager,"setCurrentKeyboardFocusManager","(Ljava/awt/KeyboardFocusManager;)V") => Self::Focus(Focus::SetManager),
        (KeyboardFocusManager,"getCurrentKeyboardFocusManager","()Ljava/awt/KeyboardFocusManager;") => Self::Focus(Focus::Manager),
        (KeyboardFocusManager,"getFocusOwner" | "getPermanentFocusOwner","()Ljava/awt/Component;") => Self::Focus(Focus::Owner),
        (KeyboardFocusManager,"getFocusedWindow","()Ljava/awt/Window;") => Self::Focus(Focus::Window),
        (KeyboardFocusManager,"getDefaultFocusTraversalPolicy","()Ljava/awt/FocusTraversalPolicy;") => Self::Focus(Focus::Default),
        (KeyboardFocusManager,"setDefaultFocusTraversalPolicy","(Ljava/awt/FocusTraversalPolicy;)V") => Self::Focus(Focus::SetDefault),
        (KeyboardFocusManager,"focusNextComponent","()V") => Self::Focus(Focus::ManagerMove(false,false)),
        (DefaultKeyboardFocusManager,"focusNextComponent","(Ljava/awt/Component;)V") => Self::Focus(Focus::ManagerMove(false,true)),
        (KeyboardFocusManager,"focusPreviousComponent","()V") => Self::Focus(Focus::ManagerMove(true,false)),
        (DefaultKeyboardFocusManager,"focusPreviousComponent","(Ljava/awt/Component;)V") => Self::Focus(Focus::ManagerMove(true,true)),
        (FocusTraversalPolicy,"getFirstComponent" | "getLastComponent" | "getDefaultComponent","(Ljava/awt/Container;)Ljava/awt/Component;") => Self::Abstract,
        (FocusTraversalPolicy,"getComponentAfter" | "getComponentBefore","(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;") => Self::Abstract,
        (FocusTraversalPolicy,"getInitialComponent","(Ljava/awt/Window;)Ljava/awt/Component;") => Self::Focus(Focus::Initial),
        (ContainerOrderFocusTraversalPolicy | DefaultFocusTraversalPolicy,"accept","(Ljava/awt/Component;)Z") => Self::Focus(Focus::Accept(class == DefaultFocusTraversalPolicy)),
        (ContainerOrderFocusTraversalPolicy,"getDefaultComponent","(Ljava/awt/Container;)Ljava/awt/Component;") => Self::Focus(Focus::DefaultItem),
        (ContainerOrderFocusTraversalPolicy,"getFirstComponent","(Ljava/awt/Container;)Ljava/awt/Component;") => Self::Focus(Focus::Order(false,false)),
        (ContainerOrderFocusTraversalPolicy,"getLastComponent","(Ljava/awt/Container;)Ljava/awt/Component;") => Self::Focus(Focus::Order(true,false)),
        (ContainerOrderFocusTraversalPolicy,"getComponentAfter","(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;") => Self::Focus(Focus::Order(false,true)),
        (ContainerOrderFocusTraversalPolicy,"getComponentBefore","(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;") => Self::Focus(Focus::Order(true,true)),
        (ContainerOrderFocusTraversalPolicy,"setImplicitDownCycleTraversal","(Z)V") => Self::Flag(0,true),
        (ContainerOrderFocusTraversalPolicy,"getImplicitDownCycleTraversal","()Z") => Self::Flag(0,false),
        (ComponentAdapter,"<init>","()V") => Self::Empty,
        (HierarchyEvent, "<init>", "(Ljava/awt/Component;ILjava/awt/Component;Ljava/awt/Container;)V") => Self::Event(EventOp::Hierarchy(false)),
        (HierarchyEvent, "<init>", "(Ljava/awt/Component;ILjava/awt/Component;Ljava/awt/Container;J)V") => Self::Event(EventOp::Hierarchy(true)),
        (HierarchyEvent, "getComponent", "()Ljava/awt/Component;") => Self::Get(0),
        (HierarchyEvent, "getChanged", "()Ljava/awt/Component;") => Self::Get(2),
        (HierarchyEvent, "getChangedParent", "()Ljava/awt/Container;") => Self::Get(3),
        (HierarchyEvent, "getChangeFlags", "()J") => Self::Get(4),
        (Component, "dispatchHierarchy", "(Ljava/awt/Component;ILjava/awt/Component;Ljava/awt/Container;J)V") => Self::Hierarchy,
        (Component,"addHierarchyListener","(Ljava/awt/event/HierarchyListener;)V") => Self::Listen(hierarchy::CHANGE),
        (Component,"removeHierarchyListener","(Ljava/awt/event/HierarchyListener;)V") => Self::Event(EventOp::Remove(hierarchy::CHANGE)),
        (Component,"getHierarchyListeners","()[Ljava/awt/event/HierarchyListener;") => Self::Event(EventOp::List(hierarchy::CHANGE,"[Ljava/awt/event/HierarchyListener;")),
        (Component,"addHierarchyBoundsListener","(Ljava/awt/event/HierarchyBoundsListener;)V") => Self::Listen(hierarchy::BOUNDS),
        (Component,"removeHierarchyBoundsListener","(Ljava/awt/event/HierarchyBoundsListener;)V") => Self::Event(EventOp::Remove(hierarchy::BOUNDS)),
        (Component,"getHierarchyBoundsListeners","()[Ljava/awt/event/HierarchyBoundsListener;") => Self::Event(EventOp::List(hierarchy::BOUNDS,"[Ljava/awt/event/HierarchyBoundsListener;")),
        (HierarchyListener, "hierarchyChanged", "(Ljava/awt/event/HierarchyEvent;)V") => Self::Abstract,
        (HierarchyBoundsListener, "ancestorMoved" | "ancestorResized", "(Ljava/awt/event/HierarchyEvent;)V") => Self::Abstract,
        (HierarchyBoundsAdapter, "<init>", "()V") => Self::Empty,
        (HierarchyBoundsAdapter, "ancestorMoved" | "ancestorResized", "(Ljava/awt/event/HierarchyEvent;)V") => Self::Empty,
        (ComponentEvent,"<init>","(Ljava/awt/Component;I)V") => Self::Event(EventOp::New),
        (ComponentListener,"componentMoved" | "componentResized" | "componentShown" | "componentHidden","(Ljava/awt/event/ComponentEvent;)V") => Self::Abstract,
        (ComponentAdapter,"componentMoved" | "componentResized" | "componentShown" | "componentHidden","(Ljava/awt/event/ComponentEvent;)V") => Self::Empty,
        (Component,"addComponentListener","(Ljava/awt/event/ComponentListener;)V") => Self::Listen(events::COMPONENTS),
        (Component,"removeComponentListener","(Ljava/awt/event/ComponentListener;)V") => Self::Event(EventOp::Remove(events::COMPONENTS)),
        (Component,"getComponentListeners","()[Ljava/awt/event/ComponentListener;") => Self::Event(EventOp::List(events::COMPONENTS,"[Ljava/awt/event/ComponentListener;")),
        (Component,"removeMouseWheelListener","(Ljava/awt/event/MouseWheelListener;)V") => Self::Event(EventOp::Remove(WHEEL)),
        (Component,"getMouseWheelListeners","()[Ljava/awt/event/MouseWheelListener;") => Self::Event(EventOp::List(WHEEL,"[Ljava/awt/event/MouseWheelListener;")),
        (Window,"removeWindowListener","(Ljava/awt/event/WindowListener;)V") => Self::Event(EventOp::Remove(window::LISTENERS)),
        (Window,"getWindowListeners","()[Ljava/awt/event/WindowListener;") => Self::Event(EventOp::List(window::LISTENERS,"[Ljava/awt/event/WindowListener;")),
        (Button | MenuItem | AwtList | TextField,"removeActionListener","(Ljava/awt/event/ActionListener;)V") => Self::Event(EventOp::Remove(LISTENERS)),
        (Button | MenuItem | AwtList | TextField,"getActionListeners","()[Ljava/awt/event/ActionListener;") => Self::Event(EventOp::List(LISTENERS,"[Ljava/awt/event/ActionListener;")),
        (TextComponent,"removeTextListener","(Ljava/awt/event/TextListener;)V") => Self::Event(EventOp::Remove(ITEMS)),
        (TextComponent,"getTextListeners","()[Ljava/awt/event/TextListener;") => Self::Event(EventOp::List(ITEMS,"[Ljava/awt/event/TextListener;")),
        (Choice | AwtList | CheckboxMenuItem | Checkbox,"removeItemListener","(Ljava/awt/event/ItemListener;)V") => Self::Event(EventOp::Remove(ITEMS)),
        (Choice | AwtList | CheckboxMenuItem | Checkbox,"getItemListeners","()[Ljava/awt/event/ItemListener;") => Self::Event(EventOp::List(ITEMS,"[Ljava/awt/event/ItemListener;")),
        (Scrollbar,"removeAdjustmentListener","(Ljava/awt/event/AdjustmentListener;)V") => Self::Event(EventOp::Remove(ITEMS)),
        (Scrollbar,"getAdjustmentListeners","()[Ljava/awt/event/AdjustmentListener;") => Self::Event(EventOp::List(ITEMS,"[Ljava/awt/event/AdjustmentListener;")),
        (Canvas, "<init>", "()V") => Self::Empty,
        (Canvas, "<init>", "(Ljava/awt/GraphicsConfiguration;)V") => Self::Set(GRAPHICS_CONFIG,1),
        (Component,"setIgnoreRepaint","(Z)V") => Self::Set(IGNORE_REPAINT,1),
        (Component,"getIgnoreRepaint","()Z") => Self::Get(IGNORE_REPAINT),
        (Window|Canvas,"getBufferStrategy","()Ljava/awt/image/BufferStrategy;") => Self::Get(STRATEGY),
        (Window|Canvas,"createBufferStrategy","(I)V") => Self::Strategy(strategy::Op::Create(false)),
        (Window|Canvas,"createBufferStrategy","(ILjava/awt/BufferCapabilities;)V") => Self::Strategy(strategy::Op::Create(true)),
        (SoftwareStrategy,"getCapabilities","()Ljava/awt/BufferCapabilities;") => Self::Get(strategy::CAPS),
        (SoftwareStrategy,"getDrawGraphics","()Ljava/awt/Graphics;") => Self::Strategy(strategy::Op::Draw),
        (SoftwareStrategy,"contentsLost","()Z") => Self::Strategy(strategy::Op::Lost),
        (SoftwareStrategy,"contentsRestored","()Z") => Self::Get(strategy::RESTORED),
        (SoftwareStrategy,"show","()V") => Self::Strategy(strategy::Op::Show),
        (SoftwareStrategy,"dispose","()V") => Self::Strategy(strategy::Op::Dispose),
        (Component, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Get(CONTEXT),
        (Canvas, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("CANVAS"),
        (Component, "getGraphics", "()Ljava/awt/Graphics;") => Self::GetGraphics,
        (Component, "paint", "(Ljava/awt/Graphics;)V") => Self::Empty,
        (Canvas, "paint", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Clear),
        (Component | Canvas | Container, "update", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Update(class)),
        (Component, "print", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Print),
        (Component, "paintAll" | "printAll", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::All(name == "printAll")),
        (Container, "paint" | "print", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Children(name == "print", false)),
        (Container, "paintComponents" | "printComponents", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Children(name == "printComponents", true)),
        (Component | Container, "paintHeavyweightComponents" | "printHeavyweightComponents", "(Ljava/awt/Graphics;)V") => Self::Painting(painting::Op::Heavy(name == "printHeavyweightComponents")),
        (Component, "imageUpdate", "(Ljava/awt/Image;IIIII)Z") => Self::Repaint(repaint::Op::ImageUpdate),
        (Component, "repaint", "()V") => Self::Repaint(repaint::Op::Full(false)),
        (Component, "repaint", "(J)V") => Self::Repaint(repaint::Op::Full(true)),
        (Component, "repaint", "(IIII)V") => Self::Repaint(repaint::Op::Region),
        (Component, "repaint", "(JIIII)V") => Self::Repaint(repaint::Op::Schedule),
        (Component | KeyboardFocusManager, "addPropertyChangeListener" | "removePropertyChangeListener", "(Ljava/beans/PropertyChangeListener;)V" | "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V") =>
            Self::Property(Property::Edit(name == "addPropertyChangeListener", descriptor.starts_with("(Ljava/lang/String;"))),
        (Toolkit, "addPropertyChangeListener" | "removePropertyChangeListener", "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V") =>
            Self::Property(Property::Edit(name == "addPropertyChangeListener", true)),
        (Component | KeyboardFocusManager | Toolkit, "getPropertyChangeListeners", "()[Ljava/beans/PropertyChangeListener;" | "(Ljava/lang/String;)[Ljava/beans/PropertyChangeListener;") =>
            Self::Property(Property::List(!descriptor.starts_with("()"))),
        (Component | KeyboardFocusManager, "firePropertyChange", "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V") => Self::Property(Property::Fire(None)),
        (Component, "firePropertyChange", "(Ljava/lang/String;ZZ)V" | "(Ljava/lang/String;II)V" | "(Ljava/lang/String;BB)V" | "(Ljava/lang/String;SS)V" | "(Ljava/lang/String;CC)V" | "(Ljava/lang/String;JJ)V" | "(Ljava/lang/String;FF)V" | "(Ljava/lang/String;DD)V") =>
            Self::Property(Property::Fire(Primitive::of(descriptor.as_bytes()[descriptor.len() - 3]))),
        (Component, "setFont", "(Ljava/awt/Font;)V") => Self::Property(Property::Set(FONT, "font")),
        (Component, "getFont", "()Ljava/awt/Font;") => Self::Style(Style::Get(FONT)),
        (Component, "isFontSet", "()Z") => Self::Style(Style::IsSet(FONT)),
        (Component, "getForeground", "()Ljava/awt/Color;") => Self::Style(Style::Get(style::FG)),
        (Component, "getBackground", "()Ljava/awt/Color;") => Self::Style(Style::Get(style::BG)),
        (Component, "isForegroundSet", "()Z") => Self::Style(Style::IsSet(style::FG)),
        (Component, "isBackgroundSet", "()Z") => Self::Style(Style::IsSet(style::BG)),
        (Component, "setForeground", "(Ljava/awt/Color;)V") => Self::Property(Property::Set(style::FG, "foreground")),
        (Component, "setBackground", "(Ljava/awt/Color;)V") => Self::Property(Property::Set(style::BG, "background")),
        (BrowserFontMetrics, "stringWidth", "(Ljava/lang/String;)I") => Self::Style(Style::Advance),
        (BrowserFontMetrics, "getWidths", "()[I") => Self::Style(Style::Widths),
        (BrowserFontMetrics, "getAscent", "()I") => Self::Style(Style::Line(1)),
        (BrowserFontMetrics, "getDescent", "()I") => Self::Style(Style::Line(2)),
        (Component, "addMouseWheelListener", "(Ljava/awt/event/MouseWheelListener;)V") => Self::Listen(WHEEL),
        (MouseWheelListener, "mouseWheelMoved", "(Ljava/awt/event/MouseWheelEvent;)V") => Self::Abstract,
        (Component,"addMouseListener","(Ljava/awt/event/MouseListener;)V") => Self::Listen(input::MOUSE),
        (Component,"removeMouseListener","(Ljava/awt/event/MouseListener;)V") => Self::Event(EventOp::Remove(input::MOUSE)),
        (Component,"getMouseListeners","()[Ljava/awt/event/MouseListener;") => Self::Event(EventOp::List(input::MOUSE,"[Ljava/awt/event/MouseListener;")),
        (MouseListener,"mousePressed" | "mouseReleased" | "mouseEntered" | "mouseExited" | "mouseClicked","(Ljava/awt/event/MouseEvent;)V") => Self::Abstract,
        (MouseAdapter,"mousePressed" | "mouseReleased" | "mouseEntered" | "mouseExited" | "mouseClicked","(Ljava/awt/event/MouseEvent;)V") => Self::Empty,
        (Component,"addMouseMotionListener","(Ljava/awt/event/MouseMotionListener;)V") => Self::Listen(input::MOTION),
        (Component,"removeMouseMotionListener","(Ljava/awt/event/MouseMotionListener;)V") => Self::Event(EventOp::Remove(input::MOTION)),
        (Component,"getMouseMotionListeners","()[Ljava/awt/event/MouseMotionListener;") => Self::Event(EventOp::List(input::MOTION,"[Ljava/awt/event/MouseMotionListener;")),
        (MouseMotionListener,"mouseMoved" | "mouseDragged","(Ljava/awt/event/MouseEvent;)V") => Self::Abstract,
        (MouseAdapter | MouseMotionAdapter,"mouseMoved" | "mouseDragged","(Ljava/awt/event/MouseEvent;)V") => Self::Empty,
        (Component,"enableInputMethods","(Z)V") => Self::Flag(ime::DISABLED,true),
        (Component,"getInputContext","()Ljava/awt/im/InputContext;") => Self::Ime(Ime::Context),
        (Component,"getInputMethodRequests","()Ljava/awt/im/InputMethodRequests;") => Self::Ime(Ime::Null),
        (TextComponent,"getInputMethodRequests","()Ljava/awt/im/InputMethodRequests;") => Self::Ime(Ime::Requests),
        (Component,"addInputMethodListener","(Ljava/awt/event/InputMethodListener;)V") => Self::Listen(ime::LISTENERS),
        (Component,"removeInputMethodListener","(Ljava/awt/event/InputMethodListener;)V") => Self::Event(EventOp::Remove(ime::LISTENERS)),
        (Component,"getInputMethodListeners","()[Ljava/awt/event/InputMethodListener;") => Self::Event(EventOp::List(ime::LISTENERS,"[Ljava/awt/event/InputMethodListener;")),
        (InputMethodListener,"inputMethodTextChanged"|"caretPositionChanged","(Ljava/awt/event/InputMethodEvent;)V") => Self::Abstract,
        (InputMethodEvent,"<init>","(Ljava/awt/Component;IJLjava/text/AttributedCharacterIterator;ILjava/awt/font/TextHitInfo;Ljava/awt/font/TextHitInfo;)V") => Self::Ime(Ime::Event(7)),
        (InputMethodEvent,"<init>","(Ljava/awt/Component;ILjava/text/AttributedCharacterIterator;ILjava/awt/font/TextHitInfo;Ljava/awt/font/TextHitInfo;)V") => Self::Ime(Ime::Event(6)),
        (InputMethodEvent,"<init>","(Ljava/awt/Component;ILjava/awt/font/TextHitInfo;Ljava/awt/font/TextHitInfo;)V") => Self::Ime(Ime::Event(4)),
        (InputMethodEvent,"getWhen","()J") => Self::Get(2),
        (InputMethodEvent,"getText","()Ljava/text/AttributedCharacterIterator;") => Self::Get(3),
        (InputMethodEvent,"getCommittedCharacterCount","()I") => Self::Get(4),
        (InputMethodEvent,"getCaret","()Ljava/awt/font/TextHitInfo;") => Self::Get(5),
        (InputMethodEvent,"getVisiblePosition","()Ljava/awt/font/TextHitInfo;") => Self::Get(6),
        (InputMethodEvent,"consume","()V") => Self::Ime(Ime::Consume),
        (InputMethodEvent,"isConsumed","()Z") => Self::Get(7),
        (InputMethodEvent,"paramString",STRING) => Self::Ime(Ime::Describe),
        (InputMethodHighlight,"<init>","(ZI)V") => Self::Ime(Ime::Highlight(2)),
        (InputMethodHighlight,"<init>","(ZII)V") => Self::Ime(Ime::Highlight(3)),
        (InputMethodHighlight,"<init>","(ZIILjava/util/Map;)V") => Self::Ime(Ime::Highlight(4)),
        (InputMethodHighlight,"isSelected","()Z") => Self::Get(0),
        (InputMethodHighlight,"getState","()I") => Self::Get(1),
        (InputMethodHighlight,"getVariation","()I") => Self::Get(2),
        (InputMethodHighlight,"getStyle","()Ljava/util/Map;") => Self::Get(3),
        (InputContext,"getInstance","()Ljava/awt/im/InputContext;") => Self::Ime(Ime::NewContext),
        (InputContext,"<init>","()V") => Self::Ime(Ime::InitContext),
        (InputContext,"selectInputMethod","(Ljava/util/Locale;)Z") => Self::Ime(Ime::Unsupported),
        (InputContext,"setCharacterSubsets","([Ljava/lang/Character$Subset;)V") => Self::Ime(Ime::Unsupported),
        (InputContext,"setCompositionEnabled","(Z)V") => Self::Ime(Ime::Unsupported),
        (InputContext,"isCompositionEnabled","()Z") => Self::Ime(Ime::Unsupported),
        (InputContext,"reconvert"|"endComposition","()V") => Self::Ime(Ime::Unsupported),
        (InputContext,"getLocale","()Ljava/util/Locale;") => Self::Ime(Ime::Null),
        (InputContext,"getInputMethodControlObject","()Ljava/lang/Object;") => Self::Ime(Ime::Null),
        (InputContext,"dispatchEvent","(Ljava/awt/AWTEvent;)V") => Self::Ime(Ime::Unsupported),
        (InputContext,"removeNotify","(Ljava/awt/Component;)V") => Self::Empty,
        (InputContext,"dispose","()V") => Self::Empty,
        (InputMethodRequests,"getInsertPositionOffset","()I") => Self::Abstract,
        (EditorRequests,"getInsertPositionOffset","()I") => Self::Ime(Ime::Caret),
        (InputMethodRequests,"getCommittedTextLength","()I") => Self::Abstract,
        (EditorRequests,"getCommittedTextLength","()I") => Self::Ime(Ime::Length),
        (InputMethodRequests,"getSelectedText","([Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Abstract,
        (EditorRequests,"getSelectedText","([Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Ime(Ime::Selected),
        (InputMethodRequests,"getCommittedText","(II[Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Abstract,
        (EditorRequests,"getCommittedText","(II[Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Ime(Ime::Committed),
        (InputMethodRequests,"cancelLatestCommittedText","([Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Abstract,
        (EditorRequests,"cancelLatestCommittedText","([Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;") => Self::Ime(Ime::Null),
        (InputMethodRequests,"getTextLocation","(Ljava/awt/font/TextHitInfo;)Ljava/awt/Rectangle;") => Self::Abstract,
        (EditorRequests,"getTextLocation","(Ljava/awt/font/TextHitInfo;)Ljava/awt/Rectangle;") => Self::Ime(Ime::Unsupported),
        (InputMethodRequests,"getLocationOffset","(II)Ljava/awt/font/TextHitInfo;") => Self::Abstract,
        (EditorRequests,"getLocationOffset","(II)Ljava/awt/font/TextHitInfo;") => Self::Ime(Ime::Unsupported),
        (Component,"addKeyListener","(Ljava/awt/event/KeyListener;)V") => Self::Listen(input::KEYS),
        (Component,"removeKeyListener","(Ljava/awt/event/KeyListener;)V") => Self::Event(EventOp::Remove(input::KEYS)),
        (Component,"getKeyListeners","()[Ljava/awt/event/KeyListener;") => Self::Event(EventOp::List(input::KEYS,"[Ljava/awt/event/KeyListener;")),
        (KeyListener,"keyPressed" | "keyTyped" | "keyReleased","(Ljava/awt/event/KeyEvent;)V") => Self::Abstract,
        (KeyAdapter,"keyPressed" | "keyTyped" | "keyReleased","(Ljava/awt/event/KeyEvent;)V") => Self::Empty,
        (MouseAdapter | MouseMotionAdapter | KeyAdapter,"<init>","()V") => Self::Empty,
        (MouseAdapter,"mouseWheelMoved","(Ljava/awt/event/MouseWheelEvent;)V") => Self::Empty,
        (OldEvent, "<init>", "(Ljava/lang/Object;JIIIIILjava/lang/Object;)V") => Self::Legacy(legacy::Op::Init(8)),
        (OldEvent, "<init>", "(Ljava/lang/Object;JIIIII)V") => Self::Legacy(legacy::Op::Init(7)),
        (OldEvent, "<init>", "(Ljava/lang/Object;ILjava/lang/Object;)V") => Self::Legacy(legacy::Op::Init(3)),
        (OldEvent, "translate", "(II)V") => Self::Legacy(legacy::Op::Translate),
        (OldEvent, "shiftDown", "()Z") => Self::Legacy(legacy::Op::Modifier(1)),
        (OldEvent, "controlDown", "()Z") => Self::Legacy(legacy::Op::Modifier(2)),
        (OldEvent, "metaDown", "()Z") => Self::Legacy(legacy::Op::Modifier(4)),
        (OldEvent, "paramString" | "toString", STRING) => Self::Legacy(legacy::Op::Describe(name == "toString")),
        (MenuContainer, "postEvent", "(Ljava/awt/Event;)Z") => Self::Abstract,
        (Component | Window | MenuComponent, "postEvent", "(Ljava/awt/Event;)Z") => Self::Legacy(legacy::Op::Post(class)),
        (Component | Container, "deliverEvent", "(Ljava/awt/Event;)V") => Self::Legacy(legacy::Op::Deliver(class == Container)),
        (Component, "handleEvent", "(Ljava/awt/Event;)Z") => Self::Legacy(legacy::Op::Handle),
        (Component, "mouseDown" | "mouseUp" | "mouseMove" | "mouseDrag" | "mouseEnter" | "mouseExit", "(Ljava/awt/Event;II)Z") => Self::Constant(0),
        (Component, "keyDown" | "keyUp", "(Ljava/awt/Event;I)Z") => Self::Constant(0),
        (Component, "action" | "gotFocus" | "lostFocus", "(Ljava/awt/Event;Ljava/lang/Object;)Z") => Self::Constant(0),
        (AWTEvent, "<init>", "(Ljava/awt/Event;)V") => Self::Legacy(legacy::Op::Modern),
        (AWTEvent, "convertToOld", "()Ljava/awt/Event;") => Self::Legacy(legacy::Op::Convert),
        (AWTEvent, "<init>", "(Ljava/lang/Object;I)V") => Self::Event(EventOp::New),
        (AWTEvent, "setSource", "(Ljava/lang/Object;)V") => Self::Set(0,1),
        (AWTEventListener, "eventDispatched", "(Ljava/awt/AWTEvent;)V") => Self::Abstract,
        (AWTEventListenerProxy, "<init>", "(JLjava/awt/event/AWTEventListener;)V") => Self::Observer(Observer::Init),
        (AWTEventListenerProxy, "getEventMask", "()J") => Self::Get(1),
        (AWTEventListenerProxy, "eventDispatched", "(Ljava/awt/AWTEvent;)V") => Self::Observer(Observer::Forward),
        (Toolkit, "addAWTEventListener", "(Ljava/awt/event/AWTEventListener;J)V") => Self::Observer(Observer::Edit(true)),
        (Toolkit, "removeAWTEventListener", "(Ljava/awt/event/AWTEventListener;)V") => Self::Observer(Observer::Edit(false)),
        (Toolkit, "getAWTEventListeners", "()[Ljava/awt/event/AWTEventListener;" | "(J)[Ljava/awt/event/AWTEventListener;") => Self::Observer(Observer::List(descriptor.starts_with("(J"))),
        (MenuComponent, "dispatchEvent", "(Ljava/awt/AWTEvent;)V") => Self::Route(routing::Op::MenuDispatch),
        (MenuComponent, "processEvent", "(Ljava/awt/AWTEvent;)V") => Self::Route(routing::Op::MenuProcess(MenuComponent)),
        (MenuItem | CheckboxMenuItem, "processEvent", "(Ljava/awt/AWTEvent;)V") => Self::Route(routing::Op::MenuProcess(class)),
        (Component | MenuItem, "enableEvents" | "disableEvents", "(J)V") => Self::Route(routing::Op::Enable(name == "enableEvents")),
        (Component, "dispatchEvent", "(Ljava/awt/AWTEvent;)V") => Self::Dispatch(Dispatch::Component),
        (Component, "dispatchEventImpl", "(Ljava/awt/AWTEvent;)V") => Self::Route(routing::Op::Dispatch),
        (Component, "processEvent", "(Ljava/awt/AWTEvent;)V") => Self::Route(routing::Op::Process),
        (Scrollbar, "processAdjustmentEvent", "(Ljava/awt/event/AdjustmentEvent;)V") => Self::Route(routing::Op::Typed(class, "Adjustment")),
        (TextComponent, "processTextEvent", "(Ljava/awt/event/TextEvent;)V") => Self::Route(routing::Op::Typed(class, "Text")),
        (Choice | AwtList | Checkbox | CheckboxMenuItem, "processItemEvent", "(Ljava/awt/event/ItemEvent;)V") => Self::Route(routing::Op::Typed(class, "Item")),
        (Button | AwtList | TextField | MenuItem, "processActionEvent", "(Ljava/awt/event/ActionEvent;)V") => Self::Route(routing::Op::Typed(class, "Action")),
        (Window, "processWindowStateEvent", "(Ljava/awt/event/WindowEvent;)V") => Self::Route(routing::Op::Typed(class, "WindowState")),
        (Window, "processWindowFocusEvent", "(Ljava/awt/event/WindowEvent;)V") => Self::Route(routing::Op::Typed(class, "WindowFocus")),
        (Window, "processWindowEvent", "(Ljava/awt/event/WindowEvent;)V") => Self::Route(routing::Op::Typed(class, "Window")),
        (Component, "processComponentEvent", "(Ljava/awt/event/ComponentEvent;)V") => Self::Route(routing::Op::Typed(class, "Component")),
        (Container, "processContainerEvent", "(Ljava/awt/event/ContainerEvent;)V") => Self::Route(routing::Op::Typed(class, "Container")),
        (Component, "processMouseEvent", "(Ljava/awt/event/MouseEvent;)V") => Self::Route(routing::Op::Typed(class, "Mouse")),
        (Component, "processMouseMotionEvent", "(Ljava/awt/event/MouseEvent;)V") => Self::Route(routing::Op::Typed(class, "MouseMotion")),
        (Component, "processMouseWheelEvent", "(Ljava/awt/event/MouseWheelEvent;)V") => Self::Route(routing::Op::Typed(class, "MouseWheel")),
        (Component, "processFocusEvent", "(Ljava/awt/event/FocusEvent;)V") => Self::Route(routing::Op::Typed(class, "Focus")),
        (Component, "processKeyEvent", "(Ljava/awt/event/KeyEvent;)V") => Self::Route(routing::Op::Typed(class, "Key")),
        (Component, "processInputMethodEvent", "(Ljava/awt/event/InputMethodEvent;)V") => Self::Route(routing::Op::Typed(class, "InputMethod")),
        (Component, "processHierarchyEvent", "(Ljava/awt/event/HierarchyEvent;)V") => Self::Route(routing::Op::Typed(class, "Hierarchy")),
        (Component, "processHierarchyBoundsEvent", "(Ljava/awt/event/HierarchyEvent;)V") => Self::Route(routing::Op::Typed(class, "HierarchyBounds")),
        (MouseEvent,"<init>","(Ljava/awt/Component;IJIIIIZ)V") => Self::Input(Input::Mouse(8)),
        (MouseEvent,"<init>","(Ljava/awt/Component;IJIIIIZI)V") => Self::Input(Input::Mouse(9)),
        (MouseEvent,"<init>","(Ljava/awt/Component;IJIIIIIIZI)V") => Self::Input(Input::Mouse(11)),
        (KeyEvent,"<init>","(Ljava/awt/Component;IJIIC)V") => Self::Input(Input::Key(false)),
        (KeyEvent,"<init>","(Ljava/awt/Component;IJIICI)V") => Self::Input(Input::Key(true)),
        (KeyEvent,"setKeyCode","(I)V") => Self::Set(5,1),
        (KeyEvent,"setKeyChar","(C)V") => Self::Set(6,1),
        (KeyEvent,"setModifiers","(I)V") => Self::Input(Input::SetModifiers),
        (InputEvent,"getModifiersExText","(I)Ljava/lang/String;") => Self::Input(Input::Text(InputEvent)),
        (KeyEvent,"getKeyModifiersText","(I)Ljava/lang/String;") => Self::Input(Input::Text(KeyEvent)),
        (MouseEvent,"getMouseModifiersText","(I)Ljava/lang/String;") => Self::Input(Input::Text(MouseEvent)),
        (InputEvent,"consume","()V") => Self::Input(Input::Consume),
        (InputEvent,"getMaskForButton","(I)I") => Self::Input(Input::Mask),
        (InputEvent,"getModifiersEx","()I") => Self::Input(Input::Modifiers),
        (InputEvent,"getModifiers","()I") => Self::Input(Input::Legacy),
        (MouseEvent,"getPoint","()Ljava/awt/Point;") => Self::Input(Input::Point(5)),
        (MouseEvent,"getLocationOnScreen","()Ljava/awt/Point;") => Self::Input(Input::Point(7)),
        (MouseEvent,"translatePoint","(II)V") => Self::Input(Input::Translate),
        (InputEvent,"isShiftDown","()Z") => Self::Input(Input::Down(64)),
        (InputEvent,"isControlDown","()Z") => Self::Input(Input::Down(128)),
        (InputEvent,"isMetaDown","()Z") => Self::Input(Input::Down(256)),
        (InputEvent,"isAltDown","()Z") => Self::Input(Input::Down(512)),
        (InputEvent,"isAltGraphDown","()Z") => Self::Input(Input::Down(8192)),
        (InputEvent,"getWhen","()J") => Self::Get(3),
        (InputEvent,"isConsumed","()Z") => Self::Get(4),
        (MouseEvent,"getX","()I") => Self::Get(5),
        (MouseEvent,"getY","()I") => Self::Get(6),
        (MouseEvent,"getXOnScreen","()I") => Self::Get(7),
        (MouseEvent,"getYOnScreen","()I") => Self::Get(8),
        (MouseEvent,"getClickCount","()I") => Self::Get(9),
        (MouseEvent,"isPopupTrigger","()Z") => Self::Get(10),
        (MouseEvent,"getButton","()I") => Self::Get(11),
        (MouseWheelEvent,"<init>","(Ljava/awt/Component;IJIIIIZIII)V") => Self::Input(Input::Wheel(11)),
        (MouseWheelEvent,"<init>","(Ljava/awt/Component;IJIIIIIIZIII)V") => Self::Input(Input::Wheel(13)),
        (MouseWheelEvent,"<init>","(Ljava/awt/Component;IJIIIIIIZIIID)V") => Self::Input(Input::Wheel(14)),
        (MouseWheelEvent,"getScrollType","()I") => Self::Get(12),
        (MouseWheelEvent,"getScrollAmount","()I") => Self::Get(13),
        (MouseWheelEvent,"getWheelRotation","()I") => Self::Get(14),
        (MouseWheelEvent,"getPreciseWheelRotation","()D") => Self::Get(15),
        (KeyEvent,"isActionKey","()Z") => Self::Dispatch(Dispatch::ActionKey),
        (KeyEvent,"getKeyText","(I)Ljava/lang/String;") => Self::Keys(Keys::KeyText),
        (KeyEvent,"getKeyCode","()I") => Self::Get(5),
        (KeyEvent,"getKeyChar","()C") => Self::Get(6),
        (KeyEvent,"getKeyLocation","()I") => Self::Get(7),
        (MouseWheelEvent, "getUnitsToScroll", "()I") => Self::Units,
        (Component, "isValid", "()Z") => Self::Validation(validation::Op::Valid),
        (Component | Container, "validate", "()V") => Self::Validation(validation::Op::Validate(class == Container)),
        (Container, "validateTree", "()V") => Self::Validation(validation::Op::Tree),
        (Component, "revalidate", "()V") => Self::Validation(validation::Op::Revalidate),
        (Component | Container, "doLayout", "()V") => Self::DoLayout,
        (Component, "layout", "()V") => Self::Empty,
        (Container, "layout", "()V") => Self::Layout,
        (Component, "invalidate", "()V") => Self::Invalidate,
        (LayoutManager, "addLayoutComponent", "(Ljava/lang/String;Ljava/awt/Component;)V") => Self::Abstract,
        (LayoutManager2, "addLayoutComponent", "(Ljava/awt/Component;Ljava/lang/Object;)V") => Self::Abstract,
        (LayoutManager, "removeLayoutComponent", "(Ljava/awt/Component;)V") => Self::Abstract,
        (FlowLayout | GridLayout | GridBagLayout | CardLayout | BorderLayout, "toString", STRING) => Self::LayoutString,
        (CardLayout, "addLayoutComponent", "(Ljava/awt/Component;Ljava/lang/Object;)V") => Self::Card(card::Op::Add(false)),
        (CardLayout, "addLayoutComponent", "(Ljava/lang/String;Ljava/awt/Component;)V") => Self::Card(card::Op::Add(true)),
        (CardLayout, "removeLayoutComponent", "(Ljava/awt/Component;)V") => Self::Card(card::Op::Remove),
        (GridBagLayout, "addLayoutComponent", "(Ljava/awt/Component;Ljava/lang/Object;)V") => Self::Bag(bag::Operation::Add),
        (GridBagLayout, "removeLayoutComponent", "(Ljava/awt/Component;)V") => Self::Bag(bag::Operation::Remove),
        (GridBagLayout, "lookupConstraints", "(Ljava/awt/Component;)Ljava/awt/GridBagConstraints;") => Self::Bag(bag::Operation::Lookup),
        (GridBagLayout, "layoutContainer", "(Ljava/awt/Container;)V") => Self::Bag(bag::Operation::Delegate("arrangeGrid")),
        (GridBagLayout, "arrangeGrid", "(Ljava/awt/Container;)V") => Self::Bag(bag::Operation::Delegate("ArrangeGrid")),
        (GridBagLayout, "ArrangeGrid", "(Ljava/awt/Container;)V") => Self::Bag(bag::Operation::Arrange),
        (FlowLayout | GridLayout | GridBagLayout, "addLayoutComponent", "(Ljava/lang/String;Ljava/awt/Component;)V") => Self::Empty,
        (FlowLayout | GridLayout, "removeLayoutComponent", "(Ljava/awt/Component;)V") => Self::Empty,
        (BorderLayout, "addLayoutComponent", "(Ljava/awt/Component;Ljava/lang/Object;)V") => Self::Border(border::Op::Add(false)),
        (BorderLayout, "addLayoutComponent", "(Ljava/lang/String;Ljava/awt/Component;)V") => Self::Border(border::Op::Add(true)),
        (BorderLayout, "removeLayoutComponent", "(Ljava/awt/Component;)V") => Self::Border(border::Op::Remove),
        (BorderLayout, "getConstraints", "(Ljava/awt/Component;)Ljava/lang/Object;") => Self::Border(border::Op::Constraints),
        (BorderLayout, "getLayoutComponent", "(Ljava/lang/Object;)Ljava/awt/Component;") => Self::Border(border::Op::Lookup(false)),
        (BorderLayout, "getLayoutComponent", "(Ljava/awt/Container;Ljava/lang/Object;)Ljava/awt/Component;") => Self::Border(border::Op::Lookup(true)),
        (BorderLayout, "layoutContainer", "(Ljava/awt/Container;)V") => Self::Border(border::Op::Arrange),
        (GridLayout | CardLayout | FlowLayout, "layoutContainer", "(Ljava/awt/Container;)V") => Self::LayoutBounds,
        (EventQueue,"invokeAndWait","(Ljava/lang/Runnable;)V") => Self::InvokeAndWait,
        (EventQueue,"invokeLater","(Ljava/lang/Runnable;)V") => Self::Later,
        (EventQueue,"getCurrentEvent","()Ljava/awt/AWTEvent;") => Self::EventContext(false),
        (EventQueue,"getMostRecentEventTime","()J") => Self::EventContext(true),
        (EventQueue,"isDispatchThread","()Z") => Self::DispatchThread,
        (Container,"remove","(Ljava/awt/Component;)V") => Self::MenuOp(menu::Operation::Remove),
        (Container,"remove","(I)V") => Self::MenuOp(menu::Operation::RemoveIndex),
        (Container,"getComponent","(I)Ljava/awt/Component;") => Self::MenuOp(menu::Operation::At),
        (CheckboxGroup,"<init>","()V") => Self::Empty,
        (CheckboxGroup,"getSelectedCheckbox" | "getCurrent","()Ljava/awt/Checkbox;") => Self::Get(0),
        (CheckboxGroup,"setSelectedCheckbox" | "setCurrent","(Ljava/awt/Checkbox;)V") => Self::Control(Control::SelectRadio),
        (Checkbox,"<init>","(Ljava/lang/String;Ljava/awt/CheckboxGroup;Z)V") => Self::Control(Control::Radio(2)),
        (Checkbox,"<init>","(Ljava/lang/String;ZLjava/awt/CheckboxGroup;)V") => Self::Control(Control::Radio(3)),
        (Checkbox,"setCheckboxGroup","(Ljava/awt/CheckboxGroup;)V") => Self::Control(Control::Group),
        (Checkbox,"getCheckboxGroup","()Ljava/awt/CheckboxGroup;") => Self::Get(BASE),
        (Checkbox,"setState","(Z)V") => Self::Control(Control::Check),
        (TextArea,"<init>","()V") => Self::Control(Control::Area(false,0)),
        (TextArea,"<init>","(Ljava/lang/String;)V") => Self::Control(Control::Area(true,0)),
        (TextArea,"<init>","(II)V") => Self::Control(Control::Area(false,2)),
        (TextArea,"<init>","(Ljava/lang/String;II)V") => Self::Control(Control::Area(true,2)),
        (TextArea,"<init>","(Ljava/lang/String;III)V") => Self::Control(Control::Area(true,3)),
        (TextArea,"append" | "appendText","(Ljava/lang/String;)V") => Self::Control(Control::Append),
        (TextComponent,"select","(II)V") => Self::Edit(Edit::Select),
        (TextComponent,"selectAll","()V") => Self::Edit(Edit::All),
        (TextComponent,"getSelectionStart","()I") => Self::Get(editor::START),
        (TextComponent,"getSelectionEnd","()I") => Self::Get(editor::END),
        (TextComponent,"setSelectionStart","(I)V") => Self::Edit(Edit::Boundary(true)),
        (TextComponent,"setSelectionEnd","(I)V") => Self::Edit(Edit::Boundary(false)),
        (TextComponent,"getCaretPosition","()I") => Self::Get(editor::CARET),
        (TextComponent,"setCaretPosition","(I)V") => Self::Edit(Edit::Caret),
        (TextComponent,"getSelectedText",STRING) => Self::Edit(Edit::Selected),
        (TextComponent,"isEditable","()Z") => Self::Edit(Edit::Editable(false)),
        (TextComponent,"setEditable","(Z)V") => Self::Edit(Edit::Editable(true)),
        (TextComponent,"setText","(Ljava/lang/String;)V") => Self::Edit(Edit::Set),
        (TextArea,"insert"|"insertText","(Ljava/lang/String;I)V") => Self::Edit(Edit::Replace(true)),
        (TextArea,"replaceRange"|"replaceText","(Ljava/lang/String;II)V") => Self::Edit(Edit::Replace(false)),
        (TextArea,"getRows","()I") => Self::Get(editor::ROWS),
        (TextArea,"setRows","(I)V") => Self::Set(editor::ROWS,1),
        (TextArea,"getScrollbarVisibility","()I") => Self::Get(editor::BARS),
        (TextComponent,"addTextListener","(Ljava/awt/event/TextListener;)V") => Self::Listen(ITEMS),
        (TextListener,"textValueChanged","(Ljava/awt/event/TextEvent;)V") => Self::Abstract,
        (Choice,"<init>","()V") => Self::Options(Options::Init(0)),
        (AwtList,"<init>","()V") => Self::Options(Options::Init(0)),
        (AwtList,"<init>","(I)V") => Self::Options(Options::Init(1)),
        (AwtList,"<init>","(IZ)V") => Self::Options(Options::Init(2)),
        (Choice,"getAccessibleContext","()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("COMBO_BOX"),
        (AwtList,"getAccessibleContext","()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("LIST"),
        (Choice | AwtList,"add" | "addItem","(Ljava/lang/String;)V") => Self::Options(Options::Add),
        (Choice | AwtList,"getItemCount" | "countItems","()I") => Self::Get(COUNT),
        (Choice | AwtList,"getItem","(I)Ljava/lang/String;") => Self::Options(Options::Item),
        (Choice | AwtList,"getSelectedIndex","()I") => Self::Options(Options::Index),
        (Choice | AwtList,"getSelectedItem",STRING) => Self::Options(Options::Selected),
        (Choice | AwtList,"select","(I)V") => Self::Options(Options::Select(true)),
        (Choice | AwtList,"removeAll","()V") => Self::Options(Options::Clear),
        (AwtList,"deselect","(I)V") => Self::Options(Options::Select(false)),
        (AwtList,"isIndexSelected"|"isSelected","(I)Z") => Self::Options(Options::IsSelected),
        (AwtList,"getSelectedIndexes","()[I") => Self::Options(Options::Indexes),
        (AwtList,"getSelectedItems","()[Ljava/lang/String;") => Self::Options(Options::Items),
        (AwtList,"getRows","()I") => Self::Get(COLUMNS),
        (AwtList,"isMultipleMode","()Z") => Self::Get(BASE+2),
        (Scrollbar,"<init>","()V") => Self::Control(Control::Bar(0)),
        (Scrollbar,"<init>","(I)V") => Self::Control(Control::Bar(1)),
        (Scrollbar,"<init>","(IIIII)V") => Self::Control(Control::Bar(5)),
        (Scrollbar,"getAccessibleContext","()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("SCROLL_BAR"),
        (Scrollbar,"getValueIsAdjusting","()Z") => Self::Get(BASE+7),
        (Scrollbar,"setValueIsAdjusting","(Z)V") => Self::Control(Control::Adjusting),
        (Scrollbar,"setOrientation","(I)V") => Self::Control(Control::BarOrientation),
        (Scrollbar,"getOrientation","()I") => Self::Get(BASE),
        (Scrollbar,"getValue","()I") => Self::Get(BASE+1),
        (Scrollbar,"getVisibleAmount" | "getVisible","()I") => Self::Get(BASE+2),
        (Scrollbar,"getMinimum","()I") => Self::Get(BASE+3),
        (Scrollbar,"getMaximum","()I") => Self::Get(BASE+4),
        (Scrollbar,"setValues","(IIII)V") => Self::Control(Control::Values),
        (Scrollbar,"setValue","(I)V") => Self::Control(Control::Value),
        (Scrollbar,"getUnitIncrement" | "getLineIncrement","()I") => Self::Get(BASE+5),
        (Scrollbar,"getBlockIncrement" | "getPageIncrement","()I") => Self::Get(BASE+6),
        (Scrollbar,"setUnitIncrement" | "setLineIncrement","(I)V") => Self::Control(Control::Increment(BASE+5)),
        (Scrollbar,"setBlockIncrement" | "setPageIncrement","(I)V") => Self::Control(Control::Increment(BASE+6)),
        (Scrollbar,"addAdjustmentListener","(Ljava/awt/event/AdjustmentListener;)V") => Self::Listen(ITEMS),
        (Adjustable,"getUnitIncrement" | "getBlockIncrement","()I") => Self::Abstract,
        (Adjustable,"setUnitIncrement" | "setBlockIncrement","(I)V") => Self::Abstract,
        (ScrollPaneAdjustable,"getUnitIncrement","()I") => Self::Get(4),
        (ScrollPaneAdjustable,"getBlockIncrement","()I") => Self::Get(5),
        (ScrollPaneAdjustable,"setUnitIncrement","(I)V") => Self::Control(Control::Increment(4)),
        (ScrollPaneAdjustable,"setBlockIncrement","(I)V") => Self::Control(Control::Increment(5)),
        (ScrollPane, "<init>", "()V") => Self::Scroll(Scroll::Init(false)),
        (ScrollPane, "<init>", "(I)V") => Self::Scroll(Scroll::Init(true)),
        (ScrollPane, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("SCROLL_PANE"),
        (ScrollPane, "getScrollbarDisplayPolicy", "()I") => Self::Get(scroll::POLICY),
        (ScrollPane, "getHAdjustable", "()Ljava/awt/Adjustable;") => Self::Get(scroll::H),
        (ScrollPane, "getVAdjustable", "()Ljava/awt/Adjustable;") => Self::Get(scroll::V),
        (ScrollPane, "printComponents", "(Ljava/awt/Graphics;)V") => Self::Scroll(Scroll::Print),
        (ScrollPane, "layout", "()V") => Self::Scroll(Scroll::Layout),
        (ScrollPane, "getViewportSize", "()Ljava/awt/Dimension;") => Self::Scroll(Scroll::Viewport),
        (ScrollPane, "insets", "()Ljava/awt/Insets;") => Self::Scroll(Scroll::Insets),
        (ScrollPane, "getHScrollbarHeight", "()I") => Self::Get(scroll::BAR_H),
        (ScrollPane, "getVScrollbarWidth", "()I") => Self::Get(scroll::BAR_W),
        (ScrollPane, "setLayout", "(Ljava/awt/LayoutManager;)V") => Self::Scroll(Scroll::LayoutError),
        (Adjustable, "getMinimum" | "getMaximum" | "getVisibleAmount", "()I") => Self::Abstract,
        (Adjustable, "setMinimum" | "setMaximum" | "setVisibleAmount", "(I)V") => Self::Abstract,
        (Adjustable, "removeAdjustmentListener", "(Ljava/awt/event/AdjustmentListener;)V") => Self::Abstract,
        (Scrollbar, "setMinimum", "(I)V") => Self::Control(Control::Range(BASE+3)),
        (Scrollbar, "setMaximum", "(I)V") => Self::Control(Control::Range(BASE+4)),
        (Scrollbar, "setVisibleAmount", "(I)V") => Self::Control(Control::Range(BASE+2)),
        (ScrollPaneAdjustable, "getMinimum", "()I") => Self::Constant(0),
        (ScrollPaneAdjustable, "getMaximum", "()I") => Self::Get(scroll::MAX),
        (ScrollPaneAdjustable, "getVisibleAmount", "()I") => Self::Get(scroll::EXTENT),
        (ScrollPaneAdjustable, "setMinimum" | "setMaximum" | "setVisibleAmount", "(I)V") => Self::Scroll(Scroll::SpanError),
        (ScrollPaneAdjustable, "getValueIsAdjusting", "()Z") => Self::Get(scroll::ADJUSTING),
        (ScrollPaneAdjustable, "setValueIsAdjusting", "(Z)V") => Self::Scroll(Scroll::Adjusting),
        (ScrollPaneAdjustable, "removeAdjustmentListener", "(Ljava/awt/event/AdjustmentListener;)V") => Self::Event(EventOp::Remove(3)),
        (ScrollPaneAdjustable, "getAdjustmentListeners", "()[Ljava/awt/event/AdjustmentListener;") => Self::Event(EventOp::List(3,"[Ljava/awt/event/AdjustmentListener;")),
        (ScrollPane, "getScrollPosition", "()Ljava/awt/Point;") => Self::Scroll(Scroll::Position),
        (ScrollPane, "setScrollPosition", "(II)V") => Self::Scroll(Scroll::Move(false)),
        (ScrollPane, "setScrollPosition", "(Ljava/awt/Point;)V") => Self::Scroll(Scroll::Move(true)),
        (ScrollPane, "isWheelScrollingEnabled", "()Z") => Self::Flag(scroll::NO_WHEEL,false),
        (ScrollPane, "setWheelScrollingEnabled", "(Z)V") => Self::Flag(scroll::NO_WHEEL,true),
        (Adjustable, "getOrientation" | "getValue", "()I") => Self::Abstract,
        (Adjustable, "setValue", "(I)V") => Self::Abstract,
        (Adjustable, "addAdjustmentListener", "(Ljava/awt/event/AdjustmentListener;)V") => Self::Abstract,
        (ScrollPaneAdjustable, "getOrientation", "()I") => Self::Get(1),
        (ScrollPaneAdjustable, "getValue", "()I") => Self::Get(2),
        (ScrollPaneAdjustable, "setValue", "(I)V") => Self::Scroll(Scroll::Value),
        (ScrollPaneAdjustable, "addAdjustmentListener", "(Ljava/awt/event/AdjustmentListener;)V") => Self::Listen(3),
        (AdjustmentListener, "adjustmentValueChanged", "(Ljava/awt/event/AdjustmentEvent;)V") => Self::Abstract,
        (TextEvent, "<init>", "(Ljava/lang/Object;I)V") => Self::Event(EventOp::New),
        (ItemEvent, "<init>", "(Ljava/awt/ItemSelectable;ILjava/lang/Object;I)V") => Self::Event(EventOp::Item),
        (AdjustmentEvent, "<init>", "(Ljava/awt/Adjustable;III)V") => Self::Event(EventOp::Adjustment(false)),
        (AdjustmentEvent, "<init>", "(Ljava/awt/Adjustable;IIIZ)V") => Self::Event(EventOp::Adjustment(true)),
        (AdjustmentEvent, "getValue", "()I") => Self::Get(2),
        (AdjustmentEvent, "getAdjustable", "()Ljava/awt/Adjustable;") => Self::Get(0),
        (AdjustmentEvent, "getAdjustmentType", "()I") => Self::Get(3),
        (AdjustmentEvent, "getValueIsAdjusting", "()Z") => Self::Get(4),
        (Frame, "<init>", "()V") => Self::Init(true, false),
        (Frame, "<init>", "(Ljava/lang/String;)V") => Self::Init(true, true),
        (Button | Label | TextField | Checkbox, "<init>", "()V") => Self::Init(false, false),
        (Button | Label | TextField | Checkbox, "<init>", "(Ljava/lang/String;)V") => Self::Init(false, true),
        (TextField, "<init>", "(I)V") => Self::TextInit(false),
        (TextField, "<init>", "(Ljava/lang/String;I)V") => Self::TextInit(true),
        (Checkbox, "<init>", "(Ljava/lang/String;Z)V") => Self::CheckInit,
        (ItemSelectable, "getSelectedObjects", "()[Ljava/lang/Object;") => Self::Abstract,
        (ItemSelectable, "addItemListener" | "removeItemListener", "(Ljava/awt/event/ItemListener;)V") => Self::Abstract,
        (Checkbox | CheckboxMenuItem | Choice | AwtList, "getSelectedObjects", "()[Ljava/lang/Object;") => Self::Options(Options::Objects(class)),
        (Checkbox | CheckboxMenuItem, "getState", "()Z") => Self::Get(CHECKED),
        (CheckboxMenuItem, "setState", "(Z)V") => Self::Set(CHECKED,1),
        (TextArea | TextField, "getColumns", "()I") => Self::Get(COLUMNS),
        (TextArea | TextField, "setColumns", "(I)V") => Self::Set(COLUMNS,1),
        (Frame, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("FRAME"),
        (Button, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("PUSH_BUTTON"),
        (TextComponent, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("TEXT"),
        (Checkbox, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("CHECK_BOX"),
        (Label, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("LABEL"),
        (Container | Component | BorderLayout | CardLayout, "<init>", "()V") => Self::Empty,
        (FlowLayout, "<init>", "()V") => Self::Flow(0),
        (FlowLayout, "<init>", "(I)V") => Self::Flow(1),
        (FlowLayout, "<init>", "(III)V") => Self::Flow(3),
        (FlowLayout, "getAlignOnBaseline", "()Z") => Self::Get(3),
        (FlowLayout, "setAlignOnBaseline", "(Z)V") => Self::Set(3, 1),
        (Container, "getInsets" | "insets", "()Ljava/awt/Insets;") => Self::Insets(name == "getInsets"),
        (LayoutManager, "preferredLayoutSize" | "minimumLayoutSize", "(Ljava/awt/Container;)Ljava/awt/Dimension;") => Self::Abstract,
        (LayoutManager, "layoutContainer", "(Ljava/awt/Container;)V") => Self::Abstract,
        (BorderLayout, "preferredLayoutSize" | "minimumLayoutSize", "(Ljava/awt/Container;)Ljava/awt/Dimension;") => Self::Border(border::Op::Measure(name == "preferredLayoutSize")),
        (FlowLayout | GridLayout | CardLayout | GridBagLayout,
            "preferredLayoutSize" | "minimumLayoutSize", "(Ljava/awt/Container;)Ljava/awt/Dimension;") => Self::LayoutSize(name == "preferredLayoutSize"),
        (FlowLayout, "getAlignment", "()I") => Self::Get(layout::ALIGN),
        (FlowLayout, "setAlignment", "(I)V") => Self::Set(layout::ALIGN, 1),
        (GridLayout, "<init>", "()V") => Self::Grid(0),
        (GridLayout, "<init>", "(II)V") => Self::Grid(2),
        (GridLayout, "<init>", "(IIII)V") => Self::Grid(4),
        (GridLayout, "getRows", "()I") => Self::Get(layout::ROWS),
        (GridLayout, "getColumns", "()I") => Self::Get(layout::COLS),
        (GridLayout, "setRows", "(I)V") => Self::GridAxis(layout::ROWS),
        (GridLayout, "setColumns", "(I)V") => Self::GridAxis(layout::COLS),
        (GridBagLayout, "<init>", "()V") => Self::Empty,
        (GridBagConstraints, "<init>", "()V") => Self::Bag(bag::Operation::Init),
        (GridBagConstraints, "<init>", "(IIIIDDIILjava/awt/Insets;II)V") => Self::Set(0,11),
        (GridBagConstraints, "clone", "()Ljava/lang/Object;") => Self::Bag(bag::Operation::Clone),
        (GridBagLayout, "getConstraints", "(Ljava/awt/Component;)Ljava/awt/GridBagConstraints;") => Self::Bag(bag::Operation::Get),
        (GridBagLayout, "setConstraints", "(Ljava/awt/Component;Ljava/awt/GridBagConstraints;)V") => Self::Bag(bag::Operation::Set),
        (CardLayout, "next", "(Ljava/awt/Container;)V") => Self::Card(card::Op::Next),
        (CardLayout, "previous", "(Ljava/awt/Container;)V") => Self::Card(card::Op::Previous),
        (CardLayout, "first", "(Ljava/awt/Container;)V") => Self::Card(card::Op::First),
        (CardLayout, "last", "(Ljava/awt/Container;)V") => Self::Card(card::Op::Last),
        (CardLayout, "show", "(Ljava/awt/Container;Ljava/lang/String;)V") => Self::Card(card::Op::Show),
        (BorderLayout | CardLayout, "<init>", "(II)V") => Self::Set(layout::HGAP, 2),
        (GridLayout | FlowLayout | BorderLayout | CardLayout, "getHgap", "()I") => Self::Get(layout::HGAP),
        (GridLayout | FlowLayout | BorderLayout | CardLayout, "getVgap", "()I") => Self::Get(layout::VGAP),
        (GridLayout | FlowLayout | BorderLayout | CardLayout, "setHgap", "(I)V") => Self::Set(layout::HGAP, 1),
        (GridLayout | FlowLayout | BorderLayout | CardLayout, "setVgap", "(I)V") => Self::Set(layout::VGAP, 1),
        (Frame, "setTitle", "(Ljava/lang/String;)V") => Self::Property(Property::Set(TEXT, "title")),
        (Frame, "getIconImage", "()Ljava/awt/Image;") => Self::Icons(icons::Op::First),
        (Window | Frame, "setIconImage", "(Ljava/awt/Image;)V") => Self::Icons(icons::Op::Single),
        (Window, "getIconImages", "()Ljava/util/List;") => Self::Icons(icons::Op::Snapshot),
        (Window, "setIconImages", "(Ljava/util/List;)V") => Self::Icons(icons::Op::Replace),
        (Frame, "getTitle", STRING) => Self::Get(TEXT),
        (Label, "<init>", "(Ljava/lang/String;I)V") => Self::Control(Control::Alignment(true)),
        (Label, "setAlignment", "(I)V") => Self::Control(Control::Alignment(false)),
        (Label, "getAlignment", "()I") => Self::Get(COLUMNS),
        (Label, "setText", "(Ljava/lang/String;)V") => Self::Set(TEXT, 1),
        (Label | TextComponent, "getText", STRING) => Self::Get(TEXT),
        (Button | Checkbox | MenuItem, "setLabel", "(Ljava/lang/String;)V") => Self::Set(TEXT, 1),
        (Button | Checkbox | MenuItem, "getLabel", STRING) => Self::Get(TEXT),
        (MenuComponent, "getParent", "()Ljava/awt/MenuContainer;") => Self::Get(PARENT),
        (MenuBar | Menu | MenuItem | CheckboxMenuItem | PopupMenu, "<init>", "()V") => Self::Init(false,false),
        (Menu | MenuItem | CheckboxMenuItem | PopupMenu, "<init>", "(Ljava/lang/String;)V") => Self::Init(false,true),
        (Menu, "<init>", "(Ljava/lang/String;Z)V") => Self::MenuOp(menu::Operation::TearOff),
        (Menu, "isTearOff", "()Z") => Self::Get(CHECKED),
        (MenuItem, "<init>", "(Ljava/lang/String;Ljava/awt/MenuShortcut;)V") => Self::MenuOp(menu::Operation::ShortcutInit),
        (MenuItem, "setShortcut", "(Ljava/awt/MenuShortcut;)V") => Self::MenuOp(menu::Operation::Shortcut),
        (MenuItem, "getShortcut", "()Ljava/awt/MenuShortcut;") => Self::Get(SHORTCUT),
        (MenuItem, "deleteShortcut", "()V") => Self::MenuOp(menu::Operation::DeleteShortcut),
        (MenuShortcut, "<init>", "(I)V") => Self::Set(0,1),
        (MenuShortcut, "<init>", "(IZ)V") => Self::Set(0,2),
        (MenuShortcut, "equals", "(Ljava/awt/MenuShortcut;)Z" | "(Ljava/lang/Object;)Z") => Self::Shortcut(shortcut::Op::Equal(descriptor == "(Ljava/lang/Object;)Z")),
        (MenuShortcut, "hashCode", "()I") => Self::Shortcut(shortcut::Op::Hash),
        (MenuShortcut, "toString" | "paramString", STRING) => Self::Shortcut(shortcut::Op::Describe(name == "paramString")),
        (MenuBar, "shortcuts", "()Ljava/util/Enumeration;") => Self::Shortcut(shortcut::Op::List),
        (MenuBar, "getShortcutMenuItem", "(Ljava/awt/MenuShortcut;)Ljava/awt/MenuItem;") => Self::Shortcut(shortcut::Op::Find),
        (MenuBar, "deleteShortcut", "(Ljava/awt/MenuShortcut;)V") => Self::Shortcut(shortcut::Op::Delete),
        (MenuShortcut, "getKey", "()I") => Self::Get(0),
        (MenuShortcut, "usesShiftModifier", "()Z") => Self::Get(1),
        (Frame, "setMenuBar", "(Ljava/awt/MenuBar;)V") => Self::MenuOp(menu::Operation::Attach(BAR)),
        (Frame, "getMenuBar", "()Ljava/awt/MenuBar;") => Self::Get(BAR),
        (Component, "add", "(Ljava/awt/PopupMenu;)V") => Self::MenuOp(menu::Operation::Attach(POPUP)),
        (PopupMenu, "show", "(Ljava/awt/Component;II)V") => Self::MenuOp(menu::Operation::Show),
        (MenuBar, "add", "(Ljava/awt/Menu;)Ljava/awt/Menu;") => Self::MenuOp(menu::Operation::Append),
        (MenuBar, "getMenuCount" | "countMenus", "()I") => Self::Get(COUNT),
        (MenuBar, "getMenu", "(I)Ljava/awt/Menu;") => Self::MenuOp(menu::Operation::At),
        (Menu, "getItemCount" | "countItems", "()I") => Self::Get(COUNT),
        (Menu, "getItem", "(I)Ljava/awt/MenuItem;") => Self::MenuOp(menu::Operation::At),
        (Menu, "add", "(Ljava/awt/MenuItem;)Ljava/awt/MenuItem;") => Self::MenuOp(menu::Operation::Append),
        (Menu, "add", "(Ljava/lang/String;)V") => Self::MenuOp(menu::Operation::AddLabel),
        (Menu, "addSeparator", "()V") => Self::MenuOp(menu::Operation::Separator),
        (Menu | MenuBar, "remove", "(I)V") => Self::MenuOp(menu::Operation::RemoveIndex),
        (Menu | MenuBar, "remove", "(Ljava/awt/MenuComponent;)V") => Self::MenuOp(menu::Operation::Remove),
        (Menu, "removeAll", "()V") => Self::MenuOp(menu::Operation::Clear),
        (MenuComponent, "getFont", "()Ljava/awt/Font;") => Self::Get(FONT),
        (MenuComponent, "setFont", "(Ljava/awt/Font;)V") => Self::Set(FONT,1),
        (MenuBar, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("MENU_BAR"),
        (Menu, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("MENU"),
        (PopupMenu, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("POPUP_MENU"),
        (MenuItem, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("MENU_ITEM"),
        (CheckboxMenuItem, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("CHECK_BOX"),
        (CheckboxMenuItem, "<init>", "(Ljava/lang/String;Z)V") => Self::CheckInit,
        (MenuItem, "isEnabled", "()Z") => Self::Flag(DISABLED,false),
        (Choice | AwtList | CheckboxMenuItem | Checkbox, "addItemListener", "(Ljava/awt/event/ItemListener;)V") => Self::Listen(ITEMS),
        (ItemListener, "itemStateChanged", ITEM) => Self::Abstract,
        (ItemEvent, "getStateChange", "()I") => Self::Get(3),
        (ItemEvent, "getItem", "()Ljava/lang/Object;") => Self::Get(2),
        (ItemEvent, "getItemSelectable", "()Ljava/awt/ItemSelectable;") => Self::Get(0),
        (Button | MenuItem, "setActionCommand", "(Ljava/lang/String;)V") => Self::Set(COMMAND, 1),
        (Button | MenuItem, "getActionCommand", STRING) => Self::ActionCommand,
        (AwtList | Button | MenuItem | TextField, "addActionListener", "(Ljava/awt/event/ActionListener;)V") => Self::Listen(LISTENERS),
        (ActionListener, "actionPerformed", ACTION) => Self::Abstract,
        (AWTEvent, "getID", "()I") => Self::Get(1),
        (ActionEvent, "getActionCommand", STRING) => Self::Get(2),
        (ContainerAdapter,"<init>","()V") => Self::Empty,
        (ContainerListener,"componentAdded" | "componentRemoved","(Ljava/awt/event/ContainerEvent;)V") => Self::Abstract,
        (ContainerAdapter,"componentAdded" | "componentRemoved","(Ljava/awt/event/ContainerEvent;)V") => Self::Empty,
        (ContainerEvent,"<init>","(Ljava/awt/Component;ILjava/awt/Component;)V") => Self::Tree(Tree::New),
        (ContainerEvent,"getContainer","()Ljava/awt/Container;") => Self::Get(0),
        (ContainerEvent,"getChild","()Ljava/awt/Component;") => Self::Get(2),
        (Container,"addContainerListener","(Ljava/awt/event/ContainerListener;)V") => Self::Listen(container::LISTENERS),
        (Container,"removeContainerListener","(Ljava/awt/event/ContainerListener;)V") => Self::Event(EventOp::Remove(container::LISTENERS)),
        (Container,"getContainerListeners","()[Ljava/awt/event/ContainerListener;") => Self::Event(EventOp::List(container::LISTENERS,"[Ljava/awt/event/ContainerListener;")),
        (Container,"isAncestorOf","(Ljava/awt/Component;)Z") => Self::Tree(Tree::Ancestor),
        (Container,"removeAll","()V") => Self::Tree(Tree::Clear),
        (Container,"getComponents","()[Ljava/awt/Component;") => Self::Tree(Tree::All),
        (Container,"setComponentZOrder","(Ljava/awt/Component;I)V") => Self::Tree(Tree::SetOrder),
        (Container,"moveChild",MOVE) => Self::Tree(Tree::Move),
        (Container,"detachChild",DETACH) => Self::MenuOp(menu::Operation::Detach),
        (Container,"getComponentZOrder","(Ljava/awt/Component;)I") => Self::Tree(Tree::Order),
        (Container,"addImpl","(Ljava/awt/Component;Ljava/lang/Object;I)V") => Self::Tree(Tree::Insert),
        (Container,"add","(Ljava/awt/Component;I)Ljava/awt/Component;") => Self::Tree(Tree::Add(false,false,true)),
        (Container,"add","(Ljava/awt/Component;Ljava/lang/Object;I)V") => Self::Tree(Tree::Add(false,true,true)),
        (Container, "add", "(Ljava/awt/Component;)Ljava/awt/Component;") => Self::Tree(Tree::Add(false,false,false)),
        (Container, "add", "(Ljava/awt/Component;Ljava/lang/Object;)V") => Self::Tree(Tree::Add(false,true,false)),
        (Container, "add", "(Ljava/lang/String;Ljava/awt/Component;)Ljava/awt/Component;") => Self::Tree(Tree::Add(true,true,false)),
        (Container, "getComponentCount", "()I") => Self::Tree(Tree::Count),
        (Container, "countComponents", "()I") => Self::Get(COUNT),
        (Container, "getLayout", "()Ljava/awt/LayoutManager;") => Self::Get(LAYOUT),
        (Container, "setLayout", "(Ljava/awt/LayoutManager;)V") => Self::Set(LAYOUT, 1),
        (Component, "setSize", "(II)V") => Self::Event(EventOp::Delegate("resize", "(II)V", 2)),
        (Component, "resize", "(II)V") => Self::Event(EventOp::PartialBounds(WIDTH)),
        (Component, "setSize", "(Ljava/awt/Dimension;)V") => Self::Event(EventOp::Delegate("resize", "(Ljava/awt/Dimension;)V", 1)),
        (Component, "resize", "(Ljava/awt/Dimension;)V") => Self::Event(EventOp::ObjectBounds(WIDTH,2)),
        (Component, "getSize", "()Ljava/awt/Dimension;") => Self::Event(EventOp::Delegate("size", "()Ljava/awt/Dimension;", 0)),
        (Component, "size", "()Ljava/awt/Dimension;") => Self::Geometry(Geo::Copy(WIDTH,false)),
        (Component, "getSize", "(Ljava/awt/Dimension;)Ljava/awt/Dimension;") => Self::Geometry(Geo::Copy(WIDTH,true)),
        (Component, "getLocationOnScreen", "()Ljava/awt/Point;") => Self::Geometry(Geo::Screen),
        (Component, "getLocation", "()Ljava/awt/Point;") => Self::Event(EventOp::Delegate("location", "()Ljava/awt/Point;", 0)),
        (Component, "location", "()Ljava/awt/Point;") => Self::Geometry(Geo::Copy(X,false)),
        (Component, "getLocation", "(Ljava/awt/Point;)Ljava/awt/Point;") => Self::Geometry(Geo::Copy(X,true)),
        (Component, "getBounds", "()Ljava/awt/Rectangle;") => Self::Event(EventOp::Delegate("bounds", "()Ljava/awt/Rectangle;", 0)),
        (Component, "bounds", "()Ljava/awt/Rectangle;") => Self::Geometry(Geo::Copy(0,false)),
        (Component, "getBounds", "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;") => Self::Geometry(Geo::Copy(0,true)),
        (Component, "contains", "(II)Z") => Self::Event(EventOp::Delegate("inside", "(II)Z", 2)),
        (Component, "inside", "(II)Z") => Self::Geometry(Geo::Contains(false)),
        (Component, "contains", "(Ljava/awt/Point;)Z") => Self::Geometry(Geo::Contains(true)),
        (Component, "getComponentAt", "(II)Ljava/awt/Component;") => Self::Event(EventOp::Delegate("locate", "(II)Ljava/awt/Component;", 2)),
        (Component, "locate", "(II)Ljava/awt/Component;") => Self::Geometry(Geo::Hit(false,false)),
        (Component, "getComponentAt", "(Ljava/awt/Point;)Ljava/awt/Component;") => Self::Geometry(Geo::Hit(false,true)),
        (Container, "findComponentAt", "(II)Ljava/awt/Component;") => Self::Geometry(Geo::Hit(true,false)),
        (Container, "findComponentAt", "(Ljava/awt/Point;)Ljava/awt/Component;") => Self::Geometry(Geo::Hit(true,true)),
        (Component | MenuComponent, "getName", STRING) => Self::Property(Property::Name(class == MenuComponent)),
        (Component | MenuComponent, "setName", "(Ljava/lang/String;)V") => Self::Property(Property::Set(NAME, "name")),
        (Component, "isPreferredSizeSet", "()Z") => Self::Style(Style::IsSet(PREFERRED)),
        (Component, "isMinimumSizeSet", "()Z") => Self::Style(Style::IsSet(MINIMUM)),
        (Component, "isMaximumSizeSet", "()Z") => Self::Style(Style::IsSet(MAXIMUM)),
        (Component, "getMaximumSize", "()Ljava/awt/Dimension;") => Self::Geometry(Geo::Size(MAXIMUM)),
        (Component, "setMaximumSize", "(Ljava/awt/Dimension;)V") => Self::Property(Property::Set(MAXIMUM, "maximumSize")),
        (Component, "getAlignmentX" | "getAlignmentY", "()F") => Self::Geometry(Geo::Alignment(Some(name == "getAlignmentX"))),
        (LayoutManager2, "maximumLayoutSize", "(Ljava/awt/Container;)Ljava/awt/Dimension;") => Self::Abstract,
        (LayoutManager2, "getLayoutAlignmentX" | "getLayoutAlignmentY", "(Ljava/awt/Container;)F") => Self::Abstract,
        (LayoutManager2, "invalidateLayout", "(Ljava/awt/Container;)V") => Self::Abstract,
        (GridBagLayout | CardLayout | BorderLayout, "maximumLayoutSize", "(Ljava/awt/Container;)Ljava/awt/Dimension;") => Self::Geometry(Geo::LayoutMaximum),
        (GridBagLayout | CardLayout | BorderLayout, "getLayoutAlignmentX" | "getLayoutAlignmentY", "(Ljava/awt/Container;)F") => Self::Geometry(Geo::Alignment(None)),
        (GridBagLayout | CardLayout | BorderLayout, "invalidateLayout", "(Ljava/awt/Container;)V") => Self::Empty,
        (Component, "getPreferredSize" | "preferredSize", "()Ljava/awt/Dimension;") => Self::Geometry(Geo::Size(PREFERRED)),
        (Component, "getMinimumSize" | "minimumSize", "()Ljava/awt/Dimension;") => Self::Geometry(Geo::Size(MINIMUM)),
        (Component, "setPreferredSize", "(Ljava/awt/Dimension;)V") => Self::Property(Property::Set(PREFERRED, "preferredSize")),
        (Component, "setMinimumSize", "(Ljava/awt/Dimension;)V") => Self::Property(Property::Set(MINIMUM, "minimumSize")),
        (Component, "getBaseline", "(II)I") => Self::Baseline,
        (Component, "getBaselineResizeBehavior", "()Ljava/awt/Component$BaselineResizeBehavior;") => Self::ResizeBehavior,
        (FocusCause, "values", "()[Ljava/awt/event/FocusEvent$Cause;") => Self::WidgetEnum(class, false),
        (FocusCause, "valueOf", "(Ljava/lang/String;)Ljava/awt/event/FocusEvent$Cause;") => Self::WidgetEnum(class, true),
        (WindowType, "values", "()[Ljava/awt/Window$Type;") => Self::WidgetEnum(class, false),
        (WindowType, "valueOf", "(Ljava/lang/String;)Ljava/awt/Window$Type;") => Self::WidgetEnum(class, true),
        (ModalityType, "values", "()[Ljava/awt/Dialog$ModalityType;") => Self::WidgetEnum(class, false),
        (ModalityType, "valueOf", "(Ljava/lang/String;)Ljava/awt/Dialog$ModalityType;") => Self::WidgetEnum(class, true),
        (ModalExclusionType, "values", "()[Ljava/awt/Dialog$ModalExclusionType;") => Self::WidgetEnum(class, false),
        (ModalExclusionType, "valueOf", "(Ljava/lang/String;)Ljava/awt/Dialog$ModalExclusionType;") => Self::WidgetEnum(class, true),
        (BaselineResizeBehavior, "values", "()[Ljava/awt/Component$BaselineResizeBehavior;") => Self::WidgetEnum(class, false),
        (BaselineResizeBehavior, "valueOf", "(Ljava/lang/String;)Ljava/awt/Component$BaselineResizeBehavior;") => Self::WidgetEnum(class, true),
        (Component, "applyComponentOrientation", "(Ljava/awt/ComponentOrientation;)V") => Self::Geometry(Geo::Apply),
        (Component, "setComponentOrientation", "(Ljava/awt/ComponentOrientation;)V") => Self::Property(Property::Set(ORIENTATION, "componentOrientation")),
        (Component, "getComponentOrientation", "()Ljava/awt/ComponentOrientation;") => Self::Geometry(Geo::Orientation),
        (ComponentOrientation, "isLeftToRight", "()Z") => Self::OrientationBit(4),
        (ComponentOrientation, "isHorizontal", "()Z") => Self::OrientationBit(2),
        (GridBagLayout, "getLayoutOrigin", "()Ljava/awt/Point;") => Self::Measure(measurement::Query::Origin),
        (GridBagLayout, "getLayoutDimensions", "()[[I") => Self::Measure(measurement::Query::Axes(false)),
        (GridBagLayout, "getLayoutWeights", "()[[D") => Self::Measure(measurement::Query::Axes(true)),
        (GridBagLayout, "location", "(II)Ljava/awt/Point;") => Self::Measure(measurement::Query::Location),
        (Component, "setBounds", "(Ljava/awt/Rectangle;)V") => Self::Event(EventOp::ObjectBounds(X,4)),
        (Component, "setLocation", "(Ljava/awt/Point;)V") => Self::Event(EventOp::ObjectBounds(X,2)),
        (Component, "setBounds", "(IIII)V") => Self::Event(EventOp::Delegate("reshape", "(IIII)V", 4)),
        (Window, "setMinimumSize", "(Ljava/awt/Dimension;)V") => Self::WindowOp(window::Operation::Minimum),
        (Window, "reshape", "(IIII)V") => Self::WindowOp(window::Operation::Reshape),
        (Component, "reshape", "(IIII)V") => Self::Event(EventOp::Reshape),
        (Component, "setLocation", "(II)V") => Self::Event(EventOp::Delegate("move", "(II)V", 2)),
        (Component, "move", "(II)V") => Self::Event(EventOp::PartialBounds(X)),
        (Component, "getX", "()I") => Self::Geometry(Geo::Axis(X)),
        (Component, "getY", "()I") => Self::Geometry(Geo::Axis(Y)),
        (Component, "getWidth", "()I") => Self::Geometry(Geo::Axis(WIDTH)),
        (Component, "getHeight", "()I") => Self::Geometry(Geo::Axis(HEIGHT)),
        (Component, "getParent", "()Ljava/awt/Container;") => Self::Get(PARENT),
        (Component, "setVisible", "(Z)V") => Self::Event(EventOp::Delegate("show", "(Z)V", 1)),
        (Component, "show", "(Z)V") => Self::Event(EventOp::Show),
        (Component, "show" | "hide", "()V") => Self::Event(EventOp::Visible(name == "show")),
        (Component, "isVisible", "()Z") => Self::Flag(HIDDEN, false),
        (Component | MenuItem, "setEnabled" | "enable", "(Z)V") => Self::Enabled(class, None, name == "setEnabled"),
        (Component | MenuItem, "enable" | "disable", "()V") => Self::Enabled(class, Some(name == "enable"), false),
        (Component, "isEnabled", "()Z") => Self::Flag(DISABLED, false),
        (Frame, "<init>", "(Ljava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "()V", 1)),
        (Frame, "<init>", "(Ljava/lang/String;Ljava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "(Ljava/lang/String;)V", 2)),
        (Window, "<init>", "(Ljava/awt/Window;Ljava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "(Ljava/awt/Window;)V", 2)),
        (Dialog, "<init>", "(Ljava/awt/Frame;Ljava/lang/String;ZLjava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "(Ljava/awt/Frame;Ljava/lang/String;Z)V", 4)),
        (Dialog, "<init>", "(Ljava/awt/Dialog;Ljava/lang/String;ZLjava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "(Ljava/awt/Dialog;Ljava/lang/String;Z)V", 4)),
        (Dialog, "<init>", "(Ljava/awt/Window;Ljava/lang/String;Ljava/awt/Dialog$ModalityType;Ljava/awt/GraphicsConfiguration;)V") => Self::WindowOp(window::Operation::Configured(class, "(Ljava/awt/Window;Ljava/lang/String;Ljava/awt/Dialog$ModalityType;)V", 4)),
        (Window, "<init>", "(Ljava/awt/Frame;)V" | "(Ljava/awt/Window;)V") => Self::WindowOp(window::Operation::Init(false, window::Mode::Absent)),
        (Window, "getType", "()Ljava/awt/Window$Type;") => Self::WindowOp(window::Operation::GetType),
        (Window, "setType", "(Ljava/awt/Window$Type;)V") => Self::WindowOp(window::Operation::SetType),
        (Window, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("WINDOW"),
        (Window, "getParent", "()Ljava/awt/Container;") => Self::Get(window::OWNER),
        (Window, "getOpacity", "()F") => Self::Get(window::OPACITY),
        (Window | Frame | Dialog, "setOpacity", "(F)V") => Self::WindowOp(window::Operation::Opacity),
        (Frame | Dialog, "setUndecorated", "(Z)V") => Self::WindowOp(window::Operation::Decorate),
        (Frame | Dialog, "isUndecorated", "()Z") => Self::Get(window::BARE),
        (Dialog, "<init>", "(Ljava/awt/Frame;)V" | "(Ljava/awt/Dialog;)V" | "(Ljava/awt/Window;)V") => Self::WindowOp(window::Operation::Init(false, window::Mode::Absent)),
        (Dialog, "<init>", "(Ljava/awt/Frame;Z)V") => Self::WindowOp(window::Operation::Init(false, window::Mode::Boolean)),
        (Dialog, "<init>", "(Ljava/awt/Frame;Ljava/lang/String;)V" | "(Ljava/awt/Dialog;Ljava/lang/String;)V" | "(Ljava/awt/Window;Ljava/lang/String;)V") => Self::WindowOp(window::Operation::Init(true, window::Mode::Absent)),
        (Dialog, "<init>", "(Ljava/awt/Frame;Ljava/lang/String;Z)V" | "(Ljava/awt/Dialog;Ljava/lang/String;Z)V") => Self::WindowOp(window::Operation::Init(true, window::Mode::Boolean)),
        (Dialog, "getTitle", STRING) => Self::Get(TEXT),
        (Dialog, "setTitle", "(Ljava/lang/String;)V") => Self::Property(Property::Set(TEXT, "title")),
        (Dialog, "<init>", "(Ljava/awt/Window;Ljava/awt/Dialog$ModalityType;)V") => Self::WindowOp(window::Operation::Init(false, window::Mode::Type)),
        (Dialog, "<init>", "(Ljava/awt/Window;Ljava/lang/String;Ljava/awt/Dialog$ModalityType;)V") => Self::WindowOp(window::Operation::Init(true, window::Mode::Type)),
        (Dialog, "getModalityType", "()Ljava/awt/Dialog$ModalityType;") => Self::WindowOp(window::Operation::GetModality),
        (Dialog, "setModalityType", "(Ljava/awt/Dialog$ModalityType;)V") => Self::WindowOp(window::Operation::SetModality),
        (Window, "getModalExclusionType", "()Ljava/awt/Dialog$ModalExclusionType;") => Self::WindowOp(window::Operation::GetExclusion),
        (Window, "setModalExclusionType", "(Ljava/awt/Dialog$ModalExclusionType;)V") => Self::Empty,
        (Dialog, "isModal", "()Z") => Self::Get(CHECKED),
        (Dialog, "setModal", "(Z)V") => Self::Set(CHECKED,1),
        (Dialog, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Accessible("DIALOG"),
        (Frame, "getFrames", "()[Ljava/awt/Frame;") => Self::WindowOp(window::Operation::List(window::Filter::Frames)),
        (Window, "getWindows", "()[Ljava/awt/Window;") => Self::WindowOp(window::Operation::List(window::Filter::All)),
        (Window, "getOwnerlessWindows", "()[Ljava/awt/Window;") => Self::WindowOp(window::Operation::List(window::Filter::Ownerless)),
        (Window, "getOwnedWindows", "()[Ljava/awt/Window;") => Self::WindowOp(window::Operation::List(window::Filter::Owned)),
        (Window, "isAlwaysOnTop", "()Z") => Self::WindowOp(window::Operation::IsAlwaysOnTop),
        (Window, "setAlwaysOnTop", "(Z)V") => Self::WindowOp(window::Operation::AlwaysOnTop),
        (Window, "toFront", "()V") => Self::WindowOp(window::Operation::Order(true)),
        (Window, "toBack", "()V") => Self::WindowOp(window::Operation::Order(false)),
        (Window, "isActive", "()Z") => Self::WindowOp(window::Operation::Active(false)),
        (Window, "getFocusableWindowState", "()Z") => Self::Get(window::FOCUSABLE),
        (Window, "setFocusableWindowState", "(Z)V") => Self::Property(Property::Set(window::FOCUSABLE, "focusableWindowState")),
        (Window, "isFocusableWindow", "()Z") => Self::Focus(Focus::FocusableWindow),
        (Window, "isAutoRequestFocus", "()Z") => Self::Get(window::AUTO_REQUEST),
        (Window, "setAutoRequestFocus", "(Z)V") => Self::Set(window::AUTO_REQUEST, 1),
        (Window, "isFocused", "()Z") => Self::WindowOp(window::Operation::Focused),
        (KeyboardFocusManager,"getActiveWindow","()Ljava/awt/Window;") => Self::WindowOp(window::Operation::Active(true)),
        (Window, "addWindowFocusListener", "(Ljava/awt/event/WindowFocusListener;)V") => Self::Listen(window::FOCUS),
        (Window, "getWindowFocusListeners", "()[Ljava/awt/event/WindowFocusListener;") => Self::Event(EventOp::List(window::FOCUS,"[Ljava/awt/event/WindowFocusListener;")),
        (Window, "removeWindowFocusListener", "(Ljava/awt/event/WindowFocusListener;)V") => Self::Event(EventOp::Remove(window::FOCUS)),
        (WindowFocusListener,"windowGainedFocus"|"windowLostFocus",WINDOW_EVENT) => Self::Abstract,
        (WindowAdapter,"windowGainedFocus"|"windowLostFocus",WINDOW_EVENT) => Self::Empty,
        (Window, "getOwner", "()Ljava/awt/Window;") => Self::Get(window::OWNER),
        (Window, "pack", "()V") => Self::WindowOp(window::Operation::Pack),
        (Window, "setVisible", "(Z)V") => Self::Event(EventOp::Delegate("show", "(Z)V", 1)),
        (Window, "show", "()V") => Self::WindowOp(window::Operation::Show),
        (Window, "hide", "()V") => Self::WindowOp(window::Operation::Hide),
        (Window, "dispose", "()V") => Self::WindowOp(window::Operation::Dispose),
        (Frame | Dialog, "isResizable", "()Z") => Self::Flag(window::FIXED,false),
        (Frame | Dialog, "setResizable", "(Z)V") => Self::Flag(window::FIXED,true),
        (Window, "addWindowListener", "(Ljava/awt/event/WindowListener;)V") => Self::Listen(window::LISTENERS),
        (Window, "isLocationByPlatform", "()Z") => Self::Get(window::PLATFORM),
        (Window, "setLocationByPlatform", "(Z)V") => Self::WindowOp(window::Operation::Platform),
        (Window, "setLocationRelativeTo", "(Ljava/awt/Component;)V") => Self::FrameOp(FrameOp::Relative),
        (Frame, "setMaximizedBounds", "(Ljava/awt/Rectangle;)V") => Self::Set(frame::MAXIMIZED_BOUNDS, 1),
        (Frame, "getMaximizedBounds", "()Ljava/awt/Rectangle;") => Self::Get(frame::MAXIMIZED_BOUNDS),
        (Frame, "setState", "(I)V") => Self::FrameOp(FrameOp::Change(true)),
        (Frame, "setExtendedState", "(I)V") => Self::FrameOp(FrameOp::Change(false)),
        (Frame, "getState", "()I") => Self::FrameOp(FrameOp::Icon),
        (Frame, "getExtendedState", "()I") => Self::Get(frame::STATE),
        (Window, "addWindowStateListener", "(Ljava/awt/event/WindowStateListener;)V") => Self::Listen(frame::LISTENERS),
        (Window, "getWindowStateListeners", "()[Ljava/awt/event/WindowStateListener;") => Self::Event(EventOp::List(frame::LISTENERS,"[Ljava/awt/event/WindowStateListener;")),
        (Window, "removeWindowStateListener", "(Ljava/awt/event/WindowStateListener;)V") => Self::Event(EventOp::Remove(frame::LISTENERS)),
        (WindowStateListener,"windowStateChanged",WINDOW_EVENT) => Self::Abstract,
        (WindowAdapter,"windowStateChanged",WINDOW_EVENT) => Self::Empty,
        (WindowEvent,"<init>","(Ljava/awt/Window;I)V") => Self::FrameOp(FrameOp::Event(false,false)),
        (WindowEvent,"<init>","(Ljava/awt/Window;III)V") => Self::FrameOp(FrameOp::Event(false,true)),
        (WindowEvent,"<init>","(Ljava/awt/Window;ILjava/awt/Window;)V") => Self::FrameOp(FrameOp::Event(true,false)),
        (WindowEvent,"<init>","(Ljava/awt/Window;ILjava/awt/Window;II)V") => Self::FrameOp(FrameOp::Event(true,true)),
        (WindowEvent,"getOldState","()I") => Self::Get(2),
        (WindowEvent,"getNewState","()I") => Self::Get(3),
        (WindowEvent,"getOppositeWindow","()Ljava/awt/Window;") => Self::Get(4),
        (WindowAdapter, "<init>", "()V") => Self::Empty,
        (WindowListener, "windowOpened" | "windowClosing" | "windowClosed" | "windowIconified" | "windowDeiconified" | "windowActivated" | "windowDeactivated", WINDOW_EVENT) => Self::Abstract,
        (WindowAdapter, "windowOpened" | "windowClosing" | "windowClosed" | "windowIconified" | "windowDeiconified" | "windowActivated" | "windowDeactivated", WINDOW_EVENT) => Self::Empty,
        (WindowEvent, "getWindow", "()Ljava/awt/Window;") => Self::Get(0),
        (ComponentEvent, "getComponent", "()Ljava/awt/Component;") => Self::Get(0),
    }

    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Dispatch(Dispatch::Snapshot(_))) { return PROTECTED; }
        if matches!(self, Self::Dispatch(Dispatch::Redispatch | Dispatch::Component)) { return PUBLIC | FINAL; }
        if matches!(self, Self::Focus(Focus::CurrentRoot(true) | Focus::Accept(_))) { return PROTECTED; }
        if matches!(self, Self::Focus(Focus::ManagerCycle(_, false) | Focus::ManagerMove(_, false))) { return PUBLIC | FINAL; }
        if matches!(self, Self::Scroll(Scroll::LayoutError)) { return PUBLIC | FINAL; }
        if matches!(self, Self::Shortcut(shortcut::Op::Describe(true)) | Self::Legacy(legacy::Op::Describe(false)) | Self::Validation(validation::Op::Tree)) { return PROTECTED; }
        if matches!(self, Self::Legacy(legacy::Op::Convert) | Self::Painting(painting::Op::Heavy(_))) { return 0; }
        if let Self::Route(op) = self {
            return match op {
                routing::Op::Enable(_) => PROTECTED | FINAL,
                routing::Op::Dispatch => 0,
                routing::Op::MenuDispatch => PUBLIC | FINAL,
                _ => PROTECTED,
            };
        }
        if matches!(self, Self::Hierarchy | Self::Tree(Tree::Move) | Self::MenuOp(menu::Operation::Detach)) { return crate::java::classfile::PRIVATE | STATIC; }
        if let Self::Multi(op) = self { return op.access(); }
        if matches!(self, Self::WidgetEnum(..) | Self::Ime(Ime::NewContext) | Self::WindowOp(window::Operation::List(window::Filter::Frames | window::Filter::All | window::Filter::Ownerless))) {
            PUBLIC | STATIC
        } else if matches!(self, Self::WindowOp(window::Operation::AlwaysOnTop | window::Operation::IsAlwaysOnTop)) {
            PUBLIC | FINAL
        } else if matches!(self, Self::Property(Property::Fire(None | Some(Primitive::Int | Primitive::Boolean))) | Self::Ime(Ime::InitContext)) {
            PROTECTED
        } else if let Self::Drag(op) = self {
            op.access()
        } else if let Self::Transfer(op) = self {
            op.access()
        } else if let Self::Keys(op) = self {
            op.access()
        } else if matches!(self,Self::Tree(Tree::Insert) | Self::Bag(bag::Operation::Lookup | bag::Operation::Arrange | bag::Operation::Delegate("ArrangeGrid"))) {
            PROTECTED
        } else if matches!(self, Self::Later | Self::InvokeAndWait | Self::DispatchThread | Self::EventContext(_) | Self::Input(Input::Mask | Input::Text(_)) | Self::Focus(Focus::Manager | Focus::SetManager)) {
            PUBLIC | STATIC
        } else if matches!(self, Self::Abstract) {
            PUBLIC | ABSTRACT
        } else {
            PUBLIC
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let component = class;
        match self {
            Self::Listeners(menu) => multicast::listeners(menu, l, c)?,
            Self::Lightweight => hierarchy::lightweight(l, c)?,
            Self::Opaque(window) => return hierarchy::opaque(window, l, c),
            Self::Enabled(owner, enabled, setter) => {
                let owner = Builtin::Desktop(owner);
                if let Some(on) = enabled {
                    put(class, 0, DISABLED, W::I32Const(i32::from(!on)), c);
                } else if setter {
                    c.extend([W::LocalGet(0), W::LocalGet(1), W::Call(virtual_call(owner, "enable", "(Z)V", l)?)]);
                } else {
                    c.extend([W::LocalGet(1), W::If(BlockType::Empty),
                        W::LocalGet(0), W::Call(virtual_call(owner, "enable", "()V", l)?),
                        W::Else, W::LocalGet(0), W::Call(virtual_call(owner, "disable", "()V", l)?), W::End]);
                }
            }
            Self::Peer(add) => return hierarchy::peer(add, l, c),
            Self::Legacy(op) => return op.emit(class, l, c),
            Self::Route(op) => return op.emit(class, l, c),
            Self::Observer(op) => return op.emit(class, l, c),
            Self::Hierarchy => return hierarchy::emit(l, c),
            Self::Multi(op) => return op.emit(class, l, c),
            Self::Painting(op) => return op.emit(l, c),
            Self::GetGraphics => return canvas::direct::graphics(l, c),
            Self::Repaint(op) => op.emit(l, c)?,
            Self::Units => {
                field(class, 13, 0, c);
                field(class, 14, 0, c);
                c.push(W::I32Mul);
            }
            Self::Keys(op) => return op.emit(class,l,c),
            Self::Transfer(op) => return op.emit(class,l,c),
            Self::Drag(op) => return op.emit(class,l,c),
            Self::Style(op) => return op.emit(class,l,c),
            Self::Input(op) => return op.emit(class,l,c),
            Self::DoLayout => c.extend([W::LocalGet(0), W::Call(virtual_call(COMPONENT, "layout", "()V", l)?)]),
            Self::Validation(op) => return op.emit(l, c),
            Self::Invalidate => {
                custom::invalidate(l, c)?;
                validation::parent(l, c)?;
            }
            Self::Layout => {
                custom::layout(l, c)?;
                if l.browser.is_some() {
                    validation::in_layout(class, c);
                    c.extend([W::If(BlockType::Empty), W::Return, W::End]);
                }
                Self::Synchronize.emit(class, l, c)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Synchronize => {
                if let Some(d) = l.browser {
                    c.extend([
                        W::GlobalGet(d.measuring),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(1),
                        W::GlobalSet(d.measuring),
                        NIL,
                        W::I32Const(1),
                        W::Call(l.browser_loop()),
                        W::I32Const(0),
                        W::GlobalSet(d.measuring),
                        W::End,
                    ]);
                }
            }
            Self::EventContext(time) => event_queue::read(class, l, c, time)?,
            Self::DispatchThread => {
                if let Some(d) = l.browser {
                    c.push(W::GlobalGet(d.dispatching));
                } else {
                    #[cfg(feature = "swing")]
                    c.push(W::GlobalGet(HeadlessEvents::get(l)?.dispatching));
                    #[cfg(not(feature = "swing"))]
                    c.push(W::I32Const(0));
                }
            }
            Self::Later => return display::later(l, c),
            Self::InvokeAndWait => return display::invoke_and_wait(l, c),
            Self::Control(op) => return op.emit(class, l, c),
            Self::Options(op) => return op.emit(class, l, c),
            Self::Empty => {}
            Self::Abstract => c.push(W::Unreachable),
            Self::Click => return access::actions::Op::Dispatch.emit(class,l,c),
            Self::Ime(op) => return op.emit(class, l, c),
            Self::Edit(op) => return op.emit(class,l,c),
            Self::TextInit(text) => {
                Self::Init(false, text).emit(class, l, c)?;
                let arg = if text { 2 } else { 1 };
                c.extend([
                    W::LocalGet(0),
                    cast(component),
                    W::LocalGet(arg),
                    W::I32Const(0),
                    W::LocalGet(arg),
                    W::I32Const(0),
                    W::I32GtS,
                    W::Select,
                    store(component, COLUMNS),
                ]);
            }
            Self::CheckInit => {
                Self::Init(false, true).emit(class, l, c)?;
                put(component, 0, CHECKED, W::LocalGet(2), c);
            }
            Self::Accessible(role) => {
                let context = Builtin::Beans(match role {
                    "TEXT" => beans::Class::AccessibleEditor,
                    "PUSH_BUTTON" => beans::Class::AccessibleButton,
                    "CHECK_BOX" if class == l.classes.load_builtin(Builtin::Desktop(Checkbox)) => beans::Class::AccessibleCheck,
                    "SCROLL_BAR" => beans::Class::AccessibleSlider,
                    "LIST" => beans::Class::AccessibleList,
                    "COMBO_BOX" => beans::Class::AccessibleChoice,
                    "MENU_BAR" => beans::Class::AccessibleMenuBar,
                    "MENU_ITEM" | "MENU" | "POPUP_MENU" => beans::Class::AccessibleMenuItem,
                    "CHECK_BOX" => beans::Class::AccessibleMenuCheck,
                    _ => beans::Class::AccessibleWidget,
                });
                let ty = l.builtin_instance(context);
                let ctor = beans::accessibility_constructor(class, context, "()V", l)?;
                field(component, CONTEXT, 0, c);
                c.extend([
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(ty),
                    W::LocalTee(1),
                    W::Call(ctor),
                ]);
                let roles = Builtin::Accessibility(
                    crate::wasm::bytecode::accessibility::Class::AccessibleRole,
                );
                let owner = l.classes.load_builtin(roles);
                c.push(W::Call(l.initialize(owner)));
                put(
                    ty,
                    1,
                    5,
                    W::GlobalGet(l.object_constant(roles, role).index),
                    c,
                );
                put(ty, 1, access::OWNER, W::LocalGet(0), c);
                put(component, 0, CONTEXT, W::LocalGet(1), c);
                c.push(W::End);
                field(component, CONTEXT, 0, c);
                return Ok(vec![PAYLOAD]);
            }
            Self::Init(frame, text) => {
                c.extend([
                    W::Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                    W::If(BlockType::Empty),
                ]);
                c.extend(exceptions::throw_new(l.exception(HEADLESS)));
                c.push(W::End);
                let editor_class = l.classes.load_builtin(Builtin::Desktop(TextComponent));
                if text && l.classes.is_subclass(class, editor_class) {
                    editor::normalize(l,c);
                }
                put(
                    component,
                    0,
                    TEXT,
                    if text { W::LocalGet(1) } else { literal("", l) },
                    c,
                );
                if frame {
                    window::window_defaults(class, l, c)?;
                    put(component, 0, window::OPACITY, W::F32Const(1f32.into()), c);
                    let border = l.builtin_instance(Builtin::Desktop(BorderLayout));
                    put(component, 0, LAYOUT, W::StructNewDefault(border), c);
                    put(component, 0, HIDDEN, W::I32Const(1), c);
                    if let Some(display) = l.browser {
                        return window::registry::register(display, if text { 2 } else { 1 }, l, c);
                    }
                }
            }
            Self::OrientationBit(bit) => {
                field(class, 0, 0, c);
                c.extend([W::I32Const(bit), W::I32And, W::I32Eqz, W::I32Eqz]);
            }
            Self::Get(index) => field(class, index, 0, c),
            Self::Set(index, count) => {
                if index == LAYOUT {
                    put(component, 0, LAYOUT_VALID, W::I32Const(0), c);
                }
                if (index == X || index == WIDTH) && count >= 2 {
                    put(component, 0, MEASURED, NIL, c);
                }
                if index == X && count >= 2 {
                    put(component, 0, POSITIONED, W::I32Const(1), c);
                }
                for i in 0..count {
                    put(class, 0, index + i, W::LocalGet(i + 1), c);
                }
                if index == LAYOUT { validation::if_valid(0, l, c)?; }
            }
            Self::Flag(index, write) => {
                if write {
                    c.extend([
                        W::LocalGet(0),
                        cast(component),
                        W::LocalGet(1),
                        W::I32Eqz,
                        store(component, index),
                    ]);
                } else {
                    field(component, index, 0, c);
                    c.push(W::I32Eqz);
                }
            }
            Self::LayoutSize(preferred) => return sizing::emit(class, preferred, false, l, c),
            Self::Baseline => {
                c.extend([W::LocalGet(1), W::LocalGet(2), W::I32Or, W::I32Const(0), W::I32LtS, W::If(BlockType::Empty)]);
                c.extend(exceptions::throw_new(l.exception(Builtin::IllegalArgumentException)));
                c.extend([W::End, W::I32Const(-1)]);
            }
            Self::ResizeBehavior => {
                let owner = Builtin::Desktop(BaselineResizeBehavior);
                let ty = l.classes.load_builtin(owner);
                c.extend([W::Call(l.initialize(ty)), W::GlobalGet(l.object_constant(owner, "OTHER").index)]);
            }
            Self::WidgetEnum(kind, by_name) => {
                use crate::wasm::bytecode::enums;
                let owner = Builtin::Desktop(kind);
                if by_name { enums::value_of(owner, l, c); } else { enums::values(owner, l, c)?; }
            }
            Self::Border(op) => {
                let locals = op.emit(class,l,c)?;
                if matches!(op, border::Op::Arrange) {
                    Self::Synchronize.emit(class,l,c)?;
                }
                return Ok(locals);
            }
            Self::LayoutBounds => {
                let locals = sizing::emit(class, true, true, l, c)?;
                Self::Synchronize.emit(class, l, c)?;
                return Ok(locals);
            }
            Self::Insets(delegate) => {
                if delegate {
                    c.extend([W::LocalGet(0), W::Call(virtual_call(Builtin::Desktop(Container), "insets", "()Ljava/awt/Insets;", l)?)]);
                } else {
                    c.push(W::StructNewDefault(l.builtin_instance(point::INSETS)));
                }
            }
            Self::Property(op) => return op.emit(class, l, c),
            Self::WindowOp(op) => return op.emit(class, l, c),
            Self::Icons(op) => return op.emit(class, l, c),
            Self::Strategy(op) => return op.emit(class, l, c),
            Self::Flow(args) => layout::flow(class, args, c),
            Self::Grid(args) => layout::grid(class, args, l, c),
            Self::LayoutString => layout::describe(class,l,c)?,
            Self::Bag(bag::Operation::Arrange) => return Self::LayoutBounds.emit(class,l,c),
            Self::Bag(op) => return op.emit(l, c),
            Self::Card(op) => return op.emit(l, c),
            Self::GridAxis(axis) => layout::axis(class, axis, l, c),
            Self::Constant(value) => c.push(W::I32Const(value)),
            Self::Geometry(op) => return op.emit(l, c),
            Self::Scroll(op) => return op.emit(l, c),
            Self::Measure(op) => return op.emit(l, c),
            Self::FrameOp(op) => return op.emit(class, l, c),
            Self::Dispatch(op) => return op.emit(class, l, c),
            Self::Focus(op) => return op.emit(class, l, c),
            Self::Event(op) => return op.emit(class, l, c),
            Self::ActionCommand => command(component, 0, c),
            Self::Tree(op) => return op.emit(class, l, c),
            Self::Shortcut(op) => return op.emit(class, l, c),
            Self::MenuOp(op) => return op.emit(class, l, c),
            Self::Listen(slot) => {
                if matches!(slot, focus::LISTENERS | window::FOCUS) && let Some(d) = l.browser {
                    c.extend([W::I32Const(1), W::GlobalSet(d.track_focus)]);
                }
                let link = l.builtin_instance(LINK);
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    NIL,
                    W::StructNew(link),
                    W::LocalSet(2),
                ]);
                let base = l.classes.load_builtin(COMPONENT);
                let menu = l.classes.load_builtin(MENU);
                if l.classes.is_subclass(class, base) || l.classes.is_subclass(class, menu) {
                    put(class, 0, routing::NEW_EVENTS, W::I32Const(1), c);
                }
                field(component, slot, 0, c);
                c.extend([W::LocalTee(3), W::RefIsNull, W::If(BlockType::Empty)]);
                put(component, 0, slot, W::LocalGet(2), c);
                c.extend([
                    W::Else,
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                ]);
                field(link, 1, 3, c);
                c.extend([W::RefIsNull, W::BrIf(1)]);
                field(link, 1, 3, c);
                c.extend([W::LocalSet(3), W::Br(0), W::End, W::End]);
                put(link, 3, 1, W::LocalGet(2), c);
                c.push(W::End);
                return Ok(vec![PAYLOAD; 2]);
            }
        }
        Ok(Vec::new())
    }
}

fn null_check<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::NullPointerException),
    ));
    c.push(W::End);
}

fn command(class: u32, node: u32, c: &mut Vec<W<'static>>) {
    field(class, TEXT, node, c);
    field(class, COMMAND, node, c);
    field(class, COMMAND, node, c);
    c.extend([W::RefIsNull, W::TypedSelect(PAYLOAD)]);
}

fn store(class: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: index,
    }
}

fn put(class: u32, local: u32, index: u32, value: W<'static>, c: &mut Vec<W<'static>>) {
    c.extend([W::LocalGet(local), cast(class), value, store(class, index)]);
}
