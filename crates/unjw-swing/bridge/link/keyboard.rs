//! Guest references for keyboard listeners, including plain ActionListener objects.
use super::*;
use unjw_swing::action::{ACTION_COMMAND_KEY, NAME, SELECTED_KEY};
use unjw_swing::api::{
    ACTION_API, UTILITIES,
    component::{COMPONENT, SWITCH, TEXT},
    keyboard::*,
    maps::*,
};
const EMPTY: BlockType = BlockType::Empty;
const EVENT: &str = "java/awt/event/KeyEvent";
const OBJECT: &str = "java/lang/Object";
const STRING: &str = "java/lang/String";
pub(super) fn standin<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let listener = slot(l, class, m, STANDIN, "actionListener", LISTENER_TYPE)?;
    let command = slot(l, class, m, STANDIN, "command", TEXT)?;
    let action = l.classes.load(ACTION_API)?;
    macro_rules! delegate {
        ($name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method(ACTION_API, $name, $desc), true)?
                    .0,
            )
        };
    }
    match m.name.as_str() {
        "isEnabled" => {
            field(class, listener, 0, &mut c);
            c.extend([RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            field(class, listener, 0, &mut c);
            l.type_test(action, &mut c);
            c.push(If(BlockType::Result(ValType::I32)));
            field(class, listener, 0, &mut c);
            c.extend([delegate!("isEnabled", "()Z"), Else, I32Const(1), End]);
        }
        "getValue" => {
            let equals = l
                .virtual_call(
                    class,
                    &method(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    false,
                )?
                .0;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                Call(
                    l.string_literal(&ACTION_COMMAND_KEY.encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                Call(equals),
                If(EMPTY),
            ]);
            field(class, command, 0, &mut c);
            c.extend([Return, End]);
            field(class, listener, 0, &mut c);
            l.type_test(action, &mut c);
            c.push(If(EMPTY));
            field(class, listener, 0, &mut c);
            c.extend([
                LocalGet(1),
                delegate!("getValue", VALUE),
                Return,
                End,
                LocalGet(1),
                Call(l.string_literal(&NAME.encode_utf16().collect::<Vec<_>>()).1),
                Call(equals),
                If(EMPTY),
                Call(
                    l.string_literal(&"ActionStandin".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "actionPerformed" => {
            field(class, listener, 0, &mut c);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            field(class, listener, 0, &mut c);
            c.extend([
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method(ACTION_LISTENER, "actionPerformed", ACTION_DESC),
                        true,
                    )?
                    .0,
                ),
                End,
            ]);
        }
        // The original wrapper is immutable and publishes no property changes.
        "putValue"
        | "setEnabled"
        | "addPropertyChangeListener"
        | "removePropertyChangeListener" => {}
        _ => bail!("unexpected action adapter {m:?}"),
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}

pub(super) fn register<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    if m.descriptor != REGISTER {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            RefNull(NULL_REF),
            LocalGet(2),
            LocalGet(3),
            invoke!(COMPONENT, "registerKeyboardAction", REGISTER),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    let id = l.allocate(class, STANDIN)?;
    let listener = slot(l, class, m, STANDIN, "actionListener", LISTENER_TYPE)?;
    let command = slot(l, class, m, STANDIN, "command", TEXT)?;
    c.extend([
        LocalGet(0),
        LocalGet(4),
        invoke!(COMPONENT, "getInputMap", "(I)Ljavax/swing/InputMap;"),
        LocalTee(5),
        RefIsNull,
        If(EMPTY),
        Return,
        End,
        LocalGet(0),
        invoke!(COMPONENT, "getActionMap", "()Ljavax/swing/ActionMap;"),
        LocalSet(6),
        l.new_object(id),
        LocalTee(7),
        cast(id),
        LocalGet(1),
        store(id, listener),
        LocalGet(7),
        cast(id),
        LocalGet(2),
        store(id, command),
        LocalGet(5),
        LocalGet(3),
        LocalGet(7),
        invoke!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
        LocalGet(6),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(6),
        LocalGet(7),
        LocalGet(7),
        invoke!(
            ACTION_MAP,
            "put",
            "(Ljava/lang/Object;Ljavax/swing/Action;)V"
        ),
        End,
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 3], c))
}

pub(super) fn process<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    c.extend([LocalGet(3), I32Const(2), I32GtU, If(EMPTY)]);
    throw(Builtin::IllegalArgumentException, l, &mut c);
    c.push(End);
    for (i, (key, ty, owner)) in MAP_FIELDS.into_iter().enumerate() {
        if owner != ACTION_MAP {
            c.extend([LocalGet(3), I32Const(i as i32), I32Eq, If(EMPTY)]);
        }
        field(class, slot(l, class, m, COMPONENT, key, ty)?, 0, &mut c);
        c.extend([
            LocalTee(if owner == ACTION_MAP { 6 } else { 5 }),
            RefIsNull,
            If(EMPTY),
            I32Const(0),
            Return,
            End,
        ]);
        if owner != ACTION_MAP {
            c.push(End);
        }
    }
    c.extend([
        LocalGet(0),
        invoke!(COMPONENT, "isEnabled", "()Z"),
        I32Eqz,
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(5),
        LocalGet(1),
        invoke!(INPUT, "get", "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"),
        LocalTee(5),
        RefIsNull,
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(6),
        LocalGet(5),
        invoke!(
            ACTION_MAP,
            "get",
            "(Ljava/lang/Object;)Ljavax/swing/Action;"
        ),
        LocalTee(5),
        RefIsNull,
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(5),
        LocalGet(1),
        LocalGet(2),
        LocalGet(0),
        LocalGet(2),
        invoke!(EVENT, "getModifiers", "()I"),
        Call(l.call(class, &method(UTILITIES, "notifyAction", NOTIFY), false)?),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 2], c))
}

pub(super) fn notification<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $name, $desc),
                    matches!($owner, ACTION_API | ACTION_LISTENER),
                )?
                .0,
            )
        };
    }
    macro_rules! literal {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match m.name.as_str() {
        "notifyAction" => {
            c.extend([
                LocalGet(0),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STANDIN)?)),
                RefFunc(
                    l.virtual_call(
                        class,
                        &method(ACTION_API, "accept", "(Ljava/lang/Object;)Z"),
                        true,
                    )?
                    .0,
                ),
            ]);
            for (key, desc) in CALLBACKS {
                c.push(RefFunc(l.call(
                    class,
                    &method(UTILITIES, key, desc),
                    false,
                )?));
            }
            c.push(Call(l.import(Import::SwingNotifyAction)));
        }
        "commandString" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                literal!(ACTION_COMMAND_KEY),
                invoke!(ACTION_API, "getValue", VALUE),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                invoke!(OBJECT, "toString", "()Ljava/lang/String;"),
            ]);
        }
        "characterString" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                invoke!(EVENT, "getKeyChar", "()C"),
                LocalTee(1),
                I32Const(65535),
                I32Eq,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(STRING, "valueOf", "(C)Ljava/lang/String;"),
                    false,
                )?),
            ]);
        }
        "performAction" => {
            locals.push(PAYLOAD);
            let event = "java/awt/event/ActionEvent";
            let id = l.allocate(class, event)?;
            let init = l
                .construct(
                    class,
                    &method(
                        event,
                        "<init>",
                        "(Ljava/lang/Object;ILjava/lang/String;JI)V",
                    ),
                    id,
                    id,
                )?
                .context("action event")?;
            c.extend([
                l.new_object(id),
                LocalTee(5),
                LocalGet(1),
                I32Const(1001),
                LocalGet(2),
                LocalGet(3),
                invoke!(EVENT, "getWhen", "()J"),
                LocalGet(4),
                Call(init),
                LocalGet(0),
                LocalGet(5),
                invoke!(ACTION_LISTENER, "actionPerformed", ACTION_DESC),
            ]);
        }
        "toggleSource" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                invoke!(EVENT, "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                If(EMPTY),
                LocalGet(0),
                literal!(SELECTED_KEY),
                invoke!(ACTION_API, "getValue", VALUE),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(2),
                invoke!(SWITCH, "isSelected", "()Z"),
                I32Eqz,
                invoke!(SWITCH, "setSelected", "(Z)V"),
                End,
                End,
            ]);
        }
        _ => bail!("unexpected notification callback {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn route<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.name == "isSwingComponent" {
        return Ok(Body::new(
            vec![],
            vec![
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                End,
            ],
        ));
    }
    macro_rules! event {
        ($key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method(EVENT, $key, $desc), false)?.0)
        };
    }
    let mut c = vec![
        LocalGet(0),
        RefIsNull,
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(0),
        event!("isConsumed", "()Z"),
        If(EMPTY),
        I32Const(0),
        Return,
        End,
        LocalGet(0),
        event!("getComponent", "()Ljava/awt/Component;"),
    ];
    route_from_component(l, class, 0, 1, &mut c)?;
    c.push(End);
    Ok(Body::new(vec![ValType::I32, PAYLOAD, PAYLOAD], c))
}

fn route_from_component<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    event: u32,
    id: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use unjw_swing::api::{
        action::STROKE,
        root::{MENU, ROUTE_MENUS},
    };
    c.push(LocalTee(id + 1));
    macro_rules! event {
        ($key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method(EVENT, $key, $desc), false)?.0)
        };
    }
    c.extend([
        LocalGet(event),
        LocalGet(event),
        event!("getID", "()I"),
        LocalTee(id),
        I32Const(401),
        I32Eq,
        LocalGet(id),
        I32Const(400),
        I32Eq,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(event),
        event!("getKeyChar", "()C"),
        Call(l.call(
            class,
            &method(STROKE, "getKeyStroke", "(C)Ljavax/swing/KeyStroke;"),
            false,
        )?),
        Else,
        LocalGet(event),
        Call(l.call(
            class,
            &method(
                STROKE,
                "getKeyStrokeForEvent",
                "(Ljava/awt/event/KeyEvent;)Ljavax/swing/KeyStroke;",
            ),
            false,
        )?),
        End,
        LocalTee(id + 2),
        RefFunc(l.call(
            class,
            &method(UTILITIES, "isSwingComponent", CHECK_COMPONENT),
            false,
        )?),
        RefFunc(
            l.virtual_call(
                class,
                &method("java/awt/Component", "getParent", "()Ljava/awt/Container;"),
                false,
            )?
            .0,
        ),
        RefFunc(
            l.virtual_call(
                class,
                &method(COMPONENT, "processKeyBinding", BINDING),
                false,
            )?
            .0,
        ),
        Call(l.import(Import::SwingRouteKey)),
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(id + 1),
        LocalGet(event),
        LocalGet(id + 2),
        LocalGet(id),
        I32Const(401),
        I32Eq,
        Call(l.call(class, &method(MENU, "routeMenus", ROUTE_MENUS), false)?),
        End,
    ]);
    Ok(())
}
pub(super) fn dispatch<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use unjw_swing::api::combo::{BOX, EDITOR};
    let mut c = vec![];
    let mut locals = vec![];
    if !KEY_CALLBACKS.iter().any(|(k, _)| *k == m.name) {
        nonnull(0, l, &mut c);
    }
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == EDITOR)?
                    .0,
            )
        };
    }
    match (m.class.as_str(), m.name.as_str()) {
        (COMPONENT, "processComponentKeyEvent") => {}
        (COMPONENT, "readPressedKeys" | "writePressedKeys") => {
            let pressed = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: COMPONENT.into(),
                        name: "pressedKeys".into(),
                        descriptor: "[I".into(),
                    },
                    true,
                    true,
                )?
                .index;
            if m.name == "writePressedKeys" {
                c.extend([LocalGet(0), GlobalSet(pressed)]);
            } else {
                let ints = l.classes.load("[I")?;
                c.extend([
                    GlobalGet(pressed),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(0),
                    l.new_array(ints),
                    GlobalSet(pressed),
                    End,
                    GlobalGet(pressed),
                ]);
            }
        }
        (COMPONENT, "routeComponentKey") => {
            locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
            c.push(LocalGet(0));
            route_from_component(l, class, 1, 2, &mut c)?;
        }
        (COMPONENT, "processKeyEvent") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefFunc(
                    l.special_call(
                        class,
                        &method("java/awt/Container", "processKeyEvent", KEY_EVENT),
                        false,
                    )?
                    .0,
                ),
            ]);
            for (target, key, desc) in [
                (EVENT, "isConsumed", "()Z"),
                (COMPONENT, "processComponentKeyEvent", KEY_EVENT),
                (EVENT, "getID", "()I"),
                (EVENT, "getKeyCode", "()I"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(target, key, desc), false)?.0,
                ));
            }
            for (key, desc) in KEY_CALLBACKS {
                c.push(RefFunc(l.call(
                    class,
                    &method(COMPONENT, key, desc),
                    false,
                )?));
            }
            c.extend([
                RefFunc(
                    l.virtual_call(class, &method(EVENT, "consume", "()V"), false)?
                        .0,
                ),
                Call(l.import(Import::SwingKeyEvent)),
            ]);
        }
        (BOX, "processKeyEvent") => {
            c.extend([
                LocalGet(1),
                invoke!(EVENT, "getKeyCode", "()I"),
                I32Const(9),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                invoke!(BOX, "hidePopup", "()V"),
                End,
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "processKeyEvent", KEY_EVENT),
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        (BOX, "processKeyBinding") => {
            locals.push(PAYLOAD);
            let property = l
                .string_literal(
                    &"JComboBox.isTableCellEditor"
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                )
                .1;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "processKeyBinding", BINDING),
                        false,
                    )?
                    .0,
                ),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(0),
                invoke!(BOX, "isEditable", "()Z"),
                I32Eqz,
                LocalGet(3),
                I32Or,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                invoke!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                LocalGet(0),
                Call(property),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                invoke!("java/lang/Boolean", "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                invoke!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                invoke!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;"),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(5),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                LocalGet(4),
                invoke!(COMPONENT, "processKeyBinding", BINDING),
                Else,
                I32Const(0),
                End,
            ]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
