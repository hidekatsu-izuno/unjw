use super::*;
pub(crate) const LAYERS: &str = "javax/swing/MultiUIDefaults";
pub(crate) const TABLES: &str = "[Ljavax/swing/UIDefaults;";
pub(crate) const LAYER_CTOR: &str = "([Ljavax/swing/UIDefaults;)V";
pub(crate) const LAZY: &str = "javax/swing/UIDefaults$LazyValue";
pub(crate) const ACTIVE: &str = "javax/swing/UIDefaults$ActiveValue";
pub(crate) const CREATE: &str = "(Ljavax/swing/UIDefaults;)Ljava/lang/Object;";
pub(crate) const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(crate) const LOCALIZED: &str = "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/Object;";
pub(crate) const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
pub(crate) const PAIRS: &str = "([Ljava/lang/Object;)V";
pub(crate) const LOCALE: &str = "Ljava/util/Locale;";
pub(super) fn declare(f: &mut ClassFile, manager: bool) {
    let a = PUBLIC | NATIVE | if manager { STATIC } else { 0 };
    f.declare_field(
        PRIVATE | if manager { STATIC } else { 0 },
        "changeSupport",
        tree_selection::PROP_DESC,
    );
    for (k, d) in [
        ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
        ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
        (
            "getPropertyChangeListeners",
            "()[Ljava/beans/PropertyChangeListener;",
        ),
        ("put", PUT),
        ("get", GET),
        ("get", LOCALIZED),
    ] {
        f.declare_method(a, k, d);
    }
    for (name, desc, _) in unjw_swing::defaults::runtime::TYPES {
        for locale in ["", "Ljava/util/Locale;"] {
            f.declare_method(a, name, &format!("(Ljava/lang/Object;{locale}){desc}"));
        }
    }
    if manager {
        f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
        f.declare_method(
            a,
            "createLookAndFeel",
            "(Ljava/lang/String;)Ljavax/swing/LookAndFeel;",
        );
        f.declare_field(
            PRIVATE | STATIC,
            "installed",
            "[Ljavax/swing/UIManager$LookAndFeelInfo;",
        );
        f.declare_method(
            a,
            "setInstalledLookAndFeels",
            "([Ljavax/swing/UIManager$LookAndFeelInfo;)V",
        );
        f.declare_method(
            a,
            "installLookAndFeel",
            "(Ljavax/swing/UIManager$LookAndFeelInfo;)V",
        );
        f.declare_method(
            a,
            "installLookAndFeel",
            "(Ljava/lang/String;Ljava/lang/String;)V",
        );
    } else {
        f.declare_field(PRIVATE, "locale", LOCALE);
        f.declare_method(a, "<init>", "(IF)V");
        f.declare_method(a, "<init>", PAIRS);
        f.declare_method(a, "putDefaults", PAIRS);
        f.declare_method(a, "getDefaultLocale", "()Ljava/util/Locale;");
        f.declare_method(a, "setDefaultLocale", "(Ljava/util/Locale;)V");
        f.declare_method(PROTECTED | NATIVE, "firePropertyChange", action::FIRE);
    }
}
