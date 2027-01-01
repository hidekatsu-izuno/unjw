//! Accessible table objects follow the live view order, including reordered
//! columns and sorted rows. Cells ask the application renderer for metadata.
use super::*;
use unjw_swing::api::{
    accessible as ax,
    column::{COL_GET, COLUMN, COLUMN_MODEL, RENDERER},
    component::COMPONENT,
    icon::CONTEXT,
    jlist, table, table_access as a, table_header as h,
    views::{RENDER, RENDERER_AT, TABLE, TABLE_MODEL},
};
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const ROLE: &str = "javax/accessibility/AccessibleRole";
const STATE: &str = "javax/accessibility/AccessibleState";
const STATES: &str = "javax/accessibility/AccessibleStateSet";
const AWT: &str = "java/awt/Component";
const AC: &str = "javax/accessibility/AccessibleComponent";
const RECT: &str = "java/awt/Rectangle";
const COLS: &str = "()Ljavax/swing/table/TableColumnModel;";
const PROP: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const SEL: &str = "javax/swing/ListSelectionModel";
const GET_SEL: &str = "()Ljavax/swing/ListSelectionModel;";
const LISTEN: &str = "(Ljavax/swing/event/ListSelectionListener;)V";
const OBJ: &str = "()Ljava/lang/Object;";
const BOOL: &str = "(Ljava/lang/Object;)Z";
const HIT: &str = "(Ljava/awt/Point;)I";
macro_rules! methods {
    ($l:ident,$class:ident,$m:ident,$c:ident,$n:ident) => {
        macro_rules! call {
            ($owner:expr,$key:expr,$ty:expr) => {
                Call(
                    $l.virtual_call(
                        $class,
                        &method($owner, $key, $ty),
                        matches!(
                            $owner,
                            RENDERER
                                | COLUMN_MODEL
                                | TABLE_MODEL
                                | SEL
                                | a::ACCESSIBLE
                                | AC
                                | "javax/swing/CellEditor"
                        ),
                    )?
                    .0,
                )
            };
        }
        macro_rules! own {
            ($key:expr,$ty:expr) => {
                call!($n, $key, $ty)
            };
        }
        macro_rules! get {
            ($key:expr,$ty:expr) => {
                field(
                    $class,
                    read_slot($l, $class, $m, $n, $key, $ty)?,
                    0,
                    &mut $c,
                )
            };
        }
        macro_rules! set {
            ($key:expr,$ty:expr,$val:expr) => {
                $c.extend([
                    LocalGet(0),
                    cast($class),
                    $val,
                    store($class, slot($l, $class, $m, $n, $key, $ty)?),
                ])
            };
        }
        macro_rules! lit {
            ($s:expr) => {
                Call($l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
            };
        }
        macro_rules! alloc {
            ($ty:expr,$sig:expr,$temp:expr) => {{
                let id = $l.allocate($class, $ty)?;
                let init = $l
                    .construct($class, &method($ty, "<init>", $sig), id, id)?
                    .context("table accessibility")?;
                $c.extend([$l.new_object(id), LocalTee($temp)]);
                Call(init)
            }};
        }
    };
}
mod cell;
mod events;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(n, a::CELL | a::ENTRY | a::BAR_CELL) {
        return cell::bind(l, class, m, c);
    }
    if n == a::CHANGE
        || matches!(
            k,
            "valueChanged"
                | "tableChanged"
                | "propertyChange"
                | "columnAdded"
                | "columnMoved"
                | "columnRemoved"
                | "columnSelectionChanged"
                | "columnMarginChanged"
                | "editingStopped"
                | "editingCanceled"
                | "tableRowsInserted"
                | "tableRowsDeleted"
        )
    {
        return events::bind(l, class, m, c);
    }
    methods!(l, class, m, c, n);
    let owner = l.signature(d)?.params.len() as u32 + 1;
    let tmp = owner + 1;
    let row = owner + 2;
    let col = owner + 3;
    let i = owner + 4;
    let obj = owner + 5;
    let num = owner + 6;
    let temp = owner + 7;
    let locals = vec![PAYLOAD, PAYLOAD, INT, INT, INT, PAYLOAD, INT, INT];
    let header = matches!(n, a::HEAD | a::BAR | h::HEADER);
    let ty = if header {
        h::HEADER_TYPE
    } else {
        h::TABLE_TYPE
    };
    let component = if header { h::HEADER } else { TABLE };
    if k != "<init>" && k != "getAccessibleContext" {
        get!(if n == a::BAR { "header" } else { "owner" }, ty);
        c.push(LocalSet(owner));
    }
    macro_rules! grid {
        ($key:expr,$ty:expr) => {
            c.extend([LocalGet(owner), call!(TABLE, $key, $ty)])
        };
    }
    macro_rules! columns {
        () => {{
            if header {
                c.extend([
                    LocalGet(owner),
                    call!(h::HEADER, "getColumnModel", COLS),
                    call!(COLUMN_MODEL, "getColumnCount", "()I"),
                ]);
            } else {
                grid!("getColumnCount", "()I");
            }
        }};
    }
    macro_rules! index {
        () => {{
            c.extend([
                LocalGet(0),
                LocalGet(1),
                own!("getAccessibleRowAtIndex", "(I)I"),
                LocalSet(row),
                LocalGet(0),
                LocalGet(1),
                own!("getAccessibleColumnAtIndex", "(I)I"),
                LocalSet(col),
            ]);
        }};
    }
    macro_rules! cells {
        () => {{
            let table = l.classes.load(TABLE)?;
            field(
                table,
                read_slot(l, class, m, TABLE, "cellSelectionEnabled", "Z")?,
                owner,
                &mut c,
            );
        }};
    }
    match k {
        "getAccessibleContext" => {
            let cache = slot(l, class, m, COMPONENT, "accessibleContext", CONTEXT)?;
            field(class, cache, 0, &mut c);
            c.extend([LocalTee(tmp), RefIsNull, If(E)]);
            let init = alloc!(
                if header { a::HEAD } else { a::GRID },
                if header { h::SET_HEADER } else { h::SET_TABLE },
                tmp
            );
            c.extend([
                LocalGet(0),
                init,
                LocalGet(0),
                cast(class),
                LocalGet(tmp),
                store(class, cache),
                End,
                LocalGet(tmp),
            ]);
        }
        "<init>" if n == a::BAR => {
            set!("grid", "Ljavax/swing/JTable$AccessibleJTable;", LocalGet(1));
            set!("header", ty, LocalGet(2));
        }
        "<init>" => {
            let base = l.classes.load(ax::BASE_CONTEXT)?;
            let init = l
                .construct(
                    class,
                    &method(ax::BASE_CONTEXT, k, "(Ljavax/swing/JComponent;)V"),
                    base,
                    class,
                )?
                .context("component context")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            set!("owner", ty, LocalGet(1));
            if n == a::GRID {
                events::install(l, class, m, &mut c, tmp)?;
            }
        }
        "getAccessibleRole" => constant(
            l,
            class,
            m,
            &mut c,
            ROLE,
            if header { "PANEL" } else { "TABLE" },
        )?,
        "getAccessibleTable" => c.push(LocalGet(0)),
        "getAccessibleSelection" if d == a::GET_SEL => c.push(LocalGet(0)),
        "getAccessibleChildrenCount" => {
            columns!();
            if !header {
                grid!("getRowCount", "()I");
                c.push(I32Mul);
            }
        }
        "getAccessibleColumnCount" => columns!(),
        "getAccessibleRowCount" => {
            if header {
                c.push(I32Const(1));
            } else {
                grid!("getRowCount", "()I");
            }
        }
        "getAccessibleRow"
        | "getAccessibleRowAtIndex"
        | "getAccessibleColumn"
        | "getAccessibleColumnAtIndex" => {
            columns!();
            c.extend([
                LocalTee(num),
                I32Eqz,
                If(E),
                I32Const(-1),
                Return,
                End,
                LocalGet(1),
                LocalGet(num),
                if k.contains("Column") {
                    I32RemS
                } else {
                    I32DivS
                },
            ]);
        }
        "getAccessibleIndex" | "getAccessibleIndexAt" => {
            c.push(LocalGet(1));
            columns!();
            c.extend([I32Mul, LocalGet(2), I32Add]);
        }
        "getAccessibleAt" if d == jlist::HIT => {
            c.extend([
                LocalGet(owner),
                LocalGet(1),
                call!(component, "columnAtPoint", HIT),
                LocalTee(col),
                I32Const(0),
                I32LtS,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
            ]);
            if header {
                c.extend([LocalGet(col), own!("getAccessibleChild", a::CHILD)]);
            } else {
                c.extend([
                    LocalGet(owner),
                    LocalGet(1),
                    call!(TABLE, "rowAtPoint", HIT),
                    LocalGet(col),
                    own!("getAccessibleAt", a::AT),
                ]);
            }
        }
        "getAccessibleAt" if n == a::BAR => {
            get!("grid", "Ljavax/swing/JTable$AccessibleJTable;");
            c.push(LocalSet(tmp));
            let init = alloc!(a::BAR_CELL, a::BAR_CELL_INIT, obj);
            c.extend([LocalGet(tmp), LocalGet(1), LocalGet(2), LocalGet(owner)]);
            cell::header_renderer(l, class, &mut c, owner, 2, tmp)?;
            c.extend([init, LocalGet(obj)]);
        }
        "getAccessibleAt" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            own!("getAccessibleIndexAt", "(II)I"),
            own!("getAccessibleChild", a::CHILD),
        ]),
        "getAccessibleChild" => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                own!("getAccessibleChildrenCount", "()I"),
                I32GeU,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            if header {
                cell::header_renderer(l, class, &mut c, owner, 1, tmp)?;
                c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
                let init = alloc!(a::ENTRY, a::ENTRY_INIT, obj);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(owner),
                    LocalGet(owner),
                    call!(h::HEADER, "getTable", h::GET_TABLE),
                    init,
                    LocalGet(obj),
                ]);
            } else {
                index!();
                grid!("getEditingRow", "()I");
                c.extend([LocalGet(row), I32Eq]);
                grid!("getEditingColumn", "()I");
                c.extend([LocalGet(col), I32Eq, I32And, If(E)]);
                grid!("getEditorComponent", a::GET_AWT);
                c.push(LocalTee(tmp));
                let accessible = l.classes.load(a::ACCESSIBLE)?;
                l.type_test(accessible, &mut c);
                c.extend([If(E), LocalGet(tmp), Return, End, End]);
                let init = alloc!(a::CELL, a::CELL_INIT, obj);
                c.extend([
                    LocalGet(0),
                    LocalGet(owner),
                    LocalGet(row),
                    LocalGet(col),
                    LocalGet(1),
                    init,
                    LocalGet(obj),
                ]);
            }
        }
        "getAccessibleRowExtentAt" | "getAccessibleColumnExtentAt" => c.push(I32Const(1)),
        "getAccessibleRowHeader" => c.push(RefNull(NULL_REF)),
        "setAccessibleColumnHeader" | "setAccessibleRowHeader" => {}
        _ if n == a::BAR => {
            if d.ends_with("[I") {
                let id = l.classes.load("[I")?;
                c.extend([I32Const(0), l.new_array(id)]);
            } else if d.ends_with('Z') {
                c.push(I32Const(0));
            } else if d.ends_with(';') {
                c.push(RefNull(NULL_REF));
            }
        }
        "getAccessibleColumnHeader" => {
            grid!("getTableHeader", h::GET_HEADER);
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            let init = alloc!(a::BAR, a::BAR_INIT, obj);
            c.extend([LocalGet(0), LocalGet(tmp), init, LocalGet(obj)]);
        }
        "getAccessibleCaption"
        | "getAccessibleSummary"
        | "setAccessibleCaption"
        | "setAccessibleSummary" => {
            let caption = k.ends_with("Caption");
            let key = if caption { "caption" } else { "summary" };
            get!(key, a::ACCESS_TYPE);
            if k.starts_with("set") {
                c.push(LocalSet(tmp));
                set!(key, a::ACCESS_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!(if caption {
                        "accessibleTableCaptionChanged"
                    } else {
                        "accessibleTableSummaryChanged"
                    }),
                    LocalGet(tmp),
                    LocalGet(1),
                    call!(a::CTX, "firePropertyChange", PROP),
                ]);
            }
        }
        "getAccessibleRowDescription"
        | "getAccessibleColumnDescription"
        | "setAccessibleRowDescription"
        | "setAccessibleColumnDescription" => {
            let rowdesc = k.contains("Row");
            let key = if rowdesc {
                "rowDescription"
            } else {
                "columnDescription"
            };
            if rowdesc {
                grid!("getRowCount", "()I");
            } else {
                columns!();
            }
            c.extend([
                LocalSet(num),
                LocalGet(1),
                LocalGet(num),
                I32GeU,
                If(E),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "toString", "(I)Ljava/lang/String;"),
                    false,
                )?),
                LocalSet(tmp),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                LocalGet(tmp),
                &mut c,
            );
            c.push(End);
            let arr = l.classes.load(a::ACCESS_ARRAY)?;
            get!(key, a::ACCESS_ARRAY);
            c.extend([LocalTee(tmp), RefIsNull, If(E)]);
            if k.starts_with("set") {
                c.extend([LocalGet(num), l.new_array(arr), LocalSet(tmp)]);
                set!(key, a::ACCESS_ARRAY, LocalGet(tmp));
            } else {
                c.extend([RefNull(NULL_REF), Return]);
            }
            c.extend([End, LocalGet(tmp), cast(arr), LocalGet(1)]);
            if k.starts_with("set") {
                c.extend([LocalGet(2), ArraySet(arr)]);
            } else {
                c.push(ArrayGet(arr));
            }
        }
        "isAccessibleRowSelected" | "isAccessibleColumnSelected" => c.extend([
            LocalGet(owner),
            LocalGet(1),
            call!(
                TABLE,
                if k.contains("Row") {
                    "isRowSelected"
                } else {
                    "isColumnSelected"
                },
                d
            ),
        ]),
        "getSelectedAccessibleRows" | "getSelectedAccessibleColumns" => grid!(
            if k.ends_with("Rows") {
                "getSelectedRows"
            } else {
                "getSelectedColumns"
            },
            d
        ),
        "isAccessibleSelected" => c.extend([
            LocalGet(owner),
            LocalGet(1),
            LocalGet(2),
            call!(TABLE, "isCellSelected", d),
        ]),
        "isAccessibleChildSelected" | "addAccessibleSelection" | "removeAccessibleSelection" => {
            index!();
            if k.starts_with("is") {
                c.extend([
                    LocalGet(owner),
                    LocalGet(row),
                    LocalGet(col),
                    call!(TABLE, "isCellSelected", "(II)Z"),
                ]);
            } else if k.starts_with("add") {
                c.extend([
                    LocalGet(owner),
                    LocalGet(row),
                    LocalGet(col),
                    I32Const(1),
                    I32Const(0),
                    call!(TABLE, "changeSelection", "(IIZZ)V"),
                ]);
            } else {
                cells!();
                c.push(If(E));
                for (axis, key) in [
                    (row, "removeRowSelectionInterval"),
                    (col, "removeColumnSelectionInterval"),
                ] {
                    c.extend([
                        LocalGet(owner),
                        LocalGet(axis),
                        LocalGet(axis),
                        call!(TABLE, key, "(II)V"),
                    ]);
                }
                c.push(End);
            }
        }
        "clearAccessibleSelection" => grid!("clearSelection", "()V"),
        "selectAllAccessibleSelection" => {
            cells!();
            c.extend([
                If(E),
                LocalGet(owner),
                call!(TABLE, "selectAll", "()V"),
                End,
            ]);
        }
        "getAccessibleSelectionCount" => {
            grid!("getSelectedRowCount", "()I");
            c.push(LocalSet(row));
            grid!("getSelectedColumnCount", "()I");
            c.push(LocalSet(col));
            cells!();
            c.extend([If(E), LocalGet(row), LocalGet(col), I32Mul, Return, End]);
            grid!("getRowSelectionAllowed", "()Z");
            c.push(If(E));
            columns!();
            c.extend([
                LocalGet(row),
                I32Mul,
                LocalSet(num),
                Else,
                I32Const(0),
                LocalSet(row),
                End,
            ]);
            grid!("getColumnSelectionAllowed", "()Z");
            c.extend([If(E), LocalGet(num)]);
            grid!("getRowCount", "()I");
            c.extend([
                LocalGet(row),
                I32Sub,
                LocalGet(col),
                I32Mul,
                I32Add,
                LocalSet(num),
                End,
                LocalGet(num),
            ]);
        }
        "getAccessibleSelection" => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                own!("getAccessibleSelectionCount", "()I"),
                I32GeU,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            columns!();
            c.push(LocalSet(num));
            cells!();
            c.push(LocalSet(temp));
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(i),
                LocalGet(0),
                own!("getAccessibleChildrenCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(i),
                LocalGet(num),
                I32DivS,
                LocalSet(row),
                LocalGet(i),
                LocalGet(num),
                I32RemS,
                LocalSet(col),
            ]);
            grid!("getRowSelectionAllowed", "()Z");
            c.extend([
                LocalGet(owner),
                LocalGet(row),
                call!(TABLE, "isRowSelected", "(I)Z"),
                I32And,
            ]);
            grid!("getColumnSelectionAllowed", "()Z");
            c.extend([
                LocalGet(owner),
                LocalGet(col),
                call!(TABLE, "isColumnSelected", "(I)Z"),
                I32And,
            ]);
            c.extend([
                LocalGet(temp),
                I32Eqz,
                I32Or,
                I32And,
                LocalGet(temp),
                I32Eqz,
                LocalGet(owner),
                call!(TABLE, "getColumnSelectionAllowed", "()Z"),
                I32And,
                LocalGet(owner),
                LocalGet(col),
                call!(TABLE, "isColumnSelected", "(I)Z"),
                I32And,
                I32Or,
                If(E),
                LocalGet(1),
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(i),
                own!("getAccessibleChild", a::CHILD),
                Return,
                End,
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalSet(1),
                End,
                LocalGet(i),
                I32Const(1),
                I32Add,
                LocalSet(i),
                Br(0),
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        _ => bail!("unknown table accessibility method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn constant<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    ty: &str,
    key: &str,
) -> Result<()> {
    let id = l.classes.load(ty)?;
    let index = l
        .field(
            class,
            m,
            &FieldRef {
                class: ty.into(),
                name: key.into(),
                descriptor: format!("L{ty};"),
            },
            true,
            false,
        )?
        .index;
    c.extend([Call(l.initialize(id)), GlobalGet(index)]);
    Ok(())
}
