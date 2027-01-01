use super::*;
use unjw_swing::api::tree_widget::{
    geometry::*,
    renderer::{READ_RENDERER, RENDER, RENDERER_API},
};
const AWT: &str = "java/awt/Component";
const ORIENTATION: &str = "java/awt/ComponentOrientation";
const INSETS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, TREE_API | RENDERER_API),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! tree {
        ($k:expr,$d:expr) => {
            call!(TREE, $k, $d)
        };
    }
    macro_rules! inset {
        ($name:expr,$i:expr) => {
            field(
                l.classes.load(INSETS)?,
                read_slot(l, class, m, INSETS, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match key {
        "getRowHeight" => field(
            class,
            read_slot(l, class, m, TREE, "rowHeight", "I")?,
            0,
            &mut c,
        ),
        "setRowHeight" => {
            super::super::properties::mark(l, class, m, &mut c)?;
            locals.push(INT);
            field(
                class,
                read_slot(l, class, m, TREE, "rowHeight", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalSet(2),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, TREE, "rowHeight", "I")?),
                LocalGet(0),
                Call(
                    l.string_literal(&"rowHeight".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;II)V"),
                LocalGet(0),
                call!(AWT, "invalidate", "()V"),
            ]);
        }
        "isFixedRowHeight" => c.extend([
            LocalGet(0),
            tree!("getRowHeight", "()I"),
            I32Const(0),
            I32GtS,
        ]),
        "measurePath" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                tree!("getCellRenderer", READ_RENDERER),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalTee(4),
                LocalGet(0),
                LocalGet(2),
                tree!("isRowSelected", "(I)Z"),
                LocalGet(0),
                LocalGet(1),
                tree!("isExpanded", CHECK),
                LocalGet(0),
                tree!("getModel", GET_TREE),
                LocalGet(4),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                LocalGet(2),
                I32Const(0),
                call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
            ]);
        }
        "getPathBounds" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            tree!("getRowForPath", ROW),
            Call(
                l.special_call(class, &method(TREE, "measureRowBounds", ROW_BOUNDS), false)?
                    .0,
            ),
        ]),
        "getRowBounds" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            tree!("getPathForRow", AT),
            tree!("getPathBounds", GET_BOUNDS),
        ]),
        "getRowForLocation" | "getClosestRowForLocation" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            tree!(
                if key == "getRowForLocation" {
                    "getPathForLocation"
                } else {
                    "getClosestPathForLocation"
                },
                FIND_PATH
            ),
            tree!("getRowForPath", ROW),
        ]),
        "scrollPathToVisible" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                tree!("makeVisible", PATH_ARG),
                LocalGet(0),
                LocalGet(1),
                tree!("getPathBounds", GET_BOUNDS),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                End,
            ]);
        }
        "scrollRowToVisible" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(1),
            tree!("getPathForRow", AT),
            tree!("scrollPathToVisible", PATH_ARG),
        ]),
        "getPathForLocation" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                tree!("getClosestPathForLocation", FIND_PATH),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(3),
                tree!("getPathBounds", GET_BOUNDS),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            for (i, coord, size) in [(1, "x", "width"), (2, "y", "height")] {
                c.push(LocalGet(i));
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, coord, "I")?,
                    4,
                    &mut c,
                );
                c.extend([I32LtS, LocalGet(i)]);
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, coord, "I")?,
                    4,
                    &mut c,
                );
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, size, "I")?,
                    4,
                    &mut c,
                );
                c.extend([
                    I32Add,
                    I32GeS,
                    I32Or,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            c.push(LocalGet(3));
        }
        "measureRowBounds" | "getClosestPathForLocation" => {
            let bounds = key == "measureRowBounds";
            let n = if bounds { 2 } else { 3 };
            locals.extend([PAYLOAD, INT, INT, INT, INT, INT, INT]);
            if bounds {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(n),
                LocalGet(0),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(ORIENTATION, "isLeftToRight", "()Z"),
                I32Eqz,
                LocalSet(n + 1),
                LocalGet(0),
                if bounds { LocalGet(1) } else { I32Const(-1) },
                if bounds { I32Const(0) } else { LocalGet(1) },
                if bounds { I32Const(0) } else { LocalGet(2) },
                LocalGet(0),
                tree!("getRowCount", "()I"),
                LocalGet(0),
                tree!("getRowHeight", "()I"),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(0),
                tree!("isRootVisible", "()Z"),
                LocalGet(0),
                tree!("getShowsRootHandles", "()Z"),
                LocalGet(n + 1),
            ]);
            inset!("top", n);
            inset!("right", n);
            inset!("left", n);
            c.extend([
                LocalGet(n + 1),
                Select,
                I32Const(read_slot(l, class, m, DIM, "width", "I")? as i32),
                I32Const(read_slot(l, class, m, DIM, "height", "I")? as i32),
                RefFunc(vf!(TREE, "getPathForRow", AT)),
                RefFunc(vf!(PATH, "getPathCount", "()I")),
                RefFunc(
                    l.special_call(class, &method(TREE, "measurePath", MEASURE), false)?
                        .0,
                ),
                Call(l.import(Import::SwingTreeBounds)),
                LocalSet(n + 6),
                LocalSet(n + 5),
                LocalSet(n + 4),
                LocalSet(n + 3),
                LocalTee(n + 2),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            if bounds {
                let id = l.allocate(class, RECT)?;
                let ctor = l
                    .construct(class, &method(RECT, "<init>", "(IIII)V"), id, id)?
                    .context("tree row bounds")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(n),
                    LocalGet(n + 3),
                    LocalGet(n + 4),
                    LocalGet(n + 5),
                    LocalGet(n + 6),
                    Call(ctor),
                    LocalGet(n),
                ]);
            } else {
                c.extend([LocalGet(0), LocalGet(n + 2), tree!("getPathForRow", AT)]);
            }
        }
        _ => bail!("unknown tree geometry {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
