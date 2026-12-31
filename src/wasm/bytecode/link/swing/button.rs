//! Bridge primitive button transitions to guest listener callbacks.
use super::*;
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let toggle = m.class == TOGGLE;
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == BUTTON_API)?
                    .0,
            )
        };
    }
    if m.class == GROUP {
        let selection = slot(l, class, m, GROUP, "selection", "Ljavax/swing/ButtonModel;")?;
        let buttons = slot(l, class, m, GROUP, "buttons", "Ljava/util/Vector;")?;
        const VECTOR: &str = "java/util/Vector";
        match key {
            "<init>" => {
                let id = l.allocate(class, VECTOR)?;
                let init = l
                    .construct(class, &method(VECTOR, "<init>", "()V"), id, id)?
                    .context("button group")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, buttons),
                ]);
            }
            "getButtonCount" | "getElements" => {
                field(class, buttons, 0, &mut c);
                c.push(if key == "getElements" {
                    invoke!(VECTOR, "elements", "()Ljava/util/Enumeration;")
                } else {
                    invoke!(VECTOR, "size", "()I")
                });
            }
            "add" | "remove" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    invoke!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                    LocalSet(2),
                ]);
                field(class, buttons, 0, &mut c);
                c.push(LocalGet(1));
                if key == "add" {
                    c.extend([
                        invoke!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                        LocalGet(1),
                        invoke!(ABSTRACT_BUTTON, "isSelected", "()Z"),
                        If(EMPTY),
                    ]);
                    field(class, selection, 0, &mut c);
                    c.extend([
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        cast(class),
                        LocalGet(2),
                        store(class, selection),
                        Else,
                        LocalGet(1),
                        I32Const(0),
                        invoke!(ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                        End,
                        End,
                    ]);
                } else {
                    c.extend([
                        invoke!(VECTOR, "removeElement", "(Ljava/lang/Object;)Z"),
                        Drop,
                        LocalGet(2),
                    ]);
                    field(class, selection, 0, &mut c);
                    c.extend([
                        RefEq,
                        If(EMPTY),
                        LocalGet(0),
                        cast(class),
                        RefNull(NULL_REF),
                        store(class, selection),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    if key == "add" {
                        LocalGet(0)
                    } else {
                        RefNull(NULL_REF)
                    },
                    invoke!(BUTTON_API, "setGroup", "(Ljavax/swing/ButtonGroup;)V"),
                ]);
            }
            "getSelection" | "isSelected" => {
                field(class, selection, 0, &mut c);
                if key == "isSelected" {
                    c.extend([LocalGet(1), RefEq]);
                }
            }
            "clearSelection" | "setSelected" => {
                let clear = key == "clearSelection";
                let old = if clear { 1 } else { 3 };
                locals.push(PAYLOAD);
                field(class, selection, 0, &mut c);
                c.push(LocalSet(old));
                if !clear {
                    c.extend([
                        LocalGet(2),
                        I32Eqz,
                        LocalGet(1),
                        RefIsNull,
                        I32Or,
                        LocalGet(1),
                        LocalGet(old),
                        RefEq,
                        I32Or,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    if clear {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(1)
                    },
                    store(class, selection),
                    LocalGet(old),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(old),
                    I32Const(0),
                    invoke!(BUTTON_API, "setSelected", "(Z)V"),
                    End,
                ]);
                if !clear {
                    c.extend([
                        LocalGet(1),
                        I32Const(1),
                        invoke!(BUTTON_API, "setSelected", "(Z)V"),
                    ]);
                }
            }
            _ => bail!("unknown button group method"),
        }
    } else if key.starts_with("fire") {
        let (ty, array, getter, callback, desc) = if key == "fireActionPerformed" {
            (
                ACTION_LISTENER,
                ACTION_ARRAY,
                "getActionListeners",
                "actionPerformed",
                ACTION_DESC,
            )
        } else {
            (
                ITEM_LISTENER,
                ITEM_ARRAY,
                "getItemListeners",
                "itemStateChanged",
                ITEM_DESC,
            )
        };
        let get = Call(
            l.virtual_call(
                class,
                &method(&m.class, getter, &format!("(){array}")),
                false,
            )?
            .0,
        );
        let array = l.classes.load(array)?;
        let notify = l.virtual_call(class, &method(ty, callback, desc), true)?.0;
        locals.extend([PAYLOAD, ValType::I32]);
        c.extend([
            LocalGet(0),
            get,
            LocalSet(2),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(3),
            LocalGet(2),
            cast(array),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(2),
            cast(array),
            LocalGet(3),
            ArrayGet(array),
            LocalGet(1),
            Call(notify),
            LocalGet(3),
            I32Const(1),
            I32Add,
            LocalSet(3),
            Br(0),
            End,
            End,
        ]);
        if m.class == ABSTRACT_BUTTON && key == "fireItemStateChanged" {
            let state = "javax/accessibility/AccessibleState";
            let context = slot(
                l,
                class,
                m,
                crate::java::classfile::swing::component::COMPONENT,
                "accessibleContext",
                "Ljavax/accessibility/AccessibleContext;",
            )?;
            let selected = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: state.into(),
                        name: "SELECTED".into(),
                        descriptor: format!("L{state};"),
                    },
                    true,
                    false,
                )?
                .index;
            let id = l.classes.load(state)?;
            let fire = invoke!(
                "javax/accessibility/AccessibleContext",
                "firePropertyChange",
                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
            );
            let boxed = l.call(
                class,
                &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?;
            field(class, context, 0, &mut c);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                invoke!("java/awt/event/ItemEvent", "getStateChange", "()I"),
                I32Const(1),
                I32Eq,
                LocalSet(3),
                Call(l.initialize(id)),
                LocalGet(2),
                Call(
                    l.string_literal(&"AccessibleState".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
            ]);
            for old in [true, false] {
                c.push(LocalGet(3));
                if old {
                    c.push(I32Eqz);
                }
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    GlobalGet(selected),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            c.extend([
                fire.clone(),
                LocalGet(2),
                Call(
                    l.string_literal(&"AccessibleValue".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(3),
                I32Eqz,
                Call(boxed),
                LocalGet(3),
                Call(boxed),
                fire,
            ]);
        }
    } else {
        let mask = slot(l, class, m, BUTTON, "stateMask", "I")?;
        let mnemonic = slot(l, class, m, BUTTON, "mnemonic", "I")?;
        match key {
            "<init>" => c.extend([LocalGet(0), cast(class), I32Const(8), store(class, mask)]),
            "getMnemonic" => field(class, mnemonic, 0, &mut c),
            "getSelectedObjects" => c.push(RefNull(NULL_REF)),
            "setGroup" | "getGroup" | "getActionCommand" | "setActionCommand" => {
                let (name, ty) = if key.ends_with("Group") {
                    ("group", "Ljavax/swing/ButtonGroup;")
                } else {
                    ("actionCommand", "Ljava/lang/String;")
                };
                let index = slot(l, class, m, BUTTON, name, ty)?;
                if key.starts_with("set") {
                    c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
                } else {
                    field(class, index, 0, &mut c);
                }
            }
            _ => {
                let property = if key == "setMnemonic" {
                    32
                } else {
                    1 << PROPERTIES
                        .iter()
                        .position(|prop| key.ends_with(*prop))
                        .context("button flag")?
                };
                if key.starts_with("is") {
                    field(class, mask, 0, &mut c);
                    c.extend([I32Const(property), I32And, I32Eqz, I32Eqz]);
                } else {
                    locals.extend([ValType::I32, ValType::I32, ValType::I32, PAYLOAD]);
                    if toggle && property == 2 {
                        let group =
                            slot(l, class, m, BUTTON, "group", "Ljavax/swing/ButtonGroup;")?;
                        field(class, group, 0, &mut c);
                        c.extend([
                            LocalTee(5),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(5),
                            LocalGet(0),
                            LocalGet(1),
                            invoke!(GROUP, "setSelected", "(Ljavax/swing/ButtonModel;Z)V"),
                            LocalGet(5),
                            LocalGet(0),
                            invoke!(GROUP, "isSelected", "(Ljavax/swing/ButtonModel;)Z"),
                            LocalSet(1),
                            End,
                        ]);
                    }
                    let transition = l.import(Import::SwingButton);
                    let release = toggle && property == 4;
                    for pass in 0..=usize::from(release) {
                        if pass == 1 {
                            c.extend([
                                LocalGet(4),
                                I32Const(4),
                                I32GeS,
                                If(EMPTY),
                                LocalGet(0),
                                LocalGet(4),
                                I32Const(5),
                                I32Eq,
                                invoke!(BUTTON, "setSelected", "(Z)V"),
                            ]);
                        }
                        field(class, mask, 0, &mut c);
                        field(class, mnemonic, 0, &mut c);
                        c.extend([I32Const(property), LocalGet(1)]);
                        if property == 1 {
                            field(
                                class,
                                slot(l, class, m, BUTTON, "menuItem", "Z")?,
                                0,
                                &mut c,
                            );
                            c.push(If(BlockType::Result(ValType::I32)));
                            super::menu_item::disabled_navigation(l, class, &mut c)?;
                            c.extend([I32Const(2), I32Mul, Else, I32Const(0), End]);
                        } else {
                            c.push(I32Const(i32::from(release && pass == 0)));
                        }
                        c.extend([Call(transition), LocalSet(4), LocalSet(3), LocalSet(2)]);
                        if pass == 1 {
                            c.push(End);
                        }
                    }
                    c.extend([
                        LocalGet(4),
                        I32Eqz,
                        If(EMPTY),
                        Return,
                        End,
                        LocalGet(0),
                        cast(class),
                        LocalGet(2),
                        store(class, mask),
                        LocalGet(0),
                        cast(class),
                        LocalGet(3),
                        store(class, mnemonic),
                    ]);
                    let change = invoke!(BUTTON, "fireStateChanged", "()V");
                    if toggle {
                        c.extend([LocalGet(0), change.clone()]);
                    }
                    if property == 2 {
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
                            .context("item event")?;
                        c.extend([
                            l.new_object(id),
                            LocalTee(5),
                            LocalGet(0),
                            I32Const(701),
                            LocalGet(0),
                            I32Const(2),
                            LocalGet(1),
                            I32Sub,
                            Call(init),
                            LocalGet(0),
                            LocalGet(5),
                            invoke!(BUTTON, "fireItemStateChanged", ITEM_DESC),
                        ]);
                    }
                    if property == 4 {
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
                        let now = l.call(
                            class,
                            &method("java/lang/System", "currentTimeMillis", "()J"),
                            false,
                        )?;
                        c.extend([
                            LocalGet(4),
                            I32Const(3),
                            I32Eq,
                            If(EMPTY),
                            l.new_object(id),
                            LocalTee(5),
                            LocalGet(0),
                            I32Const(1001),
                            LocalGet(0),
                            invoke!(BUTTON, "getActionCommand", "()Ljava/lang/String;"),
                            Call(now),
                            I32Const(0),
                            Call(init),
                            LocalGet(0),
                            LocalGet(5),
                            invoke!(BUTTON, "fireActionPerformed", ACTION_DESC),
                            End,
                        ]);
                    }
                    if !toggle {
                        c.extend([LocalGet(0), change]);
                    }
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
