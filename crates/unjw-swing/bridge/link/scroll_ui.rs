//! Guest listener registration for the scroll pane UI.
use super::*;
use unjw_swing::api::{
    range_controls::{BOUNDED, READ_RANGE, SCROLL},
    scroll::*,
    spinner::CHANGE_DESC,
    viewport::{GET_POINT, GET_SIZE, SET_POINT, VIEW},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const METAL: &str = "javax/swing/plaf/metal/MetalScrollPaneUI";
const COMPONENT: &str = "javax/swing/JComponent";
use unjw_swing::api::resources::SCROLL_BORDER;
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($ty:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($ty, $k, $d), $ty == BOUNDED)?
                .0
        };
    }
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(vf!($ty, $k, $d))
        };
    }
    macro_rules! read {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, &m.class, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! set {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, BASIC, $k, $d)?),
            ])
        };
    }
    macro_rules! metal {
        () => {
            RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?))
        };
    }
    macro_rules! free_standing {
        ($add:expr) => {{
            c.push(Call(
                l.string_literal(
                    &"JScrollBar.isFreeStanding"
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                )
                .1,
            ));
            if $add {
                read!("scrollpane", PANE_TYPE);
                c.extend([
                    call!(PANE, "getBorder", GET_BORDER),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SCROLL_BORDER)?)),
                    I32Eqz,
                    Call(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                ]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.push(call!(
                COMPONENT,
                "putClientProperty",
                "(Ljava/lang/Object;Ljava/lang/Object;)V"
            ));
        }};
    }
    if m.class == HANDLER {
        let event = "java/beans/PropertyChangeEvent";
        locals.extend([PAYLOAD, PAYLOAD]);
        read!("delegate", UI_TYPE);
        c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
        if key == "stateChanged" {
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                call!(BASIC, "updateScrollPosition", UPDATE),
            ]);
        } else {
            c.extend([
                LocalGet(1),
                call!(event, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(3),
            ]);
            c.extend([
                LocalGet(2),
                metal!(),
                If(EMPTY),
                Call(
                    l.string_literal(&"border".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(3),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(2),
                call!(BASIC, "refreshScrollBars", "()V"),
                Return,
                End,
                End,
            ]);
            // The delegate listens to the historical *DisplayPolicy names.
            // JScrollPane's current *Policy setters fire different events.
            for (prop, hook) in [
                ("verticalScrollBarDisplayPolicy", "updateScrollBarDisplayPolicy"),
                ("horizontalScrollBarDisplayPolicy", "updateScrollBarDisplayPolicy"),
                ("viewport", "updateViewport"),
                ("columnHeader", "updateColumnHeader"),
                ("rowHeader", "updateRowHeader"),
            ] {
                c.extend([
                    Call(l.string_literal(&prop.encode_utf16().collect::<Vec<_>>()).1),
                    LocalGet(3),
                    RefEq,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(BASIC, hook, "(Ljava/beans/PropertyChangeEvent;)V"),
                    Return,
                    End,
                ]);
            }
            for (i, prop) in [
                "viewport",
                "verticalScrollBar",
                "horizontalScrollBar",
                "model",
            ]
            .into_iter()
            .enumerate()
            .skip(1)
            {
                c.extend([
                    Call(l.string_literal(&prop.encode_utf16().collect::<Vec<_>>()).1),
                    LocalGet(3),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                for (flag, getter) in [(0, "getOldValue"), (1, "getNewValue")] {
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        call!(event, getter, "()Ljava/lang/Object;"),
                        I32Const(i as i32),
                        I32Const(flag),
                        call!(BASIC, "attach", ATTACH),
                    ]);
                }
                c.extend([Return, End]);
            }
        }
    } else {
        match key {
            "refreshScrollBars" => {
                locals.push(PAYLOAD);
                for getter in ["getVerticalScrollBar", "getHorizontalScrollBar"] {
                    read!("scrollpane", PANE_TYPE);
                    c.extend([
                        call!(PANE, getter, GET_BAR),
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(1),
                    ]);
                    free_standing!(true);
                    c.push(End);
                }
            }
            "installUI" => {
                set!("scrollpane", PANE_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "installDefaults", SYNC),
                ]);
                let border = l.allocate(class, SCROLL_BORDER)?;
                let ctor = l
                    .construct(
                        class,
                        &method(SCROLL_BORDER, "<init>", "()V"),
                        border,
                        border,
                    )?
                    .context("Metal scroll border")?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    metal!(),
                    If(EMPTY),
                    LocalGet(1),
                    call!(PANE, "getBorder", GET_BORDER),
                    LocalTee(2),
                    RefIsNull,
                    LocalGet(2),
                ]);
                let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
                l.type_test(resource, &mut c);
                c.extend([
                    I32Or,
                    If(EMPTY),
                    l.new_object(border),
                    LocalTee(2),
                    Call(ctor),
                    LocalGet(1),
                    LocalGet(2),
                    call!(PANE, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                    End,
                ]);
                let ints = l.classes.load("[I")?;
                let index = slot(l, class, m, BASIC, "syncState", "[I")?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(6),
                    l.new_array(ints),
                    store(class, index),
                ]);
                for (i, (ty, name)) in [
                    ("java/awt/Point", "x"),
                    ("java/awt/Point", "y"),
                    ("java/awt/Dimension", "width"),
                    ("java/awt/Dimension", "height"),
                ]
                .into_iter()
                .enumerate()
                {
                    field(class, index, 0, &mut c);
                    c.extend([
                        cast(ints),
                        I32Const(i as i32 + 2),
                        I32Const(slot(l, class, m, ty, name, "I")? as i32),
                        ArraySet(ints),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "installListeners", SYNC),
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "installKeyboardActions", SYNC),
                    LocalGet(0),
                    metal!(),
                    If(EMPTY),
                    LocalGet(0),
                    call!(BASIC, "refreshScrollBars", "()V"),
                    End,
                ]);
            }
            "uninstallUI" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "uninstallListeners", "(Ljavax/swing/JComponent;)V"),
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "uninstallDefaults", SYNC),
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "uninstallKeyboardActions", SYNC),
                ]);
                c.extend([
                    LocalGet(1),
                    call!(PANE, "getBorder", GET_BORDER),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SCROLL_BORDER)?)),
                    If(EMPTY),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(PANE, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                ]);
                set!("scrollpane", PANE_TYPE, RefNull(NULL_REF));
            }
            "installListeners" | "uninstallListeners" => {
                let add = key == "installListeners";
                use unjw_swing::api::scroll_delegates as a;
                if add {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(BASIC, "createMouseWheelListener", a::MAKE_WHEEL),
                        store(
                            class,
                            slot(l, class, m, BASIC, "mouseScrollListener", a::WHEEL_T)?,
                        ),
                    ]);
                }
                c.push(LocalGet(1));
                read!("mouseScrollListener", a::WHEEL_T);
                c.push(call!(
                    AWT,
                    if add {
                        "addMouseWheelListener"
                    } else {
                        "removeMouseWheelListener"
                    },
                    "(Ljava/awt/event/MouseWheelListener;)V"
                ));
                if !add {
                    set!("mouseScrollListener", a::WHEEL_T, RefNull(NULL_REF));
                }
                let id = l.allocate(class, HANDLER)?;
                let delegate = slot(l, class, m, HANDLER, "delegate", UI_TYPE)?;
                if add {
                    set!("handler", HANDLER_TYPE, l.new_object(id));
                    read!("handler", HANDLER_TYPE);
                    c.extend([cast(id), LocalGet(0), store(id, delegate)]);
                    for (i, (field, k)) in FACTORIES.into_iter().enumerate() {
                        let ty = if i == 3 { PROPERTY } else { CHANGE };
                        c.extend([
                            LocalGet(0),
                            cast(class),
                            LocalGet(0),
                            call!(BASIC, k, &format!("(){ty}")),
                            store(class, slot(l, class, m, BASIC, field, ty)?),
                        ]);
                    }
                }
                for (i, (_, _, name, ty)) in FIELDS.into_iter().take(3).enumerate() {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(PANE, &format!("get{name}"), &format!("(){ty}")),
                        I32Const(i as i32),
                        I32Const(i32::from(add)),
                        call!(BASIC, "attach", ATTACH),
                    ]);
                }
                c.push(LocalGet(1));
                read!("spPropertyChangeListener", PROPERTY);
                c.push(call!(
                    AWT,
                    if add {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    PROP
                ));
                if !add {
                    read!("handler", HANDLER_TYPE);
                    c.extend([cast(id), RefNull(NULL_REF), store(id, delegate)]);
                    set!("handler", HANDLER_TYPE, RefNull(NULL_REF));
                    for (i, (field, _)) in FACTORIES.into_iter().enumerate() {
                        set!(
                            field,
                            if i == 3 { PROPERTY } else { CHANGE },
                            RefNull(NULL_REF)
                        );
                    }
                }
            }
            "attach" => {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
                for (i, (field, _)) in FACTORIES.into_iter().enumerate() {
                    c.extend([
                        LocalGet(2),
                        I32Const(i as i32),
                        I32Eq,
                        If(EMPTY),
                        LocalGet(3),
                        If(EMPTY),
                    ]);
                    for add in [true, false] {
                        let prefix = if add { "add" } else { "remove" };
                        if i == 1 || i == 2 {
                            c.extend([LocalGet(0), metal!(), If(EMPTY), LocalGet(1)]);
                            free_standing!(add);
                            c.push(End);
                            c.push(LocalGet(1));
                            read!("handler", HANDLER_TYPE);
                            c.push(call!(AWT, &format!("{prefix}PropertyChangeListener"), PROP));
                        }
                        c.push(LocalGet(1));
                        if i == 1 || i == 2 {
                            c.push(call!(SCROLL, "getModel", READ_RANGE));
                        }
                        if i == 3 {
                            read!("handler", HANDLER_TYPE);
                        } else {
                            read!(field, CHANGE);
                        }
                        c.push(call!(
                            if i == 0 { VIEW } else { BOUNDED },
                            &format!("{prefix}ChangeListener"),
                            CHANGE_DESC
                        ));
                        if add {
                            c.push(Else);
                        }
                    }
                    c.extend([End, Return, End]);
                }
            }
            "syncScrollPaneWithViewport" => c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                call!(BASIC, "updateScrollPosition", UPDATE),
            ]),
            "updateScrollPosition" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                read!("scrollpane", PANE_TYPE);
                c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
                let array = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([I32Const(5), l.new_array(array), LocalSet(3)]);
                for (i, (_, _, name, ty)) in FIELDS.into_iter().take(5).enumerate() {
                    c.extend([
                        LocalGet(3),
                        cast(array),
                        I32Const(i as i32),
                        LocalGet(2),
                        call!(PANE, &format!("get{name}"), &format!("(){ty}")),
                        ArraySet(array),
                    ]);
                }
                c.extend([LocalGet(3), cast(array)]);
                read!("syncState", "[I");
                c.extend([
                    cast(l.classes.load("[I")?),
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    RefFunc(vf!(VIEW, "getViewPosition", GET_POINT)),
                    RefFunc(vf!(VIEW, "setViewPosition", SET_POINT)),
                    RefFunc(vf!(VIEW, "getViewSize", GET_SIZE)),
                    RefFunc(vf!(VIEW, "getExtentSize", GET_SIZE)),
                    RefFunc(vf!(SCROLL, "getModel", READ_RANGE)),
                    RefFunc(vf!(SCROLL, "getValue", "()I")),
                    RefFunc(vf!(SCROLL, "setValues", "(IIII)V")),
                    Call(l.import(Import::SwingScrollSync)),
                ]);
            }
            _ => read!("handler", HANDLER_TYPE),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
