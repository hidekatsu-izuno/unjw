//! The VM keeps the tree's object references and dispatches TreeNode methods,
//! including methods implemented by application subclasses.
use super::*;
mod navigation;
pub(super) use unjw_swing::api::tree::*;
use unjw_swing::api::{
    component_events::{LISTENER_TYPE, LISTENERS},
    events::REGISTRY,
    path::{TREE_EVENT, TREE_LISTENER},
};
const VECTOR: &str = "java/util/Vector";
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    if unjw_swing::api::tree::navigation::handles(&m.class, &m.name) {
        return navigation::bind(l, class, m, c);
    }
    let key = m.name.as_str();
    let mut locals = vec![];
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let assign = |index, arg| [LocalGet(0), cast(class), arg, store(class, index)];
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $desc),
                    matches!($owner, TREE_NODE | MUTABLE),
                )?
                .0,
            )
        };
    }
    macro_rules! reject {
        ($error:ident) => {{
            c.push(If(EMPTY));
            throw(Builtin::$error, l, &mut c);
            c.push(End);
        }};
    }
    if m.class == TREE {
        let root = slot(l, class, m, TREE, "root", "Ljavax/swing/tree/TreeNode;")?;
        let asks = slot(l, class, m, TREE, "asksAllowsChildren", "Z")?;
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
                    .context("tree model listeners")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(registry), LocalTee(next), Call(init)]);
                c.extend(assign(
                    slot(l, class, m, TREE, "listenerList", LISTENER_TYPE)?,
                    LocalGet(next),
                ));
                c.extend(assign(root, LocalGet(1)));
                if next == 3 {
                    c.extend(assign(asks, LocalGet(2)));
                }
            }
            "getListeners" => {
                field(
                    class,
                    read_slot(l, class, m, TREE, "listenerList", LISTENER_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([LocalGet(1), invoke!(REGISTRY, key, LISTENERS)]);
            }
            "getTreeModelListeners" | "addTreeModelListener" | "removeTreeModelListener" => {
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    TREE,
                    TREE_LISTENER,
                    TREE_EVENT,
                    false,
                    None,
                );
            }
            "getRoot" => field(class, root, 0, &mut c),
            "asksAllowsChildren" => field(class, asks, 0, &mut c),
            "setAsksAllowsChildren" => c.extend(assign(asks, LocalGet(1))),
            "getChild" => c.extend([
                LocalGet(1),
                LocalGet(2),
                invoke!(TREE_NODE, "getChildAt", CHILD),
            ]),
            "getChildCount" => c.extend([LocalGet(1), invoke!(TREE_NODE, "getChildCount", "()I")]),
            "getIndexOfChild" => c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32Or,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                LocalGet(1),
                LocalGet(2),
                invoke!(TREE_NODE, "getIndex", INDEX),
            ]),
            "isLeaf" => {
                field(class, asks, 0, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    invoke!(TREE_NODE, "getAllowsChildren", "()Z"),
                    I32Eqz,
                    Return,
                    End,
                    LocalGet(1),
                    invoke!(TREE_NODE, "isLeaf", "()Z"),
                ]);
            }
            _ => return super::tree_events::bind(l, class, m, c),
        }
    } else {
        let parent = slot(
            l,
            class,
            m,
            MUTABLE_NODE,
            "parent",
            "Ljavax/swing/tree/MutableTreeNode;",
        )?;
        let children = slot(l, class, m, MUTABLE_NODE, "children", "Ljava/util/Vector;")?;
        let object = slot(
            l,
            class,
            m,
            MUTABLE_NODE,
            "userObject",
            "Ljava/lang/Object;",
        )?;
        let allows = slot(l, class, m, MUTABLE_NODE, "allowsChildren", "Z")?;
        match key {
            "<init>" => {
                let vector = l.allocate(class, VECTOR)?;
                let init = l
                    .construct(class, &method(VECTOR, "<init>", "()V"), vector, vector)?
                    .context("tree children")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(vector), LocalTee(next), Call(init)]);
                c.extend(assign(children, LocalGet(next)));
                if next > 1 {
                    c.extend(assign(object, LocalGet(1)));
                }
                c.extend(assign(
                    allows,
                    if next == 3 { LocalGet(2) } else { I32Const(1) },
                ));
            }
            "getParent" => field(class, parent, 0, &mut c),
            "setParent" => c.extend(assign(parent, LocalGet(1))),
            "getUserObject" => field(class, object, 0, &mut c),
            "setUserObject" => c.extend(assign(object, LocalGet(1))),
            "getAllowsChildren" => field(class, allows, 0, &mut c),
            "setAllowsChildren" => {
                c.extend(assign(allows, LocalGet(1)));
                c.extend([
                    LocalGet(1),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(MUTABLE_NODE, "removeAllChildren", "()V"),
                    End,
                ]);
            }
            "toString" => {
                field(class, object, 0, &mut c);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    Call(l.string_literal(&[]).1),
                    Return,
                    End,
                ]);
                field(class, object, 0, &mut c);
                c.push(invoke!(
                    "java/lang/Object",
                    "toString",
                    "()Ljava/lang/String;"
                ));
            }
            "isRoot" => c.extend([
                LocalGet(0),
                invoke!(TREE_NODE, "getParent", PARENT),
                RefIsNull,
            ]),
            "isLeaf" => c.extend([
                LocalGet(0),
                invoke!(TREE_NODE, "getChildCount", "()I"),
                I32Eqz,
            ]),
            "isNodeAncestor" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalSet(2),
                    Loop(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(2),
                    invoke!(TREE_NODE, "getParent", PARENT),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    BrIf(0),
                    End,
                    I32Const(0),
                ]);
            }
            "getChildAt" | "getIndex" | "getChildCount" | "children" => {
                if key == "getIndex" {
                    c.extend([LocalGet(1), RefIsNull]);
                    reject!(IllegalArgumentException);
                }
                field(class, children, 0, &mut c);
                if next == 2 {
                    c.push(LocalGet(1));
                }
                c.push(match key {
                    "getChildAt" => invoke!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    "getIndex" => invoke!(VECTOR, "indexOf", "(Ljava/lang/Object;)I"),
                    "getChildCount" => invoke!(VECTOR, "size", "()I"),
                    _ => invoke!(VECTOR, "elements", "()Ljava/util/Enumeration;"),
                });
            }
            "add" => {
                c.extend([LocalGet(1), RefIsNull]);
                reject!(IllegalArgumentException);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(TREE_NODE, "getChildCount", "()I"),
                    LocalGet(1),
                    invoke!(TREE_NODE, "getParent", PARENT),
                    LocalGet(0),
                    RefEq,
                    I32Sub,
                    invoke!(MUTABLE, "insert", INSERT),
                ]);
            }
            "insert" => {
                locals.extend([PAYLOAD, ValType::I32]);
                c.extend([LocalGet(1), RefIsNull]);
                reject!(IllegalArgumentException);
                c.extend([
                    LocalGet(0),
                    invoke!(TREE_NODE, "getAllowsChildren", "()Z"),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(
                        MUTABLE_NODE,
                        "isNodeAncestor",
                        "(Ljavax/swing/tree/TreeNode;)Z"
                    ),
                    LocalGet(1),
                    invoke!(TREE_NODE, "getParent", PARENT),
                    LocalTee(3),
                    LocalGet(0),
                    RefEq,
                    LocalGet(0),
                    invoke!(TREE_NODE, "getChildCount", "()I"),
                    LocalGet(2),
                    Call(l.import(Import::SwingTree)),
                    LocalTee(4),
                    I32Const(1),
                    I32Eq,
                ]);
                reject!(IllegalStateException);
                c.extend([LocalGet(4), I32Const(2), I32Eq]);
                reject!(IllegalArgumentException);
                c.push(LocalGet(4));
                reject!(ArrayIndexOutOfBoundsException);
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(1),
                    invoke!(MUTABLE, "remove", NODE_ARG),
                    End,
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(MUTABLE, "setParent", NODE_ARG),
                ]);
                field(class, children, 0, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(VECTOR, "insertElementAt", "(Ljava/lang/Object;I)V"),
                ]);
            }
            "remove" if m.descriptor == "(I)V" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(TREE_NODE, "getChildAt", CHILD),
                    LocalSet(2),
                ]);
                field(class, children, 0, &mut c);
                c.extend([
                    LocalGet(1),
                    invoke!(VECTOR, "removeElementAt", "(I)V"),
                    LocalGet(2),
                    RefNull(NULL_REF),
                    invoke!(MUTABLE, "setParent", NODE_ARG),
                ]);
            }
            "remove" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(TREE_NODE, "getIndex", INDEX),
                    LocalTee(2),
                    I32Const(0),
                    I32LtS,
                ]);
                reject!(IllegalArgumentException);
                c.extend([LocalGet(0), LocalGet(2), invoke!(MUTABLE, "remove", "(I)V")]);
            }
            "removeAllChildren" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    invoke!(TREE_NODE, "getChildCount", "()I"),
                    LocalSet(1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(1),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    I32Sub,
                    LocalTee(1),
                    invoke!(MUTABLE, "remove", "(I)V"),
                    Br(0),
                    End,
                    End,
                ]);
            }
            "removeFromParent" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    invoke!(TREE_NODE, "getParent", PARENT),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(MUTABLE, "remove", NODE_ARG),
                    End,
                ]);
            }
            _ => bail!("unknown node method {key}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
