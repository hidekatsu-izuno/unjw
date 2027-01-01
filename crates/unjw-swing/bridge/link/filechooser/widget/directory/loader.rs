//! Build a complete snapshot on SwingWorker. Only the currently installed
//! task may publish, even when an old FileSystemView ignores cancellation.
use super::*;
const QUEUE: &str = "java/awt/EventQueue";
const RUNNABLE: &str = "(Ljava/lang/Runnable;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let task = l.classes.load(LOADER)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! direct {
        ($k:expr,$d:expr) => {
            Call(l.special_call(class, &method(MODEL, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($t:expr,$id:expr,$name:expr,$ty:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $name, $ty)?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, MODEL, $name, $ty)?),
            ])
        };
    }
    macro_rules! cancel {
        () => {
            c.extend([
                LocalGet(0),
                call!(WORKER, "isCancelled", "()Z"),
                If(E),
                Return,
                End,
            ])
        };
    }
    match k {
        "<init>" => {
            let parent = l.classes.load(WORKER)?;
            let ctor = l
                .construct(class, &method(WORKER, "<init>", "()V"), parent, class)?
                .context("directory loader")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        "setBusy" | "run" => {
            // A null loader represents the initial busy notification. Applying
            // a completed snapshot and clearing busy both run on the EDT.
            let start = k == "run";
            if start {
                locals.push(PAYLOAD);
                get!(spec::UPDATE, 0, "loader", TASK);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
                get!(spec::UPDATE, 0, "model", MODEL_TYPE);
                c.extend([LocalGet(1), call!(MODEL, "finish", spec::DONE), Return, End]);
                get!(spec::UPDATE, 0, "model", MODEL_TYPE);
            } else {
                get!(MODEL, 0, "busy", "Z");
                c.extend([LocalGet(1), I32Eq, If(E), Return, End]);
                put!("busy", "Z", LocalGet(1));
                c.extend([
                    LocalGet(1),
                    If(E),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(MODEL, "postUpdate", spec::DONE),
                    Return,
                    End,
                    LocalGet(0),
                ]);
            }
            let value = l.call(
                class,
                &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                false,
            )?;
            c.extend([
                Call(
                    l.string_literal(&"busy".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                I32Const(i32::from(!start)),
                Call(value),
                I32Const(i32::from(start)),
                Call(value),
                call!(MODEL, "firePropertyChange", CHANGE),
            ]);
        }
        "postUpdate" => {
            locals.push(PAYLOAD);
            let update = l.allocate(class, spec::UPDATE)?;
            c.extend([l.new_object(update), LocalSet(2)]);
            for (name, desc, index) in [("model", MODEL_TYPE, 0), ("loader", TASK, 1)] {
                c.extend([
                    LocalGet(2),
                    cast(update),
                    LocalGet(index),
                    store(update, slot(l, class, m, spec::UPDATE, name, desc)?),
                ]);
            }
            // Headless AWT drains pending work at synchronous queue requests.
            // A worker can issue one without blocking the UI or keeping a
            // model lock. On the EDT always defer to the next dispatch.
            c.extend([
                LocalGet(1),
                RefIsNull,
                Call(l.call(class, &method(QUEUE, "isDispatchThread", "()Z"), false)?),
                I32Or,
                If(E),
                LocalGet(2),
                Call(l.call(class, &method(QUEUE, "invokeLater", RUNNABLE), false)?),
                Else,
                LocalGet(2),
                Call(l.call(class, &method(QUEUE, "invokeAndWait", RUNNABLE), false)?),
                End,
            ]);
        }
        "invalidateFileCache" | "validateFileCache" => {
            let start = k == "validateFileCache";
            locals.extend([PAYLOAD; 3]);
            if start {
                get!(MODEL, 0, "filechooser", CHOOSER_TYPE);
                c.extend([
                    LocalTee(1),
                    call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                ]);
            }
            get!(MODEL, 0, "loader", TASK);
            c.extend([LocalTee(3), RefIsNull, I32Eqz, If(E)]);
            put!("loader", TASK, RefNull(NULL_REF));
            c.extend([
                LocalGet(3),
                I32Const(1),
                call!(WORKER, "cancel", "(Z)Z"),
                Drop,
                End,
            ]);
            if start {
                let ty = l.allocate(class, LOADER)?;
                let ctor = l
                    .construct(class, &method(LOADER, "<init>", "()V"), ty, ty)?
                    .context("directory worker")?;
                c.extend([l.new_object(ty), LocalTee(3), Call(ctor)]);
                for (name, desc, id) in [("model", MODEL_TYPE, 0), ("current", FILE_TYPE, 2)] {
                    c.extend([
                        LocalGet(3),
                        cast(task),
                        LocalGet(id),
                        store(task, slot(l, class, m, LOADER, name, desc)?),
                    ]);
                }
                for (name, ty, getter, sig) in [
                    ("view", FS_TYPE, "getFileSystemView", GET_FS),
                    ("hiding", "Z", "isFileHidingEnabled", "()Z"),
                    ("filesEnabled", "Z", "isFileSelectionEnabled", "()Z"),
                ] {
                    c.extend([
                        LocalGet(3),
                        cast(task),
                        LocalGet(1),
                        call!(CHOOSER, getter, sig),
                        store(task, slot(l, class, m, LOADER, name, ty)?),
                    ]);
                }
                put!("loader", TASK, LocalGet(3));
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    direct!("setBusy", "(Z)V"),
                    LocalGet(3),
                    call!(WORKER, "execute", "()V"),
                ]);
            }
        }
        "doInBackground" => {
            let load = l
                .special_call(class, &method(LOADER, "loadFiles", "()V"), false)?
                .0;
            // Keep completion independent of the result. A failed filesystem
            // callback must not leave the model busy or replace the old list.
            let post = call!(MODEL, "postUpdate", spec::DONE);
            c.push(Block(E));
            exceptions::open_catch(&mut c);
            c.extend([LocalGet(0), Call(load), Br(2)]);
            exceptions::close_catch(&mut c);
            get!(LOADER, 0, "model", MODEL_TYPE);
            c.extend([LocalGet(0), post.clone(), Throw(exceptions::TAG), End]);
            get!(LOADER, 0, "model", MODEL_TYPE);
            c.extend([LocalGet(0), post]);
            get!(LOADER, 0, "result", LIST);
        }
        "loadFiles" => {
            // 1 model, 2 chooser, 3 source, 4 directories, 5 files, 6 entry, 7 index.
            locals.extend([PAYLOAD; 6]);
            locals.push(INT);
            cancel!();
            get!(LOADER, 0, "model", MODEL_TYPE);
            c.push(LocalSet(1));
            get!(MODEL, 1, "filechooser", CHOOSER_TYPE);
            c.push(LocalSet(2));
            get!(LOADER, 0, "view", FS_TYPE);
            get!(LOADER, 0, "current", FILE_TYPE);
            get!(LOADER, 0, "hiding", "Z");
            c.extend([
                call!(SYSTEM, "getFiles", "(Ljava/io/File;Z)[Ljava/io/File;"),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            let arr = l.classes.load(FILES)?;
            let vec = l.allocate(class, VECTOR)?;
            let init = l
                .construct(class, &method(VECTOR, "<init>", "()V"), vec, vec)?
                .context("file list")?;
            for i in [4, 5] {
                c.extend([l.new_object(vec), LocalTee(i), Call(init)]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(7),
                LocalGet(3),
                cast(arr),
                ArrayLen,
                I32GeS,
                BrIf(1),
            ]);
            cancel!();
            c.extend([
                LocalGet(2),
                LocalGet(3),
                cast(arr),
                LocalGet(7),
                ArrayGet(arr),
                LocalTee(6),
                call!(CHOOSER, "accept", FILE_TEST),
                If(E),
                LocalGet(2),
                LocalGet(6),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                If(E),
                LocalGet(4),
                LocalGet(6),
                call!(VECTOR, "addElement", ADD),
                Else,
            ]);
            get!(LOADER, 0, "filesEnabled", "Z");
            c.extend([
                If(E),
                LocalGet(5),
                LocalGet(6),
                call!(VECTOR, "addElement", ADD),
                End,
                End,
                End,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
            ]);
            cancel!();
            for id in [4, 5] {
                c.extend([
                    LocalGet(1),
                    LocalGet(id),
                    call!(MODEL, "sort", spec::VECTOR_ARG),
                ]);
            }
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(VECTOR, "addAll", "(Ljava/util/Collection;)Z"),
                Drop,
                LocalGet(0),
                cast(task),
                LocalGet(4),
                store(task, slot(l, class, m, LOADER, "result", LIST)?),
            ]);
        }
        "finish" => {
            locals.push(PAYLOAD);
            get!(MODEL, 0, "loader", TASK);
            c.extend([LocalGet(1), RefEq, I32Eqz, If(E), Return, End]);
            put!("loader", TASK, RefNull(NULL_REF));
            get!(LOADER, 1, "result", LIST);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(2),
                direct!("replaceContents", spec::VECTOR_ARG),
                End,
            ]);
            get!(MODEL, 0, "loader", TASK);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                I32Const(0),
                direct!("setBusy", "(Z)V"),
                End,
            ]);
        }
        _ => bail!("unknown directory worker method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
