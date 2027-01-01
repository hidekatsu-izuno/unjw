//! Connect live JTable data, UIResource properties, editors and renderer panes
//! to the Rust traversal in table_view::ui.
use super::*;
mod listeners;
mod mouse;
use unjw_swing::api::{
    column::{COL_GET, COLUMN, COLUMN_MODEL},
    component::COMPONENT,
    laf, renderer, resources, table_edit,
    table_header::{self as header, TABLE_TYPE, paint::RENDERER_PANE},
    table_ui::{self as ui, BASIC, SYNTH},
    transfer::basic as transfer,
    views::{DEFAULT_RENDERER, GET_COLUMNS, RENDER, RENDERER_AT, TABLE},
};
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const RECT: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
const CONTAINER: &str = "java/awt/Container";
const INSETS: &str = "java/awt/Insets";
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const COLOR: &str = "()Ljava/awt/Color;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if matches!(m.class.as_str(), ui::listeners::FOCUS | ui::listeners::KEY)
        || matches!(m.name.as_str(), "createFocusListener" | "createKeyListener")
    {
        return listeners::bind(l, class, m);
    }
    if ui::mouse::handles(&m.class, &m.name) {
        return mouse::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, COLUMN_MODEL | "java/util/Enumeration"),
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
        ($t:expr,$key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, $t, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! table {
        () => {
            get!(BASIC, "table", TABLE_TYPE)
        };
    }
    macro_rules! pane {
        () => {
            get!(BASIC, "rendererPane", RENDERER_PANE)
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
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $d)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("table UI dependency")?;
 c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
}}}
    macro_rules! lookup {
        ($key:expr) => {
            c.extend([
                lit!($key),
                Call(l.call(
                    class,
                    &method(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
            ])
        };
    }
    macro_rules! replaceable {
        ($id:expr) => {{
            c.extend([LocalTee($id), RefIsNull, LocalGet($id)]);
            let resource = l.classes.load(resources::RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([I32Or, If(EMPTY)]);
        }};
    }
    match (owner, k) {
        (TABLE, "getUI") if d == ui::GET_UI => {
            get!(COMPONENT, "ui", "Ljavax/swing/plaf/ComponentUI;")
        }
        (TABLE, "getUI") => c.extend([LocalGet(0), call!(TABLE, "getUI", ui::GET_UI)]),
        (TABLE, "setUI") => {
            get!(COMPONENT, "ui", "Ljavax/swing/plaf/ComponentUI;");
            c.extend([
                LocalGet(1),
                RefEq,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                base!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
                End,
            ]);
        }
        (TABLE, "refreshRenderer") => {
            let editor = unjw_swing::api::editor::DEFAULT;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(editor)?)),
                If(EMPTY),
                LocalGet(1),
                call!(editor, "getComponent", "()Ljava/awt/Component;"),
                LocalSet(1),
                End,
                LocalGet(1),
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
        }
        (TABLE, "updateUI") => {
            locals.extend([PAYLOAD, INT, PAYLOAD]);
            get!(TABLE, "updateInProgress", "Z");
            c.extend([If(EMPTY), Return, End]);
            put!("updateInProgress", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                LocalSet(1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                call!(COLUMN_MODEL, "getColumnCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalSet(3),
            ]);
            for (key, desc) in [
                ("getCellRenderer", header::GET_RENDERER),
                ("getCellEditor", table_edit::CURRENT),
                ("getHeaderRenderer", header::GET_RENDERER),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    call!(COLUMN, key, desc),
                    base!(TABLE, "refreshRenderer", "(Ljava/lang/Object;)V"),
                ]);
            }
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            for registry in ["defaultRenderersByColumnClass", table_edit::REGISTRY] {
                get!(TABLE, registry, table_edit::MAP_TYPE);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(
                        "java/util/Hashtable",
                        "elements",
                        "()Ljava/util/Enumeration;"
                    ),
                    LocalSet(1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(1),
                    call!("java/util/Enumeration", "hasMoreElements", "()Z"),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        "java/util/Enumeration",
                        "nextElement",
                        "()Ljava/lang/Object;"
                    ),
                    base!(TABLE, "refreshRenderer", "(Ljava/lang/Object;)V"),
                    Br(0),
                    End,
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                call!(TABLE, "getTableHeader", header::GET_HEADER),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                call!(header::HEADER, "updateUI", "()V"),
                End,
                End,
                LocalGet(0),
                base!(TABLE, "configureEnclosingScrollPaneUI", "()V"),
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                call!(TABLE, "setUI", ui::SET_UI),
            ]);
            put!("updateInProgress", "Z", I32Const(0));
        }
        (BASIC | SYNTH, "createUI") => {
            locals.push(PAYLOAD);
            init!(owner, "()V", 1);
            c.push(LocalGet(1));
        }
        (BASIC | SYNTH, "<init>") => {
            let parent = if owner == BASIC { ui::UI } else { BASIC };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("table UI parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        (BASIC, "installUI") => {
            locals.push(PAYLOAD);
            put!("table", TABLE_TYPE, LocalGet(1));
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
            ]);
            table!();
            c.extend([
                I32Const(1),
                Call(l.call(
                    class,
                    &method(transfer::TABLE_HANDLER, "install", transfer::INSTALL),
                    false,
                )?),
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
            table!();
            pane!();
            c.push(call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"));
            put!("rendererPane", RENDERER_PANE, RefNull(NULL_REF));
            put!("table", TABLE_TYPE, RefNull(NULL_REF));
        }
        (BASIC, "uninstallDefaults") => {
            table!();
            c.extend([
                I32Const(0),
                Call(l.call(
                    class,
                    &method(transfer::TABLE_HANDLER, "install", transfer::INSTALL),
                    false,
                )?),
            ]);
        }
        (BASIC | SYNTH, "installDefaults") => {
            locals.push(PAYLOAD);
            table!();
            c.extend([lit!("Table.background"),lit!("Table.foreground"),lit!("Table.font"),
 Call(l.call(class,&method(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),false)?)]);
            table!();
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
            for (key, property, fallback) in [
                (
                    "SelectionBackground",
                    "Table.selectionBackground",
                    "textHighlight",
                ),
                (
                    "SelectionForeground",
                    "Table.selectionForeground",
                    "textHighlightText",
                ),
                ("GridColor", "Table.gridColor", "Table.foreground"),
            ] {
                table!();
                c.push(call!(TABLE, &format!("get{key}"), COLOR));
                replaceable!(1);
                lookup!(property);
                c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
                if key == "GridColor" && owner == BASIC {
                    init!(
                        "javax/swing/plaf/ColorUIResource",
                        "(I)V",
                        1,
                        I32Const(0x808080)
                    );
                } else {
                    lookup!(fallback);
                    c.push(LocalSet(1));
                    if key == "GridColor" {
                        c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                        init!(
                            "javax/swing/plaf/ColorUIResource",
                            "(I)V",
                            1,
                            I32Const(0x808080)
                        );
                        c.push(End);
                    }
                }
                c.push(End);
                table!();
                c.extend([
                    LocalGet(1),
                    call!(TABLE, &format!("set{key}"), "(Ljava/awt/Color;)V"),
                    End,
                ]);
            }
            if owner == SYNTH {
                for (field_name, getter) in [
                    ("showHorizLines", "getShowHorizontalLines"),
                    ("showVertLines", "getShowVerticalLines"),
                ] {
                    c.extend([LocalGet(0), cast(class)]);
                    table!();
                    c.extend([
                        call!(TABLE, getter, "()Z"),
                        store(class, slot(l, class, m, SYNTH, field_name, "Z")?),
                    ]);
                }
                table!();
                c.extend([
                    lit!("Table.showGrid"),
                    Call(l.call(
                        class,
                        &method(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                        false,
                    )?),
                    call!(TABLE, "setShowGrid", "(Z)V"),
                ]);
                c.extend([
                    lit!("Table.intercellSpacing"),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "getDimension",
                            "(Ljava/lang/Object;)Ljava/awt/Dimension;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                init!(DIM, "(II)V", 1, I32Const(0), I32Const(0));
                c.push(End);
                table!();
                c.extend([
                    LocalGet(1),
                    call!(TABLE, "setIntercellSpacing", "(Ljava/awt/Dimension;)V"),
                    LocalGet(0),
                ]);
                table!();
                c.push(base!(
                    SYNTH,
                    "updateStyle",
                    unjw_swing::api::button_ui::UI_ARG
                ));
            }
        }
        (SYNTH, "uninstallDefaults") => {
            c.push(LocalGet(0));
            table!();
            c.push(base!(
                SYNTH,
                "clearStyle",
                unjw_swing::api::button_ui::UI_ARG
            ));
            c.extend([LocalGet(0), base!(BASIC, "uninstallDefaults", "()V")]);
            for (field_name, setter) in [
                ("showHorizLines", "setShowHorizontalLines"),
                ("showVertLines", "setShowVerticalLines"),
            ] {
                table!();
                get!(SYNTH, field_name, "Z");
                c.push(call!(TABLE, setter, "(Z)V"));
            }
        }
        (BASIC, "indexAt") => {
            locals.push(PAYLOAD);
            // Modes 0 and 1 hit-test a point. The remaining calls retrieve
            // the current drag state from the header and live column model.
            c.extend([LocalGet(3), I32Const(2), I32GeS, If(EMPTY)]);
            table!();
            c.extend([
                call!(TABLE, "getTableHeader", header::GET_HEADER),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                I32Const(4),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                call!(header::HEADER, "getDraggedDistance", "()I"),
                Return,
                End,
                LocalGet(4),
                call!(header::HEADER, "getDraggedColumn", header::GET_COLUMN),
                LocalSet(4),
                LocalGet(3),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                Return,
                End,
            ]);
            table!();
            c.extend([
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                LocalGet(1),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                LocalGet(4),
                RefEq,
                Return,
                End,
            ]);
            init!("java/awt/Point", "(II)V", 4, LocalGet(1), LocalGet(2));
            c.extend([LocalGet(3), If(BlockType::Result(INT))]);
            table!();
            c.extend([
                LocalGet(4),
                call!(TABLE, "columnAtPoint", "(Ljava/awt/Point;)I"),
                Else,
            ]);
            table!();
            c.extend([
                LocalGet(4),
                call!(TABLE, "rowAtPoint", "(Ljava/awt/Point;)I"),
                End,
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
            table!();
            c.extend([
                LocalGet(1),
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalGet(3),
                cast(ints),
            ]);
            for (ty, key) in [
                (TABLE, "getRowCount"),
                (TABLE, "getColumnCount"),
                (AWT, "getWidth"),
                (AWT, "getHeight"),
            ] {
                table!();
                c.push(call!(ty, key, "()I"));
            }
            table!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            ]);
            table!();
            c.push(call!(TABLE, "getShowHorizontalLines", "()Z"));
            table!();
            c.extend([
                call!(TABLE, "getShowVerticalLines", "()Z"),
                I32Const(1),
                I32Shl,
                I32Or,
                LocalGet(0),
            ]);
            let synth = l.classes.load(SYNTH)?;
            l.type_test(synth, &mut c);
            c.extend([
                I32Const(2),
                I32Shl,
                I32Or,
                private!("indexAt", "(III)I"),
                RefFunc(vf!(TABLE, "getCellRect", table_edit::RECT)),
                private!("drawCell", ui::DRAW),
                Call(l.import(Import::SwingTablePaint)),
            ]);
            pane!();
            c.push(call!(CONTAINER, "removeAll", "()V"));
        }
        (BASIC, "drawCell") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(2), I32Const(0), I32LtS, If(EMPTY), LocalGet(1)]);
            c.extend([
                LocalGet(2),
                I32Const(-1),
                I32Eq,
                If(BlockType::Result(PAYLOAD)),
            ]);
            table!();
            c.extend([call!(TABLE, "getGridColor", COLOR), Else]);
            table!();
            c.extend([
                LocalSet(8),
                LocalGet(2),
                I32Const(-2),
                I32Eq,
                If(EMPTY),
                LocalGet(8),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(9),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(9),
                LocalSet(8),
                End,
                End,
                LocalGet(8),
                call!(AWT, "getBackground", COLOR),
                End,
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                call!(G, "fillRect", "(IIII)V"),
                Return,
                End,
            ]);
            table!();
            c.extend([call!(TABLE, "isEditing", "()Z"), If(EMPTY)]);
            table!();
            c.extend([call!(TABLE, "getEditingRow", "()I"), LocalGet(2), I32Eq]);
            table!();
            c.extend([
                call!(TABLE, "getEditingColumn", "()I"),
                LocalGet(3),
                I32Eq,
                I32And,
                If(EMPTY),
            ]);
            table!();
            c.extend([
                call!(TABLE, "getEditorComponent", table_edit::COMPONENT_READ),
                LocalTee(8),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                call!(AWT, "setBounds", "(IIII)V"),
                LocalGet(8),
                call!(AWT, "validate", "()V"),
                Return,
                End,
                End,
            ]);
            table!();
            table!();
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(TABLE, "getCellRenderer", RENDERER_AT),
                LocalGet(2),
                LocalGet(3),
                call!(
                    TABLE,
                    "prepareRenderer",
                    "(Ljavax/swing/table/TableCellRenderer;II)Ljava/awt/Component;"
                ),
                LocalSet(8),
            ]);
            c.push(LocalGet(0));
            let synth = l.classes.load(SYNTH)?;
            l.type_test(synth, &mut c);
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32And,
                I32And,
                If(EMPTY),
                LocalGet(8),
                call!(AWT, "getBackground", COLOR),
            ]);
            replaceable!(9);
            table!();
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(TABLE, "isCellSelected", "(II)Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            lookup!("Table.alternateRowColor");
            c.extend([
                LocalTee(9),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(8),
                LocalGet(9),
                call!(AWT, "setBackground", "(Ljava/awt/Color;)V"),
                End,
                End,
                End,
                End,
            ]);
            pane!();
            c.extend([LocalGet(1), LocalGet(8)]);
            table!();
            c.extend([
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                I32Const(1),
                call!(renderer::PANE, "paintComponent", renderer::VALIDATE),
            ]);
        }
        (BASIC, "getBaselineResizeBehavior") => {
            let kind =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(kind);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                base!(ui::UI, k, d),
                Drop,
                Call(l.initialize(id)),
                GlobalGet(l.object_constant(kind, "CONSTANT_ASCENT").index),
            ]);
        }
        (BASIC, "getBaseline") => {
            locals.extend([PAYLOAD, INT]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                base!(ui::UI, k, d),
                Drop,
            ]);
            init!(DEFAULT_RENDERER, "()V", 4);
            c.push(LocalGet(4));
            table!();
            c.extend([
                lit!("a"),
                I32Const(0),
                I32Const(0),
                I32Const(-1),
                I32Const(-1),
                call!(DEFAULT_RENDERER, "getTableCellRendererComponent", RENDER),
                LocalTee(4),
            ]);
            table!();
            c.extend([
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(4),
                I32Const(i32::MAX),
            ]);
            table!();
            c.push(call!(TABLE, "getRowHeight", "()I"));
            table!();
            c.extend([
                call!(TABLE, "getRowMargin", "()I"),
                LocalTee(5),
                I32Sub,
                call!(AWT, "getBaseline", "(II)I"),
                LocalGet(5),
                I32Const(2),
                I32DivS,
                I32Add,
            ]);
        }
        (BASIC, "getPreferredSize" | "getMinimumSize" | "getMaximumSize") => {
            locals.extend([PAYLOAD, PAYLOAD, INT, INT, INT]);
            let width = match k {
                "getMinimumSize" => "getMinWidth",
                "getMaximumSize" => "getMaxWidth",
                _ => "getPreferredWidth",
            };
            table!();
            c.extend([
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            table!();
            c.push(call!(TABLE, "getColumnModel", GET_COLUMNS));
            member!(INSETS, "left", 2);
            member!(INSETS, "right", 2);
            c.extend([
                I32Add,
                RefFunc(vf!(COLUMN_MODEL, "getColumnCount", "()I")),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, width, "()I")),
                Call(l.import(Import::SwingTableExtent)),
                LocalSet(5),
            ]);
            table!();
            c.extend([call!(TABLE, "getColumnCount", "()I"), LocalSet(4)]);
            table!();
            c.extend([
                call!(TABLE, "getRowCount", "()I"),
                LocalTee(6),
                I32Const(0),
                I32GtS,
                LocalGet(4),
                I32Const(0),
                I32GtS,
                I32And,
                If(BlockType::Result(INT)),
            ]);
            table!();
            c.extend([
                LocalGet(6),
                I32Const(1),
                I32Sub,
                I32Const(0),
                I32Const(1),
                call!(TABLE, "getCellRect", table_edit::RECT),
                LocalSet(3),
            ]);
            member!(RECT, "y", 3);
            member!(RECT, "height", 3);
            c.extend([I32Add, Else]);
            member!(INSETS, "top", 2);
            c.push(End);
            member!(INSETS, "bottom", 2);
            c.extend([I32Add, LocalSet(6)]);
            init!(DIM, "(II)V", 3, LocalGet(5), LocalGet(6));
            c.push(LocalGet(3));
        }
        _ => bail!("unknown table UI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
