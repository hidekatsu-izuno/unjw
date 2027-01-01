//! Nimbus application overrides and look-and-feel entry points.
use super::{synth as s, *};

pub mod artwork;
pub mod derived;
pub mod effect;
pub const TREE: &str = "javax/swing/plaf/nimbus/NimbusDefaults$ColorTree";
pub const TREE_REF: &str = "Ljavax/swing/plaf/nimbus/NimbusDefaults$ColorTree;";
pub mod region;

pub const PAINTER_IMPL: &str = "javax/swing/plaf/nimbus/SynthPainterImpl";
pub const PAINT_INIT: &str = "(Ljavax/swing/plaf/nimbus/NimbusStyle;)V";
pub const STYLE: &str = "javax/swing/plaf/nimbus/NimbusStyle";
pub const FACTORY: &str = "javax/swing/plaf/nimbus/NimbusLookAndFeel$1";
pub const STATE: &str = "javax/swing/plaf/nimbus/State";
pub const LOOKUP: &str = "(Ljavax/swing/JComponent;Ljavax/swing/plaf/synth/Region;)Ljavax/swing/plaf/nimbus/NimbusStyle;";
pub const DERIVE: &str = "(Ljava/lang/String;FFFIZ)Ljava/awt/Color;";
pub const BLEND: &str = "(Ljava/awt/Color;Ljava/awt/Color;FZ)Ljava/awt/Color;";
pub const MIX: &str = "(Ljava/awt/Color;Ljava/awt/Color;F)Ljava/awt/Color;";
pub const PAINTER: &str = "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/Painter;";
pub const REGISTER: &str = "(Ljavax/swing/plaf/synth/Region;Ljava/lang/String;)V";
pub const PREFIX: &str = "(Ljava/lang/String;)V";
pub const VISIT: &str = "(ILjava/lang/Object;)Ljava/lang/Object;";
pub const WEAK_REF: &str = "Ljava/util/WeakHashMap;";
pub const FACTORY_INIT: &str = "(Ljava/util/HashMap;Ljava/util/WeakHashMap;)V";
pub const INSTALL: &str = "(Ljavax/swing/UIDefaults;)V";
pub const ENTRY: &str = "(ILjavax/swing/UIDefaults;Ljavax/swing/JComponent;Ljava/util/Enumeration;[C)Ljava/lang/Object;";
pub const OVERRIDE: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/String;)Ljava/lang/Object;";

pub fn binding(n: &str) -> bool {
    matches!(
        n,
        STYLE
            | FACTORY
            | effect::CACHE
            | TREE
            | STATE
            | PAINTER_IMPL
            | region::BASE
            | region::CTX
            | artwork::BUILTIN
            | artwork::ICON
            | derived::COLOR
            | derived::RESOURCE
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == laf::NIMBUS
            && matches!(
                k,
                "getStyle"
                    | "getDerivedColor"
                    | "register"
                    | "getDefaults"
                    | "initialize"
                    | "listen"
                    | "uninitialize"
                    | "shouldUpdateStyleOnAncestorChanged"
                    | "shouldUpdateStyleOnEvent"
            )
}
pub(super) fn extend_laf(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.declare_field(PRIVATE, "uiDefaults", "Ljavax/swing/UIDefaults;");
    f.declare_method(PUBLIC | NATIVE, "getDefaults", laf::GET_DEFAULTS);
    f.declare_field(PRIVATE, "derivedColors", s::MAP);
    f.declare_field(PRIVATE, "prefixes", s::MAP);
    f.declare_field(PRIVATE, "overrideCache", WEAK_REF);
    f.declare_method(a, "initialize", "()V");
    f.declare_method(a, "uninitialize", "()V");
    f.declare_field(PRIVATE, "listener", TREE_REF);
    f.declare_method(PRIVATE | NATIVE, "listen", "()V");
    f.declare_method(a | STATIC, "getStyle", LOOKUP);
    f.declare_method(a, "register", REGISTER);
    f.declare_method(a, "shouldUpdateStyleOnAncestorChanged", "()Z");
    f.declare_method(
        PROTECTED | NATIVE,
        "shouldUpdateStyleOnEvent",
        "(Ljava/beans/PropertyChangeEvent;)Z",
    );
    f.declare_method(a, "getDerivedColor", DERIVE);
    for d in [BLEND, MIX] {
        f.declare_method(PROTECTED | FINAL | NATIVE, "getDerivedColor", d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        artwork::BUILTIN | artwork::ICON => artwork::declare(f, n),
        derived::COLOR | derived::RESOURCE => derived::declare(f, n),
        region::BASE | region::CTX => region::declare(f, n),
        effect::CACHE => effect::declare(f),
        TREE => {
            f.access &= !PUBLIC;
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE | FINAL, "colors", s::MAP);
            f.declare_method(NATIVE, "<init>", "(Ljava/util/HashMap;)V");
            f.declare_method(
                PUBLIC | NATIVE,
                "propertyChange",
                "(Ljava/beans/PropertyChangeEvent;)V",
            );
        }
        STATE => {
            f.access |= ABSTRACT;
            f.declare_field(PRIVATE, "name", s::STR);
            f.declare_method(PROTECTED | NATIVE, "<init>", PREFIX);
            f.declare_method(a, "toString", laf::GET_TEXT);
            f.declare_method(
                PROTECTED | ABSTRACT,
                "isInState",
                "(Ljavax/swing/JComponent;)Z",
            );
        }
        FACTORY => {
            f.super_class = Some(s::FACTORY.into());
            f.declare_field(PRIVATE, "prefixes", s::MAP);
            f.declare_field(PRIVATE, "overrideCache", WEAK_REF);
            f.declare_field(PRIVATE, "shared", s::MAP);
            f.declare_method(NATIVE, "<init>", FACTORY_INIT);
            f.declare_method(PRIVATE | STATIC | NATIVE, "visit", VISIT);
            f.declare_method(a, "getStyle", s::STYLE_FOR);
        }
        PAINTER_IMPL => {
            s::declare(f, s::PAINTER);
            f.methods.retain(|m| m.name != "<init>");
            f.access = FINAL;
            f.super_class = Some(s::PAINTER.into());
            f.declare_field(PRIVATE, "style", s::STYLE_REF);
            f.declare_method(NATIVE, "<init>", PAINT_INIT);
        }
        STYLE => {
            f.declare_method(STATIC | NATIVE, "installPalette", INSTALL);
            f.declare_method(
                a,
                "installDefaults",
                "(Ljavax/swing/plaf/synth/SynthContext;)V",
            );
            f.declare_field(PRIVATE, "painter", "Ljavax/swing/plaf/synth/SynthPainter;");
            f.declare_method(a, "getPainter", s::GET_PAINTER);

            f.access |= FINAL;
            for (key, name) in [("LARGE", "large"), ("SMALL", "small"), ("MINI", "mini")] {
                string_constant(f, PUBLIC, &format!("{key}_KEY"), name);
                f.declare_field(PUBLIC | FINAL | STATIC, &format!("{key}_SCALE"), "D");
            }
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(a, "getFont", s::GET_FONT);
            f.super_class = Some(s::STYLE.into());
            f.declare_field(PRIVATE, "prefix", s::STR);
            f.declare_method(NATIVE, "<init>", PREFIX);
            f.declare_method(PRIVATE | STATIC | NATIVE, "synthValue", s::EMIT);
            f.declare_method(PRIVATE | NATIVE, "lookupOverride", OVERRIDE);
            f.declare_method(PRIVATE | STATIC | NATIVE, "overrideEntry", ENTRY);
            f.declare_method(a, "get", s::READ);
            f.declare_method(
                a,
                "getInsets",
                "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Insets;)Ljava/awt/Insets;",
            );
            f.declare_method(a, "isOpaque", "(Ljavax/swing/plaf/synth/SynthContext;)Z");
            f.declare_method(PROTECTED | NATIVE, "getColorForState", s::GET_COLOR);
            f.declare_method(PROTECTED | NATIVE, "getFontForState", s::GET_FONT);
            for name in [
                "getBackgroundPainter",
                "getForegroundPainter",
                "getBorderPainter",
            ] {
                f.declare_method(a, name, PAINTER);
            }
        }
        _ => unreachable!(),
    }
}
