//! Non-visual component properties and button-model communication. The model
//! has its own listeners, so direct model changes also reach the component.
use super::*;
use crate::java::classfile::swing::component::*;
const EMPTY: BlockType = BlockType::Empty;
const MAP: &str = "java/util/HashMap";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut locals = vec![];
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == BUTTON_API)?
                    .0,
            )
        };
    }
    macro_rules! set {
        ($owner:expr,$key:expr,$ty:expr,$value:expr) => {{
            let index = slot(l, class, m, $owner, $key, $ty)?;
            c.extend([LocalGet(0), cast(class), $value, store(class, index)]);
        }};
    }
    if owner == RELAY {
        let target = slot(l, class, m, RELAY, "button", "Ljavax/swing/AbstractButton;")?;
        locals.extend([PAYLOAD, PAYLOAD]);
        field(class, target, 0, &mut c);
        c.push(LocalSet(2));
        match key {
            "stateChanged" => c.extend([
                LocalGet(2),
                invoke!(ABSTRACT_BUTTON, "fireStateChanged", "()V"),
            ]),
            "itemStateChanged" => {
                let event = "java/awt/event/ItemEvent";
                let id = l.allocate(class, event)?;
                let init = l
                    .construct(
                        class,
                        &method(
                            event,
                            "<init>",
                            "(Ljava/awt/ItemSelectable;ILjava/lang/Object;I)V",
                        ),
                        id,
                        id,
                    )?
                    .context("button item")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(3),
                    LocalGet(2),
                    I32Const(701),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(event, "getStateChange", "()I"),
                    Call(init),
                    LocalGet(2),
                    LocalGet(3),
                    invoke!(ABSTRACT_BUTTON, "fireItemStateChanged", ITEM_DESC),
                ]);
            }
            _ => {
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
                    .context("button action")?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    invoke!(event, "getActionCommand", "()Ljava/lang/String;"),
                    LocalTee(4),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(2),
                    invoke!(ABSTRACT_BUTTON, "getActionCommand", "()Ljava/lang/String;"),
                    LocalSet(4),
                    End,
                    l.new_object(id),
                    LocalTee(3),
                    LocalGet(2),
                    I32Const(1001),
                    LocalGet(4),
                    LocalGet(1),
                    invoke!(event, "getWhen", "()J"),
                    LocalGet(1),
                    invoke!(event, "getModifiers", "()I"),
                    Call(init),
                    LocalGet(2),
                    LocalGet(3),
                    invoke!(ABSTRACT_BUTTON, "fireActionPerformed", ACTION_DESC),
                ]);
            }
        }
    } else if key == "<init>" {
        let parent = base(owner);
        let id = l.classes.load(parent)?;
        if let Some(init) = l.construct(class, &method(parent, "<init>", "()V"), id, class)? {
            c.extend([LocalGet(0), Call(init)]);
        }
        let has_text = m.descriptor.contains(TEXT);
        let has_icon = m.descriptor.contains(ICON_TYPE);
        if owner != COMPONENT && !matches!(owner, CHECK | RADIO) {
            let base = if owner == LABEL {
                LABEL
            } else {
                ABSTRACT_BUTTON
            };
            for (field, value) in [
                ("IconTextGap", 4),
                ("HorizontalTextPosition", 11),
                (
                    "HorizontalAlignment",
                    if owner == LABEL && !has_icon { 10 } else { 0 },
                ),
            ] {
                set!(base, field, "I", I32Const(value));
            }
        }
        if !matches!(owner, ABSTRACT_BUTTON | COMPONENT) {
            let base = if owner == LABEL {
                LABEL
            } else {
                ABSTRACT_BUTTON
            };
            if matches!(owner, PUSH | SWITCH) {
                let model = if owner == PUSH { BUTTON } else { TOGGLE };
                let id = l.allocate(class, model)?;
                let init = l
                    .construct(class, &method(model, "<init>", "()V"), id, id)?
                    .context("button model")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(next),
                    Call(init),
                    LocalGet(0),
                    LocalGet(next),
                    invoke!(ABSTRACT_BUTTON, "setModel", SET_MODEL),
                ]);
            }
            if has_text {
                set!(base, "Text", TEXT, LocalGet(1));
            } else if owner == LABEL && next == 1 {
                set!(base, "Text", TEXT, Call(l.string_literal(&[]).1));
            }
            if has_icon {
                set!(base, "Icon", ICON_TYPE, LocalGet(1 + u32::from(has_text)));
            }
            if m.descriptor.ends_with("Z)V") {
                c.extend([
                    LocalGet(0),
                    LocalGet(next - 1),
                    invoke!(ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                ]);
            }
            if m.descriptor.ends_with("I)V") {
                c.extend([
                    LocalGet(0),
                    LocalGet(next - 1),
                    invoke!(LABEL, "setHorizontalAlignment", "(I)V"),
                ]);
            }
            if matches!(owner, CHECK | RADIO) {
                set!(base, "HorizontalAlignment", "I", I32Const(10));
            }
        }
    } else {
        match key {
            "getUI" | "setUI" | "updateUI" => {
                let ui = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?;
                if key == "setUI" {
                    c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, ui)]);
                } else {
                    if key == "getUI" {
                        field(class, ui, 0, &mut c);
                        c.extend([RefIsNull, If(EMPTY)]);
                    }
                    let get = l.call(
                        class,
                        &method(
                            "javax/swing/UIManager",
                            "getUI",
                            "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/ComponentUI;",
                        ),
                        false,
                    )?;
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        Call(get),
                        store(class, ui),
                    ]);
                    if key == "getUI" {
                        c.push(End);
                        field(class, ui, 0, &mut c);
                    }
                }
            }
            "getUIClassID" => {
                let name = match owner {
                    PUSH => "ButtonUI",
                    SWITCH => "ToggleButtonUI",
                    CHECK => "CheckBoxUI",
                    RADIO => "RadioButtonUI",
                    LABEL => "LabelUI",
                    _ => "ComponentUI",
                };
                c.push(Call(
                    l.string_literal(&name.encode_utf16().collect::<Vec<_>>()).1,
                ));
            }
            "getClientProperty" | "putClientProperty" => {
                nonnull(1, l, &mut c);
                let properties = slot(l, class, m, COMPONENT, "properties", "Ljava/util/HashMap;")?;
                locals.push(PAYLOAD);
                field(class, properties, 0, &mut c);
                c.extend([LocalTee(next), RefIsNull, If(EMPTY)]);
                if next == 2 {
                    c.extend([RefNull(NULL_REF), Return]);
                } else {
                    let id = l.allocate(class, MAP)?;
                    let init = l
                        .construct(class, &method(MAP, "<init>", "()V"), id, id)?
                        .context("client properties")?;
                    c.extend([
                        l.new_object(id),
                        LocalTee(next),
                        Call(init),
                        LocalGet(0),
                        cast(class),
                        LocalGet(next),
                        store(class, properties),
                    ]);
                }
                c.push(End);
                if next == 2 {
                    c.extend([
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    ]);
                } else {
                    c.extend([
                        LocalGet(2),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                        Drop,
                        Else,
                        LocalGet(next),
                        LocalGet(1),
                        LocalGet(2),
                        invoke!(
                            MAP,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Drop,
                        End,
                    ]);
                }
            }
            "getModel" | "setModel" => {
                let model = slot(l, class, m, owner, "model", "Ljavax/swing/ButtonModel;")?;
                field(class, model, 0, &mut c);
                if key == "setModel" {
                    locals.extend([PAYLOAD, PAYLOAD]);
                    let relay = slot(
                        l,
                        class,
                        m,
                        owner,
                        "relay",
                        "Ljavax/swing/UnjwButtonListener;",
                    )?;
                    let id = l.allocate(class, RELAY)?;
                    let button =
                        slot(l, class, m, RELAY, "button", "Ljavax/swing/AbstractButton;")?;
                    c.push(LocalSet(2));
                    field(class, relay, 0, &mut c);
                    c.push(LocalSet(3));
                    for (op, arg) in [("remove", 2), ("add", 1)] {
                        if arg == 1 {
                            c.extend([
                                LocalGet(0),
                                cast(class),
                                LocalGet(1),
                                store(class, model),
                                LocalGet(3),
                                RefIsNull,
                                If(EMPTY),
                                l.new_object(id),
                                LocalTee(3),
                                cast(id),
                                LocalGet(0),
                                store(id, button),
                                LocalGet(0),
                                cast(class),
                                LocalGet(3),
                                store(class, relay),
                                End,
                            ]);
                        }
                        c.extend([LocalGet(arg), RefIsNull, I32Eqz, If(EMPTY)]);
                        for (kind, ty) in [
                            ("Change", LISTENER),
                            ("Item", ITEM_LISTENER),
                            ("Action", ACTION_LISTENER),
                        ] {
                            c.extend([
                                LocalGet(arg),
                                LocalGet(3),
                                invoke!(
                                    BUTTON_API,
                                    &format!("{op}{kind}Listener"),
                                    &format!("(L{ty};)V")
                                ),
                            ]);
                        }
                        c.push(End);
                    }
                }
            }
            "getSelectedObjects" => {
                let array = l.classes.load("[Ljava/lang/Object;")?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    invoke!(ABSTRACT_BUTTON, "isSelected", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    I32Const(1),
                    l.new_array(array),
                    LocalTee(1),
                    cast(array),
                    I32Const(0),
                    LocalGet(0),
                    invoke!(ABSTRACT_BUTTON, "getText", "()Ljava/lang/String;"),
                    ArraySet(array),
                    LocalGet(1),
                ]);
            }
            "doClick" => {
                if next == 1 {
                    c.extend([
                        LocalGet(0),
                        I32Const(68),
                        invoke!(ABSTRACT_BUTTON, "doClick", "(I)V"),
                    ]);
                } else {
                    for (setter, value) in [
                        ("setArmed", 1),
                        ("setPressed", 1),
                        ("setPressed", 0),
                        ("setArmed", 0),
                    ] {
                        c.extend([
                            LocalGet(0),
                            invoke!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
                            I32Const(value),
                            invoke!(BUTTON_API, setter, "(Z)V"),
                        ]);
                        if setter == "setPressed" && value == 1 {
                            let sleep =
                                l.call(class, &method("java/lang/Thread", "sleep", "(J)V"), false)?;
                            c.extend([
                                LocalGet(1),
                                If(EMPTY),
                                LocalGet(1),
                                I64ExtendI32S,
                                Call(sleep),
                                End,
                            ]);
                        }
                    }
                }
            }
            "setEnabled" | "isEnabled" | "getActionCommand" | "setActionCommand" | "isSelected"
            | "setSelected" | "getMnemonic" | "setMnemonic" => {
                if key == "setEnabled" {
                    c.extend([
                        LocalGet(1),
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
                        I32Const(0),
                        invoke!(BUTTON_API, "setRollover", "(Z)V"),
                        End,
                    ]);
                }
                c.extend([LocalGet(0), invoke!(ABSTRACT_BUTTON, "getModel", GET_MODEL)]);
                if next == 2 {
                    c.push(LocalGet(1));
                }
                c.push(invoke!(BUTTON_API, key, &m.descriptor));
                if key == "getActionCommand" {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(ABSTRACT_BUTTON, "getText", "()Ljava/lang/String;"),
                        Return,
                        End,
                        LocalGet(1),
                    ]);
                }
            }
            _ => {
                let prop = key
                    .trim_start_matches("get")
                    .trim_start_matches("set")
                    .trim_start_matches("is");
                let prop = if prop == "Label" { "Text" } else { prop };
                let ty = if next == 1 {
                    &m.descriptor[2..]
                } else {
                    &m.descriptor[1..m.descriptor.len() - 2]
                };
                let index = slot(l, class, m, owner, prop, ty)?;
                if next == 1 {
                    field(class, index, 0, &mut c);
                } else {
                    if prop.starts_with("Horizontal") || prop.starts_with("Vertical") {
                        let values: &[i32] = if prop.starts_with("Horizontal") {
                            &[0, 2, 4, 10, 11]
                        } else {
                            &[0, 1, 3]
                        };
                        c.push(I32Const(0));
                        for value in values {
                            c.extend([LocalGet(1), I32Const(*value), I32Eq, I32Or]);
                        }
                        c.extend([I32Eqz, If(EMPTY)]);
                        throw(Builtin::IllegalArgumentException, l, &mut c);
                        c.push(End);
                    }
                    c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
