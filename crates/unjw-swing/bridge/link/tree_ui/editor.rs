//! JTree's editing adapter and the BasicTreeUI callback API share the same
//! editing session so synchronous editor notifications are committed once.
use super::*;
use unjw_swing::{
    api::{
        path::PATH_TYPE,
        tree_ui::{
            editor::{COMP, COMPLETE, HANDLER},
            mouse as spec,
        },
        tree_widget::{
            editing::{EDIT_CALLBACK, EDITOR_TYPE, SET_EDITOR},
            renderer::{RENDERER_TYPE, SET_RENDERER},
        },
    },
    tree_view::editing::Request,
};
const B: &str = ui::BASIC;
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(B, $k, $d)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! finish {
        ($request:expr) => {{
            tree!();
            c.extend([
                I32Const($request as i32),
                call!(TREE, "$tree$editorCallback", EDIT_CALLBACK),
            ]);
        }};
    }
    match k {
        "<init>" => put!("this$0", spec::OWNER, LocalGet(1)),
        "editingStopped" | "editingCanceled" => {
            get!("this$0", spec::OWNER);
            c.extend([
                I32Const(0),
                I32Const(0),
                I32Const(i32::from(k == "editingStopped")),
                own!("completeEditing", COMPLETE),
            ]);
        }
        "createCellEditorListener" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, HANDLER)?;
            let init = l
                .construct(class, &method(HANDLER, "<init>", spec::CTOR), ty, ty)?
                .context("tree cell editor handler")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(1),
            ]);
        }
        "$tree$editorChanged" => {
            put!("editingComponent", COMP, LocalGet(1));
            put!("editingPath", PATH_TYPE, LocalGet(2));
            put!("editingRow", "I", LocalGet(3));
        }
        "installTreeEditor" => {
            put!("stopEditingInCompleteEditing", "Z", I32Const(1));
            c.extend([LocalGet(0), own!("updateRenderer", "()V")]);
        }
        "uninstallTreeEditor" => {
            c.extend([LocalGet(0), own!("completeEditing", "()V")]);
            for (flag, method_name, descriptor) in [
                ("createdRenderer", "setCellRenderer", SET_RENDERER),
                ("createdCellEditor", "setCellEditor", SET_EDITOR),
            ] {
                get!(flag, "Z");
                c.push(If(E));
                tree!();
                c.extend([RefNull(NULL_REF), call!(TREE, method_name, descriptor), End]);
                put!(flag, "Z", I32Const(0));
            }
            put!("cellEditor", EDITOR_TYPE, RefNull(NULL_REF));
            put!("currentCellRenderer", RENDERER_TYPE, RefNull(NULL_REF));
        }
        "completeEditing" => {
            get!("stopEditingInCompleteEditing", "Z");
            c.extend([I32Eqz, If(E), Return, End]);
            get!("editingComponent", COMP);
            c.extend([RefIsNull, If(E), Return, End]);
            if d == "()V" {
                finish!(Request::Complete);
            } else {
                c.extend([LocalGet(1), If(E)]);
                finish!(Request::Stop);
                c.extend([Else, LocalGet(2), If(E)]);
                finish!(Request::Cancel);
                c.extend([Else, LocalGet(3), If(E)]);
                finish!(Request::Stopped);
                c.push(Else);
                finish!(Request::Canceled);
                c.extend([End, End, End]);
            }
        }
        "setEditable" | "setCellEditor" => c.extend([LocalGet(0), own!("updateCellEditor", "()V")]),
        "setCellRenderer" => c.extend([
            LocalGet(0),
            own!("completeEditing", "()V"),
            LocalGet(0),
            own!("updateRenderer", "()V"),
            LocalGet(0),
            own!("updateSize", "()V"),
        ]),
        "updateRenderer" | "updateCellEditor" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let renderer = k == "updateRenderer";
            let (field_name, ty, created, read, write, create, desc) = if renderer {
                (
                    "currentCellRenderer",
                    RENDERER_TYPE,
                    "createdRenderer",
                    "getCellRenderer",
                    "setCellRenderer",
                    "createDefaultCellRenderer",
                    READ_RENDERER,
                )
            } else {
                c.extend([LocalGet(0), own!("completeEditing", "()V")]);
                (
                    "cellEditor",
                    EDITOR_TYPE,
                    "createdCellEditor",
                    "getCellEditor",
                    "setCellEditor",
                    "createDefaultCellEditor",
                    READ_EDITOR,
                )
            };
            tree!();
            c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
            if !renderer {
                c.extend([LocalGet(1), call!(TREE, "isEditable", "()Z"), If(E)]);
            }
            c.extend([
                LocalGet(1),
                call!(TREE, read, desc),
                LocalTee(2),
                RefIsNull,
                If(E),
                LocalGet(0),
                own!(create, desc),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(
                    TREE,
                    write,
                    if renderer { SET_RENDERER } else { SET_EDITOR }
                ),
            ]);
            put!(created, "Z", I32Const(1));
            c.extend([End, Else]);
            get!(field_name, ty);
            c.extend([LocalGet(2), RefEq, I32Eqz, If(E)]);
            put!(created, "Z", I32Const(0));
            c.extend([End, End, End]);
            if !renderer {
                c.push(End);
            }
            put!(field_name, ty, LocalGet(2));
            if renderer {
                c.extend([LocalGet(0), own!("updateCellEditor", "()V")]);
            }
        }
        _ => bail!("unknown tree editor hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
