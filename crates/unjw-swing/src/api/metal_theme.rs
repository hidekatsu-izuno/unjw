//! Theme properties are virtual. Derived colors must respect a subclass's palette.
use super::*;
pub const THEME: &str = "javax/swing/plaf/metal/MetalTheme";
pub const STEEL: &str = "javax/swing/plaf/metal/DefaultMetalTheme";
pub const OCEAN: &str = "javax/swing/plaf/metal/OceanTheme";
pub const THEME_REF: &str = "Ljavax/swing/plaf/metal/MetalTheme;";
pub const CURRENT: &str = "()Ljavax/swing/plaf/metal/MetalTheme;";
pub const COLOR_REF: &str = "Ljavax/swing/plaf/ColorUIResource;";
pub const FONT_REF: &str = "Ljavax/swing/plaf/FontUIResource;";
pub const COLOR: &str = "()Ljavax/swing/plaf/ColorUIResource;";
pub const FONT: &str = "()Ljavax/swing/plaf/FontUIResource;";
pub const TABLE: &str = "(Ljavax/swing/UIDefaults;)V";
pub const FONTS: &[&str] = &[
    "getControlTextFont",
    "getSystemTextFont",
    "getUserTextFont",
    "getMenuTextFont",
    "getWindowTitleFont",
    "getSubTextFont",
];
pub const PALETTE: &[&str] = &[
    "getPrimary1",
    "getPrimary2",
    "getPrimary3",
    "getSecondary1",
    "getSecondary2",
    "getSecondary3",
];
pub const BASE: &[&str] = &["getWhite", "getBlack"];
pub const SPECIAL: &[&str] = &[
    "getDesktopColor",
    "getInactiveControlTextColor",
    "getControlTextColor",
    "getMenuDisabledForeground",
];
pub const COLORS: &[(&str, &str)] = &[
    ("getFocusColor", "getPrimary2"),
    ("getDesktopColor", "getPrimary2"),
    ("getControl", "getSecondary3"),
    ("getControlShadow", "getSecondary2"),
    ("getControlDarkShadow", "getSecondary1"),
    ("getControlInfo", "getBlack"),
    ("getControlHighlight", "getWhite"),
    ("getControlDisabled", "getSecondary2"),
    ("getPrimaryControl", "getPrimary3"),
    ("getPrimaryControlShadow", "getPrimary2"),
    ("getPrimaryControlDarkShadow", "getPrimary1"),
    ("getPrimaryControlInfo", "getBlack"),
    ("getPrimaryControlHighlight", "getWhite"),
    ("getSystemTextColor", "getBlack"),
    ("getControlTextColor", "getControlInfo"),
    ("getInactiveControlTextColor", "getControlDisabled"),
    ("getInactiveSystemTextColor", "getSecondary2"),
    ("getUserTextColor", "getBlack"),
    ("getTextHighlightColor", "getPrimary3"),
    ("getHighlightedTextColor", "getControlTextColor"),
    ("getWindowBackground", "getWhite"),
    ("getWindowTitleBackground", "getPrimary3"),
    ("getWindowTitleForeground", "getBlack"),
    ("getWindowTitleInactiveBackground", "getSecondary3"),
    ("getWindowTitleInactiveForeground", "getBlack"),
    ("getMenuBackground", "getSecondary3"),
    ("getMenuForeground", "getBlack"),
    ("getMenuSelectedBackground", "getPrimary2"),
    ("getMenuSelectedForeground", "getBlack"),
    ("getMenuDisabledForeground", "getSecondary2"),
    ("getSeparatorBackground", "getWhite"),
    ("getSeparatorForeground", "getPrimary1"),
    ("getAcceleratorForeground", "getPrimary1"),
    ("getAcceleratorSelectedForeground", "getBlack"),
];
pub const INSTALL: &[&str] = &[
    "initClassDefaults",
    "initComponentDefaults",
    "initSystemColorDefaults",
];
pub fn binding(n: &str) -> bool {
    matches!(n, THEME | STEEL | OCEAN)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == laf::METAL
            && (matches!(
                k,
                "getCurrentTheme"
                    | "setCurrentTheme"
                    | "createDefaultTheme"
                    | "getDefaults"
                    | "provideErrorFeedback"
            ) || INSTALL.contains(&k)
                || FONTS.contains(&k)
                || BASE.contains(&k)
                || COLORS.iter().any(|&(key, _)| k == key))
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == laf::METAL {
        f.declare_field(PRIVATE | STATIC, "currentTheme", THEME_REF);
        f.declare_method(a | STATIC, "getCurrentTheme", CURRENT);
        f.declare_method(
            a | STATIC,
            "setCurrentTheme",
            "(Ljavax/swing/plaf/metal/MetalTheme;)V",
        );
        f.declare_method(PROTECTED | NATIVE, "createDefaultTheme", "()V");
        f.declare_method(a, "getDefaults", laf::GET_DEFAULTS);
        f.declare_method(a, "provideErrorFeedback", "(Ljava/awt/Component;)V");
        for k in INSTALL {
            f.declare_method(PROTECTED | NATIVE, k, TABLE);
        }
        for k in FONTS {
            f.declare_method(a | STATIC, k, FONT);
        }
        for k in BASE {
            f.declare_method(a | STATIC, k, COLOR);
        }
        for &(k, _) in COLORS {
            f.declare_method(a | STATIC, k, COLOR);
        }
        return;
    }
    let abstract_theme = n == THEME;
    if abstract_theme {
        f.access |= ABSTRACT;
    } else {
        f.super_class = Some(if n == STEEL { THEME } else { STEEL }.into());
    }
    f.declare_method(
        if abstract_theme {
            PROTECTED | NATIVE
        } else {
            a
        },
        "<init>",
        "()V",
    );
    f.declare_method(
        if abstract_theme { PUBLIC | ABSTRACT } else { a },
        "getName",
        laf::GET_TEXT,
    );
    for k in PALETTE {
        f.declare_method(
            PROTECTED | if abstract_theme { ABSTRACT } else { NATIVE },
            k,
            COLOR,
        );
        if !abstract_theme {
            f.declare_field(PRIVATE | STATIC, k, COLOR_REF);
        }
    }
    if n != OCEAN {
        for k in FONTS {
            f.declare_method(if abstract_theme { PUBLIC | ABSTRACT } else { a }, k, FONT);
            if !abstract_theme {
                f.declare_field(PRIVATE, k, FONT_REF);
            }
        }
    }
    if abstract_theme {
        for k in BASE {
            f.declare_field(PRIVATE | STATIC, k, COLOR_REF);
            f.declare_method(PROTECTED | NATIVE, k, COLOR);
        }
        for &(k, _) in COLORS {
            f.declare_method(a, k, COLOR);
        }
    } else if n == OCEAN {
        f.declare_field(PRIVATE | STATIC, "getBlack", COLOR_REF);
        f.declare_method(PROTECTED | NATIVE, "getBlack", COLOR);
        for k in SPECIAL {
            f.declare_method(a, k, COLOR);
            f.declare_field(PRIVATE | STATIC, k, COLOR_REF);
        }
    }
    if n != STEEL {
        f.declare_method(a, "addCustomEntriesToTable", TABLE);
    }
}
