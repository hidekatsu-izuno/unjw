//! Compile annotated clients to direct, typed callbacks. An unrelated invalid
//! endpoint must not prevent the application or another client from starting.
use super::*;
use crate::java::classfile::{
    AnnotationValue, ClassFile, INTERFACE, PUBLIC, RuntimeAnnotation, STATIC,
};
use crate::wasm::bytecode::boxing::Primitive;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Event {
    Open,
    Close,
    Error,
    Message(Builtin),
}

struct Callback {
    event: Event,
    method: MethodRef,
    args: Vec<Builtin>,
    partial: bool,
    array: bool,
    stream: Option<Builtin>,
    decoded: Option<String>,
    reply: bool,
    decode: Option<(Primitive, bool)>,
    box_reply: Option<Primitive>,
    limit: Option<i32>,
}

pub(in crate::wasm::bytecode) struct Plan {
    name: String,
    constructible: bool,
    configurator: Option<String>,
    protocols: Vec<String>,
    encoders: Vec<String>,
    decoders: Vec<String>,
    callbacks: Vec<Callback>,
    error: Option<&'static str>,
}

fn parse_callback(
    owner: &str,
    name: &str,
    desc: &str,
    annotation: &str,
    custom: bool,
    decoders: &[&index::Plan],
    parameter_annotations: &[Vec<RuntimeAnnotation>],
) -> Option<Callback> {
    let (mut parameters, result) = desc.strip_prefix('(')?.split_once(')')?;
    let mut args = Vec::new();
    let mut data = None;
    let mut partial = false;
    let mut array = false;
    let mut stream = None;
    let mut decoded = None;
    let last = Builtin::Wrapper(Primitive::Boolean);
    let mut decode = None;
    let mut config = false;
    let mut error = false;
    let mut reason = false;
    let mut attributes = parameter_annotations.iter();
    while !parameters.is_empty() {
        // A path argument is independent of the message body, even for
        // boolean (last fragment) and String (text message).
        if let Some(path) = attributes.next().and_then(|annotations| {
            annotations
                .iter()
                .find(|a| a.descriptor == "Ljakarta/websocket/server/PathParam;")
        }) {
            let AnnotationValue::String(_) = path.elements.get("value")? else {
                return None;
            };
            if let Some(rest) = parameters.strip_prefix('L') {
                let (ty, tail) = rest.split_once(';')?;
                if ty != "java/lang/String"
                    && Primitive::by_wrapper(ty).is_none_or(|p| p == Primitive::Void)
                {
                    return None;
                }
                parameters = tail;
            } else {
                if Primitive::of(parameters.as_bytes()[0])? == Primitive::Void {
                    return None;
                }
                parameters = &parameters[1..];
            }
            continue;
        }
        if let Some(tail) = parameters.strip_prefix('Z') {
            if partial {
                return None;
            }
            partial = true;
            args.push(last);
            parameters = tail;
            continue;
        }
        if let Some(p) = Primitive::of(parameters.as_bytes()[0]) {
            if p == Primitive::Void || data.is_some() {
                return None;
            }
            decode = Some((p, true));
            data = Some(Builtin::String);
            args.push(Builtin::Wrapper(p));
            parameters = &parameters[1..];
            continue;
        }
        if let Some(tail) = parameters.strip_prefix("[B") {
            if data.is_some() {
                return None;
            }
            array = true;
            data = Some(BYTES);
            args.push(BYTES);
            parameters = tail;
            continue;
        }
        let (arg, tail) = parameters.strip_prefix('L')?.split_once(';')?;
        parameters = tail;
        if let Some(p) = Primitive::by_wrapper(arg) {
            if p == Primitive::Void || data.is_some() {
                return None;
            }
            decode = Some((p, false));
            data = Some(Builtin::String);
            args.push(Builtin::Wrapper(p));
            continue;
        }
        let ty = match arg {
            "jakarta/websocket/Session" => B(Session),
            "jakarta/websocket/EndpointConfig" => {
                config = true;
                B(EndpointConfig)
            }
            "jakarta/websocket/CloseReason" => {
                reason = true;
                B(CloseReason)
            }
            "java/lang/Throwable" => {
                error = true;
                Builtin::Throwable
            }
            "java/io/Reader" | "java/io/InputStream" if data.is_none() => {
                // Duplicate detection uses the wire channel, not the parameter type.
                let text = arg == "java/io/Reader";
                data = Some(if text { Builtin::String } else { BYTES });
                let input = if text { READER } else { Builtin::InputStream };
                stream = Some(input);
                input
            }
            "java/lang/String" | "java/nio/ByteBuffer" | "jakarta/websocket/PongMessage"
                if data.is_none() =>
            {
                let ty = match arg {
                    "java/lang/String" => Builtin::String,
                    "java/nio/ByteBuffer" => BYTES,
                    _ => B(PongMessage),
                };
                data = Some(ty);
                ty
            }
            _ if data.is_none() => {
                let (contract, _) = decoders
                    .iter()
                    .flat_map(|plan| &plan.bindings)
                    .find(|(_, target)| target == arg)?;
                data = Some(if matches!(contract, DecoderText | DecoderTextStream) {
                    Builtin::String
                } else {
                    BYTES
                });
                decoded = Some(arg.to_owned());
                Builtin::Object
            }
            _ => return None,
        };
        if args.contains(&ty) {
            return None;
        }
        args.push(ty);
    }
    // A lone boolean is the message. Alongside text or binary it is
    // the last-fragment flag, irrespective of parameter order.
    if partial && data.is_none() {
        partial = false;
        decode = Some((Primitive::Boolean, true));
        data = Some(Builtin::String);
    }
    if partial && (decode.is_some() || stream.is_some() || decoded.is_some()) {
        return None;
    }
    let event = match annotation {
        "Ljakarta/websocket/OnOpen;" if !error && !reason && data.is_none() => Event::Open,
        "Ljakarta/websocket/OnClose;" if !error && !config && data.is_none() => Event::Close,
        "Ljakarta/websocket/OnError;" if error && !config && !reason && data.is_none() => {
            Event::Error
        }
        "Ljakarta/websocket/OnMessage;" if !error && !config && !reason => Event::Message(data?),
        _ => return None,
    };
    if partial && (!matches!(event, Event::Message(_)) || data == Some(B(PongMessage))) {
        return None;
    }
    let reply = result != "V";
    let box_reply = if reply && result.len() == 1 {
        Primitive::of(result.as_bytes()[0])
    } else {
        None
    };
    let boxed = result
        .strip_prefix('L')
        .and_then(|r| r.strip_suffix(';'))
        .and_then(Primitive::by_wrapper)
        .is_some_and(|p| p != Primitive::Void);
    if reply
        && (!matches!(event, Event::Message(_))
            || box_reply.is_none()
                && !boxed
                && !(custom && (result.starts_with('L') || result.starts_with('[')))
                && !matches!(
                    result,
                    "Ljava/lang/String;" | "Ljava/nio/ByteBuffer;" | "[B"
                ))
    {
        return None;
    }
    Some(Callback {
        event,
        method: MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: desc.into(),
        },
        args,
        partial,
        array,
        stream,
        decoded,
        reply,
        decode,
        box_reply,
        limit: None,
    })
}

fn inspect(file: &ClassFile, codecs: &index::Index) -> Result<Option<Plan>> {
    let Some(annotation) = file
        .runtime_annotations(|s| s == "Ljakarta/websocket/ClientEndpoint;")?
        .pop()
    else {
        return Ok(None);
    };
    inspect_endpoint(file, annotation, Some(codecs), false).map(Some)
}

pub(in crate::wasm::bytecode) fn validate_server<R: Read + Seek>(
    class: &str,
    linker: &mut Linker<R>,
) -> Result<String> {
    use anyhow::{Context, ensure};
    let file = linker
        .classes
        .bean_file(class)
        .context("missing WebSocket endpoint class")?;
    let annotation = file
        .runtime_annotations(|s| s == "Ljakarta/websocket/server/ServerEndpoint;")?
        .pop()
        .context("missing @ServerEndpoint")?;
    // Do not scan the class path for codecs when only built-in types are used.
    let codecs = matches!(annotation.elements.get("decoders"), Some(AnnotationValue::Array(values)) if !values.is_empty())
        .then(|| index::plans(linker));
    let Some(AnnotationValue::String(path)) = annotation.elements.get("value") else {
        anyhow::bail!("missing @ServerEndpoint path");
    };
    let path = String::from_utf16(path)?;
    let plan = inspect_endpoint(&file, annotation, codecs.as_deref(), true)?;
    ensure!(
        plan.constructible,
        "{class} needs a public no-argument constructor"
    );
    if let Some(error) = plan.error {
        anyhow::bail!("{class}: {error}");
    }
    Ok(path)
}

fn inspect_endpoint(
    file: &ClassFile,
    annotation: RuntimeAnnotation,
    codecs: Option<&index::Index>,
    server: bool,
) -> Result<Plan> {
    let mut plan = Plan {
        name: file.name.clone(),
        constructible: file
            .methods
            .iter()
            .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0),
        configurator: None,
        protocols: vec![],
        encoders: vec![],
        decoders: vec![],
        callbacks: vec![],
        error: None,
    };
    // WSC 4.8 scopes annotations to their declaring class. An ordinary
    // superclass is fine, but never copy its annotations onto overrides.
    if file.access & (PUBLIC | ABSTRACT | INTERFACE) != PUBLIC {
        plan.error = Some("Annotated WebSocket clients must be public concrete classes");
    }
    for (key, value) in annotation.elements {
        match (key.as_str(), value) {
            ("value", AnnotationValue::String(_)) if server => {}
            ("configurator", AnnotationValue::Class(_)) if server => {}
            ("subprotocols", AnnotationValue::Array(values)) => {
                for value in values {
                    if let AnnotationValue::String(s) = value {
                        plan.protocols.push(String::from_utf16(&s)?);
                    }
                }
            }
            ("encoders" | "decoders", AnnotationValue::Array(values)) => {
                for value in values {
                    if let AnnotationValue::Class(desc) = value
                        && let Some(name) = desc.strip_prefix('L').and_then(|s| s.strip_suffix(';'))
                    {
                        if key == "encoders" {
                            plan.encoders.push(name.to_owned());
                        } else {
                            plan.decoders.push(name.to_owned());
                        }
                    } else {
                        plan.error = Some("Invalid WebSocket codec declaration");
                    }
                }
            }
            ("configurator", AnnotationValue::Class(name))
                if name == "Ljakarta/websocket/ClientEndpointConfig$Configurator;" => {}
            ("configurator", AnnotationValue::Class(name)) => {
                plan.configurator = name
                    .strip_prefix('L')
                    .and_then(|s| s.strip_suffix(';'))
                    .map(str::to_owned);
                if plan.configurator.is_none() {
                    plan.error = Some("Invalid WebSocket configurator");
                }
            }
            _ => plan.error = Some("Unsupported WebSocket codec or configurator"),
        }
    }
    let decoders = plan
        .decoders
        .iter()
        .filter_map(|name| codecs?.decoders.iter().find(|d| &d.name == name))
        .collect::<Vec<_>>();
    for m in &file.methods {
        let mut annotated = false;
        for a in file.runtime_member_annotations(&m.name, &m.descriptor, false)? {
            if !matches!(
                a.descriptor.as_str(),
                "Ljakarta/websocket/OnMessage;"
                    | "Ljakarta/websocket/OnOpen;"
                    | "Ljakarta/websocket/OnClose;"
                    | "Ljakarta/websocket/OnError;"
            ) {
                continue;
            }
            let parameter_annotations = if server {
                file.runtime_parameter_annotations(&m.name, &m.descriptor)?
            } else {
                None
            };
            let Some(mut callback) = parse_callback(
                &file.name,
                &m.name,
                &m.descriptor,
                &a.descriptor,
                !plan.encoders.is_empty(),
                &decoders,
                parameter_annotations.as_deref().unwrap_or_default(),
            ) else {
                plan.error = Some("Unsupported WebSocket callback signature");
                continue;
            };
            if annotated
                || m.access & (PUBLIC | STATIC | ABSTRACT) != PUBLIC
                || plan.callbacks.iter().any(|old| old.event == callback.event)
            {
                plan.error = Some("Duplicate or inaccessible WebSocket callback");
            }
            annotated = true;
            if let Some(AnnotationValue::Long(n)) = a.elements.get("maxMessageSize") {
                // OnMessage.maxMessageSize only applies to whole messages.
                if *n >= 0 && !callback.partial && callback.stream.is_none() {
                    if *n > i64::from(i32::MAX) {
                        plan.error = Some("Unsupported WebSocket message size");
                    } else {
                        callback.limit = Some(*n as i32);
                    }
                }
            }
            plan.callbacks.push(callback);
        }
    }
    Ok(plan)
}

fn plans<R: Read + Seek>(l: &mut Linker<R>) -> Result<Rc<Vec<Plan>>> {
    if let Some(plans) = &l.websocket_clients {
        return Ok(plans.clone());
    }
    let mut plans = vec![];
    let codecs = index::plans(l);
    for name in &codecs.annotated {
        if let Some(file) = l.classes.bean_file(name) {
            if let Some(plan) = inspect(&file, &codecs)? {
                plans.push(plan);
            }
        }
    }
    plans.sort_by(|a, b| a.name.cmp(&b.name));
    let plans = Rc::new(plans);
    l.websocket_clients = Some(plans.clone());
    Ok(plans)
}

fn instantiate<R: Read + Seek>(
    class: u32,
    name: &str,
    target: u32,
    message: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ty = l.allocate(class, name)?;
    let init = l
        .construct(
            class,
            &MethodRef {
                class: name.to_owned(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            ty,
            ty,
        )?
        .ok_or_else(|| anyhow::anyhow!("missing endpoint constructor"))?;
    c.push(Block(E));
    exceptions::open_catch(c);
    c.extend([
        Call(l.initialize(ty)),
        l.new_object(ty),
        LocalTee(target),
        Call(init),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(LocalSet(3));
    c.extend(exceptions::new_throwable(
        l.exception(B(DeploymentException)),
        LocalGet(3),
        Call(concat::word(message, l)),
        true,
    ));
    c.extend([Throw(exceptions::TAG), End]);
    Ok(())
}

pub(super) fn connect<R: Read + Seek>(
    class: u32,
    by_class: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    nonnull(2, l, c);
    c.push(LocalGet(1));
    if !by_class {
        c.push(Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?));
    }
    c.push(LocalSet(3));
    for (index, plan) in plans(l)?.iter().enumerate() {
        let ty = l.classes.load(&plan.name)?;
        c.extend([LocalGet(3), Call(l.class_mirror(ty).1), RefEq, If(E)]);
        if let Some(error) = plan.error {
            reject(error, l, c);
            c.push(End);
            continue;
        }
        if by_class {
            if !plan.constructible {
                reject(
                    "WebSocket client needs a public no-argument constructor",
                    l,
                    c,
                );
                c.push(End);
                continue;
            }
            instantiate(
                class,
                &plan.name,
                1,
                "WebSocket endpoint construction failed",
                l,
                c,
            )?;
        }
        if let Some(name) = &plan.configurator {
            let valid = l.classes.bean_file(name).is_some_and(|file| {
                file.access & (PUBLIC | ABSTRACT | INTERFACE) == PUBLIC
                    && file.methods.iter().any(|m| {
                        m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0
                    })
            });
            if !valid || {
                let ty = l.classes.load(name)?;
                let base = l.classes.load_builtin(B(ClientEndpointConfigConfigurator));
                !l.classes.is_assignable(ty, base)
            } {
                reject("Invalid WebSocket client configurator", l, c);
                c.push(End);
                continue;
            }
            instantiate(
                class,
                name,
                3,
                "WebSocket configurator construction failed",
                l,
                c,
            )?;
        }
        let builder = B(ClientEndpointConfigBuilder);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(index as i32),
            StructNew(l.builtin_instance(B(AnnotatedEndpoint))),
            Call(static_call(
                class,
                builder,
                "create",
                "()Ljakarta/websocket/ClientEndpointConfig$Builder;",
                l,
            )?),
        ]);
        if plan.configurator.is_some() {
            c.extend([
                LocalGet(3),
                Call(virtual_call(builder, "configurator",
                    "(Ljakarta/websocket/ClientEndpointConfig$Configurator;)Ljakarta/websocket/ClientEndpointConfig$Builder;", l)?),
            ]);
        }
        for (method, items) in [
            ("preferredSubprotocols", &plan.protocols),
            ("encoders", &plan.encoders),
            ("decoders", &plan.decoders),
        ] {
            if items.is_empty() {
                continue;
            }
            let (list, init) =
                constructor(class, Builtin::Collections(Collection::ArrayList), "()V", l)?;
            c.extend([StructNewDefault(list), LocalTee(3), Call(init)]);
            for item in items {
                let value = if method != "preferredSubprotocols" {
                    let ty = l.classes.load(item)?;
                    l.class_mirror(ty).1
                } else {
                    concat::word(item, l)
                };
                c.extend([
                    LocalGet(3),
                    Call(value),
                    Call(virtual_call(
                        Builtin::Collections(Collection::List),
                        "add",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    Drop,
                ]);
            }
            c.extend([
                LocalGet(3),
                Call(virtual_call(
                    builder,
                    method,
                    "(Ljava/util/List;)Ljakarta/websocket/ClientEndpointConfig$Builder;",
                    l,
                )?),
            ]);
        }
        c.extend([Call(virtual_call(builder,"build","()Ljakarta/websocket/ClientEndpointConfig;",l)?),LocalGet(2),
            Call(virtual_call(B(WebSocketContainer),"connectToServer","(Ljakarta/websocket/Endpoint;Ljakarta/websocket/ClientEndpointConfig;Ljava/net/URI;)Ljakarta/websocket/Session;",l)?),Return,End]);
    }
    reject("Missing @ClientEndpoint", l, c);
    Ok(vec![PAYLOAD])
}

fn register<R: Read + Seek>(
    class: u32,
    cb: &Callback,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let Event::Message(data) = cb.event else {
        return Ok(());
    };
    if let Some(limit) = cb.limit.filter(|_| data != B(PongMessage)) {
        let setter = if data == Builtin::String {
            "setMaxTextMessageBufferSize"
        } else {
            "setMaxBinaryMessageBufferSize"
        };
        c.extend([
            LocalGet(1),
            I32Const(limit),
            Call(virtual_call(B(Session), setter, "(I)V", l)?),
        ]);
    }
    let ty = if let Some(decoded) = &cb.decoded {
        l.classes.load(decoded)?
    } else if cb.array {
        l.classes.load("[B")?
    } else {
        l.classes.load_builtin(cb.stream.unwrap_or(data))
    };
    c.extend([LocalGet(1), Call(l.class_mirror(ty).1)]);
    field(class, 0, 0, c);
    field(class, 1, 0, c);
    c.push(LocalGet(1));
    if !cb.partial {
        c.extend([I32Const(cb.limit.unwrap_or(-1)), I64Const(0)]);
    }
    c.extend([
        StructNew(l.builtin_instance(B(if cb.partial {
            AnnotatedPartial
        } else {
            AnnotatedHandler
        }))),
        Call(virtual_call(
            B(Session),
            "addMessageHandler",
            if cb.partial {
                "(Ljava/lang/Class;Ljakarta/websocket/MessageHandler$Partial;)V"
            } else {
                "(Ljava/lang/Class;Ljakarta/websocket/MessageHandler$Whole;)V"
            },
            l,
        )?),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::websocket) fn callback<R: Read + Seek>(
    class: u32,
    name: &str,
    partial: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let message = name == "onMessage";
    let tmp = if partial { 3 } else { 2 };
    for (index, plan) in plans(l)?.iter().enumerate() {
        if plan.error.is_some()
            || (name == "onError" && !plan.callbacks.iter().any(|cb| cb.event == Event::Error))
        {
            continue;
        }
        field(class, 1, 0, c);
        c.extend([I32Const(index as i32), I32Eq, If(E)]);
        if name == "onOpen" {
            for cb in &plan.callbacks {
                register(class, cb, l, c)?;
            }
        }
        for cb in &plan.callbacks {
            match (name, cb.event) {
                ("onOpen", Event::Open) | ("onClose", Event::Close) | ("onError", Event::Error) => {
                }
                ("onMessage", Event::Message(data)) if cb.partial == partial => {
                    if let Some(decoded) = &cb.decoded {
                        let target = l.classes.load(decoded)?;
                        c.extend([
                            Call(l.class_mirror(target).1),
                            LocalGet(1),
                            Call(virtual_call(
                                Builtin::Class,
                                "isInstance",
                                "(Ljava/lang/Object;)Z",
                                l,
                            )?),
                            If(E),
                        ]);
                    } else {
                        let ty = if let Some(stream) = cb.stream {
                            stream
                        } else if data == B(PongMessage) {
                            B(PongData)
                        } else {
                            data
                        };
                        c.extend([
                            LocalGet(1),
                            RefTestNonNull(HeapType::Concrete(if cb.array {
                                l.classes.load("[B")?
                            } else {
                                l.classes.load_builtin(ty)
                            })),
                            If(E),
                        ]);
                    }
                }
                _ => continue,
            }
            if let Some((primitive, _)) = cb.decode {
                decode_text(class, primitive, l, c)?;
            }
            field(class, 0, 0, c);
            for &arg in &cb.args {
                if let Builtin::Wrapper(primitive) = arg {
                    if let Some((_, unbox)) = cb.decode {
                        c.push(LocalGet(2));
                        if unbox {
                            c.push(Call(virtual_call(
                                arg,
                                &format!("{}Value", primitive.name()),
                                &format!("(){}", primitive.descriptor()),
                                l,
                            )?));
                        }
                    } else {
                        c.push(LocalGet(2));
                    }
                } else if arg == B(Session) {
                    if message {
                        field(class, 2, 0, c);
                    } else {
                        c.push(LocalGet(1));
                    }
                } else {
                    c.push(LocalGet(if message { 1 } else { 2 }));
                }
            }
            c.push(Call(l.virtual_call(class, &cb.method, false)?.0));
            if let Some(primitive) = cb.box_reply {
                c.push(Call(static_call(
                    class,
                    Builtin::Wrapper(primitive),
                    "valueOf",
                    &format!("({})L{};", primitive.descriptor(), primitive.wrapper()),
                    l,
                )?));
            }
            if cb.reply {
                c.extend([LocalTee(tmp), RefIsNull, I32Eqz, If(E)]);
                field(class, 2, 0, c);
                c.extend([
                    Call(virtual_call(
                        B(Session),
                        "getBasicRemote",
                        "()Ljakarta/websocket/RemoteEndpoint$Basic;",
                        l,
                    )?),
                    LocalGet(tmp),
                    Call(virtual_call(
                        B(RemoteEndpointBasic),
                        "sendObject",
                        "(Ljava/lang/Object;)V",
                        l,
                    )?),
                    End,
                ]);
            }
            if message {
                c.push(End);
            }
        }
        c.extend([Return, End]);
    }
    if name == "onError" {
        diagnostic(2, "Unhandled WebSocket error: ", l, c)?;
    }
    Ok(if message {
        vec![PAYLOAD; if partial { 1 } else { 2 }]
    } else {
        vec![]
    })
}

// Only conversion errors become DecodeException. Invoke the application
// outside this catch so exceptions in user code retain their original type.
fn decode_text<R: Read + Seek>(
    class: u32,
    p: Primitive,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let wrapper = Builtin::Wrapper(p);
    c.push(Block(E));
    exceptions::open_catch(c);
    if p == Primitive::Char {
        c.extend([
            LocalGet(1),
            Call(virtual_call(Builtin::String, "length", "()I", l)?),
            I32Const(1),
            I32Ne,
            If(E),
        ]);
        c.extend(exceptions::throw_new(
            l.exception(Builtin::IllegalArgumentException),
        ));
        c.extend([
            End,
            LocalGet(1),
            I32Const(0),
            Call(virtual_call(Builtin::String, "charAt", "(I)C", l)?),
            Call(static_call(
                class,
                wrapper,
                "valueOf",
                "(C)Ljava/lang/Character;",
                l,
            )?),
            LocalSet(2),
        ]);
    } else {
        let (ty, init) = constructor(class, wrapper, "(Ljava/lang/String;)V", l)?;
        c.extend([StructNewDefault(ty), LocalTee(2), LocalGet(1), Call(init)]);
    }
    c.push(Br(2));
    exceptions::close_catch(c);
    c.extend([
        LocalTee(3),
        RefTestNonNull(HeapType::Concrete(
            l.exception(Builtin::IllegalArgumentException),
        )),
        I32Eqz,
        If(E),
        LocalGet(3),
        Throw(exceptions::TAG),
        End,
    ]);
    let (ty, init) = constructor(
        class,
        B(DecodeException),
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(2),
        LocalGet(1),
        Call(concat::word("Cannot decode WebSocket text", l)),
        LocalGet(3),
        Call(init),
    ]);
    field(class, 2, 0, c);
    c.extend([LocalGet(2), Call(receive::reporter(l)?), Return, End]);
    Ok(())
}
