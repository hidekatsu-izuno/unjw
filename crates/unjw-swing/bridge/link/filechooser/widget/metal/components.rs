//! Metal file chooser controls. All files, models, listeners and renderers
//! are guest objects and retain their identity across property changes.
use super::*;
use unjw_swing::api::{
    component::PUSH,
    filechooser::widget::{actions, defaults as def, directory as dir, metal::components as s},
    maps,
    text::INPUT,
};
mod events;
use unjw_swing::api::filechooser::widget::pane;
const GET: &str = "()Ljavax/swing/JFileChooser;";
const PANEL: &str = "javax/swing/JPanel";
const CONTAINER: &str = "java/awt/Container";
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const LISTENER: &str = "(Ljava/awt/event/ActionListener;)V";
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
const MAP_UI: &str = "javax/swing/plaf/ActionMapUIResource";
const REPLACE: &str = "(Ljavax/swing/JComponent;Ljavax/swing/ActionMap;)V";
const UTILS: &str = "javax/swing/SwingUtilities";
const DIM: &str = "java/awt/Dimension";
const OBJ: BlockType = BlockType::Result(PAYLOAD);
const I: BlockType = BlockType::Result(INT);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let synth = matches!(n, SYNTH | SYNTH_IMPL);
    let factories: &[(&str, &str, &str)] = if synth {
        &themed::FACTORIES
    } else {
        &spec::FACTORIES
    };
    let filter_type = if synth {
        themed::FILTER_REF
    } else {
        s::FIELDS[5].1
    };
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == "java/awt/LayoutManager")?
                    .0,
            )
        };
    }
    macro_rules! direct {
        () => {
            Call(l.special_call(class, &method(BASIC, k, d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($field:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $field, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($field:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $field, $ty)?),
            ])
        };
    }
    macro_rules! init {($t:expr,$desc:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$desc),id,id)?.context("chooser component")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    macro_rules! own {
        ($key:expr,$desc:expr) => {
            c.extend([LocalGet(0), call!(n, $key, $desc)])
        };
    }
    macro_rules! add {
        ($parent:expr,$child:expr) => {
            c.extend([
                LocalGet($parent),
                LocalGet($child),
                call!(CONTAINER, "add", ADD),
                Drop,
            ])
        };
    }
    macro_rules! act {
        ($component:expr,$ty:expr,$action:expr) => {
            c.extend([
                LocalGet($component),
                LocalGet(0),
                call!(BASIC, $action, actions::GET_ACTION),
                call!($ty, "addActionListener", LISTENER),
            ])
        };
    }
    match k {
        "<init>" => {
            put!("this$0", spec::OWNER, LocalGet(1));
        }
        "propertyChange" => {
            get!("this$0", spec::OWNER);
            c.extend([LocalGet(1), call!(METAL, "chooserChanged", dir::CHANGE)]);
        }
        "createPropertyChangeListener" => {
            locals.push(PAYLOAD);
            init!(s::LISTENER, spec::INIT, 2, LocalGet(0));
            c.push(LocalGet(2));
        }
        "installUI" | "installStrings" | "createListSelectionListener" => {
            c.extend([LocalGet(0), LocalGet(1), direct!()])
        }
        "uninstallUI" => {
            get!("filePane", pane::OWNER);
            c.extend([RefIsNull, I32Eqz, If(E), LocalGet(1)]);
            get!("filePane", pane::OWNER);
            c.push(call!(CHOOSER, "removePropertyChangeListener", PROP));
            get!("filePane", pane::OWNER);
            c.extend([call!(pane::PANE, "uninstallUI", "()V"), End]);
            put!("filePane", pane::OWNER, RefNull(NULL_REF));
            c.push(LocalGet(1));
            get!("filterComboBoxModel", filter_type);
            c.push(call!(CHOOSER, "removePropertyChangeListener", PROP));
            for (field, ty, component, action) in [
                ("cancelButton", s::APPROVE, PUSH, "getCancelSelectionAction"),
                (
                    "approveButton",
                    s::APPROVE,
                    PUSH,
                    "getApproveSelectionAction",
                ),
                (
                    "fileNameTextField",
                    s::INPUT,
                    INPUT,
                    "getApproveSelectionAction",
                ),
            ] {
                get!(field, ty);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                get!(field, ty);
                c.extend([
                    LocalGet(0),
                    call!(BASIC, action, actions::GET_ACTION),
                    call!(component, "removeActionListener", LISTENER),
                    End,
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), direct!()]);
        }
        "installComponents" => {
            // 2 layout, 3 top, 4 directory combo, 5 bottom, 6 input, 7 filter model,
            // 8 filter combo, 9 button panel, 10 approve, 11 cancel, 12 view, 13 accessory.
            locals.extend([PAYLOAD; 12]);
            init!(
                "java/awt/BorderLayout",
                "(II)V",
                2,
                I32Const(0),
                I32Const(11)
            );
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(CONTAINER, "setLayout", "(Ljava/awt/LayoutManager;)V"),
            ]);
            init!(PANEL, "()V", 3);
            own!("directoryCombo", spec::COMBO);
            c.push(LocalSet(4));
            if synth {
                c.extend([
                    LocalGet(4),
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, factories[3].0, factories[3].2),
                    call!(
                        combo::BOX,
                        "setRenderer",
                        "(Ljavax/swing/ListCellRenderer;)V"
                    ),
                    LocalGet(4),
                    LocalGet(0),
                    call!(n, "getDirectoryComboBoxAction", actions::GET_ACTION),
                    call!(combo::BOX, "addActionListener", LISTENER),
                ]);
            } else {
                init!(spec::ACTION, spec::INIT, 13, LocalGet(0));
                c.extend([
                    LocalGet(4),
                    LocalGet(13),
                    call!(combo::BOX, "addActionListener", LISTENER),
                ]);
            }
            add!(3, 4);
            own!("getBottomPanel", s::PANEL);
            c.push(LocalSet(5));
            init!(INPUT, "(I)V", 6, I32Const(35));
            put!("fileNameTextField", s::INPUT, LocalGet(6));
            act!(6, INPUT, "getApproveSelectionAction");
            add!(5, 6);
            own!(factories[1].0, factories[1].2);
            c.push(LocalSet(7));
            put!("filterComboBoxModel", filter_type, LocalGet(7));
            c.extend([
                LocalGet(1),
                LocalGet(7),
                call!(CHOOSER, "addPropertyChangeListener", PROP),
            ]);
            init!(combo::BOX, "(Ljavax/swing/ComboBoxModel;)V", 8, LocalGet(7));
            if synth {
                put!("filterComboBox", combo::BOX_TYPE, LocalGet(8));
            }
            c.extend([
                LocalGet(8),
                LocalGet(0),
                call!(n, factories[2].0, factories[2].2),
                call!(
                    combo::BOX,
                    "setRenderer",
                    "(Ljavax/swing/ListCellRenderer;)V"
                ),
            ]);
            c.extend([
                LocalGet(8),
                Call(l.call(
                    class,
                    &method(pane::PANE, "installFilterKeys", pane::FILTER_KEYS),
                    false,
                )?),
            ]);
            add!(5, 8);
            own!("getButtonPanel", s::PANEL);
            c.push(LocalSet(9));
            init!(PUSH, "()V", 10);
            put!("approveButton", s::APPROVE, LocalGet(10));
            act!(10, PUSH, "getApproveSelectionAction");
            add!(9, 10);
            init!(PUSH, SET_TEXT, 11, lit!("Cancel"));
            put!("cancelButton", s::APPROVE, LocalGet(11));
            act!(11, PUSH, "getCancelSelectionAction");
            add!(9, 11);
            if synth {
                for (id, key) in [
                    (10, "SynthFileChooser.approveButton"),
                    (11, "SynthFileChooser.cancelButton"),
                ] {
                    c.extend([LocalGet(id), lit!(key), call!(PUSH, "setName", SET_TEXT)]);
                }
            }
            own!("refreshApproval", "()V");
            c.extend([
                LocalGet(1),
                call!(CHOOSER, "getControlButtonsAreShown", "()Z"),
                If(E),
                LocalGet(0),
                call!(n, "addControlButtons", "()V"),
                End,
            ]);
            init!(
                if synth {
                    pane::SYNTH_ACCESS
                } else {
                    pane::METAL_ACCESS
                },
                if synth { themed::INIT } else { spec::INIT },
                13,
                LocalGet(0)
            );
            init!(pane::PANE, pane::INIT, 12, LocalGet(13));
            put!("filePane", pane::OWNER, LocalGet(12));
            c.extend([
                LocalGet(1),
                LocalGet(12),
                call!(CHOOSER, "addPropertyChangeListener", PROP),
                LocalGet(12),
                I32Const(0),
                call!(pane::PANE, "setViewType", "(I)V"),
                LocalGet(0),
                call!(BASIC, "getAccessoryPanel", s::PANEL),
                LocalSet(13),
            ]);
            for (side, i) in [("North", 3), ("Center", 12), ("East", 13), ("South", 5)] {
                c.extend([
                    LocalGet(1),
                    LocalGet(i),
                    lit!(side),
                    call!(
                        CONTAINER,
                        "add",
                        "(Ljava/awt/Component;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(CHOOSER, "getSelectedFile", GET_FILE),
                call!(n, "fileNameString", FILE_TEXT),
                LocalSet(2),
                LocalGet(0),
                LocalGet(2),
                call!(BASIC, "setFileName", SET_TEXT),
            ]);
        }
        "uninstallComponents" => {
            c.extend([LocalGet(1), call!(CONTAINER, "removeAll", "()V")]);
            for &(field, ty) in s::FIELDS {
                put!(
                    field,
                    if field == "filterComboBoxModel" {
                        filter_type
                    } else {
                        ty
                    },
                    RefNull(NULL_REF)
                );
            }
            put!("directoryComboBox", combo::BOX_TYPE, RefNull(NULL_REF));
            if synth {
                put!("filterComboBox", combo::BOX_TYPE, RefNull(NULL_REF));
            }
        }
        "getButtonPanel" | "getBottomPanel" => {
            let f = if k == "getButtonPanel" {
                "buttonPanel"
            } else {
                "bottomPanel"
            };
            locals.push(PAYLOAD);
            get!(f, def::PANEL);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            init!(PANEL, "()V", 1);
            put!(f, def::PANEL, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "addControlButtons" | "removeControlButtons" => {
            own!("getBottomPanel", s::PANEL);
            own!("getButtonPanel", s::PANEL);
            if k == "addControlButtons" {
                c.extend([call!(CONTAINER, "add", ADD), Drop]);
            } else {
                c.push(call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"));
            }
        }
        "getApproveButton" => get!("approveButton", s::APPROVE),
        "getFileName" => {
            locals.push(PAYLOAD);
            get!("fileNameTextField", s::INPUT);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(OBJ),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                call!(INPUT, "getText", GET_TEXT),
                End,
            ]);
        }
        "setFileName" => {
            locals.push(PAYLOAD);
            get!("fileNameTextField", s::INPUT);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(INPUT, "setText", SET_TEXT),
                End,
            ]);
        }
        "getDirectoryName" => c.push(RefNull(NULL_REF)),
        "setDirectoryName" => {}
        "getActionMap" => own!("createActionMap", s::MAP),
        "createActionMap" => {
            locals.push(PAYLOAD);
            init!(MAP_UI, "()V", 1);
            if synth {
                c.extend([
                    LocalGet(1),
                    lit!("fileNameCompletion"),
                    LocalGet(0),
                    call!(SYNTH, "getFileNameCompletionAction", actions::GET_ACTION),
                    call!(
                        maps::ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            c.push(LocalGet(1));
            get!("filePane", pane::OWNER);
            c.extend([
                call!(pane::PANE, "getActions", pane::GET_ACTIONS),
                Call(l.call(
                    class,
                    &method(pane::PANE, "addActionsToMap", pane::ADD_ACTIONS),
                    false,
                )?),
            ]);
            c.push(LocalGet(1));
        }
        "installListeners" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(),
                LocalGet(1),
                LocalGet(0),
                call!(n, "getActionMap", s::MAP),
                Call(l.call(class, &method(UTILS, "replaceUIActionMap", REPLACE), false)?),
            ]);
        }
        "createList" | "createDetailsView" => {
            get!("filePane", pane::OWNER);
            c.push(call!(pane::PANE, k, pane::PANEL));
        }
        "ensureFileIsVisible" => {
            get!("filePane", pane::OWNER);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("filePane", pane::OWNER);
            c.extend([LocalGet(1), LocalGet(2), call!(pane::PANE, k, d), End]);
        }
        "getMinimumSize" | "getMaximumSize" | "getPreferredSize" => {
            locals.extend([PAYLOAD, PAYLOAD, INT, INT]);
            let max = k == "getMaximumSize";
            c.extend([
                I32Const(if max { i32::MAX } else { 500 }),
                LocalSet(4),
                I32Const(if max { i32::MAX } else { 326 }),
                LocalSet(5),
            ]);
            if k == "getPreferredSize" {
                c.extend([
                    LocalGet(1),
                    call!(CONTAINER, "getLayout", "()Ljava/awt/LayoutManager;"),
                    LocalGet(1),
                    call!(
                        "java/awt/LayoutManager",
                        "preferredLayoutSize",
                        "(Ljava/awt/Container;)Ljava/awt/Dimension;"
                    ),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                let dim = l.classes.load(DIM)?;
                for (key, i) in [("width", 4), ("height", 5)] {
                    let f = read_slot(l, class, m, DIM, key, "I")?;
                    field(dim, f, 2, &mut c);
                    c.extend([LocalGet(i), I32GtS, If(E)]);
                    field(dim, f, 2, &mut c);
                    c.extend([LocalSet(i), End]);
                }
                c.push(End);
            }
            init!(DIM, "(II)V", 3, LocalGet(4), LocalGet(5));
            c.push(LocalGet(3));
        }
        _ => return events::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
