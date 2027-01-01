//! JTree model, row mapper and listener callbacks.
mod access;
mod changes;
mod default_editor;
pub(super) mod dynamic;
mod editing;
mod geometry;
mod renderer;
mod support;
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    events::{EXPAND, PATHS_TYPE, TREE_CHOICE},
    path::{PATH, PATH_TYPE},
    tree_selection::{CHOICE, CONTRACT, FIRE, GET_PATH, GET_PATHS, LISTEN, PATH_LISTENER},
    tree_widget::{CHECK, *},
    views::{GET_TREE, TREE, TREE_MODEL},
};
use unjw_swing::tree_view::editing::Request;
use unjw_swing::tree_view::paths::{Expansion, Query};
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const STATE: &str = "java/util/Hashtable";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const OBJ: &str = "()Ljava/lang/Object;";
const EQ_OBJ: &str = "(Ljava/lang/Object;)Z";
const MODEL_LISTEN: &str = "(Ljavax/swing/event/TreeModelListener;)V";
const SET_MAPPER: &str = "(Ljavax/swing/tree/RowMapper;)V";
const PROPERTY: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const BOOL: &str = "java/lang/Boolean";
const EXPAND_EVENT: &str = "(Ljavax/swing/event/TreeExpansionEvent;)V";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    use unjw_swing::api::tree_ui;
    if m.class == TREE {
        let key = m.name.as_str();
        if let Some(name) = key.strip_prefix("$tree$") {
            return implementation(l, class, &method(TREE, name, &m.descriptor));
        }
        if matches!(key, "getUI" | "setUI" | "updateUI")
            || tree_ui::route(key).is_some()
            || tree_ui::search::handles(TREE, key)
        {
            return super::tree_ui::bind(l, class, m);
        }
    }
    implementation(l, class, m)
}
fn implementation<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let k = m.name.as_str();
    use unjw_swing::api::tree_widget as spec;
    if spec::access::binding(owner) || owner == TREE && k == "getAccessibleContext" {
        return access::bind(l, class, m);
    }
    if spec::support::handles(owner, k) {
        return support::bind(l, class, m);
    }
    if owner == spec::dynamic::DYNAMIC || k == "createTreeModel" {
        return dynamic::bind(l, class, m);
    }
    if spec::default_editor::binding(owner) {
        return default_editor::bind(l, class, m);
    }
    if owner == spec::renderer::LABEL_RENDERER || matches!(k, "getCellRenderer" | "setCellRenderer")
    {
        return renderer::bind(l, class, m);
    }
    if owner == TREE && spec::geometry::binding_key(k) {
        return geometry::bind(l, class, m);
    }
    if owner == TREE && unjw_swing::api::tree_widget::editing::binding_key(k) {
        return editing::bind(l, class, m);
    }
    if owner == unjw_swing::api::tree_widget::changes::HANDLER
        || unjw_swing::api::tree_widget::changes::binding_key(k)
    {
        return changes::bind(l, class, m);
    }
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    let n = l.signature(d)?.params.len() as u32 + 1;
    let paths = l.classes.load(PATHS_TYPE)?;
    let ints = l.classes.load("[I")?;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CONTRACT | TREE_API | EXPAND_LISTENER | WILL_LISTENER),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! tree {
        ($k:expr,$d:expr) => {
            call!(TREE, $k, $d)
        };
    }
    macro_rules! private {
        ($k:expr,$d:expr) => {
            l.special_call(class, &method(TREE, $k, $d), false)?.0
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
        let id=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("JTree dependency")?;
        c.extend([l.new_object(id),LocalTee($n),$($v,)*Call(ctor)]);
    }}}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! yes {
        ($v:expr) => {
            c.extend([
                I32Const($v),
                Call(l.call(
                    class,
                    &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
            ])
        };
    }
    macro_rules! sel {
        () => {
            c.extend([LocalGet(0), tree!("getSelectionModel", GET_SELECTION)])
        };
    }
    macro_rules! reset {
        () => {{
            sel!();
            c.push(call!(CONTRACT, "resetRowSelection", "()V"));
        }};
    }
    macro_rules! present {
        ($i:expr) => {
            c.extend([LocalGet($i), RefIsNull, I32Eqz, If(EMPTY)])
        };
    }
    if k != "rootPath" {
        nonnull(0, l, &mut c);
    }
    if owner == EXPAND_VETO {
        let base = l.classes.load("java/lang/Exception")?;
        let ctor = l
            .construct(
                class,
                &method("java/lang/Exception", "<init>", "(Ljava/lang/String;)V"),
                base,
                class,
            )?
            .context("tree expansion veto")?;
        c.extend([
            LocalGet(0),
            if n == 3 {
                LocalGet(2)
            } else {
                RefNull(NULL_REF)
            },
            Call(ctor),
        ]);
        put!("event", VETO_TYPE, LocalGet(1));
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if owner == ADAPTER {
        match k {
            "<init>" => put!("tree", TREE_TYPE, LocalGet(1)),
            "getRowsForPaths" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                get!("tree", TREE_TYPE);
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    cast(paths),
                    ArrayLen,
                    l.new_array(ints),
                    LocalTee(2),
                    I32Const(0),
                    RefFunc(vf!(TREE, "getRowForPath", ROW)),
                    Call(l.import(Import::SwingTreeMap)),
                    LocalGet(2),
                ]);
            }
            "editingStopped" | "editingCanceled" => {
                get!("tree", TREE_TYPE);
                let request = if k == "editingStopped" {
                    Request::Stopped
                } else {
                    Request::Canceled
                };
                c.extend([I32Const(request as i32), tree!("editorCallback", "(I)V")]);
            }
            "valueChanged" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("tree", TREE_TYPE);
                c.extend([
                    LocalTee(2),
                    I32Const(Request::Complete as i32),
                    tree!("editorCallback", "(I)V"),
                    LocalGet(2),
                    tree!("getExpandsSelectedPaths", "()Z"),
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(2),
                    tree!("getSelectionPaths", GET_PATHS),
                    RefNull(NULL_REF),
                    I32Const(3),
                    RefFunc(vf!(TREE, "makeVisible", PATH_ARG)),
                    Call(l.import(Import::SwingTreeMap)),
                    End,
                    LocalGet(2),
                    tree!("getSelectionModel", GET_SELECTION),
                    call!(CONTRACT, "getLeadSelectionPath", GET_PATH),
                    LocalSet(3),
                    LocalGet(2),
                    LocalGet(3),
                    tree!("setAnchorSelectionPath", PATH_ARG),
                    LocalGet(2),
                    LocalGet(3),
                    tree!("setLeadSelectionPath", PATH_ARG),
                ]);
            }
            _ => bail!("unknown JTree adapter {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match k {
        "initPaths" => {
            locals.push(PAYLOAD);
            for (name, ty, value) in [
                ("expandsSelectedPaths", "Z", 1),
                ("scrollsOnExpand", "Z", 1),
                ("toggleClickCount", "I", 2),
                ("visibleRowCount", "I", 20),
            ] {
                put!(name, ty, I32Const(value));
            }
            init!(spec::renderer::LABEL_RENDERER, "()V", 1);
            put!("cellRenderer", spec::renderer::RENDERER_TYPE, LocalGet(1));
            init!(STATE, "()V", 1);
            put!("expandedState", STATE_TYPE, LocalGet(1));
            init!(ADAPTER, ADAPTER_CTOR, 1, LocalGet(0));
            put!("adapter", ADAPTER_TYPE, LocalGet(1));
            init!(CHOICE, "()V", 1);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                tree!("setSelectionModel", SET_SELECTION),
            ]);
        }
        "rootPath" => {
            locals.push(PAYLOAD);
            init!(PATH, "(Ljava/lang/Object;)V", 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "getSelectionModel" => get!("selectionModel", SELECTION_TYPE),
        "setSelectionModel" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        spec::support::EMPTY_MODEL,
                        "sharedInstance",
                        spec::support::INSTANCE,
                    ),
                    false,
                )?),
                LocalSet(1),
                End,
            ]);
            get!("selectionModel", SELECTION_TYPE);
            c.extend([LocalTee(2), LocalGet(1), RefEq, If(EMPTY), Return, End]);
            present!(2);
            c.push(LocalGet(2));
            get!("adapter", ADAPTER_TYPE);
            c.extend([call!(CONTRACT, "removeTreeSelectionListener", LISTEN)]);
            get!("selectionRedirector", spec::support::REDIRECT_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY), LocalGet(2)]);
            get!("selectionRedirector", spec::support::REDIRECT_TYPE);
            c.extend([
                call!(CONTRACT, "removeTreeSelectionListener", LISTEN),
                End,
                LocalGet(2),
                RefNull(NULL_REF),
                call!(CONTRACT, "setRowMapper", SET_MAPPER),
                End,
            ]);
            put!("selectionModel", SELECTION_TYPE, LocalGet(1));
            c.push(LocalGet(1));
            get!("adapter", ADAPTER_TYPE);
            c.extend([call!(CONTRACT, "setRowMapper", SET_MAPPER), LocalGet(1)]);
            get!("adapter", ADAPTER_TYPE);
            c.extend([call!(CONTRACT, "addTreeSelectionListener", LISTEN)]);
            get!("selectionRedirector", spec::support::REDIRECT_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY), LocalGet(1)]);
            get!("selectionRedirector", spec::support::REDIRECT_TYPE);
            c.extend([
                call!(CONTRACT, "addTreeSelectionListener", LISTEN),
                End,
                LocalGet(0),
                lit!("selectionModel"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", PROPERTY),
            ]);
        }
        "clearToggledPaths" => {
            get!("expandedState", STATE_TYPE);
            c.push(call!(STATE, "clear", "()V"));
        }
        "restoreRoot" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                tree!("clearToggledPaths", "()V"),
                LocalGet(0),
                tree!("getModel", GET_TREE),
                LocalSet(1),
            ]);
            present!(1);
            c.extend([LocalGet(1), call!(TREE_API, "getRoot", OBJ), LocalSet(2)]);
            present!(2);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                I32Eqz,
                If(EMPTY),
            ]);
            get!("expandedState", STATE_TYPE);
            c.extend([
                LocalGet(2),
                Call(l.call(class, &method(TREE, "rootPath", FROM_NODE), false)?),
            ]);
            yes!(1);
            c.extend([call!(STATE, "put", PUT), Drop, End, End, End]);
        }
        "getRowCount" | "getPathForRow" | "getRowForPath" => {
            let q = match k {
                "getRowCount" => Query::Count,
                "getPathForRow" => Query::Path,
                _ => Query::Row,
            };
            c.extend([LocalGet(0), tree!("getModel", GET_TREE)]);
            get!("expandedState", STATE_TYPE);
            yes!(1);
            c.extend([
                LocalGet(0),
                tree!("isRootVisible", "()Z"),
                I32Const(q as i32),
                if q == Query::Path {
                    LocalGet(1)
                } else {
                    I32Const(0)
                },
                if q == Query::Row {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                RefFunc(vf!(TREE_API, "getRoot", OBJ)),
                RefFunc(vf!(TREE_API, "getChildCount", "(Ljava/lang/Object;)I")),
                RefFunc(vf!(
                    TREE_API,
                    "getChild",
                    "(Ljava/lang/Object;I)Ljava/lang/Object;"
                )),
                RefFunc(vf!(STATE, "get", GET)),
                RefFunc(vf!(PATH, "equals", EQ_OBJ)),
                RefFunc(l.call(class, &method(TREE, "rootPath", FROM_NODE), false)?),
                RefFunc(vf!(PATH, "pathByAddingChild", FROM_NODE)),
                Call(l.import(Import::SwingTreeRows)),
            ]);
            if q == Query::Path {
                c.push(Drop);
            } else {
                locals.push(INT);
                c.extend([LocalSet(n), Drop, LocalGet(n)]);
            }
        }
        "isExpanded" | "isCollapsed" if d == "(I)Z" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            tree!("getPathForRow", AT),
            tree!(k, CHECK),
        ]),
        "isCollapsed" => c.extend([LocalGet(0), LocalGet(1), tree!("isExpanded", CHECK), I32Eqz]),
        "isExpanded" | "isVisible" | "hasBeenExpanded" | "setExpandedState" => {
            c.push(LocalGet(0));
            get!("expandedState", STATE_TYPE);
            yes!(1);
            yes!(0);
            c.push(LocalGet(1));
            match k {
                "isExpanded" => c.push(I32Const(Expansion::Expanded as i32)),
                "isVisible" => c.push(I32Const(Expansion::Visible as i32)),
                "hasBeenExpanded" => c.push(I32Const(Expansion::Toggled as i32)),
                _ => c.extend([
                    I32Const(Expansion::Open as i32),
                    I32Const(Expansion::Close as i32),
                    LocalGet(2),
                    Select,
                ]),
            }
            c.extend([
                RefFunc(vf!(PATH, "getParentPath", GET_PATH)),
                RefFunc(vf!(STATE, "get", GET)),
                RefFunc(vf!(STATE, "put", PUT)),
                RefFunc(private!("beforeExpansion", BEFORE)),
                RefFunc(private!("afterExpansion", SET_STATE)),
                Call(l.import(Import::SwingTreeExpansion)),
            ]);
            if k == "setExpandedState" {
                c.push(Drop);
            }
        }
        "makeVisible" => {
            present!(1);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PATH, "getParentPath", GET_PATH),
                tree!("expandPath", PATH_ARG),
                End,
            ]);
        }
        "expandRow" | "collapseRow" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            tree!("getPathForRow", AT),
            tree!(
                if k == "expandRow" {
                    "expandPath"
                } else {
                    "collapsePath"
                },
                PATH_ARG
            ),
        ]),
        "expandPath" => {
            locals.push(PAYLOAD);
            present!(1);
            c.extend([LocalGet(0), tree!("getModel", GET_TREE), LocalSet(2)]);
            present!(2);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                tree!("setExpandedState", SET_STATE),
                End,
                End,
                End,
            ]);
        }
        "collapsePath" => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(0),
            tree!("setExpandedState", SET_STATE),
        ]),
        "beforeExpansion" => {
            locals.push(PAYLOAD);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                tree!("fireTreeWillExpand", PATH_ARG),
                Else,
                LocalGet(0),
                LocalGet(1),
                tree!("fireTreeWillCollapse", PATH_ARG),
                End,
                I32Const(1),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(EXPAND_VETO)?)),
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                Throw(TAG),
                End,
                I32Const(0),
            ]);
        }
        "afterExpansion" => {
            reset!();
            c.extend([
                LocalGet(2),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                tree!("fireTreeExpanded", PATH_ARG),
                Else,
                LocalGet(0),
                LocalGet(1),
                tree!("fireTreeCollapsed", PATH_ARG),
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                tree!(
                    "removeDescendantSelectedPaths",
                    unjw_swing::api::tree_widget::changes::REMOVE_BELOW
                ),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                tree!("isPathSelected", CHECK),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                tree!("addSelectionPath", PATH_ARG),
                End,
                End,
                End,
            ]);
        }
        "getSelectionPaths" => {
            locals.push(PAYLOAD);
            sel!();
            c.extend([
                call!(CONTRACT, k, d),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                cast(paths),
                ArrayLen,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "getLastSelectedPathComponent" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                tree!("getSelectionPath", GET_PATH),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                End,
            ]);
        }
        "getLeadSelectionPath" => get!("leadPath", PATH_TYPE),
        "getAnchorSelectionPath" => get!("anchorPath", PATH_TYPE),
        "setLeadSelectionPath" | "setAnchorSelectionPath" => {
            let (slot_name, prop) = if k == "setLeadSelectionPath" {
                ("leadPath", "leadSelectionPath")
            } else {
                ("anchorPath", "anchorSelectionPath")
            };
            locals.push(PAYLOAD);
            get!(slot_name, PATH_TYPE);
            c.push(LocalSet(2));
            put!(slot_name, PATH_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(prop),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", PROPERTY),
            ]);
            if k == "setLeadSelectionPath" {
                locals.push(PAYLOAD);
                field(
                    class,
                    read_slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "accessibleContext",
                        unjw_swing::api::icon::CONTEXT,
                    )?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalTee(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(spec::access::ROOT)?)),
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        spec::access::ROOT,
                        "fireActiveDescendantPropertyChange",
                        spec::access::ACTIVE
                    ),
                    End,
                ]);
            }
        }
        "getLeadSelectionRow" => c.extend([
            LocalGet(0),
            LocalGet(0),
            tree!("getLeadSelectionPath", GET_PATH),
            tree!("getRowForPath", ROW),
        ]),
        "setSelectionRow" | "addSelectionRow" | "removeSelectionRow" => {
            locals.push(PAYLOAD);
            c.extend([
                I32Const(1),
                l.new_array(ints),
                LocalTee(2),
                cast(ints),
                I32Const(0),
                LocalGet(1),
                ArraySet(ints),
                LocalGet(0),
                LocalGet(2),
                tree!(&format!("{k}s"), "([I)V"),
            ]);
        }
        "setSelectionRows" | "addSelectionRows" | "removeSelectionRows" => {
            locals.push(PAYLOAD);
            present!(1);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                cast(ints),
                ArrayLen,
                l.new_array(paths),
                LocalTee(2),
                I32Const(1),
                RefFunc(vf!(TREE, "getPathForRow", AT)),
                Call(l.import(Import::SwingTreeMap)),
                LocalGet(0),
                LocalGet(2),
                tree!(&k.replace("Rows", "Paths"), PATHS_ARG),
                End,
            ]);
        }
        "getPathBetweenRows" => {
            locals.extend([INT, INT, INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                tree!("getRowCount", "()I"),
                LocalSet(3),
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                LocalGet(2),
                I32LtS,
                Select,
                LocalSet(4),
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                LocalGet(2),
                I32GtS,
                Select,
                LocalSet(5),
                LocalGet(3),
                I32Eqz,
                LocalGet(5),
                I32Const(0),
                I32LtS,
                I32Or,
                LocalGet(4),
                LocalGet(3),
                I32GeS,
                I32Or,
                If(EMPTY),
                I32Const(0),
                l.new_array(paths),
                Return,
                End,
                LocalGet(4),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(4),
                End,
                LocalGet(5),
                LocalGet(3),
                I32GeS,
                If(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(5),
                End,
                LocalGet(0),
                RefNull(NULL_REF),
                LocalGet(5),
                LocalGet(4),
                I32Sub,
                I32Const(1),
                I32Add,
                l.new_array(paths),
                LocalTee(6),
                LocalGet(4),
                I32Const(4),
                I32Add,
                RefFunc(vf!(TREE, "getPathForRow", AT)),
                Call(l.import(Import::SwingTreeMap)),
                LocalGet(6),
            ]);
        }
        "setSelectionInterval" | "addSelectionInterval" | "removeSelectionInterval" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                tree!("getPathBetweenRows", BETWEEN),
                LocalSet(3),
            ]);
            if k != "setSelectionInterval" {
                c.extend([
                    LocalGet(3),
                    cast(paths),
                    ArrayLen,
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                ]);
            }
            sel!();
            c.extend([
                LocalGet(3),
                call!(CONTRACT, &k.replace("Interval", "Paths"), PATHS_ARG),
            ]);
        }
        "getSelectionPath"
        | "getSelectionRows"
        | "isSelectionEmpty"
        | "getMinSelectionRow"
        | "getMaxSelectionRow"
        | "clearSelection"
        | "getSelectionCount"
        | "isRowSelected"
        | "isPathSelected"
        | "setSelectionPath"
        | "addSelectionPath"
        | "removeSelectionPath"
        | "setSelectionPaths"
        | "addSelectionPaths"
        | "removeSelectionPaths" => {
            sel!();
            if n == 2 {
                c.push(LocalGet(1));
            }
            c.push(call!(CONTRACT, k, d));
        }
        "fireTreeExpanded"
        | "fireTreeCollapsed"
        | "fireTreeWillExpand"
        | "fireTreeWillCollapse" => {
            let (ty, send) = match k {
                "fireTreeExpanded" => (EXPAND_LISTENER, "treeExpanded"),
                "fireTreeCollapsed" => (EXPAND_LISTENER, "treeCollapsed"),
                "fireTreeWillExpand" => (WILL_LISTENER, "treeWillExpand"),
                _ => (WILL_LISTENER, "treeWillCollapse"),
            };
            let name = ty.rsplit('/').next().unwrap();
            locals.push(PAYLOAD);
            init!(
                EXPAND,
                "(Ljava/lang/Object;Ljavax/swing/tree/TreePath;)V",
                2,
                LocalGet(0),
                LocalGet(1)
            );
            // Keep exceptions in the guest while notifying will-expand
            // listeners. Only setExpandedState consumes ExpandVetoException.
            locals.extend([PAYLOAD, INT, INT]);
            c.extend([
                LocalGet(0),
                tree!(&format!("get{name}s"), &format!("()[L{ty};")),
                LocalTee(3),
                Call(l.call(
                    class,
                    &method(
                        "java/lang/reflect/Array",
                        "getLength",
                        "(Ljava/lang/Object;)I",
                    ),
                    false,
                )?),
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(4),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(5),
                Call(l.call(
                    class,
                    &method(
                        "java/lang/reflect/Array",
                        "get",
                        "(Ljava/lang/Object;I)Ljava/lang/Object;",
                    ),
                    false,
                )?),
                LocalGet(2),
                call!(ty, send, EXPAND_EVENT),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
            ]);
        }
        _ if k.contains("Listener") || k == "fireValueChanged" => {
            let (listener, event) = if k.contains("WillExpand") {
                (WILL_LISTENER, EXPAND)
            } else if k.contains("Expansion") {
                (EXPAND_LISTENER, EXPAND)
            } else {
                (PATH_LISTENER, TREE_CHOICE)
            };
            return super::event_dispatch::bind(
                l, class, m, c, COMPONENT, listener, event, false, None,
            );
        }
        _ => {
            let (name, ty) = match &k[3..] {
                "RootVisible" => ("rootVisible", "Z"),
                "ExpandsSelectedPaths" => ("expandsSelectedPaths", "Z"),
                "ScrollsOnExpand" => ("scrollsOnExpand", "Z"),
                "ToggleClickCount" => ("toggleClickCount", "I"),
                "VisibleRowCount" => ("visibleRowCount", "I"),
                "ShowsRootHandles" => ("showsRootHandles", "Z"),
                _ => bail!("unknown tree method {m:?}"),
            };
            get!(name, ty);
            if k.starts_with("set") {
                locals.push(INT);
                c.push(LocalSet(2));
                super::properties::mark(l, class, m, &mut c)?;
                put!(name, ty, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!(name),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        COMPONENT,
                        "firePropertyChange",
                        if ty == "Z" {
                            "(Ljava/lang/String;ZZ)V"
                        } else {
                            "(Ljava/lang/String;II)V"
                        }
                    ),
                ]);
                if name == "rootVisible" {
                    reset!();
                }
                if matches!(name, "rootVisible" | "showsRootHandles" | "visibleRowCount") {
                    locals.push(PAYLOAD);
                    field(
                        class,
                        read_slot(
                            l,
                            class,
                            m,
                            COMPONENT,
                            "accessibleContext",
                            unjw_swing::api::icon::CONTEXT,
                        )?,
                        0,
                        &mut c,
                    );
                    let ctx = l.classes.load(spec::access::ROOT)?;
                    c.extend([
                        LocalTee(3),
                        RefTestNonNull(HeapType::Concrete(ctx)),
                        If(EMPTY),
                        LocalGet(3),
                        call!(spec::access::ROOT, "fireVisibleDataPropertyChange", "()V"),
                        End,
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
