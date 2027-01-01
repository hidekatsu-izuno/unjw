//! Bind the header to its live JTable, column model and renderer. Column
//! positions and hit testing are calculated by table_view::header in Rust.
use super::*;
mod keys;
mod mouse;
mod paint;
use unjw_swing::api::{
    column::{COL_ARG, COL_GET, COLUMN, COLUMN_MODEL, COLUMNS, RENDERER},
    component::{COMPONENT, LABEL},
    laf, scroll,
    table_header::{self as spec, PROPERTIES, *},
    viewport,
    views::{COLUMNS_TYPE, DEFAULT_RENDERER, GET_COLUMNS, RENDER, SET_COLUMNS, TABLE},
};
const AWT: &str = "java/awt/Component";
const RECT: &str = "java/awt/Rectangle";
const POINT: &str = "java/awt/Point";
const MOUSE: &str = "java/awt/event/MouseEvent";
const INSETS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const SIZE: &str = "()Ljava/awt/Dimension;";
const EMPTY: BlockType = BlockType::Empty;
const OBJECT_CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const COLUMNS_LISTENER: &str = "(Ljavax/swing/event/TableColumnModelListener;)V";
const PARENT: &str = "()Ljava/awt/Container;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.class == HEADER && m.name == "paramString" {
        return super::views::interaction::bind(l, class, m);
    }
    if spec::mouse::handles(&m.class, &m.name) {
        return mouse::bind(l, class, m);
    }
    if m.class == spec::paint::ACTIONS
        || (m.class == BASIC
            && matches!(
                m.name.as_str(),
                "installKeyboardActions"
                    | "uninstallKeyboardActions"
                    | "getSelectedColumnIndex"
                    | "selectColumn"
                    | "performHeaderKey"
            ))
    {
        return keys::bind(l, class, m);
    }
    if spec::paint::binding(&m.class)
        || (m.class == HEADER_RENDERER && m.name != "<init>")
        || (m.class == HEADER && m.name == "getPreferredSize")
    {
        return paint::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let n = l.signature(d)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, COLUMN_MODEL | RENDERER),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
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
    macro_rules! parent {
        ($t:expr) => {{
            let ty = l.classes.load($t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "()V"), ty, class)?
                .context("header parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }};
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("header dependency")?;
        c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
    }}}
    macro_rules! notify {
        ($name:expr,$desc:expr) => {
            c.extend([
                LocalGet(0),
                lit!($name),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", $desc),
            ])
        };
    }
    if owner == TABLE {
        match k {
            "getTableHeader" => get!("tableHeader", HEADER_TYPE),
            "createDefaultTableHeader" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("columnModel", COLUMNS_TYPE);
                c.push(LocalSet(1));
                init!(HEADER, SET_COLUMNS, 2, LocalGet(1));
                c.push(LocalGet(2));
            }
            "syncTableHeader" => {
                locals.push(PAYLOAD);
                get!("tableHeader", HEADER_TYPE);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(HEADER, "setColumnModel", SET_COLUMNS),
                    End,
                ]);
            }
            "setTableHeader" => {
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
                get!("tableHeader", HEADER_TYPE);
                c.extend([
                    LocalTee(2),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    RefNull(NULL_REF),
                    call!(HEADER, "setTable", SET_TABLE),
                    End,
                ]);
                put!("tableHeader", HEADER_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(HEADER, "setTable", SET_TABLE),
                    End,
                ]);
                // Replace a scroll pane's header view only when its viewport
                // still displays this table and the user left our old header in place.
                c.extend([
                    Block(EMPTY),
                    LocalGet(0),
                    call!(AWT, "getParent", PARENT),
                    LocalTee(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(viewport::VIEW)?)),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(3),
                    call!(AWT, "getParent", PARENT),
                    LocalTee(4),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(scroll::PANE)?)),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(4),
                    call!(scroll::PANE, "getViewport", scroll::GET_VIEWPORT),
                    LocalGet(3),
                    RefEq,
                    I32Eqz,
                    BrIf(0),
                    LocalGet(3),
                    call!(viewport::VIEW, "getView", viewport::GET_VIEW),
                    LocalGet(0),
                    RefEq,
                    I32Eqz,
                    BrIf(0),
                    LocalGet(4),
                    call!(scroll::PANE, "getColumnHeader", scroll::GET_VIEWPORT),
                    LocalTee(5),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(5),
                    call!(viewport::VIEW, "getView", viewport::GET_VIEW),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    BrIf(0),
                    LocalGet(4),
                    LocalGet(1),
                    call!(scroll::PANE, "setColumnHeaderView", viewport::SET_VIEW),
                    End,
                ]);
                notify!("tableHeader", OBJECT_CHANGE);
            }
            "getAutoResizeMode" => get!("autoResizeMode", "I"),
            "setAutoResizeMode" => {
                locals.extend([ValType::I32, PAYLOAD, PAYLOAD, ValType::I32]);
                c.extend([LocalGet(1), I32Const(4), I32GtU, If(EMPTY), Return, End]);
                get!("autoResizeMode", "I");
                c.push(LocalSet(2));
                put!("autoResizeMode", "I", LocalGet(1));
                c.extend([LocalGet(0), call!(TABLE, "resizeAndRepaint", "()V")]);
                get!("tableHeader", HEADER_TYPE);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    I32Const(3),
                    I32Eq,
                    If(EMPTY),
                ]);
                get!("columnModel", COLUMNS_TYPE);
                c.extend([
                    LocalTee(4),
                    call!(COLUMN_MODEL, "getColumnCount", "()I"),
                    LocalTee(5),
                    I32Const(0),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    I32Const(1),
                    I32Sub,
                    call!(COLUMN_MODEL, "getColumn", COL_GET),
                    call!(HEADER, "setResizingColumn", COL_ARG),
                    End,
                    End,
                    LocalGet(3),
                    call!(HEADER, "resizeAndRepaint", "()V"),
                    End,
                ]);
                notify!("autoResizeMode", "(Ljava/lang/String;II)V");
            }
            _ => bail!("unknown table header owner method {m:?}"),
        }
    } else if owner == HEADER_RENDERER {
        parent!(DEFAULT_RENDERER);
        c.extend([
            LocalGet(0),
            I32Const(0),
            call!(LABEL, "setHorizontalAlignment", "(I)V"),
        ]);
    } else if let Some(&(_, key, ty)) = PROPERTIES
        .iter()
        .find(|(name, _, _)| k.get(3..) == Some(*name))
    {
        if k.starts_with("get") {
            get!(key, ty);
        } else if matches!(key, "table" | "reorderingAllowed" | "resizingAllowed") {
            locals.push(if ty == "Z" { ValType::I32 } else { PAYLOAD });
            get!(key, ty);
            c.push(LocalSet(2));
            put!(key, ty, LocalGet(1));
            notify!(
                key,
                if ty == "Z" {
                    "(Ljava/lang/String;ZZ)V"
                } else {
                    OBJECT_CHANGE
                }
            );
        } else if key == "draggedColumn" {
            locals.extend([ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!(key, ty);
            c.extend([RefIsNull, LocalGet(1), RefIsNull, I32Ne, LocalSet(2)]);
            put!(key, ty, LocalGet(1));
            c.extend([Block(EMPTY), LocalGet(2), I32Eqz, BrIf(0)]);
            get!("table", TABLE_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                BrIf(0),
                LocalGet(3),
                call!(TABLE, "getAutoResizeMode", "()I"),
                BrIf(0),
                LocalGet(3),
                call!(AWT, "getParent", PARENT),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(viewport::VIEW)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(3),
                call!(AWT, "getPreferredSize", SIZE),
                LocalSet(5),
            ]);
            member!(DIM, "width", 5);
            c.extend([
                LocalGet(4),
                call!(AWT, "getWidth", "()I"),
                I32GeS,
                BrIf(0),
                LocalGet(4),
                call!("java/awt/Container", "doLayout", "()V"),
                LocalGet(4),
                call!(COMPONENT, "repaint", "()V"),
                End,
            ]);
        } else {
            put!(key, ty, LocalGet(1));
        }
    } else {
        match k {
            "<init>" => {
                parent!(COMPONENT);
                c.push(LocalGet(0));
                if n == 2 {
                    c.extend([LocalGet(1), RefIsNull, If(BlockType::Result(PAYLOAD))]);
                }
                c.extend([
                    LocalGet(0),
                    call!(HEADER, "createDefaultColumnModel", GET_COLUMNS),
                ]);
                if n == 2 {
                    c.extend([Else, LocalGet(1), End]);
                }
                c.extend([
                    call!(HEADER, "setColumnModel", SET_COLUMNS),
                    LocalGet(0),
                    call!(HEADER, "initializeLocalVars", "()V"),
                    LocalGet(0),
                    call!(HEADER, "updateUI", "()V"),
                ]);
            }
            "initializeLocalVars" => {
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                ]);
                put!("table", TABLE_TYPE, RefNull(NULL_REF));
                for key in [
                    "reorderingAllowed",
                    "resizingAllowed",
                    "updateTableInRealTime",
                ] {
                    put!(key, "Z", I32Const(1));
                }
                for key in ["draggedColumn", "resizingColumn"] {
                    put!(key, COLUMN_TYPE, RefNull(NULL_REF));
                }
                put!("draggedDistance", "I", I32Const(0));
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(HEADER, "createDefaultRenderer", GET_RENDERER),
                    call!(HEADER, "setDefaultRenderer", SET_RENDERER),
                ]);
                super::tooltip::register(l, class, &mut c)?;
            }
            "createDefaultColumnModel" | "createDefaultRenderer" => {
                locals.push(PAYLOAD);
                let class_name = if k == "createDefaultColumnModel" {
                    COLUMNS
                } else {
                    HEADER_RENDERER
                };
                init!(class_name, "()V", 1);
                c.push(LocalGet(1));
            }
            "getColumnModel" => get!("columnModel", COLUMNS_TYPE),
            "setColumnModel" => {
                locals.push(PAYLOAD);
                c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.push(End);
                get!("columnModel", COLUMNS_TYPE);
                c.extend([
                    LocalTee(2),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    call!(COLUMN_MODEL, "removeColumnModelListener", COLUMNS_LISTENER),
                    End,
                ]);
                put!("columnModel", COLUMNS_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(COLUMN_MODEL, "addColumnModelListener", COLUMNS_LISTENER),
                ]);
                notify!("columnModel", OBJECT_CHANGE);
                c.extend([LocalGet(0), call!(HEADER, "resizeAndRepaint", "()V")]);
            }
            "columnAdded" | "columnRemoved" | "columnMarginChanged" => {
                c.extend([LocalGet(0), call!(HEADER, "resizeAndRepaint", "()V")])
            }
            "columnMoved" => c.extend([LocalGet(0), call!(COMPONENT, "repaint", "()V")]),
            "columnSelectionChanged" => {}
            "resizeAndRepaint" => c.extend([
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]),
            "getUIClassID" => c.push(lit!("TableHeaderUI")),
            "getUI" if d == spec::GET_UI => field(
                class,
                read_slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(HEADER, "getUI", spec::GET_UI)]),
            "setUI" => {
                field(
                    class,
                    read_slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "ui",
                        "Ljavax/swing/plaf/ComponentUI;",
                    )?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalGet(1),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(
                            class,
                            &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                            false,
                        )?
                        .0,
                    ),
                    LocalGet(0),
                    call!(COMPONENT, "repaint", "()V"),
                    End,
                ]);
            }
            "updateUI" => {
                locals.push(PAYLOAD);
                get!("updateInProgress", "Z");
                c.extend([If(EMPTY), Return, End]);
                put!("updateInProgress", "Z", I32Const(1));
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                    call!(HEADER, "setUI", spec::SET_UI),
                    LocalGet(0),
                    call!(HEADER, "getDefaultRenderer", GET_RENDERER),
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(AWT)?)),
                    If(EMPTY),
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            "javax/swing/SwingUtilities",
                            "updateComponentTreeUI",
                            "(Ljava/awt/Component;)V",
                        ),
                        false,
                    )?),
                    End,
                ]);
                put!("updateInProgress", "Z", I32Const(0));
            }
            "columnAtPoint" | "getHeaderRect" => {
                let point = k == "columnAtPoint";
                // Locals 2 and 3 hold the table and insets. Locals 4 through
                // 7 receive the header coordinates from the runtime.
                locals.extend([
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                    PAYLOAD,
                    ValType::I32,
                ]);
                get!("table", TABLE_TYPE);
                c.push(LocalSet(2));
                c.extend([
                    LocalGet(0),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    LocalSet(9),
                    LocalGet(0),
                    call!(HEADER, "getColumnModel", GET_COLUMNS),
                    I32Const(point as i32),
                ]);
                if point {
                    nonnull(1, l, &mut c);
                    member!(POINT, "x", 1);
                } else {
                    c.push(LocalGet(1));
                }
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getWidth", "()I"),
                    LocalTee(4),
                    LocalGet(0),
                    call!(AWT, "getHeight", "()I"),
                    LocalGet(9),
                    LocalGet(2),
                    RefIsNull,
                    I32Or,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(4),
                    Else,
                    LocalGet(2),
                    call!(TABLE, "getAutoResizeMode", "()I"),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    Else,
                    LocalGet(4),
                    End,
                    End,
                    LocalGet(9),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                    End,
                ]);
                for name in ["left", "right"] {
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(0),
                        Else,
                    ]);
                    member!(INSETS, name, 3);
                    c.push(End);
                }
                c.extend([
                    RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                    RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                    RefFunc(vf!(COLUMN, "getWidth", "()I")),
                    RefFunc(vf!(COLUMN_MODEL, "getColumnIndexAtX", "(I)I")),
                    Call(l.import(Import::SwingTableHeaderGeometry)),
                    LocalSet(7),
                    LocalSet(6),
                    LocalSet(5),
                    LocalSet(4),
                ]);
                if point {
                    c.push(LocalGet(4));
                } else {
                    init!(
                        RECT,
                        "(IIII)V",
                        8,
                        LocalGet(4),
                        LocalGet(5),
                        LocalGet(6),
                        LocalGet(7)
                    );
                    c.push(LocalGet(8));
                }
            }
            "getToolTipText" => {
                locals.extend([
                    PAYLOAD,
                    ValType::I32,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                ]);
                c.extend([
                    Block(EMPTY),
                    LocalGet(1),
                    call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(2),
                    call!(HEADER, "columnAtPoint", "(Ljava/awt/Point;)I"),
                    LocalTee(3),
                    I32Const(-1),
                    I32Eq,
                    BrIf(0),
                ]);
                get!("columnModel", COLUMNS_TYPE);
                c.extend([
                    LocalGet(3),
                    call!(COLUMN_MODEL, "getColumn", COL_GET),
                    LocalTee(4),
                    call!(COLUMN, "getHeaderRenderer", GET_RENDERER),
                    LocalTee(5),
                    RefIsNull,
                    If(EMPTY),
                ]);
                get!("defaultRenderer", RENDERER_TYPE);
                c.extend([
                    LocalSet(5),
                    End,
                    LocalGet(5),
                    LocalGet(0),
                    call!(HEADER, "getTable", GET_TABLE),
                    LocalGet(4),
                    call!(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                    I32Const(0),
                    I32Const(0),
                    I32Const(-1),
                    LocalGet(3),
                    call!(RENDERER, "getTableCellRendererComponent", RENDER),
                    LocalTee(5),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(3),
                    call!(HEADER, "getHeaderRect", HEADER_RECT),
                    LocalSet(6),
                ]);
                let event = l.allocate(class, MOUSE)?;
                let init = l
                    .construct(
                        class,
                        &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                        event,
                        event,
                    )?
                    .context("header tooltip mouse event")?;
                c.extend([
                    l.new_object(event),
                    LocalTee(7),
                    LocalGet(5),
                    LocalGet(1),
                    call!(MOUSE, "getID", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getWhen", "()J"),
                    LocalGet(1),
                    call!(MOUSE, "getModifiers", "()I"),
                ]);
                for key in ["x", "y"] {
                    member!(POINT, key, 2);
                    member!(RECT, key, 6);
                    c.push(I32Sub);
                }
                for key in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                    c.extend([LocalGet(1), call!(MOUSE, key, "()I")]);
                }
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "isPopupTrigger", "()Z"),
                    I32Const(0),
                    Call(init),
                    LocalGet(5),
                    LocalGet(7),
                    call!(COMPONENT, "getToolTipText", TOOL_TIP),
                    LocalTee(8),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(8),
                    Return,
                    End,
                    LocalGet(0),
                    call!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
                ]);
            }
            _ => bail!("unknown table header method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
