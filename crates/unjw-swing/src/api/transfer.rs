//! TransferHandler and its non-drop clipboard protocol.
use super::*;
pub mod basic;
use crate::transfer::{COPY, COPY_OR_MOVE, LINK, MOVE, NONE};
pub const HANDLER: &str = "javax/swing/TransferHandler";
pub const SUPPORT: &str = "javax/swing/TransferHandler$TransferSupport";
pub const COMMAND: &str = "javax/swing/TransferHandler$TransferAction";
// Only TransferHandler(String) creates a bean accessor. UIResource handlers
// use their own transfer formats without requiring reflective bean dispatch.
pub const BEAN_ACCESS: &str = "javax/swing/TransferHandler$BeanAccess";
pub const ACCESS_TYPE: &str = "Ljavax/swing/TransferHandler$BeanAccess;";
pub const PROPERTY: &str = "javax/swing/TransferHandler$PropertyTransferable";
pub const HANDLER_TYPE: &str = "Ljavax/swing/TransferHandler;";
pub const GET: &str = "()Ljavax/swing/TransferHandler;";
pub const TRANSFER: &str = "java/awt/datatransfer/Transferable";
pub const TRANSFER_TYPE: &str = "Ljava/awt/datatransfer/Transferable;";
pub const FLAVORS: &str = "()[Ljava/awt/datatransfer/DataFlavor;";
pub const TEST: &str = "(Ljava/awt/datatransfer/DataFlavor;)Z";
pub const DATA: &str = "(Ljava/awt/datatransfer/DataFlavor;)Ljava/lang/Object;";
pub const SUPPORT_INIT: &str = "(Ljava/awt/Component;Ljava/awt/datatransfer/Transferable;)V";
pub const SUPPORTED: &str = "(Ljavax/swing/TransferHandler$TransferSupport;)Z";
pub const CAN: &str = "(Ljavax/swing/JComponent;[Ljava/awt/datatransfer/DataFlavor;)Z";
pub const READ: &str = "(Ljavax/swing/JComponent;Ljava/awt/datatransfer/Transferable;)Z";
pub const EXPORT: &str = "(Ljavax/swing/JComponent;Ljava/awt/datatransfer/Clipboard;I)V";
pub const SOURCE: &str = "(Ljavax/swing/JComponent;)I";
pub const CREATE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/datatransfer/Transferable;";
pub const DONE: &str = "(Ljavax/swing/JComponent;Ljava/awt/datatransfer/Transferable;I)V";
pub const GET_ACTION: &str = "()Ljavax/swing/Action;";
pub const COMMANDS: [(&str, &str, i32); 3] = [
    ("getCutAction", "cut", MOVE),
    ("getCopyAction", "copy", COPY),
    ("getPasteAction", "paste", NONE),
];
pub const ACTION_INIT: &str = "(Ljava/lang/String;I)V";
pub const CLIPBOARD: &str = "Ljava/awt/datatransfer/Clipboard;";
pub const BEAN: &str = "(Ljavax/swing/JComponent;)Ljava/beans/PropertyDescriptor;";
pub const PROP_INIT: &str = "(Ljava/beans/PropertyDescriptor;Ljavax/swing/JComponent;)V";
pub const DESC: &str = "Ljava/beans/PropertyDescriptor;";
pub const MATCH: &str = "(Ljava/lang/Class;Ljava/awt/datatransfer/DataFlavor;Z)Z";
pub const ACTION_API_TYPE: &str = "Ljavax/swing/Action;";
pub fn owns(name: &str) -> bool {
    basic::owns(name) || matches!(name, HANDLER | COMMAND | SUPPORT | PROPERTY | BEAN_ACCESS)
}
pub fn handles(name: &str, key: &str) -> bool {
    owns(name)
        || name == component::COMPONENT
            && matches!(key, "getTransferHandler" | "setTransferHandler")
}
pub(super) fn component(f: &mut Definition) {
    f.declare_field(PRIVATE, "transferHandler", HANDLER_TYPE);
    f.declare_method(PUBLIC | NATIVE, "getTransferHandler", GET);
    f.declare_method(
        PUBLIC | NATIVE,
        "setTransferHandler",
        "(Ljavax/swing/TransferHandler;)V",
    );
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if basic::owns(name) {
        return basic::declare(f, name);
    }
    let public = PUBLIC | NATIVE;
    match name {
        SUPPORT => {
            f.access |= FINAL;
            f.declare_field(PRIVATE, "component", "Ljava/awt/Component;");
            f.declare_field(PRIVATE, "source", TRANSFER_TYPE);
            for (k, d) in [
                ("<init>", SUPPORT_INIT),
                ("isDrop", "()Z"),
                ("getComponent", "()Ljava/awt/Component;"),
                (
                    "getDropLocation",
                    "()Ljavax/swing/TransferHandler$DropLocation;",
                ),
                ("setShowDropLocation", "(Z)V"),
                ("setDropAction", "(I)V"),
                ("getDropAction", "()I"),
                ("getUserDropAction", "()I"),
                ("getSourceDropActions", "()I"),
                ("getDataFlavors", FLAVORS),
                ("isDataFlavorSupported", TEST),
                ("getTransferable", "()Ljava/awt/datatransfer/Transferable;"),
            ] {
                f.declare_method(public, k, d);
            }
        }
        COMMAND => {
            f.access = 0;
            f.interfaces
                .extend([ACTION_API.into(), "javax/swing/plaf/UIResource".into()]);
            f.declare_field(PRIVATE | FINAL, "name", "Ljava/lang/String;");
            f.declare_field(PRIVATE | FINAL, "action", "I");
            f.declare_field(PRIVATE | STATIC, "clipboard", CLIPBOARD);
            f.declare_method(NATIVE, "<init>", ACTION_INIT);
            for (k, d) in [
                ("actionPerformed", button::ACTION_DESC),
                ("accept", "(Ljava/lang/Object;)Z"),
                ("isEnabled", "()Z"),
                ("setEnabled", "(Z)V"),
                ("putValue", action::PUT),
                ("getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
                ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
                ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
            ] {
                f.declare_method(public, k, d);
            }
        }
        BEAN_ACCESS => {
            f.access = FINAL;
            f.declare_field(PRIVATE | FINAL, "propertyName", "Ljava/lang/String;");
            f.declare_method(NATIVE, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(PRIVATE | NATIVE, "getPropertyDescriptor", BEAN);
            for (k, d) in [
                ("createTransferable", CREATE),
                ("getSourceActions", SOURCE),
                ("canImport", CAN),
                ("importData", READ),
            ] {
                f.declare_method(NATIVE, k, d);
            }
        }
        PROPERTY => {
            f.access = 0;
            f.interfaces.push(TRANSFER.into());
            f.declare_field(PRIVATE, "property", DESC);
            f.declare_field(PRIVATE, "component", "Ljavax/swing/JComponent;");
            f.declare_method(NATIVE, "<init>", PROP_INIT);
            for (k, d) in [
                ("getTransferDataFlavors", FLAVORS),
                ("isDataFlavorSupported", TEST),
                ("getTransferData", DATA),
            ] {
                f.declare_method(public, k, d);
            }
        }
        HANDLER => {
            f.interfaces.push("java/io/Serializable".into());
            for (k, v) in [
                ("NONE", NONE),
                ("COPY", COPY),
                ("MOVE", MOVE),
                ("COPY_OR_MOVE", COPY_OR_MOVE),
                ("LINK", LINK),
            ] {
                let index = f.literal(Literal::Integer(v));
                f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
                f.fields.last_mut().unwrap().constant = Some(index);
            }
            f.declare_field(PRIVATE, "beanAccess", ACCESS_TYPE);
            f.declare_field(PRIVATE, "dragImage", "Ljava/awt/Image;");
            f.declare_field(PRIVATE, "dragImageOffset", "Ljava/awt/Point;");
            for (k, n, _) in COMMANDS {
                f.declare_field(PRIVATE | STATIC, n, ACTION_API_TYPE);
                f.declare_method(public | STATIC, k, GET_ACTION);
            }
            for (k, d) in [
                ("<init>", "(Ljava/lang/String;)V"),
                ("setDragImage", "(Ljava/awt/Image;)V"),
                ("getDragImage", "()Ljava/awt/Image;"),
                ("setDragImageOffset", "(Ljava/awt/Point;)V"),
                ("getDragImageOffset", "()Ljava/awt/Point;"),
                (
                    "exportAsDrag",
                    "(Ljavax/swing/JComponent;Ljava/awt/event/InputEvent;I)V",
                ),
                ("exportToClipboard", EXPORT),
                ("importData", SUPPORTED),
                ("importData", READ),
                ("canImport", SUPPORTED),
                ("canImport", CAN),
                ("getSourceActions", SOURCE),
                (
                    "getVisualRepresentation",
                    "(Ljava/awt/datatransfer/Transferable;)Ljavax/swing/Icon;",
                ),
            ] {
                f.declare_method(public, k, d);
            }
            for (k, d) in [
                ("<init>", "()V"),
                ("createTransferable", CREATE),
                ("exportDone", DONE),
            ] {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }

            f.declare_method(STATIC | NATIVE, "matchesFlavor", MATCH);
        }
        _ => unreachable!(),
    }
}
