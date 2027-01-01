//! Guest callback adapters for the table mouse handler. The native action
//! sequence decides when to call editors, notify selection models and repost.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    column::{CELL, RENDERER},
    combo, hierarchy,
    jlist::SEL,
    table_ui::mouse::{APPLY, CALLBACK, CTOR, EVENT, FACTORY, HANDLER, INPUT, OWNER},
    views::GET_SELECTION,
};
use unjw_swing::table_view::ui::mouse::{Action, DRAG, PRESS, RELEASE};
const MOUSE: &str = "java/awt/event/MouseEvent";
const POINT: &str = "java/awt/Point";
const GET_POINT: &str = "()Ljava/awt/Point;";
const TARGET: &str = "dispatchComponent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, COLUMN_MODEL | CELL | SEL | RENDERER),
                )?
                .0,
            )
        };
    }
    macro_rules! util {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(UTILITIES, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! table {
        ($n:expr) => {{
            get!("this$0", OWNER);
            c.push(LocalSet($n));
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, "table", TABLE_TYPE)?,
                $n,
                &mut c,
            );
            c.push(LocalSet($n));
        }};
    }
    macro_rules! member {
        ($t:expr,$k:expr,$id:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! op {
        ($a:ident) => {
            c.extend([LocalGet(2), I32Const(Action::$a as i32), I32Eq, If(EMPTY)])
        };
    }
    macro_rules! saved_event {
        () => {{
            c.extend([LocalGet(5), If(BlockType::Result(PAYLOAD))]);
            get!("pressedEvent", EVENT);
            c.extend([Else, LocalGet(1), End]);
        }};
    }
    macro_rules! private {
        ($k:expr) => {
            Call(
                l.special_call(class, &method(HANDLER, $k, CALLBACK), false)?
                    .0,
            )
        };
    }
    match key {
        "createMouseInputListener" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, HANDLER)?;
            let ctor = l
                .construct(class, &method(HANDLER, "<init>", CTOR), ty, ty)?
                .context("table mouse handler")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        "installListeners" | "uninstallListeners" => {
            let install = key == "installListeners";
            if install {
                locals.push(PAYLOAD);
                for (name, d, factory, desc) in ui::listeners::LISTENERS {
                    c.extend([LocalGet(0), call!(BASIC, factory, desc), LocalSet(1)]);
                    put!(name, d, LocalGet(1));
                }
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "createMouseInputListener", FACTORY),
                    LocalSet(1),
                ]);
                put!("mouseInputListener", INPUT, LocalGet(1));
            }
            for (i, (name, ty, _, _)) in ui::listeners::LISTENERS.into_iter().enumerate() {
                let (add, remove, desc) = if i == 0 {
                    (
                        "addFocusListener",
                        "removeFocusListener",
                        "(Ljava/awt/event/FocusListener;)V",
                    )
                } else {
                    (
                        "addKeyListener",
                        "removeKeyListener",
                        "(Ljava/awt/event/KeyListener;)V",
                    )
                };
                get!(name, ty);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                get!("table", TABLE_TYPE);
                get!(name, ty);
                c.extend([call!(AWT, if install { add } else { remove }, desc), End]);
                if !install {
                    put!(name, ty, RefNull(NULL_REF));
                }
            }
            for (add, remove, d) in [
                (
                    "addMouseListener",
                    "removeMouseListener",
                    "(Ljava/awt/event/MouseListener;)V",
                ),
                (
                    "addMouseMotionListener",
                    "removeMouseMotionListener",
                    "(Ljava/awt/event/MouseMotionListener;)V",
                ),
            ] {
                get!("table", TABLE_TYPE);
                get!("mouseInputListener", INPUT);
                c.push(call!(AWT, if install { add } else { remove }, d));
            }
            if !install {
                put!("mouseInputListener", INPUT, RefNull(NULL_REF));
            }
        }
        "<init>" => {
            nonnull(1, l, &mut c);
            put!("this$0", OWNER, LocalGet(1));
        }
        "mouseClicked" | "mouseEntered" | "mouseExited" | "mouseMoved" => {}
        "mousePressed" | "mouseReleased" | "mouseDragged" => {
            let kind = match key {
                "mousePressed" => PRESS,
                "mouseReleased" => RELEASE,
                _ => DRAG,
            };
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(kind),
                RefFunc(
                    l.special_call(class, &method(HANDLER, "applyMouseEvent", APPLY), false)?
                        .0,
                ),
                Call(l.import(Import::SwingTableMouse)),
            ]);
        }
        "setDispatchComponent" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            table!(2);
            c.extend([
                LocalGet(2),
                call!(TABLE, "getEditorComponent", table_edit::COMPONENT_READ),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getPoint", GET_POINT),
                LocalGet(3),
                util!("convertPoint", hierarchy::CONVERT),
                LocalSet(4),
                LocalGet(3),
            ]);
            member!(POINT, "x", 4);
            member!(POINT, "y", 4);
            c.extend([
                util!(
                    "getDeepestComponentAt",
                    "(Ljava/awt/Component;II)Ljava/awt/Component;"
                ),
                LocalSet(3),
            ]);
            put!(TARGET, table_edit::COMPONENT_TYPE, LocalGet(3));
        }
        "repostEvent" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!(TARGET, table_edit::COMPONENT_TYPE);
            c.extend([LocalTee(3), RefIsNull, If(EMPTY), Return, End]);
            table!(2);
            c.extend([
                LocalGet(2),
                call!(TABLE, "isEditing", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getPoint", GET_POINT),
                LocalGet(3),
                util!("convertPoint", hierarchy::CONVERT),
                LocalSet(4),
            ]);
            let ty = l.allocate(class, MOUSE)?;
            let init = l
                .construct(
                    class,
                    &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                    ty,
                    ty,
                )?
                .context("editor mouse event")?;
            c.extend([
                l.new_object(ty),
                LocalTee(5),
                LocalGet(3),
                LocalGet(1),
                call!(MOUSE, "getID", "()I"),
                LocalGet(1),
                call!(MOUSE, "getWhen", "()J"),
                LocalGet(1),
                call!(MOUSE, "getModifiersEx", "()I"),
            ]);
            member!(POINT, "x", 4);
            member!(POINT, "y", 4);
            for k in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                c.extend([LocalGet(1), call!(MOUSE, k, "()I")]);
            }
            c.extend([
                LocalGet(1),
                call!(MOUSE, "isPopupTrigger", "()Z"),
                LocalGet(1),
                call!(MOUSE, "getButton", "()I"),
                Call(init),
                LocalGet(3),
                LocalGet(5),
                call!(AWT, "dispatchEvent", "(Ljava/awt/AWTEvent;)V"),
            ]);
        }
        "applyMouseEvent" => {
            // 1 event, 2 action, 3 row, 4 column, 5 argument.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            table!(6);
            c.extend([LocalGet(6), RefIsNull, If(EMPTY), I32Const(0), Return, End]);
            op!(Accept);
            c.extend([
                LocalGet(6),
                call!(AWT, "isEnabled", "()Z"),
                LocalGet(1),
                util!("isLeftMouseButton", "(Ljava/awt/event/MouseEvent;)Z"),
                I32And,
                LocalGet(1),
                call!(MOUSE, "isConsumed", "()Z"),
                I32Eqz,
                I32And,
                Return,
                End,
            ]);
            op!(Modifiers);
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getModifiersEx", "()I"),
                Return,
                End,
            ]);
            op!(Editing);
            c.extend([LocalGet(6), call!(TABLE, "isEditing", "()Z"), Return, End]);
            op!(DragEnabled);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getDragEnabled", "()Z"),
                Return,
                End,
            ]);
            op!(FileList);
            c.extend([
                LocalGet(6),
                Call(
                    l.string_literal(&"Table.isFileList".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                If(EMPTY),
                LocalGet(7),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                Return,
                End,
                End,
            ]);
            op!(Outside);
            c.extend([
                LocalGet(6),
                LocalGet(4),
                call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(6),
                LocalGet(3),
                LocalGet(4),
                call!(TABLE, "getCellRenderer", RENDERER_AT),
                LocalGet(6),
                LocalGet(6),
                LocalGet(3),
                LocalGet(4),
                call!(TABLE, "getValueAt", "(II)Ljava/lang/Object;"),
                I32Const(0),
                I32Const(0),
                LocalGet(3),
                LocalGet(4),
                call!(RENDERER, "getTableCellRendererComponent", RENDER),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(7),
                LocalGet(6),
                LocalGet(3),
                LocalGet(4),
                I32Const(0),
                call!(TABLE, "getCellRect", table_edit::RECT),
                LocalSet(8),
            ]);
            for (method_name, coord, side) in [("getX", "x", "width"), ("getY", "y", "height")] {
                c.extend([LocalGet(1), call!(MOUSE, method_name, "()I")]);
                member!(RECT, coord, 8);
                member!(DIM, side, 7);
                c.extend([I32Add, I32GtS]);
            }
            c.extend([I32Or, Return, End]);
            op!(SingleSelection);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getSelectionModel", GET_SELECTION),
                call!(SEL, "getSelectionMode", "()I"),
                I32Eqz,
                Return,
                End,
            ]);
            op!(ClearSelection);
            c.extend([LocalGet(6), call!(TABLE, "clearSelection", "()V"), End]);
            op!(Stop);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getCellEditor", table_edit::CURRENT),
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(7),
                call!(CELL, "stopCellEditing", "()Z"),
                Return,
                End,
            ]);
            op!(FocusEditor);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getEditorComponent", table_edit::COMPONENT_READ),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                call!(AWT, "requestFocus", "()V"),
                End,
                End,
                End,
            ]);
            op!(FocusTable);
            c.extend([
                LocalGet(6),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                LocalGet(6),
                call!(COMPONENT, "isRequestFocusEnabled", "()Z"),
                I32And,
                If(EMPTY),
                LocalGet(6),
                call!(AWT, "requestFocus", "()V"),
                End,
                End,
            ]);
            op!(Row);
            c.extend([
                LocalGet(6),
                LocalGet(1),
                call!(MOUSE, "getPoint", GET_POINT),
                call!(TABLE, "rowAtPoint", "(Ljava/awt/Point;)I"),
                Return,
                End,
            ]);
            op!(Column);
            c.extend([
                LocalGet(6),
                LocalGet(1),
                call!(MOUSE, "getPoint", GET_POINT),
                call!(TABLE, "columnAtPoint", "(Ljava/awt/Point;)I"),
                Return,
                End,
            ]);
            op!(Adjusting);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getSelectionModel", GET_SELECTION),
                LocalGet(5),
                call!(SEL, "setValueIsAdjusting", "(Z)V"),
                LocalGet(6),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                call!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION),
                LocalGet(5),
                call!(SEL, "setValueIsAdjusting", "(Z)V"),
                End,
            ]);
            op!(Edit);
            c.extend([LocalGet(6), LocalGet(3), LocalGet(4)]);
            saved_event!();
            c.extend([call!(TABLE, "editCellAt", table_edit::EDIT), Return, End]);
            op!(Target);
            c.push(LocalGet(0));
            saved_event!();
            c.extend([
                private!("setDispatchComponent"),
                LocalGet(6),
                call!(TABLE, "getEditorComponent", table_edit::COMPONENT_READ),
                RefTestNonNull(HeapType::Concrete(l.classes.load(combo::BOX)?)),
                If(EMPTY),
                LocalGet(6),
                call!(COMPONENT, "getAutoscrolls", "()Z"),
                LocalGet(6),
                call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                LocalGet(6),
                LocalGet(3),
                LocalGet(4),
                I32Const(0),
                call!(TABLE, "getCellRect", table_edit::RECT),
                call!(RECT, "contains", "(Ljava/awt/Rectangle;)Z"),
                I32Eqz,
                I32And,
                Return,
                End,
                End,
            ]);
            op!(Repost);
            c.push(LocalGet(0));
            saved_event!();
            c.extend([private!("repostEvent"), End]);
            op!(ShouldSelect);
            c.extend([
                LocalGet(6),
                call!(TABLE, "getCellEditor", table_edit::CURRENT),
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(7),
            ]);
            saved_event!();
            c.extend([
                call!(CELL, "shouldSelectCell", "(Ljava/util/EventObject;)Z"),
                Return,
                End,
            ]);
            op!(Change);
            c.extend([
                LocalGet(6),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/Toolkit",
                        "getDefaultToolkit",
                        "()Ljava/awt/Toolkit;",
                    ),
                    false,
                )?),
                call!("java/awt/Toolkit", "getMenuShortcutKeyMaskEx", "()I"),
                I32And,
                I32Eqz,
                I32Eqz,
                LocalGet(5),
                I32Const(64),
                I32And,
                I32Eqz,
                I32Eqz,
                call!(TABLE, "changeSelection", "(IIZZ)V"),
                End,
            ]);
            op!(Remember);
            put!("pressedEvent", EVENT, LocalGet(1));
            put!("pressedRow", "I", LocalGet(3));
            put!("pressedCol", "I", LocalGet(4));
            c.push(End);
            op!(SameCell);
            get!("pressedEvent", EVENT);
            c.extend([RefIsNull, I32Eqz]);
            get!("pressedRow", "I");
            c.extend([LocalGet(3), I32Eq, I32And]);
            get!("pressedCol", "I");
            c.extend([LocalGet(4), I32Eq, I32And, Return, End]);
            op!(Release);
            put!("pressedEvent", EVENT, RefNull(NULL_REF));
            put!(TARGET, table_edit::COMPONENT_TYPE, RefNull(NULL_REF));
            c.extend([End, I32Const(0)]);
        }
        _ => bail!("unknown table mouse method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
