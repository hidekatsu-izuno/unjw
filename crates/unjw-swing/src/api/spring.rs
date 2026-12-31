//! Spring's public contract and the object identities used by its factories.
use super::*;
pub const SPRING: &str = "javax/swing/Spring";
pub const STATIC_SPRING: &str = "javax/swing/Spring$StaticSpring";
pub const WIDTH: &str = "javax/swing/Spring$WidthSpring";
pub const HEIGHT: &str = "javax/swing/Spring$HeightSpring";
pub const NEGATIVE: &str = "javax/swing/Spring$NegativeSpring";
pub const SCALE: &str = "javax/swing/Spring$ScaleSpring";
pub const SUM: &str = "javax/swing/Spring$SumSpring";
pub const MAXIMUM: &str = "javax/swing/Spring$MaxSpring";
pub const QUERIES: [&str; 4] = [
    "getMinimumValue",
    "getPreferredValue",
    "getMaximumValue",
    "getValue",
];
pub const TYPES: [&str; 7] = [STATIC_SPRING, WIDTH, HEIGHT, NEGATIVE, SCALE, SUM, MAXIMUM];
pub fn binding(name: &str) -> bool {
    matches!(name, SPRING | CONSTRAINTS | BASELINE_MAP | LAYOUT | PROXY) || TYPES.contains(&name)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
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
        let index = f.literal(Literal::Integer(crate::spring::UNSET));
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
pub const CONSTRAINTS: &str = "javax/swing/SpringLayout$Constraints";
pub const BASELINE_MAP: &str = "javax/swing/SpringLayout$Constraints$1";
pub const MAP_FACTORY: &str = "(Ljavax/swing/Spring;Ljava/awt/Component;Z)Ljavax/swing/Spring;";
pub const SPRINGS: &str = "[Ljavax/swing/Spring;";
pub const SPRING_TYPE: &str = "Ljavax/swing/Spring;";
pub const CHILD_TYPE: &str = "Ljava/awt/Component;";
pub const DEFAULTS: &str = "(Ljava/awt/Component;)V";
pub const NAMED_GET: &str = "(Ljava/lang/String;)Ljavax/swing/Spring;";
pub const NAMED_SET: &str = "(Ljava/lang/String;Ljavax/swing/Spring;)V";
fn constraints(f: &mut Definition) {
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
pub const LAYOUT: &str = "javax/swing/SpringLayout";
pub const PROXY: &str = "javax/swing/SpringLayout$SpringProxy";
pub const GET_RULES: &str = "(Ljava/awt/Component;)Ljavax/swing/SpringLayout$Constraints;";
pub const GET_PROXY: &str = "(Ljava/lang/String;Ljava/awt/Component;)Ljavax/swing/Spring;";
pub const PUT_SPRING: &str = "(Ljava/lang/String;Ljava/awt/Component;Ljavax/swing/Spring;Ljava/lang/String;Ljava/awt/Component;)V";
pub const DEPENDENCY: &str = "(Ljavax/swing/Spring;I)Ljavax/swing/Spring;";
pub const DELEGATE: &str = "(Ljavax/swing/Spring;Ljava/awt/Component;I)Z";
pub const LAYOUT_TYPE: &str = "Ljavax/swing/SpringLayout;";
fn layout(f: &mut Definition) {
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
    .zip(crate::spring::Edge::ALL)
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
