//! The two protected vectors are live. Keep the application's vectors and row
//! identity, even across resizing and moves. No duplicated flattened storage.
use super::*;
const VECTOR: &str = "java/util/Vector";
const VD: &str = "Ljava/util/Vector;";
const SET_DATA: &str = "(Ljava/util/Vector;Ljava/util/Vector;)V";
const CONVERT: &str = "([Ljava/lang/Object;)Ljava/util/Vector;";
const MATRIX: &str = "([[Ljava/lang/Object;)Ljava/util/Vector;";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! vec_call {
        ($k:expr,$d:expr) => {
            call!(VECTOR, $k, $d)
        };
    }
    macro_rules! table {
        ($k:expr,$d:expr) => {
            call!(TABLE, $k, $d)
        };
    }
    macro_rules! normalise {
        () => {
            Call(
                l.special_call(class, &method(TABLE, "normalizeRows", "(II)V"), false)?
                    .0,
            )
        };
    }
    macro_rules! conversion {
        ($d:expr) => {
            Call(l.call(class, &method(TABLE, "convertToVector", $d), false)?)
        };
    }
    macro_rules! size {
        () => {
            vec_call!("size", "()I")
        };
    }
    macro_rules! at {
        () => {
            vec_call!("elementAt", "(I)Ljava/lang/Object;")
        };
    }
    macro_rules! assign {
        () => {
            vec_call!("setElementAt", "(Ljava/lang/Object;I)V")
        };
    }
    macro_rules! new_vec {
        ($i:expr) => {{
            let ty = l.allocate(class, VECTOR)?;
            let init = l
                .construct(class, &method(VECTOR, "<init>", "()V"), ty, ty)?
                .context("table vector")?;
            c.extend([l.new_object(ty), LocalTee($i), Call(init)]);
        }};
    }
    if key == "convertToVector" {
        l.classes.load("[Ljava/lang/Object;")?;
        let refs = l.classes.reference_array().context("table array")?;
        locals.extend([PAYLOAD, INT]);
        c.extend([
            LocalGet(0),
            RefIsNull,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
        ]);
        new_vec!(1);
        c.extend([
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(2),
            LocalGet(0),
            cast(refs),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(1),
            LocalGet(0),
            cast(refs),
            LocalGet(2),
            ArrayGet(refs),
        ]);
        if d == MATRIX {
            c.push(conversion!(CONVERT));
        }
        c.extend([
            vec_call!("addElement", "(Ljava/lang/Object;)V"),
            LocalGet(2),
            I32Const(1),
            I32Add,
            LocalSet(2),
            Br(0),
            End,
            End,
            LocalGet(1),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    let data = slot(l, class, m, TABLE, "dataVector", VD)?;
    let columns = slot(l, class, m, TABLE, "columnIdentifiers", VD)?;
    macro_rules! read {
        ($s:expr) => {
            field(class, $s, 0, &mut c)
        };
    }
    macro_rules! rows {
        () => {
            table!("getRowCount", "()I")
        };
    }
    macro_rules! cols {
        () => {
            table!("getColumnCount", "()I")
        };
    }
    macro_rules! structure {
        () => {
            c.extend([
                LocalGet(0),
                call!(TABLE_BASE, "fireTableStructureChanged", "()V"),
            ])
        };
    }
    macro_rules! all {
        () => {
            c.extend([LocalGet(0), I32Const(0), LocalGet(0), rows!(), normalise!()])
        };
    }
    match key {
        "<init>" => {
            let base = l.classes.load(TABLE_BASE)?;
            let init = l
                .construct(class, &method(TABLE_BASE, key, "()V"), base, class)?
                .context("table model parent")?;
            c.extend([LocalGet(0), Call(init)]);
            let i = if d == "()V" { 1 } else { 3 };
            locals.extend([PAYLOAD, PAYLOAD]);
            if d == "()V" || d == "(II)V" {
                new_vec!(i);
                new_vec!(i + 1);
                if d == "(II)V" {
                    for (j, arg) in [(i, 1), (i + 1, 2)] {
                        c.extend([LocalGet(j), LocalGet(arg), vec_call!("setSize", "(I)V")]);
                    }
                }
            } else if d.ends_with(";I)V") {
                new_vec!(i);
                c.extend([
                    LocalGet(i),
                    LocalGet(2),
                    vec_call!("setSize", "(I)V"),
                    LocalGet(1),
                ]);
                if d.starts_with("([") {
                    c.push(conversion!(CONVERT));
                }
                c.push(LocalSet(i + 1));
            } else {
                for (arg, desc) in [(1, MATRIX), (2, CONVERT)] {
                    c.push(LocalGet(arg));
                    if d.starts_with("([") {
                        c.push(conversion!(desc));
                    }
                    c.push(LocalSet(i + arg - 1));
                }
            }
            c.extend([
                LocalGet(0),
                LocalGet(i),
                LocalGet(i + 1),
                table!("setDataVector", SET_DATA),
            ]);
        }
        "setDataVector" if d == SET_DATA => {
            for (i, s) in [(1, data), (2, columns)] {
                c.extend([LocalGet(i), RefIsNull, If(EMPTY)]);
                new_vec!(i);
                c.extend([End, LocalGet(0), cast(class), LocalGet(i), store(class, s)]);
            }
            all!();
            structure!();
        }
        "setDataVector" => c.extend([
            LocalGet(0),
            LocalGet(1),
            conversion!(MATRIX),
            LocalGet(2),
            conversion!(CONVERT),
            table!(key, SET_DATA),
        ]),
        "getDataVector" => read!(data),
        "getRowCount" | "getColumnCount" => {
            read!(if key == "getRowCount" { data } else { columns });
            c.push(size!());
        }
        "getColumnName" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(1));
            read!(columns);
            c.extend([size!(), I32LtU, If(EMPTY)]);
            read!(columns);
            c.extend([
                LocalGet(1),
                at!(),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(TABLE_BASE, key, d), false)?.0),
            ]);
        }
        "normalizeRows" => {
            locals.push(PAYLOAD);
            read!(data);
            c.extend([
                LocalGet(0),
                rows!(),
                vec_call!("setSize", "(I)V"),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(1),
                LocalGet(2),
                I32GeS,
                BrIf(1),
            ]);
            read!(data);
            c.extend([LocalGet(1), at!(), LocalTee(3), RefIsNull, If(EMPTY)]);
            new_vec!(3);
            read!(data);
            c.extend([
                LocalGet(3),
                LocalGet(1),
                assign!(),
                End,
                LocalGet(3),
                LocalGet(0),
                cols!(),
                vec_call!("setSize", "(I)V"),
                LocalGet(1),
                I32Const(1),
                I32Add,
                LocalSet(1),
                Br(0),
                End,
                End,
            ]);
        }
        "newRowsAdded" | "newDataAvailable" | "rowsRemoved" => {
            if key == "newRowsAdded" {
                locals.push(INT);
                let ty = l.allocate(class, TABLE_EVENT)?;
                let init = l
                    .construct(
                        class,
                        &method(TABLE_EVENT, "<init>", "(Ljavax/swing/table/TableModel;)V"),
                        ty,
                        ty,
                    )?
                    .context("rows added event")?;
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(1),
                    LocalGet(0),
                    Call(init),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    call!(TABLE_EVENT, "getFirstRow", "()I"),
                    LocalGet(1),
                    call!(TABLE_EVENT, "getLastRow", "()I"),
                    LocalTee(2),
                    I32Const(i32::MAX),
                    I32Eq,
                    If(BlockType::Result(INT)),
                    LocalGet(0),
                    rows!(),
                    Else,
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    End,
                    normalise!(),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TABLE_BASE, "fireTableChanged", CHANGED),
            ]);
        }
        "isCellEditable" => c.push(I32Const(1)),
        "getValueAt" => {
            read!(data);
            c.extend([LocalGet(1), at!(), LocalGet(2), at!()]);
        }
        "setValueAt" => {
            read!(data);
            c.extend([
                LocalGet(2),
                at!(),
                LocalGet(1),
                LocalGet(3),
                assign!(),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(TABLE_BASE, "fireTableCellUpdated", "(II)V"),
            ]);
        }
        "setRowCount" => c.extend([LocalGet(0), LocalGet(1), table!("setNumRows", "(I)V")]),
        "setNumRows" => {
            locals.push(INT);
            c.extend([
                LocalGet(0),
                rows!(),
                LocalTee(2),
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                Return,
                End,
            ]);
            read!(data);
            c.extend([
                LocalGet(1),
                vec_call!("setSize", "(I)V"),
                LocalGet(1),
                LocalGet(2),
                I32GtS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                normalise!(),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                call!(TABLE_BASE, "fireTableRowsInserted", "(II)V"),
                Else,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                call!(TABLE_BASE, "fireTableRowsDeleted", "(II)V"),
                End,
            ]);
        }
        "setColumnCount" => {
            read!(columns);
            c.extend([LocalGet(1), vec_call!("setSize", "(I)V")]);
            all!();
            structure!();
        }
        "setColumnIdentifiers" => {
            c.push(LocalGet(0));
            read!(data);
            c.push(LocalGet(1));
            if d.contains('[') {
                c.push(conversion!(CONVERT));
            }
            c.push(table!("setDataVector", SET_DATA));
        }
        "addRow" => {
            c.extend([LocalGet(0), LocalGet(0), rows!(), LocalGet(1)]);
            if d.contains('[') {
                c.push(conversion!(CONVERT));
            }
            c.push(table!("insertRow", "(ILjava/util/Vector;)V"));
        }
        "insertRow" if d.contains('[') => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            conversion!(CONVERT),
            table!(key, "(ILjava/util/Vector;)V"),
        ]),
        "insertRow" => {
            read!(data);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                vec_call!("insertElementAt", "(Ljava/lang/Object;I)V"),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                I32Const(1),
                I32Add,
                normalise!(),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                call!(TABLE_BASE, "fireTableRowsInserted", "(II)V"),
            ]);
        }
        "removeRow" => {
            read!(data);
            c.extend([
                LocalGet(1),
                vec_call!("removeElementAt", "(I)V"),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                call!(TABLE_BASE, "fireTableRowsDeleted", "(II)V"),
            ]);
        }
        "addColumn" if !d.contains("Vector") => {
            c.extend([LocalGet(0), LocalGet(1)]);
            if d.contains('[') {
                c.extend([LocalGet(2), conversion!(CONVERT)]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.push(table!(key, "(Ljava/lang/Object;Ljava/util/Vector;)V"));
        }
        "addColumn" => {
            locals.extend([INT, INT, INT]);
            read!(columns);
            c.extend([
                LocalGet(1),
                vec_call!("addElement", "(Ljava/lang/Object;)V"),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                size!(),
                LocalTee(3),
                LocalGet(0),
                rows!(),
                I32GtS,
                If(EMPTY),
            ]);
            read!(data);
            c.extend([LocalGet(3), vec_call!("setSize", "(I)V"), End, End]);
            all!();
            c.extend([
                LocalGet(0),
                cols!(),
                I32Const(1),
                I32Sub,
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(3),
                I32GeU,
                BrIf(1),
            ]);
            read!(data);
            c.extend([
                LocalGet(5),
                at!(),
                LocalGet(2),
                LocalGet(5),
                at!(),
                LocalGet(4),
                assign!(),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
            ]);
            structure!();
        }
        "moveRow" => {
            // Rotate row references in a snapshot, then update the original Vector.
            locals.extend([PAYLOAD, INT, INT, INT]);
            let arr = l.classes.load("[Ljava/lang/Object;")?;
            read!(data);
            c.extend([
                vec_call!("toArray", "()[Ljava/lang/Object;"),
                cast(arr),
                I32Const(TableEdit::Move as i32),
                LocalGet(0),
                rows!(),
                I32Const(1),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                RefNull(HeapType::Concrete(arr)),
                Call(l.import(Import::SwingTable)),
                LocalSet(6),
                LocalSet(5),
                I32Const(-3),
                I32Eq,
                If(EMPTY),
            ]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.extend([
                End,
                Drop,
                Drop,
                LocalSet(4),
                LocalGet(5),
                LocalSet(7),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(6),
                I32GtS,
                BrIf(1),
            ]);
            read!(data);
            c.extend([
                LocalGet(4),
                cast(arr),
                LocalGet(7),
                ArrayGet(arr),
                LocalGet(7),
                assign!(),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(5),
                LocalGet(6),
                call!(TABLE_BASE, "fireTableRowsUpdated", "(II)V"),
            ]);
        }
        _ => bail!("unknown table operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
