//! Plain and styled text components.
use super::*;
use crate::api::{
    attributes::PARENT,
    style_context::{ADD_STYLE, GET_STYLE},
};
pub const DOC_API: &str = "javax/swing/text/StyledDocument";
pub const GET_STYLED: &str = "()Ljavax/swing/text/StyledDocument;";
pub const SET_STYLED: &str = "(Ljavax/swing/text/StyledDocument;)V";
pub const ATTRS: &str = "(Ljavax/swing/text/AttributeSet;Z)V";
pub const STYLE_KIT: &str = "()Ljavax/swing/text/StyledEditorKit;";
pub const PLAIN_KIT: &str = "javax/swing/JEditorPane$PlainEditorKit";
pub const SINGLE: &str = "(Ljava/lang/String;)V";
pub const FOR_TYPE: &str = "(Ljava/lang/String;)Ljavax/swing/text/EditorKit;";
pub const REGISTER: &str = "(Ljava/lang/String;Ljavax/swing/text/EditorKit;)V";
pub const HANDLERS_MAP: &str = "Ljava/util/HashMap;";
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    f.declare_method(if n == PLAIN_KIT { NATIVE } else { a }, "<init>", "()V");
    if n == PLAIN_KIT {
        f.access = 0;
        f.super_class = Some(DEFAULT.into());
        f.interfaces.push("javax/swing/text/ViewFactory".into());
        f.declare_method(a, "getViewFactory", FACTORY);
        f.declare_method(
            a,
            "create",
            "(Ljavax/swing/text/Element;)Ljavax/swing/text/View;",
        );
        return;
    }
    f.declare_method(a, "getUIClassID", MIME);
    f.declare_method(a, "replaceSelection", SINGLE);
    f.declare_method(PROTECTED | NATIVE, "createDefaultEditorKit", GET_KIT);
    if n == PANE {
        f.declare_method(PROTECTED | NATIVE, "paramString", MIME);
        super::access::declare(f, n);
        super::page::declare(f);
        super::registry::declare(f);
        crate::api::hyperlink::declare(f);
        f.super_class = Some(text::TEXT_COMPONENT.into());
        f.declare_field(PRIVATE, "kit", KIT_TYPE);
        f.declare_field(PRIVATE, "typeHandlers", HANDLERS_MAP);
        string_constant(f, PUBLIC, "W3C_LENGTH_UNITS", "JEditorPane.w3cLengthUnits");
        string_constant(
            f,
            PUBLIC,
            "HONOR_DISPLAY_PROPERTIES",
            "JEditorPane.honorDisplayProperties",
        );
        for (k, d) in [
            ("<init>", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("getEditorKit", GET_KIT),
            ("setEditorKit", SET_KIT),
            ("getEditorKitForContentType", FOR_TYPE),
            ("setEditorKitForContentType", REGISTER),
            ("setText", SINGLE),
            ("getText", MIME),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(a | FINAL, "getContentType", MIME);
        f.declare_method(a | FINAL, "setContentType", SINGLE);
    } else {
        f.super_class = Some(PANE.into());
        f.declare_method(a | FINAL, "setEditorKit", SET_KIT);
        f.declare_method(PROTECTED | FINAL | NATIVE, "getStyledEditorKit", STYLE_KIT);
        for (k, d) in [
            ("<init>", SET_STYLED),
            ("setDocument", text::SET_DOC),
            ("setStyledDocument", SET_STYLED),
            ("getStyledDocument", GET_STYLED),
            ("insertComponent", "(Ljava/awt/Component;)V"),
            ("insertIcon", "(Ljavax/swing/Icon;)V"),
            ("addStyle", ADD_STYLE),
            ("removeStyle", SINGLE),
            ("getStyle", GET_STYLE),
            ("setLogicalStyle", "(Ljavax/swing/text/Style;)V"),
            ("getLogicalStyle", "()Ljavax/swing/text/Style;"),
            ("getCharacterAttributes", PARENT),
            ("setCharacterAttributes", ATTRS),
            ("getParagraphAttributes", PARENT),
            ("setParagraphAttributes", ATTRS),
            ("getInputAttributes", INPUT),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
