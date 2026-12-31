//! TableModel bindings. Rust owns dimension validation, cell remapping and
//! event bounds. Keep Java callbacks virtual so listeners see the new state.
use super::*;
use unjw_swing::TableEdit;
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    if m.class == TABLE_EVENT {
        let ctor = key == "<init>";
        if ctor {
            let parent = l.classes.load("java/util/EventObject")?;
            let init = l
                .construct(
                    class,
                    &method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V"),
                    parent,
                    class,
                )?
                .context("event source")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
        }
        for (i, (name, getter, default)) in [
            ("firstRow", "getFirstRow", I32Const(0)),
            (
                "lastRow",
                "getLastRow",
                if next == 3 {
                    LocalGet(2)
                } else {
                    I32Const(i32::MAX)
                },
            ),
            ("column", "getColumn", I32Const(-1)),
            ("type", "getType", I32Const(0)),
        ]
        .into_iter()
        .enumerate()
        {
            let index = slot(l, class, m, TABLE_EVENT, name, "I")?;
            if ctor {
                let arg = i as u32 + 2;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    if arg < next { LocalGet(arg) } else { default },
                    store(class, index),
                ]);
            } else if key == getter {
                field(class, index, 0, &mut c);
            }
        }
    } else if m.class == TABLE_BASE {
        match key {
            "<init>" | "setValueAt" => {}
            "isCellEditable" => c.push(I32Const(0)),
            "fireTableChanged" => {
                let snapshot = l
                    .virtual_call(
                        class,
                        &method(
                            TABLE_BASE,
                            "getTableModelListeners",
                            "()[Ljavax/swing/event/TableModelListener;",
                        ),
                        false,
                    )?
                    .0;
                let array = l.classes.load(TABLE_ARRAY)?;
                let notify = l
                    .virtual_call(
                        class,
                        &method(TABLE_LISTENER, "tableChanged", CHANGED),
                        true,
                    )?
                    .0;
                locals.extend([PAYLOAD, ValType::I32]);
                c.extend([
                    LocalGet(0),
                    Call(snapshot),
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
            }
            _ => {
                let args = match key {
                    "fireTableDataChanged" => {
                        [I32Const(0), I32Const(i32::MAX), I32Const(-1), I32Const(0)]
                    }
                    "fireTableStructureChanged" => {
                        [I32Const(-1), I32Const(-1), I32Const(-1), I32Const(0)]
                    }
                    "fireTableCellUpdated" => [LocalGet(1), LocalGet(1), LocalGet(2), I32Const(0)],
                    _ => [
                        LocalGet(1),
                        LocalGet(2),
                        I32Const(-1),
                        I32Const(match key {
                            "fireTableRowsInserted" => 1,
                            "fireTableRowsDeleted" => -1,
                            _ => 0,
                        }),
                    ],
                };
                locals.push(PAYLOAD);
                notify(l, class, next, args, &mut c)?;
            }
        }
    } else {
        let rows = slot(l, class, m, TABLE, "rows", "I")?;
        let cols = slot(l, class, m, TABLE, "columns", "I")?;
        let cells = slot(l, class, m, TABLE, "cells", "[Ljava/lang/Object;")?;
        let array = l.classes.load("[Ljava/lang/Object;")?;
        match key {
            "getRowCount" => field(class, rows, 0, &mut c),
            "getColumnCount" => field(class, cols, 0, &mut c),
            "isCellEditable" => c.push(I32Const(1)),
            "getValueAt" | "setValueAt" => {
                let write = key == "setValueAt";
                let row = if write { 2 } else { 1 };
                for (arg, dim) in [(row, rows), (row + 1, cols)] {
                    c.push(LocalGet(arg));
                    field(class, dim, 0, &mut c);
                    c.push(I32GeU);
                }
                c.extend([I32Or, If(EMPTY)]);
                throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
                c.push(End);
                field(class, cells, 0, &mut c);
                c.extend([cast(array), LocalGet(row)]);
                field(class, cols, 0, &mut c);
                c.extend([I32Mul, LocalGet(row + 1), I32Add]);
                if write {
                    let fire = l
                        .virtual_call(
                            class,
                            &method(TABLE_BASE, "fireTableCellUpdated", "(II)V"),
                            false,
                        )?
                        .0;
                    c.extend([
                        LocalGet(1),
                        ArraySet(array),
                        LocalGet(0),
                        LocalGet(2),
                        LocalGet(3),
                        Call(fire),
                    ]);
                } else {
                    c.push(ArrayGet(array));
                }
            }
            _ => {
                let edit = match key {
                    "<init>" => TableEdit::Init,
                    "setRowCount" | "setNumRows" => TableEdit::Rows,
                    "setColumnCount" => TableEdit::Columns,
                    "insertRow" | "addRow" => TableEdit::Insert,
                    "removeRow" => TableEdit::Remove,
                    "moveRow" => TableEdit::Move,
                    _ => anyhow::bail!("unknown table operation {key}"),
                };
                if edit == TableEdit::Init {
                    c.extend([
                        I32Const(0),
                        l.new_array(array),
                        I32Const(edit as i32),
                        I32Const(0),
                        I32Const(0),
                    ]);
                } else {
                    field(class, cells, 0, &mut c);
                    c.extend([cast(array), I32Const(edit as i32)]);
                    field(class, rows, 0, &mut c);
                    field(class, cols, 0, &mut c);
                }
                if edit == TableEdit::Insert {
                    if key == "addRow" {
                        field(class, rows, 0, &mut c);
                    } else {
                        c.push(LocalGet(1));
                    }
                    c.extend([
                        I32Const(0),
                        I32Const(0),
                        LocalGet(next - 1),
                        RefCastNullable(HeapType::Concrete(
                            l.classes.reference_array().context("table row array")?,
                        )),
                    ]);
                } else {
                    for arg in 1..=3 {
                        c.push(if arg < next {
                            LocalGet(arg)
                        } else {
                            I32Const(0)
                        });
                    }
                    c.push(RefNull(HeapType::Concrete(array)));
                }
                c.push(Call(l.import(Import::SwingTable)));
                locals.extend([
                    PAYLOAD,
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                ]);
                for i in (next..next + 6).rev() {
                    c.push(LocalSet(i));
                }
                c.extend([LocalGet(next + 3), I32Const(-3), I32Eq, If(EMPTY)]);
                throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
                c.push(End);
                for (index, arg) in [(cells, next), (rows, next + 1), (cols, next + 2)] {
                    c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, index)]);
                }
                if edit != TableEdit::Init {
                    c.extend([LocalGet(next + 3), I32Const(-2), I32Ne, If(EMPTY)]);
                    notify(
                        l,
                        class,
                        next,
                        [
                            LocalGet(next + 4),
                            LocalGet(next + 5),
                            I32Const(-1),
                            LocalGet(next + 3),
                        ],
                        &mut c,
                    )?;
                    c.push(End);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn notify<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    temp: u32,
    args: [Op; 4],
    c: &mut Vec<Op>,
) -> Result<()> {
    let event = l.allocate(class, TABLE_EVENT)?;
    let init = l
        .construct(class, &method(TABLE_EVENT, "<init>", INIT), event, event)?
        .context("table event")?;
    let fire = l
        .virtual_call(
            class,
            &method(TABLE_BASE, "fireTableChanged", CHANGED),
            false,
        )?
        .0;
    c.extend([l.new_object(event), LocalTee(temp), LocalGet(0)]);
    c.extend(args);
    c.extend([Call(init), LocalGet(0), LocalGet(temp), Call(fire)]);
    Ok(())
}
