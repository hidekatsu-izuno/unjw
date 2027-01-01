//! FlowView's logical pool and visual row strategy.
use super::*;
pub const STRATEGY: &str = "javax/swing/text/FlowView$FlowStrategy";
pub const LOGICAL: &str = "javax/swing/text/FlowView$LogicalView";
pub const ROW: &str = "javax/swing/text/ParagraphView$Row";
pub const DEFAULT_UI: &str = "javax/swing/text/DefaultTextUI";
pub const BASIC_UI: &str = "javax/swing/plaf/basic/BasicTextUI";
pub const STRATEGY_TYPE: &str = "Ljavax/swing/text/FlowView$FlowStrategy;";
pub const FLOW_UPDATE: &str =
    "(Ljavax/swing/text/FlowView;Ljavax/swing/event/DocumentEvent;Ljava/awt/Rectangle;)V";
pub const LOGICAL_VIEW: &str = "(Ljavax/swing/text/FlowView;)Ljavax/swing/text/View;";
pub const LAYOUT: &str = "(Ljavax/swing/text/FlowView;)V";
pub const LAYOUT_ROW: &str = "(Ljavax/swing/text/FlowView;II)I";
pub const ADJUST: &str = "(Ljavax/swing/text/FlowView;III)V";
pub const CREATE_VIEW: &str = "(Ljavax/swing/text/FlowView;III)Ljavax/swing/text/View;";
pub const WIDTH: &str = "(Ljavax/swing/text/View;Ljavax/swing/text/FlowView;IF)F";
pub const COMMIT: &str = "(Ljavax/swing/text/View;[Ljavax/swing/text/View;ILjavax/swing/text/View;)[Ljavax/swing/text/View;";
pub const OFFSET: &str = "(Ljavax/swing/text/View;Z)I";
pub const KIT: &str = "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/EditorKit;";
pub const ROOT: &str = "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/View;";
pub const CREATE_PART: &str = "(Ljavax/swing/text/Element;II)Ljavax/swing/text/View;";
pub const STRING: &str = "()Ljava/lang/String;";
pub const COMPONENT: &str = "()Ljavax/swing/text/JTextComponent;";
pub const KIT_TYPE: &str = "Ljavax/swing/text/EditorKit;";
pub fn binding(n: &str) -> bool {
    matches!(n, STRATEGY | LOGICAL | ROW | DEFAULT_UI | BASIC_UI)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == FLOW && !matches!(k, "<init>" | "getFlowAxis" | "getFlowStart" | "getFlowSpan")
        || n == PARAGRAPH && matches!(k, "createRow" | "getLayoutView" | "getLayoutViewCount")
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        FLOW => {
            f.declare_field(PROTECTED, "layoutPool", v::VIEW_TYPE);
            f.declare_field(PROTECTED, "strategy", STRATEGY_TYPE);
            f.declare_method(PROTECTED | ABSTRACT, "createRow", v::PARENT);
            for (k, d) in [
                ("loadChildren", wrapped::LOAD),
                ("getViewIndexAtPosition", "(I)I"),
                ("layout", "(II)V"),
                ("calculateMinorAxisRequirements", text_table::REQUIREMENTS),
            ] {
                f.declare_method(p, k, d);
            }
            for (k, d) in [
                ("insertUpdate", v::UPDATE),
                ("removeUpdate", v::UPDATE),
                ("changedUpdate", v::UPDATE),
                ("setParent", v::SET_PARENT),
                ("getViewIndex", v::INDEX),
            ] {
                f.declare_method(a, k, d);
            }
        }
        PARAGRAPH => {
            f.declare_method(a, "changedUpdate", v::UPDATE);
            f.declare_method(PRIVATE | NATIVE, "findEdgeSpan", geometry::EDGE);
            f.declare_method(
                p,
                "calculateMinorAxisRequirements",
                text_table::REQUIREMENTS,
            );
            f.declare_method(p, "getNextNorthSouthVisualPositionFrom", v::VISUAL);
            f.declare_method(p, "getClosestPositionTo", geometry::CLOSEST);
            f.declare_method(p, "flipEastAndWestAtEnds", geometry::FLIP);
            for (k, d) in [
                ("createRow", v::PARENT),
                ("getLayoutView", v::CHILD),
                ("getLayoutViewCount", "()I"),
            ] {
                f.declare_method(p, k, d);
            }
        }
        STRATEGY => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "layout", LAYOUT);
            for key in ["insertUpdate", "removeUpdate", "changedUpdate"] {
                f.declare_method(a, key, FLOW_UPDATE);
            }
            for (k, d) in [
                ("getLogicalView", LOGICAL_VIEW),
                ("layoutRow", LAYOUT_ROW),
                ("adjustRow", ADJUST),
                ("createView", CREATE_VIEW),
            ] {
                f.declare_method(p, k, d);
            }
            for (k, d) in [("offset", OFFSET), ("width", WIDTH), ("commit", COMMIT)] {
                f.declare_method(PRIVATE | STATIC | NATIVE, k, d);
            }
        }
        LOGICAL | ROW => {
            f.access &= !PUBLIC;
            f.super_class = Some(BOX_VIEW.into());
            f.declare_method(NATIVE, "<init>", INIT_VIEW);
            f.declare_method(p, "loadChildren", wrapped::LOAD);
            if n == LOGICAL {
                f.declare_method(a, "getViewIndex", v::INDEX);
            } else {
                for k in ["getStartOffset", "getEndOffset"] {
                    f.declare_method(a, k, "()I");
                }
            }
        }
        DEFAULT_UI => {
            f.access |= ABSTRACT;
            f.super_class = Some(BASIC_UI.into());
            f.declare_method(p, "<init>", "()V");
        }
        BASIC_UI => {
            delegates::extend_basic(f);
            f.access |= ABSTRACT;
            f.super_class = Some(laf::TEXT_DELEGATE.into());
            f.interfaces.push(v::FACTORY.into());
            f.declare_field(STATIC | PRIVATE, "defaultKit", KIT_TYPE);
            f.declare_field(PRIVATE, "editor", highlighter::EDITOR);
            f.declare_field(PRIVATE, "root", v::VIEW_TYPE);
            f.declare_method(PROTECTED | ABSTRACT, "getPropertyPrefix", STRING);
            f.declare_method(p | FINAL, "getComponent", COMPONENT);
            f.declare_method(p | FINAL, "setView", v::SET_PARENT);
            for (k, d) in [
                ("createCaret", caret::GET),
                ("createHighlighter", highlighter::GET),
                ("getKeymapName", STRING),
                ("modelChanged", "()V"),
            ] {
                f.declare_method(p, k, d);
            }
            for (k, d) in [
                ("<init>", "()V"),
                ("create", CREATE),
                ("create", CREATE_PART),
                ("getEditorKit", KIT),
                ("getRootView", ROOT),
                ("installUI", "(Ljavax/swing/JComponent;)V"),
                ("uninstallUI", "(Ljavax/swing/JComponent;)V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => unreachable!(),
    }
}
