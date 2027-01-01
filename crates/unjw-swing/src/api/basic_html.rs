//! Basic look-and-feel support for short HTML captions.
use super::*;
use highlighter::{MODEL_VIEW, VIEW, view::*};
pub const HTML: &str = "javax/swing/plaf/basic/BasicHTML";
pub const RENDERER: &str = "javax/swing/plaf/basic/BasicHTML$Renderer";
pub const CREATE: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;)Ljavax/swing/text/View;";
pub const INIT: &str =
    "(Ljavax/swing/JComponent;Ljavax/swing/text/ViewFactory;Ljavax/swing/text/View;)V";
pub const FACTORY_TYPE: &str = "Ljavax/swing/text/ViewFactory;";
pub const HOST_TYPE: &str = "Ljavax/swing/JComponent;";
pub const IS_HTML: &str = "(Ljava/lang/String;)Z";
pub const VIEW_DOC: &str = "()Ljavax/swing/text/Document;";
pub const BASELINE: &str = "(Ljavax/swing/text/View;II)I";
pub const GET_FACTORY: &str = "()Ljavax/swing/text/ViewFactory;";
pub const TEXT: &str = "(Ljavax/swing/text/View;)Ljava/lang/String;";
pub fn binding(n: &str) -> bool {
    matches!(n, HTML | RENDERER)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == HTML {
        string_constant(f, PUBLIC, "propertyKey", "html");
        string_constant(f, PUBLIC, "documentBaseKey", "html.base");
        f.declare_method(a, "<init>", "()V");
        for (k, d) in [
            ("createHTMLView", CREATE),
            ("isHTMLString", IS_HTML),
            ("getHTMLBaseline", BASELINE),
            (
                "updateRenderer",
                "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
            ),
        ] {
            f.declare_method(a | STATIC, k, d);
        }
        f.declare_method(PRIVATE | STATIC | NATIVE, "parsedText", TEXT);
    } else {
        f.access = 0;
        f.super_class = Some(VIEW.into());
        for (k, d) in [
            ("host", HOST_TYPE),
            ("factory", FACTORY_TYPE),
            ("view", VIEW_TYPE),
            ("width", "I"),
        ] {
            f.declare_field(PRIVATE, k, d);
        }
        f.declare_method(NATIVE, "<init>", INIT);
        for (k, d) in [
            ("getAttributes", "()Ljavax/swing/text/AttributeSet;"),
            ("getPreferredSpan", AXIS),
            ("getMinimumSpan", AXIS),
            ("getMaximumSpan", AXIS),
            ("preferenceChanged", CHANGED),
            ("getAlignment", AXIS),
            ("paint", "(Ljava/awt/Graphics;Ljava/awt/Shape;)V"),
            ("setParent", SET_PARENT),
            ("getViewCount", "()I"),
            ("getView", CHILD),
            (
                "modelToView",
                "(ILjava/awt/Shape;Ljavax/swing/text/Position$Bias;)Ljava/awt/Shape;",
            ),
            ("modelToView", MODEL_VIEW),
            ("viewToModel", TO_MODEL),
            ("getDocument", VIEW_DOC),
            ("getStartOffset", "()I"),
            ("getEndOffset", "()I"),
            ("getElement", GET_ELEMENT),
            ("setSize", "(FF)V"),
            ("getContainer", HOST),
            ("getViewFactory", GET_FACTORY),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
