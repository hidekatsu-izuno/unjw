//! The layered defaults map exposes live sets whose iterators retain a snapshot.
use super::*;
use defaults::LAYERS;
pub const MAP: &str = "javax/swing/MultiUIDefaults$1";
pub const SET: &str = "javax/swing/MultiUIDefaults$2";
pub const ITER: &str = "javax/swing/MultiUIDefaults$2$1";
pub const ENTRY: &str = "javax/swing/MultiUIDefaults$2$1$1";
pub const ENUMERATOR: &str = "javax/swing/MultiUIDefaults$MultiUIDefaultsEnumerator";
pub const KIND: &str = "javax/swing/MultiUIDefaults$MultiUIDefaultsEnumerator$Type";
pub const KIND_REF: &str = "Ljavax/swing/MultiUIDefaults$MultiUIDefaultsEnumerator$Type;";
pub const OWNER: &str = "Ljavax/swing/MultiUIDefaults;";
pub const MAP_REF: &str = "Ljava/util/Map;";
pub const ITER_REF: &str = "Ljava/util/Iterator;";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const ENTRIES: &str = "()Ljava/util/Set;";
pub const HAS: &str = "(Ljava/lang/Object;)Z";
pub const NEXT: &str = "()Ljava/lang/Object;";
pub const SET_VAL: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub const SNAP: &str = "()Ljava/util/Map;";
pub const COPY: &str = "(Ljava/util/Map;)V";
pub const WALK: &str = "()Ljava/util/Iterator;";
pub const ENUM: &str = "()Ljava/util/Enumeration;";
pub const ITEMS: &str = "()Ljava/util/Collection;";
pub const METHODS: &[(&str, &str)] = &[
    ("size", "()I"),
    ("isEmpty", "()Z"),
    ("entrySet", ENTRIES),
    ("containsKey", HAS),
    ("keySet", ENTRIES),
    ("keys", ENUM),
    ("elements", ENUM),
    ("values", ITEMS),
    ("toString", "()Ljava/lang/String;"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, MAP | SET | ITER | ENTRY | ENUMERATOR)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == LAYERS
            && (METHODS.iter().any(|&(s, _)| s == k) || matches!(k, "snapshot" | "views"))
        || n == laf::DEFAULTS && k == "copyDefaultsTo"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == LAYERS {
        f.declare_field(PRIVATE | TRANSIENT, "views", MAP_REF);
        for &(k, d) in METHODS {
            f.declare_method(a, k, d);
        }
        for k in ["snapshot", "views"] {
            f.declare_method(NATIVE, k, SNAP);
        }
        return;
    }
    if n == laf::DEFAULTS {
        f.declare_method(NATIVE, "copyDefaultsTo", COPY);
        return;
    }
    f.access = FINAL;
    if n != ENUMERATOR {
        f.declare_field(0, "owner", OWNER);
    }
    match n {
        MAP => {
            f.super_class = Some("java/util/AbstractMap".into());
            f.declare_method(a, "entrySet", ENTRIES);
            f.declare_method(a, "containsKey", HAS);
        }
        SET => {
            f.super_class = Some("java/util/AbstractSet".into());
            f.declare_method(a, "size", "()I");
            f.declare_method(a, "clear", "()V");
            f.declare_method(a, "iterator", WALK);
        }
        ITER => {
            f.interfaces.push("java/util/Iterator".into());
            f.declare_field(0, "entries", ITER_REF);
            f.declare_field(PRIVATE, "current", OBJ);
            f.declare_method(a, "next", NEXT);
            f.declare_method(a, "hasNext", "()Z");
            f.declare_method(a, "remove", "()V");
        }
        ENTRY => {
            f.super_class = Some("java/util/AbstractMap$SimpleEntry".into());
            f.declare_method(a, "setValue", SET_VAL);
        }
        ENUMERATOR => {
            f.interfaces.push("java/util/Enumeration".into());
            f.declare_field(0, "entries", ITER_REF);
            f.declare_field(0, "type", KIND_REF);
            f.declare_method(a, "hasMoreElements", "()Z");
            f.declare_method(a, "nextElement", NEXT);
        }
        _ => unreachable!(),
    }
}
