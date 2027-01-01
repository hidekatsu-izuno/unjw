//! BasicTableUI's action map uses the event source, not the table that
//! installed the action. Calls to application editors and models stay virtual.
use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        action::{ACTION, STROKE},
        column::{CELL, COLUMN_MODEL},
        component::COMPONENT,
        jlist::SEL,
        laf::MANAGER,
        maps::{ACTION_MAP, INPUT, UI_METHODS},
        scroll::PANE,
        selection::SELECTION,
        table_edit::{COMPONENT_READ, CURRENT, EDIT, RECT},
        table_header as header, table_keys as spec,
        table_ui::BASIC,
        transfer,
        views::{GET_COLUMNS, GET_SELECTION, TABLE},
    },
    table_view::keys::{self, BINDINGS, Key, Motion, TRANSFERS},
};
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const AWT: &str = "java/awt/Component";
const CONTAINER: &str = "java/awt/Container";
const RECTANGLE: &str = "java/awt/Rectangle";
const POINT: &str = "java/awt/Point";
const KEYBOARD: &str = "java/awt/KeyboardFocusManager";
const POLICY: &str = "java/awt/FocusTraversalPolicy";
const PARENT: &str = "()Ljava/awt/Container;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const ACTION_EVENT: &str = "java/awt/event/ActionEvent";
const ACTIONS: &str = spec::ACTIONS;

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    if m.class == BASIC || matches!(key, "<init>" | "actionPerformed" | "accept") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CELL | SEL | COLUMN_MODEL),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! static_fn {
        ($t:expr,$k:expr,$d:expr) => {
            l.call(class, &method($t, $k, $d), false)?
        };
    }
    macro_rules! callback {
        ($k:expr,$d:expr) => {
            RefFunc(static_fn!(ACTIONS, $k, $d))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("table key dependency")?;
        c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
    }}}
    macro_rules! member {
        ($t:expr,$i:expr,$name:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! table {
        () => {
            field(
                class,
                read_slot(l, class, m, BASIC, "table", header::TABLE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! command {
        () => {
            member!(ACTIONS, 0, "command")
        };
    }
    macro_rules! models {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                call!(TABLE, "getSelectionModel", GET_SELECTION),
                LocalGet($i),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                call!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION),
            ])
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            Call(static_fn!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1))
        };
    }
    macro_rules! ltr {
        () => {
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! bind_stroke {
        ($i:expr,$stroke:expr,$name:expr) => {
            c.extend([
                LocalGet($i),
                lit!($stroke),
                Call(static_fn!(
                    STROKE,
                    "getKeyStroke",
                    "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                )),
                lit!($name),
                call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
            ])
        };
    }
    macro_rules! map {
        ($i:expr,$key:expr) => {{
            c.extend([
                lit!($key),
                Call(static_fn!(MANAGER, "get", GET)),
                LocalTee($i),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", "()V", $i);
        }};
    }
    match key {
        "getInputMap" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Ne,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            map!(2, "Table.ancestorInputMap");
            for &(name, _, keys) in BINDINGS {
                for &stroke in keys {
                    bind_stroke!(2, stroke, name);
                }
            }
            for &(name, keys) in TRANSFERS {
                for &stroke in keys {
                    bind_stroke!(2, stroke, name);
                }
            }
            c.push(End);
            table!();
            ltr!();
            c.extend([If(EMPTY), LocalGet(2), Return, End]);
            map!(3, "Table.ancestorInputMap.RightToLeft");
            for &(_, command, keys) in BINDINGS {
                if let Some(name) = keys::rtl(command) {
                    for &stroke in keys {
                        bind_stroke!(3, stroke, name);
                    }
                }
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
            table!();
            c.extend([LocalGet(1), utility!(3)]);
            table!();
            c.extend([
                I32Const(1),
                LocalGet(0),
                I32Const(1),
                call!(BASIC, "getInputMap", spec::INPUT_MAP),
                utility!(2),
            ]);
        }
        "uninstallKeyboardActions" => {
            table!();
            c.extend([I32Const(1), RefNull(NULL_REF), utility!(2)]);
            table!();
            c.extend([RefNull(NULL_REF), utility!(3)]);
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
                .context("table key action base")?;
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
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(TABLE)?)),
                I32Eqz,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
            ]);
            models!(1);
            c.extend([LocalSet(3), LocalSet(2)]);
            command!();
            c.extend([
                I32Const(1),
                Call(static_fn!(
                    "java/lang/Boolean",
                    "valueOf",
                    "(Z)Ljava/lang/Boolean;"
                )),
                LocalGet(1),
                lit!("Table.isFileList"),
                call!(COMPONENT, "getClientProperty", GET),
                call!("java/lang/Boolean", "equals", "(Ljava/lang/Object;)Z"),
                LocalGet(1),
                call!(TABLE, "isEditing", "()Z"),
                LocalGet(1),
                LocalGet(2),
                call!(SEL, "getLeadSelectionIndex", "()I"),
                LocalGet(3),
                call!(SEL, "getLeadSelectionIndex", "()I"),
                call!(TABLE, "isCellSelected", "(II)Z"),
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SELECTION)?)),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SELECTION)?)),
                LocalGet(1),
                call!(TABLE, "getTableHeader", header::GET_HEADER),
                RefIsNull,
                I32Eqz,
                Call(l.import(Import::SwingTableKeyAccept)),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, INT]);
            c.extend([
                LocalGet(1),
                call!(ACTION_EVENT, "getSource", "()Ljava/lang/Object;"),
                LocalSet(2),
            ]);
            command!();
            let movements = BINDINGS
                .iter()
                .take_while(|(_, key, _)| matches!(key, Key::Move(..)))
                .count();
            c.extend([LocalTee(3), I32Const(movements as i32), I32LtU, If(EMPTY)]);
            for dir in [1, -1] {
                let idx = BINDINGS
                    .iter()
                    .position(|(_, k, _)| *k == Key::Move(1, dir, Motion::Cell))
                    .context("Tab binding")?;
                c.extend([
                    LocalGet(3),
                    I32Const(idx as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(2),
                    call!(TABLE, "isEditing", "()Z"),
                    If(EMPTY),
                    LocalGet(2),
                    I32Const(i32::from(dir > 0)),
                    Call(static_fn!(ACTIONS, "traverse", spec::TRAVERSE)),
                    If(EMPTY),
                    Return,
                    End,
                    End,
                    End,
                ]);
            }
            c.extend([LocalGet(3), LocalGet(2)]);
            models!(2);
            c.extend([
                RefFunc(vf!(TABLE, "getRowCount", "()I")),
                RefFunc(vf!(TABLE, "getColumnCount", "()I")),
                RefFunc(vf!(SEL, "getLeadSelectionIndex", "()I")),
                RefFunc(vf!(SEL, "getSelectedIndices", "()[I")),
                RefFunc(vf!(SEL, "getSelectionMode", "()I")),
                RefFunc(vf!(TABLE, "getRowSelectionAllowed", "()Z")),
                RefFunc(vf!(TABLE, "getColumnSelectionAllowed", "()Z")),
                callback!("stop", spec::STOP),
                RefFunc(vf!(TABLE, "changeSelection", "(IIZZ)V")),
                RefFunc(vf!(SELECTION, "moveLeadSelectionIndex", "(I)V")),
                callback!("preserve", spec::PRESERVE),
                callback!("page", spec::PAGE),
                callback!("scroll", spec::SCROLL),
                Call(l.import(Import::SwingTableKeyNavigate)),
                Else,
                LocalGet(3),
                LocalGet(2),
                LocalGet(1),
            ]);
            models!(2);
            c.extend([
                RefFunc(vf!(SEL, "getLeadSelectionIndex", "()I")),
                RefFunc(vf!(TABLE, "changeSelection", "(IIZZ)V")),
                RefFunc(vf!(TABLE, "isCellSelected", "(II)Z")),
                RefFunc(vf!(SEL, "getAnchorSelectionIndex", "()I")),
                RefFunc(vf!(SEL, "setAnchorSelectionIndex", "(I)V")),
                RefFunc(vf!(SEL, "setValueIsAdjusting", "(Z)V")),
                RefFunc(vf!(TABLE, "selectAll", "()V")),
                RefFunc(vf!(TABLE, "clearSelection", "()V")),
                callback!("cancel", spec::TABLE),
                callback!("start", spec::START),
                callback!("focusHeader", spec::TABLE),
                Call(l.import(Import::SwingTableKeyCommand)),
                End,
            ]);
        }
        "preserve" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(SEL, "isSelectedIndex", "(I)Z"),
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            LocalGet(1),
            call!(SEL, "addSelectionInterval", "(II)V"),
            Else,
            LocalGet(0),
            LocalGet(1),
            LocalGet(1),
            call!(SEL, "removeSelectionInterval", "(II)V"),
            End,
        ]),
        "stop" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getCellEditor", CURRENT),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(1),
                Else,
                LocalGet(1),
                call!(CELL, "stopCellEditing", "()Z"),
                End,
            ]);
        }
        "scroll" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                call!(TABLE, "getCellRect", RECT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                End,
            ]);
        }
        "cancel" => c.extend([
            LocalGet(0),
            call!(TABLE, "isEditing", "()Z"),
            If(EMPTY),
            LocalGet(0),
            call!(TABLE, "getCellEditor", CURRENT),
            call!(CELL, "cancelCellEditing", "()V"),
            End,
            LocalGet(0),
            call!(TABLE, "removeEditor", "()V"),
        ]),
        "start" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                Call(static_fn!(ACTIONS, "stop", spec::STOP)),
                If(EMPTY),
                LocalGet(0),
                call!(COMPONENT, "requestFocus", "()V"),
                End,
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(1),
                call!(TABLE, "editCellAt", EDIT),
                Drop,
                LocalGet(0),
                call!(TABLE, "getEditorComponent", COMPONENT_READ),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                call!(AWT, "requestFocus", "()V"),
                End,
            ]);
        }
        "focusHeader" => {
            locals.extend([PAYLOAD, INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getTableHeader", header::GET_HEADER),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(TABLE, "getSelectedColumn", "()I"),
                LocalTee(2),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(1),
                call!(header::HEADER, "getUI", header::GET_UI),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(header::BASIC)?)),
                If(EMPTY),
                LocalGet(3),
                LocalGet(2),
                call!(header::BASIC, "selectColumn", "(I)V"),
                End,
                End,
                LocalGet(1),
                call!(COMPONENT, "requestFocusInWindow", "()Z"),
                Drop,
            ]);
        }
        "traverse" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            let desc = static_fn!(
                UTILITIES,
                "isDescendingFrom",
                "(Ljava/awt/Component;Ljava/awt/Component;)Z"
            );
            c.extend([
                LocalGet(0),
                call!(TABLE, "getEditorComponent", COMPONENT_READ),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                Call(static_fn!(
                    KEYBOARD,
                    "getCurrentKeyboardFocusManager",
                    "()Ljava/awt/KeyboardFocusManager;"
                )),
                call!(KEYBOARD, "getFocusOwner", COMPONENT_READ),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                LocalGet(2),
                RefEq,
                LocalGet(3),
                LocalGet(2),
                Call(desc),
                I32Eqz,
                I32Or,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                call!(AWT, "getFocusCycleRootAncestor", PARENT),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(4),
                call!(
                    CONTAINER,
                    "getFocusTraversalPolicy",
                    "()Ljava/awt/FocusTraversalPolicy;"
                ),
                LocalTee(5),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
            ]);
            for k in ["getComponentAfter", "getComponentBefore"] {
                c.extend([
                    LocalGet(5),
                    LocalGet(4),
                    LocalGet(3),
                    call!(
                        POLICY,
                        k,
                        "(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;"
                    ),
                ]);
                if k == "getComponentAfter" {
                    c.push(Else);
                }
            }
            c.extend([
                End,
                LocalTee(6),
                RefIsNull,
                LocalGet(6),
                LocalGet(3),
                RefEq,
                I32Or,
                LocalGet(6),
                LocalGet(2),
                RefEq,
                I32Or,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(6),
                LocalGet(2),
                Call(desc),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(6),
                call!(AWT, "requestFocusInWindow", "()Z"),
                Drop,
                I32Const(1),
            ]);
        }
        "page" => {
            locals.extend([PAYLOAD, PAYLOAD, INT, INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(AWT, "getParent", PARENT),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(i32::MIN),
                Return,
                End,
                LocalGet(4),
                call!(AWT, "getParent", PARENT),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                I32Eqz,
                If(EMPTY),
                I32Const(i32::MIN),
                Return,
                End,
                LocalGet(0),
                LocalGet(3),
                I32Const(0),
                LocalGet(1),
                Select,
                I32Const(0),
                LocalGet(3),
                LocalGet(1),
                Select,
                I32Const(1),
                call!(TABLE, "getCellRect", RECT),
                LocalSet(5),
                LocalGet(1),
                LocalGet(2),
            ]);
            for k in ["x", "y", "width", "height"] {
                member!(RECTANGLE, 5, k);
            }
            for k in ["getWidth", "getHeight"] {
                c.extend([LocalGet(4), call!(AWT, k, "()I")]);
            }
            c.extend([
                Call(l.import(Import::SwingTableKeyPage)),
                LocalSet(7),
                LocalSet(6),
            ]);
            init!(POINT, "(II)V", 8, LocalGet(6), LocalGet(7));
            c.extend([
                LocalGet(1),
                If(EMPTY),
                LocalGet(0),
                LocalGet(8),
                call!(TABLE, "rowAtPoint", "(Ljava/awt/Point;)I"),
                LocalTee(6),
                I32Const(-1),
                I32Eq,
                LocalGet(2),
                I32Const(0),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                Return,
                End,
                LocalGet(6),
                Return,
                End,
                LocalGet(0),
                LocalGet(8),
                call!(TABLE, "columnAtPoint", "(Ljava/awt/Point;)I"),
                LocalTee(6),
                I32Const(-1),
                I32Ne,
                If(EMPTY),
                LocalGet(6),
                Return,
                End,
                LocalGet(0),
            ]);
            ltr!();
            c.extend([
                LocalGet(2),
                I32Const(0),
                I32GtS,
                I32Eq,
                If(BlockType::Result(INT)),
                LocalGet(0),
                call!(TABLE, "getColumnCount", "()I"),
                Else,
                I32Const(0),
                End,
            ]);
        }
        _ => bail!("unknown table key action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
