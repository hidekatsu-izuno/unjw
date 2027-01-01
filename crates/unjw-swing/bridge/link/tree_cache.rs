//! TreeModel nodes, TreePath equality, dimensions, selection and listener
//! arguments stay in the guest. The expansion set survives parent collapse.
use super::*;
use unjw_swing::api::{
    events::PATHS_TYPE,
    path::PATH_TYPE,
    tree_cache::{
        BOUNDS, CACHE, CLOSEST, DIM_TYPE, DIMENSIONS, ENUM, FIXED, GEOMETRY, GET_DIM, MEASURE,
        MODEL_TYPE, VARIABLE, VECTOR,
    },
    tree_selection::{CONTRACT, GET_PATH},
    tree_widget::{AT, CHECK, PATH_ARG, ROW, SELECTION_TYPE, SET_STATE, TREE_API},
};
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const V: &str = "java/util/Vector";
const RECT: &str = "java/awt/Rectangle";
const VOID: &str = "()V";
const OBJ: &str = "()Ljava/lang/Object;";
const BOOL: &str = "(Ljava/lang/Object;)Z";
const AT_INDEX: &str = "(I)Ljava/lang/Object;";
const ADD_CHILD: &str = "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;";
const MAPPER: &str = "(Ljavax/swing/tree/RowMapper;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$key:expr,$ty:expr) => {
            l.virtual_call(
                class,
                &method($t, $key, $ty),
                matches!($t, TREE_API | CONTRACT | "java/util/Enumeration"),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$ty:expr) => {
            Call(vf!($t, $key, $ty))
        };
    }
    macro_rules! own {
        ($key:expr,$ty:expr) => {
            call!(CACHE, $key, $ty)
        };
    }
    macro_rules! private {
        ($key:expr,$ty:expr) => {
            Call(l.special_call(class, &method(n, $key, $ty), false)?.0)
        };
    }
    macro_rules! get {
        ($owner:expr,$key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, $owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! set {
        ($owner:expr,$key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, $owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! rows {
        () => {
            get!(n, "visible", VECTOR)
        };
    }
    macro_rules! expanded {
        () => {
            get!(n, "expanded", VECTOR)
        };
    }
    macro_rules! bounds {
        () => {
            get!(n, "bounds", VECTOR)
        };
    }
    macro_rules! root {
        () => {
            get!(n, "root", PATH_TYPE)
        };
    }
    macro_rules! model {
        () => {
            get!(CACHE, "treeModel", MODEL_TYPE)
        };
    }
    macro_rules! select {
        () => {
            get!(CACHE, "treeSelectionModel", SELECTION_TYPE)
        };
    }
    macro_rules! new{($t:expr,$ty:expr,$idx:expr $(,$v:expr)*)=>{{
    let id=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$ty),id,id)?.context("tree layout cache")?;
    c.extend([l.new_object(id),LocalTee($idx),$($v,)*Call(init)]);
 }}}
    macro_rules! rect {
        ($idx:expr,$key:expr) => {{
            let id = l.classes.load(RECT)?;
            field(id, read_slot(l, class, m, RECT, $key, "I")?, $idx, &mut c)
        }};
    }
    macro_rules! refresh {
        () => {
            c.extend([LocalGet(0), private!("refreshRows", VOID)])
        };
    }
    macro_rules! after_change {
        () => {{
            if n != CACHE {
                refresh!();
            }
        }};
    }
    macro_rules! clear {
        () => {{
            expanded!();
            c.push(call!(V, "clear", VOID));
            set!(n, "root", PATH_TYPE, RefNull(NULL_REF));
        }};
    }
    macro_rules! reset {
        () => {{
            select!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            select!();
            c.extend([call!(CONTRACT, "resetRowSelection", VOID), End]);
        }};
    }
    macro_rules! reject_invisible {
        ($ret:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                private!("isVisiblePath", CHECK),
                I32Eqz,
                If(E),
                $ret,
                Return,
                End,
            ])
        };
    }
    match k {
        "<init>" => {
            if matches!(n, FIXED | VARIABLE) {
                let base = l.classes.load(CACHE)?;
                let init = l
                    .construct(class, &method(CACHE, k, VOID), base, class)?
                    .context("layout cache superclass")?;
                c.extend([LocalGet(0), Call(init)]);
                locals.push(PAYLOAD);
                for key in ["visible", "expanded", "bounds"] {
                    new!(V, VOID, 1);
                    set!(n, key, VECTOR, LocalGet(1));
                }
                if n == FIXED {
                    c.extend([LocalGet(0), I32Const(1), own!("setRowHeight", "(I)V")]);
                }
            }
        }
        "getModel" => model!(),
        "setModel" => {
            set!(CACHE, "treeModel", MODEL_TYPE, LocalGet(1));
            if n != CACHE {
                clear!();
                refresh!();
            }
        }
        "getNodeDimensions" if d == GET_DIM => get!(CACHE, "nodeDimensions", DIM_TYPE),
        "getNodeDimensions" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                own!(k, GET_DIM),
                LocalTee(6),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(6),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(DIMENSIONS, k, MEASURE),
            ]);
        }
        "setNodeDimensions" => {
            set!(CACHE, "nodeDimensions", DIM_TYPE, LocalGet(1));
            if n == VARIABLE {
                c.extend([LocalGet(0), own!("invalidateSizes", VOID)]);
            }
        }
        "isRootVisible" => get!(CACHE, "rootVisible", "Z"),
        "setRootVisible" => {
            c.extend([
                LocalGet(0),
                own!("isRootVisible", "()Z"),
                LocalGet(1),
                I32Eq,
                If(E),
                Return,
                End,
            ]);
            if n == VARIABLE {
                select!();
                c.extend([RefIsNull, I32Eqz, LocalGet(1), I32Eqz, I32And]);
                root!();
                c.extend([RefIsNull, I32Eqz, I32And, If(E)]);
                select!();
                root!();
                c.extend([call!(CONTRACT, "removeSelectionPath", PATH_ARG), End]);
            }
            set!(CACHE, "rootVisible", "Z", LocalGet(1));
            after_change!();
        }
        "getRowHeight" => get!(CACHE, "rowHeight", "I"),
        "isFixedRowHeight" => {
            get!(CACHE, "rowHeight", "I");
            c.extend([I32Const(0), I32GtS]);
        }
        "setRowHeight" => {
            if n == FIXED {
                c.extend([LocalGet(1), I32Const(0), I32LeS, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(
                        l.string_literal(
                            &"FixedHeightLayoutCache only supports row heights greater than 0"
                                .encode_utf16()
                                .collect::<Vec<_>>(),
                        )
                        .1,
                    ),
                    &mut c,
                );
                c.push(End);
            }
            set!(CACHE, "rowHeight", "I", LocalGet(1));
            if n == VARIABLE {
                c.extend([LocalGet(0), own!("invalidateSizes", VOID)]);
            }
        }
        "getSelectionModel" => select!(),
        "setSelectionModel" => {
            select!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            select!();
            c.extend([
                RefNull(NULL_REF),
                call!(CONTRACT, "setRowMapper", MAPPER),
                End,
            ]);
            set!(CACHE, "treeSelectionModel", SELECTION_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(CONTRACT, "setRowMapper", MAPPER),
                End,
            ]);
        }
        "getRowsForPaths" => {
            let ints = l.classes.load("[I")?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                cast(l.classes.load(PATHS_TYPE)?),
                ArrayLen,
                l.new_array(ints),
                LocalTee(2),
                I32Const(0),
                RefFunc(vf!(CACHE, "getRowForPath", ROW)),
                Call(l.import(Import::SwingTreeMap)),
                LocalGet(2),
            ]);
        }
        "refreshRows" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            rows!();
            c.push(call!(V, "clear", VOID));
            bounds!();
            c.push(call!(V, "clear", VOID));
            model!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            model!();
            c.extend([
                call!(TREE_API, "getRoot", OBJ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            root!();
            c.extend([RefIsNull, If(E)]);
            new!(PATH, "(Ljava/lang/Object;)V", 2, LocalGet(1));
            set!(n, "root", PATH_TYPE, LocalGet(2));
            model!();
            c.extend([LocalGet(1), call!(TREE_API, "isLeaf", BOOL), I32Eqz, If(E)]);
            expanded!();
            c.extend([
                LocalGet(2),
                call!(V, "add", BOOL),
                Drop,
                End,
                End,
                LocalGet(0),
            ]);
            root!();
            c.extend([private!("appendPath", PATH_ARG), Else]);
            clear!();
            c.extend([End, End]);
            if n == VARIABLE {
                c.extend([LocalGet(0), own!("invalidateSizes", VOID)]);
            }
            reset!();
        }
        "appendPath" => {
            locals.extend([PAYLOAD, INT, INT]);
            c.extend([LocalGet(0), own!("isRootVisible", "()Z"), LocalGet(1)]);
            root!();
            c.extend([RefEq, I32Eqz, I32Or, If(E)]);
            rows!();
            c.extend([LocalGet(1), call!(V, "add", BOOL), Drop, End]);
            expanded!();
            c.extend([
                LocalGet(1),
                call!(V, "contains", BOOL),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalSet(2),
            ]);
            model!();
            c.extend([
                LocalGet(2),
                call!(TREE_API, "getChildCount", "(Ljava/lang/Object;)I"),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(3),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(1),
            ]);
            model!();
            c.extend([
                LocalGet(2),
                LocalGet(4),
                call!(
                    TREE_API,
                    "getChild",
                    "(Ljava/lang/Object;I)Ljava/lang/Object;"
                ),
                call!(PATH, "pathByAddingChild", ADD_CHILD),
                private!("appendPath", PATH_ARG),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "getRowCount" => {
            rows!();
            c.push(call!(V, "size", "()I"));
        }
        "getPathForRow" => {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                LocalGet(1),
                LocalGet(0),
                own!("getRowCount", "()I"),
                I32GeS,
                I32Or,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            rows!();
            c.extend([LocalGet(1), call!(V, "elementAt", AT_INDEX)]);
        }
        "getRowForPath" => {
            rows!();
            c.extend([LocalGet(1), call!(V, "indexOf", "(Ljava/lang/Object;)I")]);
        }
        "isVisiblePath" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
            ]);
            root!();
            c.extend([call!(PATH, "equals", BOOL), If(E), I32Const(1), Return, End]);
            rows!();
            c.extend([LocalGet(1), call!(V, "contains", BOOL)]);
        }
        "isExpanded" | "getExpandedState" => {
            reject_invisible!(I32Const(0));
            expanded!();
            c.extend([LocalGet(1), call!(V, "contains", BOOL)]);
        }
        "setExpandedState" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
            root!();
            c.extend([RefIsNull, If(E), Return, End]);
            // Validate the complete parent chain before changing the saved expansion set.
            c.extend([
                LocalGet(1),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(PATH, "getParentPath", GET_PATH),
                RefIsNull,
                BrIf(1),
            ]);
            model!();
            c.extend([
                LocalGet(3),
                call!(PATH, "getParentPath", GET_PATH),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalGet(3),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(
                    TREE_API,
                    "getIndexOfChild",
                    "(Ljava/lang/Object;Ljava/lang/Object;)I"
                ),
                I32Const(0),
                I32LtS,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(PATH, "getParentPath", GET_PATH),
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(3),
            ]);
            root!();
            c.extend([call!(PATH, "equals", BOOL), I32Eqz, If(E), Return, End]);
            c.extend([LocalGet(2), I32Eqz, If(E)]);
            expanded!();
            c.extend([LocalGet(1), call!(V, "removeElement", BOOL), Drop, End]);
            if n == FIXED {
                c.extend([LocalGet(2), I32Eqz, If(E)]);
                refresh!();
                c.extend([Return, End]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(1),
                RefIsNull,
                BrIf(1),
                LocalGet(2),
            ]);
            model!();
            c.extend([
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", BOOL),
                I32Eqz,
                I32And,
                If(E),
            ]);
            expanded!();
            c.extend([LocalGet(1), call!(V, "contains", BOOL), I32Eqz, If(E)]);
            expanded!();
            c.extend([
                LocalGet(1),
                call!(V, "add", BOOL),
                Drop,
                End,
                End,
                LocalGet(1),
                call!(PATH, "getParentPath", GET_PATH),
                LocalSet(1),
                I32Const(1),
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            refresh!();
        }
        "getVisibleChildCount" | "getVisiblePathsFrom" => {
            let count = k == "getVisibleChildCount";
            reject_invisible!(if count {
                I32Const(0)
            } else {
                RefNull(NULL_REF)
            });
            locals.extend([INT, INT, PAYLOAD, PAYLOAD]);
            if !count {
                new!(V, VOID, 5);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                own!("getRowForPath", ROW),
                LocalSet(2),
            ]);
            if count {
                c.extend([LocalGet(2), I32Const(1), I32Add, LocalSet(2)]);
            } else {
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    LocalGet(5),
                    LocalGet(1),
                    call!(V, "add", BOOL),
                    Drop,
                    I32Const(0),
                    LocalSet(2),
                    End,
                ]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(0),
                own!("getRowCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                own!("getPathForRow", AT),
                LocalSet(4),
            ]);
            if count {
                c.extend([
                    LocalGet(1),
                    LocalGet(4),
                    call!(PATH, "isDescendant", CHECK),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                ]);
            } else {
                c.extend([LocalGet(5), LocalGet(4), call!(V, "add", BOOL), Drop]);
            }
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            if count {
                c.push(LocalGet(3));
            } else {
                c.extend([
                    LocalGet(5),
                    call!(V, "elements", "()Ljava/util/Enumeration;"),
                ]);
            }
        }
        "prune" => {
            locals.extend([INT, PAYLOAD]);
            expanded!();
            c.extend([
                call!(V, "size", "()I"),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(3),
            ]);
            expanded!();
            c.extend([
                LocalGet(3),
                call!(V, "elementAt", AT_INDEX),
                LocalSet(4),
                LocalGet(1),
                LocalGet(4),
                call!(PATH, "isDescendant", CHECK),
                LocalGet(2),
                LocalGet(1),
                LocalGet(4),
                call!(PATH, "equals", BOOL),
                I32Eqz,
                I32Or,
                I32And,
                If(E),
            ]);
            expanded!();
            c.extend([
                LocalGet(3),
                call!(V, "removeElementAt", "(I)V"),
                End,
                Br(0),
                End,
                End,
            ]);
        }
        "treeStructureChanged" | "treeNodesChanged" | "treeNodesInserted" | "treeNodesRemoved" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(TREE_EVENT, "getTreePath", GET_PATH),
                LocalSet(2),
            ]);
            if k == "treeStructureChanged" {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(BlockType::Result(INT)),
                    I32Const(1),
                    Else,
                    LocalGet(2),
                    call!(PATH, "getPathCount", "()I"),
                    I32Const(1),
                    I32LeS,
                    End,
                    If(E),
                ]);
                clear!();
                select!();
                c.extend([RefIsNull, I32Eqz, If(E)]);
                select!();
                c.extend([
                    call!(CONTRACT, "clearSelection", VOID),
                    End,
                    Else,
                    LocalGet(0),
                    LocalGet(2),
                    I32Const(0),
                    private!("prune", SET_STATE),
                    End,
                ]);
            } else if k == "treeNodesRemoved" {
                let arr = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    call!(TREE_EVENT, "getChildren", "()[Ljava/lang/Object;"),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    Block(E),
                    Loop(E),
                    LocalGet(4),
                    LocalGet(3),
                    cast(arr),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(3),
                    cast(arr),
                    LocalGet(4),
                    ArrayGet(arr),
                    call!(PATH, "pathByAddingChild", ADD_CHILD),
                    I32Const(1),
                    private!("prune", SET_STATE),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                    End,
                ]);
                model!();
                c.extend([
                    LocalGet(2),
                    call!(PATH, "getLastPathComponent", OBJ),
                    call!(TREE_API, "isLeaf", BOOL),
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    I32Const(1),
                    private!("prune", SET_STATE),
                    End,
                    End,
                ]);
            }
            refresh!();
        }
        "measureRow" => {
            locals.extend([PAYLOAD, INT, INT, INT]);
            new!(RECT, VOID, 4);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalGet(2),
                LocalGet(1),
                call!(PATH, "getPathCount", "()I"),
                I32Const(1),
                I32Sub,
            ]);
            expanded!();
            c.extend([
                LocalGet(1),
                call!(V, "contains", BOOL),
                LocalGet(4),
                own!("getNodeDimensions", MEASURE),
                LocalTee(4),
                RefIsNull,
                If(E),
            ]);
            if n == FIXED {
                c.extend([RefNull(NULL_REF), Return]);
            }
            c.push(Else);
            if n == VARIABLE {
                rect!(4, "height");
                c.push(If(E));
            }
            for (name, i) in [("x", 5), ("width", 6), ("height", 7)] {
                rect!(4, name);
                c.push(LocalSet(i));
            }
            if n == VARIABLE {
                c.push(End);
            }
            c.extend([
                End,
                LocalGet(0),
                own!("isFixedRowHeight", "()Z"),
                If(E),
                LocalGet(0),
                own!("getRowHeight", "()I"),
                LocalSet(7),
                LocalGet(2),
                LocalGet(7),
                I32Mul,
                LocalSet(3),
            ]);
            if n == VARIABLE {
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    I32Const(-1),
                    LocalSet(3),
                    End,
                ]);
            }
            c.push(End);
            new!(
                RECT,
                "(IIII)V",
                4,
                LocalGet(5),
                LocalGet(3),
                LocalGet(6),
                LocalGet(7)
            );
            c.push(LocalGet(4));
        }
        "invalidateSizes" | "invalidatePathBounds" => {
            if n == VARIABLE {
                if k == "invalidateSizes" {
                    locals.push(PAYLOAD);
                } else {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        private!("isVisiblePath", CHECK),
                        I32Eqz,
                        If(E),
                        Return,
                        End,
                    ]);
                }
                locals.extend([INT, INT, PAYLOAD, PAYLOAD]);
                // Reuse unaffected measurements, recomputing y origins following a changed row.
                if k == "invalidateSizes" {
                    bounds!();
                    c.push(call!(V, "clear", VOID));
                }
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(0),
                    own!("getRowCount", "()I"),
                    I32GeS,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(2),
                    own!("getPathForRow", AT),
                    LocalSet(4),
                ]);
                if k == "invalidatePathBounds" {
                    c.extend([LocalGet(4), LocalGet(1), call!(PATH, "equals", BOOL), If(E)]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(2),
                    LocalGet(3),
                    private!("measureRow", GEOMETRY),
                    LocalSet(5),
                ]);
                bounds!();
                if k == "invalidateSizes" {
                    c.extend([LocalGet(5), call!(V, "add", BOOL), Drop]);
                } else {
                    c.extend([
                        LocalGet(5),
                        LocalGet(2),
                        call!(V, "setElementAt", "(Ljava/lang/Object;I)V"),
                        Else,
                    ]);
                    bounds!();
                    let rect = l.classes.load(RECT)?;
                    c.extend([
                        LocalGet(2),
                        call!(V, "elementAt", AT_INDEX),
                        LocalTee(5),
                        cast(rect),
                        LocalGet(3),
                        store(rect, slot(l, class, m, RECT, "y", "I")?),
                        End,
                    ]);
                }
                c.push(LocalGet(3));
                rect!(5, "height");
                c.extend([
                    I32Add,
                    LocalSet(3),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        "getBounds" => {
            locals.extend([INT, PAYLOAD]);
            reject_invisible!(RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                own!("getRowForPath", ROW),
                LocalSet(3),
            ]);
            if n == VARIABLE {
                c.extend([
                    LocalGet(3),
                    I32Const(0),
                    I32GeS,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                bounds!();
                c.extend([LocalGet(3), call!(V, "elementAt", AT_INDEX), Else]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                I32Const(0),
                private!("measureRow", GEOMETRY),
            ]);
            if n == VARIABLE {
                c.push(End);
            }
            c.extend([
                LocalTee(4),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                If(E),
            ]);
            new!(RECT, VOID, 2);
            c.extend([End, LocalGet(2)]);
            for key in ["x", "y", "width", "height"] {
                rect!(4, key);
            }
            c.extend([call!(RECT, "setBounds", "(IIII)V"), LocalGet(2)]);
        }
        "getPathClosestTo" => {
            locals.extend([INT, INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                own!("getRowCount", "()I"),
                LocalTee(3),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                own!("isFixedRowHeight", "()Z"),
                If(E),
                LocalGet(2),
                LocalGet(0),
                own!("getRowHeight", "()I"),
                I32DivS,
                LocalTee(4),
                I32Const(0),
                I32LtS,
                If(E),
                I32Const(0),
                LocalSet(4),
                End,
                LocalGet(4),
                LocalGet(3),
                I32GeS,
                If(E),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(4),
                End,
            ]);
            if n == VARIABLE {
                c.extend([
                    Else,
                    Block(E),
                    Loop(E),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalGet(3),
                    I32GeS,
                    BrIf(1),
                ]);
                bounds!();
                c.extend([
                    LocalGet(4),
                    call!(V, "elementAt", AT_INDEX),
                    LocalSet(5),
                    LocalGet(2),
                ]);
                rect!(5, "y");
                rect!(5, "height");
                c.extend([
                    I32Add,
                    I32LtS,
                    BrIf(1),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([End, LocalGet(0), LocalGet(4), own!("getPathForRow", AT)]);
        }
        "getPreferredHeight" => {
            locals.extend([INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                own!("getRowCount", "()I"),
                LocalTee(1),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                own!("getPathForRow", AT),
                RefNull(NULL_REF),
                own!("getBounds", BOUNDS),
                LocalTee(2),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            rect!(2, "y");
            rect!(2, "height");
            c.push(I32Add);
        }
        "getPreferredWidth" => {
            const ENUMERATION: &str = "java/util/Enumeration";
            locals.extend([PAYLOAD, PAYLOAD, INT, INT, INT, INT]);
            c.extend([
                LocalGet(0),
                own!("getRowCount", "()I"),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                I32Const(i32::MAX),
                LocalSet(4),
            ]);
            if n == VARIABLE {
                c.extend([RefNull(NULL_REF), LocalSet(1)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                I32Const(0),
                own!("getPathForRow", AT),
                Else,
            ]);
            rect!(1, "y");
            rect!(1, "height");
            c.extend([I32Add, LocalSet(4), LocalGet(0)]);
            rect!(1, "x");
            rect!(1, "y");
            c.extend([
                own!("getPathClosestTo", CLOSEST),
                End,
                own!("getVisiblePathsFrom", ENUM),
                LocalTee(2),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ENUMERATION, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(ENUMERATION, "nextElement", OBJ),
                LocalGet(3),
                own!("getBounds", BOUNDS),
                LocalTee(3),
                RefIsNull,
                BrIf(1),
            ]);
            rect!(3, "y");
            c.extend([LocalGet(4), I32GeS, LocalGet(7), I32And, BrIf(1)]);
            rect!(3, "x");
            rect!(3, "width");
            c.extend([
                I32Add,
                LocalTee(6),
                LocalGet(5),
                I32GtS,
                LocalGet(7),
                I32Eqz,
                I32Or,
                If(E),
                LocalGet(6),
                LocalSet(5),
                End,
                I32Const(1),
                LocalSet(7),
                Br(0),
                End,
                End,
                LocalGet(5),
            ]);
        }
        _ => bail!("unknown layout cache method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
