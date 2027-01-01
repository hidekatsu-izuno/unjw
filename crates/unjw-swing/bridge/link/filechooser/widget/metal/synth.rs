//! Nimbus file chooser wiring. Theme-dependent data stays on SynthFileChooserUI,
//! while the concrete delegate owns the controls and combo-box factories.
use super::*;
use unjw_swing::api::{
    filechooser::widget::{
        actions, defaults as def, directory as dir, metal::components as controls,
    },
    panel_ui, synth as sy,
    text_views::themes as t,
};
mod completion;
const GET: &str = "()Ljavax/swing/JFileChooser;";
const UTILS: &str = "javax/swing/SwingUtilities";
const CHANGE: &str = "java/beans/PropertyChangeEvent";
const REPLACE: &str = "(Ljavax/swing/JComponent;Ljavax/swing/ActionMap;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(k, "getContext" | "updateStyle" | "update") || k == "paint" && d != t::PAINT_CONTEXT
    {
        return super::super::super::super::panel_ui::bind(l, class, m);
    }
    if matches!(n, themed::COMPLETE | themed::GLOB)
        || matches!(
            k,
            "completeFileName"
                | "getFileNameCompletionAction"
                | "updateFileNameCompletion"
                | "contentsChanged"
                | "intervalAdded"
                | "intervalRemoved"
                | "run"
        )
    {
        return completion::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($name:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $name, $ty)?),
            ])
        };
    }
    macro_rules! init {
        ($ty:expr,$i:expr) => {{
            let id = l.allocate(class, $ty)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        $ty,
                        "<init>",
                        if $ty == themed::ACTION {
                            themed::IMPL_INIT
                        } else {
                            themed::INIT
                        },
                    ),
                    id,
                    id,
                )?
                .context("file chooser listener")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee($i),
                LocalGet(0),
                Call(ctor),
                LocalGet($i),
            ]);
        }};
    }
    match k {
        "<init>" => put!("this$0", themed::OWNER, LocalGet(1)),
        "createPropertyChangeListener" => init!(themed::LISTENER, 2),
        "getDirectoryComboBoxAction" => init!(themed::ACTION, 1),
        "getDirectoryComboBox" => {
            c.extend([LocalGet(0), call!(SYNTH, "directoryCombo", spec::COMBO)])
        }
        "propertyChange" => {
            get!("this$0", themed::OWNER);
            c.extend([LocalGet(1), call!(SYNTH, "chooserChanged", dir::CHANGE)]);
        }
        "chooserChanged" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(CHANGE, "getPropertyName", GET_TEXT),
                LocalSet(2),
            ]);
            for &(key, hook) in themed::HOOKS {
                c.extend([
                    lit!(key),
                    LocalGet(2),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(SYNTH, hook, dir::CHANGE),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(SYNTH, "applyChooserEvent", dir::CHANGE),
            ]);
        }
        "doAncestorChanged" => {
            get!("fileNameTextField", controls::INPUT);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("fileNameTextField", controls::INPUT);
            c.extend([call!("javax/swing/JTextField", "selectAll", "()V"), End]);
        }
        "doMultiSelectionChanged" => {
            c.extend([
                LocalGet(0),
                call!(BASIC, "getFileChooser", GET),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(BASIC, "getFileChooser", GET),
                RefNull(NULL_REF),
                call!(CHOOSER, "setSelectedFiles", SET_FILES),
                End,
            ]);
        }
        name if name.starts_with("do") => {
            if n == SYNTH_IMPL {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(SYNTH, "applyChooserEvent", dir::CHANGE),
                ]);
            }
        }
        "getCancelButton" => get!("cancelButton", controls::APPROVE),
        "installUI" => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(BASIC, k, d),
            LocalGet(1),
            LocalGet(0),
            call!(SYNTH, "createActionMap", controls::MAP),
            Call(l.call(class, &method(UTILS, "replaceUIActionMap", REPLACE), false)?),
        ]),
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            let inherited = if n == SYNTH_IMPL && install {
                SYNTH
            } else {
                BASIC
            };
            if n == SYNTH || !install {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "getModel", dir::GET_MODEL),
                    LocalGet(0),
                    call!(
                        dir::MODEL,
                        if install {
                            "addListDataListener"
                        } else {
                            "removeListDataListener"
                        },
                        "(Ljavax/swing/event/ListDataListener;)V"
                    ),
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), direct!(inherited, k, d)]);
        }
        "installDefaults" if n == SYNTH_IMPL => {
            c.extend([LocalGet(0), LocalGet(1), direct!(SYNTH, k, d)])
        }
        "installDefaults" => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(BASIC, k, d),
            LocalGet(0),
            LocalGet(1),
            direct!(SYNTH, "updateStyle", "(Ljavax/swing/JComponent;)V"),
        ]),
        "applyStyle" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(SYNTH, "getContext", panel_ui::CONTEXT),
                LocalSet(2),
            ]);
            get!("style", sy::STYLE_REF);
            c.push(LocalSet(3));
            for (prefix, icons) in [
                ("FileView", def::VIEW_ICONS),
                ("FileChooser", def::BUTTON_ICONS),
            ] {
                for &icon in icons {
                    c.extend([LocalGet(0),cast(class),LocalGet(3),LocalGet(2),lit!(format!("{prefix}.{icon}")),call!(sy::STYLE,"getIcon","(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;"),store(class,slot(l,class,m,n,icon,def::ICON)?)]);
                }
            }
        }
        "uninstallDefaults" => {
            c.extend([LocalGet(0), LocalGet(1), direct!(BASIC, k, d)]);
            get!("style", sy::STYLE_REF);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(SYNTH, "getContext", panel_ui::CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                End,
            ]);
            put!("style", sy::STYLE_REF, RefNull(NULL_REF));
        }
        "paint" | "paintBorder" | "installIcons" | "clearIconCache" => {}
        "installComponents" if n == SYNTH => {
            locals.push(PAYLOAD);
            for (field, text, action) in [
                (
                    "approveButton",
                    "getApproveButtonText",
                    "getApproveSelectionAction",
                ),
                ("cancelButton", "", "getCancelSelectionAction"),
            ] {
                let button = "javax/swing/JButton";
                let id = l.allocate(class, button)?;
                let ctor = l
                    .construct(class, &method(button, "<init>", SET_TEXT), id, id)?
                    .context("file chooser button")?;
                c.extend([l.new_object(id), LocalTee(2)]);
                if text.is_empty() {
                    get!("cancelButtonText", "Ljava/lang/String;");
                } else {
                    c.extend([LocalGet(0), LocalGet(1), call!(BASIC, text, UI_TEXT)]);
                }
                c.extend([
                    Call(ctor),
                    LocalGet(2),
                    lit!(format!("SynthFileChooser.{field}")),
                    call!(button, "setName", SET_TEXT),
                    LocalGet(2),
                    LocalGet(0),
                    call!(BASIC, action, actions::GET_ACTION),
                    call!(
                        button,
                        "addActionListener",
                        "(Ljava/awt/event/ActionListener;)V"
                    ),
                ]);
                put!(field, controls::APPROVE, LocalGet(2));
            }
        }
        _ => return components::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
