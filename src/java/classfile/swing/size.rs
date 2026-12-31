use super::*;
pub(crate) const SIZE: &str = "javax/swing/SizeRequirements";
pub(crate) const SIZE_ARRAY: &str = "[Ljavax/swing/SizeRequirements;";
pub(crate) const FIELDS: [(&str, &str); 4] = [
    ("minimum", "I"),
    ("preferred", "I"),
    ("maximum", "I"),
    ("alignment", "F"),
];
pub(super) fn declare(f: &mut ClassFile) {
    f.interfaces.push("java/io/Serializable".into());
    for (key, ty) in FIELDS {
        f.declare_field(PUBLIC, key, ty);
    }
    for desc in ["()V", "(IIIF)V"] {
        f.declare_method(PUBLIC | NATIVE, "<init>", desc);
    }
    f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
    for mode in ["Tiled", "Aligned"] {
        f.declare_method(
            PUBLIC | STATIC | NATIVE,
            &format!("get{mode}SizeRequirements"),
            &format!("({SIZE_ARRAY})L{SIZE};"),
        );
        for direction in ["", "Z"] {
            f.declare_method(
                PUBLIC | STATIC | NATIVE,
                &format!("calculate{mode}Positions"),
                &format!("(IL{SIZE};{SIZE_ARRAY}[I[I{direction})V"),
            );
        }
    }
    f.declare_method(
        PUBLIC | STATIC | NATIVE,
        "adjustSizes",
        &format!("(I{SIZE_ARRAY})[I"),
    );
}
