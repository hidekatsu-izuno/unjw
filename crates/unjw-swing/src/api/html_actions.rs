//! HTML actions, insertion hooks and JEditorPane link handling.
use super::*;
pub const BASE: &str = "javax/swing/text/html/HTMLEditorKit$HTMLTextAction";
pub const INSERT: &str = "javax/swing/text/html/HTMLEditorKit$InsertHTMLTextAction";
pub const LINK: &str = "javax/swing/text/html/HTMLEditorKit$LinkController";
pub const NAV: &str = "javax/swing/text/html/HTMLEditorKit$NavigateLinkAction";
pub const BEGIN: &str = "javax/swing/text/html/HTMLEditorKit$BeginAction";
pub const ACTIVATE: &str = "javax/swing/text/html/HTMLEditorKit$ActivateLinkAction";
pub const LINK_TYPE: &str = "Ljavax/swing/text/html/HTMLEditorKit$LinkController;";
pub const GET_DOC: &str = "(Ljavax/swing/JEditorPane;)Ljavax/swing/text/html/HTMLDocument;";
pub const GET_KIT: &str = "(Ljavax/swing/JEditorPane;)Ljavax/swing/text/html/HTMLEditorKit;";
pub const ELEMENTS: &str = "(Ljavax/swing/text/html/HTMLDocument;I)[Ljavax/swing/text/Element;";
pub const COUNT: &str = "(Ljavax/swing/text/html/HTMLDocument;ILjavax/swing/text/html/HTML$Tag;)I";
pub const FIND: &str = "(Ljavax/swing/text/html/HTMLDocument;ILjavax/swing/text/html/HTML$Tag;)Ljavax/swing/text/Element;";
pub const INIT: &str = "(Ljava/lang/String;Ljava/lang/String;Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;)V";
pub const ALT: &str = "(Ljava/lang/String;Ljava/lang/String;Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;)V";
pub const INSERT_HTML: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/html/HTMLDocument;ILjava/lang/String;IILjavax/swing/text/html/HTML$Tag;)V";
pub const KIT_INSERT: &str =
    "(Ljavax/swing/text/html/HTMLDocument;ILjava/lang/String;IILjavax/swing/text/html/HTML$Tag;)V";
pub const BOUNDARY: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/html/HTMLDocument;ILjavax/swing/text/Element;Ljava/lang/String;Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;)V";
pub const INTO: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/html/HTMLDocument;ILjavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTML$Tag;)Z";
pub const ADJUST: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/html/HTMLDocument;II)V";
pub const LINK_ACTION: &str = "(ILjavax/swing/JEditorPane;)V";
pub const CLICK: &str = "(ILjavax/swing/JEditorPane;Ljava/awt/event/MouseEvent;)V";
pub const MOUSE: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const EVENT: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/html/HTMLDocument;Ljava/lang/String;Ljavax/swing/text/Element;Ljava/awt/event/MouseEvent;Ljavax/swing/event/HyperlinkEvent$EventType;)V";
pub const RESOLVE: &str = "(Ljavax/swing/text/html/HTMLDocument;Ljava/lang/String;)Ljava/net/URL;";
pub const HIT: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/Element;III)Z";
pub const HREF: &str = "(Ljavax/swing/text/Element;)Ljava/lang/String;";
pub const VIEW: &str = "(Ljava/awt/Point;)I";
pub const TAG_FIELDS: [&str; 4] = [
    "parentTag",
    "addTag",
    "alternateParentTag",
    "alternateAddTag",
];
const TABLE_HTML: &str = "<table border=1><tr><td></td></tr></table>";
const UL: &str = "<ul><li></li></ul>";
const OL: &str = "<ol><li></li></ol>";
pub const DEFAULTS: &[(&str, &str, &str, &str, &str)] = &[
    ("InsertTable", TABLE_HTML, "BODY", "TABLE", ""),
    ("InsertTableRow", TABLE_HTML, "TABLE", "TR", "TABLE"),
    ("InsertTableDataCell", TABLE_HTML, "TR", "TD", "TABLE"),
    ("InsertUnorderedList", UL, "BODY", "UL", ""),
    ("InsertUnorderedListItem", UL, "UL", "LI", "UL"),
    ("InsertOrderedList", OL, "BODY", "OL", ""),
    ("InsertOrderedListItem", OL, "OL", "LI", "OL"),
    ("InsertHR", "<hr>", "", "IMPLIED", ""),
    ("InsertPre", "<pre></pre>", "BODY", "PRE", ""),
];
pub fn binding(n: &str) -> bool {
    matches!(n, BASE | INSERT | LINK | NAV | ACTIVATE | BEGIN)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == html_kit::KIT && matches!(k, "getActions" | "install" | "deinstall")
        || n == text::TEXT_COMPONENT && k == "viewToModel"
}
pub(super) fn component(f: &mut Definition) {
    f.declare_method(PUBLIC | NATIVE, "viewToModel", VIEW);
}
pub(super) fn kit(f: &mut Definition) {
    f.declare_field(PRIVATE, "linkHandler", LINK_TYPE);
    for k in ["install", "deinstall"] {
        f.declare_method(PUBLIC | NATIVE, k, editor_kit::INSTALL);
    }
    f.declare_method(PUBLIC | NATIVE, "getActions", editor_kit::ACTIONS);
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        BASE => {
            f.super_class = Some(styled_actions::BASE.into());
            f.access |= ABSTRACT;
            f.declare_method(a, "<init>", text_actions::INIT);
            for (k, d) in [
                ("getHTMLDocument", GET_DOC),
                ("getHTMLEditorKit", GET_KIT),
                ("getElementsAt", ELEMENTS),
                ("findElementMatchingTag", FIND),
                ("elementCountToTag", COUNT),
            ] {
                f.declare_method(p, k, d);
            }
        }
        INSERT => {
            f.super_class = Some(BASE.into());
            f.declare_field(PROTECTED, "html", attributes::STR);
            for key in TAG_FIELDS {
                f.declare_field(PROTECTED, key, html::TAG_TYPE);
            }
            f.declare_field(0, "adjustSelection", "Z");
            for d in [INIT, ALT] {
                f.declare_method(a, "<init>", d);
            }
            f.declare_method(a, "actionPerformed", text_actions::PERFORM);
            f.declare_method(p, "insertHTML", INSERT_HTML);
            for k in ["insertAtBoundary", "insertAtBoundry"] {
                f.declare_method(p, k, BOUNDARY);
            }
            f.declare_method(NATIVE, "insertIntoTag", INTO);
            f.declare_method(NATIVE, "adjustSelection", ADJUST);
        }
        LINK => {
            f.super_class = Some("java/awt/event/MouseAdapter".into());
            f.interfaces.extend([
                "java/awt/event/MouseMotionListener".into(),
                "java/io/Serializable".into(),
            ]);
            f.declare_field(PRIVATE, "curElem", element_cursor::NODE);
            f.declare_field(PRIVATE, "href", attributes::STR);
            f.declare_method(a, "<init>", "()V");
            for k in ["mouseMoved", "mouseClicked", "mouseDragged"] {
                f.declare_method(a, k, MOUSE);
            }
            f.declare_method(p, "activateLink", LINK_ACTION);
            f.declare_method(NATIVE, "activateLink", CLICK);
            for (k, d) in [
                ("lookupHref", HREF),
                ("doesElementContainLocation", HIT),
                ("resolveHref", RESOLVE),
                ("fireLink", EVENT),
            ] {
                f.declare_method(FINAL | NATIVE, k, d);
            }
        }
        NAV | ACTIVATE | BEGIN => {
            f.super_class = Some(text_actions::TEXT_ACTION.into());
            f.declare_method(a, "<init>", text_actions::INIT);
            f.declare_method(a, "actionPerformed", text_actions::PERFORM);
            f.declare_field(PRIVATE, "back", "Z");
        }
        _ => unreachable!(),
    }
}
