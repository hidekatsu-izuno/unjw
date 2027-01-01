//! Shared Metal theme, with guest virtual calls for application-defined palettes.
use super::*;
use unjw_swing::{
    api::{
        defaults::PUT,
        laf::{BASIC, DEFAULTS, LAF, METAL, UI_CLASSES},
        metal_theme as t,
        resources::{COLOR, FONT},
    },
    plaf::metal::MetalTheme,
};
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
const STR: &str = "java/lang/String";
const SYSTEM: &[(&str, &str)] = &[
    ("desktop", "getDesktopColor"),
    ("activeCaption", "getWindowTitleBackground"),
    ("activeCaptionText", "getWindowTitleForeground"),
    ("activeCaptionBorder", "getPrimaryControlShadow"),
    ("inactiveCaption", "getWindowTitleInactiveBackground"),
    ("inactiveCaptionText", "getWindowTitleInactiveForeground"),
    ("inactiveCaptionBorder", "getControlShadow"),
    ("window", "getWindowBackground"),
    ("windowBorder", "getControl"),
    ("windowText", "getUserTextColor"),
    ("menu", "getMenuBackground"),
    ("menuText", "getMenuForeground"),
    ("text", "getWindowBackground"),
    ("textText", "getUserTextColor"),
    ("textHighlight", "getTextHighlightColor"),
    ("textHighlightText", "getHighlightedTextColor"),
    ("textInactiveText", "getInactiveSystemTextColor"),
    ("control", "getControl"),
    ("controlText", "getControlTextColor"),
    ("controlHighlight", "getControlHighlight"),
    ("controlLtHighlight", "getControlHighlight"),
    ("controlShadow", "getControlShadow"),
    ("controlDkShadow", "getControlDarkShadow"),
    ("scrollbar", "getControl"),
    ("info", "getPrimaryControl"),
    ("infoText", "getPrimaryControlInfo"),
];
const WIDGETS: &[(&str, &str)] = &[
    ("DesktopIcon.font", "getControlTextFont"),
    ("DesktopIcon.foreground", "getControlTextColor"),
    ("DesktopIcon.background", "getControl"),
    ("InternalFrame.titleFont", "getWindowTitleFont"),
    ("TabbedPane.font", "getControlTextFont"),
    ("TabbedPane.tabAreaBackground", "getControl"),
    ("TabbedPane.background", "getControlShadow"),
    ("TabbedPane.foreground", "getControlTextColor"),
    ("TabbedPane.light", "getControl"),
    ("TabbedPane.focus", "getPrimaryControlDarkShadow"),
    ("TabbedPane.selected", "getControl"),
    ("TabbedPane.selectHighlight", "getControlHighlight"),
    ("Slider.thumb", "getControl"),
    ("Slider.highlight", "getControlHighlight"),
    ("Slider.darkShadow", "getControlDarkShadow"),
    ("ProgressBar.background", "getControl"),
    ("ProgressBar.foreground", "getPrimaryControlShadow"),
    ("ProgressBar.selectionForeground", "getControl"),
    (
        "ProgressBar.selectionBackground",
        "getPrimaryControlDarkShadow",
    ),
    ("ProgressBar.font", "getControlTextFont"),
    ("ScrollBar.track", "getControl"),
    ("ScrollBar.trackHighlight", "getControlDarkShadow"),
    ("ScrollBar.thumb", "getPrimaryControlShadow"),
    ("ScrollBar.thumbShadow", "getPrimaryControlDarkShadow"),
    ("ScrollBar.thumbDarkShadow", "getControlDarkShadow"),
    ("ScrollBar.thumbHighlight", "getPrimaryControl"),
    ("Button.background", "getControl"),
    ("Button.foreground", "getControlTextColor"),
    ("Button.focus", "getFocusColor"),
    ("Button.select", "getControlShadow"),
    ("Label.background", "getControl"),
    ("Label.foreground", "getControlTextColor"),
    ("Label.disabledForeground", "getInactiveControlTextColor"),
    ("TextField.foreground", "getUserTextColor"),
    ("Menu.background", "getMenuBackground"),
    ("Menu.foreground", "getMenuForeground"),
    ("Menu.selectionBackground", "getMenuSelectedBackground"),
    ("Menu.selectionForeground", "getMenuSelectedForeground"),
    ("Button.font", "getControlTextFont"),
    ("Label.font", "getControlTextFont"),
    ("Menu.font", "getMenuTextFont"),
    ("PopupMenu.font", "getMenuTextFont"),
    ("MenuItem.font", "getMenuTextFont"),
    ("MenuItem.acceleratorFont", "getSubTextFont"),
    ("MenuItem.acceleratorForeground", "getAcceleratorForeground"),
    (
        "MenuItem.acceleratorSelectionForeground",
        "getAcceleratorSelectedForeground",
    ),
    ("MenuItem.selectionForeground", "getMenuSelectedForeground"),
    ("MenuItem.selectionBackground", "getMenuSelectedBackground"),
    ("MenuItem.disabledForeground", "getMenuDisabledForeground"),
    ("CheckBoxMenuItem.font", "getMenuTextFont"),
    ("RadioButtonMenuItem.font", "getMenuTextFont"),
    ("TextField.font", "getUserTextFont"),
    ("ToolTip.font", "getSystemTextFont"),
];
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! current {
        () => {
            stat!(METAL, "getCurrentTheme", t::CURRENT)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! global {
        ($key:expr,$ty:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: n.into(),
                    name: $key.into(),
                    descriptor: $ty.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {
            Call(
                l.construct(class, &method($t, "<init>", $d), $id, $id)?
                    .context("Metal theme resource")?,
            )
        };
    }
    macro_rules! property {
        ($s:expr) => {
            c.extend([
                lit!($s),
                stat!(
                    "java/lang/System",
                    "getProperty",
                    "(Ljava/lang/String;)Ljava/lang/String;"
                ),
            ])
        };
    }
    if n != METAL
        || t::INSTALL.contains(&k)
        || matches!(
            k,
            "getDefaults" | "createDefaultTheme" | "provideErrorFeedback"
        )
    {
        nonnull(0, l, &mut c);
    }
    match (n, k) {
        (METAL, "setCurrentTheme") => {
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                GlobalSet(global!("currentTheme", t::THEME_REF)),
            ]);
        }
        (METAL, "getCurrentTheme") => {
            locals.push(PAYLOAD);
            let slot = global!("currentTheme", t::THEME_REF);
            c.extend([GlobalGet(slot), RefIsNull, If(E), lit!("steel")]);
            property!("swing.metalTheme");
            c.extend([call!(STR, "equals", "(Ljava/lang/Object;)Z"), If(R)]);
            for ty in [t::STEEL, t::OCEAN] {
                if ty == t::OCEAN {
                    c.push(Else);
                }
                let id = l.allocate(class, ty)?;
                c.extend([
                    l.new_object(id),
                    LocalTee(0),
                    ctor!(ty, "()V", id),
                    LocalGet(0),
                ]);
            }
            c.extend([End, GlobalSet(slot), End, GlobalGet(slot)]);
        }
        (METAL, "createDefaultTheme") => c.extend([current!(), Drop]),
        (METAL, "provideErrorFeedback") => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(l.special_call(class, &method(LAF, k, d), false)?.0),
        ]),
        (METAL, "getDefaults") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(METAL, "createDefaultTheme", "()V"),
                LocalGet(0),
                Call(l.special_call(class, &method(BASIC, k, d), false)?.0),
                LocalSet(1),
            ]);
            c.extend([
                current!(),
                LocalGet(1),
                call!(t::THEME, "addCustomEntriesToTable", t::TABLE),
                LocalGet(1),
            ]);
        }
        (METAL, "initClassDefaults") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(BASIC, k, d), false)?.0),
            ]);
            let put = call!(DEFAULTS, "put", PUT);
            for (key, name, _) in UI_CLASSES {
                c.extend([
                    LocalGet(1),
                    lit!(key),
                    lit!(name.replace('/', ".")),
                    put.clone(),
                    Drop,
                ]);
            }
        }
        (METAL, "initComponentDefaults" | "initSystemColorDefaults") => {
            let put = call!(DEFAULTS, "put", PUT);
            locals.push(PAYLOAD);
            if k == "initComponentDefaults" {
                use unjw_swing::api::{
                    icon_factory as icons, metal_borders as borders,
                    resources::{DIMENSION, INSETS},
                };
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.special_call(class, &method(BASIC, k, d), false)?.0),
                ]);
                super::laf::title_defaults(l, class, &mut locals, &mut c)?;
                super::metal_buttons::defaults(l, class, &mut c)?;
                c.extend([
                    LocalGet(1),
                    lit!("DesktopIcon.border"),
                    stat!(borders::FACTORY, "getDesktopIconBorder", borders::GET),
                    put.clone(),
                    Drop,
                ]);
                for (prop, value) in [
                    ("DesktopIcon.width", 160),
                    ("Slider.trackWidth", 7),
                    ("Slider.majorTickLength", 6),
                    ("ScrollBar.width", 17),
                    ("ProgressBar.cellLength", 1),
                    ("ProgressBar.cellSpacing", 0),
                    ("ProgressBar.repaintInterval", 50),
                    ("ProgressBar.cycleTime", 3000),
                ] {
                    c.extend([
                        LocalGet(1),
                        lit!(prop),
                        I32Const(value),
                        stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                        put.clone(),
                        Drop,
                    ]);
                }
                for (prop, getter) in [
                    ("Slider.horizontalThumbIcon", "getHorizontalSliderThumbIcon"),
                    ("Slider.verticalThumbIcon", "getVerticalSliderThumbIcon"),
                ] {
                    c.extend([
                        LocalGet(1),
                        lit!(prop),
                        stat!(icons::METAL, getter, icons::GET),
                        put.clone(),
                        Drop,
                    ]);
                }
                c.extend([
                    LocalGet(1),
                    lit!("ScrollBar.allowsAbsolutePositioning"),
                    I32Const(1),
                    stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    put.clone(),
                    Drop,
                ]);
                let insets = l.allocate(class, INSETS)?;
                c.extend([
                    LocalGet(1),
                    lit!("Slider.focusInsets"),
                    l.new_object(insets),
                    LocalTee(3),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    ctor!(INSETS, "(IIII)V", insets),
                    LocalGet(3),
                    put.clone(),
                    Drop,
                    LocalGet(1),
                    lit!("Spinner.arrowButtonInsets"),
                    LocalGet(3),
                    put.clone(),
                    Drop,
                ]);
                let dim = l.allocate(class, DIMENSION)?;
                use unjw_swing::api::resources::LINE_UI;
                let border = l.allocate(class, LINE_UI)?;
                c.extend([
                    LocalGet(1),
                    lit!("ProgressBar.border"),
                    l.new_object(border),
                    LocalTee(3),
                    current!(),
                    call!(t::THEME, "getControlDarkShadow", t::COLOR),
                    I32Const(1),
                    ctor!(LINE_UI, "(Ljava/awt/Color;I)V", border),
                    LocalGet(3),
                    put.clone(),
                    Drop,
                ]);
                for (prop, w, h) in [
                    ("ProgressBar.horizontalSize", 146, 12),
                    ("ProgressBar.verticalSize", 12, 146),
                    ("ScrollBar.minimumThumbSize", 8, 8),
                    ("ScrollBar.maximumThumbSize", 4096, 4096),
                ] {
                    c.extend([
                        LocalGet(1),
                        lit!(prop),
                        l.new_object(dim),
                        LocalTee(3),
                        I32Const(w),
                        I32Const(h),
                        ctor!(DIMENSION, "(II)V", dim),
                        LocalGet(3),
                        put.clone(),
                        Drop,
                    ]);
                }
            }
            c.extend([current!(), LocalSet(2)]);
            for &(prop, getter) in if k == "initSystemColorDefaults" {
                SYSTEM
            } else {
                WIDGETS
            } {
                c.extend([
                    LocalGet(1),
                    lit!(prop),
                    LocalGet(2),
                    call!(
                        t::THEME,
                        getter,
                        if getter.ends_with("Font") {
                            t::FONT
                        } else {
                            t::COLOR
                        }
                    ),
                    put.clone(),
                    Drop,
                ]);
            }
        }
        (METAL, _) => c.extend([current!(), call!(t::THEME, k, d)]),
        (_, "<init>") => {}
        (_, "getName") => c.push(lit!((if n == t::OCEAN { "Ocean" } else { "Steel" }))),
        (t::OCEAN, "addCustomEntriesToTable") => {
            let put = call!(DEFAULTS, "put", PUT);
            for (name, method_name) in [
                ("Label.disabledForeground", "getInactiveControlTextColor"),
                ("Menu.disabledForeground", "getMenuDisabledForeground"),
                (
                    "Button.toolBarBorderBackground",
                    "getInactiveControlTextColor",
                ),
            ] {
                c.extend([
                    LocalGet(1),
                    lit!(name),
                    LocalGet(0),
                    call!(t::THEME, method_name, t::COLOR),
                    put.clone(),
                    Drop,
                ]);
            }
        }
        (_, "addCustomEntriesToTable") => {}
        (t::THEME, _) if !t::BASE.contains(&k) => {
            let &(_, alias) = t::COLORS
                .iter()
                .find(|&&(name, _)| name == k)
                .context("Metal color alias")?;
            c.extend([LocalGet(0), call!(t::THEME, alias, t::COLOR)]);
        }
        (_, _) if d == t::FONT => {
            locals.push(PAYLOAD);
            let idx = slot(l, class, m, n, k, t::FONT_REF)?;
            let id = l.allocate(class, FONT)?;
            field(class, idx, 0, &mut c);
            c.extend([
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(1),
                lit!("Dialog"),
            ]);
            if matches!(k, "getMenuTextFont" | "getControlTextFont") {
                c.push(lit!("false"));
                property!("swing.boldMetal");
                c.extend([
                    call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                    I32Eqz,
                ]);
            } else {
                c.push(I32Const(i32::from(k == "getWindowTitleFont")));
            }
            c.extend([
                I32Const(if k == "getSubTextFont" { 10 } else { 12 }),
                ctor!(FONT, "(Ljava/lang/String;II)V", id),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, idx),
                End,
            ]);
            field(class, idx, 0, &mut c);
        }
        _ => {
            let palette = if n == t::OCEAN {
                MetalTheme::ocean()
            } else {
                MetalTheme::steel()
            };
            let rgb = match k {
                "getWhite" | "getDesktopColor" => palette.white,
                "getControlTextColor" | "getBlack" => palette.black,
                "getInactiveControlTextColor" | "getMenuDisabledForeground" => {
                    palette.control_disabled()
                }
                _ => {
                    let i = t::PALETTE
                        .iter()
                        .position(|&v| v == k)
                        .context("Metal palette index")?;
                    if i < 3 {
                        palette.primary[i]
                    } else {
                        palette.secondary[i - 3]
                    }
                }
            };
            use unjw_swing::api::internal_support::{PRINT, WITH_COLOR};
            let print = n == t::OCEAN && matches!(k, "getBlack" | "getControlTextColor");
            let id = l.allocate(class, if print { PRINT } else { COLOR })?;
            let idx = global!(k, t::COLOR_REF);
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(idx),
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(1),
                I32Const((rgb & 0xffffff) as i32),
            ]);
            if print {
                let awt = l.classes.load("java/awt/Color")?;
                let black = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: "java/awt/Color".into(),
                            name: "BLACK".into(),
                            descriptor: "Ljava/awt/Color;".into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([
                    Call(l.initialize(awt)),
                    GlobalGet(black),
                    ctor!(PRINT, WITH_COLOR, id),
                ]);
            } else {
                c.push(ctor!(COLOR, "(I)V", id));
            }
            c.extend([LocalGet(1), GlobalSet(idx), End, GlobalGet(idx)]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
