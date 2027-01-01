//! Preserve application list models, renderers and listeners as guest objects.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    jlist::{
        self as jl, BACKINGS, BIAS, GEOMETRY, LISTENER, LTYPE, MODEL_API, OBJECTS, PROPS,
        READ_MODEL, READ_SEL, READ_UI, SEL, SUBSCRIBE, TYPE_UI, WIDGET, WRITE_UI,
    },
    laf::{GET_UI, MANAGER},
    selection::{CHANGED_DESC, SELECTION, SELECTION_EVENT, SELECTION_LISTENER},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const ELEMENT: &str = "(I)Ljava/lang/Object;";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const VALUES: &str = "java/util/ArrayList";
const BIAS_TYPE: &str = "Ljavax/swing/text/Position$Bias;";
const DROP_MODE: &str = "javax/swing/DropMode";
const DROP_TYPE: &str = "Ljavax/swing/DropMode;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let owner = m.class.as_str();
    let d = m.descriptor.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let next = args + 1;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!(
                    $t,
                    MODEL_API | SEL | SELECTION_LISTENER | "javax/swing/ListCellRenderer"
                ),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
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
        ($k:expr,$t:expr) => {
            field(class, slot(l, class, m, owner, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$t:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $t)?),
            ])
        };
    }
    macro_rules! reject {
        ($msg:expr) => {{
            c.push(If(EMPTY));
            let msg = lit!($msg);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                msg,
                &mut c,
            );
            c.push(End);
        }};
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("list dependency")?;
        c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
    }};}
    macro_rules! bias {
        ($k:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: BIAS.into(),
                    name: $k.into(),
                    descriptor: BIAS_TYPE.into(),
                },
                true,
                key == "<clinit>",
            )?
            .index
        };
    }
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    if owner == jl::input::ACTIONS {
        return super::list_ui::input::bind(l, class, m);
    }
    if jl::input::events::handles(owner, key) {
        return super::list_ui::events::bind(l, class, m);
    }
    if owner == jl::HANDLER || jl::delegate::binding(owner) {
        return super::list_ui::scroll(l, class, m, c);
    }
    if owner == BIAS {
        if key == "<clinit>" {
            let ty = l.allocate(class, BIAS)?;
            for k in ["Forward", "Backward"] {
                c.extend([l.new_object(ty), GlobalSet(bias!(k))]);
            }
        } else {
            c.extend([
                LocalGet(0),
                GlobalGet(bias!("Forward")),
                RefEq,
                If(BlockType::Result(PAYLOAD)),
                lit!("Forward"),
                Else,
                lit!("Backward"),
                End,
            ]);
        }
    } else if owner == jl::RELAY {
        get!("list", LTYPE);
        for (k, t) in [
            ("getFirstIndex", "()I"),
            ("getLastIndex", "()I"),
            ("getValueIsAdjusting", "()Z"),
        ] {
            c.extend([LocalGet(1), call!(SELECTION_EVENT, k, t)]);
        }
        c.push(call!(WIDGET, "fireSelectionValueChanged", "(IIZ)V"));
    } else if let Some(i) = BACKINGS.iter().position(|&s| s == owner) {
        if i == 2 {
            if key == "getSize" {
                c.push(I32Const(0));
            } else {
                let text = lit!("No Data Model");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IndexOutOfBoundsException),
                    text,
                    &mut c,
                );
            }
        } else {
            get!("items", [OBJECTS, jl::VECTOR][i]);
            if i == 0 {
                // Object[] can hold any covariant array, including String[].
                // Keep the original storage and dispatch by its runtime type.
                let (op, sig) = if key == "getSize" {
                    ("getLength", "(Ljava/lang/Object;)I")
                } else {
                    c.push(LocalGet(1));
                    ("get", "(Ljava/lang/Object;I)Ljava/lang/Object;")
                };
                c.push(Call(l.call(
                    class,
                    &method("java/lang/reflect/Array", op, sig),
                    false,
                )?));
            } else if key == "getSize" {
                c.push(call!("java/util/Vector", "size", "()I"));
            } else {
                c.extend([LocalGet(1), call!("java/util/Vector", "elementAt", ELEMENT)]);
            }
        }
    } else if owner == jl::RENDERER || owner == jl::RESOURCE {
        return super::list_ui::renderer(l, class, m, c);
    } else {
        macro_rules! selection {
            () => {
                c.extend([LocalGet(0), call!(WIDGET, "getSelectionModel", READ_SEL)])
            };
        }
        macro_rules! model {
            () => {
                c.extend([LocalGet(0), call!(WIDGET, "getModel", READ_MODEL)])
            };
        }
        match key {
            "<init>" | "setListData" => {
                let ctor = key == "<init>";
                locals.push(PAYLOAD);
                if ctor {
                    let parent = l.classes.load(COMPONENT)?;
                    let init = l
                        .construct(class, &method(COMPONENT, "<init>", "()V"), parent, class)?
                        .context("list base")?;
                    c.extend([LocalGet(0), Call(init)]);
                    for (k, n) in [
                        ("FixedCellWidth", -1),
                        ("FixedCellHeight", -1),
                        ("VisibleRowCount", 8),
                    ] {
                        put!(k, "I", I32Const(n));
                    }
                    let drop = l.classes.load(DROP_MODE)?;
                    c.push(Call(l.initialize(drop)));
                    put!(
                        "dropMode",
                        DROP_TYPE,
                        GlobalGet(super::sorter::enum_field(
                            l,
                            class,
                            m,
                            DROP_MODE,
                            "USE_SELECTION"
                        )?)
                    );
                }
                if d == "(Ljavax/swing/ListModel;)V" {
                    c.extend([LocalGet(1), RefIsNull]);
                    reject!("dataModel must be non null");
                    c.extend([LocalGet(1), LocalSet(next)]);
                } else {
                    let i = if args == 0 {
                        2
                    } else if d.starts_with("([") {
                        0
                    } else {
                        1
                    };
                    let id = l.allocate(class, BACKINGS[i])?;
                    // The anonymous models inherit their listener registry from
                    // AbstractListModel. The UI subscribes during updateUI().
                    let base = unjw_swing::api::list::BASE;
                    let parent = l.classes.load(base)?;
                    let init = l
                        .construct(class, &method(base, "<init>", "()V"), parent, id)?
                        .context("JList model base")?;
                    c.extend([l.new_object(id), LocalTee(next), Call(init)]);
                    if i != 2 {
                        c.extend([
                            LocalGet(next),
                            cast(id),
                            LocalGet(1),
                            store(
                                id,
                                slot(l, class, m, BACKINGS[i], "items", [OBJECTS, jl::VECTOR][i])?,
                            ),
                        ]);
                    }
                }
                if ctor {
                    put!("model", &READ_MODEL[2..], LocalGet(next));
                    c.extend([
                        LocalGet(0),
                        call!(WIDGET, "createSelectionModel", READ_SEL),
                        LocalSet(next),
                    ]);
                    put!("selectionModel", &READ_SEL[2..], LocalGet(next));
                    super::tooltip::register(l, class, &mut c)?;
                    c.extend([
                        LocalGet(0),
                        I32Const(1),
                        call!(COMPONENT, "setAutoscrolls", "(Z)V"),
                        LocalGet(0),
                        call!(WIDGET, "updateUI", "()V"),
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        LocalGet(next),
                        call!(WIDGET, "setModel", "(Ljavax/swing/ListModel;)V"),
                    ]);
                }
            }
            "getUIClassID" => c.push(lit!("ListUI")),
            "getToolTipText" => {
                const MOUSE: &str = "java/awt/event/MouseEvent";
                locals.extend([
                    PAYLOAD,
                    ValType::I32,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                ]);
                c.extend([
                    Block(EMPTY),
                    LocalGet(1),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(1),
                    call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(2),
                    call!(WIDGET, "locationToIndex", GEOMETRY[0].1),
                    LocalSet(3),
                    LocalGet(0),
                    call!(
                        WIDGET,
                        "getCellRenderer",
                        "()Ljavax/swing/ListCellRenderer;"
                    ),
                    LocalTee(4),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(3),
                    I32Const(-1),
                    I32Eq,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(3),
                    call!(WIDGET, "getCellBounds", GEOMETRY[2].1),
                    LocalTee(5),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(5),
                    LocalGet(1),
                    call!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getY", "()I"),
                    call!("java/awt/Rectangle", "contains", "(II)Z"),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(0),
                    call!(WIDGET, "getSelectionModel", READ_SEL),
                    LocalSet(6),
                    LocalGet(4),
                    LocalGet(0),
                    LocalGet(0),
                    call!(WIDGET, "getModel", READ_MODEL),
                    LocalGet(3),
                    call!(MODEL_API, "getElementAt", ELEMENT),
                    LocalGet(3),
                    LocalGet(6),
                    LocalGet(3),
                    call!(SEL, "isSelectedIndex", "(I)Z"),
                    LocalGet(0),
                    call!(AWT, "hasFocus", "()Z"),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(6),
                    call!(SEL, "getLeadSelectionIndex", "()I"),
                    LocalGet(3),
                    I32Eq,
                    Else,
                    I32Const(0),
                    End,
                    call!(
                        "javax/swing/ListCellRenderer",
                        "getListCellRendererComponent",
                        jl::RENDER
                    ),
                    LocalTee(7),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                    I32Eqz,
                    BrIf(0),
                ]);
                super::tooltip::renderer_tip(l, class, m, &mut c, [7, 1, 5, 8])?;
                c.extend([
                    LocalTee(8),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(8),
                    Return,
                    End,
                    LocalGet(0),
                    direct!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
                ]);
            }

            "getUI" if d == READ_UI => field(
                class,
                slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(WIDGET, "getUI", READ_UI)]),
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]),
            "updateUI" => {
                get!("updating", "Z");
                c.extend([If(EMPTY), Return, End]);
                put!("updating", "Z", I32Const(1));
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    Call(l.call(class, &method(MANAGER, "getUI", GET_UI), false)?),
                    call!(WIDGET, "setUI", WRITE_UI),
                ]);
                put!("updating", "Z", I32Const(0));
            }
            "createSelectionModel" => {
                locals.push(PAYLOAD);
                init!(SELECTION, "()V", 1);
                c.push(LocalGet(1));
            }
            "getModel" => get!("model", &READ_MODEL[2..]),
            "getSelectionModel" => get!("selectionModel", &READ_SEL[2..]),
            "setModel" | "setSelectionModel" => {
                let data = key == "setModel";
                let (k, t) = if data {
                    ("model", &READ_MODEL[2..])
                } else {
                    ("selectionModel", &READ_SEL[2..])
                };
                c.extend([LocalGet(1), RefIsNull]);
                reject!(format!("{k} must be non null"));
                locals.push(PAYLOAD);
                get!(k, t);
                c.push(LocalSet(2));
                if !data {
                    get!("relay", LISTENER);
                    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                    for (v, op) in [
                        (2, "removeListSelectionListener"),
                        (1, "addListSelectionListener"),
                    ] {
                        c.push(LocalGet(v));
                        get!("relay", LISTENER);
                        c.push(call!(SEL, op, SUBSCRIBE));
                    }
                    c.push(End);
                }
                put!(k, t, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!(k),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", CHANGE),
                ]);
                if data {
                    c.extend([LocalGet(0), call!(WIDGET, "clearSelection", "()V")]);
                }
            }
            "addListSelectionListener"
            | "removeListSelectionListener"
            | "getListSelectionListeners" => {
                if key.starts_with("add") {
                    get!("relay", LISTENER);
                    c.extend([RefIsNull, If(EMPTY)]);
                    let id = l.allocate(class, jl::RELAY)?;
                    put!("relay", LISTENER, l.new_object(id));
                    get!("relay", LISTENER);
                    c.extend([
                        cast(id),
                        LocalGet(0),
                        store(id, slot(l, class, m, jl::RELAY, "list", LTYPE)?),
                    ]);
                    selection!();
                    get!("relay", LISTENER);
                    c.extend([call!(SEL, key, SUBSCRIBE), End]);
                }
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    COMPONENT,
                    SELECTION_LISTENER,
                    SELECTION_EVENT,
                    false,
                    None,
                );
            }
            "fireSelectionValueChanged" => {
                locals.push(PAYLOAD);
                init!(
                    SELECTION_EVENT,
                    "(Ljava/lang/Object;IIZ)V",
                    4,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3)
                );
                let reflect = "java/lang/reflect/Array";
                c.extend([
                    LocalGet(0),
                    call!(
                        WIDGET,
                        "getListSelectionListeners",
                        "()[Ljavax/swing/event/ListSelectionListener;"
                    ),
                    LocalGet(4),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                        false,
                    )?),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                        false,
                    )?),
                    RefFunc(vf!(SELECTION_LISTENER, "valueChanged", CHANGED_DESC)),
                    Call(l.import(Import::SwingMenuDispatch)),
                ]);
            }
            "getSelectedIndex" => {
                c.extend([LocalGet(0), call!(WIDGET, "getMinSelectionIndex", "()I")])
            }
            "getSelectedValue" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    call!(WIDGET, "getMinSelectionIndex", "()I"),
                    LocalTee(1),
                    I32Const(-1),
                    I32Eq,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                ]);
                model!();
                c.extend([
                    call!(MODEL_API, "getSize", "()I"),
                    I32GeS,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                model!();
                c.extend([LocalGet(1), call!(MODEL_API, "getElementAt", ELEMENT)]);
            }
            "setSelectedIndex" => {
                c.push(LocalGet(1));
                model!();
                c.extend([call!(MODEL_API, "getSize", "()I"), I32LtS, If(EMPTY)]);
                selection!();
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    call!(SEL, "setSelectionInterval", "(II)V"),
                    End,
                ]);
            }
            "setSelectedIndices"
            | "getSelectedValues"
            | "getSelectedValuesList"
            | "setSelectedValue"
            | "getNextMatch" => {
                let op = match key {
                    "setSelectedIndices" => 0,
                    "setSelectedValue" => 2,
                    "getNextMatch" => 3,
                    _ => 1,
                };
                let ints = l.classes.load("[I")?;
                let sm = next;
                let dm = next + 1;
                let items = next + 2;
                let indices = next + 3;
                let len = next + 4;
                let chosen = next + 5;
                locals.extend([
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                    ValType::I32,
                ]);
                if op == 0 {
                    selection!();
                    c.extend([
                        LocalTee(sm),
                        call!(SEL, "clearSelection", "()V"),
                        LocalGet(1),
                        LocalSet(indices),
                    ]);
                }
                if op == 1 {
                    if key == "getSelectedValuesList" {
                        c.extend([LocalGet(0), call!(WIDGET, "getSelectedIndices", "()[I")]);
                    } else {
                        selection!();
                        c.push(call!(SEL, "getSelectedIndices", "()[I"));
                    }
                    c.push(LocalSet(indices));
                    init!(VALUES, "()V", items);
                }
                if op == 2 {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        call!(WIDGET, "clearSelection", "()V"),
                        LocalGet(0),
                        call!(AWT, "repaint", "()V"),
                        Return,
                        End,
                        LocalGet(1),
                        LocalGet(0),
                        call!(WIDGET, "getSelectedValue", "()Ljava/lang/Object;"),
                        call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                        LocalGet(0),
                        call!(AWT, "repaint", "()V"),
                        Return,
                        End,
                    ]);
                }
                if op >= 2 {
                    c.extend([
                        LocalGet(1),
                        LocalSet(items),
                        I32Const(0),
                        l.new_array(ints),
                        LocalSet(indices),
                    ]);
                }
                model!();
                c.extend([
                    LocalTee(dm),
                    call!(MODEL_API, "getSize", "()I"),
                    LocalSet(len),
                ]);
                if op == 3 {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        LocalGet(2),
                        LocalGet(len),
                        I32GeU,
                        I32Or,
                        If(EMPTY),
                    ]);
                    throw(Builtin::IllegalArgumentException, l, &mut c);
                    let ty = l.classes.load(BIAS)?;
                    c.extend([End, Call(l.initialize(ty))]);
                }
                c.extend([
                    I32Const(op),
                    LocalGet(dm),
                    LocalGet(sm),
                    LocalGet(items),
                    LocalGet(indices),
                    cast(ints),
                    LocalGet(len),
                ]);
                if op == 3 {
                    c.extend([LocalGet(2), LocalGet(3), GlobalGet(bias!("Forward")), RefEq]);
                } else {
                    c.extend([I32Const(0), I32Const(0)]);
                }
                c.extend([
                    RefFunc(vf!(MODEL_API, "getElementAt", ELEMENT)),
                    RefFunc(vf!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z")),
                    RefFunc(vf!("java/lang/Object", "toString", "()Ljava/lang/String;")),
                    RefFunc(vf!(STR, "toUpperCase", "()Ljava/lang/String;")),
                    RefFunc(vf!(STR, "startsWith", "(Ljava/lang/String;)Z")),
                    RefFunc(vf!(SEL, "addSelectionInterval", "(II)V")),
                    RefFunc(vf!(VALUES, "add", "(Ljava/lang/Object;)Z")),
                    Call(l.import(Import::SwingListQuery)),
                ]);
                match op {
                    0 => c.push(Drop),
                    1 => {
                        c.extend([Drop, LocalGet(items)]);
                        if key == "getSelectedValues" {
                            c.push(call!(VALUES, "toArray", "()[Ljava/lang/Object;"));
                        } else {
                            c.extend([
                                call!(VALUES, "isEmpty", "()Z"),
                                If(BlockType::Result(PAYLOAD)),
                                Call(l.call(
                                    class,
                                    &method(
                                        "java/util/Collections",
                                        "emptyList",
                                        "()Ljava/util/List;",
                                    ),
                                    false,
                                )?),
                                Else,
                                LocalGet(items),
                                End,
                            ]);
                        }
                    }
                    2 => c.extend([
                        LocalSet(chosen),
                        LocalGet(0),
                        LocalGet(chosen),
                        call!(WIDGET, "setSelectedIndex", "(I)V"),
                        LocalGet(2),
                        LocalGet(chosen),
                        I32Const(0),
                        I32GeS,
                        I32And,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(chosen),
                        call!(WIDGET, "ensureIndexIsVisible", "(I)V"),
                        End,
                        LocalGet(0),
                        call!(AWT, "repaint", "()V"),
                    ]),
                    _ => (),
                }
            }
            "getDragEnabled" => c.push(I32Const(0)),
            "setDragEnabled" => {
                c.extend([LocalGet(1), If(EMPTY)]);
                throw(
                    Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                    l,
                    &mut c,
                );
                c.push(End);
            }
            "getDropMode" => get!("dropMode", DROP_TYPE),
            "setDropMode" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet(1),
                    call!("java/lang/Enum", "ordinal", "()I"),
                    LocalTee(2),
                    I32Const(2),
                    I32GtU,
                    LocalGet(2),
                    I32Const(5),
                    I32Ne,
                    I32And,
                    End,
                ]);
                reject!("Unsupported drop mode for list");
                put!("dropMode", DROP_TYPE, LocalGet(1));
            }
            _ if unjw_swing::SELECTION_METHODS.contains(&(key, d)) => {
                selection!();
                c.extend((1..=args).map(LocalGet));
                c.push(call!(SEL, key, d));
            }
            _ if GEOMETRY.contains(&(key, d)) => {
                c.extend([LocalGet(0), call!(WIDGET, "getUI", READ_UI), LocalGet(0)]);
                c.extend((1..=args).map(LocalGet));
                c.push(call!(TYPE_UI, key, &format!("({LTYPE}{}", &d[1..])));
            }
            "ensureIndexIsVisible" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(1),
                    call!(WIDGET, "getCellBounds", GEOMETRY[2].1),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            }
            _ if PROPS.iter().any(|(k, _)| key.ends_with(k)) => {
                let (k, t) = PROPS.into_iter().find(|(k, _)| key.ends_with(k)).unwrap();
                if args == 0 {
                    get!(k, t);
                } else {
                    if k == "LayoutOrientation" {
                        c.extend([LocalGet(1), I32Const(2), I32GtU]);
                        reject!(
                            "layoutOrientation must be one of: VERTICAL, HORIZONTAL_WRAP or VERTICAL_WRAP"
                        );
                    }
                    let integer = t == "I";
                    locals.push(if integer { ValType::I32 } else { PAYLOAD });
                    get!(k, t);
                    c.push(LocalSet(2));
                    if k == "VisibleRowCount" {
                        // Keep the caller's unclamped argument for the change event.
                        c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                        put!(k, t, I32Const(0));
                        c.push(Else);
                        put!(k, t, LocalGet(1));
                        c.push(End);
                    } else {
                        put!(k, t, LocalGet(1));
                    }
                    if matches!(k, "CellRenderer" | "PrototypeCellValue") {
                        locals.extend([PAYLOAD; 4]);
                        c.extend([
                            LocalGet(1),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(1),
                            LocalGet(2),
                            call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(0),
                            call!(
                                WIDGET,
                                "getCellRenderer",
                                "()Ljavax/swing/ListCellRenderer;"
                            ),
                            LocalTee(3),
                            RefIsNull,
                            LocalGet(0),
                            call!(WIDGET, "getPrototypeCellValue", "()Ljava/lang/Object;"),
                            LocalTee(4),
                            RefIsNull,
                            I32Or,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(3),
                            LocalGet(0),
                            LocalGet(4),
                            I32Const(0),
                            I32Const(0),
                            I32Const(0),
                            call!(
                                "javax/swing/ListCellRenderer",
                                "getListCellRendererComponent",
                                jl::RENDER
                            ),
                            LocalTee(3),
                            call!(AWT, "getFont", "()Ljava/awt/Font;"),
                            LocalSet(5),
                            LocalGet(3),
                            LocalGet(0),
                            call!(AWT, "getFont", "()Ljava/awt/Font;"),
                            call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                            LocalGet(3),
                            call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                            LocalSet(6),
                        ]);
                        let dim = "java/awt/Dimension";
                        for (name, key) in
                            [("width", "FixedCellWidth"), ("height", "FixedCellHeight")]
                        {
                            c.extend([LocalGet(0), cast(class)]);
                            field(
                                l.classes.load(dim)?,
                                slot(l, class, m, dim, name, "I")?,
                                6,
                                &mut c,
                            );
                            c.push(store(class, slot(l, class, m, WIDGET, key, "I")?));
                        }
                        c.extend([
                            LocalGet(3),
                            LocalGet(5),
                            call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                            End,
                            End,
                            End,
                        ]);
                    }
                    let prop = format!("{}{}", &k[..1].to_ascii_lowercase(), &k[1..]);
                    c.extend([
                        LocalGet(0),
                        lit!(prop),
                        LocalGet(2),
                        LocalGet(1),
                        call!(
                            COMPONENT,
                            "firePropertyChange",
                            if integer {
                                "(Ljava/lang/String;II)V"
                            } else {
                                CHANGE
                            }
                        ),
                    ]);
                }
            }
            _ => return super::list_ui::scroll(l, class, m, c),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
