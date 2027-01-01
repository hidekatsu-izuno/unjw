//! TreeModelHandler and the JTree hooks used to update path state.
use super::*;
use unjw_swing::api::tree_widget::changes::*;
use unjw_swing::tree_view::changes::Operation;
const ENUM: &str = "java/util/Enumeration";
const VECTOR: &str = "java/util/Vector";
const EVENT_CLASS: &str = "javax/swing/event/TreeModelEvent";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let owner = m.class.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CONTRACT | TREE_API | ENUM),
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
        let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("tree update helper")?;
        c.extend([l.new_object(id),LocalTee($n),$($v,)*Call(ctor)]);
    }}}
    macro_rules! prune {
        ($keys:expr) => {{
            get!("expandedState", STATE_TYPE);
            if $keys {
                get!("expandedState", STATE_TYPE);
                c.push(call!(STATE, "keys", "()Ljava/util/Enumeration;"));
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.extend([
                RefFunc(vf!(ENUM, "hasMoreElements", "()Z")),
                RefFunc(vf!(ENUM, "nextElement", OBJ)),
                RefFunc(vf!(PATH, "pathByAddingChild", FROM_NODE)),
                RefFunc(vf!(PATH, "isDescendant", CHECK)),
                RefFunc(vf!(PATH, "equals", EQ_OBJ)),
                RefFunc(vf!(STATE, "remove", GET)),
                RefFunc(vf!(TREE, "isExpanded", CHECK)),
                RefFunc(
                    l.special_call(class, &method(TREE, "restoreParent", RESTORE), false)?
                        .0,
                ),
                RefFunc(vf!(VECTOR, "addElement", "(Ljava/lang/Object;)V")),
                Call(l.import(Import::SwingTreePrune)),
            ]);
        }};
    }
    macro_rules! present {
        ($i:expr) => {
            c.extend([LocalGet($i), RefIsNull, I32Eqz, If(EMPTY)])
        };
    }
    if owner == HANDLER {
        if k == "<init>" {
            put!("tree", TREE_TYPE, LocalGet(1));
        } else {
            let op = match k {
                "treeNodesRemoved" => Operation::RemoveNodes as i32,
                "treeStructureChanged" => Operation::Structure as i32,
                _ => -1,
            };
            get!("tree", TREE_TYPE);
            c.extend([
                LocalGet(1),
                I32Const(op),
                tree!("modelUpdated", MODEL_UPDATE),
            ]);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match k {
        "createTreeModelListener" => {
            locals.push(PAYLOAD);
            init!(HANDLER, ADAPTER_CTOR, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "setModel" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(0), tree!("clearSelection", "()V")]);
            get!("treeModel", TREE_MODEL);
            c.push(LocalSet(2));
            get!("treeModelListener", HANDLER_TYPE);
            c.push(LocalSet(3));
            present!(2);
            present!(3);
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(TREE_API, "removeTreeModelListener", MODEL_LISTEN),
                End,
                End,
            ]);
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
            let ctx = l.classes.load(unjw_swing::api::tree_widget::access::ROOT)?;
            c.extend([
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(ctx)),
                If(EMPTY),
            ]);
            for (model, action) in [(2, "removeTreeModelListener"), (1, "addTreeModelListener")] {
                present!(model);
                c.extend([
                    LocalGet(model),
                    LocalGet(4),
                    call!(TREE_API, action, MODEL_LISTEN),
                    End,
                ]);
            }
            c.push(End);
            put!("treeModel", TREE_MODEL, LocalGet(1));
            present!(1);
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                tree!("createTreeModelListener", CREATE_HANDLER),
                LocalSet(3),
            ]);
            put!("treeModelListener", HANDLER_TYPE, LocalGet(3));
            c.push(End);
            present!(3);
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(TREE_API, "addTreeModelListener", MODEL_LISTEN),
                End,
                End,
                LocalGet(0),
                tree!("restoreRoot", "()V"),
                LocalGet(0),
                Call(
                    l.string_literal(&"model".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", PROPERTY),
            ]);
        }
        "restoreParent" => {
            // A structure reset drops the previous state. Only re-open a
            // previously visible non-leaf. A removal can turn a parent into a leaf.
            c.extend([
                LocalGet(2),
                LocalGet(3),
                I32Eqz,
                I32And,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                tree!("getModel", GET_TREE),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                If(EMPTY),
            ]);
            get!("expandedState", STATE_TYPE);
            c.extend([
                LocalGet(1),
                call!(STATE, "remove", GET),
                Drop,
                Else,
                LocalGet(3),
                If(EMPTY),
            ]);
            get!("expandedState", STATE_TYPE);
            c.extend([
                LocalGet(1),
                I32Const(1),
                Call(l.call(
                    class,
                    &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(STATE, "put", PUT),
                Drop,
                End,
                End,
            ]);
        }
        "modelUpdated" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(1),
                call!(EVENT_CLASS, "getTreePath", GET_PATH),
                LocalSet(3),
                LocalGet(2),
                I32Const(Operation::Structure as i32),
                I32Eq,
                If(EMPTY),
                LocalGet(3),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(1),
                Else,
                LocalGet(3),
                call!(PATH, "getPathCount", "()I"),
                I32Const(1),
                I32Eq,
                End,
                If(EMPTY),
                LocalGet(0),
                tree!("restoreRoot", "()V"),
                LocalGet(0),
                tree!("clearSelection", "()V"),
                Return,
                End,
                Else,
                LocalGet(1),
                call!(EVENT_CLASS, "getChildren", "()[Ljava/lang/Object;"),
                LocalSet(4),
                End,
            ]);
            present!(3);
            c.extend([
                LocalGet(2),
                LocalGet(0),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                tree!("getSelectionPaths", GET_PATHS),
            ]);
            prune!(true);
            c.push(LocalSet(5));
            present!(5);
            c.extend([
                LocalGet(0),
                tree!("getSelectionModel", GET_SELECTION),
                LocalGet(5),
                call!(CONTRACT, "removeSelectionPaths", PATHS_ARG),
                End,
                End,
                End,
                LocalGet(0),
                tree!("getSelectionModel", GET_SELECTION),
                call!(CONTRACT, "resetRowSelection", "()V"),
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "removeDescendantSelectedPaths" => {
            locals.push(PAYLOAD);
            c.extend([
                I32Const(Operation::SelectedAtOrBelow as i32),
                I32Const(Operation::SelectedBelow as i32),
                LocalGet(2),
                Select,
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                LocalGet(0),
                tree!("getSelectionPaths", GET_PATHS),
            ]);
            prune!(false);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                tree!("getSelectionModel", GET_SELECTION),
                LocalGet(3),
                call!(CONTRACT, "removeSelectionPaths", PATHS_ARG),
                I32Const(1),
            ]);
        }
        "getExpandedDescendants" | "getDescendantToggledPaths" => {
            locals.push(PAYLOAD);
            let op = if k == "getExpandedDescendants" {
                c.extend([LocalGet(0), LocalGet(1), tree!("isExpanded", CHECK), I32Eqz]);
                Operation::Expanded
            } else {
                c.extend([LocalGet(1), RefIsNull]);
                Operation::Toggled
            };
            c.extend([If(EMPTY), RefNull(NULL_REF), Return, End]);
            init!(VECTOR, "()V", 2);
            c.extend([
                I32Const(op as i32),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                LocalGet(2),
            ]);
            prune!(true);
            c.push(call!(VECTOR, "elements", "()Ljava/util/Enumeration;"));
        }
        "removeDescendantToggledPaths" => {
            c.extend([
                I32Const(Operation::RemoveToggled as i32),
                LocalGet(0),
                RefNull(NULL_REF),
                LocalGet(1),
                RefNull(NULL_REF),
            ]);
            prune!(true);
            c.push(Drop);
        }
        _ => bail!("unknown tree update {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
