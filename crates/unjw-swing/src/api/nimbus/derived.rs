//! Derived colors retain a reference to the parent UI default by name.
use super::*;
pub const COLOR: &str = "javax/swing/plaf/nimbus/DerivedColor";
pub const RESOURCE: &str = "javax/swing/plaf/nimbus/DerivedColor$UIResource";
pub const INIT: &str = "(Ljava/lang/String;FFFI)V";
pub const CHANNELS: [(&str, &str, &str); 5] = [
    ("uiDefaultParentName", s::STR, "getUiDefaultParentName"),
    ("hOffset", "F", "getHueOffset"),
    ("sOffset", "F", "getSaturationOffset"),
    ("bOffset", "F", "getBrightnessOffset"),
    ("aOffset", "I", "getAlphaOffset"),
];
pub(super) fn declare(f: &mut Definition, n: &str) {
    f.access &= !PUBLIC;
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "equals", "(Ljava/lang/Object;)Z");
    f.declare_method(PUBLIC | NATIVE, "hashCode", "()I");
    if n == RESOURCE {
        f.super_class = Some(COLOR.into());
        f.interfaces.push(resources::RESOURCE.into());
        return;
    }
    f.super_class = Some("java/awt/Color".into());
    for (key, sig, getter) in CHANNELS {
        f.declare_field(PRIVATE | FINAL, key, sig);
        f.declare_method(PUBLIC | NATIVE, getter, &format!("(){sig}"));
    }
    f.declare_field(PRIVATE, "argbValue", "I");
    f.declare_method(PUBLIC | NATIVE, "getRGB", "()I");
    f.declare_method(PUBLIC | NATIVE, "rederiveColor", "()V");
}
