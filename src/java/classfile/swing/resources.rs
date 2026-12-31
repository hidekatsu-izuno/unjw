use super::*;
pub(crate) const RESOURCE: &str = "javax/swing/plaf/UIResource";
pub(crate) const COLOR: &str = "javax/swing/plaf/ColorUIResource";
pub(crate) const FONT: &str = "javax/swing/plaf/FontUIResource";
pub(crate) const DIMENSION: &str = "javax/swing/plaf/DimensionUIResource";
pub(crate) const INSETS: &str = "javax/swing/plaf/InsetsUIResource";
pub(crate) const ICON: &str = "javax/swing/Icon";
pub(crate) const BORDER: &str = "javax/swing/border/Border";
pub(crate) const ICON_UI: &str = "javax/swing/plaf/IconUIResource";
pub(crate) const BORDER_UI: &str = "javax/swing/plaf/BorderUIResource";
pub(crate) const EMPTY_UI: &str = "javax/swing/plaf/BorderUIResource$EmptyBorderUIResource";
pub(crate) const SCROLL_BORDER: &str = "javax/swing/plaf/metal/MetalBorders$ScrollPaneBorder";
pub(crate) const ABSTRACT_BORDER: &str = "javax/swing/border/AbstractBorder";
pub(crate) const EMPTY_BORDER: &str = "javax/swing/border/EmptyBorder";
pub(crate) const FACTORY: &str = "javax/swing/BorderFactory";
pub(crate) const GET_INSETS: &str = "(Ljava/awt/Component;)Ljava/awt/Insets;";
pub(crate) const FILL_INSETS: &str = "(Ljava/awt/Component;Ljava/awt/Insets;)Ljava/awt/Insets;";
pub(crate) const SIDES: [&str; 4] = ["top", "left", "bottom", "right"];
pub(crate) fn parent(name: &str) -> Option<&'static str> {
    Some(match name {
        COLOR => "java/awt/Color",
        FONT => "java/awt/Font",
        DIMENSION => "java/awt/Dimension",
        INSETS => "java/awt/Insets",
        TITLE_UI => TITLED,
        BEVEL_UI => BEVEL,
        ETCH_UI => ETCH,
        MATTE_UI => MATTE,
        LINE_UI => LINE,
        COMPOUND_UI => COMPOUND_BORDER,
        EMPTY_UI => EMPTY_BORDER,
        _ => return None,
    })
}
pub(crate) fn binding(name: &str) -> bool {
    parent(name).is_some()
        || matches!(
            name,
            ICON_UI
                | BORDER_UI
                | SCROLL_BORDER
                | ABSTRACT_BORDER
                | EMPTY_BORDER
                | FACTORY
                | LINE
                | COMPOUND_BORDER
                | MATTE
                | BEVEL
                | SOFT
                | ETCH
                | LOWERED
                | TITLED
                | STROKE_BORDER
        )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let native = PUBLIC | NATIVE;
    if let Some(base) = parent(name) {
        f.super_class = Some(base.into());
        f.interfaces.push(RESOURCE.into());
        let constructors: &[&str] = match name {
            COLOR => &["(III)V", "(I)V", "(FFF)V", "(Ljava/awt/Color;)V"],
            FONT => &["(Ljava/lang/String;II)V", "(Ljava/awt/Font;)V"],
            DIMENSION => &["(II)V"],
            TITLE_UI => &TITLE_ARGS,
            BEVEL_UI => &BEVEL_CTORS,
            ETCH_UI => &ETCH_CTORS,
            MATTE_UI => &MATTE_ARGS[..3],
            LINE_UI => &LINE_ARGS[..2],
            COMPOUND_UI => &[BORDER_PAIR],
            EMPTY_UI => &["(IIII)V", "(Ljava/awt/Insets;)V"],
            _ => &["(IIII)V"],
        };
        for desc in constructors {
            f.declare_method(native, "<init>", desc);
        }
        return true;
    }
    match name {
        RESOURCE => f.access |= ABSTRACT | INTERFACE,
        ICON | BORDER | ICON_UI | BORDER_UI | ABSTRACT_BORDER => {
            if name == BORDER_UI {
                for (key, field, _, _) in SHARED_UI {
                    f.declare_field(STATIC, field, EDGE);
                    f.declare_method(native | STATIC, key, "()Ljavax/swing/border/Border;");
                }
            }
            let icon = matches!(name, ICON | ICON_UI);
            let api = if icon { ICON } else { BORDER };
            let access = if name == api {
                f.access |= ABSTRACT | INTERFACE;
                PUBLIC | ABSTRACT
            } else {
                f.interfaces
                    .extend([api.into(), "java/io/Serializable".into()]);
                if name == ABSTRACT_BORDER {
                    f.access |= ABSTRACT;
                    f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
                    f.declare_method(native, "getBorderInsets", FILL_INSETS);
                    f.declare_method(native, "getBaselineResizeBehavior", RESIZE);
                    f.declare_method(native, "getBaseline", "(Ljava/awt/Component;II)I");
                    f.declare_method(
                        native,
                        "getInteriorRectangle",
                        "(Ljava/awt/Component;IIII)Ljava/awt/Rectangle;",
                    );
                    f.declare_method(
                        native | STATIC,
                        "getInteriorRectangle",
                        "(Ljava/awt/Component;Ljavax/swing/border/Border;IIII)Ljava/awt/Rectangle;",
                    );
                } else {
                    f.interfaces.push(RESOURCE.into());
                    f.declare_field(PRIVATE, "delegate", &format!("L{api};"));
                    f.declare_method(native, "<init>", &format!("(L{api};)V"));
                }
                native
            };
            if icon {
                f.declare_method(
                    access,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                );
                for key in ["getIconWidth", "getIconHeight"] {
                    f.declare_method(access, key, "()I");
                }
            } else {
                f.declare_method(
                    access,
                    "paintBorder",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V",
                );
                f.declare_method(access, "isBorderOpaque", "()Z");
                f.declare_method(access, "getBorderInsets", GET_INSETS);
            }
        }
        SCROLL_BORDER => {
            f.super_class = Some(ABSTRACT_BORDER.into());
            f.interfaces.push(RESOURCE.into());
            f.declare_method(native, "<init>", "()V");
            f.declare_method(native, "paintBorder", PAINT_EDGE);
            f.declare_method(native, "getBorderInsets", FILL_INSETS);
        }
        EMPTY_BORDER => {
            f.super_class = Some(ABSTRACT_BORDER.into());
            for side in SIDES {
                f.declare_field(PROTECTED, side, "I");
            }
            for desc in ["(IIII)V", "(Ljava/awt/Insets;)V"] {
                f.declare_method(native, "<init>", desc);
            }
            f.declare_method(
                native,
                "paintBorder",
                "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V",
            );
            f.declare_method(native, "isBorderOpaque", "()Z");
            f.declare_method(native, "getBorderInsets", FILL_INSETS);
            f.declare_method(native, "getBorderInsets", "()Ljava/awt/Insets;");
        }
        LOWERED => {
            f.access &= !PUBLIC;
            f.interfaces.push(BORDER.into());
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(native, "paintBorder", PAINT_EDGE);
            f.declare_method(native, "getBorderInsets", GET_INSETS);
            f.declare_method(native, "isBorderOpaque", "()Z");
        }
        TITLED => title(f, name),
        STROKE_BORDER => stroke(f, name),
        BEVEL | SOFT | ETCH => relief(f, name),
        MATTE | LINE | COMPOUND_BORDER => edge(f, name),
        FACTORY => {
            f.declare_field(STATIC, "emptyBorder", EDGE);
            title(f, name);
            stroke(f, name);
            relief(f, name);
            edge(f, name);
            for desc in [
                "()Ljavax/swing/border/Border;",
                "(IIII)Ljavax/swing/border/Border;",
            ] {
                f.declare_method(native | STATIC, "createEmptyBorder", desc);
            }
        }
        _ => return false,
    }
    true
}
pub(crate) const MATTE: &str = "javax/swing/border/MatteBorder";
pub(crate) const MATTE_UI: &str = "javax/swing/plaf/BorderUIResource$MatteBorderUIResource";
pub(crate) const TILE_ICON: &str = "Ljavax/swing/Icon;";
pub(crate) const MATTE_ARGS: [&str; 5] = [
    "(IIIILjava/awt/Color;)V",
    "(IIIILjavax/swing/Icon;)V",
    "(Ljavax/swing/Icon;)V",
    "(Ljava/awt/Insets;Ljava/awt/Color;)V",
    "(Ljava/awt/Insets;Ljavax/swing/Icon;)V",
];
pub(crate) const LINE: &str = "javax/swing/border/LineBorder";
pub(crate) const COMPOUND_BORDER: &str = "javax/swing/border/CompoundBorder";
pub(crate) const LINE_UI: &str = "javax/swing/plaf/BorderUIResource$LineBorderUIResource";
pub(crate) const COMPOUND_UI: &str = "javax/swing/plaf/BorderUIResource$CompoundBorderUIResource";
pub(crate) const LINE_ARGS: [&str; 3] = [
    "(Ljava/awt/Color;)V",
    "(Ljava/awt/Color;I)V",
    "(Ljava/awt/Color;IZ)V",
];
pub(crate) const BORDER_PAIR: &str = "(Ljavax/swing/border/Border;Ljavax/swing/border/Border;)V";
pub(crate) const EDGE: &str = "Ljavax/swing/border/Border;";
pub(crate) const PAINT_EDGE: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V";
fn edge(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == MATTE {
        f.super_class = Some(EMPTY_BORDER.into());
        f.declare_field(PROTECTED, "color", "Ljava/awt/Color;");
        f.declare_field(PROTECTED, "tileIcon", TILE_ICON);
        for desc in MATTE_ARGS {
            f.declare_method(a, "<init>", desc);
        }
        for (key, desc) in [
            ("getTileIcon", "()Ljavax/swing/Icon;"),
            ("getMatteColor", "()Ljava/awt/Color;"),
            ("getBorderInsets", "()Ljava/awt/Insets;"),
            ("getBorderInsets", FILL_INSETS),
            ("isBorderOpaque", "()Z"),
            ("paintBorder", PAINT_EDGE),
        ] {
            f.declare_method(a, key, desc);
        }
        return;
    }
    if name == FACTORY {
        for desc in &MATTE_ARGS[..2] {
            f.declare_method(
                a | STATIC,
                "createMatteBorder",
                &format!("{}L{MATTE};", desc.trim_end_matches('V')),
            );
        }
        for desc in LINE_ARGS {
            f.declare_method(
                a | STATIC,
                "createLineBorder",
                &format!("{}{EDGE}", desc.trim_end_matches('V')),
            );
        }
        for desc in ["()V", BORDER_PAIR] {
            f.declare_method(
                a | STATIC,
                "createCompoundBorder",
                &format!("{}L{COMPOUND_BORDER};", desc.trim_end_matches('V')),
            );
        }
        return;
    }
    f.super_class = Some(ABSTRACT_BORDER.into());
    f.declare_method(a, "paintBorder", PAINT_EDGE);
    f.declare_method(a, "getBorderInsets", FILL_INSETS);
    f.declare_method(a, "isBorderOpaque", "()Z");
    if name == LINE {
        for desc in LINE_ARGS {
            f.declare_method(a, "<init>", desc);
        }
        for (prop, ty, getter) in [
            ("lineColor", "Ljava/awt/Color;", "getLineColor"),
            ("thickness", "I", "getThickness"),
            ("roundedCorners", "Z", "getRoundedCorners"),
        ] {
            f.declare_field(PROTECTED, prop, ty);
            f.declare_method(a, getter, &format!("(){ty}"));
        }
        for label in ["Black", "Gray"] {
            f.declare_field(PRIVATE | STATIC, label, EDGE);
            f.declare_method(
                a | STATIC,
                &format!("create{label}LineBorder"),
                &format!("(){EDGE}"),
            );
        }
    } else {
        f.declare_method(a, "<init>", "()V");
        f.declare_method(a, "<init>", BORDER_PAIR);
        for (field, get) in [
            ("outsideBorder", "getOutsideBorder"),
            ("insideBorder", "getInsideBorder"),
        ] {
            f.declare_field(PROTECTED, field, EDGE);
            f.declare_method(a, get, &format!("(){EDGE}"));
        }
    }
}
pub(crate) const BEVEL: &str = "javax/swing/border/BevelBorder";
pub(crate) const SOFT: &str = "javax/swing/border/SoftBevelBorder";
pub(crate) const ETCH: &str = "javax/swing/border/EtchedBorder";
pub(crate) const BEVEL_UI: &str = "javax/swing/plaf/BorderUIResource$BevelBorderUIResource";
pub(crate) const ETCH_UI: &str = "javax/swing/plaf/BorderUIResource$EtchedBorderUIResource";
pub(crate) const BEVEL_CTORS: [&str; 3] = [
    "(I)V",
    "(ILjava/awt/Color;Ljava/awt/Color;)V",
    "(ILjava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;)V",
];
pub(crate) const ETCH_CTORS: [&str; 4] = [
    "()V",
    "(I)V",
    "(Ljava/awt/Color;Ljava/awt/Color;)V",
    "(ILjava/awt/Color;Ljava/awt/Color;)V",
];
pub(crate) const COLOR_GET: &str = "()Ljava/awt/Color;";
pub(crate) const COLOR_FOR: &str = "(Ljava/awt/Component;)Ljava/awt/Color;";
pub(crate) const BEVEL_COLORS: [(&str, &str); 4] = [
    ("highlightOuter", "getHighlightOuterColor"),
    ("highlightInner", "getHighlightInnerColor"),
    ("shadowOuter", "getShadowOuterColor"),
    ("shadowInner", "getShadowInnerColor"),
];
pub(crate) const ETCH_COLORS: [(&str, &str); 2] = [
    ("highlight", "getHighlightColor"),
    ("shadow", "getShadowColor"),
];
fn relief(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == FACTORY {
        for (ty, ctors) in [
            ("Bevel", &BEVEL_CTORS[..]),
            ("SoftBevel", &BEVEL_CTORS[..]),
            ("Etched", &ETCH_CTORS[..]),
        ] {
            for desc in ctors {
                f.declare_method(
                    a | STATIC,
                    &format!("create{ty}Border"),
                    &format!("{}{EDGE}", desc.trim_end_matches('V')),
                );
            }
            for prefix in ["Raised", "Lowered"] {
                let label = format!("{prefix}{ty}Border");
                f.declare_field(STATIC | PRIVATE, &label, EDGE);
                if ty != "Etched" {
                    f.declare_method(a | STATIC, &format!("create{label}"), &format!("(){EDGE}"));
                }
            }
        }
        return;
    }
    let etched = name == ETCH;
    f.super_class = Some(if name == SOFT { BEVEL } else { ABSTRACT_BORDER }.into());
    let ctors = if etched {
        &ETCH_CTORS[..]
    } else {
        &BEVEL_CTORS[..]
    };
    for desc in ctors {
        f.declare_method(a, "<init>", desc);
    }
    f.declare_method(a, "getBorderInsets", FILL_INSETS);
    f.declare_method(a, "paintBorder", PAINT_EDGE);
    f.declare_method(a, "isBorderOpaque", "()Z");
    if name == SOFT {
        return;
    }
    let colors = if etched {
        &ETCH_COLORS[..]
    } else {
        &BEVEL_COLORS[..]
    };
    for &(field, getter) in colors {
        f.declare_field(PROTECTED, field, "Ljava/awt/Color;");
        f.declare_method(a, getter, COLOR_GET);
        f.declare_method(a, getter, COLOR_FOR);
    }
    if etched {
        f.declare_field(PROTECTED, "etchType", "I");
        f.declare_method(a, "getEtchType", "()I");
    } else {
        f.declare_field(PROTECTED, "bevelType", "I");
        f.declare_method(a, "getBevelType", "()I");
        f.declare_method(PROTECTED | NATIVE, "paintRaisedBevel", PAINT_EDGE);
        f.declare_method(PROTECTED | NATIVE, "paintLoweredBevel", PAINT_EDGE);
    }
}
pub(crate) const STROKE_BORDER: &str = "javax/swing/border/StrokeBorder";
pub(crate) const STROKE: &str = "java/awt/BasicStroke";
pub(crate) const STROKE_TYPE: &str = "Ljava/awt/BasicStroke;";
pub(crate) const PAINT_TYPE: &str = "Ljava/awt/Paint;";
pub(crate) const STROKE_ARGS: [&str; 2] = [
    "(Ljava/awt/BasicStroke;)V",
    "(Ljava/awt/BasicStroke;Ljava/awt/Paint;)V",
];
pub(crate) const DASH_ARGS: [&str; 3] = [
    "(Ljava/awt/Paint;)Ljavax/swing/border/Border;",
    "(Ljava/awt/Paint;FF)Ljavax/swing/border/Border;",
    "(Ljava/awt/Paint;FFFZ)Ljavax/swing/border/Border;",
];
fn stroke(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == FACTORY {
        for desc in STROKE_ARGS {
            f.declare_method(
                a | STATIC,
                "createStrokeBorder",
                &format!("{}{EDGE}", desc.trim_end_matches('V')),
            );
        }
        for desc in DASH_ARGS {
            f.declare_method(a | STATIC, "createDashedBorder", desc);
        }
        f.declare_field(PRIVATE | STATIC, "sharedDashedBorder", EDGE);
    } else {
        f.super_class = Some(ABSTRACT_BORDER.into());
        for desc in STROKE_ARGS {
            f.declare_method(a, "<init>", desc);
        }
        f.declare_field(PRIVATE, "stroke", STROKE_TYPE);
        f.declare_field(PRIVATE, "paint", PAINT_TYPE);
        f.declare_method(a, "getStroke", "()Ljava/awt/BasicStroke;");
        f.declare_method(a, "getPaint", "()Ljava/awt/Paint;");
        f.declare_method(a, "paintBorder", PAINT_EDGE);
        f.declare_method(a, "getBorderInsets", FILL_INSETS);
    }
}
pub(crate) const LOWERED: &str = "javax/swing/plaf/nimbus/LoweredBorder";
pub(crate) const TITLED: &str = "javax/swing/border/TitledBorder";
pub(crate) const TITLE_UI: &str = "javax/swing/plaf/BorderUIResource$TitledBorderUIResource";
pub(crate) const TITLE_ARGS: [&str; 6] = [
    "(Ljava/lang/String;)V",
    "(Ljavax/swing/border/Border;)V",
    "(Ljavax/swing/border/Border;Ljava/lang/String;)V",
    "(Ljavax/swing/border/Border;Ljava/lang/String;II)V",
    "(Ljavax/swing/border/Border;Ljava/lang/String;IILjava/awt/Font;)V",
    "(Ljavax/swing/border/Border;Ljava/lang/String;IILjava/awt/Font;Ljava/awt/Color;)V",
];
pub(crate) const TITLE_PROPS: [(&str, &str, &str); 6] = [
    ("title", "Title", "Ljava/lang/String;"),
    ("border", "Border", EDGE),
    ("titlePosition", "TitlePosition", "I"),
    ("titleJustification", "TitleJustification", "I"),
    ("titleFont", "TitleFont", "Ljava/awt/Font;"),
    ("titleColor", "TitleColor", "Ljava/awt/Color;"),
];
pub(crate) const RESIZE: &str = "(Ljava/awt/Component;)Ljava/awt/Component$BaselineResizeBehavior;";
fn title(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == FACTORY {
        for desc in TITLE_ARGS {
            f.declare_method(
                a | STATIC,
                "createTitledBorder",
                &format!("{}L{TITLED};", desc.trim_end_matches('V')),
            );
        }
        return;
    }
    f.super_class = Some(ABSTRACT_BORDER.into());
    for desc in TITLE_ARGS {
        f.declare_method(a, "<init>", desc);
    }
    for (field, prop, ty) in TITLE_PROPS {
        f.declare_field(PROTECTED, field, ty);
        f.declare_method(a, &format!("get{prop}"), &format!("(){ty}"));
        f.declare_method(a, &format!("set{prop}"), &format!("({ty})V"));
    }
    for (key, value) in [
        ("EDGE_SPACING", 2),
        ("TEXT_SPACING", 2),
        ("TEXT_INSET_H", 5),
    ] {
        let index = f.pool.entries.len() as u16;
        f.pool.entries.push(Constant::Number(Number::Int(value)));
        f.declare_field(PROTECTED | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(index);
    }
    f.declare_method(a, "paintBorder", PAINT_EDGE);
    f.declare_method(a, "getBorderInsets", FILL_INSETS);
    f.declare_method(a, "isBorderOpaque", "()Z");
    f.declare_method(
        a,
        "getMinimumSize",
        "(Ljava/awt/Component;)Ljava/awt/Dimension;",
    );
    f.declare_method(a, "getBaseline", "(Ljava/awt/Component;II)I");
    f.declare_method(a, "getBaselineResizeBehavior", RESIZE);
    f.declare_method(
        PROTECTED | NATIVE,
        "getFont",
        "(Ljava/awt/Component;)Ljava/awt/Font;",
    );
}

pub(crate) const SHARED_UI: [(&str, &str, &str, &str); 4] = [
    ("getEtchedBorderUIResource", "etched", ETCH_UI, "()V"),
    (
        "getLoweredBevelBorderUIResource",
        "loweredBevel",
        BEVEL_UI,
        "(I)V",
    ),
    (
        "getRaisedBevelBorderUIResource",
        "raisedBevel",
        BEVEL_UI,
        "(I)V",
    ),
    (
        "getBlackLineBorderUIResource",
        "blackLine",
        LINE_UI,
        LINE_ARGS[0],
    ),
];
