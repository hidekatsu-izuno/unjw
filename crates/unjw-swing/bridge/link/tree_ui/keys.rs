//! Tree keyboard actions resolve the event source at invocation time.
use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        action::{ACTION, STROKE},
        maps::{ACTION_MAP, INPUT, UI_METHODS},
        transfer,
        tree_selection::{CONTRACT, GET_PATH},
        tree_ui::keys as spec,
        tree_widget::{GET_SELECTION, PATH_ARG, ROW},
    },
    tree_view::ui::keys::{ANCHOR, BINDINGS, Key, LEAD, Query, TRANSFERS},
};
const ACTIONS: &str = spec::ACTIONS;
const BASIC: &str = ui::BASIC;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(k, "perform" | "query" | "scroll" | "path") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$name:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $name, $d),
                matches!($t, TREE_API | CONTRACT),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$name:expr,$d:expr) => {
            Call(vf!($t, $name, $d))
        };
    }
    macro_rules! static_fn {
        ($t:expr,$name:expr,$d:expr) => {
            l.call(class, &method($t, $name, $d), false)?
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree keyboard dependency")?;
        c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
    }};}
    macro_rules! tree {
        () => {
            field(
                class,
                read_slot(l, class, m, BASIC, "tree", TREE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! command {
        () => {
            field(
                class,
                read_slot(l, class, m, ACTIONS, "command", "I")?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! replace {
        ($i:expr) => {
            Call(static_fn!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1))
        };
    }
    macro_rules! stroke {
        ($i:expr,$s:expr,$command:expr) => {
            c.extend([
                LocalGet($i),
                lit!($s),
                Call(static_fn!(
                    STROKE,
                    "getKeyStroke",
                    "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                )),
                lit!($command),
                call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
            ])
        };
    }
    macro_rules! defaults {
        ($i:expr,$name:expr) => {{
            c.extend([
                lit!($name),
                Call(static_fn!(
                    look::MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                )),
                LocalTee($i),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", "()V", $i);
        }};
    }
    match k {
        "getInputMap" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(1), I32Const(1), I32Eq, If(EMPTY)]);
            defaults!(2, "Tree.ancestorInputMap");
            stroke!(2, "ESCAPE", "cancel");
            c.extend([
                End,
                LocalGet(2),
                Return,
                End,
                LocalGet(1),
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            defaults!(2, "Tree.focusInputMap");
            for &(name, _, keys) in BINDINGS {
                for &key in keys {
                    stroke!(2, key, name);
                }
            }
            for &(name, keys) in TRANSFERS {
                for &key in keys {
                    stroke!(2, key, name);
                }
            }
            c.push(End);
            tree!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
            ]);
            defaults!(3, "Tree.focusInputMap.RightToLeft");
            for key in ["RIGHT", "KP_RIGHT"] {
                stroke!(3, key, "selectParent");
            }
            for key in ["LEFT", "KP_LEFT"] {
                stroke!(3, key, "selectChild");
            }
            c.extend([
                End,
                LocalGet(3),
                LocalGet(2),
                call!(INPUT, "setParent", "(Ljavax/swing/InputMap;)V"),
                LocalGet(3),
            ]);
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            for condition in [1, 0] {
                tree!();
                c.extend([
                    I32Const(condition),
                    LocalGet(0),
                    I32Const(condition),
                    call!(BASIC, "getInputMap", spec::MAP),
                    replace!(2),
                ]);
            }
            init!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
            for (i, &(name, _, _)) in BINDINGS.iter().enumerate() {
                init!(ACTIONS, spec::INIT, 2, lit!(name), I32Const(i as i32));
                c.extend([
                    LocalGet(1),
                    lit!(name),
                    LocalGet(2),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            for (getter, name, _) in transfer::COMMANDS {
                c.extend([
                    LocalGet(1),
                    lit!(name),
                    Call(static_fn!(transfer::HANDLER, getter, transfer::GET_ACTION)),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            tree!();
            c.extend([LocalGet(1), replace!(3)]);
        }
        "uninstallKeyboardActions" => {
            for condition in [1, 0] {
                tree!();
                c.extend([I32Const(condition), RefNull(NULL_REF), replace!(2)]);
            }
            tree!();
            c.extend([RefNull(NULL_REF), replace!(3)]);
        }
        "<init>" => {
            let ty = l.classes.load(ACTION)?;
            let ctor = l
                .construct(
                    class,
                    &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                    ty,
                    class,
                )?
                .context("tree action parent")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, ACTIONS, "command", "I")?),
            ]);
        }
        "accept" => {
            let cancel = BINDINGS
                .iter()
                .position(|&(_, cmd, _)| cmd == Key::Cancel)
                .context("cancel action")?;
            command!();
            c.extend([I32Const(cancel as i32), I32Eq, LocalGet(1)]);
            let ty = l.classes.load(TREE)?;
            l.type_test(ty, &mut c);
            c.extend([
                I32And,
                If(EMPTY),
                LocalGet(1),
                call!(TREE, "isEditing", "()Z"),
                Return,
                End,
                I32Const(1),
            ]);
        }
        "actionPerformed" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!("java/awt/event/ActionEvent", "getSource", OBJ),
                LocalTee(2),
                call!(TREE, "getUI", ui::GET_UI),
            ]);
            let ty = l.classes.load(BASIC)?;
            l.type_test(ty, &mut c);
            c.extend([I32Eqz, If(EMPTY), Return, End, LocalGet(2)]);
            command!();
            c.push(Call(static_fn!(ACTIONS, "perform", ui::actions::RUN)));
        }
        "perform" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefFunc(static_fn!(ACTIONS, "query", spec::QUERY)),
                RefFunc(static_fn!(ACTIONS, "path", spec::PATH_AT)),
            ]);
            for (name, d) in [
                ("setSelectionInterval", "(II)V"),
                ("setLeadSelectionPath", PATH_ARG),
                ("setAnchorSelectionPath", PATH_ARG),
                ("expandRow", "(I)V"),
                ("collapseRow", "(I)V"),
                ("addSelectionRow", "(I)V"),
                ("removeSelectionRow", "(I)V"),
                ("clearSelection", "()V"),
                ("scrollRowToVisible", "(I)V"),
                ("startEditingAtPath", PATH_ARG),
                ("cancelEditing", "()V"),
                ("getClosestRowForLocation", "(II)I"),
            ] {
                c.push(RefFunc(vf!(TREE, name, d)));
            }
            c.extend([
                RefFunc(static_fn!(ACTIONS, "scroll", spec::SCROLL)),
                Call(l.import(Import::SwingTreeKey)),
            ]);
        }
        "scroll" => {
            locals.push(PAYLOAD);
            init!(
                RECT,
                "(IIII)V",
                5,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4)
            );
            c.extend([
                LocalGet(0),
                LocalGet(5),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
            ]);
        }
        "path" => {
            for (index, name) in [
                (ANCHOR, "getAnchorSelectionPath"),
                (LEAD, "getLeadSelectionPath"),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(index),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(TREE, name, GET_PATH),
                    Return,
                    End,
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), call!(TREE, "getPathForRow", AT)]);
        }
        "query" => {
            locals.push(PAYLOAD);
            macro_rules! query {
                ($what:ident) => {
                    c.extend([
                        LocalGet(1),
                        I32Const(Query::$what as i32),
                        I32Eq,
                        If(EMPTY),
                        LocalGet(0),
                    ])
                };
            }
            for (q, name) in [
                (Query::Count, "getRowCount"),
                (Query::LeadRow, "getLeadSelectionRow"),
                (Query::Minimum, "getMinSelectionRow"),
                (Query::TreeWidth, "getWidth"),
                (Query::TreeHeight, "getHeight"),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(q as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(TREE, name, "()I"),
                    Return,
                    End,
                ]);
            }
            query!(AnchorRow);
            c.extend([
                LocalGet(0),
                call!(TREE, "getAnchorSelectionPath", GET_PATH),
                call!(TREE, "getRowForPath", ROW),
                Return,
                End,
            ]);
            query!(Mode);
            c.extend([
                call!(TREE, "getSelectionModel", GET_SELECTION),
                call!(CONTRACT, "getSelectionMode", "()I"),
                Return,
                End,
            ]);
            query!(ParentRow);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(TREE, "getPathForRow", AT),
                call!(PATH, "getParentPath", GET_PATH),
                call!(TREE, "getRowForPath", ROW),
                Return,
                End,
            ]);
            for (q, name, d) in [
                (Query::Leaf, "isLeaf", "(Ljava/lang/Object;)Z"),
                (Query::Children, "getChildCount", "(Ljava/lang/Object;)I"),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(q as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(TREE, "getModel", GET_TREE),
                    LocalGet(0),
                    LocalGet(2),
                    call!(TREE, "getPathForRow", AT),
                    call!(PATH, "getLastPathComponent", OBJ),
                    call!(TREE_API, name, d),
                    Return,
                    End,
                ]);
            }
            for (q, name) in [
                (Query::Expanded, "isExpanded"),
                (Query::Selected, "isRowSelected"),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(q as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    call!(TREE, name, "(I)Z"),
                    Return,
                    End,
                ]);
            }
            for (q, member) in [
                (Query::X, "x"),
                (Query::Y, "y"),
                (Query::Width, "width"),
                (Query::Height, "height"),
                (Query::RowY, "y"),
                (Query::RowHeight, "height"),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(q as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                ]);
                if matches!(q, Query::RowY | Query::RowHeight) {
                    c.extend([LocalGet(2), call!(TREE, "getRowBounds", ROW_BOUNDS)]);
                } else {
                    c.push(call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"));
                }
                c.push(LocalSet(3));
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, member, "I")?,
                    3,
                    &mut c,
                );
                c.extend([Return, End]);
            }
            c.push(I32Const(-1));
        }
        _ => bail!("unknown tree key method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
