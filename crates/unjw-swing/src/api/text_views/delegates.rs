//! Basic text UI specializations share the installed component and root view.
use super::*;
pub const FIELD: &str = "javax/swing/plaf/basic/BasicTextFieldUI";
pub const AREA: &str = "javax/swing/plaf/basic/BasicTextAreaUI";
pub const PASSWORD: &str = "javax/swing/plaf/basic/BasicPasswordFieldUI";
pub const FORMATTED: &str = "javax/swing/plaf/basic/BasicFormattedTextFieldUI";
pub const EDITOR: &str = "javax/swing/plaf/basic/BasicEditorPaneUI";
pub const RICH: &str = "javax/swing/plaf/basic/BasicTextPaneUI";
pub const ROOT: &str = "javax/swing/plaf/basic/BasicTextUI$RootView";
pub const UI_TYPE: &str = "Ljavax/swing/plaf/basic/BasicTextUI;";
pub const ROOT_INIT: &str = "(Ljavax/swing/plaf/basic/BasicTextUI;)V";
pub const FIELD_INTL: &str = "javax/swing/plaf/basic/BasicTextFieldUI$I18nFieldView";
pub const AREA_INTL: &str = "javax/swing/plaf/basic/BasicTextAreaUI$PlainParagraph";
pub const GLYPH_INTL: &str = "javax/swing/plaf/basic/BasicTextFieldUI$1";
pub const PREFIXES: &[(&str, &str, &str)] = &[
    (FIELD, "TextField", flow::BASIC_UI),
    (AREA, "TextArea", flow::BASIC_UI),
    (PASSWORD, "PasswordField", FIELD),
    (FORMATTED, "FormattedTextField", FIELD),
    (EDITOR, "EditorPane", flow::BASIC_UI),
    (RICH, "TextPane", EDITOR),
];
pub fn binding(n: &str) -> bool {
    matches!(n, ROOT | FIELD_INTL | AREA_INTL | GLYPH_INTL)
        || PREFIXES.iter().any(|&(ty, _, _)| n == ty)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == ROOT {
        f.access &= !PUBLIC;
        f.super_class = Some(highlighter::VIEW.into());
        f.declare_field(FINAL | SYNTHETIC, "this$0", UI_TYPE);
        f.declare_field(PRIVATE, "view", v::VIEW_TYPE);
        f.declare_method(NATIVE, "<init>", ROOT_INIT);
        f.declare_method(NATIVE, "setView", v::SET_PARENT);
        for (k, d) in [
            ("getAttributes", ATTR),
            ("getPreferredSpan", v::AXIS),
            ("getMinimumSpan", v::AXIS),
            ("getMaximumSpan", v::AXIS),
            ("getAlignment", v::AXIS),
            ("getResizeWeight", "(I)I"),
            ("paint", PAINT),
            ("setParent", v::SET_PARENT),
            ("getViewCount", "()I"),
            ("getView", v::CHILD),
            ("getViewIndex", v::INDEX),
            ("getChildAllocation", v::ALLOC),
            ("modelToView", highlighter::ONE_VIEW),
            ("modelToView", highlighter::MODEL_VIEW),
            ("viewToModel", v::TO_MODEL),
            ("getNextVisualPositionFrom", v::VISUAL),
            ("insertUpdate", v::UPDATE),
            ("removeUpdate", v::UPDATE),
            ("changedUpdate", v::UPDATE),
            ("getDocument", text::GET_DOC),
            ("getStartOffset", "()I"),
            ("getEndOffset", "()I"),
            ("getElement", v::GET_ELEMENT),
            ("setSize", "(FF)V"),
            ("getContainer", v::HOST),
            ("getViewFactory", editor_kit::FACTORY),
            ("preferenceChanged", v::CHANGED),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    if matches!(n, FIELD_INTL | AREA_INTL | GLYPH_INTL) {
        f.access &= !PUBLIC;
        f.super_class = Some(if n == GLYPH_INTL { GLYPH } else { PARAGRAPH }.into());
        f.declare_method(NATIVE, "<init>", INIT_VIEW);
        if n == GLYPH_INTL {
            f.declare_method(a, "getMinimumSpan", v::AXIS);
        } else {
            f.declare_method(a, "getFlowSpan", "(I)I");
        }
        return;
    }
    let (_, _, parent) = PREFIXES.iter().find(|&&(ty, _, _)| n == ty).unwrap();
    f.super_class = Some((*parent).into());
    f.declare_method(a, "<init>", "()V");
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(PROTECTED | NATIVE, "getPropertyPrefix", flow::STRING);
    if matches!(n, AREA | PASSWORD) {
        f.declare_method(PROTECTED | NATIVE, "installDefaults", "()V");
    }
    if n == AREA {
        for k in ["getMinimumSize", "getPreferredSize"] {
            f.declare_method(a, k, "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;");
        }
    }
    if matches!(n, FIELD | AREA | PASSWORD) {
        f.declare_method(a, "create", CREATE);
    }
    if matches!(n, FIELD | AREA) {
        f.declare_method(a, "getBaseline", "(Ljavax/swing/JComponent;II)I");
        f.declare_method(
            a,
            "getBaselineResizeBehavior",
            "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
        );
    }
    if matches!(n, EDITOR | RICH) {
        f.declare_method(a, "installUI", "(Ljavax/swing/JComponent;)V");
        f.declare_method(PROTECTED | NATIVE, "propertyChange", updates::PROPERTY);
    }
    if n == EDITOR {
        f.declare_method(a, "uninstallUI", "(Ljavax/swing/JComponent;)V");
        f.declare_method(a, "getEditorKit", flow::KIT);
    }
}
pub const DRAW: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const GRAPHICS: &str = "(Ljava/awt/Graphics;)V";
pub fn extend_basic(f: &mut Definition) {
    f.declare_field(PRIVATE, "painted", "Z");
    for (k, d) in [
        (
            "getToolTipText",
            "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)Ljava/lang/String;",
        ),
        (
            "modelToView2D",
            "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/geom/Rectangle2D;",
        ),
        (
            "viewToModel2D",
            "(Ljavax/swing/text/JTextComponent;Ljava/awt/geom/Point2D;[Ljavax/swing/text/Position$Bias;)I",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }

    for &(k, d) in laf::delegate_methods(laf::TEXT_DELEGATE).unwrap() {
        if !matches!(k, "getEditorKit" | "getRootView") {
            f.declare_method(PUBLIC | NATIVE, k, d);
        }
    }
    for k in ["getMinimumSize", "getMaximumSize", "getPreferredSize"] {
        f.declare_method(
            PUBLIC | NATIVE,
            k,
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        );
    }
    f.declare_method(PUBLIC | FINAL | NATIVE, "paint", DRAW);
    f.declare_method(PUBLIC | NATIVE, "update", DRAW);
    f.declare_method(
        PROTECTED | NATIVE,
        "getVisibleEditorRect",
        "()Ljava/awt/Rectangle;",
    );
    for k in ["paintSafely", "paintBackground"] {
        f.declare_method(PROTECTED | NATIVE, k, GRAPHICS);
    }
}
