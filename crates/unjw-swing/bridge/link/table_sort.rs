//! Connect the table to a RowSorter supplied by the application. Row
//! coordinate mapping and saved selection live in the Rust sorting module.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    jlist::SEL,
    rows::TS,
    sorter::{SORT_EVENT, SORTER},
    table::TABLE_EVENT,
    table_header,
    table_sort::{CHANGE, GET, LISTEN, MODEL, NOTIFY_MODEL, RESTORE, SET, SORT_TYPE},
    views::{GET_SELECTION, SET_MODEL, TABLE, TABLE_MODEL},
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), matches!($t, SEL | TABLE_MODEL))?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! private {
        ($k:expr,$d:expr) => {
            l.special_call(class, &method(TABLE, $k, $d), false)?.0
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, TABLE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, TABLE, $k, $d)?),
            ])
        };
    }
    macro_rules! rows {
        () => {
            c.extend([
                LocalGet(0),
                call!(TABLE, "getSelectionModel", GET_SELECTION),
            ])
        };
    }
    match key {
        "getRowCount" | "convertRowIndexToView" | "convertRowIndexToModel" => {
            let count = key == "getRowCount";
            let n = if count { 1 } else { 2 };
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getRowSorter", GET),
                LocalTee(n),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
            ]);
            if count {
                c.extend([
                    LocalGet(0),
                    call!(TABLE, "getModel", MODEL),
                    call!(TABLE_MODEL, key, "()I"),
                    Else,
                    LocalGet(n),
                    call!(SORTER, "getViewRowCount", "()I"),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    Else,
                    LocalGet(n),
                    LocalGet(1),
                    call!(SORTER, key, "(I)I"),
                ]);
            }
            c.push(End);
        }
        "getRowSorter" => get!("rowSorter", SORT_TYPE),
        "getAutoCreateRowSorter" => get!("autoCreateRowSorter", "Z"),
        "getUpdateSelectionOnSort" => get!("updateSelectionOnSort", "Z"),
        "setUpdateSelectionOnSort" | "setAutoCreateRowSorter" => {
            let auto = key == "setAutoCreateRowSorter";
            let name = if auto {
                "autoCreateRowSorter"
            } else {
                "updateSelectionOnSort"
            };
            locals.push(ValType::I32);
            get!(name, "Z");
            c.push(LocalSet(2));
            put!(name, "Z", LocalGet(1));
            if auto {
                c.extend([
                    LocalGet(1),
                    If(EMPTY),
                    LocalGet(0),
                    Call(private!("installRowSorter", "()V")),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                lit!(name),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        "installRowSorter" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, TS)?;
            let init = l
                .construct(class, &method(TS, "<init>", SET_MODEL), ty, ty)?
                .context("table sorter")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                call!(TABLE, "getModel", MODEL),
                Call(init),
                LocalGet(0),
                LocalGet(1),
                call!(TABLE, "setRowSorter", SET),
            ]);
        }
        "setRowSorter" => {
            locals.push(PAYLOAD);
            get!("rowSorter", SORT_TYPE);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(0),
                call!(SORTER, "removeRowSorterListener", LISTEN),
                End,
            ]);
            put!("rowSorter", SORT_TYPE, RefNull(NULL_REF));
            put!("rowModel", "Ljavax/swing/SizeSequence;", RefNull(NULL_REF));
            put!("savedModelRows", "[I", RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                Call(private!("clearSelectionAndLeadAnchor", "()V")),
            ]);
            put!("rowSorter", SORT_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(SORTER, "addRowSorterListener", LISTEN),
                End,
                LocalGet(0),
                call!(TABLE, "resizeAndRepaint", "()V"),
            ]);
            for name in ["rowSorter", "sorter"] {
                c.extend([
                    LocalGet(0),
                    lit!(name),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
        }
        "sorterChanged" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    SORT_EVENT,
                    "getType",
                    "()Ljavax/swing/event/RowSorterEvent$Type;"
                ),
                call!("java/lang/Enum", "ordinal", "()I"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "getTableHeader", table_header::GET_HEADER),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(COMPONENT, "repaint", "()V"),
                End,
                Return,
                End,
            ]);
            get!("syncingSorter", "Z");
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                Call(private!("processSortChange", CHANGE)),
                End,
            ]);
        }
        "processSortChange" => {
            locals.push(PAYLOAD);
            let ints = l.classes.load("[I")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                call!(TABLE, "getRowSorter", GET),
                LocalGet(0),
                call!(TABLE, "getSelectedRows", "()[I"),
                cast(ints),
            ]);
            get!("savedModelRows", "[I");
            for k in ["getAnchorSelectionIndex", "getLeadSelectionIndex"] {
                rows!();
                c.push(call!(SEL, k, "()I"));
            }
            c.extend([
                LocalGet(0),
                call!(TABLE, "getUpdateSelectionOnSort", "()Z"),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                LocalGet(0),
                call!(TABLE, "getModel", MODEL),
                call!(TABLE_MODEL, "getRowCount", "()I"),
                I32Ne,
                End,
                I32Const(slot(l, class, m, TABLE, "syncingSorter", "Z")? as i32),
                RefFunc(vf!(SORT_EVENT, "getPreviousRowCount", "()I")),
                RefFunc(vf!(SORT_EVENT, "convertPreviousRowIndexToModel", "(I)I")),
                RefFunc(vf!(SORTER, "convertRowIndexToModel", "(I)I")),
                RefFunc(vf!(SORTER, "convertRowIndexToView", "(I)I")),
                RefFunc(private!("notifyRowSorter", NOTIFY_MODEL)),
                RefFunc(private!("restoreSortedSelection", RESTORE)),
                Call(l.import(Import::SwingTableSortRemap)),
                LocalSet(3),
            ]);
            put!("savedModelRows", "[I", LocalGet(3));
            c.extend([LocalGet(0), call!(TABLE, "resizeAndRepaint", "()V")]);
        }
        "notifyRowSorter" => {
            let ints = l.classes.load("[I")?;
            c.extend([
                LocalGet(0),
                call!(TABLE, "getRowSorter", GET),
                I32Const(0),
                l.new_array(ints),
            ]);
            for k in ["getFirstRow", "getLastRow", "getType", "getColumn"] {
                c.extend([LocalGet(1), call!(TABLE_EVENT, k, "()I")]);
            }
            for (k, d) in [
                ("modelStructureChanged", "()V"),
                ("allRowsChanged", "()V"),
                ("rowsInserted", "(II)V"),
                ("rowsDeleted", "(II)V"),
                ("rowsUpdated", "(II)V"),
                ("rowsUpdated", "(III)V"),
            ] {
                c.push(RefFunc(vf!(SORTER, k, d)));
            }
            c.push(Call(l.import(Import::SwingTableSortNotify)));
        }
        "restoreSortedSelection" => {
            rows!();
            c.extend([LocalGet(1), cast(l.classes.load("[I")?)]);
            for (k, d) in [
                ("setValueIsAdjusting", "(Z)V"),
                ("clearSelection", "()V"),
                ("addSelectionInterval", "(II)V"),
                ("removeSelectionInterval", "(II)V"),
                ("setAnchorSelectionIndex", "(I)V"),
                ("setLeadSelectionIndex", "(I)V"),
                ("isSelectedIndex", "(I)Z"),
            ] {
                c.push(RefFunc(vf!(SEL, k, d)));
            }
            c.push(Call(l.import(Import::SwingTableSortRestore)));
        }
        _ => bail!("unknown table sorting method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
