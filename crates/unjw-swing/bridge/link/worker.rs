//! Keep user results and chunks on the guest heap. FutureTask owns execution,
//! cancellation and exceptions. The event queue owns process, done and listeners.
use super::*;
use unjw_swing::api::{
    column::{PROPS, PROPS_TY},
    menu::SUPPORT_EDT,
    worker::{CHANGE, LIST, OBJ, POST, STATE, *},
};
const E: BlockType = BlockType::Empty;
const QUEUE: &str = "java/awt/EventQueue";
const COLLECTION: &str = "java/util/ArrayList";
const THREAD: &str = "java/lang/Thread";
const CHUNKS: i32 = 0;
const PROGRESS: i32 = 1;
const DONE: i32 = 2;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, &m.class, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,&m.class,$key,$ty)?)])}}
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $sig), false)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(l.call(class, &method($owner, $name, $sig), false)?)
        };
    }
    macro_rules! new{($owner:expr,$sig:expr,$local:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$owner)?;
 let init=l.construct(class,&method($owner,"<init>",$sig),ty,ty)?.context("SwingWorker helper")?;
 c.extend([l.new_object(ty),LocalTee($local),$($v,)*Call(init)]);
 }}}
    macro_rules! state {
        ($s:expr) => {{
            let id = l.classes.load(STATE)?;
            c.extend([
                Call(l.initialize(id)),
                GlobalGet(super::sorter::enum_field(l, class, m, STATE, $s)?),
            ]);
        }};
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    if m.class != WORKER {
        match (m.class.as_str(), k) {
            (FACTORY, "<init>") => {}
            (FACTORY, "newThread") => {
                locals.push(PAYLOAD);
                new!(THREAD, "(Ljava/lang/Runnable;)V", 2, LocalGet(1));
                c.extend([
                    LocalGet(2),
                    I32Const(1),
                    call!(THREAD, "setDaemon", "(Z)V"),
                    LocalGet(2),
                ]);
            }
            (_, "<init>") => {
                put!("owner", WORK_TYPE, LocalGet(1));
                if m.class == POST {
                    put!("kind", "I", LocalGet(2));
                }
            }
            (CALLABLE, "call") => {
                get!("owner", WORK_TYPE);
                c.push(call!(WORKER, "background", OBJ));
            }
            (POST, "run") => {
                get!("owner", WORK_TYPE);
                get!("kind", "I");
                c.push(call!(WORKER, "dispatch", "(I)V"));
            }
            _ => bail!("unknown worker helper {m:?}"),
        }
    } else {
        match k {
            "<init>" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                new!(CALLABLE, OWNER_ARG, 1, LocalGet(0));
                new!(FUTURE, "(Ljava/util/concurrent/Callable;)V", 2, LocalGet(1));
                put!("future", FUTURE_TYPE, LocalGet(2));
                new!(
                    SUPPORT_EDT,
                    "(Ljava/lang/Object;Z)V",
                    1,
                    LocalGet(0),
                    I32Const(1)
                );
                put!("support", PROPS_TY, LocalGet(1));
                state!("PENDING");
                c.push(LocalSet(1));
                put!("state", STATE_TYPE, LocalGet(1));
            }
            "getProgress" => get!("progress", "I"),
            "getPropertyChangeSupport" => get!("support", PROPS_TY),
            "addPropertyChangeListener" | "removePropertyChangeListener" | "firePropertyChange" => {
                get!("support", PROPS_TY);
                c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
                c.push(call!(PROPS, k, d));
            }
            _ if FUTURE_METHODS.contains(&(k, d)) => {
                get!("future", FUTURE_TYPE);
                c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
                c.push(call!(FUTURE, k, d));
            }
            "execute" => {
                locals.push(PAYLOAD);
                let pool = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: WORKER.into(),
                            name: "pool".into(),
                            descriptor: POOL_TYPE.into(),
                        },
                        true,
                        true,
                    )?
                    .index;
                c.extend([GlobalGet(pool), RefIsNull, If(E)]);
                new!(FACTORY, "()V", 1);
                c.extend([I32Const(10),LocalGet(1),stat!("java/util/concurrent/Executors","newFixedThreadPool","(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;"),GlobalSet(pool),End,GlobalGet(pool),LocalGet(0),Call(l.virtual_call(class,&method("java/util/concurrent/Executor","execute","(Ljava/lang/Runnable;)V"),true)?.0)]);
            }
            "getState" => {
                c.extend([LocalGet(0), call!(WORKER, "isDone", "()Z"), If(E)]);
                state!("DONE");
                c.extend([Return, End]);
                get!("state", STATE_TYPE);
            }
            "transition" => {
                locals.push(PAYLOAD);
                get!("state", STATE_TYPE);
                c.push(LocalSet(2));
                put!("state", STATE_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!("state"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(WORKER, "firePropertyChange", CHANGE),
                ]);
            }
            "background" => {
                locals.push(PAYLOAD);
                c.push(LocalGet(0));
                state!("STARTED");
                c.extend([
                    call!(
                        WORKER,
                        "transition",
                        "(Ljavax/swing/SwingWorker$StateValue;)V"
                    ),
                    Block(E),
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        E,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                    LocalGet(0),
                    call!(WORKER, "doInBackground", OBJ),
                    LocalSet(1),
                    Br(2),
                    End,
                    Unreachable,
                    End,
                    LocalGet(0),
                    call!(WORKER, "finished", "()V"),
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(0),
                    call!(WORKER, "finished", "()V"),
                    LocalGet(1),
                ]);
            }
            "finished" => {
                c.extend([
                    stat!(QUEUE, "isDispatchThread", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(WORKER, "done", "()V"),
                    Else,
                    LocalGet(0),
                    I32Const(DONE),
                    call!(WORKER, "enqueue", "(I)V"),
                    End,
                    LocalGet(0),
                ]);
                state!("DONE");
                c.push(call!(
                    WORKER,
                    "transition",
                    "(Ljavax/swing/SwingWorker$StateValue;)V"
                ));
            }
            "enqueue" => {
                locals.push(PAYLOAD);
                new!(
                    POST,
                    "(Ljavax/swing/SwingWorker;I)V",
                    2,
                    LocalGet(0),
                    LocalGet(1)
                );
                c.extend([
                    LocalGet(2),
                    stat!(QUEUE, "invokeLater", "(Ljava/lang/Runnable;)V"),
                ]);
            }
            "setProgress" => {
                locals.push(ValType::I32);
                c.extend([LocalGet(1), I32Const(100), I32GtU, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    lit!("the value should be from 0 to 100"),
                    &mut c,
                );
                c.push(End);
                get!("progress", "I");
                c.extend([LocalTee(2), LocalGet(1), I32Eq, If(E), Return, End]);
                put!("progress", "I", LocalGet(1));
                get!("pending", "Z");
                c.extend([If(E), Return, End]);
                get!("support", PROPS_TY);
                c.extend([
                    lit!("progress"),
                    call!(PROPS, "hasListeners", "(Ljava/lang/String;)Z"),
                    If(E),
                ]);
                put!("pending", "Z", I32Const(1));
                put!("previous", "I", LocalGet(2));
                c.extend([
                    LocalGet(0),
                    I32Const(PROGRESS),
                    call!(WORKER, "enqueue", "(I)V"),
                    End,
                ]);
            }
            "publish" => {
                locals.extend([PAYLOAD, ValType::I32]);
                nonnull(1, l, &mut c);
                let objects = l
                    .classes
                    .reference_array()
                    .context("published SwingWorker chunks")?;
                get!("chunks", LIST);
                c.extend([LocalTee(2), RefIsNull, If(E)]);
                new!(COLLECTION, "()V", 2);
                put!("chunks", LIST, LocalGet(2));
                c.extend([
                    LocalGet(0),
                    I32Const(CHUNKS),
                    call!(WORKER, "enqueue", "(I)V"),
                    End,
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(1),
                    cast(objects),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(2),
                    LocalGet(1),
                    cast(objects),
                    LocalGet(3),
                    ArrayGet(objects),
                    call!(COLLECTION, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            "dispatch" => {
                locals.push(PAYLOAD);
                c.extend([LocalGet(1), I32Eqz, If(E)]);
                get!("chunks", LIST);
                c.push(LocalSet(2));
                put!("chunks", LIST, RefNull(NULL_REF));
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(WORKER, "process", PROCESS),
                    Return,
                    End,
                    LocalGet(1),
                    I32Const(PROGRESS),
                    I32Eq,
                    If(E),
                ]);
                put!("pending", "Z", I32Const(0));
                c.extend([LocalGet(0), lit!("progress")]);
                for key in ["previous", "progress"] {
                    get!(key, "I");
                    c.push(stat!(
                        "java/lang/Integer",
                        "valueOf",
                        "(I)Ljava/lang/Integer;"
                    ));
                }
                c.extend([
                    call!(WORKER, "firePropertyChange", CHANGE),
                    Return,
                    End,
                    LocalGet(0),
                    call!(WORKER, "done", "()V"),
                ]);
            }
            "process" | "done" => {}
            _ => bail!("unknown SwingWorker method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
