//! Deferred layout state exposed to subclasses of AsyncBoxView.
use super::*;
use highlighter::{ONE_VIEW, VIEW, view as v};
pub const ASYNC: &str = "javax/swing/text/AsyncBoxView";
pub const STATE: &str = "javax/swing/text/AsyncBoxView$ChildState";
pub const LOCATOR: &str = "javax/swing/text/AsyncBoxView$ChildLocator";
pub const FLUSH: &str = "javax/swing/text/AsyncBoxView$FlushTask";
pub const OWNER: &str = "Ljavax/swing/text/AsyncBoxView;";
pub const ITEM: &str = "Ljavax/swing/text/AsyncBoxView$ChildState;";
pub const TRACK: &str = "Ljavax/swing/text/AsyncBoxView$ChildLocator;";
pub const TASK: &str = "Ljava/lang/Runnable;";
pub const STATS: &str = "Ljava/util/ArrayList;";
pub const CHILD_INIT: &str = "(Ljavax/swing/text/AsyncBoxView;Ljavax/swing/text/View;)V";
pub const OUTER: &str = "(Ljavax/swing/text/AsyncBoxView;)V";
pub const GET: &str = "(I)Ljavax/swing/text/AsyncBoxView$ChildState;";
pub const MAKE: &str = "(Ljavax/swing/text/View;)Ljavax/swing/text/AsyncBoxView$ChildState;";
pub const MAJOR: &str = "(Ljavax/swing/text/AsyncBoxView$ChildState;F)V";
pub const MINOR: &str = "(Ljavax/swing/text/AsyncBoxView$ChildState;)V";
pub const QUEUE: &str = "()Ljavax/swing/text/LayoutQueue;";
pub const SIDES: [&str; 4] = ["Left", "Right", "Top", "Bottom"];
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljava/awt/Shape;)V";
pub const LOAD: &str = "(Ljavax/swing/text/ViewFactory;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, ASYNC | STATE | LOCATOR | FLUSH)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n != ASYNC {
        f.declare_field(FINAL, "owner", OWNER);
        f.declare_method(a, "<init>", if n == STATE { CHILD_INIT } else { OUTER });
        if n == LOCATOR {
            f.declare_field(PROTECTED, "lastValidOffset", ITEM);
            for name in ["lastAlloc", "childAlloc"] {
                f.declare_field(PROTECTED, name, "Ljava/awt/Rectangle;");
            }
            for (k, d) in [
                ("childChanged", MINOR),
                ("getChildAllocation", v::ALLOC),
                ("getViewIndexAtPoint", v::AT),
                ("paintChildren", "(Ljava/awt/Graphics;)V"),
            ] {
                f.declare_method(a | SYNCHRONIZED, k, d);
            }
            f.declare_method(p, "getViewIndexAtVisualOffset", "(F)I");
            f.declare_method(p, "setAllocation", "(Ljava/awt/Shape;)V");
            f.declare_method(p, "getChildAllocation", "(I)Ljava/awt/Shape;");
            return;
        }
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_method(a, "run", "()V");
        if n == STATE {
            f.declare_field(0, "child", v::VIEW_TYPE);
            for key in ["min", "max", "pref", "span", "offset"] {
                f.declare_field(0, key, "F");
            }
            for key in ["majorValid", "minorValid", "childSizeValid"] {
                f.declare_field(0, key, "Z");
            }
            for key in [
                "getMinorSpan",
                "getMajorSpan",
                "getMinorOffset",
                "getMajorOffset",
            ] {
                f.declare_method(a, key, "()F");
            }
            for (key, d) in [
                ("getChildView", v::PARENT),
                ("setMajorOffset", "(F)V"),
                ("preferenceChanged", "(ZZ)V"),
                ("isLayoutValid", "()Z"),
            ] {
                f.declare_method(a, key, d);
            }
            f.declare_method(NATIVE, "updateChild", "()V");
        }
        return;
    }
    f.super_class = Some(VIEW.into());
    f.declare_field(PROTECTED, "locator", TRACK);
    for (key, d) in [
        ("axis", "I"),
        ("majorSpan", "F"),
        ("minorSpan", "F"),
        ("majorChanged", "Z"),
        ("minorChanged", "Z"),
        ("estimated", "Z"),
        ("stats", STATS),
        ("flush", TASK),
        ("minRequest", ITEM),
        ("prefRequest", ITEM),
    ] {
        f.declare_field(0, key, d);
    }
    for side in SIDES {
        f.declare_field(PRIVATE, side, "F");
        f.declare_method(a, &format!("get{side}Inset"), "()F");
        f.declare_method(a, &format!("set{side}Inset"), "(F)V");
    }
    for (k, d) in [
        ("<init>", text_views::AXIS_INIT),
        ("getMajorAxis", "()I"),
        ("getMinorAxis", "()I"),
        ("getViewCount", "()I"),
        ("getView", v::CHILD),
        ("replace", v::REPLACE),
        ("getPreferredSpan", v::AXIS),
        ("getMinimumSpan", v::AXIS),
        ("getMaximumSpan", v::AXIS),
        ("setSize", "(FF)V"),
        ("getChildAllocation", v::ALLOC),
        ("getViewIndex", v::INDEX),
        ("setParent", v::SET_PARENT),
        ("modelToView", ONE_VIEW),
        ("viewToModel", v::TO_MODEL),
        ("getNextVisualPositionFrom", v::VISUAL),
        ("paint", PAINT),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(a | SYNCHRONIZED, "preferenceChanged", v::CHANGED);
    for (k, d) in [
        ("getInsetSpan", v::AXIS),
        ("getChildState", GET),
        ("createChildState", MAKE),
        ("getLayoutQueue", QUEUE),
        ("flushRequirementChanges", "()V"),
        ("getEstimatedMajorSpan", "()Z"),
        ("setEstimatedMajorSpan", "(Z)V"),
        ("loadChildren", LOAD),
        ("updateLayout", v::UPDATE_LAYOUT),
    ] {
        f.declare_method(p, k, d);
    }
    for (k, d) in [
        ("majorRequirementChange", MAJOR),
        ("minorRequirementChange", MINOR),
        ("getViewIndexAtPosition", v::INDEX),
    ] {
        f.declare_method(p | SYNCHRONIZED, k, d);
    }
    f.declare_method(NATIVE, "getSpanOnAxis", v::AXIS);
    f.declare_method(NATIVE, "setSpanOnAxis", "(IF)V");
}
