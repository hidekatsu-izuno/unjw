//! TreeModel callbacks always receive a snapshot of the listener list.
use super::*;
use crate::java::classfile::swing::{path::*, tree::*};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    let ints = l.classes.load("[I")?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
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
    let temp = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    macro_rules! singleton {
        ($array:expr,$arg:expr) => {
            c.extend([
                I32Const(1),
                l.new_array($array),
                LocalTee(temp),
                cast($array),
                I32Const(0),
                LocalGet($arg),
                ArraySet($array),
                LocalGet(temp),
            ])
        };
    }
    match key {
        "getPathToRoot" => {
            let nodes = l.classes.load("[Ljavax/swing/tree/TreeNode;")?;
            let root = slot(l, class, m, TREE, "root", "Ljavax/swing/tree/TreeNode;")?;
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                LocalGet(2),
            ]);
            field(class, root, 0, &mut c);
            c.extend([
                RefEq,
                BrIf(1),
                LocalGet(2),
                invoke!(TREE_NODE, "getParent", PARENT),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                BrIf(0),
                End,
                End,
                LocalGet(3),
                l.new_array(nodes),
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                cast(nodes),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                LocalGet(1),
                ArraySet(nodes),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                invoke!(TREE_NODE, "getParent", PARENT),
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(4),
            ]);
        }
        "insertNodeInto" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                LocalGet(3),
                invoke!(MUTABLE, "insert", INSERT),
                LocalGet(0),
                LocalGet(2),
            ]);
            singleton!(ints, 3);
            c.push(invoke!(TREE, "nodesWereInserted", NODES));
        }
        "removeNodeFromParent" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                invoke!(TREE_NODE, "getParent", PARENT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
            ]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([
                End,
                LocalGet(3),
                LocalGet(1),
                invoke!(TREE_NODE, "getIndex", INDEX),
                LocalSet(4),
                LocalGet(3),
                LocalGet(4),
                invoke!(MUTABLE, "remove", "(I)V"),
                LocalGet(0),
                LocalGet(3),
            ]);
            singleton!(ints, 4);
            singleton!(objects, 1);
            c.push(invoke!(TREE, "nodesWereRemoved", REMOVED));
        }
        "valueForPathChanged" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                invoke!(PATH, "getLastPathComponent", "()Ljava/lang/Object;"),
                LocalTee(3),
                LocalGet(2),
                invoke!(MUTABLE, "setUserObject", "(Ljava/lang/Object;)V"),
                LocalGet(0),
                LocalGet(3),
                invoke!(TREE, "nodeChanged", SINGLE_NODE),
            ]);
        }
        "nodeChanged" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                invoke!(TREE_NODE, "getParent", PARENT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                invoke!(TREE, "nodesChanged", NODES),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                invoke!(TREE_NODE, "getIndex", INDEX),
                LocalTee(4),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
            ]);
            singleton!(ints, 4);
            c.extend([invoke!(TREE, "nodesChanged", NODES), End]);
        }
        "nodesChanged" | "nodesWereInserted" | "nodesWereRemoved" => {
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            if key == "nodesChanged" {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(TREE, "getRoot", "()Ljava/lang/Object;"),
                    RefEq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(TREE, "getPathToRoot", ROOT_PATH),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF),
                    invoke!(TREE, FIRES[0].0, FIRE),
                    End,
                    Return,
                    End,
                    LocalGet(2),
                    cast(ints),
                    ArrayLen,
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                ]);
            } else {
                c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End]);
            }
            if key != "nodesWereRemoved" {
                locals.extend([PAYLOAD, ValType::I32]);
                c.extend([
                    LocalGet(2),
                    cast(ints),
                    ArrayLen,
                    l.new_array(objects),
                    LocalSet(3),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(4),
                    LocalGet(2),
                    cast(ints),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(3),
                    cast(objects),
                    LocalGet(4),
                    LocalGet(1),
                    LocalGet(2),
                    cast(ints),
                    LocalGet(4),
                    ArrayGet(ints),
                    invoke!(TREE_NODE, "getChildAt", CHILD),
                    ArraySet(objects),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
            }
            let kind = match key {
                "nodesChanged" => 0,
                "nodesWereInserted" => 1,
                _ => 2,
            };
            c.extend([
                LocalGet(0),
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                invoke!(TREE, "getPathToRoot", ROOT_PATH),
                LocalGet(2),
                LocalGet(3),
                invoke!(TREE, FIRES[kind].0, FIRE),
            ]);
        }
        "reload" | "nodeStructureChanged" | "setRoot" => {
            if m.descriptor == "()V" {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    invoke!(TREE, "getRoot", "()Ljava/lang/Object;"),
                    invoke!(TREE, "reload", SINGLE_NODE),
                ]);
            } else {
                if key == "setRoot" {
                    let root = slot(l, class, m, TREE, "root", "Ljavax/swing/tree/TreeNode;")?;
                    field(class, root, 0, &mut c);
                    c.extend([
                        RefIsNull,
                        LocalGet(1),
                        RefIsNull,
                        I32And,
                        If(EMPTY),
                        Return,
                        End,
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, root),
                    ]);
                } else {
                    c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(TREE, "getPathToRoot", ROOT_PATH),
                    // Removing a non-null root uses the two-argument event
                    // constructor, which exposes an empty index array.
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    I32Const(0),
                    l.new_array(ints),
                    Else,
                    RefNull(NULL_REF),
                    End,
                    RefNull(NULL_REF),
                    invoke!(TREE, FIRES[3].0, FIRE),
                ]);
            }
        }
        _ => {
            let callback = FIRES
                .iter()
                .find(|&&(name, _)| name == key)
                .context("tree notification")?
                .1;
            let listeners = l.classes.load(TREE_ARRAY)?;
            let event = l.allocate(class, TREE_EVENT)?;
            let ctor = l
                .construct(class, &method(TREE_EVENT, "<init>", FIRE), event, event)?
                .context("tree event")?;
            let notify = l
                .virtual_call(class, &method(TREE_LISTENER, callback, CALLBACK), true)?
                .0;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(0),
                invoke!(
                    TREE,
                    "getTreeModelListeners",
                    "()[Ljavax/swing/event/TreeModelListener;"
                ),
                LocalTee(5),
                cast(listeners),
                ArrayLen,
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                l.new_object(event),
                LocalTee(6),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                Call(ctor),
                Loop(EMPTY),
                LocalGet(5),
                cast(listeners),
                LocalGet(7),
                ArrayGet(listeners),
                LocalGet(6),
                Call(notify),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalTee(7),
                LocalGet(5),
                cast(listeners),
                ArrayLen,
                I32LtU,
                BrIf(0),
                End,
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
