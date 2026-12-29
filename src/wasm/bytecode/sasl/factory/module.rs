//! Servlet profile of AuthConfigFactory.registerServerAuthModule.
//! Keep the provider and the per-lookup callback handler separate.
use super::*;
use crate::wasm::bytecode::servlet;
use W::*;
type Code = Vec<W<'static>>;
const CTX: Builtin = Builtin::Servlet(servlet::Class::Context);
const MAP: Builtin = Builtin::Collections(collections::Class::Map);
const ID_KEY: &str = "unjw.internal.AuthConfigFactory.registration";
const REQUIRED: &str = "jakarta.security.auth.message.MessagePolicy.isMandatory";
const STR: &str = "()Ljava/lang/String;";
const E: BlockType = BlockType::Empty;

fn call<R: Read + Seek>(owner: Class, name: &str, l: &mut Linker<R>) -> Result<W<'static>> {
    let (_, desc) = Method::signatures(owner)
        .find(|(n, desc)| {
            *n == name
                && (name != "registerConfigProvider" || !desc.starts_with("(Ljava/lang/String;"))
        })
        .unwrap();
    Ok(Call(virtual_call(Builtin::Sasl(owner), name, desc, l)?))
}

pub(in crate::wasm::bytecode) fn app_context<R: Read + Seek>(
    context: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    c.extend([
        LocalGet(context),
        Call(virtual_call(CTX, "getVirtualServerName", STR, l)?),
        literal(" ", l),
        Call(concat),
        LocalGet(context),
        Call(virtual_call(CTX, "getContextPath", STR, l)?),
        Call(concat),
    ]);
    Ok(())
}

// Servlet profile §3.4 requires both interfaces, even on public URLs.
// Check before replacing a live registration or notifying its listeners.
fn require_http_types<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    const TYPES: u32 = 3;
    const CURRENT: u32 = 4;
    const INDEX: u32 = 5;
    const FOUND: u32 = 6;
    let classes = l.classes.load("[Ljava/lang/Class;")?;
    c.extend([
        LocalGet(1),
        call(ServerAuthModule, "getSupportedMessageTypes", l)?,
        LocalTee(TYPES),
        RefIsNull,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.extend([
        End,
        Block(E),
        Loop(E),
        LocalGet(INDEX),
        LocalGet(TYPES),
        cast(classes),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(TYPES),
        cast(classes),
        LocalGet(INDEX),
        ArrayGet(classes),
        LocalSet(CURRENT),
    ]);
    for (kind, flag) in [
        (servlet::Class::HttpRequest, 1),
        (servlet::Class::HttpResponse, 2),
    ] {
        let class = l.classes.load_builtin(Builtin::Servlet(kind));
        c.extend([
            LocalGet(CURRENT),
            Call(l.class_mirror(class).1),
            RefEq,
            If(E),
            LocalGet(FOUND),
            I32Const(flag),
            I32Or,
            LocalSet(FOUND),
            End,
        ]);
    }
    c.extend([
        LocalGet(FOUND),
        I32Const(3),
        I32Eq,
        BrIf(1),
        LocalGet(INDEX),
        I32Const(1),
        I32Add,
        LocalSet(INDEX),
        Br(0),
        End,
        End,
        LocalGet(FOUND),
        I32Const(3),
        I32Ne,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}

// The deployment stop body is finalized after reachability analysis.
// Keep the original receiver even if setFactory replaces the singleton.
fn deployment_cleanup<R: Read + Seek>(ctx: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let Some(plan) = l.servlet_deployment() else {
        return Ok(());
    };
    let (factory, context, _) = if let Some(cleanup) = plan.auth_module_stop {
        cleanup
    } else {
        let factory_class = l.classes.load_builtin(FACTORY);
        let context_class = l.classes.load_builtin(CTX);
        let cleanup = (
            l.global(Value::Ref(factory_class)),
            l.global(Value::Ref(context_class)),
            virtual_call(
                FACTORY,
                "removeServerAuthModule",
                "(Ljava/lang/Object;)V",
                l,
            )?,
        );
        l.servlet_deployment().unwrap().auth_module_stop = Some(cleanup);
        cleanup
    };
    c.extend([
        LocalGet(0),
        GlobalSet(factory),
        LocalGet(ctx),
        GlobalSet(context),
    ]);
    Ok(())
}

pub(super) fn registration<R: Read + Seek>(
    register: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let ctx = if register { 2 } else { 1 };
    let id = ctx + 1;
    let context = l.classes.load_builtin(CTX);
    c.push(LocalGet(ctx));
    l.type_test(context, c);
    c.extend([I32Eqz, If(E)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    if register {
        nonnull(1, l, c);
        require_http_types(l, c)?;
        l.publish_shared_object(1, c);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(ctx),
            NIL,
            StructNew(ty(ModuleProvider, l)),
            LocalTee(id + 1),
            literal("HttpServlet", l),
        ]);
        app_context(ctx, l, c)?;
        c.extend([
            literal("ServerAuthModule", l),
            call(AuthConfigFactory, "registerConfigProvider", l)?,
            LocalSet(id),
            LocalGet(id + 1),
            cast(ty(ModuleProvider, l)),
            LocalGet(id),
            store(ty(ModuleProvider, l), 2),
        ]);
        deployment_cleanup(ctx, l, c)?;
        c.extend([
            LocalGet(ctx),
            literal(ID_KEY, l),
            LocalGet(id),
            Call(virtual_call(
                CTX,
                "setAttribute",
                "(Ljava/lang/String;Ljava/lang/Object;)V",
                l,
            )?),
            LocalGet(id),
        ]);
    } else {
        c.extend([
            LocalGet(ctx),
            literal(ID_KEY, l),
            Call(virtual_call(
                CTX,
                "getAttribute",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                l,
            )?),
            LocalTee(id),
            RefIsNull,
            If(E),
            Return,
            End,
        ]);
        // A mutable ServletContext attribute alone cannot authorize removal
        // of another application's or a subsequently replaced registration.
        c.extend([LocalGet(0), literal("HttpServlet", l)]);
        app_context(ctx, l, c)?;
        c.extend([
            NIL,
            call(AuthConfigFactory, "getConfigProvider", l)?,
            LocalTee(id + 1),
        ]);
        let provider = ty(ModuleProvider, l);
        l.type_test(provider, c);
        c.push(If(E));
        field(provider, 1, id + 1, c);
        c.extend([LocalGet(ctx), RefEq, If(E)]);
        field(provider, 2, id + 1, c);
        c.extend([
            LocalGet(id),
            Call(virtual_call(
                Builtin::String,
                "equals",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            If(E),
            LocalGet(0),
            LocalGet(id),
            call(AuthConfigFactory, "removeRegistration", l)?,
            Drop,
            End,
            End,
            End,
            // A listener may have installed a new module during removal.
            LocalGet(ctx),
            literal(ID_KEY, l),
            Call(virtual_call(
                CTX,
                "getAttribute",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                l,
            )?),
            LocalGet(id),
            RefEq,
            If(E),
            LocalGet(ctx),
            literal(ID_KEY, l),
            Call(virtual_call(
                CTX,
                "removeAttribute",
                "(Ljava/lang/String;)V",
                l,
            )?),
            End,
        ]);
    }
    Ok(if register {
        vec![PAYLOAD, PAYLOAD, INT, INT]
    } else {
        vec![PAYLOAD; 2]
    })
}

pub(in crate::wasm::bytecode::sasl) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match (method.owner, method.name) {
        (SenderPolicy, "getID") => c.push(literal("#authenticateSender", l)),
        (ModuleProvider, "getClientAuthConfig") => c.push(NIL),
        (ModuleProvider, "getServerAuthConfig") => {
            nonnull(3, l, c);
            field(class, 0, 0, c);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                StructNew(ty(ModuleConfig, l)),
            ]);
        }
        (ModuleConfig | ModuleProvider, "refresh") => {}
        (ModuleConfig, "getMessageLayer") => field(class, 1, 0, c),
        (ModuleConfig, "getAppContext") => field(class, 2, 0, c),
        (ModuleConfig, "isProtected") => c.push(I32Const(1)),
        (ModuleConfig, "getAuthContextID") => {
            nonnull(1, l, c);
            c.extend([
                LocalGet(1),
                call(MessageInfo, "getMap", l)?,
                literal(REQUIRED, l),
                Call(virtual_call(
                    MAP,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                LocalSet(2),
            ]);
            let string = l.classes.load_builtin(Builtin::String);
            c.push(LocalGet(2));
            l.type_test(string, c);
            c.extend([
                If(BlockType::Result(INT)),
                literal("true", l),
                LocalGet(2),
                Call(virtual_call(
                    Builtin::String,
                    "equalsIgnoreCase",
                    "(Ljava/lang/String;)Z",
                    l,
                )?),
                Else,
                I32Const(0),
                End,
                If(BlockType::Result(PAYLOAD)),
                literal("true", l),
                Else,
                literal("false", l),
                End,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        (ModuleConfig, "getAuthContext") => {
            let policies = l
                .classes
                .load("[Ljakarta/security/auth/message/MessagePolicy$TargetPolicy;")?;
            field(class, 0, 0, c);
            c.extend([
                NIL,
                StructNewDefault(ty(SenderPolicy, l)),
                StructNew(ty(TargetPolicy, l)),
                ArrayNewFixed {
                    array_type_index: policies,
                    array_size: 1,
                },
                literal("true", l),
                LocalGet(1),
                Call(virtual_call(
                    Builtin::String,
                    "equals",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
                StructNew(ty(MessagePolicy, l)),
                NIL,
            ]);
            field(class, 3, 0, c);
            c.extend([LocalGet(3), call(ServerAuthModule, "initialize", l)?]);
            field(class, 0, 0, c);
            c.push(StructNew(ty(ModuleContext, l)));
        }
        (ModuleContext, _) => {
            field(class, 0, 0, c);
            c.extend([LocalGet(1), LocalGet(2)]);
            if method.name == "validateRequest" {
                c.push(LocalGet(3));
            }
            c.push(call(ServerAuth, method.name, l)?);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
