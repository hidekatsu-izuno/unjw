//! Spring's public contract and the object identities used by its factories.
use super::*;
pub(crate) const SPRING: &str = "javax/swing/Spring";
pub(crate) const STATIC_SPRING: &str = "javax/swing/Spring$StaticSpring";
pub(crate) const WIDTH: &str = "javax/swing/Spring$WidthSpring";
pub(crate) const HEIGHT: &str = "javax/swing/Spring$HeightSpring";
pub(crate) const NEGATIVE: &str = "javax/swing/Spring$NegativeSpring";
pub(crate) const SCALE: &str = "javax/swing/Spring$ScaleSpring";
pub(crate) const SUM: &str = "javax/swing/Spring$SumSpring";
pub(crate) const MAXIMUM: &str = "javax/swing/Spring$MaxSpring";
pub(crate) const QUERIES: [&str; 4] = [
    "getMinimumValue",
    "getPreferredValue",
    "getMaximumValue",
    "getValue",
];
pub(crate) const TYPES: [&str; 7] = [STATIC_SPRING, WIDTH, HEIGHT, NEGATIVE, SCALE, SUM, MAXIMUM];
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, SPRING | CONSTRAINTS | BASELINE_MAP | LAYOUT | PROXY) || TYPES.contains(&name)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    if name == LAYOUT {
        return layout(f);
    }
    if name == CONSTRAINTS {
        return constraints(f);
    }
    let abstract_type = name == SPRING;
    let a = if abstract_type {
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    for key in QUERIES {
        f.declare_method(a, key, "()I");
    }
    f.declare_method(a, "setValue", "(I)V");
    if abstract_type {
        f.access |= ABSTRACT;
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
        let index = f.pool.entries.len() as u16;
        f.pool
            .entries
            .push(Constant::Number(Number::Int(unjw_swing::spring::UNSET)));
        f.declare_field(PUBLIC | STATIC | FINAL, "UNSET", "I");
        f.fields.last_mut().unwrap().constant = Some(index);
        for (key, params) in [
            ("constant", "I"),
            ("constant", "III"),
            ("width", "Ljava/awt/Component;"),
            ("height", "Ljava/awt/Component;"),
            ("minus", "Ljavax/swing/Spring;"),
            ("scale", "Ljavax/swing/Spring;F"),
            ("sum", "Ljavax/swing/Spring;Ljavax/swing/Spring;"),
            ("max", "Ljavax/swing/Spring;Ljavax/swing/Spring;"),
        ] {
            f.declare_method(
                PUBLIC | STATIC | NATIVE,
                key,
                &format!("({params})Ljavax/swing/Spring;"),
            );
        }
    } else {
        f.super_class = Some(SPRING.into());
        if name == PROXY {
            f.declare_field(0, "layout", LAYOUT_TYPE);
            f.declare_field(0, "component", CHILD_TYPE);
            f.declare_field(0, "edge", "Ljava/lang/String;");
            f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
            return;
        }
        if name == BASELINE_MAP {
            f.declare_field(0, "spring", SPRING_TYPE);
            f.declare_field(0, "component", CHILD_TYPE);
            f.declare_field(0, "inverse", "Z");
            return;
        }
        f.declare_field(0, "values", "[I");
        f.declare_field(0, "first", "Ljava/lang/Object;");
        f.declare_field(0, "second", "Ljava/lang/Object;");
        f.declare_field(0, "factor", "F");
        if matches!(name, STATIC_SPRING | SUM | MAXIMUM) {
            f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
        }
    }
}
pub(crate) const CONSTRAINTS: &str = "javax/swing/SpringLayout$Constraints";
pub(crate) const BASELINE_MAP: &str = "javax/swing/SpringLayout$Constraints$1";
pub(crate) const MAP_FACTORY: &str =
    "(Ljavax/swing/Spring;Ljava/awt/Component;Z)Ljavax/swing/Spring;";
pub(crate) const SPRINGS: &str = "[Ljavax/swing/Spring;";
pub(crate) const SPRING_TYPE: &str = "Ljavax/swing/Spring;";
pub(crate) const CHILD_TYPE: &str = "Ljava/awt/Component;";
pub(crate) const DEFAULTS: &str = "(Ljava/awt/Component;)V";
pub(crate) const NAMED_GET: &str = "(Ljava/lang/String;)Ljavax/swing/Spring;";
pub(crate) const NAMED_SET: &str = "(Ljava/lang/String;Ljavax/swing/Spring;)V";
fn constraints(f: &mut ClassFile) {
    f.declare_field(0, "edges", SPRINGS);
    f.declare_field(0, "history", "[I");
    f.declare_field(0, "component", CHILD_TYPE);
    f.declare_method(STATIC | NATIVE, "mapBaseline", MAP_FACTORY);
    f.declare_method(NATIVE, "applyDefaults", DEFAULTS);
    for desc in [
        "()V",
        DEFAULTS,
        "(Ljavax/swing/Spring;Ljavax/swing/Spring;)V",
        "(Ljavax/swing/Spring;Ljavax/swing/Spring;Ljavax/swing/Spring;Ljavax/swing/Spring;)V",
    ] {
        f.declare_method(PUBLIC | NATIVE, "<init>", desc);
    }
    for name in ["X", "Y", "Width", "Height"] {
        f.declare_method(
            PUBLIC | NATIVE,
            &format!("get{name}"),
            "()Ljavax/swing/Spring;",
        );
        f.declare_method(
            PUBLIC | NATIVE,
            &format!("set{name}"),
            "(Ljavax/swing/Spring;)V",
        );
    }
    f.declare_method(PUBLIC | NATIVE, "getConstraint", NAMED_GET);
    f.declare_method(PUBLIC | NATIVE, "setConstraint", NAMED_SET);
}
pub(crate) const LAYOUT: &str = "javax/swing/SpringLayout";
pub(crate) const PROXY: &str = "javax/swing/SpringLayout$SpringProxy";
pub(crate) const GET_RULES: &str = "(Ljava/awt/Component;)Ljavax/swing/SpringLayout$Constraints;";
pub(crate) const GET_PROXY: &str = "(Ljava/lang/String;Ljava/awt/Component;)Ljavax/swing/Spring;";
pub(crate) const PUT_SPRING: &str = "(Ljava/lang/String;Ljava/awt/Component;Ljavax/swing/Spring;Ljava/lang/String;Ljava/awt/Component;)V";
pub(crate) const DEPENDENCY: &str = "(Ljavax/swing/Spring;I)Ljavax/swing/Spring;";
pub(crate) const DELEGATE: &str = "(Ljavax/swing/Spring;Ljava/awt/Component;I)Z";
pub(crate) const LAYOUT_TYPE: &str = "Ljavax/swing/SpringLayout;";
fn layout(f: &mut ClassFile) {
    f.interfaces.push("java/awt/LayoutManager2".into());
    f.declare_field(PRIVATE, "components", "Ljava/util/HashMap;");
    f.declare_field(PRIVATE, "cyclicReference", SPRING_TYPE);
    for (key, e) in [
        "WEST",
        "NORTH",
        "EAST",
        "SOUTH",
        "WIDTH",
        "HEIGHT",
        "HORIZONTAL_CENTER",
        "VERTICAL_CENTER",
        "BASELINE",
    ]
    .into_iter()
    .zip(unjw_swing::spring::Edge::ALL)
    {
        string_constant(f, PUBLIC, key, e.name());
    }
    for (key, desc) in [
        ("<init>", "()V"),
        ("getConstraints", GET_RULES),
        ("getConstraint", GET_PROXY),
        ("putConstraint", PUT_SPRING),
        (
            "putConstraint",
            "(Ljava/lang/String;Ljava/awt/Component;ILjava/lang/String;Ljava/awt/Component;)V",
        ),
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        (
            "addLayoutComponent",
            "(Ljava/awt/Component;Ljava/lang/Object;)V",
        ),
        ("removeLayoutComponent", DEFAULTS),
        ("getLayoutAlignmentX", "(Ljava/awt/Container;)F"),
        ("getLayoutAlignmentY", "(Ljava/awt/Container;)F"),
        ("layoutContainer", "(Ljava/awt/Container;)V"),
        ("invalidateLayout", "(Ljava/awt/Container;)V"),
        (
            "minimumLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "preferredLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "maximumLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
    f.declare_method(STATIC | NATIVE, "dependency", DEPENDENCY);
    f.declare_method(STATIC | NATIVE, "delegates", DELEGATE);
}
