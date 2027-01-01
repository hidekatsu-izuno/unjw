//! Live directory caches. All filesystem access goes through the guest's
//! FileSystemView, including the application's traversability/filter hooks.
use super::*;
use unjw_swing::api::{
    filechooser::{
        MAKE_FILE,
        widget::directory::{self as spec, LOADER, MODEL, MODEL_TYPE, ORDER, TASK},
    },
    list as list_api,
    worker::WORKER,
};
mod diff;
mod events;
mod loader;
const SUPPORT_CLASS: &str = "java/beans/PropertyChangeSupport";
const ADD: &str = "(Ljava/lang/Object;)V";
const AT: &str = "(I)Ljava/lang/Object;";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n == LOADER
        || n == spec::UPDATE
        || matches!(
            k,
            "validateFileCache" | "invalidateFileCache" | "finish" | "setBusy" | "postUpdate"
        )
    {
        return loader::bind(l, class, m);
    }
    if n != MODEL && n != ORDER {
        return events::bind(l, class, m);
    }
    if matches!(k, "replaceContents" | "sameEntry") {
        return diff::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($name:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $name, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($key:expr) => {
            Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$sig),ty,ty)?.context("directory record")?;
 c.extend([l.new_object(ty),LocalTee($id),$($v,)*Call(ctor)]);}};}
    match k {
        "<init>" if n == ORDER => {}
        "<init>" => {
            locals.push(PAYLOAD);
            let parent = l.classes.load(list_api::BASE)?;
            let ctor = l
                .construct(
                    class,
                    &method(list_api::BASE, "<init>", "()V"),
                    parent,
                    class,
                )?
                .context("directory base")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("filechooser", CHOOSER_TYPE, LocalGet(1));
            init!(VECTOR, "()V", 2);
            put!("fileCache", LIST, LocalGet(2));
            init!(SUPPORT_CLASS, ADD, 2, LocalGet(0));
            put!("changeSupport", spec::SUPPORT, LocalGet(2));
            c.extend([LocalGet(0), call!(MODEL, "validateFileCache", "()V")]);
        }
        "addPropertyChangeListener"
        | "removePropertyChangeListener"
        | "firePropertyChange"
        | "getPropertyChangeListeners" => {
            get!("changeSupport", spec::SUPPORT);
            c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(call!(SUPPORT_CLASS, k, d));
        }
        "getSize" | "contains" | "indexOf" | "getElementAt" => {
            get!("fileCache", LIST);
            if k != "getSize" {
                c.push(LocalGet(1));
            }
            let op = match k {
                "getSize" => "size",
                "getElementAt" => "get",
                _ => k,
            };
            c.push(call!(VECTOR, op, d));
        }
        "intervalAdded" | "intervalRemoved" => {} // Deprecated empty compatibility callbacks.
        "fireContentsChanged" => c.extend([
            LocalGet(0),
            LocalGet(0),
            I32Const(0),
            LocalGet(0),
            call!(MODEL, "getSize", "()I"),
            I32Const(1),
            I32Sub,
            call!(list_api::BASE, k, list_api::FIRE_DESC),
        ]),
        "renameFile" => c.extend([
            LocalGet(1),
            LocalGet(2),
            call!(FILE, "renameTo", FILE_TEST),
            If(E),
            LocalGet(0),
            call!(MODEL, "validateFileCache", "()V"),
            I32Const(1),
            Return,
            End,
            I32Const(0),
        ]),
        "propertyChange" => {
            let ev = "java/beans/PropertyChangeEvent";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(ev, "getPropertyName", GET_TEXT),
                LocalSet(2),
            ]);
            for property in [
                "directoryChanged",
                "fileViewChanged",
                "fileFilterChanged",
                "FileHidingChanged",
                "fileSelectionChanged",
                "JFileChooserDialogIsClosingProperty",
                "UI",
            ] {
                c.extend([
                    lit!(property),
                    LocalGet(2),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
                if property == "UI" {
                    c.extend([
                        LocalGet(1),
                        call!(ev, "getOldValue", "()Ljava/lang/Object;"),
                        LocalTee(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                        If(E),
                        LocalGet(2),
                        call!(BASIC, "getModel", spec::GET_MODEL),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        call!(MODEL, "invalidateFileCache", "()V"),
                        End,
                        End,
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(
                            MODEL,
                            if property.starts_with("JFileChooser") {
                                "invalidateFileCache"
                            } else {
                                "validateFileCache"
                            },
                            "()V"
                        ),
                    ]);
                }
                c.extend([Return, End]);
            }
        }
        "sort" => {
            locals.push(PAYLOAD);
            init!(ORDER, "()V", 2);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(VECTOR, "sort", "(Ljava/util/Comparator;)V"),
            ]);
        }
        "lt" | "compare" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            for i in [1, 2] {
                c.extend([
                    LocalGet(i),
                    call!(FILE, "getName", GET_TEXT),
                    LocalSet(i + 2),
                ]);
            }
            for i in [3, 4] {
                c.push(LocalGet(i));
                if k == "lt" {
                    c.push(call!("java/lang/String", "toLowerCase", GET_TEXT));
                }
            }
            c.extend([
                call!(
                    "java/lang/String",
                    if k == "lt" {
                        "compareTo"
                    } else {
                        "compareToIgnoreCase"
                    },
                    "(Ljava/lang/String;)I"
                ),
                LocalTee(5),
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(4),
                call!("java/lang/String", "compareTo", "(Ljava/lang/String;)I"),
                LocalSet(5),
                End,
                LocalGet(5),
            ]);
            if k == "lt" {
                c.extend([I32Const(0), I32LtS]);
            }
        }
        "getDirectories" | "getFiles" => {
            // 1 chooser, 2 files, 3 directories, 4 view, 5 file, 6 index.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            let name = if k == "getFiles" {
                "files"
            } else {
                "directories"
            };
            get!(name, LIST);
            c.extend([RefIsNull, If(E)]);
            init!(VECTOR, "()V", 2);
            init!(VECTOR, "()V", 3);
            get!("filechooser", CHOOSER_TYPE);
            c.extend([
                LocalTee(1),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalSet(4),
                LocalGet(1),
                call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(5),
                call!(SYSTEM, "isRoot", FILE_TEST),
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                lit!(".."),
                call!(SYSTEM, "createFileObject", MAKE_FILE),
                call!(VECTOR, "addElement", ADD),
                End,
                End,
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(0),
                call!(MODEL, "getSize", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(6),
                call!(MODEL, "getElementAt", AT),
                LocalSet(5),
                LocalGet(3),
                LocalGet(2),
                LocalGet(1),
                LocalGet(5),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                TypedSelect(PAYLOAD),
                LocalGet(5),
                call!(VECTOR, "addElement", ADD),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
            put!("files", LIST, LocalGet(2));
            put!("directories", LIST, LocalGet(3));
            c.push(End);
            get!(name, LIST);
        }
        _ => bail!("unknown directory callback {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
