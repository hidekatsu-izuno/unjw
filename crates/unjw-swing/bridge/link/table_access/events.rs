//! Keep listener registrations aligned with replacement models and translate
//! changes into the table ranges exposed by AccessibleTableModelChange.
use super::*;
use unjw_swing::api::column::COLUMN_EVENT;
const PROP_EVENT: &str = "java/beans/PropertyChangeEvent";
const COL_LISTEN: &str = "(Ljavax/swing/event/TableColumnModelListener;)V";
const MODEL_LISTEN: &str = "(Ljavax/swing/event/TableModelListener;)V";
const CELL_LISTEN: &str = "(Ljavax/swing/event/CellEditorListener;)V";
const BOOLEAN: &str = "java/lang/Boolean";
const VALUE: &str = "(Z)Ljava/lang/Boolean;";
const LEAD: &str = "getLeadSelectionIndex";
pub(super) fn install<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    tmp: u32,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TABLE_MODEL | COLUMN_MODEL | SEL),
                )?
                .0,
            )
        };
    }
    c.extend([
        LocalGet(1),
        Call(
            l.string_literal(
                &"JTable.forceAutoStartsEdit"
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            )
            .1,
        ),
        I32Const(1),
        Call(l.call(class, &method(BOOLEAN, "valueOf", VALUE), false)?),
        call!(
            COMPONENT,
            "putClientProperty",
            "(Ljava/lang/Object;Ljava/lang/Object;)V"
        ),
        LocalGet(1),
        LocalGet(0),
        call!(
            AWT,
            "addPropertyChangeListener",
            "(Ljava/beans/PropertyChangeListener;)V"
        ),
    ]);
    for (key, cols) in [("previousFocusedRow", false), ("previousFocusedCol", true)] {
        c.push(LocalGet(1));
        if cols {
            c.extend([
                call!(TABLE, "getColumnModel", COLS),
                LocalTee(tmp),
                LocalGet(0),
                call!(COLUMN_MODEL, "addColumnModelListener", COL_LISTEN),
                LocalGet(tmp),
                call!(COLUMN_MODEL, "getSelectionModel", GET_SEL),
            ]);
        } else {
            c.push(call!(TABLE, "getSelectionModel", GET_SEL));
        }
        c.extend([
            LocalTee(tmp),
            LocalGet(0),
            call!(SEL, "addListSelectionListener", LISTEN),
            LocalGet(0),
            cast(class),
            LocalGet(tmp),
            call!(SEL, LEAD, "()I"),
            store(class, slot(l, class, m, a::GRID, key, "I")?),
        ]);
    }
    c.extend([
        LocalGet(1),
        call!(TABLE, "getModel", "()Ljavax/swing/table/TableModel;"),
        LocalGet(0),
        call!(TABLE_MODEL, "addTableModelListener", MODEL_LISTEN),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    methods!(l, class, m, c, n);
    if n == a::CHANGE {
        if k == "<init>" {
            for (i, key) in a::CHANGE_FIELDS.into_iter().enumerate() {
                set!(key, "I", LocalGet(i as u32 + 2));
            }
        } else {
            let key = match k {
                "getType" => "type",
                "getFirstRow" => "firstRow",
                "getLastRow" => "lastRow",
                "getFirstColumn" => "firstColumn",
                _ => "lastColumn",
            };
            get!(key, "I");
        }
        c.push(End);
        return Ok(Body::new([], c));
    }
    let locals = vec![PAYLOAD, PAYLOAD, INT, INT, INT, INT, INT];
    get!("owner", h::TABLE_TYPE);
    c.push(LocalSet(2));
    macro_rules! notify {
        ($key:expr,$old:expr,$new:expr) => {
            c.extend([
                LocalGet(0),
                lit!($key),
                $old,
                $new,
                call!(a::CTX, "firePropertyChange", PROP),
            ])
        };
    }
    macro_rules! changed {
        () => {{
            let ctor = alloc!(a::CHANGE, a::CHANGE_INIT, 3);
            c.extend([
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(8),
                ctor,
            ]);
            notify!(
                "accessibleTableModelChanged",
                RefNull(NULL_REF),
                LocalGet(3)
            );
        }};
    }
    match k {
        "propertyChange" => {
            for (property, kind, suffix, sig) in [
                ("selectionModel", SEL, "ListSelectionListener", LISTEN),
                ("model", TABLE_MODEL, "TableModelListener", MODEL_LISTEN),
                (
                    "columnModel",
                    COLUMN_MODEL,
                    "ColumnModelListener",
                    COL_LISTEN,
                ),
                (
                    "tableCellEditor",
                    "javax/swing/CellEditor",
                    "CellEditorListener",
                    CELL_LISTEN,
                ),
            ] {
                c.extend([
                    lit!(property),
                    LocalGet(1),
                    call!(PROP_EVENT, "getPropertyName", "()Ljava/lang/String;"),
                    call!("java/lang/String", "equals", BOOL),
                    If(E),
                ]);
                for (value, op) in [("getOldValue", "remove"), ("getNewValue", "add")] {
                    c.extend([LocalGet(1), call!(PROP_EVENT, value, OBJ), LocalTee(3)]);
                    let ty = l.classes.load(kind)?;
                    l.type_test(ty, &mut c);
                    c.extend([
                        If(E),
                        LocalGet(3),
                        LocalGet(0),
                        call!(kind, &format!("{op}{suffix}"), sig),
                    ]);
                    if kind == COLUMN_MODEL {
                        c.extend([
                            LocalGet(3),
                            call!(COLUMN_MODEL, "getSelectionModel", GET_SEL),
                            LocalGet(0),
                            call!(SEL, &format!("{op}ListSelectionListener"), LISTEN),
                        ]);
                    }
                    c.push(End);
                }
                c.extend([Return, End]);
            }
        }
        "columnSelectionChanged" | "editingCanceled" => {}
        "valueChanged" => {
            let boolean = Call(l.call(class, &method(BOOLEAN, "valueOf", VALUE), false)?);
            c.extend([
                LocalGet(0),
                lit!("AccessibleSelection"),
                I32Const(0),
                boolean.clone(),
                I32Const(1),
                boolean,
                call!(a::CTX, "firePropertyChange", PROP),
            ]);
            c.extend([
                LocalGet(2),
                call!(TABLE, "getSelectionModel", GET_SEL),
                call!(SEL, LEAD, "()I"),
                LocalSet(4),
                LocalGet(2),
                call!(TABLE, "getColumnModel", COLS),
                call!(COLUMN_MODEL, "getSelectionModel", GET_SEL),
                call!(SEL, LEAD, "()I"),
                LocalSet(5),
            ]);
            get!("previousFocusedRow", "I");
            c.extend([LocalTee(6), LocalGet(4), I32Ne]);
            get!("previousFocusedCol", "I");
            c.extend([
                LocalTee(7),
                LocalGet(5),
                I32Ne,
                I32Or,
                If(E),
                LocalGet(0),
                lit!("AccessibleActiveDescendant"),
                LocalGet(0),
                LocalGet(6),
                LocalGet(7),
                own!("getAccessibleAt", a::AT),
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                own!("getAccessibleAt", a::AT),
                call!(a::CTX, "firePropertyChange", PROP),
            ]);
            set!("previousFocusedRow", "I", LocalGet(4));
            set!("previousFocusedCol", "I", LocalGet(5));
            c.push(End);
        }
        _ => {
            notify!(
                "AccessibleVisibleData",
                RefNull(NULL_REF),
                RefNull(NULL_REF)
            );
            if k.starts_with("table") {
                if k == "tableChanged" {
                    c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
                }
                for (getter, i) in [
                    ("getType", 4),
                    ("getFirstRow", 5),
                    ("getLastRow", 6),
                    ("getColumn", 7),
                ] {
                    c.extend([
                        LocalGet(1),
                        call!(table::TABLE_EVENT, getter, "()I"),
                        LocalSet(i),
                    ]);
                }
                c.extend([
                    LocalGet(7),
                    LocalTee(8),
                    I32Const(-1),
                    I32Eq,
                    If(E),
                    I32Const(0),
                    LocalSet(7),
                    LocalGet(2),
                    call!(TABLE, "getColumnCount", "()I"),
                    I32Const(1),
                    I32Sub,
                    LocalSet(8),
                    End,
                ]);
                changed!();
            } else if matches!(k, "columnAdded" | "columnRemoved" | "columnMoved") {
                c.extend([
                    I32Const(if k == "columnAdded" { 1 } else { -1 }),
                    LocalSet(4),
                    LocalGet(1),
                    call!(COLUMN_EVENT, "getFromIndex", "()I"),
                    LocalSet(7),
                    LocalGet(1),
                    call!(
                        COLUMN_EVENT,
                        if k == "columnMoved" {
                            "getFromIndex"
                        } else {
                            "getToIndex"
                        },
                        "()I"
                    ),
                    LocalSet(8),
                ]);
                changed!();
                if k == "columnMoved" {
                    c.extend([
                        I32Const(1),
                        LocalSet(4),
                        LocalGet(1),
                        call!(COLUMN_EVENT, "getToIndex", "()I"),
                        LocalTee(7),
                        LocalSet(8),
                    ]);
                    changed!();
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
