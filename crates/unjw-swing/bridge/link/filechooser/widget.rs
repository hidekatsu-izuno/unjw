//! JFileChooser binding. Keep guest File and FileFilter instances intact:
//! filesystem and application callbacks must never run against host paths.
use super::*;
use unjw_swing::api::{
    button::{ACTION_DESC, ACTION_LISTENER},
    component::COMPONENT,
    filechooser::{
        FILE, FILE_MAP, FILE_TEST, FILES, FILTER, FROM_PATH, FS_TYPE, SYSTEM, VIEW,
        widget::{
            ACTION_CMD, ALL, BASIC, BASIC_VIEW, C_FILE_FS, C_PATH_FS, CHANGED, CHOOSER,
            CHOOSER_ARG, CHOOSER_TYPE, CREATE, FILE_ICON, FILE_TEXT, FILE_TYPE, FILTER_TYPE,
            FILTERS, GET_FILE, GET_FILTER, GET_FILTERS, GET_FS, GET_TEXT, GET_UI, GET_VIEW, LIST,
            METAL, PROPS, REMOVE_FILTER, SET_FILE, SET_FILES, SET_FILTER, SET_FS, SET_TEXT, SHOW,
            SYNTH, SYNTH_IMPL, TRAVERSE, UI, UI_ARG, UI_FILTER, UI_TEXT, UI_VIEW, UI_VISIBLE,
            VIEW_TYPE,
        },
    },
    laf,
};
mod directory;
mod metal;
mod pane;
mod ui;
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const VECTOR: &str = "java/util/Vector";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const ACTION_EVENT: &str = "java/awt/event/ActionEvent";
const ADD_FILTER: &str = "addChoosableFileFilter";
const DEL_FILTER: &str = "removeChoosableFileFilter";
const HEADLESS: Builtin =
    Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if unjw_swing::api::filechooser::widget::pane::handles(&m.class, &m.name) {
        return pane::bind(l, class, m);
    }
    if unjw_swing::api::filechooser::widget::metal::handles(&m.class, &m.name) {
        return metal::bind(l, class, m);
    }
    if unjw_swing::api::filechooser::widget::directory::handles(&m.class, &m.name) {
        return directory::bind(l, class, m);
    }
    if m.class != CHOOSER {
        return ui::bind(l, class, m);
    }
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let n = l.signature(d)?.params.len() as u32 + 1;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! invoke {
        ($k:expr,$d:expr) => {
            call!(CHOOSER, $k, $d)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($text:expr) => {
            Call(
                l.string_literal(&$text.encode_utf16().collect::<Vec<_>>())
                    .1,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, CHOOSER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, CHOOSER, $k, $d)?),
            ])
        };
    }
    macro_rules! init{($ty:expr,$d:expr,$i:expr $(,$arg:expr)*)=>{{
 let ty=l.allocate(class,$ty)?;
 let ctor=l.construct(class,&method($ty,"<init>",$d),ty,ty)?.context("file chooser dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($arg,)*Call(ctor)]);
 }}}
    macro_rules! vec_call{($k:expr,$d:expr $(,$arg:expr)*)=>{{
 get!("filters",LIST);c.extend([$($arg,)*call!(VECTOR,$k,$d)]);
 }}}
    macro_rules! snapshot {
        ($i:expr) => {
            c.extend([
                LocalGet(0),
                invoke!("getChoosableFileFilters", GET_FILTERS),
                LocalSet($i),
            ])
        };
    }
    macro_rules! changed {
        ($i:expr) => {
            c.extend([
                LocalGet(0),
                lit!(CHANGED),
                LocalGet($i),
                LocalGet(0),
                invoke!("getChoosableFileFilters", GET_FILTERS),
                call!(COMPONENT, "firePropertyChange", CHANGE),
            ])
        };
    }
    macro_rules! accept_all {
        ($name:expr,$desc:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                invoke!("getAcceptAllFileFilter", GET_FILTER),
                invoke!($name, $desc),
            ])
        };
    }
    macro_rules! copy {
        ($source:expr,$target:expr) => {{
            let arr = l.classes.load(FILES)?;
            c.extend([
                LocalGet($source),
                cast(arr),
                ArrayLen,
                l.new_array(arr),
                LocalTee($target),
                cast(arr),
                I32Const(0),
                LocalGet($source),
                cast(arr),
                I32Const(0),
                LocalGet($source),
                cast(arr),
                ArrayLen,
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
            ]);
        }};
    }
    match k {
        "<init>" => {
            locals.push(PAYLOAD);
            let parent = l.classes.load(COMPONENT)?;
            let ctor = l
                .construct(class, &method(COMPONENT, "<init>", "()V"), parent, class)?
                .context("file chooser component")?;
            c.extend([LocalGet(0), Call(ctor)]);
            init!(VECTOR, "(I)V", n, I32Const(5));
            put!("filters", LIST, LocalGet(n));
            for key in ["controlsShown", "useFileHiding", "useAcceptAllFileFilter"] {
                put!(key, "Z", I32Const(1));
            }
            put!("returnValue", "I", I32Const(-1));
            c.extend([
                LocalGet(0),
                match d {
                    SET_FS => LocalGet(1),
                    C_FILE_FS | C_PATH_FS => LocalGet(2),
                    _ => RefNull(NULL_REF),
                },
                invoke!("setup", SET_FS),
                LocalGet(0),
            ]);
            match d {
                SET_TEXT | C_PATH_FS => {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        RefNull(NULL_REF),
                        Else,
                    ]);
                    get!("fileSystemView", FS_TYPE);
                    c.extend([
                        LocalGet(1),
                        call!(SYSTEM, "createFileObject", FROM_PATH),
                        End,
                    ]);
                }
                SET_FILE | C_FILE_FS => c.push(LocalGet(1)),
                _ => c.push(RefNull(NULL_REF)),
            }
            c.push(invoke!("setCurrentDirectory", SET_FILE));
        }
        "setup" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                stat!(SYSTEM, "getFileSystemView", GET_FS),
                LocalSet(1),
                End,
                LocalGet(0),
                LocalGet(1),
                invoke!("setFileSystemView", SET_FS),
                LocalGet(0),
                invoke!("updateUI", "()V"),
                LocalGet(0),
                invoke!("isAcceptAllFileFilterUsed", "()Z"),
                If(EMPTY),
            ]);
            accept_all!("setFileFilter", SET_FILTER);
            c.extend([
                End,
                LocalGet(0),
                lit!("html.disable"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "getUIClassID" => c.push(lit!("FileChooserUI")),
        "getUI" if d == GET_UI => field(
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
        "getUI" => c.extend([LocalGet(0), invoke!("getUI", GET_UI)]),
        "updateUI" => {
            locals.extend([PAYLOAD, PAYLOAD, INT, PAYLOAD]);
            c.extend([
                LocalGet(0),
                invoke!("isAcceptAllFileFilterUsed", "()Z"),
                If(EMPTY),
                LocalGet(0),
                invoke!("getAcceptAllFileFilter", GET_FILTER),
                LocalSet(1),
                End,
                LocalGet(0),
                stat!(laf::MANAGER, "getUI", laf::GET_UI),
                LocalSet(2),
            ]);
            get!("fileSystemView", FS_TYPE);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                stat!(SYSTEM, "getFileSystemView", GET_FS),
                invoke!("setFileSystemView", SET_FS),
                End,
                LocalGet(0),
                LocalGet(2),
                call!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                LocalGet(0),
                invoke!("isAcceptAllFileFilterUsed", "()Z"),
                If(EMPTY),
                LocalGet(0),
                invoke!("getAcceptAllFileFilter", GET_FILTER),
                LocalSet(2),
            ]);
            vec_call!("indexOf", "(Ljava/lang/Object;)I", LocalGet(1));
            c.extend([
                LocalTee(3),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                invoke!(ADD_FILTER, SET_FILTER),
                Else,
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                invoke!(DEL_FILTER, REMOVE_FILTER),
                Drop,
                Else,
                LocalGet(1),
                LocalGet(2),
                RefEq,
                I32Eqz,
                If(EMPTY),
            ]);
            snapshot!(4);
            vec_call!(
                "setElementAt",
                "(Ljava/lang/Object;I)V",
                LocalGet(2),
                LocalGet(3)
            );
            c.extend([
                LocalGet(0),
                invoke!("getFileFilter", GET_FILTER),
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                invoke!("setFileFilter", SET_FILTER),
                End,
            ]);
            changed!(4);
            c.extend([End, End, End, End]);
        }
        "getDragEnabled" => get!("dragEnabled", "Z"),
        "setDragEnabled" => {
            c.extend([
                LocalGet(1),
                If(EMPTY),
                stat!("java/awt/GraphicsEnvironment", "isHeadless", "()Z"),
                If(EMPTY),
            ]);
            throw(HEADLESS, l, &mut c);
            c.extend([End, End]);
            put!("dragEnabled", "Z", LocalGet(1));
        }
        "setCurrentDirectory" => {
            locals.push(PAYLOAD);
            get!("currentDirectory", FILE_TYPE);
            c.push(LocalSet(2));
            c.extend([
                LocalGet(0),
                LocalGet(0),
                invoke!("getFileSystemView", GET_FS),
                LocalGet(2),
                LocalGet(1),
                RefFunc(vf!(FILE, "exists", "()Z")),
                RefFunc(vf!(SYSTEM, "getDefaultDirectory", GET_FILE)),
                RefFunc(vf!(FILE, "equals", "(Ljava/lang/Object;)Z")),
                RefFunc(vf!(CHOOSER, "isTraversable", FILE_TEST)),
                RefFunc(vf!(SYSTEM, "getParentDirectory", FILE_MAP)),
                Call(l.import(Import::SwingChooserDirectory)),
                LocalSet(1),
            ]);
            put!("currentDirectory", FILE_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("directoryChanged"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", CHANGE),
            ]);
        }
        "changeToParentDirectory" => {
            put!("selectedFile", FILE_TYPE, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(0),
                invoke!("getFileSystemView", GET_FS),
                LocalGet(0),
                invoke!("getCurrentDirectory", GET_FILE),
                call!(SYSTEM, "getParentDirectory", FILE_MAP),
                invoke!("setCurrentDirectory", SET_FILE),
            ]);
        }
        "setSelectedFile" => {
            locals.push(PAYLOAD);
            get!("selectedFile", FILE_TYPE);
            c.push(LocalSet(2));
            put!("selectedFile", FILE_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(FILE, "isAbsolute", "()Z"),
                If(EMPTY),
                LocalGet(0),
                invoke!("getFileSystemView", GET_FS),
                LocalGet(0),
                invoke!("getCurrentDirectory", GET_FILE),
                LocalGet(1),
                call!(SYSTEM, "isParent", "(Ljava/io/File;Ljava/io/File;)Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(FILE, "getParentFile", GET_FILE),
                invoke!("setCurrentDirectory", SET_FILE),
                End,
                End,
                LocalGet(0),
                invoke!("isMultiSelectionEnabled", "()Z"),
                I32Eqz,
            ]);
            get!("selectedFiles", FILES);
            c.extend([
                RefIsNull,
                I32Or,
                If(BlockType::Result(INT)),
                I32Const(1),
                Else,
            ]);
            get!("selectedFiles", FILES);
            c.extend([
                cast(l.classes.load(FILES)?),
                ArrayLen,
                I32Const(1),
                I32Eq,
                End,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                invoke!("ensureFileIsVisible", SET_FILE),
                End,
                End,
                LocalGet(0),
                lit!("SelectedFileChangedProperty"),
                LocalGet(2),
            ]);
            get!("selectedFile", FILE_TYPE);
            c.push(call!(COMPONENT, "firePropertyChange", CHANGE));
        }
        "getSelectedFiles" => {
            let arr = l.classes.load(FILES)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("selectedFiles", FILES);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(arr),
                Return,
                End,
            ]);
            copy!(1, 2);
            c.push(LocalGet(2));
        }
        "setSelectedFiles" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let arr = l.classes.load(FILES)?;
            get!("selectedFiles", FILES);
            c.push(LocalSet(2));
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(1),
                Else,
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32Eqz,
                End,
                If(EMPTY),
                RefNull(NULL_REF),
                LocalSet(1),
            ]);
            put!("selectedFiles", FILES, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                invoke!("setSelectedFile", SET_FILE),
                Else,
            ]);
            copy!(1, 3);
            put!("selectedFiles", FILES, LocalGet(3));
            c.extend([
                LocalGet(0),
                LocalGet(3),
                cast(arr),
                I32Const(0),
                ArrayGet(arr),
                invoke!("setSelectedFile", SET_FILE),
                End,
                LocalGet(0),
                lit!("SelectedFilesChangedProperty"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", CHANGE),
            ]);
        }
        "rescanCurrentDirectory" | "ensureFileIsVisible" => {
            c.extend([LocalGet(0), invoke!("getUI", GET_UI), LocalGet(0)]);
            if k == "ensureFileIsVisible" {
                c.extend([LocalGet(1), call!(UI, k, UI_VISIBLE)]);
            } else {
                c.push(call!(UI, k, CHOOSER_ARG));
            }
        }
        "getAcceptAllFileFilter" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!("getUI", GET_UI),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                LocalGet(0),
                call!(UI, k, UI_FILTER),
                End,
            ]);
        }
        "getChoosableFileFilters" => {
            locals.push(PAYLOAD);
            vec_call!("size", "()I");
            let arr = l.classes.load(FILTERS)?;
            c.extend([l.new_array(arr), LocalSet(1)]);
            vec_call!("copyInto", "([Ljava/lang/Object;)V", LocalGet(1));
            c.push(LocalGet(1));
        }
        ADD_FILTER => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            vec_call!("contains", "(Ljava/lang/Object;)Z", LocalGet(1));
            c.extend([If(EMPTY), Return, End]);
            snapshot!(2);
            vec_call!("addElement", "(Ljava/lang/Object;)V", LocalGet(1));
            changed!(2);
            get!("fileFilter", FILTER_TYPE);
            c.extend([RefIsNull, If(EMPTY)]);
            vec_call!("size", "()I");
            c.extend([
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                invoke!("setFileFilter", SET_FILTER),
                End,
                End,
            ]);
        }
        DEL_FILTER => {
            locals.extend([INT, PAYLOAD]);
            vec_call!("indexOf", "(Ljava/lang/Object;)I", LocalGet(1));
            c.extend([
                LocalTee(2),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                invoke!("getFileFilter", GET_FILTER),
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                invoke!("getAcceptAllFileFilter", GET_FILTER),
                LocalSet(3),
                LocalGet(0),
                LocalGet(0),
                invoke!("isAcceptAllFileFilterUsed", "()Z"),
                LocalGet(1),
                LocalGet(3),
                RefEq,
                I32Eqz,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(3),
                Else,
            ]);
            vec_call!("size", "()I");
            c.extend([I32Const(1), I32GtS, If(BlockType::Result(PAYLOAD))]);
            vec_call!("elementAt", "(I)Ljava/lang/Object;", LocalGet(2), I32Eqz);
            c.extend([
                Else,
                RefNull(NULL_REF),
                End,
                End,
                invoke!("setFileFilter", SET_FILTER),
                End,
            ]);
            snapshot!(3);
            vec_call!("removeElement", "(Ljava/lang/Object;)Z", LocalGet(1));
            c.push(Drop);
            changed!(3);
            c.push(I32Const(1));
        }
        "resetChoosableFileFilters" => {
            locals.push(PAYLOAD);
            snapshot!(1);
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                invoke!("setFileFilter", SET_FILTER),
            ]);
            vec_call!("removeAllElements", "()V");
            c.extend([
                LocalGet(0),
                invoke!("isAcceptAllFileFilterUsed", "()Z"),
                If(EMPTY),
            ]);
            accept_all!(ADD_FILTER, SET_FILTER);
            c.push(End);
            changed!(1);
        }
        "setAcceptAllFileFilterUsed" => {
            locals.push(INT);
            get!("useAcceptAllFileFilter", "Z");
            c.push(LocalSet(2));
            put!("useAcceptAllFileFilter", "Z", LocalGet(1));
            accept_all!(DEL_FILTER, REMOVE_FILTER);
            c.extend([Drop, LocalGet(1), If(EMPTY)]);
            accept_all!(ADD_FILTER, SET_FILTER);
            c.extend([
                End,
                LocalGet(0),
                lit!("acceptAllFileFilterUsedChanged"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        "setFileFilter" => {
            locals.push(PAYLOAD);
            get!("fileFilter", FILTER_TYPE);
            c.push(LocalSet(2));
            put!("fileFilter", FILTER_TYPE, LocalGet(1));
            c.extend([LocalGet(0), LocalGet(1)]);
            get!("selectedFile", FILE_TYPE);
            get!("selectedFiles", FILES);
            c.extend([
                LocalGet(0),
                invoke!("isMultiSelectionEnabled", "()Z"),
                RefFunc(vf!(FILTER, "accept", FILE_TEST)),
                RefFunc(vf!(CHOOSER, "setSelectedFile", SET_FILE)),
                RefFunc(vf!(CHOOSER, "setSelectedFiles", SET_FILES)),
                Call(l.import(Import::SwingChooserFilter)),
                LocalGet(0),
                lit!("fileFilterChanged"),
                LocalGet(2),
            ]);
            get!("fileFilter", FILTER_TYPE);
            c.push(call!(COMPONENT, "firePropertyChange", CHANGE));
        }
        "accept" => {
            locals.push(PAYLOAD);
            get!("fileFilter", FILTER_TYPE);
            c.extend([
                LocalTee(2),
                RefIsNull,
                LocalGet(1),
                RefIsNull,
                I32Or,
                If(BlockType::Result(INT)),
                I32Const(1),
                Else,
                LocalGet(2),
                LocalGet(1),
                call!(FILTER, "accept", FILE_TEST),
                End,
            ]);
        }
        "getName" | "getDescription" | "getTypeDescription" | "getIcon" | "isTraversable" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let traversable = k == "isTraversable";
            let desc = if traversable { TRAVERSE } else { d };
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                if traversable {
                    I32Const(0)
                } else {
                    RefNull(NULL_REF)
                },
                Return,
                End,
            ]);
            for from_ui in [false, true] {
                if from_ui {
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        invoke!("getUI", GET_UI),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        LocalGet(0),
                        call!(UI, "getFileView", UI_VIEW),
                    ]);
                } else {
                    c.extend([LocalGet(0), invoke!("getFileView", GET_VIEW)]);
                }
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(VIEW, k, desc),
                    LocalSet(3),
                    End,
                ]);
                if from_ui {
                    c.extend([End, End]);
                }
            }
            if traversable {
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!("getFileSystemView", GET_FS),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(SYSTEM, k, TRAVERSE),
                    LocalSet(3),
                    End,
                    End,
                    LocalGet(3),
                    RefIsNull,
                    If(BlockType::Result(INT)),
                    I32Const(0),
                    Else,
                    LocalGet(3),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    End,
                ]);
            } else {
                c.push(LocalGet(3));
            }
        }
        "isFileSelectionEnabled" | "isDirectorySelectionEnabled" => {
            c.extend([
                LocalGet(0),
                invoke!("getFileSelectionMode", "()I"),
                I32Const(i32::from(k == "isFileSelectionEnabled")),
                I32Ne,
            ]);
        }
        "setApproveButtonMnemonic" if d == "(C)V" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(97),
                I32Sub,
                I32Const(26),
                I32LtU,
                If(BlockType::Result(INT)),
                LocalGet(1),
                I32Const(32),
                I32Sub,
                Else,
                LocalGet(1),
                End,
                invoke!(k, "(I)V"),
            ]);
        }
        "approveSelection" | "cancelSelection" => {
            let cancel = k == "cancelSelection";
            put!("returnValue", "I", I32Const(cancel as i32));
            let command = if cancel {
                "CancelSelection"
            } else {
                "ApproveSelection"
            };
            c.extend([
                LocalGet(0),
                lit!(command),
                invoke!("fireActionPerformed", ACTION_CMD),
            ]);
        }
        "fireActionPerformed" if d == ACTION_CMD => {
            locals.extend([PAYLOAD, PAYLOAD]);
            super::super::action_event::create(l, class, &mut c, 0, 2, 3, [LocalGet(1)])?;
            c.extend([
                LocalGet(0),
                LocalGet(2),
                Call(
                    l.special_call(class, &method(CHOOSER, k, ACTION_DESC), false)?
                        .0,
                ),
            ]);
        }
        "addActionListener"
        | "removeActionListener"
        | "getActionListeners"
        | "fireActionPerformed" => {
            return super::super::event_dispatch::bind(
                l,
                class,
                m,
                c,
                COMPONENT,
                ACTION_LISTENER,
                ACTION_EVENT,
                false,
                None,
            );
        }
        "showOpenDialog" | "showSaveDialog" => {
            c.extend([
                LocalGet(0),
                I32Const(i32::from(k == "showSaveDialog")),
                invoke!("setDialogType", "(I)V"),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                invoke!("showDialog", SHOW),
            ]);
        }
        "showDialog" => {
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                invoke!("setApproveButtonText", SET_TEXT),
                LocalGet(0),
                I32Const(2),
                invoke!("setDialogType", "(I)V"),
                End,
                LocalGet(0),
                LocalGet(1),
                invoke!("createDialog", CREATE),
                Drop,
            ]);
            get!("returnValue", "I");
        }
        "createDialog" => throw(HEADLESS, l, &mut c),
        _ => {
            let suffix = k
                .strip_prefix("get")
                .or_else(|| k.strip_prefix("set"))
                .or_else(|| k.strip_prefix("is"))
                .unwrap_or("");
            let Some(&(_, key, ty, property, _)) = PROPS.iter().find(|p| p.0 == suffix) else {
                bail!("unknown JFileChooser method {m:?}");
            };
            if !k.starts_with("set") {
                get!(key, ty);
            } else {
                let int = matches!(ty, "I" | "Z");
                locals.push(if int { INT } else { PAYLOAD });
                get!(key, ty);
                c.push(LocalSet(2));
                if int {
                    c.extend([LocalGet(2), LocalGet(1), I32Eq, If(EMPTY), Return, End]);
                }
                if matches!(key, "fileSelectionMode" | "dialogType") {
                    let msg = if key == "dialogType" {
                        "Incorrect Dialog Type: "
                    } else {
                        "Incorrect Mode for file selection: "
                    };
                    c.extend([LocalGet(1), I32Const(2), I32GtU, If(EMPTY)]);
                    locals.push(PAYLOAD);
                    c.extend([
                        lit!(msg),
                        LocalGet(1),
                        stat!("java/lang/String", "valueOf", "(I)Ljava/lang/String;"),
                        call!(
                            "java/lang/String",
                            "concat",
                            "(Ljava/lang/String;)Ljava/lang/String;"
                        ),
                        LocalSet(3),
                    ]);
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        LocalGet(3),
                        &mut c,
                    );
                    c.push(End);
                }
                put!(key, ty, LocalGet(1));
                if key == "dialogType" {
                    c.extend([
                        LocalGet(1),
                        I32Const(2),
                        I32LtS,
                        If(EMPTY),
                        LocalGet(0),
                        RefNull(NULL_REF),
                        invoke!("setApproveButtonText", SET_TEXT),
                        End,
                    ]);
                }
                if key == "multiSelectionEnabled" {
                    // FilePane clears the _old_ kind of selection during mode changes.
                    c.extend([
                        LocalGet(1),
                        If(EMPTY),
                        LocalGet(0),
                        RefNull(NULL_REF),
                        invoke!("setSelectedFile", SET_FILE),
                        Else,
                        LocalGet(0),
                        RefNull(NULL_REF),
                        invoke!("setSelectedFiles", SET_FILES),
                        End,
                    ]);
                }
                let change = match ty {
                    "I" => "(Ljava/lang/String;II)V",
                    "Z" => "(Ljava/lang/String;ZZ)V",
                    _ => CHANGE,
                };
                c.extend([
                    LocalGet(0),
                    lit!(property),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", change),
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
