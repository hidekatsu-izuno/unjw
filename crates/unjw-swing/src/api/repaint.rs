use super::*;
pub const MANAGER: &str = "javax/swing/RepaintManager";
pub const TASK: &str = "javax/swing/RepaintManager$ProcessingRunnable";
pub const MANAGER_TYPE: &str = "Ljavax/swing/RepaintManager;";
pub const CURRENT: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/RepaintManager;";
pub const ADD: &str = "(Ljavax/swing/JComponent;IIII)V";
pub const ONE: &str = "(Ljavax/swing/JComponent;)V";
pub const DRAW: &str = "(Ljava/awt/Component;IIII)V";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const TASK_INIT: &str = "(Ljavax/swing/RepaintManager;Ljavax/swing/JComponent;)V";
pub const COMPONENT_METHODS: &[(&str, &str)] = &[
    ("paintImmediately", "(IIII)V"),
    ("paintImmediately", "(Ljava/awt/Rectangle;)V"),
    ("repaint", "(JIIII)V"),
    ("repaint", "(Ljava/awt/Rectangle;)V"),
    ("revalidate", "()V"),
];
pub(super) fn component(f: &mut Definition) {
    f.declare_field(TRANSIENT, "createdDoubleBuffer", "Z");
    f.declare_field(TRANSIENT, "revalidateScheduled", "Z");
    for &(name, desc) in COMPONENT_METHODS {
        f.declare_method(PUBLIC | NATIVE, name, desc);
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if name == TASK {
        f.access = 0x20 | FINAL;
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(0, "manager", MANAGER_TYPE);
        f.declare_field(0, "component", "Ljavax/swing/JComponent;");
        f.declare_method(NATIVE, "<init>", TASK_INIT);
        f.declare_method(PUBLIC | NATIVE, "run", "()V");
        return;
    }
    f.declare_field(PRIVATE | STATIC, "current", MANAGER_TYPE);
    f.declare_field(0, "pending", "Z");
    f.declare_method(STATIC | NATIVE, "paintRegion", DRAW);
    f.declare_method(NATIVE, "resetDoubleBuffer", "()V");
    f.declare_field(PRIVATE, "buffers", "Ljava/util/IdentityHashMap;");
    f.declare_field(PRIVATE, "bufferState", "[I");
    for method in ["getOffscreenBuffer", "getVolatileOffscreenBuffer"] {
        f.declare_method(
            PUBLIC | NATIVE,
            method,
            "(Ljava/awt/Component;II)Ljava/awt/Image;",
        );
    }
    for (name, desc) in [
        ("maximum", DIM),
        ("buffering", "Z"),
        ("dirty", "Ljava/util/IdentityHashMap;"),
        ("invalid", "Ljava/util/ArrayList;"),
    ] {
        f.declare_field(PRIVATE, name, desc);
    }
    for (name, desc) in [
        ("currentManager", CURRENT),
        (
            "currentManager",
            "(Ljava/awt/Component;)Ljavax/swing/RepaintManager;",
        ),
        ("setCurrentManager", "(Ljavax/swing/RepaintManager;)V"),
    ] {
        f.declare_method(PUBLIC | STATIC | NATIVE, name, desc);
    }
    for (name, desc) in [
        ("<init>", "()V"),
        ("addInvalidComponent", ONE),
        ("removeInvalidComponent", ONE),
        ("addDirtyRegion", ADD),
        ("addDirtyRegion", "(Ljava/awt/Window;IIII)V"),
        ("addDirtyRegion", "(Ljava/applet/Applet;IIII)V"),
        (
            "getDirtyRegion",
            "(Ljavax/swing/JComponent;)Ljava/awt/Rectangle;",
        ),
        ("markCompletelyDirty", ONE),
        ("markCompletelyClean", ONE),
        ("isCompletelyDirty", "(Ljavax/swing/JComponent;)Z"),
        ("validateInvalidComponents", "()V"),
        ("paintDirtyRegions", "()V"),
        ("toString", "()Ljava/lang/String;"),
        ("setDoubleBufferMaximumSize", "(Ljava/awt/Dimension;)V"),
        ("getDoubleBufferMaximumSize", "()Ljava/awt/Dimension;"),
        ("setDoubleBufferingEnabled", "(Z)V"),
        ("isDoubleBufferingEnabled", "()Z"),
    ] {
        let sync = if matches!(
            name,
            "addInvalidComponent" | "removeInvalidComponent" | "toString"
        ) {
            SYNCHRONIZED
        } else {
            0
        };
        f.declare_method(PUBLIC | NATIVE | sync, name, desc);
    }
}
