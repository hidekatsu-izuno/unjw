//! Popup hook dispatch; subclasses may supply independent listeners and models.
use super::*;
use unjw_swing::api::{combo::popup as spec, timer};
pub(super) mod drag;
mod geometry;
mod scroll_events;
const MOUSE: &str = "java/awt/event/MouseEvent";
const TIMER: &str = "Ljavax/swing/Timer;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MODEL | EDITOR))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, POPUP, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,POPUP,$k,$d)?)])};}
    if n != POPUP {
        if key == "<init>" {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "this$0", POPUP_OWNER)?),
            ]);
            if n == spec::SCROLL {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, slot(l, class, m, n, "direction", "I")?),
                ]);
            }
        } else if !matches!(n, spec::DATA | spec::KEY_HANDLER | spec::SELECT)
            && !(n == spec::LIST_MOUSE && key == "mousePressed")
        {
            field(
                class,
                read_slot(l, class, m, n, "this$0", POPUP_OWNER)?,
                0,
                &mut c,
            );
            if n == spec::SCROLL {
                c.push(LocalSet(1));
                field(
                    class,
                    read_slot(l, class, m, n, "direction", "I")?,
                    0,
                    &mut c,
                );
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    call!(POPUP, "autoScrollDown", "()V"),
                    Else,
                    LocalGet(1),
                    call!(POPUP, "autoScrollUp", "()V"),
                    End,
                ]);
            } else {
                c.extend([
                    call!(
                        POPUP,
                        "getHandler",
                        "()Ljavax/swing/plaf/basic/BasicComboPopup$Handler;"
                    ),
                    LocalGet(1),
                    call!(HANDLER, key, &m.descriptor),
                ]);
            }
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match key {
        "getHandler" => get!("handler", HANDLER_TYPE),
        "createListDataListener" | "createListSelectionListener" => c.push(RefNull(NULL_REF)),
        "createListMouseListener"
        | "createListMouseMotionListener"
        | "createPropertyChangeListener"
        | "createItemListener" => get!("handler", HANDLER_TYPE),
        "installComboBoxListeners"
        | "installListListeners"
        | "installComboBoxModelListeners"
        | "uninstallComboBoxModelListeners"
        | "uninstallListListeners"
        | "uninstallingUI" => {
            let add = key.starts_with("install");
            let model = key.ends_with("ModelListeners");
            let list = key.ends_with("ListListeners");
            let i = if model { 2 } else { 1 };
            locals.push(PAYLOAD);
            if model {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            }
            let fields = if model {
                &spec::LISTENERS[5..]
            } else if list {
                &spec::LISTENERS[..3]
            } else {
                &spec::LISTENERS[3..5]
            };
            for &(k, s, t) in fields {
                if add {
                    put!(
                        k,
                        t,
                        LocalGet(0),
                        call!(
                            POPUP,
                            &format!("create{}{}", k[0..1].to_uppercase(), &k[1..]),
                            &format!("(){t}")
                        )
                    );
                }
                get!(k, t);
                c.extend([LocalTee(i), RefIsNull, I32Eqz, If(EMPTY)]);
                let target = if model {
                    c.push(LocalGet(1));
                    MODEL
                } else if list {
                    get!("list", jlist::LTYPE);
                    jlist::WIDGET
                } else {
                    get!("comboBox", BOX_TYPE);
                    BOX
                };
                c.extend([
                    LocalGet(i),
                    call!(
                        target,
                        &format!("{}{s}", if add { "add" } else { "remove" }),
                        &format!("({t})V")
                    ),
                    End,
                ]);
                if !add && list {
                    put!(k, t, RefNull(NULL_REF));
                }
            }
            if !(list || model) {
                c.push(LocalGet(0));
                get!("comboBox", BOX_TYPE);
                c.extend([
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    call!(
                        POPUP,
                        if add {
                            "installComboBoxModelListeners"
                        } else {
                            "uninstallComboBoxModelListeners"
                        },
                        spec::SET_MODEL
                    ),
                ]);
                if !add {
                    for k in [
                        "uninstallKeyboardActions",
                        "uninstallListListeners",
                        "stopAutoScrolling",
                    ] {
                        c.extend([LocalGet(0), call!(POPUP, k, "()V")]);
                    }
                    let name = "javax/swing/DefaultListModel";
                    let ty = l.allocate(class, name)?;
                    let ctor = l
                        .construct(class, &method(name, "<init>", "()V"), ty, ty)?
                        .context("popup empty model")?;
                    c.extend([l.new_object(ty), LocalTee(1), Call(ctor)]);
                    get!("list", jlist::LTYPE);
                    c.extend([
                        LocalGet(1),
                        call!(jlist::WIDGET, "setModel", "(Ljavax/swing/ListModel;)V"),
                    ]);
                }
            }
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {}
        "getAccessibleContext" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(POPUP_MENU, key, &m.descriptor), false)?
                        .0,
                ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
            ]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(
                    "javax/accessibility/AccessibleContext",
                    "setAccessibleParent",
                    "(Ljavax/accessibility/Accessible;)V"
                ),
                End,
                LocalGet(1),
            ]);
        }
        "firePopupMenuWillBecomeVisible"
        | "firePopupMenuWillBecomeInvisible"
        | "firePopupMenuCanceled" => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(POPUP_MENU, key, "()V"), false)?
                        .0,
                ),
            ]);
            if key != "firePopupMenuWillBecomeVisible" {
                get!("comboBox", BOX_TYPE);
                c.push(call!(BOX, key, "()V"));
            }
        }
        "togglePopup" => c.extend([
            LocalGet(0),
            call!(POPUP_MENU, "isVisible", "()Z"),
            If(EMPTY),
            LocalGet(0),
            call!(POPUP, "hide", "()V"),
            Else,
            LocalGet(0),
            call!(POPUP, "show", "()V"),
            End,
        ]),
        "delegateFocus" => {
            locals.push(PAYLOAD);
            get!("comboBox", BOX_TYPE);
            c.extend([
                LocalTee(2),
                call!(BOX, "isEditable", "()Z"),
                If(EMPTY),
                LocalGet(2),
                call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                call!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;"),
                LocalSet(2),
                End,
                LocalGet(2),
            ]);
            let comp = l.classes.load(COMPONENT)?;
            l.type_test(comp, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(2),
                call!(COMPONENT, "isRequestFocusEnabled", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(2),
                call!("java/awt/Component", "requestFocus", "()V"),
            ]);
        }
        "getPopupHeightForRowCount" | "computePopupBounds" | "convertMouseEvent" => {
            return geometry::bind(l, class, m);
        }
        _ => return scroll_events::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
