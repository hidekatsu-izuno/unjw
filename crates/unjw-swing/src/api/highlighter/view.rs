//! View methods which apply to leaf and composite views alike.
use super::*;
pub const VIEW_TYPE: &str = "Ljavax/swing/text/View;";
pub const VIEWS: &str = "[Ljavax/swing/text/View;";
pub const BIASES: &str = "[Ljavax/swing/text/Position$Bias;";
pub const PARENT: &str = "()Ljavax/swing/text/View;";
pub const SET_PARENT: &str = "(Ljavax/swing/text/View;)V";
pub const CHILD: &str = "(I)Ljavax/swing/text/View;";
pub const ALLOC: &str = "(ILjava/awt/Shape;)Ljava/awt/Shape;";
pub const AXIS: &str = "(I)F";
pub const CHANGED: &str = "(Ljavax/swing/text/View;ZZ)V";
pub const REPLACE: &str = "(II[Ljavax/swing/text/View;)V";
pub const INDEX: &str = "(ILjavax/swing/text/Position$Bias;)I";
pub const AT: &str = "(FFLjava/awt/Shape;)I";
pub const TO_MODEL: &str = "(FFLjava/awt/Shape;[Ljavax/swing/text/Position$Bias;)I";
pub const FACTORY: &str = "javax/swing/text/ViewFactory";
pub const HOST: &str = "()Ljava/awt/Container;";
pub const VISUAL: &str =
    "(ILjavax/swing/text/Position$Bias;Ljava/awt/Shape;I[Ljavax/swing/text/Position$Bias;)I";
pub const UPDATE: &str =
    "(Ljavax/swing/event/DocumentEvent;Ljava/awt/Shape;Ljavax/swing/text/ViewFactory;)V";
pub const UPDATE_CHILDREN: &str = "(Ljavax/swing/event/DocumentEvent$ElementChange;Ljavax/swing/event/DocumentEvent;Ljavax/swing/text/ViewFactory;)Z";
pub const FORWARD: &str = "(Ljavax/swing/event/DocumentEvent$ElementChange;Ljavax/swing/event/DocumentEvent;Ljava/awt/Shape;Ljavax/swing/text/ViewFactory;)V";
pub const FORWARD_CHILD: &str = "(Ljavax/swing/text/View;Ljavax/swing/event/DocumentEvent;Ljava/awt/Shape;Ljavax/swing/text/ViewFactory;)V";
pub const UPDATE_LAYOUT: &str = "(Ljavax/swing/event/DocumentEvent$ElementChange;Ljavax/swing/event/DocumentEvent;Ljava/awt/Shape;)V";
pub const CALCULATE: &str = "(Ljavax/swing/event/DocumentEvent;)V";
pub const GET_ELEMENT: &str = "()Ljavax/swing/text/Element;";
pub fn handles(k: &str, d: &str) -> bool {
    !matches!(
        k,
        "<init>" | "getElement" | "getStartOffset" | "getEndOffset" | "getDocument"
    ) && d != MODEL_VIEW
}
pub(super) fn declare(f: &mut Definition) {
    f.interfaces.push("javax/swing/SwingConstants".into());
    f.declare_field(PRIVATE, "parent", VIEW_TYPE);
    f.declare_field(0, "firstUpdateIndex", "I");
    f.declare_field(0, "lastUpdateIndex", "I");
    f.declare_field(STATIC | FINAL, "sharedBiasReturn", BIASES);
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    for (k, d) in [
        ("getParent", PARENT),
        ("setParent", SET_PARENT),
        ("isVisible", "()Z"),
        ("getMinimumSpan", AXIS),
        ("getMaximumSpan", AXIS),
        ("getAlignment", AXIS),
        ("preferenceChanged", CHANGED),
        ("getViewCount", "()I"),
        ("getView", CHILD),
        ("removeAll", "()V"),
        ("remove", "(I)V"),
        ("insert", "(ILjavax/swing/text/View;)V"),
        ("append", SET_PARENT),
        ("replace", REPLACE),
        ("getViewIndex", INDEX),
        ("getChildAllocation", ALLOC),
        ("getNextVisualPositionFrom", VISUAL),
        ("insertUpdate", UPDATE),
        ("removeUpdate", UPDATE),
        ("changedUpdate", UPDATE),
        ("getGraphics", "()Ljava/awt/Graphics;"),
        ("getAttributes", "()Ljavax/swing/text/AttributeSet;"),
        ("breakView", "(IIFF)Ljavax/swing/text/View;"),
        ("createFragment", "(II)Ljavax/swing/text/View;"),
        ("getBreakWeight", "(IFF)I"),
        ("getResizeWeight", "(I)I"),
        ("setSize", "(FF)V"),
        ("getContainer", HOST),
        ("getViewFactory", "()Ljavax/swing/text/ViewFactory;"),
        ("getToolTipText", "(FFLjava/awt/Shape;)Ljava/lang/String;"),
        ("getViewIndex", AT),
        ("modelToView", ALLOC),
        ("viewToModel", AT),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("updateChildren", UPDATE_CHILDREN),
        ("forwardUpdate", FORWARD),
        ("forwardUpdateToView", FORWARD_CHILD),
        ("updateLayout", UPDATE_LAYOUT),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    f.declare_method(NATIVE, "calculateUpdateIndexes", CALCULATE);
    f.declare_method(NATIVE, "updateAfterChange", "()V");
}
