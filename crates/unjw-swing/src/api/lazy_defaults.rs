//! Deferred UI resources, reflection-based defaults and class resolution.
use super::*;
pub const INPUT: &str = "javax/swing/UIDefaults$LazyInputMap";
pub const PROXY: &str = "javax/swing/UIDefaults$ProxyLazyValue";
pub const ICON: &str = "javax/swing/LookAndFeel$LazyIcon";
pub const ARGS: &str = "[Ljava/lang/Object;";
pub const TEXT: &str = "Ljava/lang/String;";
pub const CLASS: &str = "Ljava/lang/Class;";
pub const BUNDLES: &str = "Ljava/util/Vector;";
pub const MAKE: &str = "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Object;";
pub const INIT: &str = "(Ljava/lang/Class;Ljava/lang/String;)V";
pub const GET_UI_CLASS: &str = "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljava/lang/Class;";
pub const VALUES: &str = "(Ljava/util/Locale;)Ljava/util/HashMap;";
pub const LOOKUP: &str = "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/Object;";
pub fn binding(n: &str) -> bool {
    matches!(n, INPUT | PROXY | ICON | KEYS | ITER)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == laf::LAF && k == "makeIcon"
        || n == laf::INFO && k == "toString"
        || n == laf::DEFAULTS
            && matches!(
                k,
                "getUIError"
                    | "getUIClass"
                    | "addResourceBundle"
                    | "addInternalBundle"
                    | "removeResourceBundle"
                    | "keySet"
                    | "lookupBundle"
                    | "resourceValues"
            )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        KEYS | ITER => key_view(f, n),
        INPUT | PROXY | ICON => {
            f.interfaces.push(defaults::LAZY.into());
            f.declare_method(a, "createValue", defaults::CREATE);
            if n == INPUT {
                f.declare_field(PRIVATE, "bindings", ARGS);
                f.declare_method(a, "<init>", defaults::PAIRS);
            } else if n == ICON {
                f.access = FINAL;
                f.declare_method(NATIVE, "<init>", INIT);
                f.declare_field(PRIVATE, "base", CLASS);
                f.declare_field(PRIVATE, "path", TEXT);
            } else {
                f.declare_field(PRIVATE, "className", TEXT);
                f.declare_field(PRIVATE, "methodName", TEXT);
                f.declare_field(PRIVATE, "args", ARGS);
                for d in [
                    "(Ljava/lang/String;)V",
                    "(Ljava/lang/String;Ljava/lang/String;)V",
                    "(Ljava/lang/String;[Ljava/lang/Object;)V",
                    "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V",
                ] {
                    f.declare_method(a, "<init>", d);
                }
            }
        }
        laf::DEFAULTS => {
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(FINAL | SYNCHRONIZED | NATIVE, "addInternalBundle", "(Ljava/lang/String;)V");
            f.declare_field(PRIVATE, "resourceBundles", BUNDLES);
            f.declare_field(PRIVATE, "resourceCache", "Ljava/util/HashMap;");
            f.declare_method(NATIVE, "resourceValues", VALUES);
            for key in ["addResourceBundle", "removeResourceBundle"] {
                f.declare_method(a, key, "(Ljava/lang/String;)V");
            }
            f.declare_method(a, "getUIClass", "(Ljava/lang/String;)Ljava/lang/Class;");
            f.declare_method(a, "getUIClass", GET_UI_CLASS);
            f.declare_method(PROTECTED | NATIVE, "getUIError", "(Ljava/lang/String;)V");
            f.declare_method(a, "keySet", "()Ljava/util/Set;");
            f.declare_method(NATIVE, "lookupBundle", LOOKUP);
        }
        laf::LAF => f.declare_method(a | STATIC, "makeIcon", MAKE),
        laf::INFO => f.declare_method(a, "toString", laf::GET_TEXT),
        _ => {}
    }
}
pub const KEYS: &str = "javax/swing/UIDefaults$1";
pub const ITER: &str = "javax/swing/UIDefaults$1$1";
pub const SET: &str = "Ljava/util/Set;";
pub const KEY_INIT: &str = "(Ljava/util/Set;)V";
fn key_view(f: &mut Definition, n: &str) {
    f.access = FINAL;
    f.declare_method(NATIVE, "<init>", KEY_INIT);
    f.declare_field(PRIVATE, "keys", SET);
    let a = PUBLIC | NATIVE;
    if n == KEYS {
        f.super_class = Some("java/util/AbstractSet".into());
        for (k, d) in [
            ("size", "()I"),
            ("contains", "(Ljava/lang/Object;)Z"),
            ("remove", "(Ljava/lang/Object;)Z"),
            ("clear", "()V"),
            ("iterator", "()Ljava/util/Iterator;"),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.interfaces.push("java/util/Iterator".into());
        f.declare_field(PRIVATE, "snapshot", ARGS);
        f.declare_field(PRIVATE, "index", "I");
        f.declare_field(PRIVATE, "current", "Ljava/lang/Object;");
        for (k, d) in [
            ("hasNext", "()Z"),
            ("next", "()Ljava/lang/Object;"),
            ("remove", "()V"),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
