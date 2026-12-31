//! AccessibleJList uses the public ListModel and AccessibleSelection APIs.
//! Children resolve the current renderer on demand, as rows can change.
use super::*;
use crate::java::classfile::swing::{
    accessible::{BASE_CONTEXT, CONTEXT_GET},
    jlist as j,
    laf::MANAGER,
};
const EMPTY: BlockType = BlockType::Empty;
const CONTEXT: &str = "javax/accessibility/AccessibleContext";
const ACCESSIBLE: &str = "javax/accessibility/Accessible";
const STATES: &str = "javax/accessibility/AccessibleStateSet";
const STATE: &str = "javax/accessibility/AccessibleState";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const CHILD_GET: &str = "(I)Ljavax/accessibility/Accessible;";
const RENDERER: &str = "Ljavax/swing/ListCellRenderer;";
const DATA: &str = "(Ljavax/swing/event/ListDataListener;)V";
const COMPONENT: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let list = args + 1;
    let temp = list + 1;
    let pos = list + 2;
    let alt = list + 3;
    let locals = vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!(
                        $t,
                        j::MODEL_API
                            | j::SEL
                            | ACCESSIBLE
                            | "javax/swing/ListCellRenderer"
                            | "javax/accessibility/AccessibleComponent"
                    ),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! parent {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(list), call!(j::WIDGET, $k, $d)])
        };
    }
    macro_rules! count {
        () => {{
            parent!("getModel", j::READ_MODEL);
            c.push(call!(j::MODEL_API, "getSize", "()I"));
        }};
    }
    macro_rules! state {
        ($name:expr,$action:expr) => {{
            let id = l.classes.load(STATE)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: STATE.into(),
                        name: $name.into(),
                        descriptor: format!("L{STATE};"),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                LocalGet(temp),
                Call(l.initialize(id)),
                GlobalGet(index),
                call!(STATES, $action, "(Ljavax/accessibility/AccessibleState;)Z"),
                Drop,
            ]);
        }};
    }
    macro_rules! notify {
        ($name:expr) => {{
            let b = l.call(
                class,
                &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                false,
            )?;
            c.extend([
                LocalGet(0),
                lit!($name),
                I32Const(0),
                Call(b),
                I32Const(1),
                Call(b),
                call!(CONTEXT, "firePropertyChange", CHANGE),
            ]);
        }};
    }
    if m.class == j::ACCESS {
        let lead = slot(l, class, m, j::ACCESS, "lead", "I")?;
        if k == "<init>" {
            let base = l.classes.load(BASE_CONTEXT)?;
            let ctor = l
                .construct(
                    class,
                    &method(BASE_CONTEXT, "<init>", "(Ljavax/swing/JComponent;)V"),
                    base,
                    class,
                )?
                .context("list accessible context")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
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
        );
        c.push(LocalSet(list));
        match k {
            "<init>" => {
                c.extend([
                    LocalGet(list),
                    LocalGet(0),
                    call!(
                        COMPONENT,
                        "addPropertyChangeListener",
                        "(Ljava/beans/PropertyChangeListener;)V"
                    ),
                ]);
                parent!("getSelectionModel", j::READ_SEL);
                c.extend([
                    LocalGet(0),
                    call!(j::SEL, "addListSelectionListener", j::SUBSCRIBE),
                ]);
                parent!("getModel", j::READ_MODEL);
                c.extend([
                    LocalGet(0),
                    call!(j::MODEL_API, "addListDataListener", DATA),
                    LocalGet(0),
                    cast(class),
                ]);
                parent!("getLeadSelectionIndex", "()I");
                c.push(store(class, lead));
            }
            "propertyChange" => {
                let event = "java/beans/PropertyChangeEvent";
                for (prop, api, kind, sig) in [
                    ("model", j::MODEL_API, "ListDataListener", DATA),
                    (
                        "selectionModel",
                        j::SEL,
                        "ListSelectionListener",
                        j::SUBSCRIBE,
                    ),
                ] {
                    c.extend([
                        lit!(prop),
                        LocalGet(1),
                        call!(event, "getPropertyName", "()Ljava/lang/String;"),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ]);
                    for (getter, prefix) in [("getOldValue", "remove"), ("getNewValue", "add")] {
                        c.extend([
                            LocalGet(1),
                            call!(event, getter, "()Ljava/lang/Object;"),
                            LocalTee(temp),
                        ]);
                        let ty = l.classes.load(api)?;
                        l.type_test(ty, &mut c);
                        c.extend([
                            If(EMPTY),
                            LocalGet(temp),
                            LocalGet(0),
                            call!(api, &format!("{prefix}{kind}"), sig),
                            End,
                        ]);
                    }
                    if api == j::SEL {
                        notify!("AccessibleSelection");
                    }
                    c.push(End);
                }
            }
            "valueChanged" => {
                field(class, lead, 0, &mut c);
                c.push(LocalSet(alt));
                parent!("getLeadSelectionIndex", "()I");
                c.extend([
                    LocalSet(pos),
                    LocalGet(0),
                    cast(class),
                    LocalGet(pos),
                    store(class, lead),
                    LocalGet(alt),
                    LocalGet(pos),
                    I32Ne,
                    If(EMPTY),
                    LocalGet(0),
                    lit!("AccessibleActiveDescendant"),
                ]);
                for i in [alt, pos] {
                    c.extend([
                        LocalGet(i),
                        I32Const(0),
                        I32LtS,
                        If(BlockType::Result(PAYLOAD)),
                        RefNull(NULL_REF),
                        Else,
                        LocalGet(0),
                        LocalGet(i),
                        call!(j::ACCESS, "getAccessibleChild", CHILD_GET),
                        End,
                    ]);
                }
                c.extend([call!(CONTEXT, "firePropertyChange", CHANGE), End]);
                notify!("AccessibleVisibleData");
                notify!("AccessibleSelection");
            }
            "contentsChanged" | "intervalAdded" | "intervalRemoved" => {
                notify!("AccessibleVisibleData")
            }
            "getAccessibleStateSet" => {
                c.extend([
                    LocalGet(0),
                    Call(l.special_call(class, &method(BASE_CONTEXT, k, d), false)?.0),
                    LocalSet(temp),
                ]);
                parent!("getSelectionMode", "()I");
                c.push(If(EMPTY));
                state!("MULTISELECTABLE", "add");
                c.extend([End, LocalGet(temp)]);
            }
            "getAccessibleAt" => {
                c.extend([
                    LocalGet(list),
                    LocalGet(1),
                    call!(j::WIDGET, "locationToIndex", j::GEOMETRY[0].1),
                    LocalTee(pos),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(pos),
                    call!(j::ACCESS, "getAccessibleChild", CHILD_GET),
                ]);
            }
            "getAccessibleChildrenCount" => count!(),
            "getAccessibleChild" => {
                let id = l.allocate(class, j::CHILD)?;
                let ctor = l
                    .construct(class, &method(j::CHILD, "<init>", j::CHILD_CTOR), id, id)?
                    .context("accessible list child")?;
                c.push(LocalGet(1));
                count!();
                c.extend([
                    I32GeS,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    l.new_object(id),
                    LocalTee(temp),
                    LocalGet(0),
                    LocalGet(list),
                    LocalGet(1),
                    Call(ctor),
                    LocalGet(temp),
                ]);
            }
            "getAccessibleSelection" if args == 0 => c.push(LocalGet(0)),
            "getAccessibleSelectionCount" | "getAccessibleSelection" => {
                let ints = l.classes.load("[I")?;
                parent!("getSelectedIndices", "()[I");
                c.extend([LocalTee(temp), cast(ints), ArrayLen]);
                if args == 1 {
                    c.extend([
                        LocalGet(1),
                        I32LeU,
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        LocalGet(0),
                        LocalGet(temp),
                        cast(ints),
                        LocalGet(1),
                        ArrayGet(ints),
                        call!(j::ACCESS, "getAccessibleChild", CHILD_GET),
                    ]);
                }
            }
            "isAccessibleChildSelected" => c.extend([
                LocalGet(list),
                LocalGet(1),
                call!(j::WIDGET, "isSelectedIndex", "(I)Z"),
            ]),
            "clearAccessibleSelection" => parent!("clearSelection", "()V"),
            "selectAllAccessibleSelection" => {
                c.extend([LocalGet(list), I32Const(0)]);
                count!();
                c.extend([
                    I32Const(1),
                    I32Sub,
                    call!(j::WIDGET, "addSelectionInterval", "(II)V"),
                ]);
            }
            "addAccessibleSelection" | "removeAccessibleSelection" => c.extend([
                LocalGet(list),
                LocalGet(1),
                LocalGet(1),
                call!(
                    j::WIDGET,
                    if k.starts_with("add") {
                        "addSelectionInterval"
                    } else {
                        "removeSelectionInterval"
                    },
                    "(II)V"
                ),
            ]),
            _ => bail!("unsupported list accessibility method {k}"),
        }
    } else {
        macro_rules! get {
            ($k:expr,$t:expr) => {
                field(class, slot(l, class, m, j::CHILD, $k, $t)?, 0, &mut c)
            };
        }
        macro_rules! put{($k:expr,$t:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,j::CHILD,$k,$t)?)])};}
        macro_rules! current {
            () => {
                c.extend([
                    LocalGet(0),
                    call!(j::CHILD, "getCurrentAccessibleContext", CONTEXT_GET),
                ])
            };
        }
        macro_rules! fallback {
            () => {{
                c.extend([LocalTee(temp), RefIsNull, If(EMPTY)]);
                if d.ends_with('I') || d.ends_with('Z') {
                    c.push(I32Const(0));
                } else if !d.ends_with('V') {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([Return, End, LocalGet(temp)]);
            }};
        }
        if k != "<init>" {
            get!("parent", j::LTYPE);
            c.push(LocalSet(list));
            get!("index", "I");
            c.push(LocalSet(pos));
        }
        match k {
            "<init>" => {
                let base = l.classes.load(CONTEXT)?;
                if let Some(ctor) =
                    l.construct(class, &method(CONTEXT, "<init>", "()V"), base, class)?
                {
                    c.extend([LocalGet(0), Call(ctor)]);
                }
                put!("parent", j::LTYPE, LocalGet(2));
                put!("index", "I", LocalGet(3));
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(
                        CONTEXT,
                        "setAccessibleParent",
                        "(Ljavax/accessibility/Accessible;)V"
                    ),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                put!(
                    "model",
                    &j::READ_MODEL[2..],
                    LocalGet(2),
                    call!(j::WIDGET, "getModel", j::READ_MODEL)
                );
                put!(
                    "renderer",
                    RENDERER,
                    LocalGet(2),
                    call!(
                        j::WIDGET,
                        "getCellRenderer",
                        "()Ljavax/swing/ListCellRenderer;"
                    )
                );
                c.push(End);
            }
            "getCurrentComponent" => {
                get!("renderer", RENDERER);
                c.extend([
                    LocalTee(temp),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(temp),
                    LocalGet(list),
                ]);
                get!("model", &j::READ_MODEL[2..]);
                c.extend([
                    LocalGet(pos),
                    call!(j::MODEL_API, "getElementAt", "(I)Ljava/lang/Object;"),
                    LocalGet(pos),
                    LocalGet(list),
                    LocalGet(pos),
                    call!(j::WIDGET, "isSelectedIndex", "(I)Z"),
                ]);
                parent!("isFocusOwner", "()Z");
                parent!("getLeadSelectionIndex", "()I");
                c.extend([
                    LocalGet(pos),
                    I32Eq,
                    I32And,
                    call!(
                        "javax/swing/ListCellRenderer",
                        "getListCellRendererComponent",
                        j::RENDER
                    ),
                ]);
            }
            "getCurrentAccessibleContext" => {
                c.extend([
                    LocalGet(0),
                    call!(j::CHILD, "getCurrentComponent", "()Ljava/awt/Component;"),
                    LocalTee(temp),
                ]);
                let ty = l.classes.load(ACCESSIBLE)?;
                l.type_test(ty, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(temp),
                    call!(ACCESSIBLE, "getAccessibleContext", CONTEXT_GET),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            "getAccessibleContext" | "getAccessibleComponent" => c.push(LocalGet(0)),
            "getAccessibleIndexInParent" => c.push(LocalGet(pos)),
            "isShowing" => {
                parent!("isShowing", "()Z");
                c.extend([LocalGet(0), call!(j::CHILD, "isVisible", "()Z"), I32And]);
            }
            "isVisible" => {
                parent!("getLastVisibleIndex", "()I");
                c.extend([LocalTee(alt), I32Const(-1), I32Eq, If(EMPTY)]);
                count!();
                c.extend([I32Const(1), I32Sub, LocalSet(alt), End, LocalGet(pos)]);
                parent!("getFirstVisibleIndex", "()I");
                c.extend([I32GeS, LocalGet(pos), LocalGet(alt), I32LeS, I32And]);
            }
            "setVisible" => (),
            "getLocation" | "getLocationOnScreen" => {
                if k == "getLocationOnScreen" {
                    parent!("isShowing", "()Z");
                    c.extend([I32Eqz, If(EMPTY), RefNull(NULL_REF), Return, End]);
                }
                c.extend([
                    LocalGet(list),
                    LocalGet(pos),
                    call!(j::WIDGET, "indexToLocation", j::GEOMETRY[1].1),
                ]);
                if k == "getLocationOnScreen" {
                    fallback!();
                    c.push(LocalGet(temp));
                    parent!(k, d);
                    c.push(LocalSet(list));
                    let point = "java/awt/Point";
                    for key in ["x", "y"] {
                        field(
                            l.classes.load(point)?,
                            slot(l, class, m, point, key, "I")?,
                            list,
                            &mut c,
                        );
                    }
                    c.push(call!(point, "translate", "(II)V"));
                }
            }
            "setLocation" => c.extend([
                LocalGet(list),
                LocalGet(1),
                call!(COMPONENT, "contains", "(Ljava/awt/Point;)Z"),
                If(EMPTY),
                LocalGet(list),
                LocalGet(pos),
                call!(j::WIDGET, "ensureIndexIsVisible", "(I)V"),
                End,
            ]),
            "getBounds" => c.extend([
                LocalGet(list),
                LocalGet(pos),
                LocalGet(pos),
                call!(j::WIDGET, "getCellBounds", j::GEOMETRY[2].1),
            ]),
            "getSize" => {
                c.extend([
                    LocalGet(0),
                    call!(j::CHILD, "getBounds", "()Ljava/awt/Rectangle;"),
                ]);
                fallback!();
                c.push(call!("java/awt/Rectangle", k, d));
            }
            "getAccessibleStateSet" => {
                current!();
                let id = l.allocate(class, STATES)?;
                let init = l
                    .construct(class, &method(STATES, "<init>", "()V"), id, id)?
                    .context("list child state")?;
                c.extend([
                    LocalTee(temp),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(temp),
                    Call(init),
                    Else,
                    LocalGet(temp),
                    call!(CONTEXT, k, d),
                    LocalSet(temp),
                    End,
                ]);
                state!("SELECTABLE", "add");
                parent!("isFocusOwner", "()Z");
                parent!("getLeadSelectionIndex", "()I");
                c.extend([LocalGet(pos), I32Eq, I32And, If(EMPTY)]);
                state!("ACTIVE", "add");
                c.push(End);
                c.extend([
                    LocalGet(list),
                    LocalGet(pos),
                    call!(j::WIDGET, "isSelectedIndex", "(I)Z"),
                    If(EMPTY),
                ]);
                state!("SELECTED", "add");
                c.push(End);
                for (key, s) in [("isVisible", "VISIBLE"), ("isShowing", "SHOWING")] {
                    c.extend([LocalGet(0), call!(j::CHILD, key, "()Z"), If(EMPTY)]);
                    state!(s, "add");
                    c.push(Else);
                    state!(s, "remove");
                    c.push(End);
                }
                state!("TRANSIENT", "add");
                c.push(LocalGet(temp));
            }
            "getAccessibleAction" => {
                current!();
                fallback!();
                c.extend([
                    call!(CONTEXT, k, d),
                    LocalTee(temp),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    Else,
                    LocalGet(temp),
                    End,
                ]);
            }
            "getAccessibleActionCount" => c.push(I32Const(1)),
            "doAccessibleAction" => c.extend([
                LocalGet(1),
                I32Eqz,
                If(BlockType::Result(ValType::I32)),
                LocalGet(list),
                LocalGet(pos),
                call!(j::WIDGET, "setSelectedIndex", "(I)V"),
                I32Const(1),
                Else,
                I32Const(0),
                End,
            ]),
            "getAccessibleActionDescription" => c.extend([
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                lit!("AbstractButton.clickText"),
                Call(l.call(
                    class,
                    &method(
                        MANAGER,
                        "getString",
                        "(Ljava/lang/Object;)Ljava/lang/String;",
                    ),
                    false,
                )?),
                End,
            ]),
            _ if j::DELEGATED.contains(&(k, d)) => {
                current!();
                fallback!();
                c.extend((1..=args).map(LocalGet));
                c.push(call!(CONTEXT, k, d));
            }
            _ => {
                current!();
                fallback!();
                c.push(call!(
                    CONTEXT,
                    "getAccessibleComponent",
                    "()Ljavax/accessibility/AccessibleComponent;"
                ));
                fallback!();
                c.extend((1..=args).map(LocalGet));
                c.push(call!("javax/accessibility/AccessibleComponent", k, d));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
