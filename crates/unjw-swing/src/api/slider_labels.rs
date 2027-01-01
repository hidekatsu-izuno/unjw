//! Standard slider label dictionary and the UI-owned labels it creates.
use super::*;
pub const SMART: &str = "javax/swing/JSlider$1SmartHashtable";
pub const MARK: &str = "javax/swing/JSlider$1SmartHashtable$LabelUIResource";
pub const DICT: &str = "java/util/Dictionary";
pub const DICT_REF: &str = "Ljava/util/Dictionary;";
pub const GET: &str = "()Ljava/util/Dictionary;";
pub const SET: &str = "(Ljava/util/Dictionary;)V";
pub const TABLE: &str = "java/util/Hashtable";
pub const CREATE: &str = "(II)Ljava/util/Hashtable;";
pub const SLIDER_REF: &str = "Ljavax/swing/JSlider;";
pub const INIT: &str = "(Ljavax/swing/JSlider;II)V";
pub const INIT_MARK: &str = "(Ljavax/swing/JSlider;I)V";
pub const PCL: &str = "java/beans/PropertyChangeListener";
pub const OBSERVE: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub const RESOURCE: &str = "javax/swing/plaf/UIResource";
const METHODS: &[(&str, &str)] = &[
    ("getLabelTable", GET),
    ("setLabelTable", SET),
    ("createStandardLabels", CREATE),
    ("createStandardLabels", "(I)Ljava/util/Hashtable;"),
    ("setFont", "(Ljava/awt/Font;)V"),
    ("imageUpdate", "(Ljava/awt/Image;IIIII)Z"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, SMART | MARK)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == range_controls::SLIDER
            && (METHODS.iter().any(|&(key, _)| key == k)
                || matches!(
                    k,
                    "updateLabelUIs"
                        | "updateLabelSizes"
                        | "setMajorTickSpacing"
                        | "setPaintLabels"
                        | "getSnapToValue"
                        | "setSnapToValue"
                ))
        || n == range_controls::BAR && k == "paintBorder"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        SMART | MARK => {
            f.declare_field(PRIVATE, "slider", SLIDER_REF);
            if n == SMART {
                f.super_class = Some(TABLE.into());
                f.interfaces.push(PCL.into());
                for key in ["increment", "start"] {
                    f.declare_field(PRIVATE, key, "I");
                }
                f.declare_field(PRIVATE, "startAtMin", "Z");
                f.declare_method(NATIVE, "<init>", INIT);
                f.declare_method(NATIVE, "createLabels", "()V");
                f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
            } else {
                f.super_class = Some(component::LABEL.into());
                f.interfaces.push(RESOURCE.into());
                f.declare_method(NATIVE, "<init>", INIT_MARK);
                f.declare_method(a, "getFont", "()Ljava/awt/Font;");
                f.declare_method(a, "getForeground", "()Ljava/awt/Color;");
            }
        }
        range_controls::SLIDER => {
            f.declare_field(PRIVATE, "labelTable", DICT_REF);
            f.declare_field(PRIVATE, "snapToValueDisabled", "Z");
            f.declare_method(NATIVE, "getSnapToValue", "()Z");
            f.declare_method(NATIVE, "setSnapToValue", "(Z)V");
            for &(k, d) in METHODS {
                f.declare_method(a, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "updateLabelUIs", "()V");
            f.declare_method(PRIVATE | NATIVE, "updateLabelSizes", "()V");
        }
        range_controls::BAR => {
            f.declare_method(PROTECTED | NATIVE, "paintBorder", "(Ljava/awt/Graphics;)V")
        }
        _ => {}
    }
}
