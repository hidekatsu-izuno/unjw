//! Mutable tree navigation follows virtual TreeNode parent/child accessors so
//! application-defined models and node subclasses remain part of traversal.
use super::*;
use unjw_swing::api::tree::navigation::{self as nav, ENUM, *};
const I: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<Rd: Read + Seek>(
    l: &mut Linker<Rd>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let first = l.signature(d)?.params.len() as u32 + u32::from(k != "<clinit>");
    let a = first;
    let b = first + 1;
    let e = first + 2;
    let i = first + 3;
    let j = first + 4;
    let child_iter = first + 5;
    let locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, TREE_NODE | ITER))?
                    .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(MUTABLE_NODE, $k, $d)
        };
    }
    macro_rules! parent {
        () => {
            call!(TREE_NODE, "getParent", PARENT)
        };
    }
    macro_rules! size {
        () => {
            call!(TREE_NODE, "getChildCount", "()I")
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! alloc{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree navigation")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
}}}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! reject {
        ($kind:ident,$s:expr) => {{
            c.push(If(E));
            let msg = lit!($s);
            exceptions::throw_new_with_message(l.exception(Builtin::$kind), msg, &mut c);
            c.push(End);
        }};
    }
    macro_rules! empty_enum {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: MUTABLE_NODE.into(),
                    name: "EMPTY_ENUMERATION".into(),
                    descriptor: ENUM_TYPE.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! vector {
        ($k:expr,$d:expr) => {
            call!(VECTOR, $k, $d)
        };
    }
    macro_rules! has {
        () => {
            call!(ITER, "hasMoreElements", "()Z")
        };
    }
    macro_rules! next {
        () => {
            call!(ITER, "nextElement", OBJ)
        };
    }
    match k {
        "<clinit>" => {
            alloc!(VECTOR, "()V", a);
            c.extend([
                LocalGet(a),
                vector!("elements", ENUM),
                GlobalSet(empty_enum!()),
            ]);
        }
        "clone" => {
            alloc!(VECTOR, "()V", a);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method("java/lang/Object", k, OBJ), false)?
                        .0,
                ),
                LocalTee(b),
                cast(class),
                RefNull(NULL_REF),
                store(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        n,
                        "parent",
                        "Ljavax/swing/tree/MutableTreeNode;",
                    )?,
                ),
                LocalGet(b),
                cast(class),
                LocalGet(a),
                store(class, slot(l, class, m, n, "children", VECTOR_TYPE)?),
                LocalGet(b),
            ]);
        }
        "getLevel" | "getRoot" => {
            c.extend([
                LocalGet(0),
                LocalSet(a),
                Block(E),
                Loop(E),
                LocalGet(a),
                parent!(),
                LocalTee(b),
                RefIsNull,
                BrIf(1),
                LocalGet(b),
                LocalSet(a),
                LocalGet(i),
                I32Const(1),
                I32Add,
                LocalSet(i),
                Br(0),
                End,
                End,
                LocalGet(if k == "getLevel" { i } else { a }),
            ]);
        }
        "getPath" | "getPathToRoot" if d != PATH_TO_ROOT => c.extend([
            LocalGet(0),
            LocalGet(if k == "getPath" { 0 } else { 1 }),
            I32Const(0),
            call!(n, "getPathToRoot", PATH_TO_ROOT),
        ]),
        "getPathToRoot" => {
            let arr = l.classes.load("[Ljavax/swing/tree/TreeNode;")?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                LocalGet(2),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                I32Const(0),
                I32LtS,
                If(E),
            ]);
            throw(Builtin::NegativeArraySizeException, l, &mut c);
            c.extend([
                End,
                LocalGet(2),
                l.new_array(arr),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(i),
            ]);
            if n == TREE {
                get!("root", nav::NODE);
                c.extend([
                    LocalGet(1),
                    RefEq,
                    If(R),
                    LocalGet(i),
                    l.new_array(arr),
                    Else,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(),
                LocalGet(i),
                call!(n, k, d),
            ]);
            if n == TREE {
                c.push(End);
            }
            c.extend([
                LocalTee(a),
                cast(arr),
                LocalGet(a),
                cast(arr),
                ArrayLen,
                LocalGet(i),
                I32Sub,
                LocalGet(1),
                ArraySet(arr),
                LocalGet(a),
            ]);
        }
        "getUserObjectPath" => {
            let nodes = l.classes.load("[Ljavax/swing/tree/TreeNode;")?;
            let objects = l.classes.load("[Ljava/lang/Object;")?;
            c.extend([
                LocalGet(0),
                own!("getPath", nav::PATH),
                LocalTee(a),
                cast(nodes),
                ArrayLen,
                LocalTee(j),
                l.new_array(objects),
                LocalSet(b),
                Block(E),
                Loop(E),
                LocalGet(i),
                LocalGet(j),
                I32GeS,
                BrIf(1),
                LocalGet(b),
                cast(objects),
                LocalGet(i),
                LocalGet(a),
                cast(nodes),
                LocalGet(i),
                ArrayGet(nodes),
                own!("getUserObject", OBJ),
                ArraySet(objects),
                LocalGet(i),
                I32Const(1),
                I32Add,
                LocalSet(i),
                Br(0),
                End,
                End,
                LocalGet(b),
            ]);
        }
        "getFirstChild" | "getLastChild" => {
            c.extend([LocalGet(0), size!(), LocalTee(i), I32Eqz]);
            reject!(NoSuchElementException, "node has no children");
            c.push(LocalGet(0));
            if k == "getFirstChild" {
                c.push(I32Const(0));
            } else {
                c.extend([LocalGet(i), I32Const(1), I32Sub]);
            }
            c.push(call!(TREE_NODE, "getChildAt", CHILD));
        }
        "getChildBefore" | "getChildAfter" => {
            let after = k == "getChildAfter";
            c.extend([LocalGet(1), RefIsNull]);
            reject!(IllegalArgumentException, "argument is null");
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TREE_NODE, "getIndex", INDEX),
                LocalTee(i),
                I32Const(-1),
                I32Eq,
            ]);
            reject!(
                IllegalArgumentException,
                (if after {
                    "node is not a child"
                } else {
                    "argument is not a child"
                })
            );
            c.extend([
                LocalGet(i),
                I32Const(if after { 1 } else { -1 }),
                I32Add,
                LocalTee(i),
                I32Const(0),
                I32LtS,
                LocalGet(i),
                LocalGet(0),
                size!(),
                I32GeS,
                I32Or,
                If(R),
                RefNull(NULL_REF),
                Else,
                LocalGet(0),
                LocalGet(i),
                call!(TREE_NODE, "getChildAt", CHILD),
                End,
            ]);
        }
        "isNodeChild" | "isNodeDescendant" | "isNodeRelated" | "isNodeSibling" => {
            c.extend([LocalGet(1), RefIsNull, If(E), I32Const(0), Return, End]);
            match k {
                "isNodeChild" => c.extend([
                    LocalGet(0),
                    size!(),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(1),
                    parent!(),
                    LocalGet(0),
                    RefEq,
                ]),
                "isNodeDescendant" => {
                    c.extend([LocalGet(1), LocalGet(0), own!("isNodeAncestor", TEST)])
                }
                "isNodeRelated" => c.extend([
                    LocalGet(0),
                    own!("getRoot", PARENT),
                    LocalGet(1),
                    own!("getRoot", PARENT),
                    RefEq,
                ]),
                _ => c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    RefEq,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(0),
                    parent!(),
                    LocalTee(a),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(a),
                    LocalGet(1),
                    parent!(),
                    RefEq,
                    I32And,
                ]),
            }
        }
        "getSharedAncestor" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalTee(a),
                own!("getLevel", "()I"),
                LocalSet(i),
                LocalGet(1),
                LocalTee(b),
                own!("getLevel", "()I"),
                LocalSet(j),
            ]);
            for (node, lhs, rhs) in [(a, i, j), (b, j, i)] {
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(lhs),
                    LocalGet(rhs),
                    I32LeS,
                    BrIf(1),
                    LocalGet(node),
                    parent!(),
                    LocalSet(node),
                    LocalGet(lhs),
                    I32Const(1),
                    I32Sub,
                    LocalSet(lhs),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(a),
                LocalGet(b),
                RefEq,
                BrIf(1),
                LocalGet(a),
                parent!(),
                LocalSet(a),
                LocalGet(b),
                parent!(),
                LocalSet(b),
                Br(0),
                End,
                End,
                LocalGet(a),
            ]);
        }
        "getSiblingCount" => c.extend([
            LocalGet(0),
            parent!(),
            LocalTee(a),
            RefIsNull,
            If(BlockType::Result(I)),
            I32Const(1),
            Else,
            LocalGet(a),
            size!(),
            End,
        ]),
        "getNextSibling" | "getPreviousSibling" => c.extend([
            LocalGet(0),
            parent!(),
            LocalTee(a),
            RefIsNull,
            If(R),
            RefNull(NULL_REF),
            Else,
            LocalGet(a),
            LocalGet(0),
            own!(
                if k == "getNextSibling" {
                    "getChildAfter"
                } else {
                    "getChildBefore"
                },
                RELATIVE
            ),
            End,
        ]),
        "getFirstLeaf" | "getLastLeaf" => c.extend([
            LocalGet(0),
            LocalSet(a),
            Block(E),
            Loop(E),
            LocalGet(a),
            call!(TREE_NODE, "isLeaf", "()Z"),
            BrIf(1),
            LocalGet(a),
            own!(
                if k == "getFirstLeaf" {
                    "getFirstChild"
                } else {
                    "getLastChild"
                },
                PARENT
            ),
            LocalSet(a),
            Br(0),
            End,
            End,
            LocalGet(a),
        ]),
        "getNextNode" | "getNextLeaf" | "getPreviousLeaf" => {
            if k == "getNextNode" {
                c.extend([
                    LocalGet(0),
                    size!(),
                    If(E),
                    LocalGet(0),
                    I32Const(0),
                    call!(TREE_NODE, "getChildAt", CHILD),
                    Return,
                    End,
                ]);
            }
            let prev = k == "getPreviousLeaf";
            c.extend([
                LocalGet(0),
                LocalSet(a),
                Block(E),
                Loop(E),
                LocalGet(a),
                own!(
                    if prev {
                        "getPreviousSibling"
                    } else {
                        "getNextSibling"
                    },
                    NEXT
                ),
                LocalTee(b),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(b),
            ]);
            if k != "getNextNode" {
                c.push(own!(
                    if prev { "getLastLeaf" } else { "getFirstLeaf" },
                    NEXT
                ));
            }
            c.extend([
                Return,
                End,
                LocalGet(a),
                parent!(),
                LocalTee(a),
                RefIsNull,
                BrIf(1),
                Br(0),
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getPreviousNode" => c.extend([
            LocalGet(0),
            own!("getPreviousSibling", NEXT),
            LocalTee(a),
            RefIsNull,
            If(R),
            LocalGet(0),
            parent!(),
            Else,
            LocalGet(a),
            own!("getLastLeaf", NEXT),
            End,
        ]),
        "getLeafCount" | "getDepth" => {
            c.extend([
                LocalGet(0),
                own!("breadthFirstEnumeration", ENUM),
                LocalSet(a),
                Block(E),
                Loop(E),
                LocalGet(a),
                has!(),
                I32Eqz,
                BrIf(1),
                LocalGet(a),
                next!(),
                LocalSet(b),
            ]);
            if k == "getLeafCount" {
                c.extend([
                    LocalGet(i),
                    LocalGet(b),
                    call!(TREE_NODE, "isLeaf", "()Z"),
                    I32Add,
                    LocalSet(i),
                ]);
            }
            c.extend([Br(0), End, End]);
            if k == "getDepth" {
                c.extend([
                    LocalGet(b),
                    own!("getLevel", "()I"),
                    LocalGet(0),
                    own!("getLevel", "()I"),
                    I32Sub,
                ]);
            } else {
                c.push(LocalGet(i));
            }
        }
        "preorderEnumeration" | "postorderEnumeration" | "breadthFirstEnumeration" => {
            let ty = match k {
                "preorderEnumeration" => PRE,
                "postorderEnumeration" => POST,
                _ => BREADTH,
            };
            alloc!(ty, FROM, a, LocalGet(0));
            c.push(LocalGet(a));
        }
        "depthFirstEnumeration" => c.extend([LocalGet(0), own!("postorderEnumeration", ENUM)]),
        "pathFromAncestorEnumeration" => {
            alloc!(ROUTE, BETWEEN, a, LocalGet(1), LocalGet(0));
            c.push(LocalGet(a));
        }
        "<init>" if n == POST => {
            put!("root", nav::NODE, LocalGet(1));
            c.extend([LocalGet(1), call!(TREE_NODE, "children", ENUM), LocalSet(a)]);
            put!("children", ENUM_TYPE, LocalGet(a));
            let ty = l.classes.load(MUTABLE_NODE)?;
            c.extend([
                Call(l.initialize(ty)),
                GlobalGet(empty_enum!()),
                LocalSet(a),
            ]);
            put!("subtree", ENUM_TYPE, LocalGet(a));
        }
        "<init>" => {
            alloc!(VECTOR, "()V", a);
            put!("pending", VECTOR_TYPE, LocalGet(a));
            if n == ROUTE {
                c.extend([LocalGet(1), RefIsNull, LocalGet(2), RefIsNull, I32Or]);
                reject!(IllegalArgumentException, "argument is null");
                c.extend([
                    LocalGet(2),
                    LocalSet(b),
                    Block(E),
                    Loop(E),
                    LocalGet(a),
                    LocalGet(b),
                    vector!("addElement", "(Ljava/lang/Object;)V"),
                    LocalGet(b),
                    LocalGet(1),
                    RefEq,
                    BrIf(1),
                    LocalGet(b),
                    parent!(),
                    LocalTee(b),
                    RefIsNull,
                    If(E),
                ]);
                let concat = call!(
                    "java/lang/String",
                    "concat",
                    "(Ljava/lang/String;)Ljava/lang/String;"
                );
                c.extend([
                    lit!("node "),
                    LocalGet(1),
                    call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                    concat,
                    lit!(" is not an ancestor of "),
                    call!(
                        "java/lang/String",
                        "concat",
                        "(Ljava/lang/String;)Ljava/lang/String;"
                    ),
                    LocalGet(2),
                    call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                    call!(
                        "java/lang/String",
                        "concat",
                        "(Ljava/lang/String;)Ljava/lang/String;"
                    ),
                    LocalSet(e),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    LocalGet(e),
                    &mut c,
                );
                c.extend([End, Br(0), End, End]);
            } else {
                alloc!(VECTOR, "()V", b);
                c.extend([
                    LocalGet(b),
                    LocalGet(1),
                    vector!("addElement", "(Ljava/lang/Object;)V"),
                    LocalGet(a),
                    LocalGet(b),
                    vector!("elements", ENUM),
                    vector!("addElement", "(Ljava/lang/Object;)V"),
                ]);
            }
        }
        "hasMoreElements" if n == POST => {
            get!("root", nav::NODE);
            c.extend([RefIsNull, I32Eqz]);
        }
        "hasMoreElements" => {
            get!("pending", VECTOR_TYPE);
            c.extend([
                LocalTee(a),
                vector!("isEmpty", "()Z"),
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            if n == ROUTE {
                c.push(I32Const(1));
            } else {
                c.extend([
                    LocalGet(a),
                    vector!(
                        if n == PRE {
                            "lastElement"
                        } else {
                            "firstElement"
                        },
                        OBJ
                    ),
                    has!(),
                ]);
            }
        }
        "nextElement" if d == OBJ => c.extend([LocalGet(0), call!(n, k, PARENT)]),
        "nextElement" if n == POST => {
            get!("subtree", ENUM_TYPE);
            c.extend([
                LocalTee(a),
                has!(),
                If(E),
                LocalGet(a),
                next!(),
                Return,
                End,
            ]);
            get!("children", ENUM_TYPE);
            c.extend([LocalTee(b), has!(), If(E)]);
            alloc!(POST, FROM, a, LocalGet(b), next!());
            put!("subtree", ENUM_TYPE, LocalGet(a));
            c.extend([LocalGet(a), next!(), Return, End]);
            get!("root", nav::NODE);
            c.push(LocalSet(a));
            put!("root", nav::NODE, RefNull(NULL_REF));
            c.push(LocalGet(a));
        }
        "nextElement" => {
            get!("pending", VECTOR_TYPE);
            c.extend([LocalTee(a), vector!("size", "()I"), LocalTee(i), I32Eqz]);
            reject!(NoSuchElementException, "No more elements");
            if n == BREADTH {
                c.extend([I32Const(0), LocalSet(i)]);
            } else {
                c.extend([LocalGet(i), I32Const(1), I32Sub, LocalSet(i)]);
            }
            c.extend([
                LocalGet(a),
                LocalGet(i),
                vector!("elementAt", "(I)Ljava/lang/Object;"),
                LocalSet(b),
            ]);
            if n == ROUTE {
                c.extend([
                    LocalGet(a),
                    LocalGet(i),
                    vector!("removeElementAt", "(I)V"),
                    LocalGet(b),
                ]);
            } else {
                c.extend([
                    LocalGet(b),
                    next!(),
                    LocalTee(e),
                    call!(TREE_NODE, "children", ENUM),
                    LocalSet(child_iter),
                ]);
                c.extend([
                    LocalGet(b),
                    has!(),
                    I32Eqz,
                    If(E),
                    LocalGet(a),
                    LocalGet(i),
                    vector!("removeElementAt", "(I)V"),
                    End,
                    LocalGet(child_iter),
                    has!(),
                    If(E),
                    LocalGet(a),
                    LocalGet(child_iter),
                    vector!("addElement", "(Ljava/lang/Object;)V"),
                    End,
                    LocalGet(e),
                ]);
            }
        }
        _ => bail!("unknown tree navigation method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
