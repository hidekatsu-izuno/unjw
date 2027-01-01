//! Mouse resizing, column reordering, rollover and sorting for header delegates.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    sorter::SORTER,
    table_header::mouse as api,
    table_sort,
    table_ui::mouse::{FACTORY, INPUT},
};
const CURSOR: &str = "java/awt/Cursor";
const GET_CURSOR: &str = "()Ljava/awt/Cursor;";
const SET_CURSOR: &str = "(Ljava/awt/Cursor;)V";
const I: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const VOID: &str = "()V";
const TO_INDEX: &str = "(Ljavax/swing/table/TableColumn;)I";
const GET_POINT: &str = "()Ljava/awt/Point;";
const AT: &str = "(Ljava/awt/Point;)I";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let ui = l.signature(d)?.params.len() as u32 + 1;
    let h = ui + 1;
    let cols = ui + 2;
    let table = ui + 3;
    let target = ui + 4;
    let point = ui + 5;
    let tmp = ui + 6;
    let index = ui + 7;
    let x = ui + 8;
    let delta = ui + 9;
    let dir = ui + 10;
    let step = ui + 11;
    let dest = ui + 12;
    let w = ui + 13;
    let mut locals = vec![PAYLOAD; 7];
    locals.extend([I; 7]);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $d), $t == COLUMN_MODEL)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! set {
        ($key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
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
    macro_rules! orientation {
        ($component:expr) => {
            c.extend([
                LocalGet($component),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! new {
        ($ty:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", api::CTOR), id, id)?
                .context("header listener")?;
            c.extend([l.new_object(id), LocalTee(tmp), LocalGet(0), Call(init)]);
        }};
    }
    macro_rules! reset {
        () => {
            c.extend([
                LocalGet(h),
                RefNull(NULL_REF),
                call!(HEADER, "setDraggedColumn", COL_ARG),
                LocalGet(h),
                RefNull(NULL_REF),
                call!(HEADER, "setResizingColumn", COL_ARG),
                LocalGet(h),
                I32Const(0),
                call!(HEADER, "setDraggedDistance", "(I)V"),
            ])
        };
    }
    macro_rules! resize_cursor {
        ($component:expr,$prev:expr) => {{
            c.extend([
                LocalGet($component),
                call!(AWT, "isCursorSet", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet($component),
                call!(AWT, "getCursor", GET_CURSOR),
                Else,
                RefNull(NULL_REF),
                End,
                LocalSet(tmp),
            ]);
            set!($prev, api::CURSOR, LocalGet(tmp));
            c.push(LocalGet($component));
            get!("resizeCursor", api::CURSOR);
            c.push(call!(AWT, "setCursor", SET_CURSOR));
        }};
    }
    macro_rules! restore {
        ($component:expr,$prev:expr) => {{
            c.extend([LocalGet($component), call!(AWT, "getCursor", GET_CURSOR)]);
            get!("resizeCursor", api::CURSOR);
            c.extend([RefEq, If(E), LocalGet($component)]);
            get!($prev, api::CURSOR);
            c.extend([call!(AWT, "setCursor", SET_CURSOR), End]);
            set!($prev, api::CURSOR, RefNull(NULL_REF));
        }};
    }
    if k != "<init>" {
        if api::binding(n) {
            get!("this$0", api::OWNER);
        } else {
            c.push(LocalGet(0));
        }
        c.push(LocalSet(ui));
        let basic = l.classes.load(BASIC)?;
        field(
            basic,
            read_slot(l, class, m, BASIC, "header", HEADER_TYPE)?,
            ui,
            &mut c,
        );
        c.push(LocalSet(h));
    }
    match k {
        "<init>" => {
            set!("this$0", api::OWNER, LocalGet(1));
            if n == api::HANDLER {
                c.extend([
                    I32Const(11),
                    Call(l.call(
                        class,
                        &method(CURSOR, "getPredefinedCursor", "(I)Ljava/awt/Cursor;"),
                        false,
                    )?),
                    LocalSet(tmp),
                ]);
                set!("resizeCursor", api::CURSOR, LocalGet(tmp));
            }
        }
        "createMouseInputListener" => {
            new!(api::HANDLER);
            c.push(LocalGet(tmp));
        }
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            if install {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "createMouseInputListener", FACTORY),
                    LocalSet(tmp),
                ]);
                set!("mouseInputListener", INPUT, LocalGet(tmp));
                new!(api::FOCUS);
                set!("focusListener", api::FOCUS_TYPE, LocalGet(tmp));
            } else {
                let handler = l.classes.load(api::HANDLER)?;
                get!("mouseInputListener", INPUT);
                c.extend([
                    LocalTee(tmp),
                    RefTestNonNull(HeapType::Concrete(handler)),
                    If(E),
                    LocalGet(tmp),
                    call!(api::HANDLER, "restoreTableCursor", VOID),
                    LocalGet(tmp),
                    I32Const(0),
                    call!(api::HANDLER, "setResizingCursor", "(Z)V"),
                    End,
                ]);
            }
            for (listener, key, ty) in [
                ("MouseListener", "mouseInputListener", INPUT),
                ("MouseMotionListener", "mouseInputListener", INPUT),
                ("FocusListener", "focusListener", api::FOCUS_TYPE),
            ] {
                c.push(LocalGet(h));
                get!(key, ty);
                c.push(call!(
                    AWT,
                    &format!("{}{listener}", if install { "add" } else { "remove" }),
                    &format!("(Ljava/awt/event/{listener};)V")
                ));
            }
            if !install {
                set!("mouseInputListener", INPUT, RefNull(NULL_REF));
                set!("focusListener", api::FOCUS_TYPE, RefNull(NULL_REF));
            }
        }
        "focusGained" | "focusLost" => c.extend([
            LocalGet(h),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(h),
            call!(AWT, "repaint", VOID),
            End,
        ]),
        "setRollover" => {
            get!("rolloverColumn", "I");
            c.extend([
                LocalTee(index),
                LocalGet(1),
                I32Ne,
                LocalGet(2),
                I32Or,
                If(E),
            ]);
            set!("rolloverColumn", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                LocalGet(index),
                LocalGet(1),
                call!(BASIC, "rolloverColumnUpdated", "(II)V"),
                End,
            ]);
        }
        "rolloverColumnUpdated" => {
            if n == SYNTH {
                for id in [1, 2] {
                    c.extend([
                        LocalGet(h),
                        LocalGet(h),
                        LocalGet(id),
                        call!(HEADER, "getHeaderRect", HEADER_RECT),
                        call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                    ]);
                }
            }
        }
        "restoreTableCursor" => {
            get!("resizingTable", TABLE_TYPE);
            c.extend([LocalTee(table), RefIsNull, I32Eqz, If(E)]);
            restore!(table, "previousTableCursor");
            set!("resizingTable", TABLE_TYPE, RefNull(NULL_REF));
            c.push(End);
        }
        "setResizingCursor" => {
            get!("resizingCursor", "Z");
            c.extend([LocalGet(1), I32Eq, If(E), Return, End, LocalGet(1), If(E)]);
            resize_cursor!(h, "previousCursor");
            c.push(Else);
            restore!(h, "previousCursor");
            c.push(End);
            set!("resizingCursor", "Z", LocalGet(1));
        }
        "resizeTarget" => {
            c.extend([
                LocalGet(2),
                I32Const(0),
                I32LtS,
                LocalGet(h),
                call!(HEADER, "getResizingAllowed", "()Z"),
                I32Eqz,
                I32Or,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(h),
                LocalGet(2),
                call!(HEADER, "getHeaderRect", HEADER_RECT),
                LocalTee(tmp),
                I32Const(-3),
                I32Const(0),
                call!(RECT, "grow", "(II)V"),
                LocalGet(tmp),
                LocalGet(1),
                call!(RECT, "contains", "(Ljava/awt/Point;)Z"),
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            member!(POINT, "x", 1);
            member!(RECT, "x", tmp);
            member!(RECT, "width", tmp);
            c.extend([I32Const(2), I32DivS, I32Add, I32LtS]);
            orientation!(h);
            c.extend([
                I32Eq,
                If(E),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                End,
                LocalGet(2),
                I32Const(0),
                I32LtS,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(h),
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                LocalGet(2),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalTee(target),
                call!(COLUMN, "getResizable", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(target),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "viewIndex" => {
            c.extend([
                LocalGet(h),
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                LocalSet(cols),
                Block(E),
                Loop(E),
                LocalGet(index),
                LocalGet(cols),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(cols),
                LocalGet(index),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalGet(1),
                RefEq,
                If(E),
                LocalGet(index),
                Return,
                End,
                LocalGet(index),
                I32Const(1),
                I32Add,
                LocalSet(index),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        "moveHeaderColumn" => {
            c.extend([
                LocalGet(h),
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                LocalTee(cols),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(BASIC, "getSelectedColumnIndex", "()I"),
                        false,
                    )?
                    .0,
                ),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalSet(target),
                LocalGet(cols),
                LocalGet(1),
                LocalGet(2),
                call!(COLUMN_MODEL, "moveColumn", "(II)V"),
                Block(E),
                Loop(E),
                LocalGet(index),
                LocalGet(cols),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(cols),
                LocalGet(index),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalGet(target),
                RefEq,
                If(E),
            ]);
            set!("selectedColumnIndex", "I", LocalGet(index));
            c.extend([
                Return,
                End,
                LocalGet(index),
                I32Const(1),
                I32Add,
                LocalSet(index),
                Br(0),
                End,
                End,
            ]);
        }
        "dragColumn" => {
            c.extend([
                LocalGet(h),
                call!(HEADER, "getDraggedColumn", GET_COLUMN),
                LocalTee(target),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(target),
                call!(api::HANDLER, "viewIndex", TO_INDEX),
                LocalTee(index),
                I32Const(0),
                I32LtS,
                If(E),
            ]);
            reset!();
            c.extend([Return, End, LocalGet(1)]);
            get!("mouseXOffset", "I");
            c.extend([
                I32Sub,
                LocalTee(delta),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(I)),
                I32Const(-1),
                Else,
                I32Const(1),
                End,
                LocalSet(dir),
            ]);
            orientation!(h);
            c.extend([
                If(BlockType::Result(I)),
                LocalGet(dir),
                Else,
                I32Const(0),
                LocalGet(dir),
                I32Sub,
                End,
                LocalSet(step),
                LocalGet(h),
                call!(HEADER, "getColumnModel", GET_COLUMNS),
                LocalSet(cols),
                LocalGet(index),
                LocalSet(dest),
            ]);
            // A single drag can cross multiple columns of different widths.
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(dest),
                LocalGet(step),
                I32Add,
                LocalTee(x),
                LocalGet(cols),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(cols),
                LocalGet(x),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                call!(COLUMN, "getWidth", "()I"),
                LocalSet(w),
                LocalGet(dir),
                I64ExtendI32S,
                LocalGet(delta),
                I64ExtendI32S,
                I64Mul,
                LocalGet(w),
                I32Const(2),
                I32DivS,
                I64ExtendI32S,
                I64LeS,
                BrIf(1),
                LocalGet(delta),
                LocalGet(dir),
                LocalGet(w),
                I32Mul,
                I32Sub,
                LocalSet(delta),
                LocalGet(x),
                LocalSet(dest),
                Br(0),
                End,
                End,
            ]);
            c.extend([LocalGet(1), LocalGet(delta), I32Sub, LocalSet(x)]);
            set!("mouseXOffset", "I", LocalGet(x));
            c.extend([
                LocalGet(h),
                LocalGet(delta),
                call!(HEADER, "setDraggedDistance", "(I)V"),
                LocalGet(dest),
                LocalGet(index),
                I32Ne,
                If(E),
                LocalGet(ui),
                LocalGet(index),
                LocalGet(dest),
                call!(BASIC, "moveHeaderColumn", api::DRAG),
                Else,
                LocalGet(cols),
                LocalGet(index),
                LocalGet(index),
                call!(COLUMN_MODEL, "moveColumn", "(II)V"),
                End,
            ]);
        }
        "changeWidth" => {
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!(COLUMN, "getWidth", "()I"),
                I32Sub,
                LocalSet(delta),
                LocalGet(1),
                LocalGet(2),
                call!(COLUMN, "setWidth", "(I)V"),
                Block(E),
            ]);
            orientation!(h);
            c.extend([
                BrIf(0),
                LocalGet(h),
                call!(AWT, "getParent", PARENT),
                LocalTee(tmp),
                RefIsNull,
                BrIf(0),
                LocalGet(tmp),
                call!(AWT, "getParent", PARENT),
                LocalTee(tmp),
                RefTestNonNull(HeapType::Concrete(l.classes.load(scroll::PANE)?)),
                I32Eqz,
                BrIf(0),
            ]);
            orientation!(tmp);
            c.extend([
                BrIf(0),
                LocalGet(h),
                call!(HEADER, "getTable", GET_TABLE),
                LocalTee(table),
                RefIsNull,
                BrIf(0),
                LocalGet(tmp),
                call!(scroll::PANE, "getViewport", scroll::GET_VIEWPORT),
                LocalTee(tmp),
                call!(AWT, "getWidth", "()I"),
                LocalSet(w),
                LocalGet(table),
                LocalGet(table),
                call!(AWT, "getWidth", "()I"),
                LocalGet(delta),
                I32Add,
                LocalTee(dest),
                LocalGet(table),
                call!(AWT, "getHeight", "()I"),
                call!(AWT, "setSize", "(II)V"),
                LocalGet(dest),
                LocalGet(w),
                I32LtS,
                BrIf(0),
                LocalGet(table),
                call!(TABLE, "getAutoResizeMode", "()I"),
                BrIf(0),
                LocalGet(tmp),
                call!(viewport::VIEW, "getViewPosition", GET_POINT),
                LocalSet(point),
            ]);
            let id = l.classes.load(POINT)?;
            c.extend([
                LocalGet(point),
                cast(id),
                I32Const(0),
                LocalGet(dest),
                LocalGet(w),
                I32Sub,
            ]);
            member!(POINT, "x", point);
            c.extend([
                LocalGet(delta),
                I32Add,
                Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                store(id, slot(l, class, m, POINT, "x", "I")?),
                LocalGet(tmp),
                LocalGet(point),
                call!(viewport::VIEW, "setViewPosition", viewport::SET_POINT),
                LocalGet(delta),
                Return,
                End,
                I32Const(0),
            ]);
        }
        _ => {
            if k == "mouseReleased" {
                c.extend([LocalGet(0), call!(api::HANDLER, "restoreTableCursor", VOID)]);
            }
            c.extend([
                LocalGet(h),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(MOUSE, "getPoint", GET_POINT),
                LocalSet(point),
                LocalGet(h),
                LocalGet(point),
                call!(HEADER, "columnAtPoint", AT),
                LocalSet(index),
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalSet(x),
            ]);
            if matches!(k, "mouseClicked" | "mousePressed" | "mouseMoved") {
                c.extend([
                    LocalGet(0),
                    LocalGet(point),
                    LocalGet(index),
                    call!(api::HANDLER, "resizeTarget", api::HIT),
                    LocalSet(target),
                ]);
            }
            match k {
                "mouseClicked" => {
                    c.extend([
                        LocalGet(1),
                        call!(MOUSE, "getClickCount", "()I"),
                        I32Const(1),
                        I32And,
                        LocalGet(1),
                        Call(l.call(
                            class,
                            &method(
                                UTILITIES,
                                "isLeftMouseButton",
                                "(Ljava/awt/event/MouseEvent;)Z",
                            ),
                            false,
                        )?),
                        I32And,
                        LocalGet(index),
                        I32Const(0),
                        I32GeS,
                        I32And,
                        LocalGet(target),
                        RefIsNull,
                        I32And,
                        If(E),
                        LocalGet(h),
                        call!(HEADER, "getTable", GET_TABLE),
                        LocalTee(table),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(table),
                        call!(TABLE, "getRowSorter", table_sort::GET),
                        LocalTee(tmp),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(tmp),
                        LocalGet(table),
                        LocalGet(index),
                        call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                        call!(SORTER, "toggleSortOrder", "(I)V"),
                        End,
                        End,
                        End,
                    ]);
                }
                "mousePressed" => {
                    c.extend([LocalGet(0), call!(api::HANDLER, "restoreTableCursor", VOID)]);
                    reset!();
                    c.extend([
                        LocalGet(index),
                        I32Const(0),
                        I32GeS,
                        If(E),
                        LocalGet(target),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(h),
                        LocalGet(target),
                        call!(HEADER, "setResizingColumn", COL_ARG),
                        LocalGet(h),
                        call!(HEADER, "getTable", GET_TABLE),
                        LocalSet(table),
                    ]);
                    set!("resizingTable", TABLE_TYPE, LocalGet(table));
                    c.extend([LocalGet(table), RefIsNull, I32Eqz, If(E)]);
                    resize_cursor!(table, "previousTableCursor");
                    c.push(End);
                    orientation!(h);
                    c.extend([
                        If(BlockType::Result(I)),
                        LocalGet(x),
                        LocalGet(target),
                        call!(COLUMN, "getWidth", "()I"),
                        I32Sub,
                        Else,
                        LocalGet(x),
                        LocalGet(target),
                        call!(COLUMN, "getWidth", "()I"),
                        I32Add,
                        End,
                        LocalSet(x),
                    ]);
                    set!("mouseXOffset", "I", LocalGet(x));
                    c.extend([
                        Else,
                        LocalGet(h),
                        call!(HEADER, "getReorderingAllowed", "()Z"),
                        If(E),
                        LocalGet(h),
                        LocalGet(h),
                        call!(HEADER, "getColumnModel", GET_COLUMNS),
                        LocalGet(index),
                        call!(COLUMN_MODEL, "getColumn", COL_GET),
                        call!(HEADER, "setDraggedColumn", COL_ARG),
                    ]);
                    set!("mouseXOffset", "I", LocalGet(x));
                    c.extend([
                        End,
                        End,
                        End,
                        LocalGet(h),
                        call!(HEADER, "getReorderingAllowed", "()Z"),
                        If(E),
                        LocalGet(ui),
                        I32Const(-1),
                        I32Const(1),
                        call!(BASIC, "setRollover", "(IZ)V"),
                        End,
                    ]);
                }
                "mouseExited" => c.extend([
                    LocalGet(ui),
                    I32Const(-1),
                    I32Const(1),
                    call!(BASIC, "setRollover", "(IZ)V"),
                ]),
                "mouseEntered" => {}
                "mouseMoved" => c.extend([
                    LocalGet(0),
                    LocalGet(target),
                    RefIsNull,
                    I32Eqz,
                    call!(api::HANDLER, "setResizingCursor", "(Z)V"),
                ]),
                "mouseDragged" => {
                    c.extend([
                        LocalGet(h),
                        call!(HEADER, "getResizingColumn", GET_COLUMN),
                        LocalTee(target),
                        RefIsNull,
                        If(E),
                        LocalGet(0),
                        LocalGet(x),
                        call!(api::HANDLER, "dragColumn", "(I)V"),
                        Else,
                        LocalGet(0),
                        LocalGet(target),
                    ]);
                    orientation!(h);
                    c.extend([If(BlockType::Result(I)), LocalGet(x)]);
                    get!("mouseXOffset", "I");
                    c.extend([I32Sub, Else]);
                    get!("mouseXOffset", "I");
                    c.extend([
                        LocalGet(x),
                        I32Sub,
                        End,
                        call!(api::HANDLER, "changeWidth", api::RESIZE),
                    ]);
                    get!("mouseXOffset", "I");
                    c.extend([I32Add, LocalSet(delta)]);
                    set!("mouseXOffset", "I", LocalGet(delta));
                    c.push(End);
                }
                "mouseReleased" => {
                    c.extend([
                        LocalGet(0),
                        LocalGet(h),
                        call!(HEADER, "getDraggedColumn", GET_COLUMN),
                        call!(api::HANDLER, "viewIndex", TO_INDEX),
                        LocalSet(dest),
                        LocalGet(h),
                        I32Const(0),
                        call!(HEADER, "setDraggedDistance", "(I)V"),
                        LocalGet(dest),
                        I32Const(0),
                        I32GeS,
                        If(E),
                        LocalGet(h),
                        call!(HEADER, "getColumnModel", GET_COLUMNS),
                        LocalGet(dest),
                        LocalGet(dest),
                        call!(COLUMN_MODEL, "moveColumn", "(II)V"),
                        End,
                        LocalGet(h),
                        RefNull(NULL_REF),
                        call!(HEADER, "setResizingColumn", COL_ARG),
                        LocalGet(h),
                        RefNull(NULL_REF),
                        call!(HEADER, "setDraggedColumn", COL_ARG),
                    ]);
                }
                _ => bail!("unknown table header mouse operation {m:?}"),
            }
            if matches!(
                k,
                "mouseEntered" | "mouseMoved" | "mouseReleased" | "mouseDragged"
            ) {
                c.extend([
                    LocalGet(h),
                    call!(HEADER, "getDraggedColumn", GET_COLUMN),
                    RefIsNull,
                    LocalGet(h),
                    LocalGet(point),
                    call!(AWT, "contains", "(Ljava/awt/Point;)Z"),
                    I32And,
                    If(E),
                    LocalGet(ui),
                    LocalGet(index),
                    I32Const(0),
                    call!(BASIC, "setRollover", "(IZ)V"),
                    End,
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
