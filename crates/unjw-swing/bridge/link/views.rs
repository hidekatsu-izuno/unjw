//! Resolve guest model calls and preserve guest component identity.
use super::*;
use unjw_swing::api::{
    column::{COL_ARG, COL_GET, COLUMN, COLUMN_MODEL, COLUMNS},
    column::{RENDERER, SELECT_TY},
    component::{COMPONENT, LABEL},
    jlist::SEL,
    selection::SELECTION,
    table, tree,
    views::{TABLE, *},
};
const AWT: &str = "java/awt/Component";
const COLOR: &str = "Ljava/awt/Color;";
const EMPTY: BlockType = BlockType::Empty;
const MAP: &str = "java/util/Hashtable";
const MAP_TYPE: &str = "Ljava/util/Hashtable;";
const REGISTRY: &str = "defaultRenderersByColumnClass";
const TEXT: &str = "()Ljava/lang/String;";

const GET_MODEL: &str = "()Ljavax/swing/table/TableModel;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    if owner == TREE && key == "<init>" && unjw_swing::api::tree_widget::dynamic::constructor(d) {
        return super::tree_widget::dynamic::bind(l, class, m);
    }
    if owner == TREE
        && !matches!(
            key,
            "newNode"
                | "getDefaultTreeModel"
                | "<init>"
                | "getUIClassID"
                | "convertValueToText"
                | "isEditable"
                | "getModel"
                | "isRootVisible"
        )
    {
        return super::tree_widget::bind(l, class, m);
    }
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
                matches!($t, TABLE_MODEL | COLUMN_MODEL | SEL | RENDERER),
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
    macro_rules! cols {
        () => {
            c.extend([LocalGet(0), call!(TABLE, "getColumnModel", GET_COLUMNS)])
        };
    }
    macro_rules! sel {
        ($column:expr) => {{
            if $column {
                cols!();
                c.push(call!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION));
            } else {
                c.extend([
                    LocalGet(0),
                    call!(TABLE, "getSelectionModel", GET_SELECTION),
                ]);
            }
        }};
    }
    macro_rules! private {
        ($k:expr,$d:expr) => {
            l.special_call(class, &method(TABLE, $k, $d), false)?.0
        };
    }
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
                    use unjw_swing::api::table_component::{DROP_MODE, DROP_TYPE};
                    let drop = l.classes.load(DROP_MODE)?;
                    c.push(Call(l.initialize(drop)));
                    put!(
                        "dropMode",
                        DROP_TYPE,
                        GlobalGet(super::sorter::enum_field(
                            l,
                            class,
                            m,
                            DROP_MODE,
                            "USE_SELECTION"
                        )?)
                    );
                    put!("rootVisible", "Z", I32Const(1));
                    c.extend([
                        LocalGet(0),
                        Call(
                            l.special_call(class, &method(TREE, "initPaths", "()V"), false)?
                                .0,
                        ),
                    ]);
                    c.extend([LocalGet(0), call!(TREE, "updateUI", "()V")]);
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
                    for name in ["selectionForeground", "selectionBackground"] {
                        c.extend([
                            lit!((format!("Table.{name}"))),
                            Call(l.call(
                                class,
                                &method(
                                    unjw_swing::api::laf::MANAGER,
                                    "getColor",
                                    "(Ljava/lang/Object;)Ljava/awt/Color;",
                                ),
                                false,
                            )?),
                            LocalSet(n),
                        ]);
                        put!(name, COLOR, LocalGet(n));
                    }
                    use unjw_swing::api::table_component::{DROP_MODE, DROP_TYPE};
                    let drop = l.classes.load(DROP_MODE)?;
                    c.push(Call(l.initialize(drop)));
                    put!(
                        "dropMode",
                        DROP_TYPE,
                        GlobalGet(super::sorter::enum_field(
                            l,
                            class,
                            m,
                            DROP_MODE,
                            "USE_SELECTION"
                        )?)
                    );
                    for (arg, provided, create, get, write, set) in [
                        (
                            2,
                            matches!(d, MODEL_COLUMNS | MODEL_COLUMNS_SELECTION),
                            "createDefaultColumnModel",
                            GET_COLUMNS,
                            "setColumnModel",
                            SET_COLUMNS,
                        ),
                        (
                            3,
                            d == MODEL_COLUMNS_SELECTION,
                            "createDefaultSelectionModel",
                            GET_SELECTION,
                            "setSelectionModel",
                            SET_SELECTION,
                        ),
                    ] {
                        if provided {
                            c.extend([LocalGet(arg), RefIsNull, If(EMPTY)]);
                        }
                        c.extend([LocalGet(0), call!(TABLE, create, get), LocalSet(n)]);
                        if arg == 2 {
                            put!("autoCreateColumnsFromModel", "Z", I32Const(1));
                        }
                        if provided {
                            c.extend([Else, LocalGet(arg), LocalSet(n), End]);
                        }
                        c.extend([LocalGet(0), LocalGet(n), call!(TABLE, write, set)]);
                    }
                    match d {
                        SET_MODEL | MODEL_COLUMNS | MODEL_COLUMNS_SELECTION => {
                            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                            c.extend([
                                LocalGet(0),
                                call!(TABLE, "createDefaultDataModel", GET_MODEL),
                                LocalSet(n),
                            ]);
                            c.extend([Else, LocalGet(1), LocalSet(n), End]);
                        }
                        "()V" => c.extend([
                            LocalGet(0),
                            call!(TABLE, "createDefaultDataModel", GET_MODEL),
                            LocalSet(n),
                        ]),
                        ARRAY_CTOR => init!(ARRAY_MODEL, d, n, LocalGet(1), LocalGet(2)),
                        _ => init!(table::TABLE, d, n, LocalGet(1), LocalGet(2)),
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(n),
                        call!(TABLE, "setModel", SET_MODEL),
                        LocalGet(0),
                        call!(TABLE, "initializeLocalVars", "()V"),
                        LocalGet(0),
                        call!(TABLE, "updateUI", "()V"),
                    ]);
                }
                DEFAULT_RENDERER => {
                    locals.push(PAYLOAD);
                    init!(
                        unjw_swing::api::resources::EMPTY_BORDER,
                        "(IIII)V",
                        1,
                        I32Const(1),
                        I32Const(1),
                        I32Const(1),
                        I32Const(1)
                    );
                    c.extend([
                        LocalGet(0),
                        I32Const(1),
                        call!(COMPONENT, "setOpaque", "(Z)V"),
                        LocalGet(0),
                        LocalGet(1),
                        call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                        LocalGet(0),
                        lit!("Table.cellRenderer"),
                        call!(AWT, "setName", "(Ljava/lang/String;)V"),
                    ]);
                }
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
        "prepareRenderer" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            RefFunc(vf!(TABLE, "getValueAt", "(II)Ljava/lang/Object;")),
            RefFunc(vf!(COMPONENT, "isPaintingForPrint", "()Z")),
            RefFunc(vf!(TABLE, "isCellSelected", "(II)Z")),
            RefFunc(vf!(TABLE, "getSelectionModel", GET_SELECTION)),
            RefFunc(vf!(TABLE, "getColumnModel", GET_COLUMNS)),
            RefFunc(vf!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION)),
            RefFunc(vf!(SEL, "getLeadSelectionIndex", "()I")),
            RefFunc(vf!(AWT, "isFocusOwner", "()Z")),
            RefFunc(vf!(RENDERER, "getTableCellRendererComponent", RENDER)),
            Call(l.import(Import::SwingTablePrepare)),
        ]),
        "getSelectionForeground" | "getSelectionBackground" => get!(
            if key.ends_with("Background") {
                "selectionBackground"
            } else {
                "selectionForeground"
            },
            COLOR
        ),
        "setSelectionForeground" | "setSelectionBackground" => {
            locals.push(PAYLOAD);
            let name = if key.ends_with("Background") {
                "selectionBackground"
            } else {
                "selectionForeground"
            };
            get!(name, COLOR);
            c.push(LocalSet(n));
            put!(name, COLOR, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(name),
                LocalGet(n),
                LocalGet(1),
                call!(
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "setForeground" | "setBackground" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(LABEL, key, d), false)?.0),
            ]);
            put!(
                if key == "setBackground" {
                    "unselectedBackground"
                } else {
                    "unselectedForeground"
                },
                COLOR,
                LocalGet(1)
            );
        }
        "getTableCellRendererComponent" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
            ]);
            for k in ["Foreground", "Background"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    call!(TABLE, &format!("getSelection{k}"), "()Ljava/awt/Color;"),
                    Else,
                ]);
                get!(&format!("unselected{k}"), COLOR);
                c.extend([
                    LocalTee(n),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    call!(AWT, &format!("get{k}"), "()Ljava/awt/Color;"),
                    Else,
                    LocalGet(n),
                    End,
                    End,
                    Call(
                        l.special_call(
                            class,
                            &method(LABEL, &format!("set{k}"), "(Ljava/awt/Color;)V"),
                            false,
                        )?
                        .0,
                    ),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(0),
                LocalGet(2),
                call!(DEFAULT_RENDERER, "setValue", "(Ljava/lang/Object;)V"),
                LocalGet(0),
            ]);
        }
        "isEditable" => get!("editable", "Z"),
        "isRootVisible" => get!("rootVisible", "Z"),
        "getModel" if owner == TREE => get!("treeModel", TREE_MODEL),
        "getModel" => get!("dataModel", MODEL),
        "getColumnModel" => get!("columnModel", COLUMNS_TYPE),
        "createDefaultColumnModel" | "createDefaultDataModel" | "createDefaultSelectionModel" => {
            locals.push(PAYLOAD);
            let ty = match key {
                "createDefaultColumnModel" => COLUMNS,
                "createDefaultDataModel" => table::TABLE,
                _ => SELECTION,
            };
            init!(ty, "()V", n);
            c.push(LocalGet(n));
        }
        "getSelectionModel" => get!("selectionModel", SELECT_TY),
        "setModel" | "setColumnModel" | "setSelectionModel" => {
            let (name, prop, ty, api, listen, signature) = match key {
                "setModel" => (
                    "dataModel",
                    "model",
                    MODEL,
                    TABLE_MODEL,
                    "TableModelListener",
                    "(Ljavax/swing/event/TableModelListener;)V",
                ),
                "setColumnModel" => (
                    "columnModel",
                    "columnModel",
                    COLUMNS_TYPE,
                    COLUMN_MODEL,
                    "ColumnModelListener",
                    "(Ljavax/swing/event/TableColumnModelListener;)V",
                ),
                _ => (
                    "selectionModel",
                    "selectionModel",
                    SELECT_TY,
                    SEL,
                    "ListSelectionListener",
                    "(Ljavax/swing/event/ListSelectionListener;)V",
                ),
            };
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::IllegalArgumentException),
            ));
            c.push(End);
            get!(name, ty);
            c.extend([
                LocalTee(n),
                LocalGet(1),
                RefEq,
                If(EMPTY),
                Return,
                End,
                LocalGet(n),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(n),
                LocalGet(0),
                call!(api, &format!("remove{listen}"), signature),
                End,
            ]);
            put!(name, ty, LocalGet(1));
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(api, &format!("add{listen}"), signature),
            ]);
            if api == COLUMN_MODEL {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(private!("syncTableHeader", SET_COLUMNS)),
                ]);
            }
            if api == TABLE_MODEL {
                locals.push(PAYLOAD);
                init!(
                    table::TABLE_EVENT,
                    "(Ljavax/swing/table/TableModel;I)V",
                    n + 1,
                    LocalGet(1),
                    I32Const(-1)
                );
                c.extend([
                    LocalGet(0),
                    LocalGet(n + 1),
                    call!(TABLE, "tableChanged", table::CHANGED),
                ]);
            }
            c.extend([
                LocalGet(0),
                lit!(prop),
                LocalGet(n),
                LocalGet(1),
                call!(
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
            if api == TABLE_MODEL {
                c.extend([
                    LocalGet(0),
                    call!(TABLE, "getAutoCreateRowSorter", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    Call(private!("installRowSorter", "()V")),
                    End,
                ]);
            }
            if api == COLUMN_MODEL {
                c.extend([LocalGet(0), call!(TABLE, "resizeAndRepaint", "()V")]);
            }
            if api == SEL {
                put!("savedModelRows", "[I", RefNull(NULL_REF));
                c.extend([LocalGet(0), call!(COMPONENT, "repaint", "()V")]);
            }
        }
        "resizeAndRepaint" => c.extend([
            LocalGet(0),
            call!(COMPONENT, "revalidate", "()V"),
            LocalGet(0),
            call!(COMPONENT, "repaint", "()V"),
        ]),
        "columnAdded" | "columnRemoved" | "columnMarginChanged" => {
            if key == "columnMarginChanged" {
                get!("layingOutColumns", "Z");
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    Call(private!("finishActiveEditor", "()V")),
                    End,
                ]);
            } else {
                c.extend([LocalGet(0), call!(TABLE, "removeEditor", "()V")]);
            }
            c.extend([LocalGet(0), call!(TABLE, "resizeAndRepaint", "()V")])
        }
        "columnMoved" | "columnSelectionChanged" | "valueChanged" => {
            if key == "valueChanged" {
                get!("syncingSorter", "Z");
                c.extend([I32Eqz, If(EMPTY)]);
                put!("savedModelRows", "[I", RefNull(NULL_REF));
                c.push(End);
            }
            if key == "columnMoved" {
                c.extend([LocalGet(0), Call(private!("finishActiveEditor", "()V"))]);
            }
            c.extend([LocalGet(0), call!(COMPONENT, "repaint", "()V")])
        }
        "sharesSelection" => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(class)),
                If(BlockType::Result(ValType::I32)),
            ]);
            for (field_name, ty) in [("dataModel", MODEL), ("selectionModel", SELECT_TY)] {
                get!(field_name, ty);
                field(
                    class,
                    read_slot(l, class, m, owner, field_name, ty)?,
                    1,
                    &mut c,
                );
                c.push(RefEq);
            }
            c.extend([I32And, Else, I32Const(0), End]);
        }
        "adjustsRowSelection" => {
            locals.push(PAYLOAD);
            get!("dataModel", MODEL);
            c.extend([
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(table::TABLE_BASE)?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                LocalGet(1),
                call!(
                    table::TABLE_BASE,
                    "getTableModelListeners",
                    "()[Ljavax/swing/event/TableModelListener;"
                ),
                RefFunc(private!("sharesSelection", SHARED)),
                Call(l.import(Import::SwingTableOwner)),
                Else,
                I32Const(1),
                End,
            ]);
        }
        "tableChanged" => {
            get!("rowSorter", unjw_swing::api::table_sort::SORT_TYPE);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(table::TABLE_EVENT, "getFirstRow", "()I"),
                I32Const(-1),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                RefNull(NULL_REF),
                LocalGet(1),
                Call(private!(
                    "processSortChange",
                    unjw_swing::api::table_sort::CHANGE
                )),
                Return,
                End,
                End,
            ]);
            put!("savedModelRows", "[I", RefNull(NULL_REF));
            put!("syncingSorter", "Z", I32Const(1));
            get!("rowSorter", unjw_swing::api::table_sort::SORT_TYPE);
            c.push(call!(
                unjw_swing::api::sorter::SORTER,
                "modelStructureChanged",
                "()V"
            ));
            put!("syncingSorter", "Z", I32Const(0));
            c.push(End);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(private!("updateEditingRows", table::CHANGED)),
            ]);
            c.push(LocalGet(0));
            sel!(false);
            c.extend([
                LocalGet(1),
                RefFunc(vf!(table::TABLE_EVENT, "getFirstRow", "()I")),
                RefFunc(vf!(table::TABLE_EVENT, "getLastRow", "()I")),
                RefFunc(vf!(table::TABLE_EVENT, "getType", "()I")),
                RefFunc(vf!(TABLE, "getRowCount", "()I")),
                RefFunc(private!("clearSelectionAndLeadAnchor", "()V")),
                RefFunc(private!("adjustsRowSelection", "()Z")),
                RefFunc(vf!(SEL, "insertIndexInterval", "(IIZ)V")),
                RefFunc(vf!(SEL, "removeIndexInterval", "(II)V")),
                RefFunc(vf!(TABLE, "getAutoCreateColumnsFromModel", "()Z")),
                RefFunc(vf!(TABLE, "createDefaultColumnsFromModel", "()V")),
                RefFunc(vf!(COMPONENT, "repaint", "()V")),
                RefFunc(vf!(TABLE, "resizeAndRepaint", "()V")),
                Call(l.import(Import::SwingTableUpdate)),
            ]);
        }
        "clearSelectionAndLeadAnchor" => {
            for col in [false, true] {
                sel!(col);
                c.extend([I32Const(1), call!(SEL, "setValueIsAdjusting", "(Z)V")]);
            }
            c.extend([LocalGet(0), call!(TABLE, "clearSelection", "()V")]);
            for col in [false, true] {
                for k in ["setAnchorSelectionIndex", "setLeadSelectionIndex"] {
                    sel!(col);
                    c.extend([I32Const(-1), call!(SEL, k, "(I)V")]);
                }
            }
            for col in [false, true] {
                sel!(col);
                c.extend([I32Const(0), call!(SEL, "setValueIsAdjusting", "(Z)V")]);
            }
        }
        "getRowSelectionAllowed" => get!("rowSelectionAllowed", "Z"),
        "getColumnSelectionAllowed" => {
            cols!();
            c.push(call!(COLUMN_MODEL, key, d));
        }
        "getCellSelectionEnabled" => c.extend([
            LocalGet(0),
            call!(TABLE, "getRowSelectionAllowed", "()Z"),
            LocalGet(0),
            call!(TABLE, "getColumnSelectionAllowed", "()Z"),
            I32And,
        ]),
        "getAutoCreateColumnsFromModel" => get!("autoCreateColumnsFromModel", "Z"),
        "setRowSelectionAllowed"
        | "setColumnSelectionAllowed"
        | "setCellSelectionEnabled"
        | "setAutoCreateColumnsFromModel" => {
            locals.push(ValType::I32);
            let name = match key {
                "setRowSelectionAllowed" => "rowSelectionAllowed",
                "setColumnSelectionAllowed" => "columnSelectionAllowed",
                "setCellSelectionEnabled" => "cellSelectionEnabled",
                _ => "autoCreateColumnsFromModel",
            };
            if key == "setCellSelectionEnabled" {
                for setter in ["setRowSelectionAllowed", "setColumnSelectionAllowed"] {
                    c.extend([LocalGet(0), LocalGet(1), call!(TABLE, setter, d)]);
                }
            }
            if key == "setColumnSelectionAllowed" {
                cols!();
                c.extend([
                    call!(COLUMN_MODEL, "getColumnSelectionAllowed", "()Z"),
                    LocalSet(n),
                ]);
                cols!();
                c.extend([LocalGet(1), call!(COLUMN_MODEL, key, d)]);
            } else {
                get!(name, "Z");
                c.push(LocalSet(n));
                put!(name, "Z", LocalGet(1));
            }
            c.extend([LocalGet(1), LocalGet(n), I32Ne, If(EMPTY)]);
            if key == "setAutoCreateColumnsFromModel" {
                c.extend([
                    LocalGet(1),
                    If(EMPTY),
                    LocalGet(0),
                    call!(TABLE, "createDefaultColumnsFromModel", "()V"),
                    End,
                ]);
            } else if key != "setCellSelectionEnabled" {
                c.extend([LocalGet(0), call!(COMPONENT, "repaint", "()V")]);
            }
            c.extend([
                LocalGet(0),
                lit!(name),
                LocalGet(n),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                End,
            ]);
        }
        "clearSelection" | "setSelectionMode" => {
            if key == "setSelectionMode" {
                c.extend([LocalGet(0), call!(TABLE, "clearSelection", "()V")]);
            }
            for col in [false, true] {
                sel!(col);
                if key == "setSelectionMode" {
                    c.push(LocalGet(1));
                }
                c.push(call!(SEL, key, d));
            }
        }
        "getSelectedColumns" | "getSelectedColumnCount" => {
            cols!();
            c.push(call!(COLUMN_MODEL, key, d));
        }
        "getSelectedRow"
        | "getSelectedColumn"
        | "isRowSelected"
        | "isColumnSelected"
        | "getSelectedRows"
        | "getSelectedRowCount" => {
            sel!(key.contains("Column"));
            let method_name = match key {
                "getSelectedRows" => "getSelectedIndices",
                "getSelectedRowCount" => "getSelectedItemsCount",
                "isRowSelected" | "isColumnSelected" => {
                    c.push(LocalGet(1));
                    "isSelectedIndex"
                }
                _ => "getMinSelectionIndex",
            };
            c.push(call!(SEL, method_name, d));
        }
        k if k.ends_with("SelectionInterval") => {
            let col = key.contains("Column");
            for i in [1, 2] {
                c.extend([
                    LocalGet(i),
                    I32Const(0),
                    I32LtS,
                    LocalGet(i),
                    LocalGet(0),
                    call!(
                        TABLE,
                        if col { "getColumnCount" } else { "getRowCount" },
                        "()I"
                    ),
                    I32GeS,
                    I32Or,
                    If(EMPTY),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.push(End);
            }
            sel!(col);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(SEL, &key.replace(if col { "Column" } else { "Row" }, ""), d),
            ]);
        }
        "isCellSelected" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(0),
            call!(TABLE, "getRowSelectionAllowed", "()Z"),
            LocalGet(0),
            call!(TABLE, "getColumnSelectionAllowed", "()Z"),
            RefFunc(vf!(TABLE, "isRowSelected", "(I)Z")),
            RefFunc(vf!(TABLE, "isColumnSelected", "(I)Z")),
            Call(l.import(Import::SwingTableSelected)),
        ]),
        "changeSelection" => {
            c.push(LocalGet(0));
            sel!(false);
            sel!(true);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                lit!("Table.isFileList"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                RefEq,
                RefFunc(vf!(TABLE, "getRowCount", "()I")),
                RefFunc(vf!(TABLE, "getColumnCount", "()I")),
                RefFunc(vf!(SEL, "getAnchorSelectionIndex", "()I")),
                RefFunc(vf!(TABLE, "isCellSelected", "(II)Z")),
                RefFunc(vf!(SEL, "setSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "addSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "removeSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "setAnchorSelectionIndex", "(I)V")),
                Call(l.import(Import::SwingTableChange)),
            ]);
        }
        "selectAll" => {
            c.extend([LocalGet(0), call!(TABLE, "removeEditor", "()V")]);
            c.push(LocalGet(0));
            sel!(false);
            sel!(true);
            for k in ["getRowCount", "getColumnCount"] {
                c.extend([LocalGet(0), call!(TABLE, k, "()I")]);
            }
            for k in ["getRowSelectionAllowed", "getColumnSelectionAllowed"] {
                c.extend([LocalGet(0), call!(TABLE, k, "()Z")]);
            }
            c.extend([
                RefFunc(vf!(SEL, "setValueIsAdjusting", "(Z)V")),
                RefFunc(vf!(SEL, "getLeadSelectionIndex", "()I")),
                RefFunc(vf!(SEL, "getAnchorSelectionIndex", "()I")),
                RefFunc(vf!(TABLE, "setRowSelectionInterval", "(II)V")),
                RefFunc(vf!(TABLE, "setColumnSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "isSelectedIndex", "(I)Z")),
                RefFunc(vf!(SEL, "addSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "removeSelectionInterval", "(II)V")),
                RefFunc(vf!(SEL, "setAnchorSelectionIndex", "(I)V")),
                RefFunc(vf!(SEL, "setLeadSelectionIndex", "(I)V")),
                Call(l.import(Import::SwingTableAll)),
            ]);
        }
        "removeColumn" | "moveColumn" | "addColumn" => {
            if key == "addColumn" {
                c.extend([
                    LocalGet(1),
                    call!(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(TABLE, "getModel", GET_MODEL),
                    LocalGet(1),
                    call!(COLUMN, "getModelIndex", "()I"),
                    call!(TABLE_MODEL, "getColumnName", "(I)Ljava/lang/String;"),
                    call!(COLUMN, "setHeaderValue", "(Ljava/lang/Object;)V"),
                    End,
                ]);
            }
            cols!();
            c.push(LocalGet(1));
            if key == "moveColumn" {
                c.push(LocalGet(2));
            }
            c.push(call!(COLUMN_MODEL, key, d));
        }
        "getColumn" => {
            cols!();
            cols!();
            c.extend([
                LocalGet(1),
                call!(COLUMN_MODEL, "getColumnIndex", "(Ljava/lang/Object;)I"),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
            ]);
        }
        "convertColumnIndexToView" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(n),
                LocalGet(0),
                call!(TABLE, "getColumnCount", "()I"),
                I32GeS,
                BrIf(1),
            ]);
            column!(n);
            c.extend([
                call!(COLUMN, "getModelIndex", "()I"),
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                LocalGet(n),
                Return,
                End,
                LocalGet(n),
                I32Const(1),
                I32Add,
                LocalSet(n),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        "createDefaultColumnsFromModel" => c.extend([
            LocalGet(0),
            LocalGet(0),
            call!(TABLE, "getModel", GET_MODEL),
            LocalGet(0),
            call!(TABLE, "getColumnModel", GET_COLUMNS),
            RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
            RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
            RefFunc(vf!(COLUMN_MODEL, "removeColumn", COL_ARG)),
            RefFunc(vf!(TABLE_MODEL, "getColumnCount", "()I")),
            RefFunc(l.call(class, &method(TABLE, "newColumn", NEW_COLUMN), false)?),
            RefFunc(vf!(TABLE, "addColumn", COL_ARG)),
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
        "getColumnName" | "getColumnClass" | "getValueAt" | "setValueAt" | "isCellEditable" => {
            c.extend([LocalGet(0), call!(TABLE, "getModel", GET_MODEL)]);
            for i in 1..n {
                if i + 1 == n {
                    c.extend([
                        LocalGet(0),
                        LocalGet(i),
                        call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                    ]);
                } else if i + 2 == n {
                    c.extend([
                        LocalGet(0),
                        LocalGet(i),
                        call!(TABLE, "convertRowIndexToModel", "(I)I"),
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
        _ => bail!("unknown Swing view method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
