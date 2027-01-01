use super::*;
pub(super) fn declare(f: &mut Definition) {
    let p = PROTECTED | NATIVE;
    for key in ["xPositions", "xExtents", "yPositions", "yExtents"] {
        f.declare_field(PRIVATE, key, "[I");
    }
    for key in [
        "calculateMajorAxisRequirements",
        "calculateMinorAxisRequirements",
        "baselineRequirements",
    ] {
        f.declare_method(p, key, text_table::REQUIREMENTS);
    }
    for key in ["layoutMajorAxis", "layoutMinorAxis", "baselineLayout"] {
        f.declare_method(p, key, text_table::LAYOUT);
    }
    for key in ["getOffset", "getSpan"] {
        f.declare_method(p, key, "(II)I");
    }
    f.declare_method(p, "layout", "(II)V");
    for (k, d) in [
        ("preferenceChanged", v::CHANGED),
        ("getResizeWeight", "(I)I"),
        ("replace", v::REPLACE),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
