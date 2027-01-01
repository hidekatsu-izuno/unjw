//! Synth menus share the Basic delegates' listener lifecycle and keep a
//! second style for the accelerator region.
use super::*;
use unjw_swing::{
    api::{
        button_ui as b,
        component::{ABSTRACT_BUTTON as B, ICON_TYPE, MENU_ITEM as ITEM, POPUP_MENU as POPUP},
        laf::{self, BASIC_ITEM as BASE, LAF, MANAGER},
        menu as menu_api, menu_ui as ui, panel_ui as p,
        resources::RESOURCE,
        synth as sy, synth_menus as sm,
        text_views::themes as t,
    },
    plaf::synth::SynthConstants as state,
};
mod items;
mod popup;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const STR: &str = "java/lang/String";
const G: &str = "java/awt/Graphics";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const STYLE_DEFAULTS: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
const INSTALL: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    let item = matches!(n, sm::MENU | sm::ITEM);
    let basic = n == sm::BASIC;
    if k == "createUI" {
        return super::panel_ui::bind(l, class, m);
    }
    nonnull(0, l, &mut c);
    if sm::binding(n) || basic && !matches!(k, "installDefaults" | "uninstallDefaults") {
        return popup::bind(l, class, m, c);
    }
    let (parent, owner, key, desc) = match n {
        sm::BAR => (ui::BAR, ui::BAR, "menuBar", ui::BAR_TYPE),
        sm::POPUP | sm::BASIC => (sm::BASIC, sm::BASIC, "popupMenu", menu_api::POPUP_TYPE),
        _ => (
            if n == sm::MENU { ui::MENU } else { BASE },
            BASE,
            "menuItem",
            ui::ITEM,
        ),
    };
    macro_rules! component {
        () => {
            field(
                l.classes.load(owner)?,
                read_slot(l, class, m, owner, key, desc)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! style {
        ($key:expr) => {
            field(
                class,
                read_slot(l, class, m, n, $key, sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! layout {
        () => {
            c.extend([
                LocalGet(1),
                call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"),
            ])
        };
    }
    match k {
        "getPropertyPrefix" => c.push(lit(l, sm::prefix(n))),
        "installDefaults" => {
            locals.push(PAYLOAD);
            component!();
            c.push(LocalSet(1));
            if !item {
                locals.push(PAYLOAD);
                let ty = if basic { ui::LAYOUT } else { sm::LAYOUT };
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", sm::LAYOUT_INIT), id, id)?
                    .context("menu layout")?;
                layout!();
                c.push(RefIsNull);
                layout!();
                let res = l.classes.load(RESOURCE)?;
                l.type_test(res, &mut c);
                c.extend([
                    I32Or,
                    If(E),
                    l.new_object(id),
                    LocalTee(2),
                    LocalGet(1),
                    I32Const(if n == sm::BAR { 2 } else { 1 }),
                    Call(init),
                    LocalGet(1),
                    LocalGet(2),
                    call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                    End,
                ]);
            }
            if basic {
                c.extend([LocalGet(1),lit(l,"opaque"),I32Const(1),stat!("java/lang/Boolean","valueOf","(Z)Ljava/lang/Boolean;"),stat!(LAF,"installProperty",INSTALL),LocalGet(1),lit(l,"PopupMenu.border"),stat!(LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V"),LocalGet(1),lit(l,"PopupMenu.background"),lit(l,"PopupMenu.foreground"),lit(l,"PopupMenu.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    direct!(n, "refreshStyle", b::UI_ARG),
                ]);
            }
        }
        "installListeners" | "uninstallListeners" => {
            c.extend([LocalGet(0), direct!(parent, k, d)]);
            component!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    "(Ljava/beans/PropertyChangeListener;)V"
                ),
            ]);
        }
        "uninstallDefaults" if basic => {
            component!();
            c.push(stat!(LAF, "uninstallBorder", b::UI_ARG));
        }
        "uninstallDefaults" => {
            locals.push(PAYLOAD);
            component!();
            c.push(LocalSet(1));
            for (key, getter) in [("style", "getContext"), ("accStyle", "acceleratorContext")] {
                if key == "accStyle" && !item {
                    break;
                }
                style!(key);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                style!(key);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    call!(n, getter, p::CONTEXT),
                    call!(sy::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                    LocalGet(0),
                    cast(class),
                    RefNull(NULL_REF),
                    store(class, slot(l, class, m, n, key, sy::STYLE_REF)?),
                    End,
                ]);
            }
            if item {
                c.extend([LocalGet(0), direct!(parent, k, d)]);
            }
            if n == sm::POPUP {
                layout!();
                let res = l.classes.load(RESOURCE)?;
                l.type_test(res, &mut c);
                c.extend([
                    If(E),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                    End,
                ]);
            }
        }
        "refreshStyle" => {
            locals.push(PAYLOAD);
            style!("style");
            c.extend([
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                direct!(n, "updateStyle", b::UI_ARG),
            ]);
            style!("style");
            c.extend([LocalGet(2), RefEq, I32Eqz, If(E)]);
            if item {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, "installItemStyle", b::UI_ARG),
                ]);
            }
            c.extend([LocalGet(2), RefIsNull, I32Eqz, If(E)]);
            for op in ["uninstallKeyboardActions", "installKeyboardActions"] {
                c.extend([LocalGet(0), call!(parent, op, "()V")]);
            }
            c.extend([End, End]);
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                stat!(MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                If(BlockType::Result(I)),
                LocalGet(2),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                Else,
                I32Const(0),
                End,
            ]);
            if n == sm::MENU {
                c.extend([
                    lit(l, "ancestor"),
                    LocalGet(1),
                    call!(
                        "java/beans/PropertyChangeEvent",
                        "getPropertyName",
                        b::PREFIX
                    ),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    lit(l, "Menu.useMenuBarForTopLevelMenus"),
                    stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    I32And,
                    I32Or,
                ]);
            }
            c.extend([If(E), LocalGet(0)]);
            component!();
            c.extend([direct!(n, "refreshStyle", b::UI_ARG), End]);
        }
        "uninstallUI" => c.extend([LocalGet(0), LocalGet(1), direct!(BASE, k, d)]),
        "getContext" if item && d == t::GET_CONTEXT => {
            locals.push(I);
            c.extend([
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                If(E),
                LocalGet(1),
                call!(ITEM, "isArmed", "()Z"),
                If(BlockType::Result(I)),
                I32Const(state::MOUSE_OVER as i32),
                Else,
                I32Const((state::ENABLED | state::FOCUSED) as i32),
                I32Const(state::ENABLED as i32),
                LocalGet(1),
                call!(AWT, "isFocusOwner", "()Z"),
                Select,
                End,
                LocalSet(2),
                Else,
                I32Const(state::DISABLED as i32),
                LocalSet(2),
            ]);
            if n == sm::ITEM {
                c.push(End);
            } else {
                c.extend([End, LocalGet(1), call!(AWT, "isEnabled", "()Z"), If(E)]);
            }
            c.extend([
                LocalGet(1),
                call!(B, "isSelected", "()Z"),
                If(E),
                LocalGet(2),
                I32Const(state::SELECTED as i32),
                I32Or,
                LocalSet(2),
                End,
            ]);
            if n == sm::MENU {
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(n, k, p::CONTEXT),
            ]);
        }
        "installItemStyle"
        | "acceleratorContext"
        | "getPreferredMenuItemSize"
        | "paintBackground"
        | "paintText" => return items::bind(l, class, m, c),
        "paint" if item && d == t::PAINT_CONTEXT => return items::bind(l, class, m, c),
        _ => return super::panel_ui::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
