//! Connect live JTable properties, renderer events and scroll pane ownership.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    laf::MANAGER,
    scroll, table_component as spec, table_edit, table_header as header, viewport,
    views::{RENDERER_AT, TABLE},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const MOUSE: &str = "java/awt/event/MouseEvent";
const POINT: &str = "java/awt/Point";
const TEXT: &str = "()Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    if !matches!(key, "createScrollPaneForTable" | "isPaneResource") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            l.call(class, &method($t, $k, $d), false)?
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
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
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
    let ty=l.allocate(class,$t)?;
    let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("view dependency")?;
    c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(init)]);
}}}
    macro_rules! private {
        ($k:expr,$d:expr) => {
            l.special_call(class, &method(TABLE, $k, $d), false)?.0
        };
    }
    macro_rules! reject_null {
        () => {{
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    match key {
        "initializeLocalVars" => {
            put!("updateSelectionOnSort", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                call!(TABLE, "createDefaultRenderers", "()V"),
                LocalGet(0),
                call!(TABLE, "createDefaultEditors", "()V"),
                LocalGet(0),
                LocalGet(0),
                call!(TABLE, "createDefaultTableHeader", header::GET_HEADER),
                call!(TABLE, "setTableHeader", header::SET_HEADER),
            ]);
            for (k, d, v) in [
                ("setShowGrid", "(Z)V", 1),
                ("setAutoResizeMode", "(I)V", 2),
                ("setRowHeight", "(I)V", 16),
                ("setRowMargin", "(I)V", 1),
                ("setRowSelectionAllowed", "(Z)V", 1),
            ] {
                c.extend([LocalGet(0), I32Const(v), call!(TABLE, k, d)]);
            }
            super::properties::release(l, class, m, &mut c, TABLE, "setRowHeight", "(I)V")?;
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                call!(TABLE, "setCellEditor", table_edit::SET_EDITOR),
                LocalGet(0),
                I32Const(-1),
                call!(TABLE, "setEditingColumn", "(I)V"),
                LocalGet(0),
                I32Const(-1),
                call!(TABLE, "setEditingRow", "(I)V"),
                LocalGet(0),
                I32Const(0),
                call!(TABLE, "setSurrendersFocusOnKeystroke", "(Z)V"),
                LocalGet(0),
                Call(private!("initializeTableViewport", "()V")),
            ]);
            super::tooltip::register(l, class, &mut c)?;
            c.extend([
                LocalGet(0),
                I32Const(1),
                call!(COMPONENT, "setAutoscrolls", "(Z)V"),
            ]);
        }
        "getGridColor" => get!("gridColor", spec::COLOR),
        "getShowHorizontalLines" => get!(spec::GRID[0], "Z"),
        "getShowVerticalLines" => get!(spec::GRID[1], "Z"),
        "setShowGrid" => {
            for k in ["setShowHorizontalLines", "setShowVerticalLines"] {
                c.extend([LocalGet(0), LocalGet(1), call!(TABLE, k, "(Z)V")]);
            }
            c.extend([LocalGet(0), call!(COMPONENT, "repaint", "()V")]);
        }
        "setGridColor" | "setShowHorizontalLines" | "setShowVerticalLines" => {
            let (k, d, change) = if key == "setGridColor" {
                reject_null!();
                (
                    "gridColor",
                    spec::COLOR,
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                )
            } else {
                (
                    spec::GRID[usize::from(key == "setShowVerticalLines")],
                    "Z",
                    "(Ljava/lang/String;ZZ)V",
                )
            };
            c.extend([LocalGet(0), lit!(k)]);
            get!(k, d);
            put!(k, d, LocalGet(1));
            c.extend([
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", change),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "getDragEnabled" => get!("dragEnabled", "Z"),
        "setDragEnabled" => {
            c.extend([
                LocalGet(1),
                If(EMPTY),
                Call(stat!("java/awt/GraphicsEnvironment", "isHeadless", "()Z")),
                If(EMPTY),
            ]);
            throw(
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                l,
                &mut c,
            );
            c.extend([End, End]);
            put!("dragEnabled", "Z", LocalGet(1));
        }
        "getDropMode" => get!("dropMode", spec::DROP_TYPE),
        "setDropMode" => {
            reject_null!();
            if owner == unjw_swing::api::views::TREE {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(1),
                    call!("java/lang/Enum", "ordinal", "()I"),
                    LocalTee(2),
                    I32Const(2),
                    I32GtU,
                    LocalGet(2),
                    I32Const(5),
                    I32Ne,
                    I32And,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.push(End);
            }
            put!("dropMode", spec::DROP_TYPE, LocalGet(1));
        }
        "getDropLocation" => get!("dropLocation", spec::location(owner)),
        "getToolTipText" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(1),
            call!(MOUSE, "getPoint", spec::GET_POINT),
            RefFunc(vf!(TABLE, "columnAtPoint", spec::AT)),
            RefFunc(vf!(TABLE, "rowAtPoint", spec::AT)),
            RefFunc(vf!(TABLE, "getCellRenderer", RENDERER_AT)),
            RefFunc(vf!(TABLE, "prepareRenderer", spec::PREPARE)),
            RefFunc(private!("rendererTip", spec::TIP_AT)),
            RefFunc(vf!(COMPONENT, "getToolTipText", TEXT)),
            Call(l.import(Import::SwingTableTip)),
        ]),
        "rendererTip" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(3),
                LocalGet(4),
                I32Const(0),
                call!(TABLE, "getCellRect", "(IIZ)Ljava/awt/Rectangle;"),
                LocalSet(5),
            ]);
            super::tooltip::renderer_tip(l, class, m, &mut c, [1, 2, 5, 6])?;
        }
        "createScrollPaneForTable" => {
            locals.push(PAYLOAD);
            init!(scroll::PANE, viewport::SET_VIEW, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "addNotify" | "removeNotify" => {
            let parent = Call(
                l.special_call(class, &method(COMPONENT, key, "()V"), false)?
                    .0,
            );
            if key == "addNotify" {
                c.extend([
                    LocalGet(0),
                    parent,
                    LocalGet(0),
                    call!(TABLE, "configureEnclosingScrollPane", "()V"),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    call!(TABLE, "unconfigureEnclosingScrollPane", "()V"),
                    LocalGet(0),
                    parent,
                ]);
            }
        }
        "isPaneResource" => {
            c.push(LocalGet(0));
            let t = l.classes.load("javax/swing/plaf/UIResource")?;
            l.type_test(t, &mut c);
        }
        "enclosingPane" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.push(Block(EMPTY));
            for (i, ty) in [(1, viewport::VIEW), (2, scroll::PANE)] {
                c.extend([
                    LocalGet(i - 1),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalTee(i),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                    I32Eqz,
                    BrIf(0),
                ]);
            }
            c.extend([
                LocalGet(2),
                call!(scroll::PANE, "getViewport", scroll::GET_VIEWPORT),
                LocalTee(1),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                call!(viewport::VIEW, "getView", viewport::GET_VIEW),
                LocalGet(0),
                RefEq,
                I32Eqz,
                BrIf(0),
                LocalGet(2),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "configureEnclosingScrollPane"
        | "unconfigureEnclosingScrollPane"
        | "configureEnclosingScrollPaneUI" => {
            let op = match key {
                "unconfigureEnclosingScrollPane" => 0,
                "configureEnclosingScrollPane" => 1,
                _ => 2,
            };
            c.extend([
                LocalGet(0),
                I32Const(op),
                lit!("UPPER_TRAILING_CORNER"),
                lit!("Table.scrollPaneBorder"),
                lit!("Table.scrollPaneCornerComponent"),
                RefFunc(private!("enclosingPane", spec::GET_PANE)),
                RefFunc(vf!(TABLE, "getTableHeader", header::GET_HEADER)),
                RefFunc(vf!(scroll::PANE, "setColumnHeaderView", viewport::SET_VIEW)),
                RefFunc(vf!(COMPONENT, "getBorder", scroll::GET_BORDER)),
                RefFunc(vf!(scroll::PANE, "getCorner", scroll::GET_CORNER)),
                RefFunc(stat!(TABLE, "isPaneResource", spec::RESOURCE)),
                RefFunc(stat!(
                    MANAGER,
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                )),
                RefFunc(stat!(
                    MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                )),
                RefFunc(vf!(
                    COMPONENT,
                    "setBorder",
                    "(Ljavax/swing/border/Border;)V"
                )),
                RefFunc(vf!(scroll::PANE, "setCorner", scroll::SET_CORNER)),
                Call(l.import(Import::SwingTablePane)),
            ]);
        }
        "<init>" if owner != spec::DROP => {
            let parent = l.classes.load(spec::DROP)?;
            let init = l
                .construct(
                    class,
                    &method(spec::DROP, "<init>", spec::POINT),
                    parent,
                    class,
                )?
                .context("drop parent")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            match owner {
                spec::TREE => {
                    put!("path", spec::PATH, LocalGet(2));
                    put!("index", "I", LocalGet(3));
                }
                spec::LIST => {
                    put!("index", "I", LocalGet(2));
                    put!("isInsert", "Z", LocalGet(3));
                }
                _ => {
                    for (i, k, d) in [
                        (2, "row", "I"),
                        (3, "col", "I"),
                        (4, "isInsertRow", "Z"),
                        (5, "isInsertCol", "Z"),
                    ] {
                        put!(k, d, LocalGet(i));
                    }
                }
            }
        }
        "<init>" | "getDropPoint" => {
            let init = key == "<init>";
            locals.push(PAYLOAD);
            if init {
                reject_null!();
            } else {
                locals.push(PAYLOAD);
                get!("dropPoint", spec::POINT_TY);
                c.push(LocalSet(1));
            }
            let ty = l.allocate(class, POINT)?;
            let ctor = l
                .construct(class, &method(POINT, "<init>", "(II)V"), ty, ty)?
                .context("drop point")?;
            c.extend([l.new_object(ty), LocalTee(2)]);
            for k in ["x", "y"] {
                field(ty, read_slot(l, class, m, POINT, k, "I")?, 1, &mut c);
            }
            c.push(Call(ctor));
            if init {
                put!("dropPoint", spec::POINT_TY, LocalGet(2));
            } else {
                c.push(LocalGet(2));
            }
        }
        "getPath" => get!("path", spec::PATH),
        "getChildIndex" | "getIndex" => get!("index", "I"),
        "isInsert" => get!("isInsert", "Z"),
        "getRow" => get!("row", "I"),
        "getColumn" => get!("col", "I"),
        "isInsertRow" => get!("isInsertRow", "Z"),
        "isInsertColumn" => get!("isInsertCol", "Z"),
        "toString" => {
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(0),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", TEXT),
                call!("java/lang/String", "toCharArray", "()[C"),
                cast(chars),
                LocalGet(0),
                call!(spec::DROP, "getDropPoint", spec::GET_POINT),
                call!(POINT, "toString", TEXT),
                call!("java/lang/String", "toCharArray", "()[C"),
                cast(chars),
            ]);
            if owner == spec::TREE {
                get!("path", spec::PATH);
                c.extend([
                    Call(stat!(
                        "java/lang/String",
                        "valueOf",
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    )),
                    call!("java/lang/String", "toCharArray", "()[C"),
                    cast(chars),
                    I32Const(3),
                ]);
                get!("index", "I");
                c.extend([I32Const(0), I32Const(0), I32Const(0)]);
            } else if owner == spec::LIST {
                c.extend([I32Const(0), l.new_array(chars), I32Const(2)]);
                get!("index", "I");
                get!("isInsert", "Z");
                c.extend([I32Const(0), I32Const(0)]);
            } else if owner == spec::LOCATION {
                c.extend([I32Const(0), l.new_array(chars), I32Const(1)]);
                for (k, d) in [
                    ("row", "I"),
                    ("col", "I"),
                    ("isInsertRow", "Z"),
                    ("isInsertCol", "Z"),
                ] {
                    get!(k, d);
                }
            } else {
                c.extend([I32Const(0), l.new_array(chars)]);
                c.extend((0..5).map(|_| I32Const(0)));
            }
            c.extend([
                Call(l.import(Import::SwingDropText)),
                Call(stat!(
                    "java/lang/String",
                    "valueOf",
                    "([C)Ljava/lang/String;"
                )),
            ]);
        }
        _ => bail!("unexpected table method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
