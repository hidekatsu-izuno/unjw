//! Bind the TableHeader UIResource maps and execute commands on the current
//! UI. The renderer and the commands share the same selected view column.
use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        action::{ACTION, STROKE},
        maps::{ACTION_MAP, INPUT, UI_METHODS},
        sorter::SORTER,
        table_header::paint::{ACTIONS, KEY_CTOR},
        table_sort,
    },
    table_view::header::keys::{BINDINGS, FOCUS, MOVE, RESIZE, SELECT, SORT},
};
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == COLUMN_MODEL)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("header keyboard action")?;
        c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
    }}}
    macro_rules! utility {
        ($n:expr) => {
            Call(l.call(
                class,
                &method(UTILITIES, UI_METHODS[$n].0, UI_METHODS[$n].1),
                false,
            )?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, &m.class, $key, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, &m.class, $key, "I")?),
            ])
        };
    }
    macro_rules! header {
        () => {
            get!("header", HEADER_TYPE)
        };
    }
    macro_rules! command {
        ($op:expr) => {
            c.extend([LocalGet(7), I32Const($op), I32Eq, If(EMPTY)])
        };
    }
    match m.name.as_str() {
        "selectColumn" => {
            put!("selectedColumnIndex", 1);
            header!();
            c.push(call!(COMPONENT, "repaint", "()V"));
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            init!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
            c.extend([
                lit!("TableHeader.ancestorInputMap"),
                Call(l.call(
                    class,
                    &method(
                        laf::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                    ),
                    false,
                )?),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", "()V", 2);
            for (name, strokes) in BINDINGS {
                for &stroke in strokes {
                    c.extend([
                        LocalGet(2),
                        lit!(stroke),
                        Call(l.call(
                            class,
                            &method(
                                STROKE,
                                "getKeyStroke",
                                "(Ljava/lang/String;)Ljavax/swing/KeyStroke;",
                            ),
                            false,
                        )?),
                        lit!(name),
                        call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                    ]);
                }
            }
            c.push(End);
            for (index, (name, _)) in BINDINGS.into_iter().enumerate() {
                init!(ACTIONS, KEY_CTOR, 3, lit!(name), I32Const(index as i32));
                c.extend([
                    LocalGet(1),
                    lit!(name),
                    LocalGet(3),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            header!();
            c.extend([I32Const(1), LocalGet(2), utility!(2)]);
            header!();
            c.extend([LocalGet(1), utility!(3)]);
        }
        "uninstallKeyboardActions" => {
            header!();
            c.extend([I32Const(0), RefNull(NULL_REF), utility!(2)]);
            header!();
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
                .context("table header action")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
            put!("command", 2);
        }
        "actionPerformed" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    "java/awt/event/ActionEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                call!(HEADER, "getUI", spec::GET_UI),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                If(EMPTY),
                LocalGet(2),
            ]);
            get!("command", "I");
            c.extend([call!(BASIC, "performHeaderKey", "(I)V"), End]);
        }
        "getSelectedColumnIndex" => {
            locals.push(INT);
            header!();
            c.extend([
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                LocalTee(1),
                I32Const(0),
                I32GtS,
            ]);
            get!("selectedColumnIndex", "I");
            c.extend([
                LocalGet(1),
                I32GeS,
                I32And,
                If(EMPTY),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalSet(1),
            ]);
            put!("selectedColumnIndex", 1);
            c.push(End);
            get!("selectedColumnIndex", "I");
        }
        "performHeaderKey" => {
            // 2 header, 3 model, 4 count, 5 selected, 6 selected column,
            // 7 command kind, 8 target, 9 table, 10 sorter
            locals.extend([
                PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, INT, INT, PAYLOAD, PAYLOAD,
            ]);
            header!();
            c.extend([
                LocalTee(2),
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                LocalTee(3),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                LocalTee(4),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(BASIC, "getSelectedColumnIndex", "()I"),
                        false,
                    )?
                    .0,
                ),
                LocalTee(5),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalSet(6),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(2),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalGet(6),
                call!(COLUMN, "getWidth", "()I"),
                LocalGet(2),
                call!(HEADER, "getReorderingAllowed", "()Z"),
                LocalGet(2),
                call!(HEADER, "getResizingAllowed", "()Z"),
                LocalGet(6),
                call!(COLUMN, "getResizable", "()Z"),
                Call(l.import(Import::SwingTableHeaderKey)),
                LocalSet(8),
                LocalSet(7),
                LocalGet(7),
                I32Const(SELECT),
                I32Eq,
                LocalGet(7),
                I32Const(MOVE),
                I32Eq,
                I32Or,
                If(EMPTY),
            ]);
            for index in [5, 8] {
                if index == 8 {
                    put!("selectedColumnIndex", 8);
                }
                c.extend([
                    LocalGet(2),
                    LocalGet(2),
                    LocalGet(index),
                    call!(HEADER, "getHeaderRect", HEADER_RECT),
                    call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                ]);
            }
            command!(MOVE);
            c.extend([
                LocalGet(3),
                LocalGet(5),
                LocalGet(8),
                call!(COLUMN_MODEL, "moveColumn", "(II)V"),
                End,
                Return,
                End,
            ]);
            command!(RESIZE);
            c.extend([
                LocalGet(2),
                LocalGet(6),
                call!(HEADER, "setResizingColumn", COL_ARG),
                LocalGet(6),
                LocalGet(8),
                call!(COLUMN, "setWidth", "(I)V"),
                Return,
                End,
                LocalGet(2),
                call!(HEADER, "getTable", GET_TABLE),
                LocalTee(9),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            command!(SORT);
            c.extend([
                LocalGet(9),
                call!(TABLE, "getRowSorter", table_sort::GET),
                LocalTee(10),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(10),
                LocalGet(9),
                LocalGet(5),
                call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                call!(SORTER, "toggleSortOrder", "(I)V"),
                End,
                End,
            ]);
            command!(FOCUS);
            c.extend([
                LocalGet(9),
                call!(AWT, "requestFocusInWindow", "()Z"),
                Drop,
                End,
            ]);
        }
        _ => bail!("unknown header key method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
