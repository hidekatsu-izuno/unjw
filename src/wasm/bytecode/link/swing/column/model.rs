use super::*;
use crate::java::classfile::swing::events::REGISTRY;
const VECTOR: &str = "java/util/Vector";
const SELECT: &str = "javax/swing/ListSelectionModel";
const CHANGE: &str = "javax/swing/event/ChangeEvent";
const GET_SELECT: &str = "()Ljavax/swing/ListSelectionModel;";
const SET_SELECT: &str = "(Ljavax/swing/ListSelectionModel;)V";
const GET_LISTENERS: &str = "(Ljava/lang/Class;)[Ljava/util/EventListener;";

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! slot_of {
        ($k:expr,$ty:expr) => {
            slot(l, class, m, COLUMNS, $k, $ty)?
        };
    }
    macro_rules! get {
        ($k:expr,$ty:expr) => {
            field(class, slot_of!($k, $ty), 0, &mut c)
        };
    }
    macro_rules! set {
        ($k:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot_of!($k, $ty)),
            ])
        };
    }
    macro_rules! columns {
        () => {
            get!("tableColumns", "Ljava/util/Vector;")
        };
    }
    macro_rules! selection {
        () => {
            get!("selectionModel", SELECT_TY)
        };
    }
    macro_rules! registry {
        () => {
            get!("listenerList", "Ljavax/swing/event/EventListenerList;")
        };
    }
    macro_rules! call {
        ($ty:expr,$k:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($ty, $k, $desc),
                    matches!($ty, SELECT | COLUMN_LISTENER),
                )?
                .0,
            )
        };
    }
    macro_rules! count {
        () => {
            c.extend([LocalGet(0), call!(COLUMNS, "getColumnCount", "()I")])
        };
    }
    macro_rules! reject {
        () => {{
            c.push(If(EMPTY));
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    macro_rules! new {
        ($ty:expr,$tmp:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", "()V"), id, id)?
                .context("column storage")?;
            c.extend([l.new_object(id), LocalTee($tmp), Call(init)]);
        }};
    }
    match key {
        "<init>" => {
            locals.push(PAYLOAD);
            new!(VECTOR, 1);
            set!("tableColumns", "Ljava/util/Vector;", LocalGet(1));
            new!(REGISTRY, 1);
            set!(
                "listenerList",
                "Ljavax/swing/event/EventListenerList;",
                LocalGet(1)
            );
            set!("totalColumnWidth", "I", I32Const(-1));
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(COLUMNS, "createSelectionModel", GET_SELECT),
                call!(COLUMNS, "setSelectionModel", SET_SELECT),
                LocalGet(0),
                I32Const(1),
                call!(COLUMNS, "setColumnMargin", "(I)V"),
            ]);
        }
        "createSelectionModel" => {
            locals.push(PAYLOAD);
            new!(SELECTION, 1);
            c.push(LocalGet(1));
        }
        "setSelectionModel" => {
            c.extend([LocalGet(1), RefIsNull]);
            reject!();
            selection!();
            c.extend([LocalGet(1), RefEq, If(EMPTY), Return, End]);
            selection!();
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            selection!();
            c.extend([
                LocalGet(0),
                call!(
                    SELECT,
                    "removeListSelectionListener",
                    "(Ljavax/swing/event/ListSelectionListener;)V"
                ),
                End,
            ]);
            set!("selectionModel", SELECT_TY, LocalGet(1));
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(
                    SELECT,
                    "addListSelectionListener",
                    "(Ljavax/swing/event/ListSelectionListener;)V"
                ),
            ]);
        }
        "getSelectionModel" => selection!(),
        "getSelectedColumns" | "getSelectedColumnCount" => {
            selection!();
            c.push(call!(
                SELECT,
                if key == "getSelectedColumns" {
                    "getSelectedIndices"
                } else {
                    "getSelectedItemsCount"
                },
                &m.descriptor
            ));
        }
        "setColumnSelectionAllowed" => set!("columnSelectionAllowed", "Z", LocalGet(1)),
        "getColumnSelectionAllowed" => get!("columnSelectionAllowed", "Z"),
        "getColumnMargin" => get!("columnMargin", "I"),
        "setColumnMargin" => {
            get!("columnMargin", "I");
            c.extend([LocalGet(1), I32Ne, If(EMPTY)]);
            set!("columnMargin", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(COLUMNS, "fireColumnMarginChanged", "()V"),
                End,
            ]);
        }
        "getColumnCount" => {
            columns!();
            c.push(call!(VECTOR, "size", "()I"));
        }
        "getColumn" => {
            columns!();
            c.extend([
                LocalGet(1),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
            ]);
        }
        "getColumns" => {
            columns!();
            c.push(call!(VECTOR, "elements", "()Ljava/util/Enumeration;"));
        }
        "getColumnIndex" | "getColumnIndexAtX" | "recalcWidthCache" => {
            let lookup = key == "getColumnIndex";
            let sum = key == "recalcWidthCache";
            if sum {
                locals.extend([ValType::I32, ValType::I32]);
            } else {
                locals.push(ValType::I32);
            }
            if lookup {
                c.extend([LocalGet(1), RefIsNull]);
                reject!();
            } else if !sum {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(2)]);
            count!();
            c.extend([
                I32GeU,
                BrIf(1),
                LocalGet(1),
                LocalGet(0),
                LocalGet(2),
                call!(COLUMNS, "getColumn", COL_GET),
            ]);
            if lookup {
                c.extend([
                    call!(COLUMN, "getIdentifier", "()Ljava/lang/Object;"),
                    call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    LocalGet(2),
                    Return,
                    End,
                ]);
            } else {
                c.push(call!(COLUMN, "getWidth", "()I"));
                if sum {
                    c.extend([I32Add, LocalSet(1)]);
                } else {
                    c.extend([
                        I32Sub,
                        LocalTee(1),
                        I32Const(0),
                        I32LtS,
                        If(EMPTY),
                        LocalGet(2),
                        Return,
                        End,
                    ]);
                }
            }
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            if lookup {
                throw(Builtin::IllegalArgumentException, l, &mut c);
            } else if sum {
                set!("totalColumnWidth", "I", LocalGet(1));
            } else {
                c.push(I32Const(-1));
            }
        }
        "getTotalColumnWidth" => {
            get!("totalColumnWidth", "I");
            c.extend([
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                call!(COLUMNS, "recalcWidthCache", "()V"),
                End,
            ]);
            get!("totalColumnWidth", "I");
        }
        "addColumn" | "removeColumn" | "moveColumn" => {
            let id = l.allocate(class, COLUMN_EVENT)?;
            let ctor = l
                .construct(class, &method(COLUMN_EVENT, "<init>", COLUMN_INIT), id, id)?
                .context("column event")?;
            let fire = match key {
                "addColumn" => {
                    locals.extend([ValType::I32, PAYLOAD]);
                    c.extend([LocalGet(1), RefIsNull]);
                    reject!();
                    columns!();
                    c.extend([
                        LocalGet(1),
                        call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                        LocalGet(1),
                        LocalGet(0),
                        call!(COLUMN, "addPropertyChangeListener", PROPERTY_CALLBACK),
                    ]);
                    set!("totalColumnWidth", "I", I32Const(-1));
                    c.extend([l.new_object(id), LocalTee(3), LocalGet(0), I32Const(0)]);
                    count!();
                    c.extend([I32Const(1), I32Sub]);
                    "fireColumnAdded"
                }
                "removeColumn" => {
                    locals.extend([ValType::I32, PAYLOAD]);
                    columns!();
                    c.extend([
                        LocalGet(1),
                        call!(VECTOR, "indexOf", "(Ljava/lang/Object;)I"),
                        LocalTee(2),
                        I32Const(0),
                        I32LtS,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                    selection!();
                    c.extend([
                        LocalGet(2),
                        LocalGet(2),
                        call!(SELECT, "removeIndexInterval", "(II)V"),
                        LocalGet(1),
                        LocalGet(0),
                        call!(COLUMN, "removePropertyChangeListener", PROPERTY_CALLBACK),
                    ]);
                    columns!();
                    c.extend([LocalGet(2), call!(VECTOR, "removeElementAt", "(I)V")]);
                    set!("totalColumnWidth", "I", I32Const(-1));
                    c.extend([
                        l.new_object(id),
                        LocalTee(3),
                        LocalGet(0),
                        LocalGet(2),
                        I32Const(0),
                    ]);
                    "fireColumnRemoved"
                }
                _ => {
                    locals.extend([
                        PAYLOAD,
                        ValType::I32,
                        ValType::I32,
                        ValType::I32,
                        ValType::I32,
                    ]);
                    for arg in [1, 2] {
                        c.push(LocalGet(arg));
                        count!();
                        c.push(I32GeU);
                        reject!();
                    }
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        I32Ne,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(1),
                        call!(COLUMNS, "getColumn", COL_GET),
                        LocalSet(3),
                        LocalGet(1),
                        LocalGet(2),
                        I32LtS,
                        If(EMPTY),
                        LocalGet(1),
                        LocalSet(4),
                        LocalGet(2),
                        LocalSet(5),
                        Else,
                        LocalGet(2),
                        LocalSet(4),
                        LocalGet(1),
                        LocalSet(5),
                        End,
                    ]);
                    // Preserve anchor and lead if the moved span is unrelated to selection.
                    for getter in ["getAnchorSelectionIndex", "getLeadSelectionIndex"] {
                        selection!();
                        c.extend([
                            call!(SELECT, getter, "()I"),
                            LocalTee(7),
                            LocalGet(4),
                            I32GeS,
                            LocalGet(7),
                            LocalGet(5),
                            I32LeS,
                            I32And,
                            LocalGet(6),
                            I32Or,
                            LocalSet(6),
                        ]);
                    }
                    c.extend([
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(6),
                        BrIf(1),
                        LocalGet(4),
                        LocalGet(5),
                        I32GtS,
                        BrIf(1),
                    ]);
                    selection!();
                    c.extend([
                        LocalGet(4),
                        call!(SELECT, "isSelectedIndex", "(I)Z"),
                        LocalSet(6),
                        LocalGet(4),
                        I32Const(1),
                        I32Add,
                        LocalSet(4),
                        Br(0),
                        End,
                        End,
                    ]);
                    selection!();
                    c.extend([
                        LocalGet(1),
                        call!(SELECT, "isSelectedIndex", "(I)Z"),
                        LocalSet(7),
                        LocalGet(6),
                        If(EMPTY),
                    ]);
                    selection!();
                    c.extend([
                        LocalGet(1),
                        LocalGet(1),
                        call!(SELECT, "removeIndexInterval", "(II)V"),
                        End,
                    ]);
                    columns!();
                    c.extend([LocalGet(1), call!(VECTOR, "removeElementAt", "(I)V")]);
                    columns!();
                    c.extend([
                        LocalGet(3),
                        LocalGet(2),
                        call!(VECTOR, "insertElementAt", "(Ljava/lang/Object;I)V"),
                        LocalGet(6),
                        If(EMPTY),
                    ]);
                    selection!();
                    c.extend([
                        LocalGet(2),
                        I32Const(1),
                        I32Const(1),
                        call!(SELECT, "insertIndexInterval", "(IIZ)V"),
                        LocalGet(7),
                        If(EMPTY),
                    ]);
                    for (method_name, end) in [
                        ("addSelectionInterval", Else),
                        ("removeSelectionInterval", End),
                    ] {
                        selection!();
                        c.extend([
                            LocalGet(2),
                            LocalGet(2),
                            call!(SELECT, method_name, "(II)V"),
                            end,
                        ]);
                    }
                    c.extend([
                        End,
                        End,
                        l.new_object(id),
                        LocalTee(3),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                    ]);
                    "fireColumnMoved"
                }
            };
            c.extend([
                Call(ctor),
                LocalGet(0),
                LocalGet(3),
                call!(COLUMNS, fire, COLUMN_CHANGE),
            ]);
        }
        "addColumnModelListener"
        | "removeColumnModelListener"
        | "getColumnModelListeners"
        | "getListeners" => {
            registry!();
            if key == "getListeners" {
                c.push(LocalGet(1));
            } else {
                let ty = l.classes.load(COLUMN_LISTENER)?;
                c.push(Call(l.class_mirror(ty).1));
            }
            if key.starts_with("get") {
                c.push(call!(REGISTRY, "getListeners", GET_LISTENERS));
            } else {
                c.extend([
                    LocalGet(1),
                    call!(
                        REGISTRY,
                        if key.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]);
            }
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                LocalTee(2),
                literal(l, "width"),
                RefEq,
                LocalGet(2),
                literal(l, "preferredWidth"),
                RefEq,
                I32Or,
                If(EMPTY),
            ]);
            set!("totalColumnWidth", "I", I32Const(-1));
            c.extend([
                LocalGet(0),
                call!(COLUMNS, "fireColumnMarginChanged", "()V"),
                End,
            ]);
        }
        "valueChanged" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(COLUMNS, "fireColumnSelectionChanged", CHANGED_DESC),
        ]),
        _ if key.starts_with("fireColumn") => {
            let (callback, desc) = match key {
                "fireColumnAdded" => ("columnAdded", COLUMN_CHANGE),
                "fireColumnRemoved" => ("columnRemoved", COLUMN_CHANGE),
                "fireColumnMoved" => ("columnMoved", COLUMN_CHANGE),
                "fireColumnSelectionChanged" => ("columnSelectionChanged", CHANGED_DESC),
                _ => ("columnMarginChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
            };
            // Match the listener list's reverse registration order and
            // keep a snapshot across callbacks that change registration.
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let ty = l.classes.load(COLUMN_LISTENER)?;
            registry!();
            c.extend([
                call!(REGISTRY, "getListenerList", "()[Ljava/lang/Object;"),
                LocalTee(2),
                cast(array),
                ArrayLen,
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                cast(array),
                LocalGet(3),
                I32Const(2),
                I32Sub,
                LocalTee(3),
                ArrayGet(array),
                Call(l.class_mirror(ty).1),
                RefEq,
                If(EMPTY),
            ]);
            if key == "fireColumnMarginChanged" {
                let event = l.allocate(class, CHANGE)?;
                let init = l
                    .construct(
                        class,
                        &method(CHANGE, "<init>", "(Ljava/lang/Object;)V"),
                        event,
                        event,
                    )?
                    .context("margin change")?;
                locals.push(PAYLOAD);
                get!("changeEvent", "Ljavax/swing/event/ChangeEvent;");
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(event),
                    LocalTee(1),
                    LocalGet(0),
                    Call(init),
                ]);
                set!(
                    "changeEvent",
                    "Ljavax/swing/event/ChangeEvent;",
                    LocalGet(1)
                );
                c.push(End);
            }
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(2),
                cast(array),
                LocalGet(3),
                I32Const(1),
                I32Add,
                ArrayGet(array),
                LocalGet(1),
                call!(COLUMN_LISTENER, callback, desc),
                End,
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown column model operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
