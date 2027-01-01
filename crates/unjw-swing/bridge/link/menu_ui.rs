//! Basic menu lifecycle with overridable factories and replacement-safe UI maps.
use super::button_ui::caption;
use super::*;
use unjw_swing::api::{
    UTILITIES,
    button::BUTTON_API as MODEL,
    button_ui as button,
    component::{
        ABSTRACT_BUTTON as B, COMPONENT as JC, GET_MODEL, ICON_TYPE, MENU_ITEM as ITEM,
        POPUP_MENU as POPUP,
    },
    laf::{BASIC_ITEM as BASE, DRAG_INIT, LAF, MANAGER, MENU_DRAG, METAL},
    menu::{GET_MENU, GET_POPUP, MENU as ELEMENT, MENU_PATH, MENUS, SET_MENU, SUBMENU as MENU},
    menu_ui as ui,
    resources::RESOURCE,
    root::MENU as BAR,
};
mod bar;
mod events;
mod keys;
mod layout;
mod paint;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const STR: &str = "java/lang/String";
const DIM: &str = "java/awt/Dimension";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const DEFAULT: &str = "()Ljavax/swing/MenuSelectionManager;";
const GET_ITEM: &str = "(I)Ljavax/swing/JMenu;";
const PROPERTY: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V";
const INSTALL: &str =
    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
const BORDER: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;)V";
const TRUE: &str = "(Z)Ljava/lang/Boolean;";
const BOOL: &str = "java/lang/Boolean";
const HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicMenuUI$Handler;";
const BAR_HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicMenuBarUI$Handler;";
const BUTTON_CHANGE: &str = "(Ljavax/swing/event/ChangeListener;)V";
fn global<R: Read + Seek>(l: &mut Linker<R>, class: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    c.push(Call(l.call(
        class,
        &method(MENUS, "defaultManager", DEFAULT),
        false,
    )?));
    Ok(())
}
fn clear_columns<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    parent: u32,
) -> Result<()> {
    c.extend([
        LocalGet(parent),
        RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
        If(E),
        LocalGet(parent),
        Call(l.call(
            class,
            &method(
                unjw_swing::api::menu_layout::HELPER,
                "clearUsedClientProperties",
                button::UI_ARG,
            ),
            false,
        )?),
        End,
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! item {
        () => {
            get!("menuItem", ui::ITEM)
        };
    }
    macro_rules! prefix {
        ($s:expr) => {
            c.extend([
                LocalGet(0),
                call!(BASE, "getPropertyPrefix", button::PREFIX),
                lit!(format!(".{}", $s)),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ])
        };
    }
    macro_rules! parent {
        () => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(BASE, k, &m.descriptor), false)?
                        .0,
                ),
            ])
        };
    }
    if k == "createUI" {
        locals.push(PAYLOAD);
        let t = l.allocate(class, n)?;
        let init = l
            .construct(class, &method(n, "<init>", "()V"), t, t)?
            .context("menu delegate")?;
        c.extend([l.new_object(t), LocalTee(1), Call(init), LocalGet(1), End]);
        return Ok(Body::new(locals, c));
    }
    if n == ui::ACTION
        || matches!(
            k,
            "installKeyboardActions"
                | "uninstallKeyboardActions"
                | "updateAcceleratorBinding"
                | "setupPostTimer"
        )
    {
        return keys::bind(l, class, m, c);
    }
    if matches!(n, ui::BAR | ui::BAR_HANDLER | ui::LAYOUT) {
        return bar::bind(l, class, m, c);
    }
    if ui::binding(n) || matches!(k, "processMouseEvent" | "getPath") {
        return events::bind(l, class, m, c);
    }
    match k {
        "getPropertyPrefix" => {
            let name = match n {
                ui::CHECK => "CheckBoxMenuItem",
                ui::RADIO => "RadioButtonMenuItem",
                ui::MENU => "Menu",
                _ => "MenuItem",
            };
            c.push(lit!(name));
        }
        "installUI" | "uninstallUI" => {
            let add = k == "installUI";
            let prefix = if add { "install" } else { "uninstall" };
            put!("menuItem", ui::ITEM, LocalGet(1));
            for step in ["Defaults", "Components", "Listeners", "KeyboardActions"] {
                c.push(LocalGet(0));
                let d = if step == "Components" {
                    c.push(LocalGet(1));
                    ui::ITEM_ARG
                } else {
                    "()V"
                };
                c.push(call!(BASE, &format!("{prefix}{step}"), d));
            }
            if !add {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalSet(2),
                ]);
                clear_columns(l, class, &mut c, 2)?;
                put!("menuItem", ui::ITEM, RefNull(NULL_REF));
            }
        }
        "installDefaults" if n == ui::MENU => {
            parent!();
            item!();
            c.extend([I32Const(200), call!(MENU, "setDelay", "(I)V")]);
        }
        "uninstallDefaults" if n == ui::MENU => {
            for name in ["setArmed", "setSelected"] {
                item!();
                c.extend([I32Const(0), call!(ITEM, name, "(Z)V")]);
            }
            item!();
            c.push(call!(JC, "resetKeyboardActions", "()V"));
            parent!();
        }
        "installDefaults" => {
            locals.push(PAYLOAD);
            let res = l.classes.load(RESOURCE)?;
            for (name, ty, getter, d) in [
                (
                    "acceleratorFont",
                    ui::FONT,
                    "getFont",
                    "(Ljava/lang/Object;)Ljava/awt/Font;",
                ),
                (
                    "acceleratorDelimiter",
                    ui::STR,
                    "getString",
                    "(Ljava/lang/Object;)Ljava/lang/String;",
                ),
            ] {
                c.extend([
                    lit!(format!("MenuItem.{name}")),
                    stat!(MANAGER, getter, d),
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                ]);
                if ty == ui::FONT {
                    c.extend([lit!("MenuItem.font"), stat!(MANAGER, getter, d)]);
                } else {
                    c.push(lit!("+"));
                }
                c.extend([LocalSet(1), End]);
                put!(name, ty, LocalGet(1));
            }
            prefix!("opaque");
            c.extend([
                stat!(MANAGER, "get", GET),
                LocalTee(1),
                RefIsNull,
                If(E),
                I32Const(1),
                stat!(BOOL, "valueOf", TRUE),
                LocalSet(1),
                End,
            ]);
            item!();
            c.extend([
                lit!("opaque"),
                LocalGet(1),
                stat!(LAF, "installProperty", PROPERTY),
            ]);
            item!();
            c.extend([call!(B, "getMargin", "()Ljava/awt/Insets;"), LocalTee(1)]);
            l.type_test(res, &mut c);
            c.extend([LocalGet(1), RefIsNull, I32Or, If(E)]);
            item!();
            prefix!("margin");
            c.extend([
                stat!(
                    MANAGER,
                    "getInsets",
                    "(Ljava/lang/Object;)Ljava/awt/Insets;"
                ),
                call!(B, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
            ]);
            item!();
            c.extend([
                lit!("iconTextGap"),
                I32Const(4),
                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                stat!(LAF, "installProperty", PROPERTY),
            ]);
            c.extend([LocalGet(0), cast(class)]);
            item!();
            c.extend([
                call!(B, "getIconTextGap", "()I"),
                store(class, slot(l, class, m, n, "defaultTextIconGap", "I")?),
            ]);
            item!();
            prefix!("border");
            c.push(stat!(LAF, "installBorder", BORDER));
            c.extend([LocalGet(0), cast(class)]);
            item!();
            c.extend([
                call!(B, "isBorderPainted", "()Z"),
                store(class, slot(l, class, m, n, "oldBorderPainted", "Z")?),
            ]);
            prefix!("borderPainted");
            c.extend([
                stat!(MANAGER, "get", GET),
                LocalTee(1),
                RefIsNull,
                If(E),
                stat!(MANAGER, "getLookAndFeel", unjw_swing::api::laf::GET_LAF),
                RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?)),
                stat!(BOOL, "valueOf", TRUE),
                LocalSet(1),
                End,
            ]);
            item!();
            c.extend([
                lit!("borderPainted"),
                LocalGet(1),
                stat!(LAF, "installProperty", PROPERTY),
            ]);
            item!();
            for key in ["background", "foreground", "font"] {
                prefix!(key);
            }
            c.push(stat!(LAF, "installColorsAndFont", INSTALL));
            for (name, d) in ui::COLORS
                .into_iter()
                .map(|a| (a, ui::COLOR))
                .chain([("arrowIcon", ICON_TYPE), ("checkIcon", ICON_TYPE)])
            {
                get!(name, d);
                c.push(LocalTee(1));
                l.type_test(res, &mut c);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Or,
                    If(E),
                    LocalGet(0),
                    cast(class),
                ]);
                prefix!(name);
                c.extend([
                    stat!(
                        MANAGER,
                        if d == ui::COLOR {
                            "getColor"
                        } else {
                            "getIcon"
                        },
                        &format!("(Ljava/lang/Object;){d}")
                    ),
                    store(class, slot(l, class, m, n, name, d)?),
                    End,
                ]);
            }
        }
        "uninstallDefaults" => {
            let res = l.classes.load(RESOURCE)?;
            item!();
            c.push(stat!(LAF, "uninstallBorder", button::UI_ARG));
            item!();
            c.push(lit!("borderPainted"));
            get!("oldBorderPainted", "Z");
            c.extend([
                stat!(BOOL, "valueOf", TRUE),
                stat!(LAF, "installProperty", PROPERTY),
            ]);
            item!();
            c.push(call!(B, "getMargin", "()Ljava/awt/Insets;"));
            l.type_test(res, &mut c);
            c.push(If(E));
            item!();
            c.extend([
                RefNull(NULL_REF),
                call!(B, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
            ]);
            for name in ["arrowIcon", "checkIcon"] {
                get!(name, ICON_TYPE);
                l.type_test(res, &mut c);
                c.push(If(E));
                put!(name, ICON_TYPE, RefNull(NULL_REF));
                c.push(End);
            }
        }
        "installComponents" | "uninstallComponents" => {
            caption::refresh(l, class, &mut c, 1, k == "installComponents")?
        }
        "installListeners" | "uninstallListeners" => {
            if n == ui::MENU {
                parent!();
            }
            let add = k == "installListeners";
            let op = if add { "add" } else { "remove" };
            for &(field_name, event, d) in if n == ui::MENU {
                ui::MENU_EVENTS
            } else {
                ui::ITEM_EVENTS
            } {
                if add {
                    if n == ui::MENU {
                        get!(field_name, d);
                        c.extend([RefIsNull, If(E)]);
                    }
                    c.extend([LocalGet(0), cast(class), LocalGet(0)]);
                    item!();
                    c.extend([
                        call!(
                            n,
                            &format!("create{event}Listener"),
                            &format!("(Ljavax/swing/JComponent;){d}")
                        ),
                        store(class, slot(l, class, m, n, field_name, d)?),
                    ]);
                    if n == ui::MENU {
                        c.push(End);
                    }
                }
                get!(field_name, d);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                if event == "MouseInput" {
                    for t in ["Mouse", "MouseMotion"] {
                        item!();
                        get!(field_name, d);
                        c.push(call!(
                            AWT,
                            &format!("{op}{t}Listener"),
                            &format!("(Ljava/awt/event/{t}Listener;)V")
                        ));
                    }
                } else {
                    item!();
                    get!(field_name, d);
                    c.push(call!(
                        match event {
                            "PropertyChange" => AWT,
                            "Change" => B,
                            "Menu" => MENU,
                            _ => ITEM,
                        },
                        &format!("{op}{event}Listener"),
                        &format!("({d})V")
                    ));
                }
                c.push(End);
                if !add {
                    put!(field_name, d, RefNull(NULL_REF));
                }
            }
            if !add && n == BASE {
                put!("handler", HANDLER_TYPE, RefNull(NULL_REF));
            }
        }
        "createChangeListener" | "createMenuListener" => c.push(RefNull(NULL_REF)),
        "createMenuKeyListener" if n == BASE => c.push(RefNull(NULL_REF)),
        "createMouseInputListener"
        | "createMenuKeyListener"
        | "createMenuDragMouseListener"
        | "createPropertyChangeListener" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, ui::HANDLER)?;
            let init = l
                .construct(class, &method(ui::HANDLER, "<init>", DRAG_INIT), id, id)?
                .context("menu handler")?;
            get!("handler", HANDLER_TYPE);
            c.extend([
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
            ]);
            put!("handler", HANDLER_TYPE, LocalGet(2));
            c.push(End);
            get!("handler", HANDLER_TYPE);
        }
        _ => return paint::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
