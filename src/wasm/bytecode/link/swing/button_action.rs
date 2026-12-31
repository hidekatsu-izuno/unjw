//! Java references and virtual method handles for button Action bindings.
use super::*;
use crate::java::classfile::swing::{ACTION_API, column::PROPERTY_CALLBACK, component::*};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let key = m.name.as_str();
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! handles {
        ($items:expr) => {
            for (ty, name, desc) in $items {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, name, desc), ty == ACTION_API)?
                        .0,
                ));
            }
        };
    }
    use crate::java::classfile::swing::combo;
    use crate::java::classfile::swing::text::INPUT;
    let (owner, relay, descriptor) = match m.class.as_str() {
        combo::RELAY | combo::BOX => (combo::BOX, combo::RELAY, "Ljavax/swing/JComboBox;"),
        FIELD_RELAY | INPUT => (INPUT, FIELD_RELAY, "Ljavax/swing/JTextField;"),
        _ => (
            ABSTRACT_BUTTON,
            ACTION_RELAY,
            "Ljavax/swing/AbstractButton;",
        ),
    };
    match key {
        "getAction" => field(
            class,
            slot(l, class, m, owner, "action", ACTION_TYPE)?,
            0,
            &mut c,
        ),
        "getHideActionText" => field(
            class,
            slot(l, class, m, owner, "hideActionText", "Z")?,
            0,
            &mut c,
        ),
        "setHideActionText" => {
            let hide = slot(l, class, m, owner, "hideActionText", "Z")?;
            locals.push(PAYLOAD);
            field(class, hide, 0, &mut c);
            c.extend([
                LocalGet(1),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, hide),
                LocalGet(0),
                invoke!(owner, "getAction", "()Ljavax/swing/Action;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                invoke!(owner, "refreshActionText", SET_ACTION),
                End,
                LocalGet(0),
                Call(
                    l.string_literal(&"hideActionText".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(1),
                I32Eqz,
                LocalGet(1),
                invoke!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                End,
            ]);
        }
        "createActionPropertyChangeListener" => {
            let ty = l.allocate(class, relay)?;
            let button = slot(l, ty, m, relay, "button", descriptor)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                cast(ty),
                LocalGet(0),
                store(ty, button),
                LocalGet(2),
            ]);
        }
        "propertyChange" => {
            let button = slot(l, class, m, relay, "button", descriptor)?;
            field(class, button, 0, &mut c);
            field(class, button, 0, &mut c);
            c.extend([
                invoke!(owner, "getAction", "()Ljavax/swing/Action;"),
                LocalGet(1),
                invoke!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                invoke!(owner, "actionPropertyChanged", ACTION_CHANGED),
            ]);
        }
        "setAction" => {
            let action = slot(l, class, m, owner, "action", ACTION_TYPE)?;
            let listener = slot(
                l,
                class,
                m,
                owner,
                "actionPropertyChangeListener",
                "Ljava/beans/PropertyChangeListener;",
            )?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(action as i32),
                I32Const(listener as i32),
                Call(
                    l.string_literal(&"action".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
            ]);
            handles!([
                ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                (
                    owner,
                    "removeActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ),
                (
                    ACTION_API,
                    "removePropertyChangeListener",
                    PROPERTY_CALLBACK
                ),
                (owner, "configurePropertiesFromAction", SET_ACTION),
                (
                    owner,
                    "getActionListeners",
                    "()[Ljava/awt/event/ActionListener;"
                ),
                (
                    owner,
                    "addActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ),
                (owner, "createActionPropertyChangeListener", MAKE_RELAY),
                (ACTION_API, "addPropertyChangeListener", PROPERTY_CALLBACK),
                (
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                )
            ]);
            c.push(Call(l.import(Import::SwingButtonAction)));
        }
        "removeActionListener" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                invoke!(owner, "getAction", "()Ljavax/swing/Action;"),
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                RefNull(NULL_REF),
                invoke!(owner, "setAction", SET_ACTION),
                Return,
                End,
                End,
            ]);
            return super::event_dispatch::bind(
                l,
                class,
                m,
                c,
                COMPONENT,
                "java/awt/event/ActionListener",
                "java/awt/event/ActionEvent",
                false,
                None,
            );
        }
        "configurePropertiesFromAction" | "actionPropertyChanged" if owner != ABSTRACT_BUTTON => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                if key == "actionPropertyChanged" {
                    LocalGet(2)
                } else {
                    RefNull(NULL_REF)
                },
            ]);
            for name in unjw_swing::bindings::COMMAND_KEYS {
                c.push(Call(
                    l.string_literal(&name.encode_utf16().collect::<Vec<_>>()).1,
                ));
            }
            handles!([
                (ACTION_API, "isEnabled", "()Z"),
                (
                    ACTION_API,
                    "getValue",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                (owner, "setEnabled", "(Z)V"),
                (COMPONENT, "setToolTipText", "(Ljava/lang/String;)V"),
                (owner, "setActionCommand", "(Ljava/lang/String;)V")
            ]);
            c.push(Call(l.import(Import::SwingCommandConfigure)));
        }
        _ => {
            use unjw_swing::bindings::BUTTON_KEYS;
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let change = key == "actionPropertyChanged";
            let args = if change { 3 } else { 2 };
            locals.push(PAYLOAD);
            c.extend([
                I32Const(BUTTON_KEYS.len() as i32 + 3),
                l.new_array(array),
                LocalSet(args),
            ]);
            for (i, value) in BUTTON_KEYS
                .iter()
                .map(|key| Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1))
                .chain([
                    LocalGet(0),
                    LocalGet(1),
                    if change {
                        LocalGet(2)
                    } else {
                        RefNull(NULL_REF)
                    },
                ])
                .enumerate()
            {
                c.extend([
                    LocalGet(args),
                    cast(array),
                    I32Const(i as i32),
                    value,
                    ArraySet(array),
                ]);
            }
            c.extend([
                LocalGet(args),
                cast(array),
                I32Const(if key == "refreshActionText" { 4 } else { 0 }),
            ]);
            for (ty, bit) in [
                (SWITCH, 1),
                (RADIO, 2),
                (CHECK, 2),
                (MENU_ITEM, 8),
                (CHECK_ITEM, 1),
                (RADIO_ITEM, 1),
            ] {
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                    I32Const(bit),
                    I32Mul,
                    I32Or,
                ]);
            }
            handles!([
                (
                    ACTION_API,
                    "getValue",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                (ACTION_API, "isEnabled", "()Z"),
                ("java/lang/Integer", "intValue", "()I"),
                ("java/lang/Boolean", "booleanValue", "()Z"),
                (ABSTRACT_BUTTON, "getHideActionText", "()Z"),
                (ABSTRACT_BUTTON, "getText", "()Ljava/lang/String;"),
                ("java/lang/String", "length", "()I"),
                (ABSTRACT_BUTTON, "setText", "(Ljava/lang/String;)V"),
                (COMPONENT, "setToolTipText", "(Ljava/lang/String;)V"),
                (ABSTRACT_BUTTON, "setIcon", "(Ljavax/swing/Icon;)V"),
                (ABSTRACT_BUTTON, "setActionCommand", "(Ljava/lang/String;)V"),
                (ABSTRACT_BUTTON, "setMnemonic", "(I)V"),
                (ABSTRACT_BUTTON, "setEnabled", "(Z)V"),
                (ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                (ABSTRACT_BUTTON, "setDisplayedMnemonicIndex", "(I)V")
            ]);
            c.push(Call(l.import(Import::SwingButtonConfigure)));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
