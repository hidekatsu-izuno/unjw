use super::*;
use unjw_swing::api::{
    column::CELL,
    editor::{FROM_TREE, ON_EVENT},
    tree_widget::editing::*,
};
use unjw_swing::tree_view::editing::{Finish, Request};
const CONT: &str = "java/awt/Container";
const COMP: &str = "Ljava/awt/Component;";
const CELL_LISTEN: &str = "(Ljavax/swing/event/CellEditorListener;)V";
const CHANGE_VALUE: &str = "(Ljavax/swing/tree/TreePath;Ljava/lang/Object;)V";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let owner = m.class.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CELL | TREE_API | EDITOR_API),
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
    macro_rules! direct {
        ($k:expr,$d:expr) => {
            RefFunc(l.special_call(class, &method(TREE, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! publish_editor {
        ($id:expr,$component:expr,$path:expr,$row:expr) => {{
            use unjw_swing::api::tree_ui;
            let basic = l.classes.load(tree_ui::BASIC)?;
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), tree!("getUI", tree_ui::GET_UI), LocalTee($id)]);
            l.type_test(basic, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet($id),
                $component,
                $path,
                $row,
                call!(
                    tree_ui::BASIC,
                    "$tree$editorChanged",
                    tree_ui::editor::CHANGED
                ),
                End,
            ]);
        }};
    }
    macro_rules! complete {
        () => {
            c.extend([
                LocalGet(0),
                I32Const(Request::Complete as i32),
                tree!("editorCallback", EDIT_CALLBACK),
            ])
        };
    }
    macro_rules! listen {
        ($i:expr,$key:expr) => {{
            c.extend([LocalGet($i), RefIsNull, I32Eqz, If(EMPTY), LocalGet($i)]);
            get!("adapter", ADAPTER_TYPE);
            c.extend([call!(CELL, $key, CELL_LISTEN), End]);
        }};
    }
    match k {
        "setEditable" | "setInvokesStopCellEditing" => {
            let name = if k == "setEditable" {
                "editable"
            } else {
                "invokesStopCellEditing"
            };
            locals.push(INT);
            get!(name, "Z");
            c.extend([LocalTee(2), LocalGet(1), I32Eq, If(EMPTY), Return, End]);
            put!(name, "Z", LocalGet(1));
            if k == "setEditable" {
                complete!();
                locals.push(PAYLOAD);
                get!("cellEditor", EDITOR_TYPE);
                c.push(LocalSet(3));
                c.extend([LocalGet(1), If(EMPTY)]);
                use unjw_swing::api::tree_widget::{default_editor as de, renderer as tr};
                locals.push(PAYLOAD);
                let ty = l.allocate(class, de::DEFAULT_EDITOR)?;
                let ctor = l
                    .construct(
                        class,
                        &method(de::DEFAULT_EDITOR, "<init>", de::INIT),
                        ty,
                        ty,
                    )?
                    .context("default tree editor")?;
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    tree!("getCellRenderer", tr::READ_RENDERER),
                    LocalSet(4),
                    l.new_object(ty),
                    LocalTee(3),
                    LocalGet(0),
                    LocalGet(4),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(tr::LABEL_RENDERER)?)),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(4),
                    Else,
                    RefNull(NULL_REF),
                    End,
                    Call(ctor),
                    LocalGet(0),
                    LocalGet(3),
                    tree!("setCellEditor", SET_EDITOR),
                    Else,
                ]);
                listen!(3, "addCellEditorListener");
                c.push(End);
                c.push(Else);
                listen!(3, "removeCellEditorListener");
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                lit!(name),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        "getInvokesStopCellEditing" => get!("invokesStopCellEditing", "Z"),
        "isPathEditable" => c.extend([LocalGet(0), tree!("isEditable", "()Z")]),
        "getCellEditor" => get!("cellEditor", EDITOR_TYPE),
        "setCellEditor" => {
            locals.push(PAYLOAD);
            get!("cellEditor", EDITOR_TYPE);
            c.extend([LocalTee(2), LocalGet(1), RefEq, If(EMPTY), Return, End]);
            complete!();
            put!("cellEditor", EDITOR_TYPE, LocalGet(1));
            c.extend([LocalGet(0), tree!("isEditable", "()Z"), If(EMPTY)]);
            listen!(2, "removeCellEditorListener");
            listen!(1, "addCellEditorListener");
            c.extend([
                End,
                LocalGet(0),
                lit!("cellEditor"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", PROPERTY),
            ]);
        }
        "getEditingPath" => get!("editingPath", PATH_TYPE),
        "activeEditingPath" => {
            get!("selectingEditor", "Z");
            c.extend([If(EMPTY), RefNull(NULL_REF), Return, End]);
            get!("editingPath", PATH_TYPE);
        }
        "activeEditorComponent" => get!("editingComponent", COMP),
        "isEditing" => {
            get!("editingComponent", COMP);
            c.extend([RefIsNull, I32Eqz]);
        }
        "testEditor" => c.extend([
            LocalGet(2),
            If(BlockType::Result(INT)),
            LocalGet(0),
            LocalGet(1),
            call!(CELL, "shouldSelectCell", ON_EVENT),
            Else,
            LocalGet(0),
            LocalGet(1),
            call!(CELL, "isCellEditable", ON_EVENT),
            End,
        ]),
        "startMouseEditing" | "startEditingAtPath" | "stopEditing" | "cancelEditing"
        | "editorCallback" => {
            c.extend([
                LocalGet(0),
                if matches!(k, "startEditingAtPath" | "startMouseEditing") {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                if k == "startMouseEditing" {
                    LocalGet(2)
                } else {
                    RefNull(NULL_REF)
                },
                match k {
                    "startEditingAtPath" | "startMouseEditing" => I32Const(Request::Start as i32),
                    "stopEditing" => I32Const(Request::Stop as i32),
                    "cancelEditing" => I32Const(Request::Cancel as i32),
                    _ => LocalGet(1),
                },
                RefFunc(vf!(TREE, "scrollPathToVisible", PATH_ARG)),
                RefFunc(vf!(TREE, "isVisible", CHECK)),
                direct!("activeEditingPath", GET_PATH),
                RefFunc(vf!(TREE, "getInvokesStopCellEditing", "()Z")),
                RefFunc(vf!(TREE, "getCellEditor", READ_EDITOR)),
                RefFunc(vf!(CELL, "stopCellEditing", "()Z")),
                direct!("finishPathEditor", FINISH),
                RefFunc(vf!(TREE, "isPathEditable", CHECK)),
                RefFunc(vf!(TREE, "getRowForPath", ROW)),
                RefFunc(l.call(class, &method(TREE, "testEditor", EDIT_TEST), false)?),
                direct!("preparePathEditor", PREPARE),
                direct!("attachPathEditor", INSTALL),
                direct!("selectEditingRow", "(I)V"),
                Call(l.import(Import::SwingTreeEdit)),
            ]);
            if !matches!(k, "stopEditing" | "startMouseEditing") {
                c.push(Drop);
            }
        }
        "preparePathEditor" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                LocalGet(2),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalTee(4),
                LocalGet(0),
                LocalGet(2),
                tree!("isPathSelected", CHECK),
                LocalGet(0),
                LocalGet(2),
                tree!("isExpanded", CHECK),
                LocalGet(0),
                tree!("getModel", GET_TREE),
                LocalGet(4),
                call!(TREE_API, "isLeaf", EQ_OBJ),
                LocalGet(3),
                call!(EDITOR_API, "getTreeCellEditorComponent", FROM_TREE),
            ]);
        }
        "attachPathEditor" => {
            put!("editingComponent", COMP, LocalGet(3));
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
            ]);
            put!("editingPath", PATH_TYPE, LocalGet(2));
            publish_editor!(5, LocalGet(3), LocalGet(2), LocalGet(4));
            c.extend([
                LocalGet(3),
                LocalGet(0),
                LocalGet(2),
                tree!(
                    "getPathBounds",
                    unjw_swing::api::tree_widget::geometry::GET_BOUNDS
                ),
                call!("java/awt/Component", "setBounds", "(Ljava/awt/Rectangle;)V"),
            ]);
        }
        "selectEditingRow" => {
            put!("selectingEditor", "Z", I32Const(1));
            c.extend([LocalGet(0), LocalGet(1), tree!("setSelectionRow", "(I)V")]);
            put!("selectingEditor", "Z", I32Const(0));
        }
        "finishPathEditor" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("editingComponent", COMP);
            c.extend([
                LocalSet(3),
                LocalGet(0),
                tree!("getCellEditor", READ_EDITOR),
                LocalTee(4),
                call!(CELL, "getCellEditorValue", OBJ),
                LocalSet(5),
            ]);
            put!("editingComponent", COMP, RefNull(NULL_REF));
            put!("editingPath", PATH_TYPE, RefNull(NULL_REF));
            publish_editor!(6, RefNull(NULL_REF), RefNull(NULL_REF), I32Const(-1));
            c.extend([
                LocalGet(2),
                I32Const(Finish::Cancel as i32),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                call!(CELL, "cancelCellEditing", "()V"),
                End,
                LocalGet(0),
                LocalGet(3),
                call!(CONT, "remove", "(Ljava/awt/Component;)V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
                LocalGet(2),
                I32Const(Finish::Commit as i32),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                tree!("getModel", GET_TREE),
                LocalGet(1),
                LocalGet(5),
                call!(TREE_API, "valueForPathChanged", CHANGE_VALUE),
                End,
            ]);
        }
        _ => bail!("unknown tree editing method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
