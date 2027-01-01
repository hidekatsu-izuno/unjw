//! Frame controls and system menus. The popup and title buttons share actions.
use super::*;
use unjw_swing::api::{
    action::ACTION,
    basic_borders as graphics,
    component::{ICON_TYPE, POPUP_MENU, PUSH},
};
mod actions;
mod layout;
mod paint;
const BAR: &str = "javax/swing/JMenuBar";
const MENU: &str = "javax/swing/JMenu";
const ACT: &str = "javax/swing/Action";
const G: &str = "java/awt/Graphics";
const S: &str = "(Ljava/lang/String;)V";
const ICON: &str = "javax/swing/Icon";
const GET_ICON: &str = "(Ljava/lang/Object;)Ljavax/swing/Icon;";
const SET_ICON: &str = "(Ljavax/swing/Icon;)V";
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const REMOVE: &str = "(Ljava/awt/Component;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let d = m.descriptor.as_str();
    if n == t::LAYOUT && k != "<init>" {
        return layout::bind(l, class, m);
    }
    if matches!(
        k,
        "paint" | "paintComponent" | "paintTitleBackground" | "paintPalette"
    ) {
        return paint::bind(l, class, m);
    }
    if n == t::POST
        || matches!(
            k,
            "propertyChange" | "actionPerformed" | "enableActions" | "postClosingEvent"
        )
    {
        return actions::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    if k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    let metal = n == t::METAL_TITLE;
    let synth = n == t::SYNTH_TITLE;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ACT)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! base {
        () => {{
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(t::TITLE, k, d), false)?.0,
            ));
        }};
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, t::TITLE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,t::TITLE,$k,$d)?)])};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("frame title dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    macro_rules! frame {
        () => {
            get!("frame", desk::TYPE)
        };
    }
    macro_rules! invoke {
        ($key:expr) => {
            c.extend([LocalGet(0), call!(t::TITLE, $key, "()V")])
        };
    }
    match k {
        "<clinit>" => {
            for (_, _, cmd, label) in t::ACTIONS {
                c.extend([
                    lit!(format!("InternalFrameTitlePane.{label}ButtonText")),
                    stat!(
                        laf::MANAGER,
                        "getString",
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    ),
                    GlobalSet(global(l, class, m, n, cmd, true)?),
                ]);
            }
        }
        "<init>" if n == t::TITLE || metal || synth => {
            let parent = if n == t::TITLE { COMPONENT } else { t::TITLE };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(
                    class,
                    &method(parent, k, if n == t::TITLE { "()V" } else { desk::ARG }),
                    ty,
                    class,
                )?
                .context("title base")?;
            c.push(LocalGet(0));
            if n != t::TITLE {
                c.push(LocalGet(1));
            }
            c.push(Call(ctor));
            if n == t::TITLE {
                put!("frame", desk::TYPE, LocalGet(1));
                invoke!("installTitlePane");
            }
        }
        "<init>" => {
            if n == t::BAR || t::ACTIONS.iter().any(|i| i.0 == n) {
                let base = if n == t::BAR { BAR } else { ACTION };
                let ty = l.classes.load(base)?;
                let ctor = l
                    .construct(
                        class,
                        &method(base, k, if n == t::BAR { "()V" } else { S }),
                        ty,
                        class,
                    )?
                    .context("frame menu action")?;
                c.push(LocalGet(0));
                if n != t::BAR {
                    let cmd = t::ACTIONS.iter().find(|i| i.0 == n).unwrap().2;
                    c.push(GlobalGet(global(l, class, m, t::TITLE, cmd, false)?));
                }
                c.push(Call(ctor));
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "this$0", t::TYPE)?),
            ]);
        }
        "installTitlePane" => {
            for k in [
                "installDefaults",
                "installListeners",
                "createActions",
                "enableActions",
            ] {
                invoke!(k);
            }
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(t::TITLE, "createLayout", s::GET_LAYOUT),
                call!(COMPONENT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
            ]);
            for k in ["assembleSystemMenu", "createButtons", "addSubComponents"] {
                invoke!(k);
            }
        }
        "installDefaults" if metal || synth => {
            base!();
            if metal {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    lit!("InternalFrame.paletteCloseIcon"),
                    stat!(laf::MANAGER, "getIcon", GET_ICON),
                    store(class, slot(l, class, m, n, "paletteCloseIcon", ICON_TYPE)?),
                    LocalGet(0),
                    cast(class),
                    lit!("InternalFrame.paletteTitleHeight"),
                    stat!(laf::MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                    store(class, slot(l, class, m, n, "paletteTitleHeight", "I")?),
                ]);
            } else {
                use unjw_swing::api::synth as sy;
                locals.extend([PAYLOAD; 3]);
                let regions = l.classes.load(sy::REGION)?;
                c.extend([
                    Call(l.initialize(regions)),
                    LocalGet(0),
                    LocalGet(0),
                    stat!(laf::SYNTH, "getRegion", sy::REGION_FOR),
                    LocalTee(1),
                    stat!(laf::SYNTH, "getStyle", sy::STYLE_FOR),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                new!(
                    sy::CONTEXT,
                    sy::CTOR,
                    3,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(1)
                );
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    call!(
                        sy::STYLE,
                        "installDefaults",
                        "(Ljavax/swing/plaf/synth/SynthContext;)V"
                    ),
                    End,
                ]);
                // A minimal Synth theme may omit both title and default fonts.
                // Size calculations still need a font before a frame is shown.
                c.extend([
                    LocalGet(0),
                    call!(COMPONENT, "getFont", "()Ljava/awt/Font;"),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    lit!("Label.font"),
                    stat!(
                        laf::MANAGER,
                        "getFont",
                        "(Ljava/lang/Object;)Ljava/awt/Font;"
                    ),
                    call!(COMPONENT, "setFont", "(Ljava/awt/Font;)V"),
                    End,
                ]);
            }
        }
        "installDefaults" => {
            for (k, suffix) in t::ICONS {
                put!(
                    k,
                    ICON_TYPE,
                    lit!(format!("InternalFrame.{suffix}")),
                    stat!(laf::MANAGER, "getIcon", GET_ICON)
                );
            }
            for (k, suffix) in t::COLORS {
                put!(
                    k,
                    t::COLOR_REF,
                    lit!(format!("InternalFrame.{suffix}")),
                    stat!(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;"
                    )
                );
            }
            c.extend([
                LocalGet(0),
                lit!("InternalFrame.titleFont"),
                stat!(
                    laf::MANAGER,
                    "getFont",
                    "(Ljava/lang/Object;)Ljava/awt/Font;"
                ),
                call!(COMPONENT, "setFont", "(Ljava/awt/Font;)V"),
            ]);
        }
        "uninstallDefaults" => {}
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            if add {
                get!("propertyChangeListener", desk::PCL);
                c.extend([RefIsNull, If(E)]);
                put!(
                    "propertyChangeListener",
                    desk::PCL,
                    LocalGet(0),
                    call!(t::TITLE, "createPropertyChangeListener", desk::CREATE_PCL)
                );
                c.push(End);
            }
            frame!();
            get!("propertyChangeListener", desk::PCL);
            c.push(call!(
                FRAME,
                if add {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                "(Ljava/beans/PropertyChangeListener;)V"
            ));
        }
        "createPropertyChangeListener" | "createLayout" => {
            locals.push(PAYLOAD);
            new!(
                if k == "createLayout" {
                    t::LAYOUT
                } else {
                    t::PROPERTY
                },
                t::INIT,
                1,
                LocalGet(0)
            );
            c.push(LocalGet(1));
        }
        "createActions" => {
            locals.push(PAYLOAD);
            for (ty, key, _, _) in t::ACTIONS {
                new!(ty, t::INIT, 1, LocalGet(0));
                put!(key, t::ACTION_REF, LocalGet(1));
            }
        }
        "createButtons" if metal => {
            base!();
            for (key, _, _) in t::BUTTONS {
                get!(key, t::BUTTON_REF);
                c.extend([I32Const(0), call!(PUSH, "setBorderPainted", "(Z)V")]);
            }
        }
        "createButtons" => {
            locals.push(PAYLOAD);
            for (key, action, _) in t::BUTTONS {
                new!(PUSH, "()V", 1);
                put!(key, t::BUTTON_REF, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    call!(PUSH, "setFocusable", "(Z)V"),
                    LocalGet(1),
                    I32Const(0),
                    call!(PUSH, "setFocusPainted", "(Z)V"),
                    LocalGet(1),
                ]);
                get!(action, t::ACTION_REF);
                c.push(call!(
                    PUSH,
                    "addActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ));
            }
            invoke!("setButtonIcons");
        }
        "setButtonIcons" => {
            for (key, icon, test, tip) in [
                (
                    "iconButton",
                    "iconIcon",
                    Some("isIcon"),
                    "iconButtonToolTip",
                ),
                (
                    "maxButton",
                    "maxIcon",
                    Some("isMaximum"),
                    "maxButtonToolTip",
                ),
                ("closeButton", "closeIcon", None, "closeButtonToolTip"),
            ] {
                get!(key, t::BUTTON_REF);
                if let Some(test) = test {
                    frame!();
                    c.extend([call!(FRAME, test, "()Z"), If(BlockType::Result(PAYLOAD))]);
                    get!("minIcon", ICON_TYPE);
                    c.push(Else);
                    get!(icon, ICON_TYPE);
                    c.push(End);
                } else {
                    get!(icon, ICON_TYPE);
                }
                c.push(call!(PUSH, "setIcon", SET_ICON));
                get!(key, t::BUTTON_REF);
                if let Some(test) = test {
                    frame!();
                    c.extend([
                        call!(FRAME, test, "()Z"),
                        If(BlockType::Result(PAYLOAD)),
                        lit!("InternalFrame.restoreButtonToolTip"),
                        Else,
                        lit!(format!("InternalFrame.{tip}")),
                        End,
                    ]);
                } else {
                    c.push(lit!(format!("InternalFrame.{tip}")));
                }
                c.extend([
                    stat!(
                        laf::MANAGER,
                        "getString",
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    ),
                    call!(PUSH, "setToolTipText", S),
                ]);
            }
        }
        "createSystemMenuBar" => {
            locals.push(PAYLOAD);
            new!(t::BAR, t::INIT, 1, LocalGet(0));
            put!("menuBar", t::BAR_REF, LocalGet(1));
            c.extend([
                LocalGet(1),
                I32Const(0),
                call!(BAR, "setBorderPainted", "(Z)V"),
                LocalGet(1),
            ]);
        }
        "createSystemMenu" => {
            locals.push(PAYLOAD);
            new!(MENU, S, 1, lit!("    "));
            c.push(LocalGet(1));
        }
        "assembleSystemMenu" | "addSystemMenuItems" | "showSystemMenu" if metal => {}
        "assembleSystemMenu" if synth => {
            locals.push(PAYLOAD);
            new!(POPUP_MENU, "()V", 1);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        n,
                        "systemPopupMenu",
                        "Ljavax/swing/JPopupMenu;",
                    )?,
                ),
                LocalGet(0),
                LocalGet(1),
                call!(n, "addSystemMenuItems", "(Ljavax/swing/JPopupMenu;)V"),
            ]);
            new!(PUSH, "()V", 1);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "menuButton", t::BUTTON_REF)?),
                LocalGet(1),
            ]);
            frame!();
            c.extend([
                call!(FRAME, "getFrameIcon", "()Ljavax/swing/Icon;"),
                call!(PUSH, "setIcon", SET_ICON),
            ]);
        }
        "assembleSystemMenu" => {
            put!(
                "menuBar",
                t::BAR_REF,
                LocalGet(0),
                call!(t::TITLE, "createSystemMenuBar", "()Ljavax/swing/JMenuBar;")
            );
            put!(
                "windowMenu",
                t::MENU_REF,
                LocalGet(0),
                call!(t::TITLE, "createSystemMenu", "()Ljavax/swing/JMenu;")
            );
            get!("menuBar", t::BAR_REF);
            get!("windowMenu", t::MENU_REF);
            c.extend([
                call!(BAR, "add", "(Ljavax/swing/JMenu;)Ljavax/swing/JMenu;"),
                Drop,
                LocalGet(0),
            ]);
            get!("windowMenu", t::MENU_REF);
            c.push(call!(
                t::TITLE,
                "addSystemMenuItems",
                "(Ljavax/swing/JMenu;)V"
            ));
            invoke!("enableActions");
        }
        "addSystemMenuItems" => {
            let target = if synth { POPUP_MENU } else { MENU };
            for index in [3, 4, 5, 1, 2, 0] {
                if index == 0 {
                    c.extend([LocalGet(1), call!(target, "addSeparator", "()V")]);
                }
                c.push(LocalGet(1));
                get!(t::ACTIONS[index].1, t::ACTION_REF);
                c.extend([
                    call!(
                        target,
                        "add",
                        "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;"
                    ),
                    Drop,
                ]);
            }
        }
        "showSystemMenu" if synth => {
            field(
                class,
                read_slot(
                    l,
                    class,
                    m,
                    n,
                    "systemPopupMenu",
                    "Ljavax/swing/JPopupMenu;",
                )?,
                0,
                &mut c,
            );
            c.extend([
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(COMPONENT, "getHeight", "()I"),
                call!(POPUP_MENU, "show", "(Ljava/awt/Component;II)V"),
            ]);
        }
        "showSystemMenu" => {
            get!("windowMenu", t::MENU_REF);
            c.push(call!(MENU, "doClick", "()V"));
        }
        "addSubComponents" => {
            if !metal {
                c.push(LocalGet(0));
                if synth {
                    field(
                        class,
                        read_slot(l, class, m, n, "menuButton", t::BUTTON_REF)?,
                        0,
                        &mut c,
                    );
                } else {
                    get!("menuBar", t::BAR_REF);
                }
                c.extend([call!(COMPONENT, "add", ADD), Drop]);
            }
            for (key, _, _) in t::BUTTONS {
                c.push(LocalGet(0));
                get!(key, t::BUTTON_REF);
                c.extend([call!(COMPONENT, "add", ADD), Drop]);
            }
        }
        "paletteHeight" if metal => {
            field(
                class,
                read_slot(l, class, m, n, "isPalette", "Z")?,
                0,
                &mut c,
            );
            c.push(If(BlockType::Result(INT)));
            field(
                class,
                read_slot(l, class, m, n, "paletteTitleHeight", "I")?,
                0,
                &mut c,
            );
            c.extend([Else, I32Const(-1), End]);
        }
        "paletteHeight" => c.push(I32Const(-1)),
        "setPalette" => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "isPalette", "Z")?),
            ]);
            get!("closeButton", t::BUTTON_REF);
            c.extend([LocalGet(1), If(BlockType::Result(PAYLOAD))]);
            field(
                class,
                read_slot(l, class, m, n, "paletteCloseIcon", ICON_TYPE)?,
                0,
                &mut c,
            );
            c.push(Else);
            get!("closeIcon", ICON_TYPE);
            c.extend([End, call!(PUSH, "setIcon", SET_ICON)]);
            for &(key, _, flag) in t::BUTTONS[..2].iter().rev() {
                frame!();
                c.extend([
                    call!(FRAME, flag, "()Z"),
                    If(E),
                    LocalGet(1),
                    If(E),
                    LocalGet(0),
                ]);
                get!(key, t::BUTTON_REF);
                c.extend([call!(COMPONENT, "remove", REMOVE), Else, LocalGet(0)]);
                get!(key, t::BUTTON_REF);
                c.extend([call!(COMPONENT, "add", ADD), Drop, End, End]);
            }
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "getTitle" => {
            frame!();
            c.extend([
                LocalGet(2),
                LocalGet(1),
                LocalGet(3),
                stat!(graphics::GRAPHICS, "getClippedString", graphics::CLIP),
            ]);
        }
        "getUIClassID" => c.push(lit!("InternalFrameTitlePaneUI")),
        "addNotify" => base!(),
        "isFocusTraversable" => c.push(I32Const(0)),
        "requestFocus" => {}
        "isOpaque" => c.push(I32Const(1)),
        _ => bail!("frame title {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
