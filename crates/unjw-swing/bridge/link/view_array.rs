//! Keep the application arrays in the guest heap so aliases and Java
//! runtime array-store checks survive writes through the table.
use super::*;
use unjw_swing::api::{table::TABLE_BASE, views::*};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let key = m.name.as_str();
    let count = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let data = "[[Ljava/lang/Object;";
    let names = "[Ljava/lang/Object;";
    l.classes.load(names)?;
    let refs = l.classes.reference_array().context("table references")?;
    macro_rules! read {
        ($name:expr,$desc:expr) => {
            field(
                class,
                read_slot(l, class, m, ARRAY_MODEL, $name, $desc)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! index {
        ($i:expr) => {{
            c.push(LocalSet(count));
            nonnull(count, l, &mut c);
            c.extend([
                LocalGet($i),
                LocalGet(count),
                cast(refs),
                ArrayLen,
                I32GeU,
                If(EMPTY),
            ]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::ArrayIndexOutOfBoundsException),
            ));
            c.push(End);
        }};
    }
    macro_rules! element {
        ($i:expr) => {
            c.extend([LocalGet(count), cast(refs), LocalGet($i), ArrayGet(refs)])
        };
    }
    match key {
        "<init>" => {
            let parent = l.classes.load(TABLE_BASE)?;
            let ctor = l
                .construct(class, &method(TABLE_BASE, "<init>", "()V"), parent, class)?
                .context("array table parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
            for (i, k, d) in [(1, "rows", data), (2, "names", names)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, ARRAY_MODEL, k, d)?),
                ]);
            }
        }
        "getRowCount" | "getColumnCount" => {
            locals.push(PAYLOAD);
            if key == "getRowCount" {
                read!("rows", data);
            } else {
                read!("names", names);
            }
            c.push(LocalSet(count));
            nonnull(count, l, &mut c);
            c.extend([LocalGet(count), cast(refs), ArrayLen]);
        }
        "getColumnName" => {
            locals.push(PAYLOAD);
            read!("names", names);
            index!(1);
            element!(1);
            c.push(Call(
                l.virtual_call(
                    class,
                    &method("java/lang/Object", "toString", "()Ljava/lang/String;"),
                    false,
                )?
                .0,
            ));
        }
        "getValueAt" | "setValueAt" => {
            locals.push(PAYLOAD);
            let row = if key == "getValueAt" { 1 } else { 2 };
            read!("rows", data);
            index!(row);
            element!(row);
            index!(row + 1);
            if row == 1 {
                element!(2);
            } else {
                c.extend([
                    LocalGet(count),
                    cast(refs),
                    LocalGet(1),
                    Call(l.array_helper(ArrayHelper::Store)),
                    LocalGet(count),
                    cast(refs),
                    LocalGet(3),
                    LocalGet(1),
                    ArraySet(refs),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(3),
                    Call(
                        l.virtual_call(
                            class,
                            &method(TABLE_BASE, "fireTableCellUpdated", "(II)V"),
                            false,
                        )?
                        .0,
                    ),
                ]);
            }
        }
        "isCellEditable" => c.push(I32Const(1)),
        _ => bail!("unknown array table method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
