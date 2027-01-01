//! JTable editor callbacks. Preserve application overrides and guest identity.
use super::*;
use unjw_swing::api::{
    column::{CELL, COL_GET, COLUMN, COLUMN_MODEL, EDITOR},
    component::{ABSTRACT_BUTTON, CHECK, COMPONENT},
    editor::{DEFAULT, FROM_TABLE, ON_EVENT, READ_VALUE},
    size::SEQUENCE,
    table::TABLE_EVENT,
    table_edit::{EDIT, *},
    text::INPUT,
    views::{GET_COLUMNS, TABLE},
};
use unjw_swing::table_view::editing::{EndEdit, NUMBER_TYPES};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const INSETS: &str = "java/awt/Insets";
const POINT: &str = "java/awt/Point";
const RECTANGLE: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
const MOUSE: &str = "java/awt/event/MouseEvent";
const MAP: &str = "java/util/Hashtable";
const OBJ: &str = "Ljava/lang/Object;";
const ORIENT: &str = "java/awt/ComponentOrientation";
const READ_ORIENT: &str = "()Ljava/awt/ComponentOrientation;";
const READ_CLASS: &str = "(I)Ljava/lang/Class;";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CELL | EDITOR | COLUMN_MODEL),
            )?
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($name:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $name, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$d:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, owner, $name, $d)?),
            ])
        };
    }
    macro_rules! measure {
        ($type:expr,$i:expr,$key:expr) => {
            field(
                l.classes.load($type)?,
                read_slot(l, class, m, $type, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("table editor dependency")?;
        c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
    }}}
    macro_rules! parent{($t:expr,$d:expr $(,$v:expr)*)=>{{
        let ty=l.classes.load($t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,class)?.context("table editor base")?;
        c.extend([LocalGet(0),$($v,)*Call(ctor)]);
    }}}
    macro_rules! mirror {
        ($name:expr) => {{
            let id = l.classes.load($name)?;
            Call(l.class_mirror(id).1)
        }};
    }
    macro_rules! cols {
        () => {
            c.extend([LocalGet(0), call!(TABLE, "getColumnModel", GET_COLUMNS)])
        };
    }
    macro_rules! ltr {
        () => {
            c.extend([
                LocalGet(0),
                call!(AWT, "getComponentOrientation", READ_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! resize {
        () => {
            c.extend([LocalGet(0), call!(TABLE, "resizeAndRepaint", "()V")])
        };
    }
    match key {
        "<init>" if owner == NUMERIC => {
            parent!(GENERIC, "()V");
            c.extend([
                LocalGet(0),
                call!(DEFAULT, "getComponent", COMPONENT_READ),
                I32Const(11),
                call!(INPUT, "setHorizontalAlignment", "(I)V"),
            ]);
        }
        "<init>" if owner == GENERIC => {
            locals.push(PAYLOAD);
            init!(INPUT, "()V", 1);
            parent!(DEFAULT, "(Ljavax/swing/JTextField;)V", LocalGet(1));
            c.extend([
                LocalGet(1),
                lit!("Table.editor"),
                call!(AWT, "setName", "(Ljava/lang/String;)V"),
            ]);
        }
        "<init>" if owner == BOOLEAN => {
            locals.push(PAYLOAD);
            init!(CHECK, "()V", 1);
            parent!(DEFAULT, "(Ljavax/swing/JCheckBox;)V", LocalGet(1));
            c.extend([
                LocalGet(1),
                I32Const(0),
                call!(ABSTRACT_BUTTON, "setHorizontalAlignment", "(I)V"),
            ]);
        }
        "getTableCellEditorComponent" => {
            locals.push(PAYLOAD);
            put!("value", OBJ, RefNull(NULL_REF));
            c.extend([
                LocalGet(1),
                LocalGet(5),
                call!(TABLE, "getColumnClass", READ_CLASS),
                LocalSet(6),
            ]);
            put!("valueKind", "I", I32Const(-1));
            for (name, kind) in [("java/lang/Object", 0), ("java/lang/String", 0)]
                .into_iter()
                .chain(
                    NUMBER_TYPES
                        .into_iter()
                        .enumerate()
                        .map(|(i, (ty, _))| (ty, i as i32 + 1)),
                )
            {
                c.extend([LocalGet(6), mirror!(name), RefEq, If(EMPTY)]);
                put!("valueKind", "I", I32Const(kind));
                c.push(End);
            }
            get!("valueKind", "I");
            c.extend([
                I32Const(0),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                Call(direct!(DEFAULT, key, d)),
            ]);
        }
        "getCellEditorValue" => get!("value", OBJ),
        "stopCellEditing" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(direct!(DEFAULT, "getCellEditorValue", READ_VALUE)),
                LocalSet(1),
            ]);
            get!("valueKind", "I");
            c.extend([
                LocalGet(1),
                call!("java/lang/String", "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
                LocalGet(1),
            ]);
            for (ty, desc) in NUMBER_TYPES {
                c.push(RefFunc(l.call(
                    class,
                    &method(ty, "valueOf", desc),
                    false,
                )?));
            }
            c.extend([
                Call(l.import(Import::SwingTableEditorValue)),
                LocalSet(1),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            put!("value", OBJ, LocalGet(1));
            c.extend([LocalGet(0), Call(direct!(DEFAULT, key, d))]);
        }
        "createDefaultEditors" => {
            locals.push(PAYLOAD);
            init!(MAP, "()V", 1);
            put!(REGISTRY, MAP_TYPE, LocalGet(1));
            for (name, ty) in [
                ("java/lang/Object", GENERIC),
                ("java/lang/Number", NUMERIC),
                ("java/lang/Boolean", BOOLEAN),
            ] {
                init!(ty, "()V", 1);
                get!(REGISTRY, MAP_TYPE);
                c.extend([
                    mirror!(name),
                    LocalGet(1),
                    call!(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                ]);
            }
        }
        "setDefaultEditor" => {
            c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                call!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                Drop,
                Else,
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                End,
            ]);
        }
        "getDefaultEditor" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "createDefaultEditors", "()V"),
                End,
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                call!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!("java/lang/Class", "getSuperclass", "()Ljava/lang/Class;"),
                call!(TABLE, key, d),
                Return,
                End,
                LocalGet(2),
            ]);
        }
        "getCellEditor" if d == CURRENT => get!("cellEditor", FIELD_EDITOR),
        "getCellEditor" => {
            locals.push(PAYLOAD);
            cols!();
            c.extend([
                LocalGet(2),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                call!(COLUMN, "getCellEditor", CURRENT),
                LocalTee(3),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                LocalGet(0),
                LocalGet(2),
                call!(TABLE, "getColumnClass", READ_CLASS),
                call!(TABLE, "getDefaultEditor", DEFAULT_EDITOR),
                Else,
                LocalGet(3),
                End,
            ]);
        }
        "setCellEditor" => {
            locals.push(PAYLOAD);
            get!("cellEditor", FIELD_EDITOR);
            c.push(LocalSet(2));
            put!("cellEditor", FIELD_EDITOR, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("tableCellEditor"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "getSurrendersFocusOnKeystroke" => get!("surrendersFocusOnKeystroke", "Z"),
        "setSurrendersFocusOnKeystroke" => put!("surrendersFocusOnKeystroke", "Z", LocalGet(1)),
        "getEditingRow" => get!("editingRow", "I"),
        "getEditingColumn" => get!("editingColumn", "I"),
        "setEditingRow" => put!("editingRow", "I", LocalGet(1)),
        "setEditingColumn" => put!("editingColumn", "I", LocalGet(1)),
        "getEditorComponent" => get!("editorComp", COMPONENT_TYPE),
        "isEditing" => {
            get!("cellEditor", FIELD_EDITOR);
            c.extend([RefIsNull, I32Eqz]);
        }
        "setEnabled" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(direct!(COMPONENT, key, d)),
                LocalGet(1),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                Call(direct!(TABLE, "cancelActiveEditor", "()V")),
                End,
            ]);
        }
        "editCellAt" if d == "(II)Z" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            RefNull(NULL_REF),
            call!(TABLE, key, EDIT),
        ]),
        "editCellAt" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            RefFunc(vf!(TABLE, "getCellEditor", CURRENT)),
            RefFunc(vf!(CELL, "stopCellEditing", "()Z")),
            RefFunc(vf!(TABLE, "getRowCount", "()I")),
            RefFunc(vf!(TABLE, "getColumnCount", "()I")),
            RefFunc(direct!(TABLE, "acceptsEditPoint", EDIT)),
            RefFunc(vf!(TABLE, "isCellEditable", "(II)Z")),
            RefFunc(vf!(TABLE, "getCellEditor", EDITOR_AT)),
            RefFunc(vf!(CELL, "isCellEditable", ON_EVENT)),
            RefFunc(vf!(TABLE, "prepareEditor", PREPARE)),
            RefFunc(vf!(TABLE, "removeEditor", "()V")),
            RefFunc(direct!(TABLE, "installCellEditor", INSTALL)),
            RefFunc(vf!(CELL, "addCellEditorListener", LISTEN)),
            Call(l.import(Import::SwingTableEditStart)),
        ]),
        "acceptsEditPoint" => {
            c.extend([
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MOUSE)?)),
                If(EMPTY),
                LocalGet(3),
                call!(MOUSE, "getSource", READ_VALUE),
                LocalGet(0),
                RefEq,
                LocalGet(3),
                call!(MOUSE, "getID", "()I"),
                I32Const(501),
                I32Eq,
                I32And,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                call!(TABLE, "getCellRect", RECT),
                LocalGet(3),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                call!(RECTANGLE, "contains", "(Ljava/awt/Point;)Z"),
                Return,
                End,
                End,
                I32Const(1),
            ]);
        }
        "prepareEditor" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(TABLE, "getValueAt", "(II)Ljava/lang/Object;"),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(TABLE, "isCellSelected", "(II)Z"),
                LocalGet(2),
                LocalGet(3),
                call!(EDITOR, "getTableCellEditorComponent", FROM_TABLE),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                If(EMPTY),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(GENERIC)?)),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BOOLEAN)?)),
                I32Or,
                If(EMPTY),
                LocalGet(4),
                LocalGet(0),
                call!(AWT, "getComponentOrientation", READ_ORIENT),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
                End,
                LocalGet(4),
                call!(COMPONENT, "getNextFocusableComponent", COMPONENT_READ),
                RefIsNull,
                If(EMPTY),
                LocalGet(4),
                LocalGet(0),
                call!(
                    COMPONENT,
                    "setNextFocusableComponent",
                    "(Ljava/awt/Component;)V"
                ),
                End,
                End,
                LocalGet(4),
            ]);
        }
        "installCellEditor" => {
            put!("editorComp", COMPONENT_TYPE, LocalGet(2));
            c.extend([
                LocalGet(2),
                LocalGet(0),
                LocalGet(3),
                LocalGet(4),
                I32Const(0),
                call!(TABLE, "getCellRect", RECT),
                call!(AWT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                LocalGet(0),
                LocalGet(2),
                call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
                LocalGet(2),
                call!(AWT, "validate", "()V"),
                LocalGet(2),
                call!(AWT, "repaint", "()V"),
                LocalGet(0),
                LocalGet(1),
                call!(TABLE, "setCellEditor", SET_EDITOR),
                LocalGet(0),
                LocalGet(3),
                call!(TABLE, "setEditingRow", "(I)V"),
                LocalGet(0),
                LocalGet(4),
                call!(TABLE, "setEditingColumn", "(I)V"),
            ]);
        }
        "editingCanceled" => c.extend([LocalGet(0), call!(TABLE, "removeEditor", "()V")]),
        "editingStopped" | "removeEditor" | "finishActiveEditor" | "cancelActiveEditor" => {
            let op = match key {
                "editingStopped" => EndEdit::Commit,
                "removeEditor" => EndEdit::Remove,
                "finishActiveEditor" => EndEdit::StopOrCancel,
                _ => EndEdit::ForceCancel,
            };
            c.extend([
                LocalGet(0),
                I32Const(op as i32),
                RefFunc(vf!(TABLE, "getCellEditor", CURRENT)),
                RefFunc(vf!(CELL, "getCellEditorValue", READ_VALUE)),
                RefFunc(vf!(TABLE, "setValueAt", "(Ljava/lang/Object;II)V")),
                RefFunc(vf!(TABLE, "removeEditor", "()V")),
                RefFunc(vf!(CELL, "stopCellEditing", "()Z")),
                RefFunc(vf!(CELL, "cancelCellEditing", "()V")),
                RefFunc(vf!(CELL, "removeCellEditorListener", LISTEN)),
                RefFunc(direct!(TABLE, "detachCellEditor", "()V")),
                RefFunc(vf!(TABLE, "getEditingRow", "()I")),
                RefFunc(vf!(TABLE, "getEditingColumn", "()I")),
                Call(l.import(Import::SwingTableEditFinish)),
            ]);
        }
        "detachCellEditor" => {
            locals.push(PAYLOAD);
            get!("editorComp", COMPONENT_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(CONT, "remove", "(Ljava/awt/Component;)V"),
                End,
                LocalGet(0),
                RefNull(NULL_REF),
                call!(TABLE, "setCellEditor", SET_EDITOR),
                LocalGet(0),
                I32Const(-1),
                call!(TABLE, "setEditingColumn", "(I)V"),
                LocalGet(0),
                I32Const(-1),
                call!(TABLE, "setEditingRow", "(I)V"),
            ]);
            put!("editorComp", COMPONENT_TYPE, RefNull(NULL_REF));
            c.extend([LocalGet(0), call!(AWT, "repaint", "()V")]);
        }
        "getRowModel" => {
            locals.push(PAYLOAD);
            get!("rowModel", MODEL);
            c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
            init!(
                SEQUENCE,
                "(II)V",
                1,
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                LocalGet(0),
                call!(TABLE, "getRowHeight", "()I")
            );
            put!("rowModel", MODEL, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "getRowHeight" if d == "()I" => get!("rowHeight", "I"),
        "getRowHeight" => {
            locals.push(PAYLOAD);
            get!("rowModel", MODEL);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                call!(TABLE, key, "()I"),
                Else,
                LocalGet(2),
                LocalGet(1),
                call!(SEQUENCE, "getSize", "(I)I"),
                End,
            ]);
        }
        "getRowMargin" => get!("rowMargin", "I"),
        "setRowHeight" | "setRowMargin" => {
            if key == "setRowHeight" {
                c.extend([
                    LocalGet(if d == "(I)V" { 1 } else { 2 }),
                    I32Const(0),
                    I32LeS,
                    If(EMPTY),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.push(End);
            }
            if d == "(II)V" {
                c.extend([
                    LocalGet(0),
                    Call(direct!(
                        TABLE,
                        "getRowModel",
                        "()Ljavax/swing/SizeSequence;"
                    )),
                    LocalGet(1),
                    LocalGet(2),
                    call!(SEQUENCE, "setSize", d),
                ]);
                resize!();
            } else {
                locals.push(ValType::I32);
                let name = if key == "setRowHeight" {
                    "rowHeight"
                } else {
                    "rowMargin"
                };
                get!(name, "I");
                c.push(LocalSet(2));
                put!(name, "I", LocalGet(1));
                if key == "setRowHeight" {
                    super::properties::mark(l, class, m, &mut c)?;
                    put!("rowModel", MODEL, RefNull(NULL_REF));
                }
                resize!();
                c.extend([
                    LocalGet(0),
                    lit!(name),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;II)V"),
                ]);
            }
        }
        "getIntercellSpacing" => {
            locals.push(PAYLOAD);
            init!(
                DIM,
                "(II)V",
                1,
                LocalGet(0),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                call!(COLUMN_MODEL, "getColumnMargin", "()I"),
                LocalGet(0),
                call!(TABLE, "getRowMargin", "()I")
            );
            c.push(LocalGet(1));
        }
        "setIntercellSpacing" => {
            nonnull(1, l, &mut c);
            c.push(LocalGet(0));
            measure!(DIM, 1, "height");
            c.push(call!(TABLE, "setRowMargin", "(I)V"));
            cols!();
            measure!(DIM, 1, "width");
            c.push(call!(COLUMN_MODEL, "setColumnMargin", "(I)V"));
            resize!();
        }
        "rowAtPoint" | "columnAtPoint" => {
            nonnull(1, l, &mut c);
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            if key == "rowAtPoint" {
                measure!(POINT, 1, "y");
                measure!(INSETS, 2, "top");
                c.extend([
                    I32Sub,
                    LocalTee(3),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                ]);
                get!("rowModel", MODEL);
                c.extend([
                    LocalTee(4),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(3),
                    LocalGet(0),
                    call!(TABLE, "getRowHeight", "()I"),
                    I32DivS,
                    Else,
                    LocalGet(4),
                    LocalGet(3),
                    call!(SEQUENCE, "getIndex", "(I)I"),
                    End,
                    LocalTee(3),
                    LocalGet(0),
                    call!(TABLE, "getRowCount", "()I"),
                    I32GeS,
                    LocalGet(3),
                    I32Const(0),
                    I32LtS,
                    I32Or,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(-1),
                    Else,
                    LocalGet(3),
                    End,
                ]);
            } else {
                cols!();
                ltr!();
                c.push(If(BlockType::Result(ValType::I32)));
                measure!(POINT, 1, "x");
                measure!(INSETS, 2, "left");
                c.extend([I32Sub, Else, LocalGet(0), call!(AWT, "getWidth", "()I")]);
                measure!(INSETS, 2, "right");
                c.push(I32Sub);
                measure!(POINT, 1, "x");
                c.extend([
                    I32Sub,
                    I32Const(1),
                    I32Sub,
                    End,
                    call!(COLUMN_MODEL, "getColumnIndexAtX", "(I)I"),
                ]);
            }
        }
        "getCellRect" => {
            locals.extend([
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ]);
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
                LocalGet(1),
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                I32LtU,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(TABLE, "getRowHeight", "(I)I"),
                LocalSet(5),
            ]);
            get!("rowModel", MODEL);
            c.extend([
                LocalTee(7),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                LocalGet(1),
                LocalGet(5),
                I32Mul,
                Else,
                LocalGet(7),
                LocalGet(1),
                call!(SEQUENCE, "getPosition", "(I)I"),
                End,
                LocalSet(6),
                End,
            ]);
            cols!();
            c.extend([LocalGet(1), LocalGet(2), LocalGet(3)]);
            ltr!();
            c.extend([
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
            ]);
            for k in ["left", "right", "top"] {
                measure!(INSETS, 4, k);
            }
            c.extend([
                LocalGet(0),
                call!(TABLE, "getColumnCount", "()I"),
                LocalGet(5),
                LocalGet(6),
                LocalGet(0),
                call!(TABLE, "getRowMargin", "()I"),
            ]);
            cols!();
            c.extend([
                call!(COLUMN_MODEL, "getColumnMargin", "()I"),
                RefFunc(vf!(COLUMN_MODEL, "getColumn", COL_GET)),
                RefFunc(vf!(COLUMN, "getWidth", "()I")),
                Call(l.import(Import::SwingTableCellBounds)),
                LocalSet(11),
                LocalSet(10),
                LocalSet(9),
                LocalSet(8),
            ]);
            init!(
                RECTANGLE,
                "(IIII)V",
                12,
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                LocalGet(11)
            );
            c.push(LocalGet(12));
        }
        "updateEditingRows" => {
            locals.extend([
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(1),
                Else,
                LocalGet(1),
                call!(TABLE_EVENT, "getFirstRow", "()I"),
                LocalTee(2),
                I32Const(-1),
                I32Eq,
                LocalGet(1),
                call!(TABLE_EVENT, "getType", "()I"),
                LocalTee(3),
                I32Eqz,
                LocalGet(1),
                call!(TABLE_EVENT, "getLastRow", "()I"),
                LocalTee(4),
                I32Const(i32::MAX),
                I32Eq,
                I32And,
                I32Or,
                End,
                If(EMPTY),
            ]);
            put!("rowModel", MODEL, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                Call(direct!(TABLE, "cancelActiveEditor", "()V")),
                Return,
                End,
                LocalGet(3),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(2),
                End,
                LocalGet(4),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "getRowCount", "()I"),
                I32Const(1),
                I32Sub,
                LocalSet(4),
                End,
                LocalGet(4),
                LocalGet(2),
                I32Sub,
                I32Const(1),
                I32Add,
                LocalSet(5),
            ]);
            get!("editingRow", "I");
            c.extend([
                LocalTee(6),
                LocalGet(2),
                I32GeS,
                If(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(6),
                LocalGet(5),
                I32Add,
                call!(TABLE, "setEditingRow", "(I)V"),
                Else,
                LocalGet(6),
                LocalGet(4),
                I32LeS,
                If(EMPTY),
                LocalGet(0),
                Call(direct!(TABLE, "cancelActiveEditor", "()V")),
                Else,
                LocalGet(0),
                LocalGet(6),
                LocalGet(5),
                I32Sub,
                call!(TABLE, "setEditingRow", "(I)V"),
                End,
                End,
                End,
            ]);
            get!("rowModel", MODEL);
            c.extend([
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(7),
                LocalGet(2),
                LocalGet(5),
                LocalGet(0),
                call!(TABLE, "getRowHeight", "()I"),
                call!(SEQUENCE, "insertEntries", "(III)V"),
                Else,
                LocalGet(7),
                LocalGet(2),
                LocalGet(5),
                call!(SEQUENCE, "removeEntries", "(II)V"),
                End,
                End,
            ]);
        }
        _ => bail!("unknown table editor or cell method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
