//! Keyboard and focus hooks called by BasicTableUI subclasses.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::STROKE,
    jlist::SEL,
    keyboard::NOTIFY,
    maps::{ACTION_MAP, INPUT},
    table_ui::{
        listeners::{FOCUS, KEY},
        mouse::{CTOR, OWNER},
    },
    views::GET_SELECTION,
};
const EVENT: &str = "java/awt/event/KeyEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, COLUMN_MODEL | SEL))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! binding {
        ($id:expr,$condition:expr) => {{
            c.extend([
                LocalGet($id),
                I32Const($condition),
                call!(COMPONENT, "getInputMap", "(I)Ljavax/swing/InputMap;"),
                LocalTee(6),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(6),
                LocalGet(5),
                call!(INPUT, "get", "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"),
                End,
            ]);
        }};
    }
    match (owner, m.name.as_str()) {
        (BASIC, "createFocusListener") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, FOCUS)?;
            let ctor = l
                .construct(class, &method(FOCUS, "<init>", CTOR), ty, ty)?
                .context("table focus listener")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        (BASIC, "createKeyListener") => c.push(RefNull(NULL_REF)),
        (_, "<init>") => {
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, owner, "this$0", OWNER)?),
            ]);
        }
        (KEY, "keyPressed" | "keyReleased") => {}
        (KEY, "keyTyped") | (FOCUS, "focusGained" | "focusLost") => {
            locals.extend([PAYLOAD, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, owner, "this$0", OWNER)?,
                0,
                &mut c,
            );
            c.push(LocalSet(2));
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, "table", TABLE_TYPE)?,
                2,
                &mut c,
            );
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            if owner == KEY {
                c.extend([
                    LocalGet(1),
                    call!(EVENT, "getKeyChar", "()C"),
                    stat!("java/lang/Character", "valueOf", "(C)Ljava/lang/Character;"),
                    LocalGet(1),
                    call!(EVENT, "getModifiers", "()I"),
                    stat!(
                        STROKE,
                        "getKeyStroke",
                        "(Ljava/lang/Character;I)Ljavax/swing/KeyStroke;"
                    ),
                    LocalSet(5),
                ]);
                for condition in [0, 1] {
                    binding!(2, condition);
                    c.extend([RefIsNull, I32Eqz, If(EMPTY), Return, End]);
                }
                c.extend([
                    LocalGet(1),
                    call!(EVENT, "getKeyChar", "()C"),
                    I32Const(13),
                    I32Eq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    stat!(
                        STROKE,
                        "getKeyStrokeForEvent",
                        "(Ljava/awt/event/KeyEvent;)Ljavax/swing/KeyStroke;"
                    ),
                    LocalSet(5),
                ]);
            }
            for (id, axis) in [(3, "getRowCount"), (4, "getColumnCount")] {
                c.push(LocalGet(2));
                if id == 3 {
                    c.push(call!(TABLE, "getSelectionModel", GET_SELECTION));
                } else {
                    c.extend([
                        call!(TABLE, "getColumnModel", GET_COLUMNS),
                        call!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION),
                    ]);
                }
                c.extend([
                    call!(SEL, "getLeadSelectionIndex", "()I"),
                    LocalTee(id),
                    LocalGet(2),
                    call!(TABLE, axis, "()I"),
                    I32GeS,
                    If(EMPTY),
                    I32Const(-1),
                    LocalSet(id),
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(4),
                I32Or,
                I32Const(0),
                I32GeS,
                If(EMPTY),
            ]);
            if owner == FOCUS {
                c.extend([
                    LocalGet(2),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    I32Const(0),
                    call!(TABLE, "getCellRect", table_edit::RECT),
                    call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    call!(TABLE, "isEditing", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    call!(TABLE, "editCellAt", "(II)Z"),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    End,
                    End,
                ]);
                c.extend([
                    LocalGet(2),
                    call!(TABLE, "isEditing", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    call!(TABLE, "getEditorComponent", table_edit::COMPONENT_READ),
                    LocalTee(7),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                    If(EMPTY),
                ]);
                binding!(7, 0);
                c.extend([LocalTee(8), RefIsNull, If(EMPTY)]);
                binding!(7, 1);
                c.extend([
                    LocalSet(8),
                    End,
                    LocalGet(8),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(7),
                    call!(COMPONENT, "getActionMap", "()Ljavax/swing/ActionMap;"),
                    LocalTee(6),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(6),
                    LocalGet(8),
                    call!(
                        ACTION_MAP,
                        "get",
                        "(Ljava/lang/Object;)Ljavax/swing/Action;"
                    ),
                    LocalTee(6),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(6),
                    LocalGet(5),
                    LocalGet(1),
                    LocalGet(7),
                    LocalGet(1),
                    call!(EVENT, "getModifiers", "()I"),
                    stat!(UTILITIES, "notifyAction", NOTIFY),
                    If(EMPTY),
                    LocalGet(1),
                    call!(EVENT, "consume", "()V"),
                    End,
                    End,
                ]);
            }
        }
        _ => bail!("unknown table listener {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
