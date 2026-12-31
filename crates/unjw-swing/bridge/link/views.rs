//! Resolve guest model calls and preserve guest component identity.
use super::*;
use unjw_swing::api::{
    column::{COL_ARG, COL_GET, COLUMN, COLUMN_MODEL, COLUMNS},
    component::{COMPONENT, LABEL},
    table, tree,
    views::{TABLE, *},
};
const EMPTY: BlockType = BlockType::Empty;
const MAP: &str = "java/util/Hashtable";
const MAP_TYPE: &str = "Ljava/util/Hashtable;";
const REGISTRY: &str = "defaultRenderersByColumnClass";
const TEXT: &str = "()Ljava/lang/String;";
const GET_COLUMNS: &str = "()Ljavax/swing/table/TableColumnModel;";
const GET_MODEL: &str = "()Ljavax/swing/table/TableModel;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let static_method = matches!(key, "newNode" | "getDefaultTreeModel" | "newColumn");
    if !static_method {
        nonnull(0, l, &mut c);
    }
    let n = l.signature(d)?.params.len() as u32 + u32::from(!static_method);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, TABLE_MODEL | COLUMN_MODEL),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
    let ty=l.allocate(class,$t)?;
    let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("view dependency")?;
    c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(init)]);
}}}
    macro_rules! column {
        ($i:expr) => {
            c.extend([
                LocalGet(0),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                LocalGet($i),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
            ])
        };
    }
    macro_rules! text {
        ($i:expr) => {{
            locals.push(PAYLOAD);
            c.extend([
                LocalGet($i),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(""),
                Else,
                LocalGet($i),
                call!("java/lang/Object", "toString", TEXT),
                LocalTee(n),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(""),
                Else,
                LocalGet(n),
                End,
                End,
            ]);
        }};
    }
    match key {
        "newNode" | "newColumn" => {
            locals.push(PAYLOAD);
            if owner == TREE {
                init!(tree::MUTABLE_NODE, "(Ljava/lang/Object;)V", n, LocalGet(0));
            } else {
                init!(COLUMN, "(I)V", n, LocalGet(0));
            }
            c.push(LocalGet(n));
        }
        "getDefaultTreeModel" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let chars = l.classes.load("[C")?;
            c.extend([
                I32Const(0),
                l.new_array(chars),
                RefFunc(l.call(
                    class,
                    &method("java/lang/String", "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(l.call(class, &method(TREE, "newNode", NEW_NODE), false)?),
                RefFunc(vf!(tree::MUTABLE_NODE, "add", tree::NODE_ARG)),
                Call(l.import(Import::SwingExampleTree)),
                LocalSet(0),
            ]);
            init!(tree::TREE, "(Ljavax/swing/tree/TreeNode;)V", 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "<init>" => {
            let parent = match owner {
                DEFAULT_RENDERER => LABEL,
                RESOURCE => DEFAULT_RENDERER,
                _ => COMPONENT,
            };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("view parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
            match owner {
                TREE => {
                    put!("rootVisible", "Z", I32Const(1));
                    locals.push(PAYLOAD);
                    match d {
                        "()V" => c.extend([
                            Call(l.call(
                                class,
                                &method(TREE, "getDefaultTreeModel", GET_TREE),
                                false,
                            )?),
                            LocalSet(n),
                        ]),
                        SET_TREE => c.extend([LocalGet(1), LocalSet(n)]),
                        _ if n == 2 => init!(tree::TREE, d, n, LocalGet(1)),
                        _ => init!(tree::TREE, d, n, LocalGet(1), LocalGet(2)),
                    }
                    c.extend([LocalGet(0), LocalGet(n), call!(TREE, "setModel", SET_TREE)]);
                }
                TABLE => {
                    locals.push(PAYLOAD);
                    init!(COLUMNS, "()V", n);
                    put!("columnModel", COLUMNS_TYPE, LocalGet(n));
                    init!(MAP, "()V", n);
                    put!(REGISTRY, MAP_TYPE, LocalGet(n));
                    init!(RESOURCE, "()V", n);
                    c.extend([
                        LocalGet(0),
                        Call(l.class_mirror(OBJECT).1),
                        LocalGet(n),
                        call!(TABLE, "setDefaultRenderer", SET_RENDERER),
                    ]);
                    match d {
                        SET_MODEL => {
                            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                            init!(table::TABLE, "()V", n);
                            c.extend([Else, LocalGet(1), LocalSet(n), End]);
                        }
                        "()V" => init!(table::TABLE, d, n),
                        _ => init!(table::TABLE, d, n, LocalGet(1), LocalGet(2)),
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(n),
                        call!(TABLE, "setModel", SET_MODEL),
                    ]);
                }
                DEFAULT_RENDERER => c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                ]),
                _ => {}
            }
        }
        "getUIClassID" => c.push(lit!((if owner == TREE { "TreeUI" } else { "TableUI" }))),
        "convertValueToText" => text!(1),
        "setValue" => {
            c.push(LocalGet(0));
            text!(1);
            c.push(call!(LABEL, "setText", "(Ljava/lang/String;)V"));
        }
        "getTableCellRendererComponent" => c.extend([
            LocalGet(0),
            LocalGet(2),
            call!(DEFAULT_RENDERER, "setValue", "(Ljava/lang/Object;)V"),
            LocalGet(0),
        ]),
        "isEditable" => get!("editable", "Z"),
        "setEditable" => put!("editable", "Z", LocalGet(1)),
        "isRootVisible" => get!("rootVisible", "Z"),
        "setRootVisible" => put!("rootVisible", "Z", LocalGet(1)),
        "getModel" if owner == TREE => get!("treeModel", TREE_MODEL),
        "setModel" if owner == TREE => put!("treeModel", TREE_MODEL, LocalGet(1)),
        "getModel" => get!("dataModel", MODEL),
        "getColumnModel" => get!("columnModel", COLUMNS_TYPE),
        "setModel" => {
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::IllegalArgumentException),
            ));
            c.push(End);
            put!("dataModel", MODEL, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(TABLE, "createDefaultColumnsFromModel", "()V"),
            ]);
        }
        "createDefaultColumnsFromModel" => c.extend([
            LocalGet(0),
            call!(TABLE, "getModel", GET_MODEL),
            LocalGet(0),
            call!(TABLE, "getColumnModel", GET_COLUMNS),
            RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
            RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
            RefFunc(vf!(COLUMN_MODEL, "removeColumn", COL_ARG)),
            RefFunc(vf!(TABLE_MODEL, "getColumnCount", "()I")),
            RefFunc(vf!(TABLE_MODEL, "getColumnName", "(I)Ljava/lang/String;")),
            RefFunc(l.call(class, &method(TABLE, "newColumn", NEW_COLUMN), false)?),
            RefFunc(vf!(COLUMN, "setHeaderValue", "(Ljava/lang/Object;)V")),
            RefFunc(vf!(COLUMN_MODEL, "addColumn", COL_ARG)),
            Call(l.import(Import::SwingBuildColumns)),
        ]),
        "getColumnCount" => c.extend([
            LocalGet(0),
            call!(TABLE, "getColumnModel", GET_COLUMNS),
            call!(COLUMN_MODEL, key, d),
        ]),
        "convertColumnIndexToModel" => {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
            column!(1);
            c.push(call!(COLUMN, "getModelIndex", "()I"));
        }
        "getRowCount" | "getColumnName" | "getColumnClass" | "getValueAt" | "setValueAt"
        | "isCellEditable" => {
            c.extend([LocalGet(0), call!(TABLE, "getModel", GET_MODEL)]);
            for i in 1..n {
                if i + 1 == n {
                    c.extend([
                        LocalGet(0),
                        LocalGet(i),
                        call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                    ]);
                } else {
                    c.push(LocalGet(i));
                }
            }
            c.push(call!(TABLE_MODEL, key, d));
        }
        "getCellRenderer" => {
            locals.push(PAYLOAD);
            column!(2);
            c.extend([
                call!(
                    COLUMN,
                    "getCellRenderer",
                    "()Ljavax/swing/table/TableCellRenderer;"
                ),
                LocalTee(n),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                LocalGet(0),
                LocalGet(2),
                call!(TABLE, "getColumnClass", "(I)Ljava/lang/Class;"),
                call!(TABLE, "getDefaultRenderer", GET_RENDERER),
                Else,
                LocalGet(n),
                End,
            ]);
        }
        "setDefaultRenderer" => {
            c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                call!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                Drop,
                Else,
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                End,
            ]);
        }
        "getDefaultRenderer" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                call!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(n),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                Call(l.class_mirror(OBJECT).1),
                RefEq,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!("java/lang/Class", "getSuperclass", "()Ljava/lang/Class;"),
                LocalTee(n),
                RefIsNull,
                If(EMPTY),
                Call(l.class_mirror(OBJECT).1),
                LocalSet(n),
                End,
                LocalGet(0),
                LocalGet(n),
                call!(TABLE, key, d),
                Return,
                End,
                LocalGet(n),
            ]);
        }
        _ => bail!("unknown Swing view method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
