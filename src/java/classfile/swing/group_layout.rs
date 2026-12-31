//! Public GroupLayout API. Covariant group builders also expose their bridge methods.
use super::*;
pub(crate) const LAYOUT: &str = "javax/swing/GroupLayout";
pub(crate) const GROUP: &str = "javax/swing/GroupLayout$Group";
pub(crate) const SEQ: &str = "javax/swing/GroupLayout$SequentialGroup";
pub(crate) const PAR: &str = "javax/swing/GroupLayout$ParallelGroup";
pub(crate) const BASE: &str = "javax/swing/GroupLayout$BaselineGroup";
pub(crate) const OBJECTS: &str = "[Ljava/lang/Object;";
pub(crate) const COMP: &str = "Ljava/awt/Component;";
pub(crate) const JC: &str = "Ljavax/swing/JComponent;";
pub(crate) const ALIGN: &str = "Ljavax/swing/GroupLayout$Alignment;";
pub(crate) const PLACEMENT: &str = "Ljavax/swing/LayoutStyle$ComponentPlacement;";
pub(crate) const GROUP_TYPE: &str = "Ljavax/swing/GroupLayout$Group;";
pub(crate) const FLAGS: [&str; 3] = [
    "HonorsVisibility",
    "AutoCreateGaps",
    "AutoCreateContainerGaps",
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, LAYOUT | GROUP | SEQ | PAR | BASE)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == BASE {
        f.super_class = Some(PAR.into());
        f.access |= FINAL;
        return;
    }
    if name == LAYOUT || name == GROUP {
        f.declare_field(0, "state", OBJECTS);
    }
    if name != LAYOUT {
        if name == GROUP {
            f.access |= ABSTRACT;
        } else {
            f.super_class = Some(GROUP.into());
        }
        if name == SEQ {
            f.access |= FINAL;
        }
        let mut builder = |key: &str, args: &str, bridge: bool| {
            f.declare_method(a, key, &format!("({args})L{name};"));
            if name != GROUP && bridge {
                f.declare_method(
                    a | BRIDGE | SYNTHETIC,
                    key,
                    &format!("({args}){GROUP_TYPE}"),
                );
            }
        };
        for (key, arg) in [
            ("addGroup", GROUP_TYPE),
            ("addComponent", COMP),
            ("addComponent", &format!("{COMP}III")),
            ("addGap", "I"),
            ("addGap", "III"),
        ] {
            builder(key, arg, true);
            if name == SEQ && key != "addGap" {
                builder(key, &format!("Z{arg}"), false);
            }
        }
        if name == SEQ {
            for suffix in ["", "II"] {
                builder("addContainerGap", suffix, false);
                builder("addPreferredGap", &format!("{PLACEMENT}{suffix}"), false);
                builder(
                    "addPreferredGap",
                    &format!("{JC}{JC}{PLACEMENT}{suffix}"),
                    false,
                );
            }
        }
        if name == PAR {
            builder("addGroup", &format!("{ALIGN}{GROUP_TYPE}"), false);
            for suffix in ["", "III"] {
                builder("addComponent", &format!("{COMP}{ALIGN}{suffix}"), false);
            }
        }
        return;
    }
    f.interfaces.push("java/awt/LayoutManager2".into());
    for (key, value) in [("DEFAULT_SIZE", -1), ("PREFERRED_SIZE", -2)] {
        let idx = f.pool.entries.len() as u16;
        f.pool.entries.push(Constant::Number(Number::Int(value)));
        f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(idx);
    }
    for flag in FLAGS {
        f.declare_method(a, &format!("get{flag}"), "()Z");
        f.declare_method(a, &format!("set{flag}"), "(Z)V");
    }
    for axis in ["Horizontal", "Vertical"] {
        f.declare_method(a, &format!("set{axis}Group"), &format!("({GROUP_TYPE})V"));
    }
    for args in ["", "I"] {
        f.declare_method(a | VARARGS, "linkSize", &format!("({args}[{COMP})V"));
    }
    for args in ["".to_owned(), ALIGN.to_owned(), format!("{ALIGN}Z")] {
        f.declare_method(a, "createParallelGroup", &format!("({args})L{PAR};"));
    }
    f.declare_method(a, "createBaselineGroup", &format!("(ZZ)L{PAR};"));
    f.declare_method(a, "createSequentialGroup", &format!("()L{SEQ};"));
    for (key, d) in [
        ("<init>", "(Ljava/awt/Container;)V"),
        (
            "setHonorsVisibility",
            "(Ljava/awt/Component;Ljava/lang/Boolean;)V",
        ),
        ("replace", "(Ljava/awt/Component;Ljava/awt/Component;)V"),
        ("setLayoutStyle", "(Ljavax/swing/LayoutStyle;)V"),
        ("getLayoutStyle", style::GET),
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        (
            "addLayoutComponent",
            "(Ljava/awt/Component;Ljava/lang/Object;)V",
        ),
        ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
        ("layoutContainer", "(Ljava/awt/Container;)V"),
        ("invalidateLayout", "(Ljava/awt/Container;)V"),
        ("getLayoutAlignmentX", "(Ljava/awt/Container;)F"),
        ("getLayoutAlignmentY", "(Ljava/awt/Container;)F"),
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
        f.declare_method(a, key, d);
    }
}
