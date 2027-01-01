use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        tree_selection::{CONTRACT, GET_PATH},
        tree_ui::mouse as spec,
        tree_widget::{
            GET_SELECTION, PATH_ARG, ROW,
            geometry::{FIND_PATH, GET_BOUNDS},
        },
    },
    tree_view::ui::mouse::{Query, Send as Dispatch},
};
const BASIC: &str = ui::BASIC;
const MOUSE: &str = "java/awt/event/MouseEvent";
const HANDLER: &str = spec::HANDLER;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$key:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $key, $d),
                matches!($t, CONTRACT | TREE_API | ICON),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(vf!($t, $key, $d))
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $d)?),
            ])
        };
    }
    macro_rules! op {
        ($id:expr) => {
            c.extend([LocalGet(3), I32Const($id as i32), I32Eq, If(EMPTY)])
        };
    }
    macro_rules! left {
        () => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(UTILITIES, "isLeftMouseButton", spec::TEST),
                    false,
                )?),
            ])
        };
    }
    macro_rules! xy {
        () => {
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
            ])
        };
    }
    macro_rules! member {
        ($name:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $name, "I")?,
                4,
                &mut c,
            )
        };
    }
    match k {
        "createMouseListener" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, HANDLER)?;
            let ctor = l
                .construct(class, &method(HANDLER, "<init>", spec::CTOR), ty, ty)?
                .context("tree mouse")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(
                            BASIC,
                            if add {
                                "installTreeHandlers"
                            } else {
                                "uninstallTreeHandlers"
                            },
                            "()V",
                        ),
                        false,
                    )?
                    .0,
                ),
            ]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(
                            BASIC,
                            if add {
                                "installSearch"
                            } else {
                                "uninstallSearch"
                            },
                            "()V",
                        ),
                        false,
                    )?
                    .0,
                ),
            ]);
            locals.push(PAYLOAD);
            if add {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "createMouseListener", spec::CREATE),
                    LocalSet(1),
                ]);
                put!("mouseListener", spec::LISTENER, LocalGet(1));
            } else {
                get!("mouseListener", spec::LISTENER);
                c.push(LocalSet(1));
            }
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            tree!();
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if add {
                        "addMouseListener"
                    } else {
                        "removeMouseListener"
                    },
                    "(Ljava/awt/event/MouseListener;)V"
                ),
                LocalGet(1),
            ]);
            let motion = l.classes.load("java/awt/event/MouseMotionListener")?;
            l.type_test(motion, &mut c);
            c.push(If(EMPTY));
            tree!();
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if add {
                        "addMouseMotionListener"
                    } else {
                        "removeMouseMotionListener"
                    },
                    "(Ljava/awt/event/MouseMotionListener;)V"
                ),
                End,
            ]);
            if !add {
                put!("mouseListener", spec::LISTENER, RefNull(NULL_REF));
            }
        }
        "<init>" => {
            let parent = "java/awt/event/MouseAdapter";
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("mouse adapter")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("this$0", spec::OWNER, LocalGet(1));
        }
        "mousePressed" => {
            get!("this$0", spec::OWNER);
            c.extend([
                LocalGet(1),
                call!(BASIC, "treeMousePressed", spec::CALLBACK),
            ]);
        }
        "mouseMoved" | "mouseDragged" | "mouseReleased" => {}
        "treeMousePressed" | "selectPathForEvent" => {
            let selecting = k == "selectPathForEvent";
            c.push(LocalGet(0));
            tree!();
            c.extend([
                LocalGet(if selecting { 2 } else { 1 }),
                if selecting {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                I32Const(selecting as i32),
            ]);
            for name in ["mouseQuery", "mouseSend"] {
                c.push(RefFunc(
                    l.special_call(class, &method(BASIC, name, spec::OP), false)?
                        .0,
                ));
            }
            for (name, d) in [
                ("getClosestPathForLocation", FIND_PATH),
                ("getAnchorSelectionPath", GET_PATH),
                ("setAnchorSelectionPath", PATH_ARG),
                ("setLeadSelectionPath", PATH_ARG),
                ("setSelectionPath", PATH_ARG),
                ("addSelectionPath", PATH_ARG),
                ("removeSelectionPath", PATH_ARG),
                ("setSelectionInterval", "(II)V"),
                ("addSelectionInterval", "(II)V"),
                ("removeSelectionInterval", "(II)V"),
            ] {
                c.push(RefFunc(vf!(TREE, name, d)));
            }
            c.extend([Call(l.import(Import::SwingTreeMouse)), Drop]);
        }
        "mouseQuery" => {
            locals.push(PAYLOAD);
            op!(Query::Accept);
            tree!();
            c.extend([
                call!(AWT, "isEnabled", "()Z"),
                LocalGet(1),
                call!(MOUSE, "isConsumed", "()Z"),
                I32Eqz,
                I32And,
            ]);
            left!();
            c.extend([I32And, Return, End]);
            op!(Query::Button);
            left!();
            c.extend([Return, End]);
            for (q, key) in [(Query::X, "getX"), (Query::Y, "getY")] {
                op!(q);
                c.extend([LocalGet(1), call!(MOUSE, key, "()I"), Return, End]);
            }
            for (q, key) in [
                (Query::Editing, "isEditing"),
                (Query::StopFirst, "getInvokesStopCellEditing"),
            ] {
                op!(q);
                tree!();
                c.extend([call!(TREE, key, "()Z"), Return, End]);
            }
            for (q, key) in [
                (Query::Shift, "isMultiSelectEvent"),
                (Query::Shortcut, "isToggleSelectionEvent"),
                (Query::Toggle, "isToggleEvent"),
            ] {
                op!(q);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, key, spec::TEST),
                    Return,
                    End,
                ]);
            }
            op!(Query::Single);
            tree!();
            c.extend([
                call!(TREE, "getSelectionModel", GET_SELECTION),
                call!(CONTRACT, "getSelectionMode", "()I"),
                I32Const(1),
                I32Eq,
                Return,
                End,
            ]);
            op!(Query::Row);
            tree!();
            c.extend([LocalGet(2), call!(TREE, "getRowForPath", ROW), Return, End]);
            op!(Query::Selected);
            tree!();
            c.extend([
                LocalGet(2),
                call!(TREE, "isPathSelected", CHECK),
                Return,
                End,
            ]);
            tree!();
            c.extend([
                LocalGet(2),
                call!(TREE, "getPathBounds", GET_BOUNDS),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(i32::MIN),
                Return,
                End,
            ]);
            op!(Query::Bottom);
            member!("y");
            member!("height");
            c.extend([I32Add, Return, End]);
            op!(Query::Left);
            member!("x");
            c.extend([Return, End]);
            member!("x");
            member!("width");
            c.push(I32Add);
        }
        "mouseSend" => {
            op!(Dispatch::Stop);
            tree!();
            c.extend([call!(TREE, "stopEditing", "()Z"), Return, End]);
            op!(Dispatch::Cancel);
            tree!();
            c.extend([call!(TREE, "cancelEditing", "()V"), End]);
            op!(Dispatch::Focus);
            tree!();
            c.extend([call!(AWT, "hasFocus", "()Z"), I32Eqz]);
            tree!();
            c.extend([
                call!(COMPONENT, "isRequestFocusEnabled", "()Z"),
                I32And,
                If(EMPTY),
            ]);
            tree!();
            c.extend([call!(AWT, "requestFocus", "()V"), End, End]);
            op!(Dispatch::Control);
            c.extend([LocalGet(0), LocalGet(2)]);
            xy!();
            c.extend([
                call!(BASIC, "checkForClickInExpandControl", spec::CLICK),
                End,
            ]);
            op!(Dispatch::Toggle);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(BASIC, "toggleExpandState", PATH_ARG),
                End,
            ]);
            op!(Dispatch::Select);
            tree!();
            c.extend([
                call!(TREE, "getDragEnabled", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                call!(
                    BASIC,
                    "startEditing",
                    unjw_swing::api::tree_widget::editing::MOUSE_EDIT
                ),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                End,
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                call!(BASIC, "selectPathForEvent", spec::SELECT),
                End,
                I32Const(1),
            ]);
        }
        "startEditing" => {
            tree!();
            c.extend([
                LocalGet(1),
                call!(TREE, "isPathEditable", CHECK),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            tree!();
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    TREE,
                    "$tree$startMouseEditing",
                    unjw_swing::api::tree_widget::editing::MOUSE_EDIT
                ),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                Call(
                    l.special_call(
                        class,
                        &method(BASIC, "forwardToEditor", spec::CALLBACK),
                        false,
                    )?
                    .0,
                ),
                End,
                I32Const(1),
            ]);
        }
        "isToggleSelectionEvent" | "isMultiSelectEvent" => {
            left!();
            c.extend([
                LocalGet(1),
                call!(
                    MOUSE,
                    if k == "isMultiSelectEvent" {
                        "isShiftDown"
                    } else {
                        "isControlDown"
                    },
                    "()Z"
                ),
                I32And,
            ]);
        }
        "isToggleEvent" => {
            locals.push(INT);
            left!();
            c.extend([I32Eqz, If(EMPTY), I32Const(0), Return, End]);
            tree!();
            c.extend([
                call!(TREE, "getToggleClickCount", "()I"),
                LocalTee(2),
                I32Const(0),
                I32LeS,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                call!(MOUSE, "getClickCount", "()I"),
                LocalGet(2),
                I32RemS,
                I32Eqz,
            ]);
        }
        "isLocationInExpandControl" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            tree!();
            c.extend([
                call!(TREE, "getModel", GET_TREE),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            tree!();
            c.extend([
                LocalGet(1),
                call!(TREE, "getPathBounds", GET_BOUNDS),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
            ]);
            member!("x");
            member!("width");
            c.extend([
                LocalGet(0),
                call!(BASIC, "getRightChildIndent", "()I"),
                LocalGet(0),
                call!(BASIC, "getExpandedIcon", "()Ljavax/swing/Icon;"),
                LocalTee(5),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(8),
                Else,
                LocalGet(5),
                call!(ICON, "getIconWidth", "()I"),
                End,
            ]);
            tree!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                Call(l.import(Import::SwingTreeControl)),
            ]);
        }
        "checkForClickInExpandControl" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            call!(BASIC, "isLocationInExpandControl", spec::HIT),
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            call!(BASIC, "handleExpandControlClick", spec::CLICK),
            End,
        ]),
        "handleExpandControlClick" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(BASIC, "toggleExpandState", PATH_ARG),
        ]),
        "toggleExpandState" => {
            tree!();
            c.extend([LocalGet(1), call!(TREE, "isExpanded", CHECK), If(EMPTY)]);
            tree!();
            c.extend([LocalGet(1), call!(TREE, "collapsePath", PATH_ARG), Else]);
            tree!();
            c.extend([LocalGet(1), call!(TREE, "expandPath", PATH_ARG), End]);
        }
        _ => bail!("tree mouse {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
