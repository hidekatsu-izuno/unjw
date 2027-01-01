//! StyledEditorKit's default element-to-view mapping.
pub mod box_layout;
pub mod delegates;
pub mod flow;
pub mod geometry;
pub mod plain;
pub mod themes;
pub mod updates;
pub mod wrapped;
use super::*;
use highlighter::{ONE_VIEW, view as v};
pub const FACTORY: &str = "javax/swing/text/StyledEditorKit$StyledViewFactory";
pub const GLYPH: &str = "javax/swing/text/GlyphView";
pub const LABEL: &str = "javax/swing/text/LabelView";
pub const ICON: &str = "javax/swing/text/IconView";
pub const COMPONENT: &str = "javax/swing/text/ComponentView";
pub const COMPOSITE: &str = "javax/swing/text/CompositeView";
pub const BOX_VIEW: &str = "javax/swing/text/BoxView";
pub const FLOW: &str = "javax/swing/text/FlowView";
pub const PARAGRAPH: &str = "javax/swing/text/ParagraphView";
pub const PAINTER: &str = "javax/swing/text/GlyphView$GlyphPainter";
pub const PLAIN: &str = "javax/swing/text/GlyphPainter1";
pub const TAB: &str = "javax/swing/text/TabExpander";
pub const TAB_TYPE: &str = "Ljavax/swing/text/TabExpander;";
pub const EXPAND: &str = "(FI)F";
pub const PAINTER_TYPE: &str = "Ljavax/swing/text/GlyphView$GlyphPainter;";
pub const GET_PAINTER: &str = "()Ljavax/swing/text/GlyphView$GlyphPainter;";
pub const SET_PAINTER: &str = "(Ljavax/swing/text/GlyphView$GlyphPainter;)V";
pub const SPAN: &str = "(Ljavax/swing/text/GlyphView;IILjavax/swing/text/TabExpander;F)F";
pub const METRIC: &str = "(Ljavax/swing/text/GlyphView;)F";
pub const DRAW: &str = "(Ljavax/swing/text/GlyphView;Ljava/awt/Graphics;Ljava/awt/Shape;II)V";
pub const GLYPH_VISUAL: &str = "(Ljavax/swing/text/GlyphView;ILjavax/swing/text/Position$Bias;Ljava/awt/Shape;I[Ljavax/swing/text/Position$Bias;)I";
pub const GLYPH_MAP: &str = "(Ljavax/swing/text/GlyphView;ILjavax/swing/text/Position$Bias;Ljava/awt/Shape;)Ljava/awt/Shape;";
pub const GLYPH_HIT: &str =
    "(Ljavax/swing/text/GlyphView;FFLjava/awt/Shape;[Ljavax/swing/text/Position$Bias;)I";
pub const LIMIT: &str = "(Ljavax/swing/text/GlyphView;IFF)I";
pub const SUBSET: &str =
    "(Ljavax/swing/text/GlyphView;II)Ljavax/swing/text/GlyphView$GlyphPainter;";
pub const CREATE: &str = "(Ljavax/swing/text/Element;)Ljavax/swing/text/View;";
pub const INIT_VIEW: &str = "(Ljavax/swing/text/Element;)V";
pub const AXIS_INIT: &str = "(Ljavax/swing/text/Element;I)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljava/awt/Shape;)V";
pub const ATTR: &str = "()Ljavax/swing/text/AttributeSet;";
pub const COLOR: &str = "()Ljava/awt/Color;";
pub const FONT: &str = "()Ljava/awt/Font;";
pub const FM: &str = "()Ljava/awt/FontMetrics;";
pub const FRAGMENT: &str = "(II)Ljavax/swing/text/View;";
pub const GET_TAB: &str = "()Ljavax/swing/text/TabExpander;";
pub const FLAGS: &[(&str, &str)] = &[
    ("Underline", "underline"),
    ("StrikeThrough", "strike"),
    ("Subscript", "subscript"),
    ("Superscript", "superscript"),
];
pub const KINDS: &[(&str, &str)] = &[
    ("paragraph", PARAGRAPH),
    ("section", BOX_VIEW),
    ("component", COMPONENT),
    ("icon", ICON),
];
pub fn binding(n: &str) -> bool {
    if themes::binding(n)
        || n == updates::HANDLER
        || delegates::binding(n)
        || flow::binding(n)
        || plain::binding(n)
        || wrapped::binding(n)
    {
        return true;
    }
    matches!(
        n,
        FACTORY
            | GLYPH
            | LABEL
            | ICON
            | COMPONENT
            | COMPOSITE
            | BOX_VIEW
            | FLOW
            | PARAGRAPH
            | PAINTER
            | PLAIN
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if themes::binding(n) {
        return themes::declare(f, n);
    }
    if n == updates::HANDLER {
        return updates::declare(f, n);
    }
    if matches!(n, delegates::AREA | flow::BASIC_UI) {
        updates::declare(f, n);
    }
    if delegates::binding(n) {
        return delegates::declare(f, n);
    }
    if flow::binding(n) {
        return flow::declare(f, n);
    }
    if matches!(n, FLOW | PARAGRAPH) {
        flow::declare(f, n);
    }
    if matches!(n, COMPOSITE | BOX_VIEW) {
        geometry::declare(f, n);
    }
    if plain::binding(n) {
        return plain::declare(f, n);
    }
    if wrapped::binding(n) {
        return wrapped::declare(f, n);
    }
    let a = PUBLIC | NATIVE;
    if n == FACTORY {
        f.access &= !PUBLIC;
        f.interfaces.push(v::FACTORY.into());
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(a, "create", CREATE);
        return;
    }
    if matches!(n, PAINTER | PLAIN) {
        let abs = n == PAINTER;
        if abs {
            f.access |= ABSTRACT;
            f.declare_method(a, "getPainter", SUBSET);
        } else {
            f.super_class = Some(PAINTER.into());
        }
        f.declare_method(if abs { PROTECTED | NATIVE } else { a }, "<init>", "()V");
        if abs {
            f.declare_method(a, "getNextVisualPositionFrom", GLYPH_VISUAL);
        }
        for (k, d) in [
            ("getSpan", SPAN),
            ("getHeight", METRIC),
            ("getAscent", METRIC),
            ("getDescent", METRIC),
            ("paint", DRAW),
            ("modelToView", GLYPH_MAP),
            ("viewToModel", GLYPH_HIT),
            ("getBoundedPosition", LIMIT),
        ] {
            f.declare_method(if abs { PUBLIC | ABSTRACT } else { a }, k, d);
        }
        return;
    }
    let parent = match n {
        LABEL => GLYPH,
        BOX_VIEW => COMPOSITE,
        FLOW => BOX_VIEW,
        PARAGRAPH => FLOW,
        _ => highlighter::VIEW,
    };
    f.super_class = Some(parent.into());
    f.declare_method(
        a,
        "<init>",
        if matches!(n, BOX_VIEW | FLOW) {
            AXIS_INIT
        } else {
            INIT_VIEW
        },
    );
    if matches!(n, GLYPH | ICON | COMPONENT | BOX_VIEW) {
        for (k, d) in [
            ("paint", PAINT),
            ("getPreferredSpan", v::AXIS),
            ("getAlignment", v::AXIS),
            ("modelToView", ONE_VIEW),
            ("viewToModel", v::TO_MODEL),
        ] {
            f.declare_method(a, k, d);
        }
    }
    if matches!(n, GLYPH | LABEL) {
        f.interfaces.push("javax/swing/text/TabableView".into());
        for (k, d) in [
            ("getFont", FONT),
            ("getBackground", COLOR),
            ("getForeground", COLOR),
            ("changedUpdate", v::UPDATE),
        ] {
            f.declare_method(a, k, d);
        }
        for &(key, field) in FLAGS {
            f.declare_method(a, &format!("is{key}"), "()Z");
            if n == LABEL {
                f.declare_field(PRIVATE, field, "Z");
                f.declare_method(PROTECTED | NATIVE, &format!("set{key}"), "(Z)V");
            }
        }
    }
    match n {
        LABEL => {
            for (k, d) in [
                ("font", "Ljava/awt/Font;"),
                ("fg", "Ljava/awt/Color;"),
                ("bg", "Ljava/awt/Color;"),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            for (k, d) in [
                ("setBackground", "(Ljava/awt/Color;)V"),
                ("setPropertiesFromAttributes", "()V"),
                ("getFontMetrics", FM),
            ] {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }
            f.declare_method(FINAL | NATIVE, "sync", "()V");
        }
        GLYPH => {
            f.interfaces.push("java/lang/Cloneable".into());
            for (k, d) in [
                ("offset", "I"),
                ("length", "I"),
                ("x", "I"),
                ("expander", TAB_TYPE),
                ("painter", PAINTER_TYPE),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "checkPainter", "()V");
            f.declare_method(PROTECTED | FINAL | NATIVE, "clone", "()Ljava/lang/Object;");
            f.declare_method(PRIVATE | NATIVE, "getBreakSpot", "(II)I");
            f.declare_method(a, "getMinimumSpan", v::AXIS);
            f.declare_method(a, "getBreakWeight", "(IFF)I");
            f.declare_method(a, "breakView", "(IIFF)Ljavax/swing/text/View;");
            f.declare_method(a, "getNextVisualPositionFrom", v::VISUAL);
            for (k, d) in [
                ("getGlyphPainter", GET_PAINTER),
                ("setGlyphPainter", SET_PAINTER),
                ("getText", "(II)Ljavax/swing/text/Segment;"),
                ("getTabExpander", GET_TAB),
                ("getTabbedSpan", "(FLjavax/swing/text/TabExpander;)F"),
                ("getPartialSpan", "(II)F"),
                ("getStartOffset", "()I"),
                ("getEndOffset", "()I"),
                ("createFragment", FRAGMENT),
                ("insertUpdate", v::UPDATE),
                ("removeUpdate", v::UPDATE),
            ] {
                f.declare_method(a, k, d);
            }
        }
        ICON => f.declare_field(PRIVATE, "icon", "Ljavax/swing/Icon;"),
        COMPONENT => {
            f.declare_field(PRIVATE, "component", "Ljava/awt/Component;");
            f.declare_method(
                PROTECTED | NATIVE,
                "createComponent",
                "()Ljava/awt/Component;",
            );
            f.declare_method(a | FINAL, "getComponent", "()Ljava/awt/Component;");
            for (k, d) in [
                ("setParent", v::SET_PARENT),
                ("getMinimumSpan", v::AXIS),
                ("getMaximumSpan", v::AXIS),
            ] {
                f.declare_method(a, k, d);
            }
        }
        COMPOSITE => {
            f.access |= ABSTRACT;
            f.declare_field(PRIVATE, "children", "Ljava/util/Vector;");
            for (k, d) in [
                ("setParent", v::SET_PARENT),
                ("getViewCount", "()I"),
                ("getView", v::CHILD),
                ("replace", v::REPLACE),
                ("getViewIndex", v::INDEX),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(
                PROTECTED | NATIVE,
                "loadChildren",
                "(Ljavax/swing/text/ViewFactory;)V",
            );
        }
        BOX_VIEW => {
            box_layout::declare(f);
            for key in ["axis", "width", "height"] {
                f.declare_field(PRIVATE, key, "I");
            }
            for (k, d) in [
                ("getAxis", "()I"),
                ("setAxis", "(I)V"),
                ("getWidth", "()I"),
                ("getHeight", "()I"),
                ("setSize", "(FF)V"),
                ("getMinimumSpan", v::AXIS),
                ("getMaximumSpan", v::AXIS),
                ("getChildAllocation", v::ALLOC),
            ] {
                f.declare_method(a, k, d);
            }
        }
        FLOW => {
            f.access |= ABSTRACT;
            f.declare_field(PROTECTED, "layoutSpan", "I");
            for (k, d) in [
                ("getFlowAxis", "()I"),
                ("getFlowSpan", "(I)I"),
                ("getFlowStart", "(I)I"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        PARAGRAPH => {
            f.interfaces.push(TAB.into());
            f.declare_field(PROTECTED, "firstLineIndent", "I");
            f.declare_field(PRIVATE, "justification", "I");
            f.declare_field(PRIVATE, "lineSpacing", "F");
            f.declare_field(PRIVATE, "tabBase", "I");
            f.declare_method(PROTECTED | NATIVE, "getPartialSize", "(II)F");
            f.declare_method(
                PROTECTED | NATIVE,
                "findOffsetToCharactersInString",
                "([CI)I",
            );
            for (k, d) in [
                ("getFlowSpan", "(I)I"),
                ("getFlowStart", "(I)I"),
                ("getAlignment", v::AXIS),
                ("paint", PAINT),
                ("getBreakWeight", "(IF)I"),
                ("breakView", "(IFLjava/awt/Shape;)Ljavax/swing/text/View;"),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(a, "nextTabStop", EXPAND);
            for (k, d) in [
                ("setJustification", "(I)V"),
                ("setFirstLineIndent", "(F)V"),
                ("setLineSpacing", "(F)V"),
                ("setPropertiesFromAttributes", "()V"),
                ("getTabSet", "()Ljavax/swing/text/TabSet;"),
                ("getTabBase", "()F"),
            ] {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }
        }
        _ => unreachable!(),
    }
}
