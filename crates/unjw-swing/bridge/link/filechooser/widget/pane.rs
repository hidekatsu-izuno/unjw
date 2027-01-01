//! FilePane uses one shared selection model and retains each view after
//! creation, so changing the presentation never discards a user's selection.
use super::*;
use unjw_swing::api::{
    combo,
    component::{LABEL, PANEL},
    filechooser::widget::{
        actions as a, defaults as def, directory as dir, metal as controls, pane as p,
    },
    jlist, selection, views,
};
mod actions;
mod model;
mod views_ui;
const CONTAINER: &str = "java/awt/Container";
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const SCROLL: &str = "javax/swing/JScrollPane";
const OBJ: BlockType = BlockType::Result(PAYLOAD);
const I: BlockType = BlockType::Result(INT);
const SELECTION: &str = "javax/swing/ListSelectionModel";
const EVENT: &str = "java/beans/PropertyChangeEvent";
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
const STRING: &str = "java/lang/String";
const ELEMENT: &str = "(I)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(n, p::VIEW | p::COMMAND | p::FILTERS)
        || matches!(
            k,
            "getActions"
                | "createActionMap"
                | "addActionsToMap"
                | "getViewTypeAction"
                | "getViewMenu"
                | "getComponentPopupMenu"
                | "installFilterKeys"
        )
    {
        return actions::bind(l, class, m);
    }
    if matches!(n, p::MODEL | p::RENDERER | p::HANDLER) {
        return model::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if k != "usesShellFolder" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, p::ACCESS | SELECTION),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(p::PANE, $k, $d)])
        };
    }
    macro_rules! access {
        ($k:expr,$d:expr) => {{
            get!("fileChooserUIAccessor", p::ACCESS_REF);
            c.push(call!(p::ACCESS, $k, $d));
        }};
    }
    if matches!(n, p::METAL_ACCESS | p::SYNTH_ACCESS) {
        let (ty, owner) = if n == p::METAL_ACCESS {
            (controls::OWNER, METAL)
        } else {
            (controls::synth::OWNER, SYNTH_IMPL)
        };
        if k == "<init>" {
            put!("this$0", ty, LocalGet(1));
        } else {
            get!("this$0", ty);
            if k == "createDoubleClickListener" {
                c.push(LocalGet(1));
            }
            c.push(call!(owner, &format!("pane${k}"), d));
        }
    } else if let Some(key) = k.strip_prefix("pane$") {
        match key {
            "createList" | "createDetailsView" if n == SYNTH_IMPL => c.push(RefNull(NULL_REF)),
            "createList" | "createDetailsView" => c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(BASIC, "getFileChooser", p::GET_BOX),
                call!(METAL, key, controls::components::MAKE_PANEL),
            ]),
            "createDoubleClickListener" => c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(BASIC, "getFileChooser", p::GET_BOX),
                LocalGet(1),
                call!(BASIC, key, dir::CLICK),
            ]),
            "createListSelectionListener" => c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(BASIC, "getFileChooser", p::GET_BOX),
                call!(BASIC, key, dir::SELECTION),
            ]),
            _ => c.extend([LocalGet(0), call!(BASIC, key, d)]),
        }
    } else {
        match k {
            "<init>" => {
                locals.push(PAYLOAD);
                let ty = l.allocate(class, "java/awt/BorderLayout")?;
                let init = l
                    .construct(
                        class,
                        &method("java/awt/BorderLayout", "<init>", "()V"),
                        ty,
                        ty,
                    )?
                    .context("pane layout")?;
                let parent = l.classes.load(PANEL)?;
                let ctor = l
                    .construct(
                        class,
                        &method(PANEL, "<init>", "(Ljava/awt/LayoutManager;)V"),
                        parent,
                        class,
                    )?
                    .context("file pane")?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(2),
                    Call(init),
                    LocalGet(0),
                    LocalGet(2),
                    Call(ctor),
                ]);
                put!("fileChooserUIAccessor", p::ACCESS_REF, LocalGet(1));
                put!("viewType", "I", I32Const(-1));
                own!("installDefaults", "()V");
                own!("createActionMap", "()V");
            }
            "getFileChooser"
            | "getModel"
            | "isDirectorySelected"
            | "getDirectory"
            | "createListSelectionListener" => access!(k, d),
            "getNewFolderAction" => {
                locals.push(PAYLOAD);
                get!("newFolderAction", a::ACTION_TYPE);
                c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
                access!(k, d);
                c.push(LocalSet(1));
                put!("newFolderAction", a::ACTION_TYPE, LocalGet(1));
                c.extend([End, LocalGet(1)]);
            }
            "getMouseHandler" => {
                locals.push(PAYLOAD);
                let ty = "Ljavax/swing/internal/FilePane$Handler;";
                get!("handler", ty);
                c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
                let id = l.allocate(class, p::HANDLER)?;
                let ctor = l
                    .construct(class, &method(p::HANDLER, "<init>", p::INNER), id, id)?
                    .context("file mouse")?;
                c.extend([l.new_object(id), LocalTee(1), LocalGet(0), Call(ctor)]);
                put!("handler", ty, LocalGet(1));
                c.extend([End, LocalGet(1)]);
            }
            "installDefaults" => {
                locals.push(INT);
                c.extend([
                    lit!("FileChooser.readOnly"),
                    Call(l.call(
                        class,
                        &method(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                        false,
                    )?),
                    LocalSet(1),
                ]);
                put!("readOnly", "Z", LocalGet(1));
            }
            "uninstallUI" => {
                locals.push(PAYLOAD);
                own!("getModel", dir::GET_MODEL);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(dir::MODEL, "removePropertyChangeListener", PROP),
                    End,
                ]);
            }
            "getViewType" => get!("viewType", "I"),
            "canWrite" => c.extend([
                LocalGet(1),
                call!(FILE, "exists", "()Z"),
                If(I),
                LocalGet(1),
                call!(FILE, "canWrite", "()Z"),
                Else,
                I32Const(0),
                End,
            ]),
            "usesShellFolder" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    lit!("FileChooser.useShellFolder"),
                    call!(
                        COMPONENT,
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(1),
                    RefIsNull,
                    If(I),
                    LocalGet(0),
                    call!(CHOOSER, "getFileSystemView", GET_FS),
                    Call(l.call(class, &method(SYSTEM, "getFileSystemView", GET_FS), false)?),
                    call!(SYSTEM, "equals", "(Ljava/lang/Object;)Z"),
                    Else,
                    LocalGet(1),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    End,
                ]);
            }
            "rescanCurrentDirectory" => {
                own!("getModel", dir::GET_MODEL);
                c.push(call!(dir::MODEL, "validateFileCache", "()V"));
            }
            "clearSelection" => {
                locals.push(PAYLOAD);
                get!("listSelectionModel", p::SELECTION);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    call!(SELECTION, "clearSelection", "()V"),
                    LocalGet(1),
                ]);
                let ty = l.classes.load(selection::SELECTION)?;
                l.type_test(ty, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    I32Const(-1),
                    call!(selection::SELECTION, "moveLeadSelectionIndex", "(I)V"),
                    LocalGet(1),
                    I32Const(-1),
                    call!(SELECTION, "setAnchorSelectionIndex", "(I)V"),
                    End,
                ]);
            }
            "ensureFileIsVisible" => {
                locals.extend([PAYLOAD, INT]);
                own!("getModel", dir::GET_MODEL);
                c.extend([
                    LocalGet(2),
                    call!(dir::MODEL, "indexOf", "(Ljava/lang/Object;)I"),
                    LocalTee(4),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    Return,
                    End,
                ]);
                get!("list", jlist::LTYPE);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(4),
                    call!(jlist::WIDGET, "ensureIndexIsVisible", "(I)V"),
                    End,
                ]);
                get!("detailsTable", p::TABLE);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(3),
                    LocalGet(4),
                    I32Const(0),
                    I32Const(1),
                    call!(views::TABLE, "getCellRect", "(IIZ)Ljava/awt/Rectangle;"),
                    call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            }
            _ => return views_ui::bind(l, class, m),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
