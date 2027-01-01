//! JTable geometry and Scrollable callbacks.
use super::*;
use unjw_swing::api::{
    column::{COL_GET, COLUMN, COLUMN_MODEL},
    component::COMPONENT,
    table_edit::{COMPONENT_READ, MODEL as ROW_MODEL, RECT},
    table_header::{GET_COLUMN, GET_HEADER, HEADER},
    table_layout::{BOUNDS, DIM_TYPE, INDEX, SIZE},
    viewport::VIEW,
    views::{GET_COLUMNS, TABLE},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const DIM: &str = "java/awt/Dimension";
const INSETS: &str = "java/awt/Insets";
const RECTANGLE: &str = "java/awt/Rectangle";
const POINT: &str = "java/awt/Point";
const PARENT: &str = "()Ljava/awt/Container;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let n = l.signature(d)?.params.len() as u32 + 1;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), $t == COLUMN_MODEL)?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            l.special_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! get {
        ($name:expr,$desc:expr) => {
            field(
                class,
                read_slot(l, class, m, TABLE, $name, $desc)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($name:expr,$desc:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, TABLE, $name, $desc)?),
            ])
        };
    }
    macro_rules! measure {
        ($t:expr,$i:expr,$name:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! init {
        ($t:expr,$i:expr,$x:expr,$y:expr) => {{
            let ty = l.allocate(class, $t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "(II)V"), ty, ty)?
                .context("table layout geometry")?;
            c.extend([l.new_object(ty), LocalTee($i), $x, $y, Call(ctor)]);
        }};
    }
    macro_rules! insets {
        ($i:expr) => {
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet($i),
            ])
        };
    }
    macro_rules! space {
        ($i:expr) => {{
            measure!(INSETS, $i, "left");
            c.push(I32Sub);
            measure!(INSETS, $i, "right");
            c.push(I32Sub);
        }};
    }
    match key {
        "initializeTableViewport" => {
            locals.push(PAYLOAD);
            init!(DIM, 1, I32Const(450), I32Const(400));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    TABLE,
                    "setPreferredScrollableViewportSize",
                    "(Ljava/awt/Dimension;)V"
                ),
            ]);
        }
        "setPreferredScrollableViewportSize" => {
            put!("preferredViewportSize", DIM_TYPE, LocalGet(1))
        }
        "getPreferredScrollableViewportSize" => get!("preferredViewportSize", DIM_TYPE),
        "getFillsViewportHeight" => get!("fillsViewportHeight", "Z"),
        "setFillsViewportHeight" => {
            locals.push(ValType::I32);
            get!("fillsViewportHeight", "Z");
            c.push(LocalSet(2));
            put!("fillsViewportHeight", "Z", LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(TABLE, "resizeAndRepaint", "()V"),
                LocalGet(0),
                Call(
                    l.string_literal(&"fillsViewportHeight".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        "getScrollableTracksViewportWidth" => c.extend([
            LocalGet(0),
            call!(TABLE, "getAutoResizeMode", "()I"),
            I32Const(0),
            I32Ne,
        ]),
        "getScrollableTracksViewportHeight" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getFillsViewportHeight", "()Z"),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(AWT, "getParent", PARENT),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(VIEW)?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(1),
                call!(AWT, "getHeight", "()I"),
                LocalGet(0),
                call!(TABLE, "getPreferredSize", SIZE),
                LocalSet(2),
            ]);
            measure!(DIM, 2, "height");
            c.extend([I32GtS, Else, I32Const(0), End]);
        }
        "getResizingColumn" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getTableHeader", GET_HEADER),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                call!(HEADER, key, GET_COLUMN),
                End,
            ]);
        }
        "getMinimumSize" | "getPreferredSize" | "getMaximumSize" => {
            locals.extend([
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ]);
            let (explicit, width) = match key {
                "getMinimumSize" => ("isMinimumSizeSet", "getMinWidth"),
                "getMaximumSize" => ("isMaximumSizeSet", "getMaxWidth"),
                _ => ("isPreferredSizeSet", "getPreferredWidth"),
            };
            c.extend([
                LocalGet(0),
                call!(AWT, explicit, "()Z"),
                If(EMPTY),
                LocalGet(0),
                Call(direct!(COMPONENT, key, d)),
                Return,
                End,
            ]);
            insets!(1);
            c.extend([LocalGet(0), call!(TABLE, "getColumnModel", GET_COLUMNS)]);
            measure!(INSETS, 1, "left");
            measure!(INSETS, 1, "right");
            c.extend([
                I32Add,
                RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, width, "()I")),
                Call(l.import(Import::SwingTableExtent)),
                LocalSet(2),
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                LocalTee(4),
                I32Const(0),
                I32GtS,
                LocalGet(0),
                call!(TABLE, "getColumnCount", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                I32Const(0),
                I32Const(1),
                call!(TABLE, "getCellRect", RECT),
                LocalSet(5),
            ]);
            measure!(RECTANGLE, 5, "y");
            measure!(RECTANGLE, 5, "height");
            c.extend([I32Add, Else]);
            measure!(INSETS, 1, "top");
            c.push(End);
            measure!(INSETS, 1, "bottom");
            c.extend([I32Add, LocalSet(3)]);
            init!(DIM, 6, LocalGet(2), LocalGet(3));
            c.push(LocalGet(6));
        }
        "preferredColumnSpace" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getPreferredSize", SIZE),
                LocalSet(1),
            ]);
            insets!(2);
            measure!(DIM, 1, "width");
            space!(2);
        }
        "sizeColumnsToFit" if d == "(Z)V" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                call!(TABLE, "getAutoResizeMode", "()I"),
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                If(BlockType::Result(ValType::I32)),
                I32Const(3),
                Else,
                I32Const(4),
                End,
                call!(TABLE, "setAutoResizeMode", "(I)V"),
                LocalGet(0),
                I32Const(-1),
                call!(TABLE, key, "(I)V"),
                LocalGet(0),
                LocalGet(2),
                call!(TABLE, "setAutoResizeMode", "(I)V"),
            ]);
        }
        "sizeColumnsToFit" | "doLayout" => {
            let layout = key == "doLayout";
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            if layout {
                c.extend([
                    LocalGet(0),
                    Call(direct!(TABLE, "getResizingColumn", GET_COLUMN)),
                    LocalTee(n),
                    RefIsNull,
                    LocalGet(0),
                    call!(TABLE, "getAutoResizeMode", "()I"),
                    I32Eqz,
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    call!(TABLE, "getTableHeader", GET_HEADER),
                    LocalTee(n + 1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(n + 1),
                    call!(HEADER, "getDraggedColumn", GET_COLUMN),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(0),
                    call!(AWT, "getParent", PARENT),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(VIEW)?)),
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    Call(direct!(COMPONENT, "doLayout", "()V")),
                    Return,
                    End,
                    End,
                    End,
                ]);
            }
            insets!(n + 1);
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                LocalGet(n),
                LocalGet(0),
                call!(TABLE, "getAutoResizeMode", "()I"),
                if layout { I32Const(-1) } else { LocalGet(1) },
                I32Const(i32::from(layout)),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
            ]);
            space!(n + 1);
            c.extend([
                I32Const(slot(l, class, m, TABLE, "layingOutColumns", "Z")? as i32),
                RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, "getMinWidth", "()I")),
                RefFunc(vf!(COLUMN, "getMaxWidth", "()I")),
                RefFunc(vf!(COLUMN, "getWidth", "()I")),
                RefFunc(vf!(COLUMN, "getPreferredWidth", "()I")),
                RefFunc(vf!(COLUMN, "setWidth", "(I)V")),
                RefFunc(vf!(COLUMN, "setPreferredWidth", "(I)V")),
                RefFunc(direct!(TABLE, "preferredColumnSpace", "()I")),
                Call(l.import(Import::SwingTableLayout)),
            ]);
            if layout {
                c.extend([
                    LocalGet(n),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    call!(TABLE, "getEditorComponent", COMPONENT_READ),
                    LocalTee(n + 2),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(0),
                    call!(TABLE, "isEditing", "()Z"),
                    I32And,
                    If(EMPTY),
                    LocalGet(n + 2),
                    LocalGet(0),
                    LocalGet(0),
                    call!(TABLE, "getEditingRow", "()I"),
                    LocalGet(0),
                    call!(TABLE, "getEditingColumn", "()I"),
                    I32Const(0),
                    call!(TABLE, "getCellRect", RECT),
                    call!(AWT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                    End,
                    End,
                    LocalGet(0),
                    Call(direct!(COMPONENT, "doLayout", "()V")),
                ]);
            }
        }
        "scrollIndexAt" => {
            locals.push(PAYLOAD);
            init!(POINT, 4, LocalGet(1), LocalGet(2));
            c.extend([
                LocalGet(3),
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                LocalGet(4),
                call!(TABLE, "rowAtPoint", "(Ljava/awt/Point;)I"),
                Else,
                LocalGet(0),
                LocalGet(4),
                call!(TABLE, "columnAtPoint", "(Ljava/awt/Point;)I"),
                End,
            ]);
        }
        "scrollBounds" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                LocalGet(2),
                Select,
                I32Const(0),
                LocalGet(1),
                LocalGet(2),
                Select,
                I32Const(1),
                call!(TABLE, "getCellRect", RECT),
                LocalSet(3),
            ]);
            for (a, b) in [("y", "x"), ("height", "width")] {
                measure!(RECTANGLE, 3, a);
                measure!(RECTANGLE, 3, b);
                c.extend([LocalGet(2), Select, I64ExtendI32U]);
                if a == "y" {
                    c.extend([I64Const(32), I64Shl]);
                }
            }
            c.push(I64Or);
        }
        "getScrollableBlockIncrement" | "getScrollableUnitIncrement" => {
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(0),
                I32Const(i32::from(key == "getScrollableBlockIncrement")),
                LocalGet(2),
                LocalGet(3),
            ]);
            for k in ["x", "y", "width", "height"] {
                measure!(RECTANGLE, 1, k);
            }
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalGet(0),
                call!(TABLE, "getRowHeight", "()I"),
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
            ]);
            get!("rowModel", ROW_MODEL);
            c.extend([
                RefIsNull,
                I32Eqz,
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                RefFunc(direct!(TABLE, "scrollIndexAt", INDEX)),
                RefFunc(direct!(TABLE, "scrollBounds", BOUNDS)),
                Call(l.import(Import::SwingTableScroll)),
            ]);
        }
        _ => bail!("unknown table layout method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
