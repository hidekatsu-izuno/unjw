//! Non-visual component properties and button-model communication. The model
//! has its own listeners, so direct model changes also reach the component.
use super::*;
use unjw_swing::api::component::*;
const EMPTY: BlockType = BlockType::Empty;
const MAP: &str = "java/util/HashMap";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let owner = m.class.as_str();
    super::properties::mark(l, class, m, &mut c)?;
    if owner == MENU_ITEM
        && !matches!(
            m.name.as_str(),
            "<init>" | "init" | "getUIClassID" | "updateUI"
        )
    {
        return super::menu_item::bind(l, class, m, c);
    }
    if owner == COMPONENT
        && unjw_swing::api::component_events::METHODS
            .iter()
            .any(|(key, desc)| *key == m.name && *desc == m.descriptor)
    {
        return super::component_events::bind(l, class, m, c);
    }
    if owner == COMPONENT && m.name == "registerKeyboardAction" {
        return super::keyboard::register(l, class, m, c);
    }
    if owner == COMPONENT && m.name == "processKeyBinding" {
        return super::keyboard::process(l, class, m, c);
    }
    if owner == COMPONENT
        && matches!(
            m.name.as_str(),
            "getInputMap"
                | "setInputMap"
                | "getActionMap"
                | "setActionMap"
                | "getRegisteredKeyStrokes"
                | "getConditionForKeyStroke"
                | "getActionForKeyStroke"
                | "resetKeyboardActions"
                | "unregisterKeyboardAction"
        )
    {
        return super::maps::component(l, class, m, c);
    }
    let key = m.name.as_str();
    if owner == VERIFIER
        || (owner == COMPONENT
            && matches!(
                key,
                "getNextFocusableComponent"
                    | "setNextFocusableComponent"
                    | "requestDefaultFocus"
                    | "acceptsFocus"
                    | "getInputVerifier"
                    | "setInputVerifier"
                    | "isRequestFocusEnabled"
                    | "setRequestFocusEnabled"
                    | "getVerifyInputWhenFocusTarget"
                    | "setVerifyInputWhenFocusTarget"
                    | "grabFocus"
                    | "requestFocus"
                    | "requestFocusInWindow"
            ))
    {
        return focus(l, class, m, c);
    }
    if owner == COMPONENT
        && matches!(
            key,
            "isPaintingForPrint"
                | "getComponentGraphics"
                | "paint"
                | "print"
                | "printAll"
                | "update"
                | "paintComponent"
                | "paintBorder"
                | "paintChildren"
                | "printComponent"
                | "printBorder"
                | "printChildren"
        )
    {
        return component_paint::bind(l, class, m, c);
    }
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
    if owner == COMPONENT && matches!(key, "getDefaultLocale" | "setDefaultLocale") {
        let setter = key == "setDefaultLocale";
        let locale = l
            .field(
                class,
                m,
                &FieldRef {
                    class: owner.into(),
                    name: "defaultLocale".into(),
                    descriptor: "Ljava/util/Locale;".into(),
                },
                true,
                setter,
            )?
            .index;
        if setter {
            c.extend([LocalGet(0), GlobalSet(locale)]);
        } else {
            c.extend([
                GlobalGet(locale),
                RefIsNull,
                If(EMPTY),
                Call(l.call(
                    class,
                    &method("java/util/Locale", "getDefault", "()Ljava/util/Locale;"),
                    false,
                )?),
                GlobalSet(locale),
                End,
                GlobalGet(locale),
            ]);
        }
    } else if owner == RELAY {
        let target = slot(l, class, m, RELAY, "button", "Ljavax/swing/AbstractButton;")?;
        locals.extend([PAYLOAD, PAYLOAD]);
        field(class, target, 0, &mut c);
        c.push(LocalSet(2));
        match key {
            "stateChanged" => super::model_events::button_change(l, class, &mut c)?,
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
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(CHECK_ITEM)?)),
                    I32Or,
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(RADIO_ITEM)?)),
                    I32Or,
                    If(EMPTY),
                    LocalGet(2),
                    invoke!(ABSTRACT_BUTTON, "getAction", "()Ljavax/swing/Action;"),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(3),
                    Call(
                        l.string_literal(
                            &unjw_swing::action::SELECTED_KEY
                                .encode_utf16()
                                .collect::<Vec<_>>(),
                        )
                        .1,
                    ),
                ]);
                let api = unjw_swing::api::ACTION_API;
                for (ty, key, desc) in [
                    (api, "getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
                    (ABSTRACT_BUTTON, "isSelected", "()Z"),
                    ("java/lang/Boolean", "booleanValue", "()Z"),
                    (api, "putValue", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, key, desc), ty == api)?.0,
                    ));
                }
                c.extend([
                    RefFunc(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                    Call(l.import(Import::SwingButtonSelected)),
                    End,
                    End,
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
        let forward = matches!(owner, CHECK | RADIO) && m.descriptor != SET_ACTION;
        let menu_toggle = matches!(owner, CHECK_ITEM | RADIO_ITEM);
        let desc = if menu_toggle {
            "(Ljava/lang/String;Ljavax/swing/Icon;)V"
        } else if forward {
            m.descriptor.as_str()
        } else {
            "()V"
        };
        if let Some(init) = l.construct(class, &method(parent, "<init>", desc), id, class)? {
            c.push(LocalGet(0));
            if menu_toggle {
                let text = m.descriptor.contains(TEXT);
                c.extend([
                    if text { LocalGet(1) } else { RefNull(NULL_REF) },
                    if m.descriptor.contains(ICON_TYPE) {
                        LocalGet(1 + u32::from(text))
                    } else {
                        RefNull(NULL_REF)
                    },
                ]);
            } else if forward {
                c.extend((1..next).map(LocalGet));
            }
            c.push(Call(init));
        }
        if owner == POPUP_SEPARATOR {
            c.push(End);
            return Ok(Body::new(locals, c));
        }
        if owner == COMPONENT {
            super::component_events::initialize(l, class, m, &mut c, "listenerList")?;
            c.extend([
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(COMPONENT, "getDefaultLocale", "()Ljava/util/Locale;"),
                    false,
                )?),
                Call(
                    l.special_call(
                        class,
                        &method("java/awt/Component", "setLocale", "(Ljava/util/Locale;)V"),
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        if matches!(owner, PANEL | SEPARATOR | TIP | POPUP_MENU) {
            match owner {
                POPUP_MENU => {
                    if next == 2 {
                        set!(owner, "Label", TEXT, LocalGet(1));
                    }
                    let ty = unjw_swing::api::SINGLE;
                    let id = l.allocate(class, ty)?;
                    let init = l
                        .construct(class, &method(ty, "<init>", "()V"), id, id)?
                        .context("popup selection")?;
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(0),
                        l.new_object(id),
                        LocalTee(next),
                        Call(init),
                        LocalGet(next),
                        invoke!(
                            owner,
                            "setSelectionModel",
                            "(Ljavax/swing/SingleSelectionModel;)V"
                        ),
                        LocalGet(0),
                        I32Const(1),
                        invoke!("java/awt/Container", "setFocusCycleRoot", "(Z)V"),
                        LocalGet(0),
                        I32Const(0),
                        invoke!("java/awt/Component", "setFocusTraversalKeysEnabled", "(Z)V"),
                    ]);
                    let get = l.call(
                        class,
                        &method(POPUP_MENU, "getDefaultLightWeightPopupEnabled", "()Z"),
                        false,
                    )?;
                    set!(owner, "LightWeightPopupEnabled", "Z", Call(get));
                    set!(owner, "BorderPainted", "Z", I32Const(1));
                }
                PANEL => {
                    let defaults = unjw_swing::controls::JPanel::default().component;
                    c.push(LocalGet(0));
                    if m.descriptor.starts_with("(Ljava/awt/LayoutManager;") {
                        c.push(LocalGet(1));
                    } else {
                        let flow = "java/awt/FlowLayout";
                        let ty = l.allocate(class, flow)?;
                        let init = l
                            .construct(class, &method(flow, "<init>", "()V"), ty, ty)?
                            .context("panel flow layout")?;
                        locals.push(PAYLOAD);
                        c.extend([l.new_object(ty), LocalTee(next), Call(init), LocalGet(next)]);
                    }
                    c.extend([
                        invoke!(
                            "java/awt/Container",
                            "setLayout",
                            "(Ljava/awt/LayoutManager;)V"
                        ),
                        LocalGet(0),
                        if m.descriptor.ends_with("Z)V") {
                            LocalGet(next - 1)
                        } else {
                            I32Const(i32::from(defaults.double_buffered))
                        },
                        invoke!(COMPONENT, "setDoubleBuffered", "(Z)V"),
                        LocalGet(0),
                        I32Const(i32::from(defaults.opaque)),
                        invoke!(COMPONENT, "setOpaque", "(Z)V"),
                    ]);
                }
                SEPARATOR => {
                    if next == 2 {
                        validate_placement(l, 0, &mut c);
                        set!(owner, "Orientation", "I", LocalGet(1));
                    }
                    c.extend([
                        LocalGet(0),
                        I32Const(0),
                        invoke!("java/awt/Component", "setFocusable", "(Z)V"),
                    ]);
                }
                _ => c.extend([
                    LocalGet(0),
                    I32Const(1),
                    invoke!(COMPONENT, "setOpaque", "(Z)V"),
                ]),
            }
            if matches!(owner, PANEL | TIP) {
                super::properties::release(l, class, m, &mut c, COMPONENT, "setOpaque", "(Z)V")?;
            }
            c.extend([LocalGet(0), invoke!(owner, "updateUI", "()V"), End]);
            return Ok(Body::new(locals, c));
        }
        if owner == ABSTRACT_BUTTON {
            set!(owner, "Text", TEXT, Call(l.string_literal(&[]).1));
            set!(owner, "mnemonicIndex", "I", I32Const(-1));
            for key in ["FocusPainted", "ContentAreaFilled", "BorderPainted"] {
                set!(owner, key, "Z", I32Const(1));
            }
        }
        if matches!(owner, CHECK | RADIO) {
            c.extend([
                LocalGet(0),
                I32Const(0),
                invoke!(ABSTRACT_BUTTON, "setBorderPainted", "(Z)V"),
            ]);
        }
        if owner == PUSH {
            set!(PUSH, "defaultCapable", "Z", I32Const(1));
        }
        if matches!(owner, PUSH | CHECK | RADIO) {
            c.extend([
                LocalGet(0),
                I32Const(1),
                invoke!(ABSTRACT_BUTTON, "setRolloverEnabled", "(Z)V"),
            ]);
        }
        if matches!(owner, PUSH | CHECK | RADIO) {
            super::properties::release(
                l,
                class,
                m,
                &mut c,
                ABSTRACT_BUTTON,
                "setRolloverEnabled",
                "(Z)V",
            )?;
        }
        let has_text = m.descriptor.contains(TEXT);
        let has_icon = m.descriptor.contains(ICON_TYPE);
        if owner != COMPONENT && !menu_toggle && !matches!(owner, CHECK | RADIO) {
            let base = if owner == LABEL {
                LABEL
            } else {
                ABSTRACT_BUTTON
            };
            for (field, value) in [
                ("IconTextGap", 4),
                ("HorizontalTextPosition", 11),
                ("HorizontalAlignment", if owner == LABEL { 10 } else { 0 }),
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
            if menu_toggle || matches!(owner, PUSH | SWITCH | MENU_ITEM) {
                let model = if menu_toggle || owner == SWITCH {
                    TOGGLE
                } else {
                    BUTTON
                };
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
            if owner == LABEL {
                set!(LABEL, "mnemonicIndex", "I", I32Const(-1));
                set!(LABEL, "Text", TEXT, Call(l.string_literal(&[]).1));
                c.extend([
                    LocalGet(0),
                    if has_text {
                        LocalGet(1)
                    } else if has_icon {
                        RefNull(NULL_REF)
                    } else {
                        Call(l.string_literal(&[]).1)
                    },
                    invoke!(LABEL, "setText", "(Ljava/lang/String;)V"),
                    LocalGet(0),
                    if has_icon {
                        LocalGet(1 + u32::from(has_text))
                    } else {
                        RefNull(NULL_REF)
                    },
                    invoke!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                    LocalGet(0),
                    if m.descriptor.ends_with("I)V") {
                        LocalGet(next - 1)
                    } else {
                        I32Const(if has_icon { 0 } else { 10 })
                    },
                    invoke!(LABEL, "setHorizontalAlignment", "(I)V"),
                    LocalGet(0),
                    invoke!(LABEL, "updateUI", "()V"),
                    LocalGet(0),
                    F32Const(0.0.into()),
                    invoke!(COMPONENT, "setAlignmentX", "(F)V"),
                    End,
                ]);
                return Ok(Body::new(locals, c));
            }
            if matches!(owner, PUSH | SWITCH | CHECK | RADIO) {
                use unjw_swing::api::resources::INSETS;
                let id = l.allocate(class, INSETS)?;
                let init = l
                    .construct(class, &method(INSETS, "<init>", "(IIII)V"), id, id)?
                    .context("button margin")?;
                let side = if matches!(owner, CHECK | RADIO) {
                    2
                } else {
                    14
                };
                let local = next + locals.len() as u32;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(local),
                    I32Const(2),
                    I32Const(side),
                    I32Const(2),
                    I32Const(side),
                    Call(init),
                ]);
                c.extend([
                    LocalGet(0),
                    LocalGet(local),
                    invoke!(ABSTRACT_BUTTON, "setMargin", "(Ljava/awt/Insets;)V"),
                ]);
            }
            if menu_toggle {
                c.extend([
                    LocalGet(0),
                    if m.descriptor.ends_with("Z)V") {
                        LocalGet(next - 1)
                    } else {
                        I32Const(0)
                    },
                    invoke!(ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                    LocalGet(0),
                    I32Const(0),
                    invoke!("java/awt/Component", "setFocusable", "(Z)V"),
                ]);
            }
            if owner == SWITCH && m.descriptor.ends_with("Z)V") {
                c.extend([
                    LocalGet(0),
                    LocalGet(next - 1),
                    invoke!(ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                ]);
            }
            if matches!(owner, PUSH | SWITCH | MENU_ITEM) {
                c.extend([
                    LocalGet(0),
                    if has_text {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                    if has_icon {
                        LocalGet(1 + u32::from(has_text))
                    } else {
                        RefNull(NULL_REF)
                    },
                    invoke!(
                        ABSTRACT_BUTTON,
                        "init",
                        "(Ljava/lang/String;Ljavax/swing/Icon;)V"
                    ),
                ]);
            }
            if matches!(owner, CHECK | RADIO) {
                set!(base, "HorizontalAlignment", "I", I32Const(10));
            }
            if owner == MENU_ITEM {
                if m.descriptor == "(Ljava/lang/String;I)V" {
                    c.extend([
                        LocalGet(0),
                        LocalGet(2),
                        invoke!(ABSTRACT_BUTTON, "setMnemonic", "(I)V"),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load(unjw_swing::api::menu::SUBMENU)?,
                    )),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(0),
                    invoke!("java/awt/Component", "setFocusable", "(Z)V"),
                    End,
                ]);
            }
            if m.descriptor == SET_ACTION {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(ABSTRACT_BUTTON, "setAction", SET_ACTION),
                ]);
            }
        }
    } else {
        match key {
            "init" if matches!(owner, ABSTRACT_BUTTON | MENU_ITEM) => {
                for (arg, name, desc) in [
                    (1, "setText", "(Ljava/lang/String;)V"),
                    (2, "setIcon", "(Ljavax/swing/Icon;)V"),
                ] {
                    c.extend([
                        LocalGet(arg),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(arg),
                        invoke!(owner, name, desc),
                        End,
                    ]);
                }
                if owner == MENU_ITEM {
                    for (k, d, v) in [
                        ("setBorderPainted", "(Z)V", 0),
                        ("setFocusPainted", "(Z)V", 0),
                        ("setHorizontalTextPosition", "(I)V", 11),
                        ("setHorizontalAlignment", "(I)V", 10),
                    ] {
                        c.extend([LocalGet(0), I32Const(v), invoke!(ABSTRACT_BUTTON, k, d)]);
                    }
                    super::properties::release(
                        l,
                        class,
                        m,
                        &mut c,
                        ABSTRACT_BUTTON,
                        "setBorderPainted",
                        "(Z)V",
                    )?;
                    c.extend([LocalGet(0), invoke!(owner, "updateUI", "()V")]);
                } else {
                    c.extend([
                        LocalGet(0),
                        invoke!(owner, "updateUI", "()V"),
                        LocalGet(0),
                        F32Const(0.0.into()),
                        invoke!(COMPONENT, "setAlignmentX", "(F)V"),
                        LocalGet(0),
                        F32Const(0.5.into()),
                        invoke!(COMPONENT, "setAlignmentY", "(F)V"),
                    ]);
                }
            }
            "getComponent" if owner == POPUP_MENU => c.push(LocalGet(0)),
            "isPopupTrigger" if owner == POPUP_MENU => c.extend([
                LocalGet(0),
                invoke!(owner, "getUI", "()Ljavax/swing/plaf/PopupMenuUI;"),
                LocalGet(1),
                invoke!("javax/swing/plaf/PopupMenuUI", key, &m.descriptor),
            ]),
            "updateUI" if owner == ABSTRACT_BUTTON => {}
            "isDefaultCapable" | "setDefaultCapable" => {
                let index = slot(l, class, m, PUSH, "defaultCapable", "Z")?;
                field(class, index, 0, &mut c);
                if key == "setDefaultCapable" {
                    locals.push(ValType::I32);
                    c.extend([
                        LocalSet(2),
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, index),
                        LocalGet(0),
                        Call(
                            l.string_literal(&"defaultCapable".encode_utf16().collect::<Vec<_>>())
                                .1,
                        ),
                        LocalGet(2),
                        LocalGet(1),
                        invoke!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                    ]);
                }
            }
            "getUI" | "setUI" | "updateUI" => {
                let ui = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?;
                if key == "getUI" {
                    field(class, ui, 0, &mut c);
                } else if key == "setUI" {
                    c.extend([LocalGet(0), I32Const(ui as i32), LocalGet(1)]);
                    for hook in ["uninstallUI", "installUI"] {
                        c.push(RefFunc(
                            l.virtual_call(
                                class,
                                &method(
                                    "javax/swing/plaf/ComponentUI",
                                    hook,
                                    "(Ljavax/swing/JComponent;)V",
                                ),
                                false,
                            )?
                            .0,
                        ));
                    }
                    c.push(Call(l.import(Import::SwingSetUI)));
                    if owner == ABSTRACT_BUTTON {
                        let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
                        for key in ["DisabledIcon", "DisabledSelectedIcon"] {
                            field(
                                class,
                                slot(l, class, m, ABSTRACT_BUTTON, key, ICON_TYPE)?,
                                0,
                                &mut c,
                            );
                            l.type_test(resource, &mut c);
                            c.extend([
                                If(EMPTY),
                                LocalGet(0),
                                RefNull(NULL_REF),
                                invoke!(
                                    ABSTRACT_BUTTON,
                                    &format!("set{key}"),
                                    "(Ljavax/swing/Icon;)V"
                                ),
                                End,
                            ]);
                        }
                    }
                    if owner == LABEL {
                        field(
                            class,
                            slot(l, class, m, LABEL, "disabledIconSet", "Z")?,
                            0,
                            &mut c,
                        );
                        field(
                            class,
                            slot(l, class, m, LABEL, "DisabledIcon", ICON_TYPE)?,
                            0,
                            &mut c,
                        );
                        c.extend([
                            RefIsNull,
                            I32Or,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(0),
                            RefNull(NULL_REF),
                            invoke!(LABEL, "setDisabledIcon", "(Ljavax/swing/Icon;)V"),
                            End,
                        ]);
                    }
                } else {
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
                        LocalGet(0),
                        Call(get),
                        if owner == LABEL {
                            invoke!(LABEL, "setUI", "(Ljavax/swing/plaf/LabelUI;)V")
                        } else if owner == MENU_ITEM {
                            invoke!(MENU_ITEM, "setUI", "(Ljavax/swing/plaf/MenuItemUI;)V")
                        } else if matches!(owner, PUSH | SWITCH | CHECK | RADIO) {
                            invoke!(ABSTRACT_BUTTON, "setUI", "(Ljavax/swing/plaf/ButtonUI;)V")
                        } else {
                            invoke!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V")
                        },
                    ]);
                }
            }
            "isValidateRoot" | "isManagingFocus" | "isPaintingOrigin" => c.push(I32Const(0)),
            "isOptimizedDrawingEnabled" => c.push(I32Const(1)),
            "setComponent" | "setTipText" if owner == TIP => {
                let (field_name, ty, property) = if key == "setTipText" {
                    ("TipText", TEXT, "tiptext")
                } else {
                    ("Component", "Ljavax/swing/JComponent;", "component")
                };
                let offset = slot(l, class, m, TIP, field_name, ty)?;
                locals.push(PAYLOAD);
                field(class, offset, 0, &mut c);
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, offset),
                    LocalGet(0),
                    Call(
                        l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
                if key == "setTipText" {
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        Call(l.call(
                            class,
                            &method(
                                "java/util/Objects",
                                "equals",
                                "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                            ),
                            false,
                        )?),
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(COMPONENT, "revalidate", "()V"),
                        LocalGet(0),
                        invoke!(COMPONENT, "repaint", "()V"),
                        End,
                    ]);
                }
            }
            "getToolTipLocation" | "getPopupLocation" => c.push(RefNull(NULL_REF)),
            "getToolTipText" if next == 2 => c.extend([
                LocalGet(0),
                invoke!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
            ]),
            "getToolTipText" => c.extend([
                LocalGet(0),
                Call(
                    l.string_literal(&"ToolTipText".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
            ]),
            "setToolTipText" => {
                use unjw_swing::api::tooltip as tips;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    invoke!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
                    LocalSet(2),
                    LocalGet(0),
                    Call(
                        l.string_literal(&"ToolTipText".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(1),
                    invoke!(
                        COMPONENT,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    Call(l.call(
                        class,
                        &method(tips::MANAGER, "sharedInstance", tips::SHARED),
                        false,
                    )?),
                    LocalSet(3),
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(0),
                    invoke!(tips::MANAGER, "unregisterComponent", tips::REGISTER),
                    Else,
                    LocalGet(2),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(0),
                    invoke!(tips::MANAGER, "registerComponent", tips::REGISTER),
                    End,
                    End,
                ]);
            }
            "scrollRectToVisible" => {
                let awt = "java/awt/Component";
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(awt, "getX", "()I"),
                    LocalGet(0),
                    invoke!(awt, "getY", "()I"),
                ]);
                for name in [COMPONENT, unjw_swing::api::renderer::PANE] {
                    let id = l.classes.load(name)?;
                    c.push(Call(l.class_mirror(id).1));
                }
                for (owner, key, desc) in [
                    (awt, "getParent", "()Ljava/awt/Container;"),
                    ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    (awt, "getBounds", "()Ljava/awt/Rectangle;"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(owner, key, desc), false)?.0,
                    ));
                }
                for name in ["x", "y"] {
                    c.push(I32Const(
                        slot(l, class, m, "java/awt/Rectangle", name, "I")? as i32,
                    ));
                }
                c.extend([
                    RefFunc(l.virtual_call(class, m, false)?.0),
                    Call(l.import(Import::SwingScrollRectangle)),
                    If(EMPTY),
                ]);
                throw(Builtin::NullPointerException, l, &mut c);
                c.push(End);
            }
            "getComponentPopupMenu" => {
                let index = slot(
                    l,
                    class,
                    m,
                    owner,
                    "ComponentPopupMenu",
                    "Ljavax/swing/JPopupMenu;",
                )?;
                c.push(LocalGet(0));
                field(class, index, 0, &mut c);
                c.extend([
                    LocalGet(0),
                    invoke!(COMPONENT, "getInheritsPopupMenu", "()Z"),
                ]);
                for name in [COMPONENT, "java/awt/Window", "java/applet/Applet"] {
                    let ty = l.classes.load(name)?;
                    c.push(Call(l.class_mirror(ty).1));
                }
                for (ty, key, desc) in [
                    ("java/awt/Component", "getParent", "()Ljava/awt/Container;"),
                    ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    (COMPONENT, key, m.descriptor.as_str()),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, key, desc), false)?.0,
                    ))
                }
                c.push(Call(l.import(Import::SwingComponentPopup)));
            }
            "getUIClassID" => {
                let name = match owner {
                    PUSH => "ButtonUI",
                    MENU_ITEM => "MenuItemUI",
                    CHECK_ITEM => "CheckBoxMenuItemUI",
                    RADIO_ITEM => "RadioButtonMenuItemUI",
                    SWITCH => "ToggleButtonUI",
                    CHECK => "CheckBoxUI",
                    RADIO => "RadioButtonUI",
                    LABEL => "LabelUI",
                    POPUP_MENU => "PopupMenuUI",
                    POPUP_SEPARATOR => "PopupMenuSeparatorUI",
                    PANEL => "PanelUI",
                    SEPARATOR => "SeparatorUI",
                    TIP => "ToolTipUI",
                    _ => "ComponentUI",
                };
                c.push(Call(
                    l.string_literal(&name.encode_utf16().collect::<Vec<_>>()).1,
                ));
            }
            "setFont" | "setForeground" | "setBackground" if owner == COMPONENT => {
                const AWT: &str = "java/awt/Component";
                let (getter, desc) = match key {
                    "setFont" => ("getFont", "()Ljava/awt/Font;"),
                    "setBackground" => ("getBackground", "()Ljava/awt/Color;"),
                    _ => ("getForeground", "()Ljava/awt/Color;"),
                };
                let context = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "accessibleContext",
                    "Ljavax/accessibility/AccessibleContext;",
                )?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(context as i32),
                    Call(
                        l.string_literal(
                            &"AccessibleVisibleData".encode_utf16().collect::<Vec<_>>(),
                        )
                        .1,
                    ),
                    RefFunc(l.virtual_call(class, &method(AWT, getter, desc), false)?.0),
                    RefFunc(
                        l.special_call(class, &method(AWT, key, &m.descriptor), false)?
                            .0,
                    ),
                    if key == "setFont" {
                        RefNull(wasm_encoder::RefType::FUNCREF.heap_type)
                    } else {
                        RefFunc(
                            l.virtual_call(
                                class,
                                &method("java/awt/Color", "equals", "(Ljava/lang/Object;)Z"),
                                false,
                            )?
                            .0,
                        )
                    },
                    RefFunc(
                        l.virtual_call(
                            class,
                            &method(
                                "javax/accessibility/AccessibleContext",
                                "firePropertyChange",
                                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                            ),
                            false,
                        )?
                        .0,
                    ),
                    RefFunc(
                        l.virtual_call(class, &method(AWT, "revalidate", "()V"), false)?
                            .0,
                    ),
                    RefFunc(
                        l.virtual_call(class, &method(AWT, "repaint", "()V"), false)?
                            .0,
                    ),
                    Call(l.import(Import::SwingVisual)),
                ]);
            }
            "getFontMetrics" | "reshape" | "firePropertyChange" if owner == COMPONENT => {
                for index in 0..next {
                    c.push(LocalGet(index));
                }
                c.push(Call(
                    l.special_call(
                        class,
                        &method("java/awt/Component", key, &m.descriptor),
                        false,
                    )?
                    .0,
                ));
            }
            "setVisible" | "hide" if owner == COMPONENT => {
                const AWT: &str = "java/awt/Component";
                let id = l.classes.load(COMPONENT)?;
                c.extend([
                    LocalGet(0),
                    if key == "hide" {
                        I32Const(-1)
                    } else {
                        LocalGet(1)
                    },
                    Call(l.class_mirror(id).1),
                ]);
                for (ty, name, desc) in [
                    (AWT, "isVisible", "()Z"),
                    (AWT, "isShowing", "()Z"),
                    (AWT, "setVisible", "(Z)V"),
                    (AWT, "hide", "()V"),
                    (AWT, "getParent", "()Ljava/awt/Container;"),
                    (AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                    (AWT, "repaint", "(IIII)V"),
                    (AWT, "revalidate", "()V"),
                    (COMPONENT, "isValidateRoot", "()Z"),
                    ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                ] {
                    let target = method(ty, name, desc);
                    c.push(RefFunc(if matches!(name, "setVisible" | "hide") {
                        l.special_call(class, &target, false)?.0
                    } else {
                        l.virtual_call(class, &target, false)?.0
                    }));
                }
                for name in ["x", "y", "width", "height"] {
                    c.push(I32Const(
                        slot(l, class, m, "java/awt/Rectangle", name, "I")? as i32,
                    ));
                }
                c.push(Call(l.import(Import::SwingVisibility)));
            }
            "enable" | "disable" if owner == COMPONENT => {
                const AWT: &str = "java/awt/Component";
                const STATE: &str = "javax/accessibility/AccessibleState";
                let enabled = key == "enable";
                let context = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "accessibleContext",
                    "Ljavax/accessibility/AccessibleContext;",
                )?;
                let state = l.classes.load(STATE)?;
                let flag = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: STATE.into(),
                            name: "ENABLED".into(),
                            descriptor: format!("L{STATE};"),
                        },
                        true,
                        false,
                    )?
                    .index;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    invoke!(AWT, "isEnabled", "()Z"),
                    I32Const(i32::from(enabled)),
                    I32Eq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(0),
                    Call(l.special_call(class, &method(AWT, key, "()V"), false)?.0),
                ]);
                field(class, context, 0, &mut c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    Call(l.initialize(state)),
                    LocalGet(1),
                    Call(
                        l.string_literal(&"AccessibleState".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    if enabled {
                        RefNull(NULL_REF)
                    } else {
                        GlobalGet(flag)
                    },
                    if enabled {
                        GlobalGet(flag)
                    } else {
                        RefNull(NULL_REF)
                    },
                    invoke!(
                        "javax/accessibility/AccessibleContext",
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            "addNotify" | "removeNotify" if owner == COMPONENT => {
                const AWT: &str = "java/awt/Component";
                let add = key == "addNotify";
                c.extend([
                    LocalGet(0),
                    Call(l.special_call(class, &method(AWT, key, "()V"), false)?.0),
                    LocalGet(0),
                    Call(
                        l.string_literal(&"ancestor".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                ]);
                if add {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([
                    LocalGet(0),
                    invoke!(AWT, "getParent", "()Ljava/awt/Container;"),
                ]);
                if !add {
                    c.push(RefNull(NULL_REF));
                }
                c.push(invoke!(
                    AWT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ));
                if !add {
                    use unjw_swing::api::repaint::{CURRENT, MANAGER};
                    let created = slot(l, class, m, COMPONENT, "createdDoubleBuffer", "Z")?;
                    field(class, created, 0, &mut c);
                    c.extend([
                        If(EMPTY),
                        LocalGet(0),
                        Call(l.call(class, &method(MANAGER, "currentManager", CURRENT), false)?),
                        invoke!(MANAGER, "resetDoubleBuffer", "()V"),
                        LocalGet(0),
                        cast(class),
                        I32Const(0),
                        store(class, created),
                        End,
                    ]);
                }
            }
            "setHorizontalAlignment"
            | "setVerticalAlignment"
            | "setHorizontalTextPosition"
            | "setVerticalTextPosition"
            | "setIconTextGap"
                if matches!(owner, LABEL | ABSTRACT_BUTTON) =>
            {
                let prop = &key[3..];
                let property = format!("{}{}", &prop[..1].to_ascii_lowercase(), &prop[1..]);
                let op = match prop {
                    "VerticalTextPosition" => 1,
                    "HorizontalTextPosition" if owner == ABSTRACT_BUTTON => 1,
                    "HorizontalTextPosition" => 2,
                    "IconTextGap" => 3,
                    _ => 0,
                };
                let check = if prop.starts_with("Vertical") {
                    "checkVerticalKey"
                } else {
                    "checkHorizontalKey"
                };
                c.extend([
                    LocalGet(0),
                    I32Const(op),
                    I32Const(slot(l, class, m, owner, prop, "I")? as i32),
                    Call(
                        l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(1),
                ]);
                for (name, desc) in [
                    (check, "(ILjava/lang/String;)I"),
                    ("firePropertyChange", "(Ljava/lang/String;II)V"),
                    ("revalidate", "()V"),
                    ("repaint", "()V"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(owner, name, desc), false)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingLabelPosition)));
            }
            "getDisabledIcon" | "getDisabledSelectedIcon" if owner == ABSTRACT_BUTTON => {
                use unjw_swing::api::laf::{DISABLED_ICON, GET_LAF, LAF, MANAGER};
                let selected = key == "getDisabledSelectedIcon";
                let target = slot(l, class, m, owner, &key[3..], ICON_TYPE)?;
                c.extend([
                    LocalGet(0),
                    I32Const(target as i32),
                    I32Const(i32::from(selected)),
                ]);
                field(
                    class,
                    slot(l, class, m, owner, "SelectedIcon", ICON_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    Call(
                        l.string_literal(&"disabledIcon".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    RefFunc(
                        l.virtual_call(
                            class,
                            &method(owner, "getDisabledIcon", "()Ljavax/swing/Icon;"),
                            false,
                        )?
                        .0,
                    ),
                    RefFunc(l.call(class, &method(MANAGER, "getLookAndFeel", GET_LAF), false)?),
                    RefFunc(
                        l.virtual_call(
                            class,
                            &method(
                                owner,
                                if selected {
                                    "getSelectedIcon"
                                } else {
                                    "getIcon"
                                },
                                "()Ljavax/swing/Icon;",
                            ),
                            false,
                        )?
                        .0,
                    ),
                    RefFunc(
                        l.virtual_call(class, &method(LAF, key, DISABLED_ICON), false)?
                            .0,
                    ),
                    RefFunc(
                        l.virtual_call(
                            class,
                            &method(
                                COMPONENT,
                                "firePropertyChange",
                                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                            ),
                            false,
                        )?
                        .0,
                    ),
                    Call(l.import(Import::SwingDisabledButtonIcon)),
                ]);
            }
            "setIcon"
            | "setPressedIcon"
            | "setSelectedIcon"
            | "setRolloverIcon"
            | "setRolloverSelectedIcon"
            | "setDisabledIcon"
            | "setDisabledSelectedIcon"
                if owner == ABSTRACT_BUTTON =>
            {
                use unjw_swing::api::resources::RESOURCE;
                let op = match key {
                    "setIcon" => 0,
                    "setPressedIcon" => 1,
                    "setSelectedIcon" => 2,
                    "setRolloverIcon" => 3,
                    "setRolloverSelectedIcon" => 4,
                    "setDisabledIcon" => 5,
                    _ => 6,
                };
                let name = &key[3..];
                let property = format!("{}{}", &name[..1].to_ascii_lowercase(), &name[1..]);
                let target = slot(l, class, m, owner, name, ICON_TYPE)?;
                c.extend([LocalGet(0), I32Const(op), I32Const(target as i32)]);
                if matches!(op, 0 | 2) {
                    let cache = slot(
                        l,
                        class,
                        m,
                        owner,
                        if op == 0 {
                            "DisabledIcon"
                        } else {
                            "DisabledSelectedIcon"
                        },
                        ICON_TYPE,
                    )?;
                    field(class, cache, 0, &mut c);
                    let resource = l.classes.load(RESOURCE)?;
                    l.type_test(resource, &mut c);
                    c.extend([
                        If(BlockType::Result(ValType::I32)),
                        I32Const(cache as i32),
                        Else,
                        I32Const(-1),
                        End,
                    ]);
                } else {
                    c.push(I32Const(-1));
                }
                c.extend([
                    LocalGet(1),
                    Call(
                        l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                ]);
                for (ty, method_name, sig) in [
                    (
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                    ),
                    (
                        owner,
                        "buttonTextChanged",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V",
                    ),
                    (owner, "setRolloverEnabled", "(Z)V"),
                    ("javax/swing/Icon", "getIconWidth", "()I"),
                    ("javax/swing/Icon", "getIconHeight", "()I"),
                    (COMPONENT, "revalidate", "()V"),
                    (owner, "isEnabled", "()Z"),
                    (owner, "isSelected", "()Z"),
                    (owner, "getModel", GET_MODEL),
                    (BUTTON_API, "isPressed", "()Z"),
                    (COMPONENT, "repaint", "()V"),
                ] {
                    let target = method(ty, method_name, sig);
                    c.push(RefFunc(if method_name == "buttonTextChanged" {
                        l.special_call(class, &target, false)?.0
                    } else {
                        l.virtual_call(
                            class,
                            &target,
                            matches!(ty, BUTTON_API | "javax/swing/Icon"),
                        )?
                        .0
                    }));
                }
                c.push(Call(l.import(Import::SwingButtonIcon)));
            }
            "setIcon" | "setDisabledIcon" | "getDisabledIcon" if owner == LABEL => {
                let op = match key {
                    "setIcon" => 0,
                    "setDisabledIcon" => 1,
                    _ => 2,
                };
                let property = if op == 0 { "icon" } else { "disabledIcon" };
                c.extend([
                    LocalGet(0),
                    I32Const(op),
                    if op == 2 {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(1)
                    },
                    Call(
                        l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                ]);
                for (name, ty) in [
                    ("Icon", ICON_TYPE),
                    ("DisabledIcon", ICON_TYPE),
                    ("disabledIconSet", "Z"),
                ] {
                    c.push(I32Const(slot(l, class, m, LABEL, name, ty)? as i32));
                }
                const AWT: &str = "java/awt/Component";
                for (ty, name, d) in [
                    (
                        LABEL,
                        "makeDisabledIcon",
                        "(Ljavax/swing/Icon;)Ljavax/swing/Icon;",
                    ),
                    (
                        AWT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                    ),
                    (
                        LABEL,
                        "iconChanged",
                        "(Ljavax/swing/Icon;Ljavax/swing/Icon;)V",
                    ),
                    ("javax/swing/Icon", "getIconWidth", "()I"),
                    ("javax/swing/Icon", "getIconHeight", "()I"),
                    (AWT, "isEnabled", "()Z"),
                    (AWT, "revalidate", "()V"),
                    (AWT, "repaint", "()V"),
                ] {
                    let target = method(ty, name, d);
                    c.push(RefFunc(if ty == LABEL {
                        l.special_call(class, &target, false)?.0
                    } else {
                        l.virtual_call(class, &target, ty == "javax/swing/Icon")?.0
                    }));
                }
                c.push(Call(l.import(Import::SwingLabelIcons)));
                if op != 2 {
                    c.push(Drop);
                }
            }
            "makeDisabledIcon" if owner == LABEL => {
                use unjw_swing::api::laf::{DISABLED_ICON, GET_LAF, LAF, MANAGER};
                c.extend([
                    Call(l.call(class, &method(MANAGER, "getLookAndFeel", GET_LAF), false)?),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(LAF, "getDisabledIcon", DISABLED_ICON),
                ]);
            }
            "iconChanged" | "buttonTextChanged" => {
                locals.push(PAYLOAD);
                field(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "accessibleContext",
                        "Ljavax/accessibility/AccessibleContext;",
                    )?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(3),
                    Call(
                        l.string_literal(
                            &"AccessibleVisibleData".encode_utf16().collect::<Vec<_>>(),
                        )
                        .1,
                    ),
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(
                        "javax/accessibility/AccessibleContext",
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            "imageUpdate" if matches!(owner, LABEL | ABSTRACT_BUTTON) => {
                use unjw_swing::api::icon::IMAGE_ICON;
                let image_icon = l.classes.load(IMAGE_ICON)?;
                locals.extend([PAYLOAD, PAYLOAD]);
                if owner == LABEL {
                    c.extend([
                        LocalGet(0),
                        invoke!("java/awt/Component", "isShowing", "()Z"),
                        I32Eqz,
                        If(EMPTY),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                }
                c.push(Block(EMPTY));
                for disabled in [false, true] {
                    if owner == ABSTRACT_BUTTON {
                        if disabled {
                            break;
                        }
                        c.extend([
                            LocalGet(0),
                            LocalGet(0),
                            invoke!(owner, "getModel", GET_MODEL),
                        ]);
                        for (ty, key) in [
                            (BUTTON_API, "isEnabled"),
                            (BUTTON_API, "isSelected"),
                            (BUTTON_API, "isPressed"),
                            (BUTTON_API, "isArmed"),
                            (owner, "isRolloverEnabled"),
                            (BUTTON_API, "isRollover"),
                        ] {
                            c.push(RefFunc(
                                l.virtual_call(class, &method(ty, key, "()Z"), ty == BUTTON_API)?
                                    .0,
                            ));
                        }
                        for key in [
                            "getIcon",
                            "getPressedIcon",
                            "getSelectedIcon",
                            "getRolloverIcon",
                            "getRolloverSelectedIcon",
                            "getDisabledIcon",
                            "getDisabledSelectedIcon",
                        ] {
                            c.push(RefFunc(
                                l.virtual_call(
                                    class,
                                    &method(owner, key, "()Ljavax/swing/Icon;"),
                                    false,
                                )?
                                .0,
                            ));
                        }
                        c.push(Call(l.import(Import::SwingObservedIcon)));
                    } else if disabled {
                        field(
                            class,
                            slot(l, class, m, LABEL, "DisabledIcon", ICON_TYPE)?,
                            0,
                            &mut c,
                        );
                    } else {
                        c.extend([
                            LocalGet(0),
                            invoke!(LABEL, "getIcon", "()Ljavax/swing/Icon;"),
                        ]);
                    }
                    c.extend([
                        LocalTee(7),
                        RefTestNonNull(HeapType::Concrete(image_icon)),
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(7),
                        invoke!(IMAGE_ICON, "getImage", "()Ljava/awt/Image;"),
                        Else,
                        RefNull(NULL_REF),
                        End,
                        LocalTee(8),
                        RefIsNull,
                        I32Eqz,
                        LocalGet(8),
                        LocalGet(1),
                        RefEq,
                        I32And,
                        BrIf(0),
                    ]);
                    if l.classes.target_release() >= 9 {
                        let multi = "java/awt/image/MultiResolutionImage";
                        let id = l.classes.load(multi)?;
                        c.push(LocalGet(8));
                        l.type_test(id, &mut c);
                        c.extend([
                            If(EMPTY),
                            LocalGet(8),
                            Call(
                                l.virtual_call(
                                    class,
                                    &method(multi, "getResolutionVariants", "()Ljava/util/List;"),
                                    true,
                                )?
                                .0,
                            ),
                            LocalGet(1),
                            Call(
                                l.virtual_call(
                                    class,
                                    &method("java/util/List", "contains", "(Ljava/lang/Object;)Z"),
                                    true,
                                )?
                                .0,
                            ),
                            BrIf(1),
                            End,
                        ]);
                    }
                }
                c.extend([I32Const(0), Return, End]);
                c.extend((0..=6).map(LocalGet));
                c.push(Call(
                    l.special_call(
                        class,
                        &method("java/awt/Component", key, &m.descriptor),
                        false,
                    )?
                    .0,
                ));
            }
            "getLabelFor" | "getDisplayedMnemonic" | "getDisplayedMnemonicIndex"
                if matches!(owner, LABEL | ABSTRACT_BUTTON) =>
            {
                let (name, desc) = match key {
                    "getLabelFor" => ("labelFor", "Ljava/awt/Component;"),
                    "getDisplayedMnemonic" => ("mnemonic", "I"),
                    _ => ("mnemonicIndex", "I"),
                };
                field(class, slot(l, class, m, owner, name, desc)?, 0, &mut c);
            }
            "checkHorizontalKey" | "checkVerticalKey"
                if matches!(owner, LABEL | ABSTRACT_BUTTON) =>
            {
                let axis = if key == "checkHorizontalKey" { 1 } else { 2 };
                c.extend([
                    I32Const(axis),
                    LocalGet(1),
                    Call(l.import(Import::SwingPlacement)),
                    I32Eqz,
                    If(EMPTY),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    LocalGet(2),
                    &mut c,
                );
                c.extend([End, LocalGet(1)]);
            }
            "accessibleLabelName" | "labelNameChanged" if owner == LABEL => {
                const CTX: &str = "javax/accessibility/AccessibleContext";
                let read = key == "accessibleLabelName";
                locals.push(PAYLOAD);
                field(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "accessibleContext",
                        "Ljavax/accessibility/AccessibleContext;",
                    )?,
                    0,
                    &mut c,
                );
                c.extend([LocalTee(next), RefIsNull, If(EMPTY)]);
                if read {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([
                    Return,
                    End,
                    LocalGet(next),
                    invoke!(CTX, "getAccessibleName", "()Ljava/lang/String;"),
                ]);
                if !read {
                    c.extend([
                        LocalGet(1),
                        RefEq,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(next),
                        Call(
                            l.string_literal(
                                &"AccessibleVisibleData".encode_utf16().collect::<Vec<_>>(),
                            )
                            .1,
                        ),
                        LocalGet(1),
                        LocalGet(next),
                        invoke!(CTX, "getAccessibleName", "()Ljava/lang/String;"),
                        invoke!(
                            CTX,
                            "firePropertyChange",
                            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                        ),
                        End,
                    ]);
                }
            }
            "updateTarget" if owner == LABEL => {
                let jc = l.classes.load(COMPONENT)?;
                let property = l
                    .string_literal(&"labeledBy".encode_utf16().collect::<Vec<_>>())
                    .1;
                for target in [1, 2] {
                    c.extend([
                        LocalGet(target),
                        RefTestNonNull(HeapType::Concrete(jc)),
                        If(EMPTY),
                    ]);
                    if target == 1 {
                        c.extend([
                            LocalGet(1),
                            Call(property),
                            invoke!(
                                COMPONENT,
                                "getClientProperty",
                                "(Ljava/lang/Object;)Ljava/lang/Object;"
                            ),
                            LocalGet(0),
                            RefEq,
                            If(EMPTY),
                        ]);
                    }
                    c.extend([
                        LocalGet(target),
                        Call(property),
                        if target == 1 {
                            RefNull(NULL_REF)
                        } else {
                            LocalGet(0)
                        },
                        invoke!(
                            COMPONENT,
                            "putClientProperty",
                            "(Ljava/lang/Object;Ljava/lang/Object;)V"
                        ),
                        End,
                    ]);
                    if target == 1 {
                        c.push(End);
                    }
                }
            }
            "setMnemonic" if owner == ABSTRACT_BUTTON && m.descriptor == "(C)V" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.import(Import::SwingButtonMnemonic)),
                    invoke!(ABSTRACT_BUTTON, "setMnemonic", "(I)V"),
                ]);
            }
            "setDisplayedMnemonic" if owner == LABEL && m.descriptor == "(C)V" => {
                c.extend([
                    LocalGet(1),
                    Call(l.import(Import::SwingMnemonicKey)),
                    LocalTee(1),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(LABEL, "setDisplayedMnemonic", "(I)V"),
                    End,
                ]);
            }
            "setText"
            | "setDisplayedMnemonic"
            | "setDisplayedMnemonicIndex"
            | "setLabelFor"
            | "syncMnemonic"
                if matches!(owner, LABEL | ABSTRACT_BUTTON) =>
            {
                if key == "setLabelFor" {
                    use unjw_swing::api::accessible::ACCESS_LABEL;
                    locals.push(PAYLOAD);
                    field(
                        class,
                        slot(l, class, m, LABEL, "labelFor", "Ljava/awt/Component;")?,
                        0,
                        &mut c,
                    );
                    c.extend([LocalGet(1), RefEq, I32Eqz, If(EMPTY)]);
                    field(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            COMPONENT,
                            "accessibleContext",
                            "Ljavax/accessibility/AccessibleContext;",
                        )?,
                        0,
                        &mut c,
                    );
                    c.extend([
                        LocalTee(next),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(ACCESS_LABEL)?)),
                        If(EMPTY),
                        LocalGet(next),
                        invoke!(ACCESS_LABEL, "clearLabelForRelation", "()V"),
                        End,
                        End,
                    ]);
                }
                let (op, name, desc, prop) = match key {
                    "syncMnemonic" => (5, "mnemonic", "I", "mnemonic"),
                    "setText" if owner == ABSTRACT_BUTTON => (4, "Text", TEXT, "text"),
                    "setText" => (0, "Text", TEXT, "text"),
                    "setDisplayedMnemonic" => (1, "mnemonic", "I", "displayedMnemonic"),
                    "setDisplayedMnemonicIndex" => {
                        (2, "mnemonicIndex", "I", "displayedMnemonicIndex")
                    }
                    _ => (3, "labelFor", "Ljava/awt/Component;", "labelFor"),
                };
                const AWT: &str = "java/awt/Component";
                c.extend([
                    LocalGet(0),
                    I32Const(op),
                    I32Const(slot(l, class, m, owner, name, desc)? as i32),
                    Call(l.string_literal(&prop.encode_utf16().collect::<Vec<_>>()).1),
                    if desc == "I" {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(1)
                    },
                ]);
                if op == 5 {
                    c.extend([
                        LocalGet(0),
                        invoke!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
                        invoke!(BUTTON_API, "getMnemonic", "()I"),
                    ]);
                } else {
                    c.push(if desc == "I" {
                        LocalGet(1)
                    } else {
                        I32Const(0)
                    });
                }
                for (ty, method_name, d) in [
                    (owner, "getText", "()Ljava/lang/String;"),
                    ("java/lang/String", "toCharArray", "()[C"),
                    (
                        owner,
                        if owner == LABEL {
                            "getDisplayedMnemonic"
                        } else {
                            "getMnemonic"
                        },
                        "()I",
                    ),
                    (owner, "setDisplayedMnemonicIndex", "(I)V"),
                    (AWT, "firePropertyChange", "(Ljava/lang/String;II)V"),
                    (
                        AWT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                    ),
                    (AWT, "revalidate", "()V"),
                    (AWT, "repaint", "()V"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, method_name, d), false)?.0,
                    ));
                }
                if owner == ABSTRACT_BUTTON {
                    c.extend([
                        RefFunc(
                            l.special_call(
                                class,
                                &method(
                                    owner,
                                    "buttonTextChanged",
                                    "(Ljava/lang/Object;Ljava/lang/Object;)V",
                                ),
                                false,
                            )?
                            .0,
                        ),
                        RefNull(wasm_encoder::RefType::FUNCREF.heap_type),
                        RefNull(wasm_encoder::RefType::FUNCREF.heap_type),
                    ]);
                } else {
                    c.extend([
                        RefFunc(
                            l.special_call(
                                class,
                                &method(
                                    LABEL,
                                    "updateTarget",
                                    "(Ljava/awt/Component;Ljava/awt/Component;)V",
                                ),
                                false,
                            )?
                            .0,
                        ),
                        RefFunc(
                            l.special_call(
                                class,
                                &method(LABEL, "accessibleLabelName", "()Ljava/lang/String;"),
                                false,
                            )?
                            .0,
                        ),
                        RefFunc(
                            l.special_call(
                                class,
                                &method(LABEL, "labelNameChanged", "(Ljava/lang/String;)V"),
                                false,
                            )?
                            .0,
                        ),
                    ]);
                }
                c.extend([
                    Call(l.import(Import::SwingLabelProperty)),
                    I32Eqz,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.push(End);
            }
            "setEnabled" if owner == COMPONENT => {
                const AWT: &str = "java/awt/Component";
                locals.push(ValType::I32);
                let enabled = l
                    .string_literal(&"enabled".encode_utf16().collect::<Vec<_>>())
                    .1;
                c.extend([
                    LocalGet(0),
                    invoke!(AWT, "isEnabled", "()Z"),
                    LocalSet(next),
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.special_call(class, &method(AWT, key, "(Z)V"), false)?.0),
                    LocalGet(0),
                    Call(enabled),
                    LocalGet(next),
                    LocalGet(1),
                    invoke!(AWT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                    LocalGet(1),
                    LocalGet(next),
                    I32Ne,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(AWT, "repaint", "()V"),
                    End,
                ]);
            }
            "getMinimumSize"
            | "getPreferredSize"
            | "getMaximumSize"
            | "contains"
            | "getBaseline"
            | "getBaselineResizeBehavior"
                if owner == COMPONENT =>
            {
                const DELEGATE: &str = "javax/swing/plaf/ComponentUI";
                const AWT: &str = "java/awt/Container";
                let ui = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?;
                let args = &m.descriptor;
                let callback = format!("(Ljavax/swing/JComponent;{}", &args[1..]);
                let fallback = l.special_call(class, &method(AWT, key, args), false)?.0;
                let delegate = l
                    .virtual_call(class, &method(DELEGATE, key, &callback), false)?
                    .0;
                if key.ends_with("Size") {
                    let check = format!("is{}Set", &key[3..]);
                    c.extend([LocalGet(0), invoke!(AWT, &check, "()Z"), LocalGet(0)]);
                    field(class, ui, 0, &mut c);
                    c.extend([
                        RefFunc(delegate),
                        RefFunc(fallback),
                        Call(l.import(Import::SwingComponentSize)),
                    ]);
                } else {
                    if key == "getBaseline" {
                        c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(fallback), Drop]);
                    }
                    field(class, ui, 0, &mut c);
                    c.extend([
                        RefIsNull,
                        If(BlockType::Result(if key == "getBaselineResizeBehavior" {
                            PAYLOAD
                        } else {
                            ValType::I32
                        })),
                    ]);
                    if key == "getBaseline" {
                        c.push(I32Const(-1));
                    } else {
                        c.extend((0..next).map(LocalGet));
                        c.push(Call(fallback));
                    }
                    c.push(Else);
                    field(class, ui, 0, &mut c);
                    c.extend((0..next).map(LocalGet));
                    c.extend([Call(delegate), End]);
                }
            }
            "computeVisibleRect" | "getVisibleRect" => {
                const RECT: &str = "java/awt/Rectangle";
                const AWT: &str = "java/awt/Component";
                if key == "getVisibleRect" {
                    let id = l.allocate(class, RECT)?;
                    let init = l
                        .construct(class, &method(RECT, "<init>", "()V"), id, id)?
                        .context("visible rectangle")?;
                    locals.push(PAYLOAD);
                    c.extend([
                        l.new_object(id),
                        LocalTee(1),
                        Call(init),
                        LocalGet(0),
                        LocalGet(1),
                        invoke!(COMPONENT, "computeVisibleRect", "(Ljava/awt/Rectangle;)V"),
                        LocalGet(1),
                    ]);
                } else {
                    nonnull(1, l, &mut c);
                    c.extend([LocalGet(0), LocalGet(1)]);
                    for name in ["java/awt/Window", "java/applet/Applet"] {
                        let id = l.classes.load(name)?;
                        c.push(Call(l.class_mirror(id).1));
                    }
                    for (ty, name, desc) in [
                        (AWT, "getParent", "()Ljava/awt/Container;"),
                        ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                        (AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                    ] {
                        c.push(RefFunc(
                            l.virtual_call(class, &method(ty, name, desc), false)?.0,
                        ));
                    }
                    for field_name in ["x", "y", "width", "height"] {
                        c.push(I32Const(slot(l, class, m, RECT, field_name, "I")? as i32));
                    }
                    c.extend([
                        RefFunc(
                            l.virtual_call(class, &method(RECT, "setBounds", "(IIII)V"), false)?
                                .0,
                        ),
                        Call(l.import(Import::SwingVisibleRectangle)),
                    ]);
                }
            }
            "setBorder" if owner == COMPONENT => {
                use unjw_swing::api::resources::{BORDER, GET_INSETS};
                let idx = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "Border",
                    "Ljavax/swing/border/Border;",
                )?;
                locals.push(PAYLOAD);
                field(class, idx, 0, &mut c);
                let get = l
                    .virtual_call(class, &method(BORDER, "getBorderInsets", GET_INSETS), true)?
                    .0;
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, idx),
                    LocalGet(0),
                    Call(
                        l.string_literal(&"border".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(1),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    RefIsNull,
                    LocalGet(2),
                    RefIsNull,
                    I32Or,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet(1),
                    LocalGet(0),
                    Call(get),
                    LocalGet(2),
                    LocalGet(0),
                    Call(get),
                    invoke!("java/awt/Insets", "equals", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    End,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(COMPONENT, "revalidate", "()V"),
                    End,
                    LocalGet(0),
                    invoke!(COMPONENT, "repaint", "()V"),
                    End,
                ]);
            }
            "getInsets" => {
                use unjw_swing::api::resources::{
                    ABSTRACT_BORDER, BORDER, FILL_INSETS, GET_INSETS,
                };
                let border = slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "Border",
                    "Ljavax/swing/border/Border;",
                )?;
                locals.push(PAYLOAD);
                let reuse = next == 2;
                if reuse {
                    const INSETS: &str = "java/awt/Insets";
                    let id = l.allocate(class, INSETS)?;
                    let init = l
                        .construct(class, &method(INSETS, "<init>", "(IIII)V"), id, id)?
                        .context("component insets")?;
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        l.new_object(id),
                        LocalTee(1),
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        Call(init),
                        End,
                    ]);
                }
                field(class, border, 0, &mut c);
                c.extend([LocalTee(next), RefIsNull, If(EMPTY)]);
                if reuse {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        invoke!("java/awt/Insets", "set", "(IIII)V"),
                    ]);
                    c.push(LocalGet(1));
                } else {
                    c.extend([
                        LocalGet(0),
                        Call(
                            l.special_call(
                                class,
                                &method("java/awt/Container", key, &m.descriptor),
                                false,
                            )?
                            .0,
                        ),
                    ]);
                }
                c.extend([Return, End]);
                if reuse {
                    let id = l.classes.load(ABSTRACT_BORDER)?;
                    c.extend([
                        LocalGet(next),
                        RefTestNonNull(HeapType::Concrete(id)),
                        If(EMPTY),
                        LocalGet(next),
                        LocalGet(0),
                        LocalGet(1),
                        invoke!(ABSTRACT_BORDER, "getBorderInsets", FILL_INSETS),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(next),
                    LocalGet(0),
                    Call(
                        l.virtual_call(
                            class,
                            &method(BORDER, "getBorderInsets", GET_INSETS),
                            true,
                        )?
                        .0,
                    ),
                ]);
            }
            "createToolTip" => {
                let tip = l.allocate(class, TIP)?;
                let init = l
                    .construct(class, &method(TIP, "<init>", "()V"), tip, tip)?
                    .context("tooltip")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(tip),
                    LocalTee(1),
                    Call(init),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(TIP, "setComponent", "(Ljavax/swing/JComponent;)V"),
                    LocalGet(1),
                ]);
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
                    use unjw_swing::api::accessible::BASE_CONTEXT;
                    locals.extend([PAYLOAD, PAYLOAD]);
                    c.extend([
                        LocalGet(2),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                        LocalSet(next + 1),
                        Else,
                        LocalGet(next),
                        LocalGet(1),
                        LocalGet(2),
                        invoke!(
                            MAP,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        LocalSet(next + 1),
                        End,
                    ]);
                    c.extend([
                        LocalGet(next + 1),
                        RefIsNull,
                        LocalGet(2),
                        RefIsNull,
                        I32And,
                        If(EMPTY),
                        Return,
                        End,
                        Call(
                            l.string_literal(&"labeledBy".encode_utf16().collect::<Vec<_>>())
                                .1,
                        ),
                        LocalGet(1),
                        invoke!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        LocalGet(next + 1),
                        LocalGet(2),
                        RefEq,
                        I32Eqz,
                        I32And,
                        If(EMPTY),
                    ]);
                    field(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            COMPONENT,
                            "accessibleContext",
                            "Ljavax/accessibility/AccessibleContext;",
                        )?,
                        0,
                        &mut c,
                    );
                    c.extend([
                        LocalTee(next + 2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(BASE_CONTEXT)?)),
                        If(EMPTY),
                        LocalGet(next + 2),
                        invoke!(BASE_CONTEXT, "clearLabelRelation", "()V"),
                        End,
                        End,
                        LocalGet(0),
                        LocalGet(1),
                        invoke!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                        LocalGet(next + 1),
                        LocalGet(2),
                        invoke!(
                            "java/awt/Component",
                            "firePropertyChange",
                            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                        ),
                    ]);
                }
            }
            "createChangeListener" | "createActionListener" | "createItemListener" => {
                let relay = slot(
                    l,
                    class,
                    m,
                    owner,
                    "relay",
                    "Ljavax/swing/UnjwButtonListener;",
                )?;
                let id = l.allocate(class, RELAY)?;
                let button = slot(l, class, m, RELAY, "button", "Ljavax/swing/AbstractButton;")?;
                locals.push(PAYLOAD);
                field(class, relay, 0, &mut c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(1),
                    cast(id),
                    LocalGet(0),
                    store(id, button),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, relay),
                    End,
                    LocalGet(1),
                ]);
            }
            "modelChanged" => {
                c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
                set!(owner, "mnemonic", "I", I32Const(0));
                c.extend([
                    Else,
                    LocalGet(0),
                    invoke!(owner, "syncMnemonic", "()V"),
                    LocalGet(0),
                    LocalGet(2),
                    invoke!(BUTTON_API, "isEnabled", "()Z"),
                    Call(
                        l.special_call(class, &method(COMPONENT, "setEnabled", "(Z)V"), false)?
                            .0,
                    ),
                    End,
                    LocalGet(0),
                ]);
                c.extend([
                    Call(
                        l.string_literal(&"model".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(1),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    invoke!(COMPONENT, "repaint", "()V"),
                    End,
                ]);
            }
            "getModel" => {
                field(
                    class,
                    slot(l, class, m, owner, "model", "Ljavax/swing/ButtonModel;")?,
                    0,
                    &mut c,
                );
            }
            "setModel" => {
                let listeners = [
                    ("Change", LISTENER),
                    ("Action", ACTION_LISTENER),
                    ("Item", ITEM_LISTENER),
                ];
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    invoke!(owner, "getModel", GET_MODEL),
                    LocalGet(1),
                    I32Const(
                        slot(l, class, m, owner, "model", "Ljavax/swing/ButtonModel;")? as i32,
                    ),
                ]);
                for (name, ty) in listeners {
                    c.push(I32Const(slot(
                        l,
                        class,
                        m,
                        owner,
                        &format!("{}Listener", name.to_ascii_lowercase()),
                        &format!("L{ty};"),
                    )? as i32));
                }
                for op in ["remove", "create", "add"] {
                    for (kind, ty) in listeners {
                        let create = op == "create";
                        let desc = if create {
                            format!("()L{ty};")
                        } else {
                            format!("(L{ty};)V")
                        };
                        let target = method(
                            if create { owner } else { BUTTON_API },
                            &format!("{op}{kind}Listener"),
                            &desc,
                        );
                        c.push(RefFunc(l.virtual_call(class, &target, !create)?.0));
                    }
                }
                c.extend([
                    RefFunc(
                        l.special_call(
                            class,
                            &method(
                                owner,
                                "modelChanged",
                                "(Ljavax/swing/ButtonModel;Ljavax/swing/ButtonModel;)V",
                            ),
                            false,
                        )?
                        .0,
                    ),
                    Call(l.import(Import::SwingButtonModel)),
                ]);
            }
            "addImpl" | "setLayout" if owner == ABSTRACT_BUTTON => {
                use unjw_swing::api::size::OVERLAY;
                let explicit = slot(l, class, m, owner, "layoutSet", "Z")?;
                if key == "setLayout" {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        I32Const(1),
                        store(class, explicit),
                    ]);
                } else {
                    let ty = l.allocate(class, OVERLAY)?;
                    let init = l
                        .construct(
                            class,
                            &method(OVERLAY, "<init>", "(Ljava/awt/Container;)V"),
                            ty,
                            ty,
                        )?
                        .context("button overlay")?;
                    locals.push(PAYLOAD);
                    field(class, explicit, 0, &mut c);
                    c.extend([
                        I32Eqz,
                        If(EMPTY),
                        l.new_object(ty),
                        LocalTee(next),
                        LocalGet(0),
                        Call(init),
                        LocalGet(0),
                        LocalGet(next),
                        invoke!(owner, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                        End,
                    ]);
                }
                c.extend((0..next).map(LocalGet));
                c.push(Call(
                    l.special_call(
                        class,
                        &method("java/awt/Container", key, &m.descriptor),
                        false,
                    )?
                    .0,
                ));
            }
            "paintBorder" if owner == ABSTRACT_BUTTON => {
                c.extend([
                    LocalGet(0),
                    invoke!(owner, "isBorderPainted", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(COMPONENT, key, &m.descriptor), false)?
                            .0,
                    ),
                    End,
                ]);
            }
            "removeNotify" if owner == ABSTRACT_BUTTON => {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method(COMPONENT, key, &m.descriptor), false)?
                            .0,
                    ),
                    LocalGet(0),
                    invoke!(owner, "isRolloverEnabled", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(owner, "getModel", GET_MODEL),
                    I32Const(0),
                    invoke!(BUTTON_API, "setRollover", "(Z)V"),
                    End,
                ]);
            }
            "getState" if owner == CHECK_ITEM => {
                c.extend([LocalGet(0), invoke!(ABSTRACT_BUTTON, "isSelected", "()Z")])
            }
            "setState" if owner == CHECK_ITEM => c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(ABSTRACT_BUTTON, "setSelected", "(Z)V"),
            ]),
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
            "getMargin" | "setMargin" => {
                use unjw_swing::api::resources::RESOURCE;
                let margin = slot(l, class, m, ABSTRACT_BUTTON, "margin", "Ljava/awt/Insets;")?;
                if key == "getMargin" {
                    locals.push(PAYLOAD);
                    field(class, margin, 0, &mut c);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        RefNull(NULL_REF),
                        Else,
                        LocalGet(1),
                        invoke!("java/awt/Insets", "clone", "()Ljava/lang/Object;"),
                        End,
                    ]);
                } else {
                    let cache = slot(
                        l,
                        class,
                        m,
                        ABSTRACT_BUTTON,
                        "defaultMargin",
                        "Ljava/awt/Insets;",
                    )?;
                    let resource = l.classes.load(RESOURCE)?;
                    c.extend([LocalGet(0), I32Const(margin as i32), I32Const(cache as i32)]);
                    field(class, margin, 0, &mut c);
                    field(class, margin, 0, &mut c);
                    l.type_test(resource, &mut c);
                    c.extend([LocalGet(1), LocalGet(1)]);
                    l.type_test(resource, &mut c);
                    field(class, cache, 0, &mut c);
                    c.push(Call(
                        l.string_literal(&"margin".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ));
                    for (ty, name, desc) in [
                        (
                            COMPONENT,
                            "firePropertyChange",
                            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                        ),
                        ("java/awt/Insets", "equals", "(Ljava/lang/Object;)Z"),
                        (COMPONENT, "revalidate", "()V"),
                        (COMPONENT, "repaint", "()V"),
                    ] {
                        c.push(RefFunc(
                            l.virtual_call(class, &method(ty, name, desc), false)?.0,
                        ));
                    }
                    c.push(Call(l.import(Import::SwingButtonMargin)));
                }
            }
            "getMultiClickThreshhold" | "setMultiClickThreshhold" => {
                let index = slot(l, class, m, owner, "threshold", "J")?;
                if key.starts_with("get") {
                    field(class, index, 0, &mut c);
                } else {
                    c.extend([LocalGet(1), I64Const(0), I64LtS, If(EMPTY)]);
                    let message = l
                        .string_literal(
                            &"threshold must be >= 0".encode_utf16().collect::<Vec<_>>(),
                        )
                        .1;
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        Call(message),
                        &mut c,
                    );
                    c.extend([
                        End,
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, index),
                    ]);
                }
            }
            "getMnemonic" => field(class, slot(l, class, m, owner, "mnemonic", "I")?, 0, &mut c),
            "setEnabled" | "isEnabled" | "getActionCommand" | "setActionCommand" | "isSelected"
            | "setSelected" | "setMnemonic" => {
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
                if key == "setMnemonic" {
                    c.extend([LocalGet(0), invoke!(ABSTRACT_BUTTON, "syncMnemonic", "()V")]);
                }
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
                let prop = if prop == "Label" && owner != POPUP_MENU {
                    "Text"
                } else {
                    prop
                };
                let ty = if next == 1 {
                    &m.descriptor[2..]
                } else {
                    &m.descriptor[1..m.descriptor.len() - 2]
                };
                let index = slot(l, class, m, owner, prop, ty)?;
                if next == 1 {
                    field(class, index, 0, &mut c);
                } else {
                    if prop == "Orientation" {
                        validate_placement(l, 0, &mut c)
                    } else if prop.starts_with("Horizontal") {
                        validate_placement(l, 1, &mut c)
                    } else if prop.starts_with("Vertical") {
                        validate_placement(l, 2, &mut c)
                    }
                    c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
                    if matches!(prop, "RolloverIcon" | "RolloverSelectedIcon") {
                        c.extend([
                            LocalGet(0),
                            I32Const(1),
                            invoke!(ABSTRACT_BUTTON, "setRolloverEnabled", "(Z)V"),
                        ]);
                    }
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn validate_placement<R: Read + Seek>(
    l: &mut Linker<R>,
    axis: i32,
    c: &mut Vec<W<'static>>,
) {
    c.extend([
        I32Const(axis),
        LocalGet(1),
        Call(l.import(Import::SwingPlacement)),
        I32Eqz,
        If(EMPTY),
    ]);
    if axis == 0 {
        let message = "orientation must be one of: VERTICAL, HORIZONTAL";
        let text = l
            .string_literal(&message.encode_utf16().collect::<Vec<_>>())
            .1;
        exceptions::throw_new_with_message(
            l.exception(Builtin::IllegalArgumentException),
            Call(text),
            c,
        );
    } else {
        throw(Builtin::IllegalArgumentException, l, c)
    }
    c.push(End);
}

fn focus<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! text {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match key {
        "<init>" => (),
        "verifyTarget" => c.push(I32Const(1)),
        "shouldYieldFocus" if m.descriptor == CHECK_SOURCE => c.extend([
            LocalGet(0),
            LocalGet(1),
            invoke!(VERIFIER, "verify", CHECK_SOURCE),
        ]),
        "shouldYieldFocus" => c.extend([
            LocalGet(0),
            LocalGet(1),
            invoke!(VERIFIER, key, CHECK_SOURCE),
            If(BlockType::Result(ValType::I32)),
            LocalGet(0),
            LocalGet(2),
            invoke!(VERIFIER, "verifyTarget", CHECK_SOURCE),
            Else,
            I32Const(0),
            End,
        ]),
        "getInputVerifier" | "setInputVerifier" => {
            let index = slot(l, class, m, COMPONENT, "verifier", VERIFIER_TYPE)?;
            field(class, index, 0, &mut c);
            if key.starts_with("set") {
                locals.push(PAYLOAD);
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, index),
                    LocalGet(0),
                    text!("inputVerifier"),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(
                        "java/awt/Component",
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
        }
        "isRequestFocusEnabled"
        | "setRequestFocusEnabled"
        | "getVerifyInputWhenFocusTarget"
        | "setVerifyInputWhenFocusTarget" => {
            let verify = key.contains("Verify");
            let index = slot(
                l,
                class,
                m,
                COMPONENT,
                if verify {
                    "skipVerification"
                } else {
                    "requestFocusDisabled"
                },
                "Z",
            )?;
            if key.starts_with("set") {
                if verify {
                    locals.push(ValType::I32);
                    field(class, index, 0, &mut c);
                    c.extend([I32Eqz, LocalSet(2)]);
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    I32Eqz,
                    store(class, index),
                ]);
                if verify {
                    c.extend([
                        LocalGet(0),
                        text!("verifyInputWhenFocusTarget"),
                        LocalGet(2),
                        LocalGet(1),
                        invoke!(
                            "java/awt/Component",
                            "firePropertyChange",
                            "(Ljava/lang/String;ZZ)V"
                        ),
                    ]);
                }
            } else {
                field(class, index, 0, &mut c);
                c.push(I32Eqz);
            }
        }
        "getNextFocusableComponent" => c.extend([
            LocalGet(0),
            text!("nextFocus"),
            invoke!(
                COMPONENT,
                "getClientProperty",
                "(Ljava/lang/Object;)Ljava/lang/Object;"
            ),
            RefCastNullable(HeapType::Concrete(l.classes.load("java/awt/Component")?)),
        ]),
        "setNextFocusableComponent" => c.extend([
            LocalGet(0),
            text!("nextFocus"),
            LocalGet(1),
            invoke!(
                COMPONENT,
                "putClientProperty",
                "(Ljava/lang/Object;Ljava/lang/Object;)V"
            ),
        ]),
        "requestDefaultFocus" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!("java/awt/Container", "isFocusCycleRoot", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                Else,
                LocalGet(0),
                invoke!(
                    "java/awt/Component",
                    "getFocusCycleRootAncestor",
                    "()Ljava/awt/Container;"
                ),
                End,
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                invoke!(
                    "java/awt/Container",
                    "getFocusTraversalPolicy",
                    "()Ljava/awt/FocusTraversalPolicy;"
                ),
                LocalGet(1),
                invoke!(
                    "java/awt/FocusTraversalPolicy",
                    "getDefaultComponent",
                    "(Ljava/awt/Container;)Ljava/awt/Component;"
                ),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                invoke!("java/awt/Component", "requestFocus", "()V"),
                I32Const(1),
            ]);
        }
        "grabFocus" => c.extend([LocalGet(0), invoke!(COMPONENT, "requestFocus", "()V")]),
        "requestFocus" | "requestFocusInWindow" => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(COMPONENT, "acceptsFocus", "()Z"), false)?
                        .0,
                ),
                I32Eqz,
                If(EMPTY),
            ]);
            let result = m.descriptor.ends_with('Z');
            if result {
                c.push(I32Const(0));
            }
            c.extend([
                Return,
                End,
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &if result {
                            method("java/awt/Component", "requestFocusInWindow", "()Z")
                        } else {
                            method("java/awt/Component", "requestFocus", "()V")
                        },
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        "acceptsFocus" => {
            const KFM: &str = "java/awt/KeyboardFocusManager";
            let state = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: COMPONENT.into(),
                        name: "verifying".into(),
                        descriptor: "Ljavax/swing/JComponent;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            let component = l.classes.load(COMPONENT)?;
            c.extend([
                LocalGet(0),
                invoke!(COMPONENT, "getVerifyInputWhenFocusTarget", "()Z"),
                I32Eqz,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                Call(l.call(
                    class,
                    &method(
                        KFM,
                        "getCurrentKeyboardFocusManager",
                        "()Ljava/awt/KeyboardFocusManager;",
                    ),
                    false,
                )?),
                invoke!(KFM, "getPermanentFocusOwner", "()Ljava/awt/Component;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(component)),
                I32Eqz,
                LocalGet(1),
                LocalGet(0),
                RefEq,
                I32Or,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(1),
                invoke!(
                    COMPONENT,
                    "getInputVerifier",
                    "()Ljavax/swing/InputVerifier;"
                ),
                LocalTee(2),
                RefIsNull,
                GlobalGet(state),
                LocalTee(3),
                LocalGet(1),
                RefEq,
                I32Or,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(1),
                GlobalSet(state),
                Block(EMPTY),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                LocalGet(0),
                invoke!(VERIFIER, "shouldYieldFocus", CHECK_BOTH),
                LocalSet(4),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalGet(3),
                GlobalSet(state),
                Throw(exceptions::TAG),
                End,
                LocalGet(3),
                GlobalSet(state),
                LocalGet(4),
            ]);
        }
        _ => bail!("unexpected focus method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
