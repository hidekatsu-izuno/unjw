//! Private Swing context and typed lookups, shared by UI delegates.
use super::*;
pub const CONTEXT: &str = "javax/swing/internal/SwingContext";
pub const CURRENT: &str = "()Ljavax/swing/internal/SwingContext;";
pub const CTX: &str = "Ljavax/swing/internal/SwingContext;";
pub const LOOKUP: &str = "javax/swing/internal/DefaultLookup";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthDefaultLookup";
pub const ACTION: &str = "javax/swing/internal/UIAction";
pub const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
pub const INSTALL: &str = "(Ljavax/swing/internal/DefaultLookup;)V";
pub const VALUE: &str =
    "(Ljavax/swing/JComponent;Ljavax/swing/plaf/ComponentUI;Ljava/lang/String;)Ljava/lang/Object;";
pub const TYPES: [(&str, &str); 6] = [
    ("getInt", "I"),
    ("getBoolean", "Z"),
    ("getColor", "Ljava/awt/Color;"),
    ("getInsets", "Ljava/awt/Insets;"),
    ("getIcon", "Ljavax/swing/Icon;"),
    ("getBorder", "Ljavax/swing/border/Border;"),
];
pub const GAP: &str = "(Ljavax/swing/JComponent;I)I";
pub const GAP_OFFSET: &str = "(Ljavax/swing/JComponent;II)I";
pub const PAIR: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;II)I";
pub const LABEL: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;I)Z";
pub fn binding(n: &str) -> bool {
    matches!(n, CONTEXT | LOOKUP | SYNTH | ACTION)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        CONTEXT => {
            f.access |= FINAL;
            f.declare_field(PRIVATE | STATIC | FINAL, "instance", CTX);
            f.declare_field(PRIVATE | FINAL, "values", synth::MAP);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(PRIVATE | NATIVE, "<init>", "()V");
            f.declare_method(a | STATIC, "current", CURRENT);
            for (key, d) in [("get", GET), ("put", PUT), ("remove", GET)] {
                f.declare_method(a | SYNCHRONIZED, key, d);
            }
        }
        LOOKUP => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a | STATIC, "setDefaultLookup", INSTALL);
            f.declare_method(a | STATIC, "get", VALUE);
            f.declare_method(a, "getDefault", VALUE);
            for (key, d) in TYPES {
                for arg in ["", d] {
                    f.declare_method(a|STATIC,key,&format!("(Ljavax/swing/JComponent;Ljavax/swing/plaf/ComponentUI;Ljava/lang/String;{arg}){d}"));
                }
            }
        }
        SYNTH => {
            f.super_class = Some(LOOKUP.into());
            f.access &= !PUBLIC;
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(a, "getDefault", VALUE);
        }
        ACTION => {
            f.access |= ABSTRACT;
            f.interfaces.push(ACTION_API.into());
            f.declare_field(PRIVATE, "name", "Ljava/lang/String;");
            f.declare_method(a, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(a | FINAL, "getName", "()Ljava/lang/String;");
            f.declare_method(a | FINAL, "isEnabled", "()Z");
            for (key, d) in [
                ("getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
                ("putValue", action::PUT),
                ("setEnabled", "(Z)V"),
                ("accept", "(Ljava/lang/Object;)Z"),
                ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
                ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
            ] {
                f.declare_method(a, key, d);
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn style(f: &mut Definition) {
    f.declare_field(PRIVATE | STATIC | FINAL, "INSTANCE", style::STYLE_TYPE);
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    f.declare_method(PUBLIC | NATIVE | STATIC, "getInstance", style::GET);
    f.declare_method(PUBLIC | NATIVE, "getButtonGap", GAP);
    for (k, d) in [
        ("flipDirection", "(I)I"),
        ("getIndent", GAP),
        ("getButtonGap", GAP_OFFSET),
        ("getButtonGap", PAIR),
        ("isLabelAndNonlabel", LABEL),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
