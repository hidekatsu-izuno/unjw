//! HTMLEditorKit's standard view classes and element-name mappings.
pub mod form_mouse;
pub mod styled;
pub mod table;
use super::*;
use highlighter::{ONE_VIEW, VIEW, view as v};
use text_views as tv;
pub const FACTORY: &str = "javax/swing/text/html/HTMLEditorKit$HTMLFactory";
pub const HEAD: &str = "javax/swing/text/html/HTMLEditorKit$HTMLFactory$1";
pub const BODY: &str = "javax/swing/text/html/HTMLEditorKit$HTMLFactory$BodyBlockView";
pub const BLOCK: &str = "javax/swing/text/html/BlockView";
pub const PARA: &str = "javax/swing/text/html/ParagraphView";
pub const LINE: &str = "javax/swing/text/html/LineView";
pub const LIST: &str = "javax/swing/text/html/ListView";
pub const INLINE: &str = "javax/swing/text/html/InlineView";
pub const BR: &str = "javax/swing/text/html/BRView";
pub const HR: &str = "javax/swing/text/html/HRuleView";
pub const EDITABLE: &str = "javax/swing/text/html/EditableView";
pub const HIDDEN: &str = "javax/swing/text/html/HiddenTagView";
pub const COMMENT: &str = "javax/swing/text/html/CommentView";
pub const IMG: &str = "javax/swing/text/html/ImageView";
pub const FORM: &str = "javax/swing/text/html/FormView";
pub const OBJECT: &str = "javax/swing/text/html/ObjectView";
pub const INDEX: &str = "javax/swing/text/html/IsindexView";
pub const TABLE_VIEW: &str = "javax/swing/text/html/TableView";
pub const FRAMESET: &str = "javax/swing/text/html/FrameSetView";
pub const FRAME: &str = "javax/swing/text/html/FrameView";
pub const NOFRAMES: &str = "javax/swing/text/html/NoFramesView";
pub const BREAK: &str = "(IFF)I";
pub const LOAD: &str = "(Ljavax/swing/text/ViewFactory;)V";
pub const MAKE: &str = "()Ljava/awt/Component;";
pub const CHANGE: &str = "(Ljavax/swing/event/DocumentEvent;)V";
pub const ACTION: &str = "(Ljava/awt/event/ActionEvent;)V";
pub const MAP: &[(&str, &str)] = &[
    ("CONTENT", INLINE),
    ("P H1 H2 H3 H4 H5 H6 DT", PARA),
    ("MENU DIR UL OL", LIST),
    ("BODY", BODY),
    ("HEAD", HEAD),
    ("HTML LI CENTER DL DD DIV BLOCKQUOTE PRE FORM", BLOCK),
    ("NOFRAMES", NOFRAMES),
    ("IMG", IMG),
    ("ISINDEX", INDEX),
    ("HR", HR),
    ("BR", BR),
    ("TABLE", TABLE_VIEW),
    ("INPUT SELECT TEXTAREA", FORM),
    ("OBJECT", OBJECT),
    ("FRAME", FRAME),
    ("COMMENT", COMMENT),
    ("TITLE META LINK STYLE SCRIPT AREA MAP PARAM APPLET", HIDDEN),
];
pub fn parent(n: &str) -> Option<&'static str> {
    Some(match n {
        FACTORY => "java/lang/Object",
        HEAD | BODY | LIST | NOFRAMES => BLOCK,
        BLOCK | FRAMESET | TABLE_VIEW => tv::BOX_VIEW,
        PARA => tv::PARAGRAPH,
        LINE => PARA,
        INLINE => tv::LABEL,
        BR => INLINE,
        EDITABLE | FORM | INDEX | OBJECT | FRAME => tv::COMPONENT,
        HIDDEN => EDITABLE,
        COMMENT => HIDDEN,
        IMG | HR => VIEW,
        _ => return None,
    })
}
pub fn binding(n: &str) -> bool {
    n == form_mouse::LISTENER || n == styled::ALT || table::binding(n) || parent(n).is_some()
}
pub fn axis(n: &str) -> bool {
    matches!(n, BLOCK | NOFRAMES | FRAMESET | tv::BOX_VIEW)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == form_mouse::LISTENER {
        return form_mouse::declare(f);
    }
    styled::declare(f, n);
    if n == styled::ALT {
        return;
    }
    if table::binding(n) {
        return table::declare(f, n);
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == FACTORY {
        f.interfaces.push(v::FACTORY.into());
        f.declare_method(a, "<init>", "()V");
        f.declare_method(a, "create", tv::CREATE);
        return;
    }
    if !matches!(n, BLOCK | LIST | PARA | INLINE | IMG | FORM | OBJECT) {
        f.access &= !PUBLIC;
    }
    f.super_class = parent(n).map(Into::into);
    f.declare_method(
        a,
        "<init>",
        if axis(n) {
            tv::AXIS_INIT
        } else {
            tv::INIT_VIEW
        },
    );
    if matches!(n, INLINE | BLOCK | PARA | IMG) {
        f.declare_method(p, "getStyleSheet", html_kit::GET_SS);
        f.declare_method(p, "setPropertiesFromAttributes", "()V");
        f.declare_method(a, "getAttributes", tv::ATTR);
    }
    if matches!(n, INLINE | BR | HR) {
        f.declare_method(a, "getBreakWeight", BREAK);
    }
    if matches!(n, HR | BLOCK) {
        f.declare_method(a, "getResizeWeight", "(I)I");
    }
    if matches!(n, BLOCK | LIST | HIDDEN | IMG) {
        f.declare_method(a, "getAlignment", v::AXIS);
    }
    if matches!(n, HEAD | HIDDEN | EDITABLE | PARA | NOFRAMES) {
        for key in ["getPreferredSpan", "getMinimumSpan", "getMaximumSpan"] {
            f.declare_method(a, key, v::AXIS);
        }
    }
    if matches!(n, EDITABLE | PARA | NOFRAMES) {
        f.declare_method(a, "isVisible", "()Z");
    }
    if matches!(n, IMG | HR) {
        for (k, d) in [
            ("getPreferredSpan", v::AXIS),
            ("modelToView", ONE_VIEW),
            ("viewToModel", v::TO_MODEL),
            ("paint", tv::PAINT),
        ] {
            f.declare_method(a, k, d);
        }
    }
    if matches!(n, HIDDEN | COMMENT | INDEX | OBJECT | FORM) {
        f.declare_method(if n == INDEX { a } else { p }, "createComponent", MAKE);
    }
    match n {
        HEAD => {
            f.declare_method(p, "loadChildren", LOAD);
            f.declare_method(a, "modelToView", ONE_VIEW);
            f.declare_method(a, "getNextVisualPositionFrom", v::VISUAL);
        }
        HR => f.declare_method(a, "breakView", "(IIFF)Ljavax/swing/text/View;"),
        INLINE => {
            f.declare_field(PRIVATE, "nowrap", "Z");
            f.declare_method(a, "changedUpdate", v::UPDATE);
        }
        HIDDEN => {
            f.interfaces
                .push("javax/swing/event/DocumentListener".into());
            for key in ["insertUpdate", "removeUpdate", "changedUpdate"] {
                f.declare_method(a, key, CHANGE);
            }
        }
        EDITABLE => {
            f.declare_method(a, "paint", tv::PAINT);
            f.declare_method(a, "setParent", v::SET_PARENT);
            f.declare_field(PRIVATE, "visible", "Z");
        }
        FORM | INDEX => {
            f.interfaces.push("java/awt/event/ActionListener".into());
            f.declare_method(a, "actionPerformed", ACTION);
            if n == FORM {
                string_constant(f, PUBLIC, "SUBMIT", "Submit Query");
                string_constant(f, PUBLIC, "RESET", "Reset");
                f.declare_method(p, "submitData", "(Ljava/lang/String;)V");
                f.declare_method(p, "imageSubmit", "(Ljava/lang/String;)V");
            }
        }
        IMG => {
            f.declare_field(PRIVATE, "sync", "Z");
            for (k, d) in [
                ("getAltText", "()Ljava/lang/String;"),
                ("getImageURL", "()Ljava/net/URL;"),
                ("getImage", "()Ljava/awt/Image;"),
                ("getLoadingImageIcon", "()Ljavax/swing/Icon;"),
                ("getNoImageIcon", "()Ljavax/swing/Icon;"),
                ("setLoadsSynchronously", "(Z)V"),
                ("getLoadsSynchronously", "()Z"),
                ("getToolTipText", "(FFLjava/awt/Shape;)Ljava/lang/String;"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => {}
    }
}
