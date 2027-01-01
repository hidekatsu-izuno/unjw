//! TableModel bindings. Rust owns dimension validation, cell remapping and
//! event bounds. Keep Java callbacks virtual so listeners see the new state.
mod data;
use super::*;
use unjw_swing::TableEdit;
use unjw_swing::api::{
    component_events::{LISTENER_TYPE, LISTENERS},
    events::REGISTRY,
};
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    if m.class == TABLE {
        return data::bind(l, class, m);
    }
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
    } else {
        match key {
            "<init>" => {
                let registry = l.allocate(class, REGISTRY)?;
                let init = l
                    .construct(
                        class,
                        &method(REGISTRY, "<init>", "()V"),
                        registry,
                        registry,
                    )?
                    .context("table model listeners")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(registry),
                    LocalTee(next),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(next),
                    store(
                        class,
                        slot(l, class, m, TABLE_BASE, "listenerList", LISTENER_TYPE)?,
                    ),
                ]);
            }
            "getListeners" => {
                field(
                    class,
                    read_slot(l, class, m, TABLE_BASE, "listenerList", LISTENER_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalGet(1),
                    Call(
                        l.virtual_call(class, &method(REGISTRY, key, LISTENERS), false)?
                            .0,
                    ),
                ]);
            }
            "getTableModelListeners" | "addTableModelListener" | "removeTableModelListener" => {
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    TABLE_BASE,
                    TABLE_LISTENER,
                    TABLE_EVENT,
                    false,
                    None,
                );
            }
            "setValueAt" => {}
            "getColumnName" => {
                let chars = l.classes.load("[C")?;
                c.extend([
                    I32Const(0),
                    l.new_array(chars),
                    LocalGet(1),
                    Call(l.import(Import::SwingColumnName)),
                    cast(chars),
                    Call(l.call(
                        class,
                        &method("java/lang/String", "valueOf", "([C)Ljava/lang/String;"),
                        false,
                    )?),
                ]);
            }
            "findColumn" => {
                locals.push(ValType::I32);
                let count = l
                    .virtual_call(
                        class,
                        &method("javax/swing/table/TableModel", "getColumnCount", "()I"),
                        true,
                    )?
                    .0;
                let name = l
                    .virtual_call(
                        class,
                        &method(TABLE_BASE, "getColumnName", "(I)Ljava/lang/String;"),
                        false,
                    )?
                    .0;
                let equals = l
                    .virtual_call(
                        class,
                        &method("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        false,
                    )?
                    .0;
                c.extend([
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    Call(count),
                    I32GeS,
                    BrIf(1),
                ]);
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    LocalGet(2),
                    Call(name),
                    Call(equals),
                    If(EMPTY),
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    I32Const(-1),
                ]);
            }
            "getColumnClass" => c.push(Call(l.class_mirror(OBJECT).1)),
            "isCellEditable" => c.push(I32Const(0)),
            "fireTableChanged" => {
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    TABLE_BASE,
                    TABLE_LISTENER,
                    TABLE_EVENT,
                    false,
                    None,
                );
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
