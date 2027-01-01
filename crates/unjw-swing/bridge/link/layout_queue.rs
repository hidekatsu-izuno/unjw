//! One lazily started worker per queue. A null task or an interrupted
//! wait terminates the consumer, as in the local LayoutQueue implementation.
use super::*;
use unjw_swing::api::layout_queue::{INIT, JOB, Q, QUEUE, TAKE};
const E: BlockType = BlockType::Empty;
const THREAD: &str = "java/lang/Thread";
const VECTOR: &str = "java/util/Vector";
const TASKS: &str = "Ljava/util/Vector;";
const WORKER: &str = "Ljava/lang/Thread;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$idx:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($idx),
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $name, $sig),
                    $owner == "java/lang/Runnable",
                )?
                .0,
            )
        };
    }
    macro_rules! new {($owner:expr,$sig:expr,$idx:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$owner)?;
 let init=l.construct(class,&method($owner,"<init>",$sig),ty,ty)?.context("text layout worker")?;
 c.extend([l.new_object(ty),LocalTee($idx),$($v,)*Call(init)]);
 }}}
    if matches!(k, "getDefaultQueue" | "setDefaultQueue") {
        let idx = l
            .field(
                class,
                m,
                &FieldRef {
                    class: QUEUE.into(),
                    name: "current".into(),
                    descriptor: Q.into(),
                },
                true,
                true,
            )?
            .index;
        if k == "getDefaultQueue" {
            locals.push(PAYLOAD);
            c.extend([GlobalGet(idx), RefIsNull, If(E)]);
            new!(QUEUE, "()V", 0);
            c.extend([LocalGet(0), GlobalSet(idx), End, GlobalGet(idx)]);
        } else {
            c.extend([LocalGet(0), GlobalSet(idx)]);
        }
    } else {
        nonnull(0, l, &mut c);
        match (n, k) {
            (JOB, "<init>") => put!("queue", Q, 1),
            (JOB, "run") => {
                locals.push(PAYLOAD);
                c.push(Loop(E));
                get!("queue", Q);
                c.extend([
                    call!(QUEUE, "waitForWork", TAKE),
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    call!("java/lang/Runnable", "run", "()V"),
                    Br(0),
                    End,
                ]);
            }
            (QUEUE, "<init>") => {
                locals.push(PAYLOAD);
                new!(VECTOR, "()V", 1);
                put!("tasks", TASKS, 1);
            }
            (QUEUE, "addTask") => {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("worker", WORKER);
                c.extend([RefIsNull, If(E)]);
                new!(JOB, INIT, 2, LocalGet(0));
                let name = l
                    .string_literal(&"text-layout".encode_utf16().collect::<Vec<_>>())
                    .1;
                if l.classes.target_release() >= 9 {
                    new!(
                        THREAD,
                        "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;JZ)V",
                        3,
                        RefNull(NULL_REF),
                        LocalGet(2),
                        Call(name),
                        I64Const(0),
                        I32Const(0)
                    );
                } else {
                    new!(
                        THREAD,
                        "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;J)V",
                        3,
                        RefNull(NULL_REF),
                        LocalGet(2),
                        Call(name),
                        I64Const(0)
                    );
                }
                put!("worker", WORKER, 3);
                c.extend([
                    LocalGet(3),
                    I32Const(1),
                    call!(THREAD, "setPriority", "(I)V"),
                    LocalGet(3),
                    call!(THREAD, "start", "()V"),
                    End,
                ]);
                get!("tasks", TASKS);
                c.extend([
                    LocalGet(1),
                    call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                    LocalGet(0),
                    call!("java/lang/Object", "notifyAll", "()V"),
                ]);
            }
            (QUEUE, "waitForWork") => {
                locals.push(PAYLOAD);
                let interrupted = l.classes.load("java/lang/InterruptedException")?;
                c.extend([Block(E), Loop(E)]);
                get!("tasks", TASKS);
                c.extend([
                    call!(VECTOR, "size", "()I"),
                    BrIf(1),
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        E,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                    LocalGet(0),
                    call!("java/lang/Object", "wait", "()V"),
                    Br(2),
                    End,
                    Unreachable,
                    End,
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(interrupted)),
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    Throw(exceptions::TAG),
                    End,
                    End,
                ]);
                get!("tasks", TASKS);
                c.extend([
                    I32Const(0),
                    call!(VECTOR, "remove", "(I)Ljava/lang/Object;"),
                ]);
            }
            _ => bail!("unknown layout queue method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
