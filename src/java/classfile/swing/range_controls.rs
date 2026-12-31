//! Public progress bar and slider contracts. The application retains its
//! BoundedRangeModel and can replace the UI or change listener.
use super::*;
pub(crate) const SCROLL: &str = "javax/swing/JScrollBar";
pub(crate) const SCROLL_RELAY: &str = "javax/swing/JScrollBar$ModelListener";
pub(crate) const ADJUST_LISTENER: &str = "java/awt/event/AdjustmentListener";
pub(crate) const ADJUST_ARRAY: &str = "()[Ljava/awt/event/AdjustmentListener;";
pub(crate) const ADJUST_EVENT: &str = "java/awt/event/AdjustmentEvent";
pub(crate) const BAR: &str = "javax/swing/JProgressBar";
pub(crate) const SLIDER: &str = "javax/swing/JSlider";
pub(crate) const BAR_RELAY: &str = "javax/swing/JProgressBar$ModelListener";
pub(crate) const SLIDER_RELAY: &str = "javax/swing/JSlider$ModelListener";
pub(crate) const BOUNDED: &str = "javax/swing/BoundedRangeModel";
pub(crate) const BOUNDED_TYPE: &str = "Ljavax/swing/BoundedRangeModel;";
pub(crate) const READ_RANGE: &str = "()Ljavax/swing/BoundedRangeModel;";
pub(crate) const WRITE_RANGE: &str = "(Ljavax/swing/BoundedRangeModel;)V";
pub(crate) const RELAY: &str = "Ljavax/swing/event/ChangeListener;";
pub(crate) const NEW_RELAY: &str = "()Ljavax/swing/event/ChangeListener;";
pub(crate) const RELAY_ARG: &str = "(Ljavax/swing/JComponent;)V";
pub(crate) const SLIDER_FLAGS: [&str; 5] = [
    "PaintLabels",
    "PaintTicks",
    "PaintTrack",
    "SnapToTicks",
    "Inverted",
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        SCROLL | BAR | SLIDER | BAR_RELAY | SLIDER_RELAY | SCROLL_RELAY
    )
}
pub(crate) fn ui_id(widget: &str) -> &'static str {
    match widget {
        BAR => "ProgressBarUI",
        SCROLL => "ScrollBarUI",
        _ => "SliderUI",
    }
}
pub(crate) fn model_field(widget: &str) -> &'static str {
    if widget == SLIDER {
        "sliderModel"
    } else {
        "model"
    }
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if !binding(name) {
        return false;
    }
    let a = PUBLIC | NATIVE;
    if matches!(name, BAR_RELAY | SLIDER_RELAY | SCROLL_RELAY) {
        f.interfaces
            .extend([LISTENER.into(), "java/io/Serializable".into()]);
        f.declare_field(PRIVATE, "target", "Ljavax/swing/JComponent;");
        f.declare_method(a, "<init>", RELAY_ARG);
        f.declare_method(a, "stateChanged", spinner::CHANGE_EVENT);
        return true;
    }
    let bar = name == BAR;
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.extend([
        "javax/swing/SwingConstants".into(),
        "javax/accessibility/Accessible".into(),
    ]);
    f.declare_field(PRIVATE, "listenerList", spinner::REG_TYPE);
    f.declare_field(
        PROTECTED | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    f.declare_field(PROTECTED, "changeListener", RELAY);
    f.declare_field(PROTECTED, model_field(name), BOUNDED_TYPE);
    f.declare_field(PROTECTED, "orientation", "I");
    let ctors: &[&str] = if name == SCROLL {
        &["()V", "(I)V", "(IIIII)V"]
    } else {
        &["()V", "(I)V", "(II)V", "(III)V", WRITE_RANGE]
    };
    for &desc in ctors {
        f.declare_method(a, "<init>", desc)
    }
    for prop in ["Value", "Minimum", "Maximum", "Orientation"] {
        f.declare_method(a, &format!("get{prop}"), "()I");
        f.declare_method(a, &format!("set{prop}"), "(I)V");
    }
    for (key, desc) in [
        ("getModel", READ_RANGE),
        ("setModel", WRITE_RANGE),
        ("updateUI", "()V"),
        ("getUIClassID", "()Ljava/lang/String;"),
    ] {
        f.declare_method(a, key, desc)
    }
    if name != SCROLL {
        for (key, desc) in [
            ("addChangeListener", spinner::CHANGE_DESC),
            ("removeChangeListener", spinner::CHANGE_DESC),
            (
                "getChangeListeners",
                "()[Ljavax/swing/event/ChangeListener;",
            ),
        ] {
            f.declare_method(a, key, desc)
        }
        f.declare_method(PROTECTED | NATIVE, "createChangeListener", NEW_RELAY);
        f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
    } else {
        f.declare_method(NATIVE, "createChangeListener", NEW_RELAY);
    }
    let ty = format!("Ljavax/swing/plaf/{};", ui_id(name));
    f.declare_method(a, "getUI", &format!("(){ty}"));
    f.declare_method(a, "setUI", &format!("({ty})V"));
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    if name == SCROLL {
        for size in ["MinimumSize", "MaximumSize"] {
            f.declare_method(a, &format!("get{size}"), "()Ljava/awt/Dimension;");
            f.declare_method(a, &format!("set{size}"), "(Ljava/awt/Dimension;)V");
        }
        f.declare_method(a, "setEnabled", "(Z)V");
        f.interfaces.push("java/awt/Adjustable".into());
        for prop in ["UnitIncrement", "BlockIncrement", "VisibleAmount"] {
            if prop != "VisibleAmount" {
                f.declare_field(PROTECTED, &property_name(prop), "I");
                f.declare_method(a, &format!("get{prop}"), "(I)I");
            }
            f.declare_method(a, &format!("get{prop}"), "()I");
            f.declare_method(a, &format!("set{prop}"), "(I)V");
        }
        for (key, desc) in [
            ("getValueIsAdjusting", "()Z"),
            ("setValueIsAdjusting", "(Z)V"),
            ("setValues", "(IIII)V"),
            ("getAdjustmentListeners", ADJUST_ARRAY),
            (
                "addAdjustmentListener",
                "(Ljava/awt/event/AdjustmentListener;)V",
            ),
            (
                "removeAdjustmentListener",
                "(Ljava/awt/event/AdjustmentListener;)V",
            ),
        ] {
            f.declare_method(a, key, desc);
        }
        f.declare_method(PROTECTED | NATIVE, "fireAdjustmentValueChanged", "(III)V");
        f.declare_method(NATIVE, "fireAdjustmentValueChanged", "(IIIZ)V");
    } else if bar {
        for (prop, field) in [
            ("StringPainted", "paintString"),
            ("BorderPainted", "paintBorder"),
            ("Indeterminate", "indeterminate"),
        ] {
            f.declare_field(
                if field == "indeterminate" {
                    PRIVATE
                } else {
                    PROTECTED
                },
                field,
                "Z",
            );
            f.declare_method(a, &format!("is{prop}"), "()Z");
            f.declare_method(a, &format!("set{prop}"), "(Z)V");
        }
        f.declare_field(PROTECTED, "progressString", "Ljava/lang/String;");
        f.declare_field(PRIVATE, "format", "Ljava/text/NumberFormat;");
        f.declare_method(a, "getString", "()Ljava/lang/String;");
        f.declare_method(a, "setString", "(Ljava/lang/String;)V");
        f.declare_method(a, "getPercentComplete", "()D");
    } else {
        f.declare_method(a, "<init>", "(IIII)V");
        f.declare_method(a, "getValueIsAdjusting", "()Z");
        f.declare_method(a, "setValueIsAdjusting", "(Z)V");
        for prop in ["Extent", "MajorTickSpacing", "MinorTickSpacing"] {
            if prop != "Extent" {
                f.declare_field(PROTECTED, &property_name(prop), "I");
            }
            f.declare_method(a, &format!("get{prop}"), "()I");
            f.declare_method(a, &format!("set{prop}"), "(I)V");
        }
        for prop in SLIDER_FLAGS {
            f.declare_field(
                if prop == "SnapToTicks" {
                    PROTECTED
                } else {
                    PRIVATE
                },
                &property_name(prop),
                "Z",
            );
            f.declare_method(a, &format!("get{prop}"), "()Z");
            f.declare_method(a, &format!("set{prop}"), "(Z)V");
        }
    }
    true
}
pub(crate) fn property_name(prop: &str) -> String {
    format!("{}{}", prop[..1].to_ascii_lowercase(), &prop[1..])
}
