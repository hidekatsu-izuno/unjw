//! AsyncInvoker and CompletionStageRxInvoker submit the same immutable
//! invocation built by SyncInvoker. The task runs in the guest scheduler.
use super::*;
const CALLBACK: &str = "jakarta/ws/rs/client/InvocationCallback";
pub(super) const ASYNC: &str = "jakarta/ws/rs/client/AsyncInvoker$Unjw";
pub(super) const REACTIVE: &str = "jakarta/ws/rs/client/CompletionStageRxInvoker$Unjw";
pub(super) const STAGE: &str = "jakarta/ws/rs/client/CompletionStageRxInvoker";
pub(super) const TASK: &str = "jakarta/ws/rs/client/Invocation$UnjwTask";
const FUTURE: &str = "java/util/concurrent/CompletableFuture";

pub(super) fn register(api: &mut Vec<Interface>) {
    api.push(Interface {
        owner: TASK,
        parents: vec!["java/util/function/Supplier"],
        access: 0x11,
        signature: None,
        methods: vec![Entry {
            access: 1,
            name: "get",
            descriptor: NO_ARGS,
            exceptions: vec![],
            signature: None,
        }],
    });
}

// The builder and an already built invocation both point at their
// WebTarget. Use the executor of the owning client in either case.
fn client_executor<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) {
    field(id, 0, 0, c);
    for (owner, slot) in [(WEB, 1), (LIVE, 7)] {
        let ty = l.classes.load_builtin(builtin(owner));
        c.extend([
            cast(ty),
            StructGet {
                struct_type_index: ty,
                field_index: slot,
            },
        ]);
    }
}

pub(super) fn invoker<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if desc.starts_with("()") {
        c.extend([
            LocalGet(0),
            new(if name == "async" { ASYNC } else { REACTIVE }, l),
        ]);
        return Ok(vec![]);
    }

    nonnull_with(1, INVALID, l, c);
    field(id, 0, 0, c);
    let web = l.classes.load_builtin(builtin(WEB));
    let config = l.classes.load_builtin(builtin(SETTINGS));
    c.extend([
        cast(web),
        StructGet {
            struct_type_index: web,
            field_index: 0,
        },
        cast(config),
        StructGet {
            struct_type_index: config,
            field_index: registry::RX,
        },
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(2),
        v("java/util/List", "iterator", "()Ljava/util/Iterator;", l)?,
        LocalSet(2),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(2),
        v("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(2),
        v("java/util/Iterator", "next", NO_ARGS, l)?,
        LocalTee(3),
        LocalGet(1),
        v(
            registry::RX_PROVIDER,
            "isProviderFor",
            "(Ljava/lang/Class;)Z",
            l,
        )?,
        I32Eqz,
        BrIf(0),
        LocalGet(3),
        LocalGet(0),
    ]);
    client_executor(id, l, c);
    c.extend([
        v(registry::RX_PROVIDER, "getRxInvoker",
          "(Ljakarta/ws/rs/client/SyncInvoker;Ljava/util/concurrent/ExecutorService;)Ljakarta/ws/rs/client/RxInvoker;", l)?,
        Return,
        End, End, End,
    ]);
    let stage = l.classes.load_builtin(builtin(STAGE));
    c.extend([
        LocalGet(1),
        Call(l.class_mirror(stage).1),
        RefEq,
        I32Eqz,
        If(EMPTY),
    ]);
    throw(STATE, l, c);
    c.extend([End, LocalGet(0), new(REACTIVE, l)]);
    Ok(vec![PAYLOAD; 2])
}

// A typed callback carries the response type in its generic declaration.
// Select it by the registered class identity, not by the erased bridge.
fn callback_type<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(1),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalSet(2),
        Block(REF),
    ]);
    for (_, owner, ty) in crate::wasm::bytecode::rest::contracts::candidates(CALLBACK, l).iter() {
        let Ok(class) = l.classes.load(owner) else {
            continue;
        };
        let Ok(result) = l.classes.load(ty) else {
            continue;
        };
        c.extend([
            LocalGet(2),
            Call(l.class_mirror(class).1),
            RefEq,
            If(EMPTY),
            Call(l.class_mirror(result).1),
            Br(1),
            End,
        ]);
    }
    throw(INVALID, l, c);
    c.push(End);
    Ok(())
}

pub(super) fn submit<R: Read + Seek>(
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let arg = !desc.starts_with("()");
    let action = if arg { 2 } else { 1 };
    let executor = action + 1;
    if arg {
        nonnull_with(1, INVALID, l, c);
    }
    c.push(LocalGet(0));
    if desc.contains("/InvocationCallback;") {
        callback_type(l, c)?;
        c.push(LocalGet(1));
    } else {
        c.extend([if arg { LocalGet(1) } else { NULL }, NULL]);
    }
    c.extend([new(TASK, l), LocalSet(action)]);
    client_executor(id, l, c);
    c.extend([
        LocalTee(executor), RefIsNull, If(REF),
        LocalGet(action),
        Call(static_call(id, builtin(FUTURE), "supplyAsync",
            "(Ljava/util/function/Supplier;)Ljava/util/concurrent/CompletableFuture;", l)?),
        Else, LocalGet(action), LocalGet(executor),
        Call(static_call(id, builtin(FUTURE), "supplyAsync",
            "(Ljava/util/function/Supplier;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;", l)?),
        End,
    ]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn execute<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, 2, 0, c);
    c.extend([LocalSet(1), Block(EMPTY)]);
    exceptions::open_catch(c);
    field(id, 1, 0, c);
    c.extend([LocalTee(2), RefIsNull, If(REF)]);
    field(id, 0, 0, c);
    c.extend([
        v(INVOCATION, "invoke", "()Ljakarta/ws/rs/core/Response;", l)?,
        Else,
        LocalGet(2),
    ]);
    let class = l.classes.load_builtin(Builtin::Class);
    l.type_test(class, c);
    c.push(If(REF));
    field(id, 0, 0, c);
    c.extend([
        LocalGet(2),
        v(
            INVOCATION,
            "invoke",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?,
        Else,
    ]);
    field(id, 0, 0, c);
    c.extend([
        LocalGet(2),
        v(
            INVOCATION,
            "invoke",
            "(Ljakarta/ws/rs/core/GenericType;)Ljava/lang/Object;",
            l,
        )?,
        End,
        End,
        LocalSet(2),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        LocalSet(2),
        LocalGet(1),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
        LocalGet(2),
        v(CALLBACK, "failed", "(Ljava/lang/Throwable;)V", l)?,
        End,
        LocalGet(2),
        Throw(exceptions::TAG),
        End,
        LocalGet(1),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
        LocalGet(2),
        v(CALLBACK, "completed", "(Ljava/lang/Object;)V", l)?,
        End,
        LocalGet(2),
    ]);
    Ok(vec![PAYLOAD; 2])
}
