//! Metal-specific defaults and drawing on the Basic button lifecycle.
use super::*;
use unjw_swing::api::{
    button::BUTTON_API as MODEL,
    button_ui as ui,
    component::{ABSTRACT_BUTTON as B, COMPONENT as JC, GET_MODEL, ICON_TYPE, SEPARATOR},
    laf::{LAF, MANAGER, UI},
    menu_ui,
    metal_buttons::{BAR, CHECK, COLOR, COLORS, GET_COLOR, POPUP, PUSH, RADIO, SEP, TOGGLE},
};
pub(super) mod gradient;
mod paint;
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const STR: &str = "java/lang/String";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;

fn require<R: Read + Seek>(l: &mut Linker<R>, arg: u32, msg: &str, c: &mut Vec<W<'static>>) {
    c.extend([LocalGet(arg), RefIsNull, If(E)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::NullPointerException),
        Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1),
        c,
    );
    c.push(End);
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! delegate {
        ($t:expr,$last:expr) => {{
            c.extend((0..=$last).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method($t, k, &m.descriptor), false)?
                    .0,
            ));
        }};
    }
    macro_rules! lookup {
        ($key:expr,$get:expr,$desc:expr) => {{
            c.extend([
                LocalGet(0),
                Call(
                    l.virtual_call(
                        class,
                        &method(ui::BASIC, "getPropertyPrefix", ui::PREFIX),
                        false,
                    )?
                    .0,
                ),
                lit!($key),
                Call(
                    l.virtual_call(
                        class,
                        &method(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        false,
                    )?
                    .0,
                ),
                stat!(MANAGER, $get, $desc),
            ]);
        }};
    }
    macro_rules! color {
        ($name:expr,$key:expr) => {{
            c.extend([LocalGet(0), cast(class)]);
            lookup!($key, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;");
            c.push(store(class, slot(l, class, m, n, $name, COLOR)?));
        }};
    }
    match k {
        "createUI" if matches!(n, PUSH | TOGGLE | CHECK | RADIO) => {
            return super::button_ui::bind(l, class, m);
        }
        "createUI" => {
            if n == BAR {
                require(l, 0, "Must pass in a non-null component", &mut c);
            }
            let ty = l.allocate(class, n)?;
            let ctor = l
                .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                .context("metal delegate")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(ty), LocalTee(1), Call(ctor), LocalGet(1)]);
        }
        "installUI" | "uninstallUI" => {
            delegate!(menu_ui::BAR, 1);
            c.extend([
                LocalGet(1),
                stat!(
                    unjw_swing::api::toolbar::METAL,
                    if k == "installUI" {
                        "register"
                    } else {
                        "unregister"
                    },
                    ui::UI_ARG
                ),
            ]);
        }
        "getPropertyPrefix" => c.push(lit!("CheckBox.")),
        "getSelectColor" | "getFocusColor" | "getDisabledTextColor" => {
            let &(name, _, suffix) = COLORS.iter().find(|(_, get, _)| *get == k).unwrap();
            if n == PUSH {
                color!(name, suffix);
            }
            field(class, read_slot(l, class, m, n, name, COLOR)?, 0, &mut c);
        }
        "createButtonListener" => delegate!(ui::BASIC, 1),
        "installDefaults" if n == SEP => c.extend([
            LocalGet(1),
            lit!("Separator.background"),
            lit!("Separator.foreground"),
            stat!(
                LAF,
                "installColors",
                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;)V"
            ),
        ]),
        "installDefaults" | "uninstallDefaults" => {
            delegate!(
                match n {
                    CHECK => RADIO,
                    RADIO => ui::RADIO,
                    _ => ui::BASIC,
                },
                1
            );
            if n != PUSH {
                let init = slot(l, class, m, n, "defaults_initialized", "Z")?;
                let install = k == "installDefaults";
                if install {
                    field(
                        class,
                        read_slot(l, class, m, n, "defaults_initialized", "Z")?,
                        0,
                        &mut c,
                    );
                    c.extend([I32Eqz, If(E)]);
                    if n == CHECK {
                        let base = l.classes.load(ui::RADIO)?;
                        c.extend([LocalGet(0), cast(base)]);
                        lookup!("icon", "getIcon", "(Ljava/lang/Object;)Ljavax/swing/Icon;");
                        c.push(store(
                            base,
                            slot(l, class, m, ui::RADIO, "icon", ICON_TYPE)?,
                        ));
                    } else {
                        for &(name, _, suffix) in COLORS {
                            color!(name, suffix);
                        }
                    }
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(install as i32),
                    store(class, init),
                ]);
                if install {
                    c.push(End);
                    if n == RADIO {
                        c.extend([
                            LocalGet(1),
                            lit!("opaque"),
                            I32Const(1),
                            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                            stat!(
                                LAF,
                                "installProperty",
                                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                            ),
                        ]);
                    }
                }
            }
        }
        "paint" if n == RADIO => delegate!(ui::RADIO, 2),
        "paintIcon" => delegate!(ui::TOGGLE, 3),
        "update" => return gradient::bind(l, class, m, c),
        _ => return paint::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

/// Populate the Metal table during LookAndFeel.getDefaults. Its first
/// local holds UIDefaults and the two temporaries follow title_defaults.
pub(super) fn defaults<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use unjw_swing::{
        api::{laf::METAL, resources::COLOR as RESOURCE},
        plaf::metal::OCEAN_THEME as theme,
    };
    let color = l.allocate(class, RESOURCE)?;
    let ctor = l
        .construct(class, &method(RESOURCE, "<init>", "(I)V"), color, color)?
        .context("metal color")?;
    let put = l
        .virtual_call(
            class,
            &method(
                "java/util/Hashtable",
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            false,
        )?
        .0;
    macro_rules! put {
        ($key:expr,$local:expr) => {
            c.extend([
                LocalGet(1),
                Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1),
                LocalGet($local),
                Call(put),
                Drop,
            ])
        };
    }
    macro_rules! rgb {
        ($value:expr) => {
            c.extend([
                l.new_object(color),
                LocalTee(2),
                I32Const($value as i32),
                Call(ctor),
            ])
        };
    }
    c.extend([
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?)),
        If(E),
    ]);
    let buttons = ["Button", "ToggleButton", "RadioButton", "CheckBox"];
    for (attr, value) in [
        ("background", theme.secondary[2]),
        ("foreground", theme.black),
        ("disabledText", 0x999999),
        ("focus", theme.primary[1]),
        ("select", theme.secondary[1]),
    ] {
        rgb!(value);
        for name in buttons {
            if attr == "select" && name == "CheckBox" {
                continue;
            }
            put!(format!("{name}.{attr}"), 2);
        }
        if matches!(attr, "background" | "foreground") {
            put!(format!("MenuBar.{attr}"), 2);
            put!(format!("ToolBar.{attr}"), 2);
        }
    }
    for (name, value) in [
        ("Separator.background", theme.white),
        ("Separator.foreground", theme.primary[0]),
        ("MenuBar.borderColor", 0xcccccc),
        ("ToolBar.dockingBackground", theme.secondary[2]),
        ("ToolBar.floatingBackground", theme.secondary[2]),
        ("ToolBar.dockingForeground", theme.primary[0]),
        ("ToolBar.floatingForeground", theme.primary[2]),
    ] {
        rgb!(value);
        put!(name, 2);
    }
    c.extend([
        I32Const(1),
        Call(l.call(
            class,
            &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            false,
        )?),
        LocalSet(2),
    ]);
    put!("ToolBar.isRollover", 2);
    for name in ["Button", "RadioButton", "CheckBox"] {
        put!(format!("{name}.rollover"), 2);
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let boxed = l.call(
        class,
        &method("java/lang/Float", "valueOf", "(F)Ljava/lang/Float;"),
        false,
    )?;
    let list = l.call(
        class,
        &method(
            "java/util/Arrays",
            "asList",
            "([Ljava/lang/Object;)Ljava/util/List;",
        ),
        false,
    )?;
    for (menu, ratio, colors) in [
        (false, 0.3f32, [0xdde8f3, theme.white, theme.secondary[1]]),
        (true, 1f32, [theme.white, 0xdadada, 0xdadada]),
    ] {
        c.extend([I32Const(5), l.new_array(array), LocalSet(3)]);
        for (i, v) in [ratio, 0f32].into_iter().enumerate() {
            c.extend([
                LocalGet(3),
                cast(array),
                I32Const(i as i32),
                F32Const(v.into()),
                Call(boxed),
                ArraySet(array),
            ]);
        }
        for (i, v) in colors.into_iter().enumerate() {
            rgb!(v);
            c.extend([
                LocalGet(3),
                cast(array),
                I32Const(2 + i as i32),
                LocalGet(2),
                ArraySet(array),
            ]);
        }
        c.extend([LocalGet(3), Call(list), LocalSet(3)]);
        if menu {
            put!("MenuBar.gradient", 3);
        } else {
            for name in buttons
                .into_iter()
                .chain(["CheckBoxMenuItem", "RadioButtonMenuItem"])
            {
                put!(format!("{name}.gradient"), 3);
            }
        }
    }
    super::metal_borders::defaults(l, class, c)?;
    c.push(End);
    Ok(())
}
