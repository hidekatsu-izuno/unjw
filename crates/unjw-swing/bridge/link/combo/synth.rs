//! Synth style lifecycle, popup insets and editable combo-box state.
use super::*;
use unjw_swing::{
    api::{
        button_ui::UI_ARG,
        combo::{synth as spec, ui as base},
        component::PUSH,
        panel_ui, spinner_ui, synth as sy,
    },
    plaf::synth::SynthConstants as state,
};
mod listeners;
mod paint;
const AWT: &str = "java/awt/Component";
const PCL: &str = "(Ljava/beans/PropertyChangeListener;)V";
const LISTENER: &str = "(Ljavax/swing/event/PopupMenuListener;)V";
const INT: ValType = ValType::I32;
const I: BlockType = BlockType::Result(INT);
const INS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(n, spec::BUTTON | spec::FOCUS | spec::ENABLED) {
        return listeners::bind(l, class, m);
    }
    if matches!(
        k,
        "createUI" | "updateStyle" | "paintBorder" | "update" | "propertyChange"
    ) || k == "getContext" && d == panel_ui::CONTEXT
        || k == "paint" && d == unjw_swing::api::tree_ui::PAINT
    {
        return super::super::panel_ui::bind(l, class, m);
    }
    if matches!(n, spec::RENDER | spec::EDIT)
        || matches!(
            k,
            "paintCurrentValue" | "paint" | "getDefaultSize" | "getMinimumSize"
        )
    {
        return paint::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, EDITOR | POPUP_API))?
                    .0,
            )
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("Synth combo dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match k {
        "<init>" => {
            let parent = l.classes.load(POPUP)?;
            let ctor = l
                .construct(class, &method(POPUP, "<init>", POPUP_INIT), parent, class)?
                .context("Synth popup")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        "configureList" => {
            get!("list", jlist::LTYPE);
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "getFont", "()Ljava/awt/Font;"),
                call!(jlist::WIDGET, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(0),
                direct!(POPUP, k, d),
            ]);
        }
        "computePopupBounds" => {
            locals.push(PAYLOAD);
            get!("comboBox", BOX_TYPE);
            c.extend([call!(BOX, "getUI", UI_GET), LocalTee(5)]);
            let ty = l.classes.load(SYNTH)?;
            l.type_test(ty, &mut c);
            c.push(If(EMPTY));
            field(
                ty,
                read_slot(l, class, m, SYNTH, "popupInsets", base::INSETS)?,
                5,
                &mut c,
            );
            c.extend([LocalTee(5), RefIsNull, I32Eqz, If(EMPTY)]);
            let ins = l.classes.load(INS)?;
            for (i, side) in [
                (1, "left"),
                (2, "top"),
                (3, "left"),
                (3, "right"),
                (4, "top"),
                (4, "bottom"),
            ] {
                c.push(LocalGet(i));
                field(ins, read_slot(l, class, m, INS, side, "I")?, 5, &mut c);
                c.extend([if i <= 2 { I32Add } else { I32Sub }, LocalSet(i)]);
            }
            c.extend([
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                direct!(POPUP, k, d),
            ]);
        }
        "installUI" => {
            locals.push(PAYLOAD);
            new!(spec::BUTTON, spec::INIT, 2, LocalGet(0));
            put!("buttonHandler", spec::BUTTON_REF, LocalGet(2));
            c.extend([LocalGet(0), LocalGet(1), direct!(BASIC, k, d)]);
        }
        "uninstallUI" => {
            locals.push(PAYLOAD);
            get!("popup", POPUP_TYPE);
            c.push(LocalTee(2));
            let ty = l.classes.load(spec::MENU)?;
            l.type_test(ty, &mut c);
            c.extend([If(EMPTY), LocalGet(2)]);
            get!("buttonHandler", spec::BUTTON_REF);
            c.extend([
                call!(POPUP_MENU, "removePopupMenuListener", LISTENER),
                End,
                LocalGet(0),
                LocalGet(1),
                direct!(BASIC, k, d),
            ]);
            put!("buttonHandler", spec::BUTTON_REF, RefNull(NULL_REF));
        }
        "installDefaults" | "uninstallDefaults" => {
            c.push(LocalGet(0));
            get!("comboBox", BOX_TYPE);
            c.push(direct!(
                SYNTH,
                if k == "installDefaults" {
                    "updateStyle"
                } else {
                    "clearStyle"
                },
                UI_ARG
            ));
        }
        "clearStyle" => {
            get!("style", sy::STYLE_REF);
            c.extend([RefIsNull, If(EMPTY), Return, End]);
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(state::ENABLED as i32),
                direct!(SYNTH, "getContext", panel_ui::CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
            ]);
            put!("style", sy::STYLE_REF, RefNull(NULL_REF));
        }
        "applyStyle" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(state::ENABLED as i32),
                direct!(SYNTH, "getContext", panel_ui::CONTEXT),
                LocalSet(2),
            ]);
            get!("style", sy::STYLE_REF);
            c.push(LocalSet(3));
            for key in ["padding", "popupInsets"] {
                put!(
                    key,
                    base::INSETS,
                    LocalGet(3),
                    LocalGet(2),
                    lit!(format!("ComboBox.{key}")),
                    call!(sy::STYLE, "get", sy::READ)
                );
            }
            for (key, prop, default) in [
                ("useListColors", "rendererUseListColors", 1),
                ("buttonWhenNotEditable", "buttonWhenNotEditable", 0),
                ("pressedWhenPopupVisible", "pressedWhenPopupVisible", 0),
                ("squareButton", "squareButton", 1),
                ("forceOpaque", "forceOpaque", 0),
            ] {
                put!(
                    key,
                    "Z",
                    LocalGet(3),
                    LocalGet(2),
                    lit!(format!("ComboBox.{prop}")),
                    I32Const(default),
                    call!(
                        sy::STYLE,
                        "getBoolean",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"
                    )
                );
            }
            get!("listBox", jlist::LTYPE);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(BASIC, "uninstallKeyboardActions", "()V"),
                LocalGet(0),
                call!(BASIC, "installKeyboardActions", "()V"),
            ]);
            get!("listBox", jlist::LTYPE);
            c.extend([
                Call(l.call(
                    class,
                    &method(laf::SYNTH, "updateStyles", sy::UPDATE),
                    false,
                )?),
                End,
            ]);
        }
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("comboBox", BOX_TYPE);
            c.push(LocalSet(1));
            if install {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(BOX, "addPropertyChangeListener", PCL),
                    LocalGet(1),
                ]);
                get!("buttonHandler", spec::BUTTON_REF);
                c.push(call!(
                    BOX,
                    "addMouseListener",
                    "(Ljava/awt/event/MouseListener;)V"
                ));
            }
            for (ty, field, desc) in [
                (spec::FOCUS, "editorFocusHandler", spec::FOCUS_REF),
                (spec::ENABLED, "dlcrEnabledHandler", spec::ENABLED_REF),
            ] {
                if install {
                    new!(ty, POPUP_INIT, 2, LocalGet(1));
                    put!(field, desc, LocalGet(2));
                } else {
                    get!(field, desc);
                    c.push(call!(ty, "unregister", "()V"));
                    put!(field, desc, RefNull(NULL_REF));
                }
            }
            if !install {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(BOX, "removePropertyChangeListener", PCL),
                    LocalGet(1),
                ]);
                get!("buttonHandler", spec::BUTTON_REF);
                c.push(call!(
                    BOX,
                    "removeMouseListener",
                    "(Ljava/awt/event/MouseListener;)V"
                ));
                get!("buttonHandler", spec::BUTTON_REF);
                c.push(call!(spec::BUTTON, "reset", "()V"));
            }
            c.extend([LocalGet(0), direct!(BASIC, k, d)]);
        }
        "getComboBox" => get!("comboBox", BOX_TYPE),
        "shouldActLikeButton" => {
            get!("buttonWhenNotEditable", "Z");
            c.push(If(I));
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "isEditable", "()Z"),
                I32Eqz,
                Else,
                I32Const(0),
                End,
            ]);
        }
        "getContext" => {
            locals.extend([INT, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(BOX, "isEnabled", "()Z"),
                If(I),
                I32Const(state::ENABLED as i32),
                Else,
                I32Const(state::DISABLED as i32),
                End,
                LocalSet(2),
                LocalGet(1),
                call!(BOX, "isFocusOwner", "()Z"),
                If(EMPTY),
                LocalGet(2),
                I32Const(state::FOCUSED as i32),
                I32Or,
                LocalSet(2),
                End,
                LocalGet(0),
                call!(SYNTH, "shouldActLikeButton", "()Z"),
                If(EMPTY),
            ]);
            for (key, flag) in [
                ("isPressed", state::PRESSED),
                ("isRollover", state::MOUSE_OVER),
            ] {
                get!("buttonHandler", spec::BUTTON_REF);
                c.extend([
                    call!(spec::BUTTON, key, "()Z"),
                    If(EMPTY),
                    LocalGet(2),
                    I32Const(flag as i32),
                    I32Or,
                    LocalSet(2),
                    End,
                ]);
            }
            c.extend([
                Else,
                LocalGet(1),
                call!(BOX, "isEditable", "()Z"),
                If(EMPTY),
                LocalGet(1),
                call!(BOX, "getEditor", spec::CREATE_EDITOR),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                call!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;"),
                call!(AWT, "isFocusOwner", "()Z"),
                If(EMPTY),
                LocalGet(2),
                I32Const(state::FOCUSED as i32),
                I32Or,
                LocalSet(2),
                End,
                End,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(n, "getContext", panel_ui::CONTEXT),
            ]);
        }
        "createPopup" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("comboBox", BOX_TYPE);
            c.push(LocalSet(1));
            new!(spec::MENU, POPUP_INIT, 2, LocalGet(1));
            c.push(LocalGet(2));
            get!("buttonHandler", spec::BUTTON_REF);
            c.extend([
                call!(POPUP_MENU, "addPopupMenuListener", LISTENER),
                LocalGet(2),
            ]);
        }
        "createArrowButton" => {
            locals.push(PAYLOAD);
            new!(spinner_ui::SYNTH_ARROW, "(I)V", 1, I32Const(5));
            c.extend([
                LocalGet(1),
                lit!("ComboBox.arrowButton"),
                call!(PUSH, "setName", WRITE_TEXT),
                LocalGet(1),
            ]);
            get!("buttonHandler", spec::BUTTON_REF);
            c.extend([
                call!(PUSH, "setModel", "(Ljavax/swing/ButtonModel;)V"),
                LocalGet(1),
            ]);
        }
        "createRenderer" => {
            locals.push(PAYLOAD);
            new!(spec::RENDER, spec::INIT, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "createEditor" => {
            locals.push(PAYLOAD);
            new!(spec::EDIT, "()V", 1);
            c.push(LocalGet(1));
        }
        _ => bail!("Synth combo method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
