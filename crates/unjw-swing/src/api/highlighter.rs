pub mod view;
use super::*;
pub const CONTRACT: &str = "javax/swing/text/Highlighter";
pub const LAYERED: &str = "javax/swing/text/LayeredHighlighter";
pub const LAYER_PAINTER: &str = "javax/swing/text/LayeredHighlighter$LayerPainter";
pub const DEFAULT: &str = "javax/swing/text/DefaultHighlighter";
pub const PAINTER: &str = "javax/swing/text/DefaultHighlighter$DefaultHighlightPainter";
pub const INFO: &str = "javax/swing/text/DefaultHighlighter$HighlightInfo";
pub const LAYER_INFO: &str = "javax/swing/text/DefaultHighlighter$LayeredHighlightInfo";
pub const RESOURCE: &str = "javax/swing/plaf/basic/BasicTextUI$BasicHighlighter";
pub const VIEW: &str = "javax/swing/text/View";
pub const PAINTER_API: &str = "javax/swing/text/Highlighter$HighlightPainter";
pub const HIGHLIGHT: &str = "javax/swing/text/Highlighter$Highlight";
pub const HIGHLIGHT_TYPE: &str = "Ljavax/swing/text/Highlighter;";
pub const SET: &str = "(Ljavax/swing/text/Highlighter;)V";
pub const GET: &str = "()Ljavax/swing/text/Highlighter;";
pub const EDITOR: &str = "Ljavax/swing/text/JTextComponent;";
pub const INSTALL: &str = "(Ljavax/swing/text/JTextComponent;)V";
pub const ARRAY: &str = "[Ljavax/swing/text/Highlighter$Highlight;";
pub const PAINTER_TYPE: &str = "Ljavax/swing/text/Highlighter$HighlightPainter;";
pub const DEFAULT_TYPE: &str = "Ljavax/swing/text/LayeredHighlighter$LayerPainter;";
pub const POS: &str = "Ljavax/swing/text/Position;";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const VECTOR_TYPE: &str = "Ljava/util/Vector;";
pub const PAINT: &str = "(Ljava/awt/Graphics;IILjava/awt/Shape;Ljavax/swing/text/JTextComponent;)V";
pub const LAYERS: &str = "(Ljava/awt/Graphics;IILjava/awt/Shape;Ljavax/swing/text/JTextComponent;Ljavax/swing/text/View;)V";
pub const PAINT_LAYER: &str = "(Ljava/awt/Graphics;IILjava/awt/Shape;Ljavax/swing/text/JTextComponent;Ljavax/swing/text/View;)Ljava/awt/Shape;";
pub const ONE_VIEW: &str = "(ILjava/awt/Shape;Ljavax/swing/text/Position$Bias;)Ljava/awt/Shape;";
pub const MODEL_VIEW: &str = "(ILjavax/swing/text/Position$Bias;ILjavax/swing/text/Position$Bias;Ljava/awt/Shape;)Ljava/awt/Shape;";
pub const GET_TEXT_UI: &str = "()Ljavax/swing/plaf/TextUI;";
pub const SET_TEXT_UI: &str = "(Ljavax/swing/plaf/TextUI;)V";
pub const METHODS: &[(&str, &str)] = &[
    ("getHighlighter", GET),
    ("setHighlighter", SET),
    ("getSelectedTextColor", "()Ljava/awt/Color;"),
    ("setSelectedTextColor", "(Ljava/awt/Color;)V"),
    ("getDisabledTextColor", "()Ljava/awt/Color;"),
    ("setDisabledTextColor", "(Ljava/awt/Color;)V"),
    ("getSelectionColor", "()Ljava/awt/Color;"),
    ("setSelectionColor", "(Ljava/awt/Color;)V"),
    ("getUI", GET_TEXT_UI),
    ("setUI", SET_TEXT_UI),
    ("modelToView", "(I)Ljava/awt/Rectangle;"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        LAYERED | LAYER_PAINTER | DEFAULT | PAINTER | INFO | LAYER_INFO | RESOURCE | VIEW
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == text::TEXT_COMPONENT
            && (k == "initHighlighter" || METHODS.iter().any(|&(op, _)| op == k))
}
pub(super) fn component(f: &mut Definition) {
    f.declare_field(PRIVATE, "highlighter", HIGHLIGHT_TYPE);
    for key in ["selectionColor", "selectedTextColor", "disabledTextColor"] {
        f.declare_field(PRIVATE, key, COLOR);
    }
    f.declare_method(PRIVATE | NATIVE, "initHighlighter", "()V");
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    f.declare_method(
        PUBLIC | BRIDGE | SYNTHETIC | NATIVE,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match n {
        LAYERED | LAYER_PAINTER => {
            f.access |= ABSTRACT;
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            if n == LAYERED {
                f.interfaces.push(CONTRACT.into());
                f.declare_method(PUBLIC | ABSTRACT, "paintLayeredHighlights", LAYERS);
            } else {
                f.interfaces.push(PAINTER_API.into());
                f.declare_method(PUBLIC | ABSTRACT, "paintLayer", PAINT_LAYER);
            }
        }
        DEFAULT => {
            f.super_class = Some(LAYERED.into());
            f.declare_field(PRIVATE | STATIC | FINAL, "noHighlights", ARRAY);
            f.declare_field(PUBLIC | STATIC | FINAL, "DefaultPainter", DEFAULT_TYPE);
            f.declare_field(PRIVATE, "highlights", VECTOR_TYPE);
            f.declare_field(PRIVATE, "component", EDITOR);
            f.declare_field(PRIVATE, "drawsLayeredHighlights", "Z");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for (k, d) in [
                ("<init>", "()V"),
                ("install", INSTALL),
                ("deinstall", INSTALL),
                ("paint", "(Ljava/awt/Graphics;)V"),
                ("paintLayeredHighlights", LAYERS),
                ("setDrawsLayeredHighlights", "(Z)V"),
                ("getDrawsLayeredHighlights", "()Z"),
                (
                    "addHighlight",
                    "(IILjavax/swing/text/Highlighter$HighlightPainter;)Ljava/lang/Object;",
                ),
                ("removeHighlight", "(Ljava/lang/Object;)V"),
                ("removeAllHighlights", "()V"),
                ("changeHighlight", "(Ljava/lang/Object;II)V"),
                (
                    "getHighlights",
                    "()[Ljavax/swing/text/Highlighter$Highlight;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
        }
        INFO => {
            f.interfaces.push(HIGHLIGHT.into());
            f.declare_field(0, "painter", PAINTER_TYPE);
            for key in ["p0", "p1"] {
                f.declare_field(0, key, POS);
            }
            for (k, d) in [
                ("getStartOffset", "()I"),
                ("getEndOffset", "()I"),
                (
                    "getPainter",
                    "()Ljavax/swing/text/Highlighter$HighlightPainter;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(NATIVE, "query", "(I)I");
            f.declare_method(NATIVE, "draw", LAYERS);
        }
        LAYER_INFO => {
            f.super_class = Some(INFO.into());
            f.declare_field(0, "damage", "Ljava/awt/Rectangle;");
        }
        RESOURCE => {
            f.super_class = Some(DEFAULT.into());
            f.interfaces.push("javax/swing/plaf/UIResource".into());
            f.declare_method(a, "<init>", "()V");
        }
        PAINTER => {
            f.super_class = Some(LAYER_PAINTER.into());
            f.declare_field(PRIVATE, "color", COLOR);
            for (k, d) in [
                ("<init>", "(Ljava/awt/Color;)V"),
                ("getColor", "()Ljava/awt/Color;"),
                ("paint", PAINT),
                ("paintLayer", PAINT_LAYER),
            ] {
                f.declare_method(a, k, d);
            }
        }
        VIEW => {
            view::declare(f);
            f.access |= ABSTRACT;
            f.declare_field(PRIVATE, "elem", "Ljavax/swing/text/Element;");
            for (k, d) in [
                ("<init>", "(Ljavax/swing/text/Element;)V"),
                ("getElement", "()Ljavax/swing/text/Element;"),
                ("getStartOffset", "()I"),
                ("getEndOffset", "()I"),
                ("getDocument", text::GET_DOC),
                ("modelToView", MODEL_VIEW),
            ] {
                f.declare_method(a, k, d);
            }
            for (k, d) in [
                ("getPreferredSpan", "(I)F"),
                ("paint", "(Ljava/awt/Graphics;Ljava/awt/Shape;)V"),
                ("modelToView", ONE_VIEW),
                (
                    "viewToModel",
                    "(FFLjava/awt/Shape;[Ljavax/swing/text/Position$Bias;)I",
                ),
            ] {
                f.declare_method(PUBLIC | ABSTRACT, k, d);
            }
        }
        _ => return false,
    }
    true
}
