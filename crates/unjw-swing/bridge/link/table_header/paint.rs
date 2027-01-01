//! UI delegates retain the application's live components and graphics.
//! Layout, clipping and traversal are handled in table_view::header::paint.
use super::*;
mod arrow;
use unjw_swing::api::{renderer, resources, sorter, table_header::paint as ui, table_sort};
const G: &str = "java/awt/Graphics";
const CONTAINER: &str = "java/awt/Container";
const COLOR: &str = "()Ljava/awt/Color;";
const GET_BG: &str = "()Ljava/awt/Color;";
const GET_CELL: &str = "(I)Ljava/awt/Component;";
const RENDERER_PANE: &str = "Ljavax/swing/CellRendererPane;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if ui::arrow::binding(&m.class) || m.class == HEADER_RENDERER && m.name == "paintComponent" {
        return arrow::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let n = l.signature(d)?.params.len() as u32 + 1;
    if !matches!(k, "createUI" | "getColumnSortOrder") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, COLUMN_MODEL | RENDERER | "java/util/List"),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! base {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! private {
        ($k:expr,$d:expr) => {
            RefFunc(l.special_call(class, &method(BASIC, $k, $d), false)?.0)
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
    macro_rules! header {
        () => {
            get!("header", HEADER_TYPE)
        };
    }
    macro_rules! columns {
        () => {{
            header!();
            c.push(call!(HEADER, "getColumnModel", GET_COLUMNS));
        }};
    }
    macro_rules! pane {
        () => {
            get!("rendererPane", RENDERER_PANE)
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
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("header paint dependency")?;
        c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
    }}}
    macro_rules! res {
        () => {{
            let resource = l.classes.load(resources::RESOURCE)?;
            l.type_test(resource, &mut c);
        }};
    }
    macro_rules! lookup {
        ($name:expr,$method:expr,$ty:expr) => {
            c.extend([
                lit!($name),
                Call(l.call(class, &method(laf::MANAGER, $method, $ty), false)?),
            ])
        };
    }
    match (owner, k) {
        (BASIC | SYNTH, "createUI") => {
            locals.push(PAYLOAD);
            init!(owner, "()V", 1);
            c.push(LocalGet(1));
        }
        (BASIC | SYNTH | ui::SYNTH_RENDERER, "<init>") => {
            let parent = match owner {
                BASIC => spec::UI,
                SYNTH => BASIC,
                _ => HEADER_RENDERER,
            };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("header UI parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
            if owner == BASIC {
                put!("rolloverColumn", "I", I32Const(-1));
            }
            if owner == ui::SYNTH_RENDERER {
                c.extend([
                    LocalGet(0),
                    I32Const(10),
                    call!(LABEL, "setHorizontalAlignment", "(I)V"),
                    LocalGet(0),
                    lit!("TableHeader.renderer"),
                    call!(AWT, "setName", "(Ljava/lang/String;)V"),
                ]);
            }
        }
        (BASIC, "getRolloverColumn") => get!("rolloverColumn", "I"),
        (BASIC, "installUI") => {
            locals.push(PAYLOAD);
            put!("header", HEADER_TYPE, LocalGet(1));
            init!(renderer::PANE, "()V", 2);
            put!("rendererPane", RENDERER_PANE, LocalGet(2));
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
                LocalGet(0),
                call!(BASIC, "installDefaults", "()V"),
                LocalGet(0),
                call!(BASIC, "installListeners", "()V"),
                LocalGet(0),
                call!(BASIC, "installKeyboardActions", "()V"),
            ]);
        }
        (BASIC, "uninstallUI") => {
            c.extend([
                LocalGet(0),
                call!(BASIC, "uninstallDefaults", "()V"),
                LocalGet(0),
                call!(BASIC, "uninstallListeners", "()V"),
                LocalGet(0),
                call!(BASIC, "uninstallKeyboardActions", "()V"),
            ]);
            header!();
            pane!();
            c.push(call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"));
            put!("rendererPane", RENDERER_PANE, RefNull(NULL_REF));
            put!("header", HEADER_TYPE, RefNull(NULL_REF));
        }
        (BASIC, "uninstallDefaults") => {}
        (SYNTH, "uninstallDefaults") => {
            c.push(LocalGet(0));
            header!();
            c.push(base!(
                SYNTH,
                "clearStyle",
                unjw_swing::api::button_ui::UI_ARG
            ));
            header!();
            c.push(call!(HEADER, "getDefaultRenderer", GET_RENDERER));
            res!();
            c.push(If(EMPTY));
            header!();
            get!("prevRenderer", RENDERER_TYPE);
            c.extend([call!(HEADER, "setDefaultRenderer", SET_RENDERER), End]);
            put!("prevRenderer", RENDERER_TYPE, RefNull(NULL_REF));
        }
        (BASIC | SYNTH, "installDefaults") => {
            if owner == SYNTH {
                locals.push(PAYLOAD);
                header!();
                c.extend([
                    call!(HEADER, "getDefaultRenderer", GET_RENDERER),
                    LocalSet(1),
                ]);
                put!("prevRenderer", RENDERER_TYPE, LocalGet(1));
                c.push(LocalGet(1));
                res!();
                c.push(If(EMPTY));
                init!(ui::SYNTH_RENDERER, "()V", 1);
                header!();
                c.extend([
                    LocalGet(1),
                    call!(HEADER, "setDefaultRenderer", SET_RENDERER),
                    End,
                ]);
            }
            header!();
            c.extend([lit!("TableHeader.background"),lit!("TableHeader.foreground"),lit!("TableHeader.font"),
                Call(l.call(class,&method(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),false)?)]);
            header!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                Call(l.call(
                    class,
                    &method(
                        laf::LAF,
                        "installProperty",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V",
                    ),
                    false,
                )?),
            ]);
            if owner == SYNTH {
                c.push(LocalGet(0));
                header!();
                c.push(base!(
                    SYNTH,
                    "updateStyle",
                    unjw_swing::api::button_ui::UI_ARG
                ));
            }
        }
        (BASIC, "getHeaderRenderer") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            columns!();
            c.extend([
                LocalGet(1),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalTee(2),
                call!(COLUMN, "getHeaderRenderer", GET_RENDERER),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
            ]);
            header!();
            c.extend([
                call!(HEADER, "getDefaultRenderer", GET_RENDERER),
                LocalSet(3),
                End,
                LocalGet(3),
            ]);
            header!();
            c.extend([
                call!(HEADER, "getTable", GET_TABLE),
                LocalGet(2),
                call!(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                I32Const(0),
            ]);
            header!();
            c.extend([
                call!(COMPONENT, "isPaintingForPrint", "()Z"),
                I32Eqz,
                LocalGet(1),
            ]);
            c.extend([LocalGet(0), base!(BASIC, "getSelectedColumnIndex", "()I")]);
            c.extend([I32Eq, I32And, If(BlockType::Result(ValType::I32))]);
            header!();
            c.extend([
                call!(AWT, "hasFocus", "()Z"),
                Else,
                I32Const(0),
                End,
                I32Const(-1),
                LocalGet(1),
                call!(RENDERER, "getTableCellRendererComponent", RENDER),
            ]);
        }
        (BASIC, "cellAt") => {
            locals.push(PAYLOAD);
            init!(POINT, "(II)V", 3, LocalGet(1), LocalGet(2));
            header!();
            c.extend([
                LocalGet(3),
                call!(HEADER, "columnAtPoint", "(Ljava/awt/Point;)I"),
            ]);
        }
        (BASIC, "drawCell") => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(2), I32Const(0), I32LtS, If(EMPTY), LocalGet(1)]);
            header!();
            c.push(LocalSet(7));
            c.extend([
                LocalGet(2),
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(7),
                call!(AWT, "getParent", PARENT),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                call!(AWT, "getParent", PARENT),
                LocalSet(7),
                End,
                End,
                LocalGet(7),
                call!(AWT, "getBackground", GET_BG),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                call!(G, "fillRect", "(IIII)V"),
                Return,
                End,
            ]);
            pane!();
            c.extend([
                LocalGet(1),
                LocalGet(0),
                LocalGet(2),
                base!(BASIC, "getHeaderRenderer", GET_CELL),
            ]);
            header!();
            c.extend([
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                I32Const(1),
                call!(renderer::PANE, "paintComponent", renderer::VALIDATE),
            ]);
        }
        (BASIC, "paint") => {
            locals.push(PAYLOAD);
            let ints = l.classes.load("[I")?;
            c.extend([I32Const(4), l.new_array(ints), LocalSet(3)]);
            for (i, name) in ["x", "y", "width", "height"].into_iter().enumerate() {
                c.extend([
                    LocalGet(3),
                    cast(ints),
                    I32Const(i as i32),
                    I32Const(read_slot(l, class, m, RECT, name, "I")? as i32),
                    ArraySet(ints),
                ]);
            }
            c.push(LocalGet(0));
            header!();
            c.push(LocalGet(1));
            columns!();
            header!();
            c.extend([
                call!(HEADER, "getDraggedColumn", GET_COLUMN),
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
            ]);
            header!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalGet(3),
                cast(ints),
                RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                private!("cellAt", "(II)I"),
                RefFunc(vf!(HEADER, "getHeaderRect", HEADER_RECT)),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, "getWidth", "()I")),
                private!("drawCell", ui::DRAW),
                RefFunc(vf!(HEADER, "getDraggedDistance", "()I")),
                Call(l.import(Import::SwingTableHeaderPaint)),
            ]);
            pane!();
            c.push(call!(CONTAINER, "removeAll", "()V"));
        }
        (BASIC, "measureCell") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                base!(BASIC, "getHeaderRenderer", GET_CELL),
                LocalTee(4),
                call!(AWT, "getPreferredSize", SIZE),
                LocalSet(5),
                LocalGet(2),
                If(BlockType::Result(ValType::I32)),
                LocalGet(4),
            ]);
            member!(DIM, "width", 5);
            c.extend([LocalGet(3), call!(AWT, "getBaseline", "(II)I"), Else]);
            member!(DIM, "height", 5);
            c.push(End);
        }
        (BASIC, "hasTitle") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                call!("java/lang/String", "isEmpty", "()Z"),
                I32Eqz,
            ]);
        }
        (BASIC, "getPreferredSize" | "getMinimumSize" | "getMaximumSize" | "getBaseline") => {
            let baseline = k == "getBaseline";
            let width = match k {
                "getMinimumSize" => "getMinWidth",
                "getMaximumSize" => "getMaxWidth",
                _ => "getPreferredWidth",
            };
            locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
            if baseline {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    base!(spec::UI, k, d),
                    Drop,
                ]);
            }
            c.push(LocalGet(0));
            columns!();
            c.push(I32Const(baseline as i32));
            if baseline {
                c.extend([I32Const(0), I32Const(0), LocalGet(3)]);
            } else {
                header!();
                c.extend([
                    call!(HEADER, "getTable", GET_TABLE),
                    LocalTee(n),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(n),
                    call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(n),
                    End,
                ]);
                for key in ["left", "right"] {
                    c.extend([
                        LocalGet(n),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(0),
                        Else,
                    ]);
                    member!(INSETS, key, n);
                    c.push(End);
                }
                c.push(I32Const(0));
            }
            c.extend([
                RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, width, "()I")),
                RefFunc(vf!(COLUMN, "getHeaderRenderer", GET_RENDERER)),
                private!("measureCell", "(III)I"),
                private!("hasTitle", ui::TITLE),
                Call(l.import(Import::SwingTableHeaderSize)),
            ]);
            if baseline {
                c.push(Drop);
            } else {
                c.extend([LocalSet(n + 2), LocalSet(n + 1)]);
                init!(DIM, "(II)V", n, LocalGet(n + 1), LocalGet(n + 2));
                c.push(LocalGet(n));
            }
        }
        (HEADER_RENDERER, "getColumnSortOrder") => {
            locals.push(PAYLOAD);
            c.extend([
                Block(EMPTY),
                LocalGet(0),
                RefIsNull,
                BrIf(0),
                LocalGet(0),
                call!(TABLE, "getRowSorter", table_sort::GET),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
                LocalGet(2),
                call!(sorter::SORTER, "getSortKeys", "()Ljava/util/List;"),
                LocalTee(2),
                call!("java/util/List", "size", "()I"),
                I32Eqz,
                BrIf(0),
                LocalGet(2),
                I32Const(0),
                call!("java/util/List", "get", "(I)Ljava/lang/Object;"),
                LocalTee(2),
                call!(sorter::KEY, "getColumn", "()I"),
                LocalGet(0),
                LocalGet(1),
                call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                I32Ne,
                BrIf(0),
                LocalGet(2),
                call!(sorter::KEY, "getSortOrder", "()Ljavax/swing/SortOrder;"),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        (HEADER_RENDERER, "setHorizontalTextPosition") => {
            put!("horizontalTextPositionSet", "Z", I32Const(1));
            c.extend([LocalGet(0), LocalGet(1), base!(DEFAULT_RENDERER, k, d)]);
        }
        (HEADER_RENDERER | ui::SYNTH_RENDERER, "getTableCellRendererComponent") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            if owner == ui::SYNTH_RENDERER {
                c.extend([
                    LocalGet(0),
                    lit!("Table.sortOrder"),
                    LocalGet(1),
                    LocalGet(6),
                    Call(l.call(
                        class,
                        &method(HEADER_RENDERER, "getColumnSortOrder", ui::SORT_ORDER),
                        false,
                    )?),
                    LocalTee(7),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    lit!("UNSORTED"),
                    Else,
                    LocalGet(7),
                    call!("java/lang/Enum", "name", "()Ljava/lang/String;"),
                    End,
                    call!(
                        COMPONENT,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(6),
                    base!(HEADER_RENDERER, k, d),
                ]);
            } else {
                c.extend([
                    Block(EMPTY),
                    LocalGet(1),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(1),
                    call!(TABLE, "getTableHeader", GET_HEADER),
                    LocalTee(7),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                for (getter, setter, focus) in [
                    (
                        "getForeground",
                        "setForeground",
                        "TableHeader.focusCellForeground",
                    ),
                    (
                        "getBackground",
                        "setBackground",
                        "TableHeader.focusCellBackground",
                    ),
                ] {
                    c.extend([LocalGet(0), LocalGet(4), If(BlockType::Result(PAYLOAD))]);
                    lookup!(focus, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;");
                    c.extend([
                        Else,
                        RefNull(NULL_REF),
                        End,
                        LocalTee(8),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(7),
                        call!(AWT, getter, COLOR),
                        Else,
                        LocalGet(8),
                        End,
                        call!(AWT, setter, "(Ljava/awt/Color;)V"),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(7),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                    call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                    LocalGet(7),
                    call!(COMPONENT, "isPaintingForPrint", "()Z"),
                    BrIf(1),
                    End,
                    LocalGet(1),
                    call!(TABLE, "getRowSorter", table_sort::GET),
                    RefIsNull,
                    BrIf(0),
                ]);
                get!("horizontalTextPositionSet", "Z");
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(10),
                    call!(HEADER_RENDERER, "setHorizontalTextPosition", "(I)V"),
                    End,
                    LocalGet(1),
                    LocalGet(6),
                    Call(l.call(
                        class,
                        &method(HEADER_RENDERER, "getColumnSortOrder", ui::SORT_ORDER),
                        false,
                    )?),
                    LocalTee(8),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(8),
                    call!("java/lang/Enum", "ordinal", "()I"),
                    LocalSet(10),
                ]);
                for (i, icon) in [
                    "Table.ascendingSortIcon",
                    "Table.descendingSortIcon",
                    "Table.naturalSortIcon",
                ]
                .into_iter()
                .enumerate()
                {
                    c.extend([LocalGet(10), I32Const(i as i32), I32Eq, If(EMPTY)]);
                    lookup!(icon, "getIcon", "(Ljava/lang/Object;)Ljavax/swing/Icon;");
                    c.extend([LocalSet(9), End]);
                }
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    call!(DEFAULT_RENDERER, "setValue", "(Ljava/lang/Object;)V"),
                    LocalGet(0),
                    LocalGet(9),
                    call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                    LocalGet(0),
                    cast(class),
                    LocalGet(9),
                    store(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            HEADER_RENDERER,
                            "sortArrow",
                            "Ljavax/swing/Icon;",
                        )?,
                    ),
                    LocalGet(0),
                    LocalGet(4),
                    If(BlockType::Result(PAYLOAD)),
                ]);
                lookup!(
                    "TableHeader.focusCellBorder",
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                );
                c.extend([
                    Else,
                    RefNull(NULL_REF),
                    End,
                    LocalTee(8),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                lookup!(
                    "TableHeader.cellBorder",
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                );
                c.extend([
                    Else,
                    LocalGet(8),
                    End,
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    LocalGet(0),
                ]);
            }
        }
        (HEADER, "getPreferredSize") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                base!(COMPONENT, k, d),
                LocalSet(1),
                Block(EMPTY),
                LocalGet(0),
                call!(AWT, "isPreferredSizeSet", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(0),
                call!(HEADER, "getUI", spec::GET_UI),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
                LocalGet(2),
                LocalGet(0),
                call!(laf::UI, k, ui::SIZE),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                cast(l.classes.load(DIM)?),
            ]);
            member!(DIM, "width", 2);
            c.extend([
                store(l.classes.load(DIM)?, slot(l, class, m, DIM, "width", "I")?),
                End,
                LocalGet(1),
            ]);
        }
        _ => bail!("unknown table header paint method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
