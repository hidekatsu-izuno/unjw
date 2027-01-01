//! Start editing only when the table did not consume the ancestor binding.
use super::*;
use unjw_swing::api::{
    keyboard::BINDING,
    table_edit::{COMPONENT_READ, EDIT},
};
const KEY: &str = "java/awt/event/KeyEvent";
const BOOL: &str = "java/lang/Boolean";
const STR: &str = "java/lang/String";
const I: ValType = ValType::I32;
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, SEL | COLUMN_MODEL))?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! property {
        ($key:expr,$bool:expr) => {
            c.extend([
                I32Const($bool),
                Call(l.call(
                    class,
                    &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                LocalGet(0),
                lit!($key),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                call!(BOOL, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    if m.name == "processKeyBinding" {
        locals.extend([PAYLOAD, I, I, I]);
        let component = l.classes.load(COMPONENT)?;
        c.extend([
            Block(EMPTY),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            Call(
                l.special_call(
                    class,
                    &method(COMPONENT, "processKeyBinding", BINDING),
                    false,
                )?
                .0,
            ),
            LocalTee(6),
            BrIf(0),
            LocalGet(3),
            I32Const(1),
            I32Ne,
            BrIf(0),
            LocalGet(0),
            call!(AWT, "isFocusOwner", "()Z"),
            I32Eqz,
            BrIf(0),
        ]);
        property!("JTable.autoStartsEdit", 0);
        c.extend([
            BrIf(0),
            LocalGet(0),
            call!(TABLE, "getEditorComponent", COMPONENT_READ),
            LocalTee(5),
            RefIsNull,
            If(EMPTY),
            LocalGet(2),
            RefIsNull,
            BrIf(1),
            LocalGet(2),
            call!(KEY, "getID", "()I"),
            I32Const(401),
            I32Ne,
            BrIf(1),
            LocalGet(2),
            call!(KEY, "getKeyCode", "()I"),
            LocalSet(7),
        ]);
        for modifier in [16, 17, 18, 157, 65406] {
            c.extend([LocalGet(7), I32Const(modifier), I32Eq, BrIf(1)]);
        }
        c.extend([
            Block(EMPTY),
            LocalGet(0),
            call!(TABLE, "getSelectionModel", GET_SELECTION),
            call!(SEL, "getLeadSelectionIndex", "()I"),
            LocalTee(7),
            I32Const(-1),
            I32Eq,
            BrIf(0),
            LocalGet(0),
            call!(TABLE, "getColumnModel", GET_COLUMNS),
            call!(COLUMN_MODEL, "getSelectionModel", GET_SELECTION),
            call!(SEL, "getLeadSelectionIndex", "()I"),
            LocalTee(8),
            I32Const(-1),
            I32Eq,
            BrIf(0),
            LocalGet(0),
            call!(TABLE, "isEditing", "()Z"),
            BrIf(0),
            LocalGet(0),
            LocalGet(7),
            LocalGet(8),
            LocalGet(2),
            call!(TABLE, "editCellAt", EDIT),
            I32Eqz,
            BrIf(2),
            End,
            LocalGet(0),
            call!(TABLE, "getEditorComponent", COMPONENT_READ),
            LocalSet(5),
            End,
            LocalGet(5),
            RefTestNonNull(HeapType::Concrete(component)),
            I32Eqz,
            BrIf(0),
            LocalGet(5),
            LocalGet(1),
            LocalGet(2),
            I32Const(0),
            LocalGet(4),
            call!(COMPONENT, "processKeyBinding", BINDING),
            LocalSet(6),
            LocalGet(4),
            I32Eqz,
            BrIf(0),
            LocalGet(0),
            call!(TABLE, "getSurrendersFocusOnKeystroke", "()Z"),
        ]);
        property!("JTable.forceAutoStartsEdit", 1);
        c.extend([
            I32Or,
            If(EMPTY),
            LocalGet(5),
            call!(AWT, "requestFocus", "()V"),
            End,
            End,
            LocalGet(6),
        ]);
    } else {
        let props: &[(&str, &str)] = if m.class == TABLE {
            &[
                ("autoCreateColumnsFromModel", "Z"),
                ("autoResizeMode", "I"),
                ("cellSelectionEnabled", "Z"),
                ("editingColumn", "I"),
                ("editingRow", "I"),
                ("gridColor", COLOR),
                ("preferredViewportSize", "Ljava/awt/Dimension;"),
                ("rowHeight", "I"),
                ("rowMargin", "I"),
                ("rowSelectionAllowed", "Z"),
                ("selectionBackground", COLOR),
                ("selectionForeground", COLOR),
                ("showHorizontalLines", "Z"),
                ("showVerticalLines", "Z"),
            ]
        } else {
            &[
                ("draggedDistance", "I"),
                ("reorderingAllowed", "Z"),
                ("resizingAllowed", "Z"),
                ("updateTableInRealTime", "Z"),
            ]
        };
        let concat = l
            .virtual_call(
                class,
                &method(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                false,
            )?
            .0;
        locals.extend([PAYLOAD, I]);
        c.extend([
            LocalGet(0),
            Call(
                l.special_call(
                    class,
                    &method(COMPONENT, "paramString", "()Ljava/lang/String;"),
                    false,
                )?
                .0,
            ),
        ]);
        for &(k, t) in props {
            c.extend([lit!((format!(",{k}="))), Call(concat)]);
            field(class, read_slot(l, class, m, &m.class, k, t)?, 0, &mut c);
            match t {
                "I" if k == "autoResizeMode" => {
                    c.push(LocalSet(2));
                    for (i, mode) in [
                        "OFF",
                        "NEXT_COLUMN",
                        "SUBSEQUENT_COLUMNS",
                        "LAST_COLUMN",
                        "ALL_COLUMNS",
                    ]
                    .iter()
                    .enumerate()
                    {
                        c.extend([
                            LocalGet(2),
                            I32Const(i as i32),
                            I32Eq,
                            If(BlockType::Result(PAYLOAD)),
                            lit!((format!("AUTO_RESIZE_{mode}"))),
                            Else,
                        ]);
                    }
                    c.extend([lit!(""), End, End, End, End, End]);
                }
                "I" | "Z" => c.push(Call(l.call(
                    class,
                    &method(STR, "valueOf", &format!("({t})Ljava/lang/String;")),
                    false,
                )?)),
                _ => c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    lit!(""),
                    Else,
                    LocalGet(1),
                    call!("java/lang/Object", "toString", TEXT),
                    End,
                ]),
            }
            c.push(Call(concat));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
