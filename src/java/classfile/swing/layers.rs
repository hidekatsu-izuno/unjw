use super::*;
pub(crate) const LAYERS: &str = "javax/swing/JLayeredPane";
pub(crate) const PROPERTY: &str = "layeredContainerLayer";
pub(crate) const LAYER_TABLE: &str = "Ljava/util/Hashtable;";
pub(crate) const ACCESS_TABLE: &str = "()Ljava/util/Hashtable;";
pub(crate) const INDEX: &str = "(Ljava/awt/Component;)I";
pub(crate) const SET_LAYER: &str = "(Ljava/awt/Component;II)V";
pub(crate) const RAW: &str = "(Ljava/awt/Component;)Ljava/lang/Integer;";
pub(crate) const INTS: [(&str, i32); 6] = [
    ("DEFAULT_LAYER", 0),
    ("PALETTE_LAYER", 100),
    ("MODAL_LAYER", 200),
    ("POPUP_LAYER", 300),
    ("DRAG_LAYER", 400),
    ("FRAME_CONTENT_LAYER", -30000),
];
pub(super) fn declare(f: &mut ClassFile) {
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    for (key, _) in INTS {
        f.declare_field(PUBLIC | FINAL | STATIC, key, "Ljava/lang/Integer;");
    }
    string_constant(f, PUBLIC, "LAYER_PROPERTY", PROPERTY);
    f.declare_field(PRIVATE, "componentToLayer", LAYER_TABLE);
    f.declare_field(PRIVATE, "optimized", "Z");
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    for (key, desc) in [
        ("putLayer", "(Ljavax/swing/JComponent;I)V"),
        ("getLayer", "(Ljavax/swing/JComponent;)I"),
        (
            "getLayeredPaneAbove",
            "(Ljava/awt/Component;)Ljavax/swing/JLayeredPane;",
        ),
    ] {
        f.declare_method(PUBLIC | STATIC | NATIVE, key, desc);
    }
    for (key, desc) in [
        ("<init>", "()V"),
        ("remove", "(I)V"),
        ("removeAll", "()V"),
        ("isOptimizedDrawingEnabled", "()Z"),
        ("setLayer", "(Ljava/awt/Component;I)V"),
        ("setLayer", SET_LAYER),
        ("getLayer", INDEX),
        ("getIndexOf", INDEX),
        ("moveToFront", "(Ljava/awt/Component;)V"),
        ("moveToBack", "(Ljava/awt/Component;)V"),
        ("setPosition", "(Ljava/awt/Component;I)V"),
        ("getPosition", INDEX),
        ("highestLayer", "()I"),
        ("lowestLayer", "()I"),
        ("getComponentCountInLayer", "(I)I"),
        ("getComponentsInLayer", "(I)[Ljava/awt/Component;"),
        ("paint", "(Ljava/awt/Graphics;)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
    for (key, desc) in [
        ("addImpl", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
        ("getComponentToLayer", ACCESS_TABLE),
        ("getObjectForLayer", "(I)Ljava/lang/Integer;"),
        ("insertIndexForLayer", "(II)I"),
    ] {
        f.declare_method(PROTECTED | NATIVE, key, desc);
    }
    for (key, desc) in [
        ("assignLayer", "(Ljava/awt/Component;Ljava/lang/Integer;)V"),
        ("explicitLayer", RAW),
        ("checkDrawing", "()V"),
        ("indexWithout", "(Ljava/awt/Component;II)I"),
        ("forget", "(Ljava/awt/Component;)V"),
    ] {
        f.declare_method(PRIVATE | NATIVE, key, desc);
    }
}
