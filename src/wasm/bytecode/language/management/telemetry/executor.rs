//! Context propagation at submission time. Reuse the JDK delegate descriptors
//! so shutdown, waiting and task submission expose the same overloads.
use super::*;
use crate::wasm::bytecode::concurrent::{
    self,
    thread_pool::{self, delegated},
};
use collections::Class as Collection;

pub(super) const SERVICE: Builtin = Builtin::Concurrent(concurrent::Class::ExecutorService);
pub(super) const SCHEDULED: Builtin = thread_pool::builtin(thread_pool::Kind::ScheduledService);

pub(super) fn methods(kind: Class) -> &'static [(&'static str, &'static str, u32)] {
    match kind {
        WrappedExecutor => &[("execute", "(Ljava/lang/Runnable;)V", 1)],
        FixedService | CurrentService => delegated::FORWARDED,
        FixedScheduled | CurrentScheduled => delegated::SCHEDULED,
        _ => &[],
    }
}

pub(super) fn reuse<R: Read + Seek>(
    kind: Class,
    arg: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    if matches!(
        kind,
        FixedService | CurrentService | FixedScheduled | CurrentScheduled
    ) {
        let ty = l.classes.load_builtin(builtin(kind));
        c.extend([
            W::LocalGet(arg),
            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
            W::If(BlockType::Empty),
            W::LocalGet(arg),
            W::Return,
            W::End,
        ]);
    }
}

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    kind: Class,
    name: &'static str,
    desc: &'static str,
    count: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let contract = match (kind, name) {
        (_, "execute") => Builtin::Sam(sam::EXECUTOR),
        (FixedScheduled | CurrentScheduled, _) => SCHEDULED,
        _ => SERVICE,
    };
    let mut locals = vec![];
    field(class, 1, 0, c);
    let wrap = match name {
        "execute" | "submit" | "invokeAll" | "invokeAny" | "schedule" => true,
        // Recurring tasks only propagate a context explicitly bound by wrap().
        "scheduleAtFixedRate" | "scheduleWithFixedDelay" => kind == FixedScheduled,
        _ => false,
    };
    if wrap {
        match kind {
            CurrentService | CurrentScheduled => c.push(trace::current_context(class, l)?),
            WrappedExecutor => {
                field(class, 0, 0, c);
                c.extend([
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    trace::current_context(class, l)?,
                    W::Else,
                ]);
                field(class, 0, 0, c);
                c.push(W::End);
            }
            _ => field(class, 0, 0, c),
        }
        if matches!(name, "invokeAll" | "invokeAny") {
            wrap_tasks(class, count + 1, l, c)?;
            locals.extend([PAYLOAD; 3]);
        } else {
            let signature = if desc.starts_with("(Ljava/util/concurrent/Callable;") {
                CALLABLE
            } else {
                "(Ljava/lang/Runnable;)Ljava/lang/Runnable;"
            };
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(builtin(Context), "wrap", signature, l)?),
            ]);
        }
    }
    c.extend(((1 + u32::from(wrap))..=count).map(W::LocalGet));
    c.push(W::Call(virtual_call(contract, name, desc, l)?));
    Ok(locals)
}

const CALLABLE: &str = "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Callable;";

fn wrap_tasks<R: Read + Seek>(
    class: u32,
    context: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    const LIST: Builtin = Builtin::Collections(Collection::ArrayList);
    const ITERABLE: Builtin = Builtin::Collections(Collection::Iterable);
    const ITER: Builtin = Builtin::Collections(Collection::Iterator);
    let list = context + 1;
    let iter = context + 2;
    let (ty, init) = collections::constructor(class, LIST, "()V", l)?;
    c.push(W::LocalSet(context));
    nonnull(1, l, c);
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(list),
        W::Call(init),
        W::LocalGet(1),
        W::Call(virtual_call(
            ITERABLE,
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        W::LocalSet(iter),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iter),
        W::Call(virtual_call(ITER, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(list),
        W::LocalGet(context),
        W::LocalGet(iter),
        W::Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
    ]);
    // The iterator now owns the traversal. Reuse the collection parameter
    // for the erased Callable cast before handing anything to the delegate.
    let callable = l.classes.load_builtin(Builtin::Sam(sam::CALLABLE));
    l.checked_cast(callable, 1, c);
    c.extend([
        W::Call(virtual_call(builtin(Context), "wrap", CALLABLE, l)?),
        W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(list),
    ]);
    Ok(())
}
