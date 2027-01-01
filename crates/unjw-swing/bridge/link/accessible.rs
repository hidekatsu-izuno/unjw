//! Expose the AWT container context to Swing and delegate application queries.
use super::*;
use unjw_swing::api::{
    accessible::*,
    button::BUTTON_API,
    combo,
    component::{
        ABSTRACT_BUTTON, CHECK, CHECK_ITEM, COMPONENT, LABEL, MENU_ITEM, POPUP_MENU, PUSH, RADIO,
        RADIO_ITEM, SWITCH, TIP,
    },
    frame,
    icon::CONTEXT,
    menu::SUBMENU,
    range_controls::{BAR as PROGRESS, BOUNDED, READ_RANGE, SCROLL, SLIDER},
    renderer::PANE,
    resources::{COMPOUND_BORDER, TITLED},
    root::MENU as BAR,
    scroll,
    size::{BOX, FILLER},
    split::PANE as SPLIT,
    viewport,
};
const EMPTY: BlockType = BlockType::Empty;
const ACCESS: &str = "javax/accessibility/Accessible";
const CTX: &str = "javax/accessibility/AccessibleContext";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    if m.class == text_ops::NOTIFY {
        return super::text_access::notify(l, class, m, c);
    }
    if matches!(m.class.as_str(), LABEL_KEY | BUTTON_KEY) {
        return key_binding(l, class, m, c);
    }
    if matches!(m.class.as_str(), FOCUS_HANDLER | CHILD_HANDLER) {
        return handler(l, class, m, c);
    }
    let &(owner, context, role) = BINDINGS
        .iter()
        .find(|(o, ty, _)| *o == m.class || *ty == m.class)
        .context("accessible component")?;
    let name = m.name.as_str();
    let desc = m.descriptor.as_str();
    if m.class == unjw_swing::api::spinner_editor::ACCESS && name != "getAccessibleRole" {
        return super::spinner_editor::accessible(l, class, m, c);
    }
    if matches!(owner, SUBMENU | BAR)
        && (name.contains("AccessibleSelection")
            || name == "isAccessibleChildSelected"
            || (owner == SUBMENU
                && matches!(name, "getAccessibleChildrenCount" | "getAccessibleChild")))
    {
        return super::menu_access::bind(l, class, m, owner);
    }
    use unjw_swing::api::text;
    if matches!(
        owner,
        text::TEXT_COMPONENT | text::INPUT | text::AREA | text::PASSWORD
    ) && !matches!(
        name,
        "<init>" | "getAccessibleContext" | "getAccessibleRole"
    ) {
        return super::text_access::bind(l, class, m, c);
    }
    let awt = matches!(owner, COMPONENT | PANE | BOX);
    let base = match owner {
        text::AREA | text::INPUT => ACCESS_TEXT,
        text::PASSWORD => ACCESS_FIELD,
        PUSH | SWITCH | MENU_ITEM => ACCESS_BUTTON,
        CHECK_ITEM | RADIO_ITEM | SUBMENU => ACCESS_ITEM,
        CHECK | RADIO => ACCESS_TOGGLE,
        FILLER => AWT_COMPONENT_CONTEXT,
        _ if awt => AWT_CONTEXT,
        _ => BASE_CONTEXT,
    };
    macro_rules! invoke {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! component {
        () => {
            field(
                class,
                read_slot(
                    l,
                    class,
                    m,
                    BASE_CONTEXT,
                    "component",
                    "Ljavax/swing/JComponent;",
                )?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! constant {
        ($ty:expr,$key:expr) => {{
            let id = l.classes.load($ty)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $ty.into(),
                        name: $key.into(),
                        descriptor: format!("L{};", $ty),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(index)]);
        }};
    }
    macro_rules! present {
        () => {
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
        };
    }
    match name {
        "getAccessibleContext" => {
            let cache = slot(
                l,
                class,
                m,
                if matches!(
                    owner,
                    PANE | unjw_swing::api::chooser_extras::FILE
                        | unjw_swing::api::chooser_extras::COLOR
                ) {
                    owner
                } else {
                    COMPONENT
                },
                "accessibleContext",
                CONTEXT,
            )?;
            let id = l.allocate(class, context)?;
            let init = l
                .construct(
                    class,
                    &method(context, "<init>", &format!("(L{owner};)V")),
                    id,
                    id,
                )?
                .context("accessible context")?;
            locals.push(PAYLOAD);
            field(class, cache, 0, &mut c);
            c.extend([
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, cache),
                End,
            ]);
            field(class, cache, 0, &mut c);
        }
        "<init>" => {
            let parent = l.classes.load(base)?;
            let desc = if base == ACCESS_TEXT {
                "(Ljavax/swing/text/JTextComponent;)V"
            } else if base == ACCESS_FIELD {
                "(Ljavax/swing/JTextField;)V"
            } else if base == ACCESS_BUTTON {
                "(Ljavax/swing/AbstractButton;)V"
            } else if base == ACCESS_ITEM {
                "(Ljavax/swing/JMenuItem;)V"
            } else if base == ACCESS_TOGGLE {
                "(Ljavax/swing/JToggleButton;)V"
            } else if base == AWT_COMPONENT_CONTEXT {
                "(Ljava/awt/Component;)V"
            } else if awt {
                "(Ljava/awt/Container;)V"
            } else {
                "(Ljavax/swing/JComponent;)V"
            };
            if let Some(init) = l.construct(class, &method(base, "<init>", desc), parent, class)? {
                c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            }
            if owner == SLIDER {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    invoke!(SLIDER, "getModel", READ_RANGE),
                    Call(
                        l.virtual_call(class, &method(BOUNDED, "getValue", "()I"), true)?
                            .0,
                    ),
                    store(class, slot(l, class, m, context, "oldModelValue", "I")?),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        SLIDER,
                        "addChangeListener",
                        "(Ljavax/swing/event/ChangeListener;)V"
                    ),
                ]);
            }
            if owner == text::TEXT_COMPONENT {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    invoke!(text::TEXT_COMPONENT, "getDocument", text::GET_DOC),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    invoke!(ACCESS_TEXT, "trackDocument", text::SET_DOC),
                    End,
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        text::TEXT_COMPONENT,
                        "addCaretListener",
                        "(Ljavax/swing/event/CaretListener;)V"
                    ),
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    invoke!(ACCESS_TEXT, "getCaretPosition", "()I"),
                    store(class, slot(l, class, m, ACCESS_TEXT, "caretPos", "I")?),
                ]);
            }
            if owner == scroll::PANE {
                locals.push(PAYLOAD);
                c.extend([LocalGet(0), invoke!(scroll::ACCESS, "resetViewPort", "()V")]);
                for k in ["getHorizontalScrollBar", "getVerticalScrollBar"] {
                    c.extend([
                        LocalGet(1),
                        invoke!(scroll::PANE, k, scroll::GET_BAR),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(2),
                        invoke!(
                            scroll::ACCESS,
                            "setScrollBarRelations",
                            "(Ljavax/swing/JScrollBar;)V"
                        ),
                        End,
                    ]);
                }
            }
            if owner == MENU_ITEM {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        ABSTRACT_BUTTON,
                        "addChangeListener",
                        "(Ljavax/swing/event/ChangeListener;)V"
                    ),
                ]);
            }
            if owner == POPUP_MENU {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        "java/awt/Component",
                        "addPropertyChangeListener",
                        "(Ljava/beans/PropertyChangeListener;)V"
                    ),
                ]);
            }
            if owner == SWITCH {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        ABSTRACT_BUTTON,
                        "addItemListener",
                        "(Ljava/awt/event/ItemListener;)V"
                    ),
                ]);
            }
            if owner == COMPONENT {
                let slot = slot(
                    l,
                    class,
                    m,
                    BASE_CONTEXT,
                    "component",
                    "Ljavax/swing/JComponent;",
                )?;
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, slot)]);
            }
        }
        "getAccessibleName" | "getAccessibleRole" | "getAccessibleIcon"
            if owner == LABEL || (owner == ABSTRACT_BUTTON && name == "getAccessibleIcon") =>
        {
            locals.extend([PAYLOAD, PAYLOAD]);
            let role_query = name == "getAccessibleRole";
            let icons = name == "getAccessibleIcon";
            if !icons {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(
                            class,
                            &method(BASE_CONTEXT, "getAccessibleName", STRING_GET),
                            false,
                        )?
                        .0,
                    ),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    invoke!("java/lang/String", "isEmpty", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                if role_query {
                    constant!("javax/accessibility/AccessibleRole", "LABEL");
                } else {
                    c.push(LocalGet(1));
                }
                c.extend([Return, End, End]);
            }
            component!();
            c.extend([
                invoke!(owner, "getIcon", "()Ljavax/swing/Icon;"),
                LocalTee(2),
            ]);
            if role_query {
                c.extend([RefIsNull, If(EMPTY)]);
                constant!("javax/accessibility/AccessibleRole", "LABEL");
                c.extend([Return, End]);
                constant!("javax/accessibility/AccessibleRole", "ICON");
            } else {
                let access = l.classes.load(ACCESS)?;
                l.type_test(access, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(2),
                    Call(
                        l.virtual_call(
                            class,
                            &method(ACCESS, "getAccessibleContext", CONTEXT_GET),
                            true,
                        )?
                        .0,
                    ),
                    LocalTee(2),
                ]);
                if icons {
                    let ty = l.classes.load("javax/accessibility/AccessibleIcon")?;
                    l.type_test(ty, &mut c);
                    let array = l.classes.load("[Ljavax/accessibility/AccessibleIcon;")?;
                    c.extend([
                        If(EMPTY),
                        I32Const(1),
                        l.new_array(array),
                        LocalTee(1),
                        cast(array),
                        I32Const(0),
                        LocalGet(2),
                        ArraySet(array),
                        End,
                    ]);
                } else {
                    c.extend([
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        invoke!(CTX, "getAccessibleName", STRING_GET),
                        LocalSet(1),
                        End,
                    ]);
                }
                c.extend([End, LocalGet(1)]);
            }
        }
        "getAccessibleKeyBinding" if matches!(owner, LABEL | ABSTRACT_BUTTON) => {
            let (ty, init_desc, getter) = if owner == LABEL {
                (LABEL_KEY, KEY_INIT, "getDisplayedMnemonic")
            } else {
                (BUTTON_KEY, BUTTON_KEY_INIT, "getMnemonic")
            };
            locals.extend([ValType::I32, PAYLOAD]);
            let key_class = l.allocate(class, ty)?;
            let init = l
                .construct(
                    class,
                    &method(ty, "<init>", init_desc),
                    key_class,
                    key_class,
                )?
                .context("label key binding")?;
            component!();
            c.extend([
                invoke!(owner, getter, "()I"),
                LocalTee(1),
                If(EMPTY),
                l.new_object(key_class),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                End,
                LocalGet(2),
            ]);
        }
        "getAccessibleText" if matches!(owner, LABEL | ABSTRACT_BUTTON) => {
            component!();
            c.extend([
                Call(
                    l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
            ]);
        }
        "getCharCount" if matches!(owner, LABEL | ABSTRACT_BUTTON) => c.extend([
            LocalGet(0),
            invoke!(CTX, "getAccessibleName", STRING_GET),
            invoke!("java/lang/String", "length", "()I"),
        ]),
        "getSelectedText" if matches!(owner, LABEL | ABSTRACT_BUTTON) => c.push(RefNull(NULL_REF)),
        "getCaretPosition" | "getSelectionStart" | "getSelectionEnd"
            if matches!(owner, LABEL | ABSTRACT_BUTTON) =>
        {
            c.push(I32Const(-1))
        }
        "getAccessibleRelationSet" if owner == ABSTRACT_BUTTON => {
            use unjw_swing::api::button::{BUTTON, GROUP};
            const SET: &str = "javax/accessibility/AccessibleRelationSet";
            const REL: &str = "javax/accessibility/AccessibleRelation";
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let key = l
                .string_literal(&"memberOf".encode_utf16().collect::<Vec<_>>())
                .1;
            let rel = l.allocate(class, REL)?;
            let init = l
                .construct(
                    class,
                    &method(REL, "<init>", "(Ljava/lang/String;[Ljava/lang/Object;)V"),
                    rel,
                    rel,
                )?
                .context("button group relation")?;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                LocalTee(1),
                Call(key),
                invoke!(SET, "contains", "(Ljava/lang/String;)Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            component!();
            c.extend([
                invoke!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                If(EMPTY),
                LocalGet(2),
                invoke!(BUTTON, "getGroup", "()Ljavax/swing/ButtonGroup;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                invoke!(GROUP, "getButtonCount", "()I"),
                l.new_array(array),
                LocalTee(3),
                cast(array),
                LocalGet(2),
                invoke!(GROUP, "getElements", "()Ljava/util/Enumeration;"),
            ]);
            for (method_name, signature) in [
                ("hasMoreElements", "()Z"),
                ("nextElement", "()Ljava/lang/Object;"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(
                        class,
                        &method("java/util/Enumeration", method_name, signature),
                        true,
                    )?
                    .0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingGroupMembers)),
                l.new_object(rel),
                LocalTee(4),
                Call(key),
                LocalGet(3),
                Call(init),
                LocalGet(1),
                LocalGet(4),
                invoke!(SET, "add", "(Ljavax/accessibility/AccessibleRelation;)Z"),
                Drop,
                End,
                End,
                End,
                LocalGet(1),
            ]);
        }
        "getAccessibleRelationSet" | "clearLabelRelation" | "clearLabelForRelation" => {
            const SET: &str = "javax/accessibility/AccessibleRelationSet";
            const REL: &str = "javax/accessibility/AccessibleRelation";
            let for_label = owner == LABEL;
            let key = if for_label { "labelFor" } else { "labeledBy" };
            let cached = slot(
                l,
                class,
                m,
                context,
                if for_label {
                    "labelForRelation"
                } else {
                    "labeledBy"
                },
                RELATION,
            )?;
            let key = l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(base, "getAccessibleRelationSet", RELATIONS),
                        false,
                    )?
                    .0,
                ),
                LocalSet(1),
            ]);
            if name.starts_with("clear") {
                field(class, cached, 0, &mut c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(SET, "remove", "(Ljavax/accessibility/AccessibleRelation;)Z"),
                    Drop,
                    LocalGet(0),
                    cast(class),
                    RefNull(NULL_REF),
                    store(class, cached),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    Call(key),
                    invoke!(SET, "contains", "(Ljava/lang/String;)Z"),
                    If(EMPTY),
                    LocalGet(1),
                    Return,
                    End,
                ]);
                component!();
                if for_label {
                    c.extend([
                        invoke!(LABEL, "getLabelFor", "()Ljava/awt/Component;"),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                    ]);
                } else {
                    c.extend([
                        Call(key),
                        invoke!(
                            COMPONENT,
                            "getClientProperty",
                            "(Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        LocalTee(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(LABEL)?)),
                    ]);
                }
                let rel = l.allocate(class, REL)?;
                let init = l
                    .construct(
                        class,
                        &method(REL, "<init>", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                        rel,
                        rel,
                    )?
                    .context("label relation")?;
                c.extend([
                    If(EMPTY),
                    l.new_object(rel),
                    LocalTee(3),
                    Call(key),
                    LocalGet(2),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(3),
                    store(class, cached),
                    LocalGet(1),
                    LocalGet(3),
                    invoke!(SET, "add", "(Ljavax/accessibility/AccessibleRelation;)Z"),
                    Drop,
                    End,
                    LocalGet(1),
                ]);
            }
        }
        "getAccessibleSelection" if owner == combo::BOX && desc.starts_with("()") => {
            c.push(LocalGet(0))
        }
        "getAccessibleSelection" if owner == combo::BOX => {
            locals.push(PAYLOAD);
            let popup = l.classes.load(combo::POPUP_API)?;
            c.extend([
                LocalGet(0),
                I32Const(0),
                invoke!(
                    context,
                    "getAccessibleChild",
                    "(I)Ljavax/accessibility/Accessible;"
                ),
                LocalTee(2),
            ]);
            l.type_test(popup, &mut c);
            c.extend([
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                Call(
                    l.virtual_call(
                        class,
                        &method(combo::POPUP_API, "getList", "()Ljavax/swing/JList;"),
                        true,
                    )?
                    .0,
                ),
                invoke!("javax/swing/JList", "getAccessibleContext", CONTEXT_GET),
                invoke!(
                    CTX,
                    "getAccessibleSelection",
                    "()Ljavax/accessibility/AccessibleSelection;"
                ),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method("javax/accessibility/AccessibleSelection", name, desc),
                        true,
                    )?
                    .0,
                ),
            ]);
        }
        "getAccessibleChildrenCount" | "getAccessibleChild" if owner == combo::BOX => {
            let count = name == "getAccessibleChildrenCount";
            let temp = if count { 1 } else { 2 };
            locals.push(PAYLOAD);
            component!();
            c.extend([
                invoke!(owner, "getUI", combo::UI_GET),
                LocalTee(temp),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
            ]);
            if !count {
                c.push(LocalGet(1));
            }
            c.extend([
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                Return,
                End,
                LocalGet(temp),
            ]);
            component!();
            if !count {
                c.push(LocalGet(1));
            }
            c.push(invoke!(
                combo::UI,
                name,
                if count {
                    "(Ljavax/swing/JComponent;)I"
                } else {
                    "(Ljavax/swing/JComponent;I)Ljavax/accessibility/Accessible;"
                }
            ));
        }
        "getAccessibleStateSet" if owner == BAR => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(base, name, desc), false)?.0),
        ]),
        "getAccessibleStateSet" if owner == combo::BOX => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                LocalTee(1),
            ]);
            component!();
            c.extend([
                invoke!(owner, "isPopupVisible", "()Z"),
                If(BlockType::Result(PAYLOAD)),
            ]);
            constant!("javax/accessibility/AccessibleState", "EXPANDED");
            c.push(Else);
            constant!("javax/accessibility/AccessibleState", "COLLAPSED");
            c.extend([
                End,
                invoke!(
                    "javax/accessibility/AccessibleStateSet",
                    "add",
                    "(Ljavax/accessibility/AccessibleState;)Z"
                ),
                Drop,
                LocalGet(1),
            ]);
        }
        _ if owner == combo::BOX
            && unjw_swing::choice::combo::AccessibleRequest::METHODS
                .iter()
                .any(|(k, _)| *k == name) =>
        {
            let op = unjw_swing::choice::combo::AccessibleRequest::METHODS
                .iter()
                .find(|(k, _)| *k == name)
                .unwrap()
                .1;
            component!();
            c.extend([
                I32Const(op as i32),
                if desc.starts_with("(I") {
                    LocalGet(1)
                } else {
                    I32Const(0)
                },
            ]);
            for (k, d) in [
                ("getSelectedItem", combo::GET),
                ("getSelectedIndex", "()I"),
                ("setSelectedIndex", "(I)V"),
                ("isPopupVisible", "()Z"),
                ("setPopupVisible", "(Z)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(owner, k, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingComboAccessible)));
            if desc.ends_with('V') {
                c.push(Drop);
            }
        }
        "getCurrentAccessibleValue"
        | "setCurrentAccessibleValue"
        | "getMinimumAccessibleValue"
        | "getMaximumAccessibleValue"
            if matches!(owner, frame::FRAME | frame::desktop::ICON) =>
        {
            let set = name.starts_with("set");
            if set {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            }
            if owner == frame::FRAME {
                if set {
                    component!();
                    c.extend([
                        LocalGet(1),
                        invoke!("java/lang/Number", "intValue", "()I"),
                        invoke!(owner, "setLayer", "(I)V"),
                        I32Const(1),
                    ]);
                } else {
                    match name {
                        "getMinimumAccessibleValue" => c.push(I32Const(i32::MIN)),
                        "getMaximumAccessibleValue" => c.push(I32Const(i32::MAX)),
                        _ => {
                            component!();
                            c.push(invoke!(owner, "getLayer", "()I"));
                        }
                    }
                    c.push(Call(l.call(
                        class,
                        &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                        false,
                    )?));
                }
            } else {
                const VALUE: &str = "javax/accessibility/AccessibleValue";
                let v = if set { 2 } else { 1 };
                locals.push(PAYLOAD);
                component!();
                c.extend([
                    invoke!(owner, "getInternalFrame", frame::desktop::GET),
                    invoke!(
                        frame::FRAME,
                        "getAccessibleContext",
                        "()Ljavax/accessibility/AccessibleContext;"
                    ),
                ]);
                if name.contains("Current") {
                    c.push(invoke!(
                        CTX,
                        "getAccessibleValue",
                        "()Ljavax/accessibility/AccessibleValue;"
                    ));
                }
                c.push(LocalTee(v));
                let value = l.classes.load(VALUE)?;
                l.type_test(value, &mut c);
                c.extend([If(EMPTY), LocalGet(v)]);
                if set {
                    c.push(LocalGet(1));
                }
                c.extend([
                    Call(l.virtual_call(class, &method(VALUE, name, desc), true)?.0),
                    Return,
                    End,
                    if set { I32Const(0) } else { RefNull(NULL_REF) },
                ]);
            }
        }
        "getAccessibleAction" | "getAccessibleValue" => c.push(LocalGet(0)),
        "stateChanged" if owner == SLIDER => {
            nonnull(1, l, &mut c);
            locals.push(ValType::I32);
            component!();
            let index = slot(l, class, m, context, "oldModelValue", "I")?;
            let boxed = Call(l.call(
                class,
                &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?);
            c.extend([
                invoke!(SLIDER, "getModel", READ_RANGE),
                Call(
                    l.virtual_call(class, &method(BOUNDED, "getValue", "()I"), true)?
                        .0,
                ),
                LocalSet(2),
                LocalGet(0),
                Call(
                    l.string_literal(&"AccessibleValue".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
            ]);
            field(class, index, 0, &mut c);
            c.extend([
                boxed.clone(),
                LocalGet(2),
                boxed,
                invoke!(CTX, "firePropertyChange", unjw_swing::api::action::FIRE),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, index),
            ]);
        }
        "getAccessibleActionCount" => c.push(I32Const(if owner == SLIDER { 2 } else { 1 })),
        "getAccessibleActionDescription" if owner == SLIDER => {
            for (i, text) in ["increment", "decrement"].into_iter().enumerate() {
                c.extend([
                    LocalGet(1),
                    I32Const(i as i32),
                    I32Eq,
                    If(EMPTY),
                    Call(l.string_literal(&text.encode_utf16().collect::<Vec<_>>()).1),
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(NULL_REF));
        }
        "doAccessibleAction" if owner == SLIDER => {
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32GtU,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            component!();
            field(
                class,
                read_slot(l, class, m, context, "oldModelValue", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalGet(1),
                If(BlockType::Result(ValType::I32)),
                I32Const(-1),
                Else,
                I32Const(1),
                End,
                I32Add,
                invoke!(SLIDER, "setValue", "(I)V"),
                I32Const(1),
            ]);
        }
        "getAccessibleActionDescription" => {
            c.extend([
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                Call(
                    l.string_literal(
                        &(if owner == combo::BOX {
                            "ComboBox.togglePopupText"
                        } else {
                            "AbstractButton.clickText"
                        })
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                    )
                    .1,
                ),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/UIManager",
                        "getString",
                        "(Ljava/lang/Object;)Ljava/lang/String;",
                    ),
                    false,
                )?),
                End,
            ]);
        }
        "doAccessibleAction" => {
            // doClick can suspend in Thread.sleep. Keep the virtual call on
            // the guest stack so the scheduler can resume it.
            c.extend([
                LocalGet(1),
                Call(l.import(Import::SwingAccessibleClick)),
                If(BlockType::Result(ValType::I32)),
            ]);
            component!();
            c.extend([
                invoke!(ABSTRACT_BUTTON, "doClick", "()V"),
                I32Const(1),
                Else,
                I32Const(0),
                End,
            ]);
        }
        "resetViewPort" if owner == scroll::PANE => {
            let index = slot(l, class, m, scroll::ACCESS, "viewPort", viewport::VIEW_TYPE)?;
            locals.push(PAYLOAD);
            for add in [false, true] {
                if add {
                    c.extend([LocalGet(0), cast(class)]);
                    component!();
                    c.extend([
                        invoke!(scroll::PANE, "getViewport", scroll::GET_VIEWPORT),
                        store(class, index),
                    ]);
                }
                field(class, index, 0, &mut c);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, If(EMPTY)]);
                for (target, kind, sig) in [
                    (
                        viewport::VIEW,
                        "Change",
                        "(Ljavax/swing/event/ChangeListener;)V",
                    ),
                    (
                        "java/awt/Component",
                        "PropertyChange",
                        "(Ljava/beans/PropertyChangeListener;)V",
                    ),
                ] {
                    let prefix = if add { "add" } else { "remove" };
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        invoke!(target, &format!("{prefix}{kind}Listener"), sig),
                    ]);
                }
                c.push(End);
            }
        }
        "stateChanged" if owner == scroll::PANE => {
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(0),
                Call(
                    l.string_literal(&"AccessibleVisibleData".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
            ]);
            let boxed = l.call(
                class,
                &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                false,
            )?;
            c.extend([
                I32Const(0),
                Call(boxed),
                I32Const(1),
                Call(boxed),
                invoke!(
                    CTX,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "propertyChange" if owner == scroll::PANE => {
            let event = "java/beans/PropertyChangeEvent";
            locals.push(PAYLOAD);
            for key in ["verticalScrollBar", "horizontalScrollBar"] {
                c.extend([
                    LocalGet(1),
                    invoke!(event, "getPropertyName", "()Ljava/lang/String;"),
                    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                    RefEq,
                ]);
            }
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(1),
                invoke!(event, "getNewValue", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SCROLL)?)),
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                invoke!(
                    scroll::ACCESS,
                    "setScrollBarRelations",
                    "(Ljavax/swing/JScrollBar;)V"
                ),
                End,
                End,
            ]);
        }
        "setScrollBarRelations" if owner == scroll::PANE => {
            let rel = "javax/accessibility/AccessibleRelation";
            let id = l.allocate(class, rel)?;
            let init = l
                .construct(
                    class,
                    &method(rel, "<init>", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                    id,
                    id,
                )?
                .context("scroll relation")?;
            locals.push(PAYLOAD);
            for (bar, key) in [(true, "controllerFor"), (false, "controlledBy")] {
                if bar {
                    c.extend([
                        LocalGet(1),
                        invoke!(SCROLL, "getAccessibleContext", CONTEXT_GET),
                    ]);
                } else {
                    c.push(LocalGet(0));
                }
                c.extend([
                    invoke!(
                        CTX,
                        "getAccessibleRelationSet",
                        "()Ljavax/accessibility/AccessibleRelationSet;"
                    ),
                    l.new_object(id),
                    LocalTee(2),
                    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                ]);
                if bar {
                    component!();
                } else {
                    c.push(LocalGet(1));
                }
                c.extend([
                    Call(init),
                    LocalGet(2),
                    invoke!(
                        "javax/accessibility/AccessibleRelationSet",
                        "add",
                        "(Ljavax/accessibility/AccessibleRelation;)Z"
                    ),
                    Drop,
                ]);
            }
        }
        "getAccessibleStateSet" if matches!(owner, SCROLL | SPLIT | PROGRESS | SLIDER) => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                LocalSet(1),
            ]);
            for (k, state) in [
                ("getValueIsAdjusting", "BUSY"),
                ("getOrientation", "VERTICAL"),
                ("getOrientation", "HORIZONTAL"),
            ] {
                if state == "BUSY" && owner == SPLIT {
                    continue;
                }
                component!();
                if state == "BUSY" && owner == PROGRESS {
                    c.extend([
                        invoke!(owner, "getModel", READ_RANGE),
                        Call(l.virtual_call(class, &method(BOUNDED, k, "()Z"), true)?.0),
                    ]);
                } else {
                    c.push(invoke!(
                        owner,
                        k,
                        if state == "BUSY" { "()Z" } else { "()I" }
                    ));
                }
                if (state == "HORIZONTAL" && owner != SPLIT)
                    || (state == "VERTICAL" && owner == SPLIT)
                {
                    c.push(I32Eqz);
                }
                c.extend([If(EMPTY), LocalGet(1)]);
                constant!("javax/accessibility/AccessibleState", state);
                c.extend([
                    invoke!(
                        "javax/accessibility/AccessibleStateSet",
                        "add",
                        "(Ljavax/accessibility/AccessibleState;)Z"
                    ),
                    Drop,
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        "setCurrentAccessibleValue" if matches!(owner, SCROLL | SPLIT | PROGRESS | SLIDER) => {
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            component!();
            c.extend([
                LocalGet(1),
                invoke!("java/lang/Number", "intValue", "()I"),
                invoke!(
                    owner,
                    if owner == SPLIT {
                        "setDividerLocation"
                    } else {
                        "setValue"
                    },
                    "(I)V"
                ),
                I32Const(1),
            ]);
        }
        "getMinimumAccessibleValue" | "getMaximumAccessibleValue" | "getCurrentAccessibleValue"
            if matches!(owner, SCROLL | SPLIT | PROGRESS | SLIDER) =>
        {
            component!();
            if owner == SPLIT && name != "getCurrentAccessibleValue" {
                c.push(invoke!(SPLIT, "getUI", unjw_swing::api::split::READ_UI));
                component!();
                c.push(invoke!(
                    unjw_swing::api::split::UI,
                    if name == "getMinimumAccessibleValue" {
                        "getMinimumDividerLocation"
                    } else {
                        "getMaximumDividerLocation"
                    },
                    "(Ljavax/swing/JSplitPane;)I"
                ));
            } else {
                c.push(invoke!(
                    owner,
                    match name {
                        _ if owner == SPLIT => "getDividerLocation",
                        "getMinimumAccessibleValue" => "getMinimum",
                        "getMaximumAccessibleValue" => "getMaximum",
                        _ => "getValue",
                    },
                    "()I"
                ));
                if name == "getMaximumAccessibleValue" {
                    component!();
                    if owner == SCROLL {
                        c.push(invoke!(SCROLL, "getVisibleAmount", "()I"));
                    } else {
                        c.extend([
                            invoke!(owner, "getModel", READ_RANGE),
                            Call(
                                l.virtual_call(class, &method(BOUNDED, "getExtent", "()I"), true)?
                                    .0,
                            ),
                        ]);
                    }
                    c.push(I32Sub);
                }
            }
            c.push(Call(l.call(
                class,
                &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?));
        }
        "setCurrentAccessibleValue" => {
            component!();
            c.push(LocalGet(1));
            for (ty, key, sig) in [
                ("java/lang/Number", "intValue", "()I"),
                (ABSTRACT_BUTTON, "setSelected", "(Z)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, sig), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingAccessibleButton)));
        }
        "getMinimumAccessibleValue" | "getMaximumAccessibleValue" | "getCurrentAccessibleValue" => {
            if name == "getCurrentAccessibleValue" {
                component!();
                c.push(invoke!(ABSTRACT_BUTTON, "isSelected", "()Z"));
            } else {
                c.push(I32Const(i32::from(name == "getMaximumAccessibleValue")));
            }
            c.push(Call(l.call(
                class,
                &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?));
        }
        "stateChanged" if owner == MENU_ITEM => {
            use unjw_swing::api::menu::{GET_MENU, MENUS};
            let array = l.classes.load("[Ljava/lang/Object;")?;
            locals.push(PAYLOAD);
            c.extend([I32Const(8), l.new_array(array), LocalSet(2)]);
            for (i, state) in [
                "ARMED",
                "FOCUSED",
                "PRESSED",
                "CHECKED",
                "AccessibleState",
                "AccessibleVisibleData",
                "false",
                "true",
            ]
            .iter()
            .enumerate()
            {
                c.extend([LocalGet(2), cast(array), I32Const(i as i32)]);
                match i {
                    0..=3 => constant!("javax/accessibility/AccessibleState", *state),
                    4 | 5 => c.push(Call(
                        l.string_literal(&state.encode_utf16().collect::<Vec<_>>())
                            .1,
                    )),
                    _ => c.extend([
                        I32Const(i32::from(i == 7)),
                        Call(l.call(
                            class,
                            &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                            false,
                        )?),
                    ]),
                }
                c.push(ArraySet(array));
            }
            c.push(LocalGet(0));
            component!();
            c.extend([
                I32Const(slot(l, class, m, context, "previousStates", "I")? as i32),
                Call(l.call(
                    class,
                    &method(
                        MENUS,
                        "defaultManager",
                        "()Ljavax/swing/MenuSelectionManager;",
                    ),
                    false,
                )?),
                LocalGet(2),
                cast(array),
            ]);
            for (ty, k, d) in [
                (ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                (BUTTON_API, "isArmed", "()Z"),
                ("java/awt/Component", "isFocusOwner", "()Z"),
                (BUTTON_API, "isPressed", "()Z"),
                (BUTTON_API, "isSelected", "()Z"),
                (MENUS, "getSelectedPath", GET_MENU),
                (
                    CTX,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                ),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, k, d), ty == BUTTON_API)?
                        .0,
                ));
            }
            c.push(Call(l.import(Import::SwingMenuState)));
        }
        "propertyChange" if owner == POPUP_MENU => {
            let event = "java/beans/PropertyChangeEvent";
            c.extend([
                LocalGet(1),
                invoke!(event, "getPropertyName", "()Ljava/lang/String;"),
                Call(
                    l.string_literal(&"visible".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                RefEq,
                If(EMPTY),
            ]);
            for visible in [true, false] {
                for (k, b) in [("getOldValue", !visible), ("getNewValue", visible)] {
                    c.extend([
                        LocalGet(1),
                        invoke!(event, k, "()Ljava/lang/Object;"),
                        I32Const(i32::from(b)),
                        Call(l.call(
                            class,
                            &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                            false,
                        )?),
                        RefEq,
                    ]);
                }
                c.extend([
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    Call(
                        l.string_literal(&"AccessibleState".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                ]);
                if visible {
                    c.push(RefNull(NULL_REF));
                }
                constant!("javax/accessibility/AccessibleState", "VISIBLE");
                if !visible {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([
                    invoke!(
                        CTX,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                ]);
            }
            c.push(End);
        }
        "itemStateChanged" => {
            locals.push(ValType::I32);
            component!();
            c.extend([
                invoke!(ABSTRACT_BUTTON, "isSelected", "()Z"),
                LocalSet(2),
                LocalGet(0),
                Call(
                    l.string_literal(&"AccessibleState".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
            ]);
            for old in [true, false] {
                c.push(LocalGet(2));
                if old {
                    c.push(I32Eqz);
                }
                c.push(If(BlockType::Result(PAYLOAD)));
                constant!("javax/accessibility/AccessibleState", "CHECKED");
                c.extend([Else, RefNull(NULL_REF), End]);
            }
            c.push(invoke!(
                CTX,
                "firePropertyChange",
                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
            ));
        }
        "getAccessibleStateSet" if owner == ABSTRACT_BUTTON => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                LocalSet(1),
            ]);
            for (key, state) in [
                ("isArmed", "ARMED"),
                ("isFocusOwner", "FOCUSED"),
                ("isPressed", "PRESSED"),
                ("isSelected", "CHECKED"),
            ] {
                component!();
                if matches!(key, "isArmed" | "isPressed") {
                    c.extend([
                        invoke!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                        Call(
                            l.virtual_call(class, &method(BUTTON_API, key, "()Z"), true)?
                                .0,
                        ),
                    ]);
                } else {
                    c.push(invoke!(ABSTRACT_BUTTON, key, "()Z"));
                }
                c.extend([If(EMPTY), LocalGet(1)]);
                constant!("javax/accessibility/AccessibleState", state);
                c.extend([
                    invoke!(
                        "javax/accessibility/AccessibleStateSet",
                        "add",
                        "(Ljavax/accessibility/AccessibleState;)Z"
                    ),
                    Drop,
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        "getAccessibleRole" => constant!("javax/accessibility/AccessibleRole", role),
        "getAccessibleStateSet" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(base, name, desc), false)?.0),
                LocalSet(1),
            ]);
            component!();
            c.extend([
                invoke!(COMPONENT, "isOpaque", "()Z"),
                If(EMPTY),
                LocalGet(1),
            ]);
            constant!("javax/accessibility/AccessibleState", "OPAQUE");
            c.extend([
                invoke!(
                    "javax/accessibility/AccessibleStateSet",
                    "add",
                    "(Ljavax/accessibility/AccessibleState;)Z"
                ),
                Drop,
                End,
                LocalGet(1),
            ]);
        }
        "getToolTipText" => {
            component!();
            c.push(invoke!(COMPONENT, name, desc));
        }
        "getBorderTitle" | "getTitledBorderText" => {
            if name == "getTitledBorderText" {
                locals.push(PAYLOAD);
                component!();
                c.extend([
                    invoke!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                    LocalSet(1),
                ]);
            }
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(TITLED)?)),
                If(EMPTY),
                LocalGet(1),
                invoke!(TITLED, "getTitle", STRING_GET),
                Return,
                End,
            ]);
            if name == "getBorderTitle" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPOUND_BORDER)?)),
                    If(EMPTY),
                ]);
                for side in ["getInsideBorder", "getOutsideBorder"] {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        invoke!(COMPOUND_BORDER, side, "()Ljavax/swing/border/Border;"),
                        invoke!(BASE_CONTEXT, name, desc),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        Return,
                        End,
                    ]);
                }
                c.push(End);
            }
            c.push(RefNull(NULL_REF));
        }
        "getAccessibleName" | "getAccessibleDescription" | "getAccessibleKeyBinding" => {
            locals.push(PAYLOAD);
            let key_query = name == "getAccessibleKeyBinding";
            if !key_query {
                c.extend([
                    LocalGet(0),
                    Call(l.special_call(class, &method(CTX, name, desc), false)?.0),
                ]);
                present!();
                component!();
                c.extend([
                    Call(
                        l.string_literal(&name[3..].encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    invoke!(
                        COMPONENT,
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                ]);
                present!();
                if name == "getAccessibleName" {
                    if owner == frame::FRAME {
                        component!();
                        c.extend([invoke!(frame::FRAME, "getTitle", STRING_GET), Return]);
                    }
                    if owner == ABSTRACT_BUTTON {
                        component!();
                        c.push(invoke!(ABSTRACT_BUTTON, "getText", STRING_GET));
                        present!();
                    }
                    component!();
                    c.extend([
                        RefTestNonNull(HeapType::Concrete(l.classes.load(LABEL)?)),
                        If(EMPTY),
                    ]);
                    component!();
                    c.push(invoke!(LABEL, "getText", STRING_GET));
                    present!();
                    c.push(End);
                    c.push(LocalGet(0));
                    component!();
                    c.extend([
                        invoke!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                        invoke!(BASE_CONTEXT, "getBorderTitle", BORDER_TITLE),
                    ]);
                } else if owner == TIP {
                    component!();
                    c.extend([invoke!(TIP, "getTipText", STRING_GET), Return]);
                } else {
                    c.extend([
                        LocalGet(0),
                        invoke!(BASE_CONTEXT, "getToolTipText", STRING_GET),
                    ]);
                }
                present!();
            }
            component!();
            c.extend([
                Call(
                    l.string_literal(&"labeledBy".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(1),
            ]);
            let access = l.classes.load(ACCESS)?;
            l.type_test(access, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method(ACCESS, "getAccessibleContext", CONTEXT_GET),
                        true,
                    )?
                    .0,
                ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
            ]);
            if key_query {
                let extended = "javax/accessibility/AccessibleExtendedComponent";
                c.extend([
                    invoke!(
                        CTX,
                        "getAccessibleComponent",
                        "()Ljavax/accessibility/AccessibleComponent;"
                    ),
                    LocalTee(1),
                ]);
                let id = l.classes.load(extended)?;
                l.type_test(id, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    Call(
                        l.virtual_call(class, &method(extended, name, desc), true)?
                            .0,
                    ),
                    Return,
                    End,
                ]);
            } else {
                c.extend([invoke!(CTX, name, desc), Return]);
            }
            c.extend([End, End, RefNull(NULL_REF)]);
        }
        _ => {
            c.extend((0..=l.signature(desc)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(base, name, desc), false)?.0,
            ));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn handler<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let owner = slot(l, class, m, &m.class, "context", OWNER)?;
    let key = m.name.as_str();
    if key == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, owner),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    let focus = m.class == FOCUS_HANDLER;
    field(class, owner, 0, &mut c);
    c.push(LocalSet(2));
    if focus {
        let context = l.classes.load(BASE_CONTEXT)?;
        let component = l.classes.load(COMPONENT)?;
        field(
            context,
            read_slot(
                l,
                class,
                m,
                BASE_CONTEXT,
                "component",
                "Ljavax/swing/JComponent;",
            )?,
            2,
            &mut c,
        );
        c.push(LocalSet(2));
        field(
            component,
            slot(l, class, m, COMPONENT, "accessibleContext", CONTEXT)?,
            2,
            &mut c,
        );
        c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
        let state = "javax/accessibility/AccessibleState";
        let id = l.classes.load(state)?;
        let selected = l
            .field(
                class,
                m,
                &FieldRef {
                    class: state.into(),
                    name: "FOCUSED".into(),
                    descriptor: format!("L{state};"),
                },
                true,
                false,
            )?
            .index;
        c.extend([Call(l.initialize(id)), GlobalGet(selected), LocalSet(3)]);
    } else {
        c.extend([
            LocalGet(1),
            Call(
                l.virtual_call(
                    class,
                    &method(
                        "java/awt/event/ContainerEvent",
                        "getChild",
                        "()Ljava/awt/Component;",
                    ),
                    false,
                )?
                .0,
            ),
            LocalTee(3),
        ]);
        let accessible = l.classes.load(ACCESS)?;
        l.type_test(accessible, &mut c);
        c.extend([
            I32Eqz,
            If(EMPTY),
            Return,
            End,
            LocalGet(3),
            Call(
                l.virtual_call(
                    class,
                    &method(ACCESS, "getAccessibleContext", CONTEXT_GET),
                    true,
                )?
                .0,
            ),
            LocalSet(3),
        ]);
    }
    let property = if focus {
        "AccessibleState"
    } else {
        "AccessibleChild"
    };
    c.extend([
        LocalGet(2),
        Call(
            l.string_literal(&property.encode_utf16().collect::<Vec<_>>())
                .1,
        ),
    ]);
    if matches!(key, "focusGained" | "componentAdded") {
        c.extend([RefNull(NULL_REF), LocalGet(3)]);
    } else {
        c.extend([LocalGet(3), RefNull(NULL_REF)]);
    }
    c.extend([
        Call(
            l.virtual_call(
                class,
                &method(CTX, "firePropertyChange", unjw_swing::api::action::FIRE),
                false,
            )?
            .0,
        ),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 2], c))
}
fn key_binding<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let code = slot(l, class, m, &m.class, "mnemonic", "I")?;
    match m.name.as_str() {
        "<init>" => c.extend([LocalGet(0), cast(class), LocalGet(2), store(class, code)]),
        "getAccessibleKeyBindingCount" => c.push(I32Const(1)),
        "getAccessibleKeyBinding" => {
            c.extend([LocalGet(1), If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
            field(class, code, 0, &mut c);
            c.extend([
                I32Const(0),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/KeyStroke",
                        "getKeyStroke",
                        "(II)Ljavax/swing/KeyStroke;",
                    ),
                    false,
                )?),
            ]);
        }
        _ => bail!("unknown label key binding"),
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}
