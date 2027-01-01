//! Basic and Metal combo delegates. Keep the guest factories virtual so custom
//! editors, popups, renderers and layout managers participate in the lifecycle.
use super::*;
use unjw_swing::api::{combo::ui as spec, component::PUSH};
mod button;
mod components;
mod events;
mod geometry;
mod keys;
mod paint;
const AWT: &str = "java/awt/Component";
const PANE: &str = "javax/swing/CellRendererPane";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const INS: &str = "java/awt/Insets";
const LIST_RENDER: &str = "javax/swing/ListCellRenderer";
const RENDER: &str = "(Ljavax/swing/JList;Ljava/lang/Object;IZZ)Ljava/awt/Component;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let key = m.name.as_str();
    let metal = n == METAL;
    let mut c = vec![];
    let mut locals = vec![];
    if n == spec::ACTIONS {
        return keys::bind(l, class, m);
    }
    if n == spec::BUTTON {
        return button::bind(l, class, m);
    }
    if key != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, EDITOR | MODEL | POPUP_API),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(class, read_slot(l, class, m, BASIC, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$t:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,BASIC,$k,$t)?)])};}
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo delegate dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! invoke {
        ($k:expr) => {
            c.extend([LocalGet(0), call!(BASIC, $k, "()V")])
        };
    }
    match key {
        "<init>" => {
            let extended = matches!(
                n,
                spec::METAL_LAYOUT | spec::METAL_POPUP | spec::METAL_PROPERTY
            );
            if extended {
                let (t, d, arg) = match n {
                    spec::METAL_LAYOUT => (spec::LAYOUT, spec::INIT, 1),
                    spec::METAL_PROPERTY => (spec::PROPERTY, spec::INIT, 1),
                    _ => (POPUP, POPUP_INIT, 2),
                };
                let base = l.classes.load(t)?;
                let ctor = l
                    .construct(class, &method(t, "<init>", d), base, class)?
                    .context("combo parent")?;
                c.extend([LocalGet(0), LocalGet(arg), Call(ctor)]);
            }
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
                        "this$0",
                        if extended {
                            spec::METAL_TYPE
                        } else {
                            spec::BASIC_TYPE
                        },
                    )?,
                ),
            ]);
        }
        "delegateFocus" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(POPUP, key, &m.descriptor), false)?
                    .0,
            ),
        ]),
        "createUI" => {
            locals.push(PAYLOAD);
            new!(n, "()V", 1);
            c.push(LocalGet(1));
        }
        "createPopup" => c.extend([
            LocalGet(0),
            Call(
                l.special_call(class, &method(BASIC, key, READ_POPUP), false)?
                    .0,
            ),
        ]),
        "installUI" | "uninstallUI" => {
            let install = key == "installUI";
            locals.push(PAYLOAD);
            if install {
                put!("comboBox", BOX_TYPE, LocalGet(1));
                put!("isMinimumSizeDirty", "Z", I32Const(1));
                new!(PANE, "()V", 2);
                put!("currentValuePane", spec::PANE, LocalGet(2));
                new!(DIM, "()V", 2);
                put!("cachedMinimumSize", spec::DIM, LocalGet(2));
                invoke!("installDefaults");
                put!(
                    "popup",
                    POPUP_TYPE,
                    LocalGet(0),
                    call!(BASIC, "createPopup", READ_POPUP)
                );
                get!("popup", POPUP_TYPE);
                c.push(LocalSet(2));
                put!(
                    "listBox",
                    jlist::LTYPE,
                    LocalGet(2),
                    call!(POPUP_API, "getList", "()Ljavax/swing/JList;")
                );
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(0),
                    call!(BASIC, "setPopupVisible", "(Ljavax/swing/JComboBox;Z)V"),
                ]);
                get!("popup", POPUP_TYPE);
                c.push(call!(POPUP_API, "uninstallingUI", "()V"));
                invoke!("uninstallKeyboardActions");
                c.extend([
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(BOX, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                ]);
                for k in [
                    "uninstallComponents",
                    "uninstallListeners",
                    "uninstallDefaults",
                ] {
                    invoke!(k);
                }
            }
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            for prop in ["Renderer", "Editor"] {
                let ty = if prop == "Renderer" {
                    "Ljavax/swing/ListCellRenderer;"
                } else {
                    ED
                };
                let read = format!("(){ty}");
                c.extend([
                    LocalGet(1),
                    call!(BOX, &format!("get{prop}"), &read),
                    LocalTee(2),
                    RefIsNull,
                    Call(l.class_mirror(resource).1),
                    LocalGet(2),
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    I32Or,
                    If(EMPTY),
                    LocalGet(1),
                ]);
                if install {
                    c.extend([LocalGet(0), call!(BASIC, &format!("create{prop}"), &read)]);
                } else {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([call!(BOX, &format!("set{prop}"), &format!("({ty})V")), End]);
            }
            if install {
                invoke!("installListeners");
                invoke!("installComponents");
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(BASIC, "createLayoutManager", spec::CREATE_LAYOUT),
                    call!(BOX, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                    LocalGet(1),
                    I32Const(1),
                    call!(BOX, "setRequestFocusEnabled", "(Z)V"),
                ]);
                invoke!("installKeyboardActions");
            } else {
                for (k, t) in [
                    ("popup", POPUP_TYPE),
                    ("listBox", jlist::LTYPE),
                    ("comboBox", BOX_TYPE),
                ] {
                    put!(k, t, RefNull(NULL_REF));
                }
            }
        }
        "installDefaults" | "uninstallDefaults" => {
            get!("comboBox", BOX_TYPE);
            c.extend([lit!("ComboBox.background"),lit!("ComboBox.foreground"),lit!("ComboBox.font"),Call(l.call(class,&method(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),false)?)]);
            get!("comboBox", BOX_TYPE);
            if key == "installDefaults" {
                c.extend([
                    lit!("ComboBox.border"),
                    Call(l.call(
                        class,
                        &method(
                            laf::LAF,
                            "installBorder",
                            "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
                        ),
                        false,
                    )?),
                ]);
                get!("comboBox", BOX_TYPE);
                c.extend([
                    lit!("opaque"),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                    Call(l.call(
                        class,
                        &method(
                            laf::LAF,
                            "installProperty",
                            "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V",
                        ),
                        false,
                    )?),
                ]);
                put!("squareButton", "Z", I32Const(1));
                locals.push(PAYLOAD);
                c.extend([
                    lit!("ComboBox.squareButton"),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                put!(
                    "squareButton",
                    "Z",
                    LocalGet(1),
                    call!("java/lang/Boolean", "booleanValue", "()Z")
                );
                c.push(End);
                put!(
                    "padding",
                    spec::INSETS,
                    lit!("ComboBox.padding"),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        false
                    )?)
                );
            } else {
                c.push(Call(l.call(
                    class,
                    &method(laf::LAF, "uninstallBorder", "(Ljavax/swing/JComponent;)V"),
                    false,
                )?));
            }
        }
        "createItemListener" => c.push(RefNull(NULL_REF)),
        k if k.starts_with("create") && k != "createArrowButton" => {
            let ty = match (k, metal) {
                ("createLayoutManager", true) => spec::METAL_LAYOUT,
                ("createPropertyChangeListener", true) => spec::METAL_PROPERTY,
                ("createLayoutManager", false) => spec::LAYOUT,
                _ => {
                    spec::LISTENERS
                        .iter()
                        .find(|i| i.2 == &k[6..])
                        .context("combo listener")?
                        .0
                }
            };
            locals.push(PAYLOAD);
            new!(
                ty,
                if metal { spec::METAL_INIT } else { spec::INIT },
                1,
                LocalGet(0)
            );
            c.push(LocalGet(1));
        }
        "installListeners" | "uninstallListeners" => {
            let add = key == "installListeners";
            let prefix = if add { "add" } else { "remove" };
            locals.push(PAYLOAD);
            for (field_name, suffix, t, popup) in spec::LISTENERS
                .map(|(_, k, s, i)| (k, s, format!("L{i};"), false))
                .into_iter()
                .chain(spec::POPUP_EVENTS.map(|(k, s, t)| (k, s, t.to_owned(), true)))
            {
                if add {
                    if popup {
                        get!("popup", POPUP_TYPE);
                        c.push(LocalSet(1));
                        put!(
                            field_name,
                            &t,
                            LocalGet(1),
                            call!(POPUP_API, &format!("get{suffix}"), &format!("(){t}"))
                        );
                    } else {
                        put!(
                            field_name,
                            &t,
                            LocalGet(0),
                            call!(BASIC, &format!("create{suffix}"), &format!("(){t}"))
                        );
                    }
                }
                get!(field_name, &t);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, If(EMPTY)]);
                get!("comboBox", BOX_TYPE);
                let target = if suffix == "ListDataListener" {
                    c.push(call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"));
                    MODEL
                } else {
                    BOX
                };
                c.extend([
                    LocalGet(1),
                    call!(target, &format!("{prefix}{suffix}"), &format!("({t})V")),
                    End,
                ]);
                if !add {
                    put!(field_name, &t, RefNull(NULL_REF));
                }
            }
        }
        "installComponents"
        | "uninstallComponents"
        | "createArrowButton"
        | "addEditor"
        | "removeEditor"
        | "configureEditor"
        | "unconfigureEditor"
        | "configureArrowButton"
        | "unconfigureArrowButton" => return components::bind(l, class, m),
        "paint" | "paintCurrentValue" | "paintCurrentValueBackground" => {
            return paint::bind(l, class, m);
        }
        "installKeyboardActions"
        | "uninstallKeyboardActions"
        | "isNavigationKey"
        | "toggleOpenClose"
        | "selectNextPossibleValue"
        | "selectPreviousPossibleValue"
        | "keyPressed"
        | "keyTyped"
        | "keyReleased" => return keys::bind(l, class, m),
        "focusGained"
        | "focusLost"
        | "contentsChanged"
        | "intervalAdded"
        | "intervalRemoved"
        | "propertyChange"
        | "applyMetalProperty"
        | "editablePropertyChanged" => return events::bind(l, class, m),
        "removeListeners" => {
            get!("comboBox", BOX_TYPE);
            get!(
                "propertyChangeListener",
                "Ljava/beans/PropertyChangeListener;"
            );
            c.push(call!(
                BOX,
                "removePropertyChangeListener",
                "(Ljava/beans/PropertyChangeListener;)V"
            ));
        }
        "itemStateChanged" | "addLayoutComponent" | "removeLayoutComponent" => {}
        _ => return geometry::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
