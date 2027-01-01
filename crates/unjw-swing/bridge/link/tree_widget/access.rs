//! Each accessible child owns a TreePath. The model supplies the hierarchy,
//! while an application's current renderer supplies the visible metadata.
use super::*;
use unjw_swing::api::{
    accessible as ax,
    icon::CONTEXT,
    jlist, table_access as a,
    tree_widget::{
        access::{ACTION, ACTION_GET, INIT, NODE, POINT, ROOT, ROOT_TYPE},
        geometry::{FIND_PATH, GET_BOUNDS},
        renderer::{READ_RENDERER, RENDER, RENDERER_API},
    },
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const AWT: &str = "java/awt/Component";
const AC: &str = "javax/accessibility/AccessibleComponent";
const ROLE: &str = "javax/accessibility/AccessibleRole";
const STATE_OBJECT: &str = "javax/accessibility/AccessibleState";
const STATES: &str = "javax/accessibility/AccessibleStateSet";
const RECT: &str = "java/awt/Rectangle";
const PT: &str = "java/awt/Point";
const OBJECT: &str = "Ljava/lang/Object;";
const GET_OBJ: &str = "()Ljava/lang/Object;";
const CHILD_COUNT: &str = "(Ljava/lang/Object;)I";
const CHILD: &str = "(Ljava/lang/Object;I)Ljava/lang/Object;";
const PROP: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let tree = l.signature(d)?.params.len() as u32 + 1;
    let path = tree + 1;
    let obj = tree + 2;
    let model = tree + 3;
    let tmp = tree + 4;
    let child = tree + 5;
    let value = tree + 6;
    let parent = tree + 7;
    let count = tree + 8;
    let idx = tree + 9;
    let selected = tree + 10;
    let mut locals = vec![PAYLOAD; 8];
    locals.extend([I; 3]);
    let root = n == ROOT;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TREE_API | RENDERER_API | a::ACCESSIBLE | ACTION | AC),
                )?
                .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(n, $k, $d)
        };
    }
    macro_rules! base {
        ($t:expr) => {
            Call(l.special_call(class, &method($t, k, d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! member {
        ($t:expr,$key:expr,$id:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! write {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! alloc {
        ($t:expr,$d:expr,$id:expr) => {{
            let ty = l.allocate(class, $t)?;
            let init = l
                .construct(class, &method($t, "<init>", $d), ty, ty)?
                .context("accessible tree dependency")?;
            c.extend([l.new_object(ty), LocalTee($id)]);
            Call(init)
        }};
    }
    macro_rules! node {
        ($path:expr,$parent:expr) => {{
            let init = alloc!(NODE, INIT, value);
            if root {
                c.push(LocalGet(0));
            } else {
                read!("outer", ROOT_TYPE);
            }
            c.extend([
                LocalGet(tree),
                LocalGet($path),
                $parent,
                init,
                LocalGet(value),
            ]);
        }};
    }
    macro_rules! constant {
        ($ty:expr,$s:expr) => {{
            let id = l.classes.load($ty)?;
            let idx = super::super::sorter::enum_field(l, class, m, $ty, $s)?;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    macro_rules! ctx {
        () => {
            c.extend([
                LocalGet(0),
                own!("getCurrentAccessibleContext", ax::CONTEXT_GET),
                LocalSet(tmp),
            ])
        };
    }
    macro_rules! path_bounds {
        () => {
            c.extend([
                LocalGet(tree),
                LocalGet(path),
                call!(TREE, "getPathBounds", GET_BOUNDS),
            ])
        };
    }
    macro_rules! event {
        ($key:expr) => {{
            c.extend([LocalGet(0), lit!($key)]);
            for v in [0, 1] {
                c.extend([
                    I32Const(v),
                    Call(l.call(
                        class,
                        &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                ]);
            }
            c.push(call!(a::CTX, "firePropertyChange", PROP));
        }};
    }
    if n != TREE && k != "<init>" {
        read!("tree", TREE_TYPE);
        c.push(LocalSet(tree));
        if root {
            if matches!(
                k,
                "getAccessibleChildrenCount"
                    | "getChildTreePath"
                    | "addAccessibleSelection"
                    | "removeAccessibleSelection"
                    | "getAccessibleSelection"
                    | "getAccessibleSelectionCount"
                    | "isAccessibleChildSelected"
            ) {
                c.extend([
                    Block(E),
                    LocalGet(tree),
                    call!(TREE, "getModel", GET_TREE),
                    LocalTee(model),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(model),
                    call!(TREE_API, "getRoot", GET_OBJ),
                    LocalTee(obj),
                    RefIsNull,
                    BrIf(0),
                ]);
                let init = alloc!(PATH, "(Ljava/lang/Object;)V", path);
                c.extend([LocalGet(obj), init, End]);
            }
        } else {
            for (key, t, id) in [
                ("path", PATH_TYPE, path),
                ("obj", OBJECT, obj),
                ("treeModel", TREE_MODEL, model),
            ] {
                read!(key, t);
                c.push(LocalSet(id));
            }
        }
    }
    match k {
        "getAccessibleContext" if n == TREE => {
            let cache = slot(l, class, m, COMPONENT, "accessibleContext", CONTEXT)?;
            field(class, cache, 0, &mut c);
            c.extend([LocalTee(tmp), RefIsNull, If(E)]);
            let init = alloc!(ROOT, ADAPTER_CTOR, tmp);
            c.extend([
                LocalGet(0),
                init,
                LocalGet(0),
                cast(class),
                LocalGet(tmp),
                store(class, cache),
                End,
                LocalGet(tmp),
            ]);
        }
        "<init>" if root => {
            let base = l.classes.load(ax::BASE_CONTEXT)?;
            let init = l
                .construct(
                    class,
                    &method(ax::BASE_CONTEXT, k, "(Ljavax/swing/JComponent;)V"),
                    base,
                    class,
                )?
                .context("tree context")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            write!("tree", TREE_TYPE, 1);
            c.extend([
                LocalGet(1),
                call!(TREE, "getModel", GET_TREE),
                LocalTee(model),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(model),
                LocalGet(0),
                call!(TREE_API, "addTreeModelListener", MODEL_LISTEN),
                End,
                LocalGet(1),
                LocalGet(0),
                call!(
                    TREE,
                    "addTreeExpansionListener",
                    "(Ljavax/swing/event/TreeExpansionListener;)V"
                ),
                LocalGet(1),
                LocalGet(0),
                call!(TREE, "addTreeSelectionListener", LISTEN),
            ]);
        }
        "<init>" => {
            write!("outer", ROOT_TYPE, 1);
            write!("tree", TREE_TYPE, 2);
            write!("path", PATH_TYPE, 3);
            write!("parent", a::ACCESS_TYPE, 4);
            c.extend([
                LocalGet(2),
                call!(TREE, "getModel", GET_TREE),
                LocalSet(model),
                LocalGet(3),
                call!(PATH, "getLastPathComponent", GET_OBJ),
                LocalSet(obj),
            ]);
            write!("treeModel", TREE_MODEL, model);
            write!("obj", OBJECT, obj);
            c.extend([
                LocalGet(model),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(model),
                LocalGet(obj),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                LocalSet(idx),
            ]);
            write!("isLeaf", "Z", idx);
            c.push(End);
        }
        "valueChanged" => event!("AccessibleSelection"),
        "treeNodesChanged"
        | "treeNodesRemoved"
        | "treeNodesInserted"
        | "treeStructureChanged"
        | "fireVisibleDataPropertyChange" => event!("AccessibleVisibleData"),
        "treeCollapsed" | "treeExpanded" => {
            event!("AccessibleVisibleData");
            c.extend([
                LocalGet(1),
                call!(EXPAND, "getPath", GET_PATH),
                LocalTee(path),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            node!(path, RefNull(NULL_REF));
            c.push(LocalSet(child));
            let init = alloc!(
                "java/beans/PropertyChangeEvent",
                "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                tmp
            );
            c.extend([LocalGet(child), lit!("AccessibleState")]);
            for expanded in [k == "treeCollapsed", k == "treeExpanded"] {
                constant!(
                    STATE_OBJECT,
                    if expanded { "EXPANDED" } else { "COLLAPSED" }
                );
            }
            c.extend([
                init,
                LocalGet(0),
                lit!("AccessibleState"),
                RefNull(NULL_REF),
                LocalGet(tmp),
                call!(a::CTX, "firePropertyChange", PROP),
                End,
            ]);
        }
        "fireActiveDescendantPropertyChange" => {
            c.extend([
                LocalGet(1),
                LocalGet(2),
                RefEq,
                If(E),
                Return,
                End,
                LocalGet(0),
                lit!("AccessibleActiveDescendant"),
            ]);
            for id in [1, 2] {
                c.extend([
                    LocalGet(id),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                ]);
                node!(id, LocalGet(tree));
                c.push(End);
            }
            c.push(call!(a::CTX, "firePropertyChange", PROP));
        }
        "getAccessibleRole" if root => constant!(ROLE, "TREE"),
        "getAccessibleChildrenCount" => {
            c.extend([
                LocalGet(obj),
                RefIsNull,
                LocalGet(model),
                RefIsNull,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            if root {
                c.extend([
                    LocalGet(tree),
                    call!(TREE, "isRootVisible", "()Z"),
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(model),
                LocalGet(obj),
                call!(TREE_API, "getChildCount", CHILD_COUNT),
            ]);
        }
        "getChildTreePath" => {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                LocalGet(1),
                LocalGet(0),
                own!("getAccessibleChildrenCount", "()I"),
                I32GeS,
                I32Or,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            if root {
                c.extend([
                    LocalGet(tree),
                    call!(TREE, "isRootVisible", "()Z"),
                    If(E),
                    LocalGet(path),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(model),
                LocalGet(obj),
                LocalGet(1),
                call!(TREE_API, "getChild", CHILD),
                LocalTee(child),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(path),
                LocalGet(child),
                call!(PATH, "pathByAddingChild", FROM_NODE),
            ]);
        }
        "getAccessibleChild" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                own!("getChildTreePath", AT),
                LocalTee(child),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            node!(child, LocalGet(if root { tree } else { 0 }));
        }
        "getAccessibleAt" if root => {
            nonnull(1, l, &mut c);
            c.push(LocalGet(tree));
            member!(PT, "x", 1);
            member!(PT, "y", 1);
            c.extend([
                call!(TREE, "getClosestPathForLocation", FIND_PATH),
                LocalTee(child),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            node!(child, RefNull(NULL_REF));
        }
        "getAccessibleIndexInParent" if root => c.extend([LocalGet(0), base!(ax::BASE_CONTEXT)]),
        "getAccessibleIndexInParent" => {
            c.extend([
                LocalGet(path),
                call!(PATH, "getParentPath", GET_PATH),
                LocalTee(parent),
                RefIsNull,
                LocalGet(model),
                RefIsNull,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(model),
                LocalGet(parent),
                call!(PATH, "getLastPathComponent", GET_OBJ),
                LocalGet(obj),
                call!(
                    TREE_API,
                    "getIndexOfChild",
                    "(Ljava/lang/Object;Ljava/lang/Object;)I"
                ),
            ]);
        }
        "getAccessibleParent" => {
            read!("parent", a::ACCESS_TYPE);
            c.extend([
                LocalTee(parent),
                RefIsNull,
                If(E),
                LocalGet(path),
                call!(PATH, "getParentPath", GET_PATH),
                LocalTee(tmp),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(tree),
                Else,
            ]);
            node!(tmp, RefNull(NULL_REF));
            c.extend([End, LocalSet(parent)]);
            write!("parent", a::ACCESS_TYPE, parent);
            c.extend([
                LocalGet(0),
                LocalGet(parent),
                call!(
                    a::CTX,
                    "setAccessibleParent",
                    "(Ljavax/accessibility/Accessible;)V"
                ),
                End,
                LocalGet(parent),
            ]);
        }
        "getAccessibleSelection" if d == a::GET_SEL => {
            if !root {
                read!("isLeaf", "Z");
                c.push(If(E));
                ctx!();
                c.extend([
                    LocalGet(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(tmp),
                    call!(a::CTX, k, d),
                    Return,
                    End,
                    End,
                ]);
            }
            c.push(LocalGet(0));
        }
        "addAccessibleSelection" | "removeAccessibleSelection" | "isAccessibleChildSelected" => {
            if root {
                c.extend([
                    LocalGet(1),
                    I32Eqz,
                    If(E),
                    LocalGet(path),
                    LocalSet(child),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    own!("getChildTreePath", AT),
                    LocalSet(child),
                ]);
            }
            c.extend([LocalGet(child), RefIsNull, If(E)]);
            if k.starts_with("is") {
                c.push(I32Const(0));
            }
            c.extend([Return, End, LocalGet(tree), LocalGet(child)]);
            c.push(match k {
                "addAccessibleSelection" => call!(TREE, "addSelectionPath", PATH_ARG),
                "removeAccessibleSelection" => call!(TREE, "removeSelectionPath", PATH_ARG),
                _ => call!(TREE, "isPathSelected", CHECK),
            });
        }
        "getAccessibleSelectionCount"
        | "getAccessibleSelection"
        | "selectAllAccessibleSelection"
        | "clearAccessibleSelection" => {
            if root {
                c.push(I32Const(1));
            } else {
                c.extend([LocalGet(0), own!("getAccessibleChildrenCount", "()I")]);
            }
            c.extend([
                LocalSet(count),
                Block(E),
                Loop(E),
                LocalGet(idx),
                LocalGet(count),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(idx),
            ]);
            if k == "clearAccessibleSelection" || k == "selectAllAccessibleSelection" {
                c.push(own!(
                    if k == "clearAccessibleSelection" {
                        "removeAccessibleSelection"
                    } else {
                        "addAccessibleSelection"
                    },
                    "(I)V"
                ));
            } else {
                c.extend([own!("isAccessibleChildSelected", "(I)Z"), If(E)]);
                if k == "getAccessibleSelection" {
                    c.extend([LocalGet(selected), LocalGet(1), I32Eq, If(E)]);
                    if root {
                        node!(path, LocalGet(tree));
                    } else {
                        c.extend([
                            LocalGet(0),
                            LocalGet(idx),
                            own!("getAccessibleChild", a::CHILD),
                        ]);
                    }
                    c.extend([Return, End]);
                }
                c.extend([
                    LocalGet(selected),
                    I32Const(1),
                    I32Add,
                    LocalSet(selected),
                    End,
                ]);
            }
            c.extend([
                LocalGet(idx),
                I32Const(1),
                I32Add,
                LocalSet(idx),
                Br(0),
                End,
                End,
            ]);
            if k == "getAccessibleSelectionCount" {
                c.push(LocalGet(selected));
            } else if k == "getAccessibleSelection" {
                c.push(RefNull(NULL_REF));
            }
        }
        "getAccessibleContext" | "getAccessibleComponent" | "getAccessibleAction" => {
            c.push(LocalGet(0))
        }
        "getCurrentComponent" => {
            c.extend([
                Block(E),
                LocalGet(tree),
                LocalGet(path),
                call!(TREE, "isVisible", CHECK),
                I32Eqz,
                BrIf(0),
                LocalGet(tree),
                call!(TREE, "getCellRenderer", READ_RENDERER),
                LocalTee(tmp),
                RefIsNull,
                BrIf(0),
                LocalGet(tmp),
                LocalGet(tree),
                LocalGet(obj),
                LocalGet(tree),
                LocalGet(path),
                call!(TREE, "isPathSelected", CHECK),
                LocalGet(tree),
                LocalGet(path),
                call!(TREE, "isExpanded", CHECK),
            ]);
            read!("isLeaf", "Z");
            c.extend([
                LocalGet(tree),
                LocalGet(path),
                call!(TREE, "getRowForPath", ROW),
                I32Const(0),
                call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getCurrentAccessibleContext" => {
            c.extend([
                LocalGet(0),
                own!("getCurrentComponent", a::GET_AWT),
                LocalTee(tmp),
            ]);
            let ty = l.classes.load(a::ACCESSIBLE)?;
            l.type_test(ty, &mut c);
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                LocalGet(tmp),
                call!(a::ACCESSIBLE, "getAccessibleContext", ax::CONTEXT_GET),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "getAccessibleActionCount" | "getAccessibleActionDescription" | "doAccessibleAction" => {
            ctx!();
            c.extend([
                LocalGet(tmp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(tmp),
                call!(a::CTX, "getAccessibleAction", ACTION_GET),
                LocalTee(child),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(child),
                call!(ACTION, "getAccessibleActionCount", "()I"),
                LocalSet(count),
                End,
                End,
                LocalGet(count),
            ]);
            read!("isLeaf", "Z");
            c.extend([I32Eqz, I32Add]);
            if k != "getAccessibleActionCount" {
                c.extend([
                    LocalSet(count),
                    Block(E),
                    LocalGet(1),
                    I32Const(0),
                    I32LtS,
                    BrIf(0),
                    LocalGet(1),
                    LocalGet(count),
                    I32GeS,
                    BrIf(0),
                    LocalGet(1),
                    I32Eqz,
                    If(E),
                ]);
                if k == "doAccessibleAction" {
                    c.extend([
                        LocalGet(tree),
                        LocalGet(path),
                        call!(TREE, "isExpanded", CHECK),
                        If(E),
                        LocalGet(tree),
                        LocalGet(path),
                        call!(TREE, "collapsePath", PATH_ARG),
                        Else,
                        LocalGet(tree),
                        LocalGet(path),
                        call!(TREE, "expandPath", PATH_ARG),
                        End,
                        I32Const(1),
                    ]);
                } else {
                    c.push(lit!("toggleexpand"));
                }
                c.extend([
                    Return,
                    End,
                    LocalGet(child),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(child),
                    LocalGet(1),
                    I32Const(1),
                    I32Sub,
                    call!(ACTION, k, d),
                    Return,
                    End,
                    if d.ends_with('Z') {
                        I32Const(0)
                    } else {
                        RefNull(NULL_REF)
                    },
                ]);
            }
        }
        "getAccessibleStateSet" => {
            ctx!();
            c.extend([LocalGet(tmp), RefIsNull, If(E)]);
            let init = alloc!(STATES, "()V", child);
            c.extend([
                init,
                Else,
                LocalGet(tmp),
                call!(a::CTX, k, d),
                LocalSet(child),
                End,
            ]);
            for state in [
                "SHOWING",
                "VISIBLE",
                "SELECTED",
                "ACTIVE",
                "EXPANDABLE",
                "EXPANDED",
                "COLLAPSED",
                "EDITABLE",
            ] {
                match state {
                    "SHOWING" | "VISIBLE" => c.extend([
                        LocalGet(0),
                        own!(
                            if state == "SHOWING" {
                                "isShowing"
                            } else {
                                "isVisible"
                            },
                            "()Z"
                        ),
                    ]),
                    "SELECTED" => c.extend([
                        LocalGet(tree),
                        LocalGet(path),
                        call!(TREE, "isPathSelected", CHECK),
                    ]),
                    "ACTIVE" => c.extend([
                        LocalGet(path),
                        LocalGet(tree),
                        call!(TREE, "getLeadSelectionPath", GET_PATH),
                        RefEq,
                    ]),
                    "EXPANDABLE" => {
                        read!("isLeaf", "Z");
                        c.push(I32Eqz);
                    }
                    "EXPANDED" | "COLLAPSED" => {
                        c.extend([
                            LocalGet(tree),
                            LocalGet(path),
                            call!(TREE, "isExpanded", CHECK),
                        ]);
                        if state == "COLLAPSED" {
                            c.push(I32Eqz);
                        }
                    }
                    _ => c.extend([LocalGet(tree), call!(TREE, "isEditable", "()Z")]),
                }
                c.extend([If(E), LocalGet(child)]);
                constant!(STATE_OBJECT, state);
                c.extend([
                    call!(STATES, "add", "(Ljavax/accessibility/AccessibleState;)Z"),
                    Drop,
                ]);
                if matches!(state, "SHOWING" | "VISIBLE") {
                    c.extend([Else, LocalGet(child)]);
                    constant!(STATE_OBJECT, state);
                    c.extend([
                        call!(STATES, "remove", "(Ljavax/accessibility/AccessibleState;)Z"),
                        Drop,
                    ]);
                }
                c.push(End);
            }
            c.push(LocalGet(child));
        }
        "isVisible" => {
            path_bounds!();
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(tree),
                call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                LocalGet(tmp),
                call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"),
            ]);
        }
        "isShowing" => c.extend([
            LocalGet(tree),
            call!(AWT, "isShowing", "()Z"),
            If(BlockType::Result(I)),
            LocalGet(0),
            own!("isVisible", "()Z"),
            Else,
            I32Const(0),
            End,
        ]),
        "setVisible" | "setLocation" => {}
        "getBounds" | "getLocation" | "getLocationInJTree" | "getLocationOnScreen" | "getSize" => {
            if matches!(k, "getLocation" | "getSize") {
                c.extend([LocalGet(0), own!("getBounds", "()Ljava/awt/Rectangle;")]);
            } else {
                path_bounds!();
            }
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            if k == "getBounds" {
                let node = l.classes.load(NODE)?;
                c.extend([
                    LocalGet(0),
                    own!("getAccessibleParent", a::GET_ACCESS),
                    LocalTee(parent),
                    RefTestNonNull(HeapType::Concrete(node)),
                    If(E),
                    LocalGet(parent),
                    own!("getLocationInJTree", POINT),
                    LocalTee(child),
                    RefIsNull,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(tmp),
                ]);
                for axis in ["x", "y"] {
                    c.push(I32Const(0));
                    member!(PT, axis, child);
                    c.push(I32Sub);
                }
                c.extend([call!(RECT, "translate", "(II)V"), End, LocalGet(tmp)]);
            } else if k == "getSize" {
                c.extend([LocalGet(tmp), call!(RECT, "getSize", d)]);
            } else {
                c.extend([
                    LocalGet(tmp),
                    call!(RECT, "getLocation", POINT),
                    LocalSet(value),
                ]);
                if k == "getLocationOnScreen" {
                    c.extend([
                        LocalGet(tree),
                        call!(AWT, "getLocationOnScreen", POINT),
                        LocalSet(parent),
                        LocalGet(value),
                    ]);
                    member!(PT, "x", parent);
                    member!(PT, "y", parent);
                    c.push(call!(PT, "translate", "(II)V"));
                }
                c.push(LocalGet(value));
            }
        }
        _ if jlist::DELEGATED.contains(&(k, d)) => {
            ctx!();
            c.extend([LocalGet(tmp), RefIsNull, I32Eqz, If(E), LocalGet(tmp)]);
            c.extend((1..tree).map(LocalGet));
            c.push(call!(a::CTX, k, d));
            if k == "getAccessibleName" {
                c.extend([
                    LocalTee(child),
                    RefIsNull,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(child),
                    call!("java/lang/String", "length", "()I"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(child),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            c.extend([Return, End]);
            match k {
                "getAccessibleRole" => constant!(ROLE, "UNKNOWN"),
                "getAccessibleName" => c.extend([
                    LocalGet(0),
                    base!(a::CTX),
                    LocalTee(tmp),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(tree),
                    lit!("AccessibleName"),
                    call!(COMPONENT, "getClientProperty", GET),
                    Else,
                    LocalGet(tmp),
                    End,
                ]),
                "getLocale" => c.extend([LocalGet(tree), call!(AWT, k, d)]),
                "getAccessibleText" | "getAccessibleValue" => c.push(RefNull(NULL_REF)),
                _ => {
                    c.extend((0..tree).map(LocalGet));
                    c.push(base!(a::CTX));
                }
            }
        }
        _ => {
            ctx!();
            c.push(LocalGet(tmp));
            let ty = l.classes.load(AC)?;
            l.type_test(ty, &mut c);
            c.extend([If(E), LocalGet(tmp)]);
            c.extend((1..tree).map(LocalGet));
            c.extend([call!(AC, k, d), Return, End]);
            if k == "getAccessibleAt" {
                c.push(RefNull(NULL_REF));
            } else {
                c.extend([
                    LocalGet(0),
                    own!("getCurrentComponent", a::GET_AWT),
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(tmp),
                ]);
                c.extend((1..tree).map(LocalGet));
                c.extend([call!(AWT, k, d), Return, End]);
                if d.ends_with('Z') {
                    c.push(I32Const(0));
                } else if !d.ends_with('V') {
                    c.push(RefNull(NULL_REF));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
