//! Bind REST resource calls to the same servlet ABI as other WAR endpoints.
use super::classfile::{Code, ExceptionHandler, Pool, StackMap, VerificationType};
use super::servlet::{
    HTTP, REQ, RES, constructor, finish, finish_class, interface, literal, method,
};
use anyhow::Result;
use std::collections::BTreeMap;

mod collection;
pub(crate) use collection::Collection;
mod entity;
pub(crate) mod mapper;
mod parameter;
mod registration;
pub(crate) use registration::registration;
mod validation;
pub(crate) use parameter::Converter;
pub(crate) use validation::{VALIDATION_ERROR, VIOLATION, Validation};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Entity {
    Response,
    Custom,
    Parts,
    Text,
    Bytes,
    JsonObject,
    JsonArray,
    JsonStructure,
    JsonValue,
}

impl Entity {
    pub(crate) fn from_descriptor(ty: &str) -> Option<Self> {
        Some(match ty {
            "Ljava/lang/String;" => Self::Text,
            "[B" => Self::Bytes,
            "Ljakarta/json/JsonObject;" => Self::JsonObject,
            "Ljakarta/json/JsonArray;" => Self::JsonArray,
            "Ljakarta/json/JsonStructure;" => Self::JsonStructure,
            "Ljakarta/json/JsonValue;" => Self::JsonValue,
            _ => return None,
        })
    }

    fn class(self) -> &'static str {
        match self {
            Self::Custom => "java/lang/Object",
            Self::Response => "jakarta/ws/rs/core/Response",
            Self::Parts => "java/util/List",
            Self::Text => STRING,
            Self::Bytes => "[B",
            Self::JsonObject => "jakarta/json/JsonObject",
            Self::JsonArray => "jakarta/json/JsonArray",
            Self::JsonStructure => "jakarta/json/JsonStructure",
            Self::JsonValue => "jakarta/json/JsonValue",
        }
    }

    pub(crate) fn media(self) -> &'static str {
        match self {
            Self::Parts => "multipart/form-data",
            Self::Text => "text/plain;charset=UTF-8",
            Self::Response | Self::Custom | Self::Bytes => "application/octet-stream",
            _ => "application/json",
        }
    }
}

pub(crate) struct Injection {
    pub owner: String,
    pub name: String,
    pub descriptor: String,
    pub binding: Binding,
}

pub(crate) struct Construction {
    pub class: String,
    pub descriptor: String,
    pub arguments: Vec<Binding>,
    pub members: Vec<Injection>,
}

impl Construction {
    pub(crate) fn uses_form(&self) -> bool {
        self.arguments.iter().any(Binding::uses_form)
            || self.members.iter().any(|member| member.binding.uses_form())
    }
}

pub(crate) enum Input {
    Sse,
    EventSink,
    Bean(Box<Construction>),
    Body(Entity),
    Path(Capture, bool),
    Query(String),
    EncodedQuery(String),
    Matrix(String),
    EncodedMatrix(String),
    Cookie(String),
    Form(String),
    EncodedForm(String),
    Part(String, &'static str),
    Header(String),
}

pub(crate) struct Binding {
    pub collection: Option<Collection>,
    pub input: Input,
    pub default: Option<String>,
    pub converter: Option<Converter>,
}

impl Binding {
    pub(crate) fn uses_form(&self) -> bool {
        match &self.input {
            Input::Bean(bean) => bean.uses_form(),
            Input::Form(_) | Input::EncodedForm(_) => true,
            _ => false,
        }
    }
}

pub(crate) use crate::wasm::archive_runtime::rest::{Capture, Tail};

pub(crate) struct Mapper {
    pub error: String,
    pub holder: Option<String>,
    pub validation_error: bool,
}

const MAPPER_DESC: &str = "Ljakarta/ws/rs/ext/ExceptionMapper;";

// Lazy class initialization shares one provider across all resource servlets.
pub(crate) fn mapper_holder(name: &str, provider: &str, release: u16) -> Result<Vec<u8>> {
    use crate::java::classfile::{FINAL, PUBLIC, STATIC};
    let mut pool = Pool::default();
    let field = validation::field("INSTANCE", MAPPER_DESC, PUBLIC | STATIC | FINAL);
    let mut code = Code::default();
    code.indexed(0xbb, pool.class(provider)?, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    code.indexed(0xb7, pool.member(10, provider, "<init>", "()V")?, 1, 0)?;
    code.indexed(0xb3, pool.member(9, name, "INSTANCE", MAPPER_DESC)?, 1, 0)?;
    code.op(&[0xb1], 0, 0)?;
    let mut init = validation::field("<clinit>", "()V", STATIC);
    init.body = Some(code.body(0, vec![], vec![])?);
    finish_class(pool, name, "java/lang/Object", release, &[field], &[init])
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Lifetime {
    Request,
    Instance,
    Either,
}

pub(crate) struct Endpoint {
    pub lifetime: Lifetime,
    pub registration: Option<usize>,
    pub writers: bool,
    pub readers: bool,
    pub parameter_providers: bool,
    pub mappers: std::sync::Arc<[Mapper]>,
    pub tail: Tail,
    pub resource: Construction,
    pub name: String,
    pub descriptor: String,
    pub inputs: Vec<Binding>,
    pub validation: Validation,
    pub output: Option<Entity>,
    pub consumes: Vec<String>,
    pub media: String,
}

const STRING: &str = "java/lang/String";

fn status(pool: &mut Pool, code: &mut Code, status: u16) -> Result<()> {
    let [hi, lo] = status.to_be_bytes();
    code.op(&[0x2c, 0x11, hi, lo], 0, 2)?;
    interface(code, pool.member(11, RES, "setStatus", "(I)V")?, 2, 0)?;
    code.op(&[0xb1], 0, 0)
}

// All forward branches here skip a fixed-size straight-line block and merge
// with an empty operand stack. Keep the offset tied to the emitted block.
fn emit_if(
    code: &mut Code,
    locals: &[VerificationType],
    opcode: u8,
    pop: u16,
    emit: impl FnOnce(&mut Code) -> Result<()>,
) -> Result<()> {
    code.op(&[opcode, 0, 8], pop, 0)?;
    let jump = code.position();
    code.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
    code.add_frames(vec![StackMap {
        offset: code.position(),
        locals: locals.to_vec(),
        stack: vec![],
    }]);
    emit(code)?;
    code.patch_jump(jump, jump + 1, code.position())?;
    code.add_frames(vec![StackMap {
        offset: code.position(),
        locals: locals.to_vec(),
        stack: vec![],
    }]);
    Ok(())
}

pub(crate) fn servlet(
    name: &str,
    release: u16,
    trailing: bool,
    endpoints: &BTreeMap<&'static str, Vec<Endpoint>>,
) -> Result<Vec<u8>> {
    let mut pool = Pool::default();
    let owners = endpoints.values().flatten().filter_map(|e| e.registration)
        .collect::<std::collections::BTreeSet<_>>();
    let mut methods = if owners.is_empty() {
        vec![constructor(&mut pool)?]
    } else {
        registration::guarded_methods(&mut pool, name, &owners)?
    };
    let mut checks = validation::Checks::default();
    for (&verb, candidates) in endpoints {
        let mut code = Code::default();
        let mut locals = [name, REQ, RES]
            .into_iter()
            .map(|n| pool.class(n).map(VerificationType::Object))
            .collect::<Result<Vec<_>>>()?;
        let string = VerificationType::Object(pool.class(STRING)?);
        if trailing {
            code.op(&[0x2b], 0, 1)?;
            interface(
                &mut code,
                pool.member(11, REQ, "getPathInfo", "()Ljava/lang/String;")?,
                1,
                1,
            )?;
            code.local(0x3a, 3, 1, 0)?;
            locals.push(string);
            code.local(0x19, 3, 0, 1)?;
            emit_if(&mut code, &locals, 0xc6, 1, |c| status(&mut pool, c, 404))?;
        }
        if candidates
            .iter()
            .any(|e| matches!(&e.tail, Tail::Segments(parts) if !parts.is_empty()))
        {
            code.local(0x19, 3, 0, 1)?;
            literal(&mut pool, &mut code, "/")?;
            code.op(&[0x02], 0, 1)?; // Negative limit retains empty segments.
            code.indexed(
                0xb6,
                pool.member(
                    10,
                    STRING,
                    "split",
                    "(Ljava/lang/String;I)[Ljava/lang/String;",
                )?,
                3,
                1,
            )?;
            code.local(0x3a, 4, 1, 0)?;
            locals.push(VerificationType::Object(pool.class("[Ljava/lang/String;")?));
        }
        let mut max_locals = locals.len() as u16;
        for group in candidates.chunk_by(|a, b| a.tail == b.tail) {
            let mut selected = locals.clone();
            let mut inactive = None;
            if owners.len() > 1 {
                let ids = group.iter().filter_map(|e| e.registration).collect();
                registration::any_enabled(&mut pool, &mut code, &ids)?;
                code.op(&[0x9a, 0, 8], 1, 0)?;
                inactive = Some(code.position());
                code.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
                code.add_frames(vec![StackMap {
                    offset: code.position(),
                    locals: locals.clone(),
                    stack: vec![],
                }]);
            }
            let mut skips = match &group[0].tail {
                Tail::Segments(parts) => match_tail(&mut pool, &mut code, &locals, parts)?,
                Tail::Regex { expression, .. } => {
                    let pattern = checks.pattern(name, &mut pool, expression)?;
                    match_expression(&mut pool, &mut code, &mut selected, pattern)?
                }
            };
            max_locals = max_locals.max(negotiate(
                &mut pool,
                &mut code,
                selected,
                group,
                name,
                &mut checks,
            )?);
            skips.extend(inactive);
            if !skips.is_empty() {
                for jump in skips {
                    code.patch_jump(jump, jump + 1, code.position())?;
                }
                code.add_frames(vec![StackMap {
                    offset: code.position(),
                    locals: locals.clone(),
                    stack: vec![],
                }]);
            }
        }
        if trailing || owners.len() > 1 {
            status(&mut pool, &mut code, 404)?;
        }
        methods.push(method(verb, code, max_locals)?);
    }
    let fields = checks.finish(&mut methods)?;
    if fields.is_empty() {
        finish(pool, name, release, &methods)
    } else {
        finish_class(pool, name, HTTP, release, &fields, &methods)
    }
}

const MATCHER: &str = "java/util/regex/Matcher";

fn match_expression(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    field: u16,
) -> Result<Vec<usize>> {
    let slot = locals.len() as u16;
    code.indexed(0xb2, field, 0, 1)?;
    code.local(0x19, 3, 0, 1)?;
    code.indexed(
        0xb6,
        pool.member(
            10,
            "java/util/regex/Pattern",
            "matcher",
            "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",
        )?,
        2,
        1,
    )?;
    code.local(0x3a, slot, 1, 0)?;
    let matcher = VerificationType::Object(pool.class(MATCHER)?);
    locals.push(matcher);
    code.local(0x19, slot, 0, 1)?;
    code.indexed(0xb6, pool.member(10, MATCHER, "matches", "()Z")?, 1, 1)?;
    code.op(&[0x9a, 0, 8], 1, 0)?;
    let jump = code.position();
    code.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
    code.add_frames(vec![StackMap {
        offset: code.position(),
        locals: locals.clone(),
        stack: vec![],
    }]);
    // On success the group returns directly, so its matcher can replace
    // the raw path. A failed match leaves the path intact for the next group.
    code.local(0x19, slot, 0, 1)?;
    code.local(0x3a, 3, 1, 0)?;
    locals[3] = matcher;
    locals.pop();
    Ok(vec![jump])
}

fn segment(pool: &mut Pool, code: &mut Code, index: i32) -> Result<()> {
    code.local(0x19, 4, 0, 1)?;
    code.indexed(0x13, pool.integer(index)?, 0, 1)?;
    code.op(&[0x32], 2, 1) // aaload
}

// Each failed comparison jumps past the complete resource group. Check the
// length before indexing and finish matching before touching the request body.
fn match_tail(
    pool: &mut Pool,
    code: &mut Code,
    locals: &[VerificationType],
    tail: &[Option<String>],
) -> Result<Vec<usize>> {
    let mut skips = Vec::new();
    if tail.is_empty() {
        return Ok(skips);
    }
    let mut require = |code: &mut Code, opcode: u8, pop: u16| -> Result<()> {
        code.op(&[opcode, 0, 8], pop, 0)?;
        skips.push(code.position());
        code.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
        code.add_frames(vec![StackMap {
            offset: code.position(),
            locals: locals.to_vec(),
            stack: vec![],
        }]);
        Ok(())
    };
    code.local(0x19, 4, 0, 1)?;
    code.op(&[0xbe], 1, 1)?;
    code.indexed(0x13, pool.integer(i32::try_from(tail.len() + 1)?)?, 0, 1)?;
    require(code, 0x9f, 2)?;
    for (i, part) in tail.iter().enumerate() {
        segment(pool, code, i32::try_from(i + 1)?)?;
        if let Some(text) = part {
            literal(pool, code, text)?;
            code.indexed(
                0xb6,
                pool.member(10, STRING, "equals", "(Ljava/lang/Object;)Z")?,
                2,
                1,
            )?;
            require(code, 0x9a, 1)?;
        } else {
            code.indexed(0xb6, pool.member(10, STRING, "isEmpty", "()Z")?, 1, 1)?;
            require(code, 0x99, 1)?;
        }
    }
    Ok(skips)
}

fn negotiate(
    pool: &mut Pool,
    code: &mut Code,
    mut locals: Vec<VerificationType>,
    candidates: &[Endpoint],
    name: &str,
    checks: &mut validation::Checks,
) -> Result<u16> {
    let string = VerificationType::Object(pool.class(STRING)?);
    if let [endpoint] = candidates {
        entity::check_media(pool, code, &mut locals, &endpoint.consumes)?;
    }
    // Ask the actual request (including wrappers) for every Accept field.
    // A rejected request must not consume its entity or invoke the resource.
    literal(pool, code, ",")?;
    code.op(&[0x2b], 0, 1)?;
    literal(pool, code, "Accept")?;
    interface(
        code,
        pool.member(
            11,
            REQ,
            "getHeaders",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
        )?,
        2,
        1,
    )?;
    code.indexed(
        0xb8,
        pool.member(
            10,
            "java/util/Collections",
            "list",
            "(Ljava/util/Enumeration;)Ljava/util/ArrayList;",
        )?,
        1,
        1,
    )?;
    code.indexed(
        0xb8,
        pool.member(
            10,
            STRING,
            "join",
            "(Ljava/lang/CharSequence;Ljava/lang/Iterable;)Ljava/lang/String;",
        )?,
        2,
        1,
    )?;
    let accept = locals.len() as u16;
    code.local(0x3a, accept, 1, 0)?;
    locals.push(string);
    let max_locals = if let [endpoint] = candidates {
        invoke(pool, code, &locals, accept, endpoint, name, checks)?
    } else {
        dispatch(pool, code, &mut locals, accept, candidates, name, checks)?
    };
    Ok(max_locals)
}

// Each branch returns from the servlet. Its entity and argument locals may be
// reused by the other branches, even when their Java types differ.
fn dispatch(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    accept: u16,
    candidates: &[Endpoint],
    servlet: &str,
    checks: &mut validation::Checks,
) -> Result<u16> {
    use crate::wasm::archive_runtime::rest_media;
    let content = entity::request_text(
        pool,
        code,
        locals,
        "getContentType",
        "application/octet-stream",
    )?;
    code.local(0x19, content, 0, 1)?;
    code.local(0x19, accept, 0, 1)?;
    if candidates.iter().any(|e| e.registration != candidates[0].registration) {
        let field = checks.selected_media(pool, servlet, candidates)?;
        code.indexed(0xb2, field, 0, 1)?;
    } else {
        let encoded = candidates.iter()
            .map(|e| rest_media::candidate(&e.consumes, &e.media))
            .collect::<Vec<_>>().join("\n\n");
        literal(pool, code, &encoded)?;
    }
    code.indexed(
        0xb8,
        pool.member(
            10,
            "unjw/internal/ArchiveServletRequest",
            "selectResource",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
        )?,
        3,
        1,
    )?;
    let index = locals.len() as u16;
    code.local(0x36, index, 1, 0)?;
    locals.push(VerificationType::Integer);
    code.local(0x15, index, 0, 1)?;
    code.indexed(0x13, pool.integer(rest_media::UNSUPPORTED)?, 0, 1)?;
    emit_if(code, locals, 0x9f, 2, |c| status(pool, c, 415))?;
    let mut max = locals.len() as u16;
    for (i, endpoint) in candidates.iter().enumerate() {
        code.local(0x15, index, 0, 1)?;
        code.indexed(0x13, pool.integer(i as i32)?, 0, 1)?;
        emit_if(code, locals, 0x9f, 2, |c| {
            max = max.max(invoke(pool, c, locals, accept, endpoint, servlet, checks)?);
            Ok(())
        })?;
    }
    status(pool, code, 406)?;
    Ok(max)
}

fn request_value(pool: &mut Pool, code: &mut Code, getter: &str, key: Option<&str>) -> Result<()> {
    code.op(&[0x2b], 0, 1)?;
    if let Some(key) = key {
        literal(pool, code, key)?;
    } else {
        code.op(&[0x01], 0, 1)?;
    }
    let method = pool.member(
        10,
        "unjw/internal/ArchiveServletRequest",
        getter,
        "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;",
    )?;
    code.indexed(0xb8, method, 2, 1)
}

// Resolve arguments before NEW so conversion handlers never see uninitialized
// objects. Leave the fully populated receiver on the stack for validation.
fn construct(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    next: &mut u16,
    plan: &Construction,
    converters: &mut validation::InjectionConverters<'_>,
) -> Result<()> {
    let class = &plan.class;
    let mut args = Vec::with_capacity(plan.arguments.len());
    for (index, binding) in plan.arguments.iter().enumerate() {
        let converter = converters.resolve(pool, class, "<init>", &plan.descriptor, index, binding)?;
        args.push(argument(pool, code, locals, next, None, binding, converter, converters)?);
    }
    code.indexed(0xbb, pool.class(class)?, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    let mut width = 1;
    for arg in args {
        width += arg.load(code)?;
    }
    code.indexed(
        0xb7,
        pool.member(10, class, "<init>", &plan.descriptor)?,
        width,
        0,
    )?;
    if plan.members.is_empty() {
        return Ok(());
    }
    let slot = *next;
    *next += 1;
    code.local(0x3a, slot, 1, 0)?;
    locals.push(VerificationType::Object(pool.class(class)?));
    for member in &plan.members {
        // Conversion may branch or return an HTTP error. Keep the
        // operand stack empty until the value is ready to inject.
        let converter = converters.resolve(pool, &member.owner, &member.name, &member.descriptor, 0, &member.binding)?;
        let value = argument(pool, code, locals, next, None, &member.binding, converter, converters)?;
        code.local(0x19, slot, 0, 1)?;
        let width = value.load(code)?;
        let (opcode, tag) = if member.descriptor.starts_with('(') {
            (0xb6, 10)
        } else {
            (0xb5, 9)
        };
        let target = pool.member(tag, &member.owner, &member.name, &member.descriptor)?;
        code.indexed(opcode, target, 1 + width, 0)?;
    }
    code.local(0x19, slot, 0, 1)
}

fn path_value(pool: &mut Pool, code: &mut Code, capture: Capture, encoded: bool) -> Result<()> {
    if encoded {
        code.op(&[0x2b], 0, 1)?;
        match capture {
            Capture::Segment(index) => {
                code.indexed(0x13, pool.integer(index)?, 0, 1)?;
                code.op(&[0x02], 0, 1)?; // end = -1 denotes a segment index.
            }
            Capture::Group(group) => {
                for method in ["start", "end"] {
                    code.local(0x19, 3, 0, 1)?;
                    code.indexed(0x13, pool.integer(i32::try_from(group)?)?, 0, 1)?;
                    code.indexed(0xb6, pool.member(10, MATCHER, method, "(I)I")?, 2, 1)?;
                }
            }
        }
        let getter = pool.member(
            10,
            "unjw/internal/ArchiveServletRequest",
            "restEncodedPath",
            "(Ljakarta/servlet/http/HttpServletRequest;II)Ljava/lang/String;",
        )?;
        return code.indexed(0xb8, getter, 3, 1);
    }
    match capture {
        Capture::Segment(index) => segment(pool, code, index)?,
        Capture::Group(group) => {
            code.local(0x19, 3, 0, 1)?;
            code.indexed(0x13, pool.integer(i32::try_from(group)?)?, 0, 1)?;
            code.indexed(
                0xb6,
                pool.member(10, MATCHER, "group", "(I)Ljava/lang/String;")?,
                2,
                1,
            )?;
        }
    }
    Ok(())
}

fn argument(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    next: &mut u16,
    body: Option<u16>,
    binding: &Binding,
    converter: Option<u16>,
    converters: &mut validation::InjectionConverters<'_>,
) -> Result<parameter::Argument> {
    if let Some(kind) = binding.collection {
        return collection::bind(kind, pool, code, locals, next, binding, converter);
    }
    let input = &binding.input;
    match input {
        Input::Bean(bean) => {
            construct(pool, code, locals, next, bean, converters)?;
            let slot = *next;
            *next += 1;
            code.local(0x3a, slot, 1, 0)?;
            locals.push(VerificationType::Object(pool.class(&bean.class)?));
            return Ok(parameter::Argument::reference(slot));
        }
        Input::Sse | Input::EventSink => {
            let (name, descriptor, owner, count) = if matches!(input, Input::Sse) {
                ("restSse", "()Ljakarta/ws/rs/sse/Sse;", "jakarta/ws/rs/sse/Sse", 0)
            } else {
                code.op(&[0x2c], 0, 1)?;
                ("restEventSink", "(Ljakarta/servlet/http/HttpServletResponse;)Ljakarta/ws/rs/sse/SseEventSink;", "jakarta/ws/rs/sse/SseEventSink", 1)
            };
            code.indexed(0xb8, pool.member(10, "unjw/internal/ArchiveServletResponse", name, descriptor)?, count, 1)?;
            let slot = *next;
            *next += 1;
            code.local(0x3a, slot, 1, 0)?;
            locals.push(VerificationType::Object(pool.class(owner)?));
            return Ok(parameter::Argument::reference(slot));
        }
        Input::Part(name, class) => {
            code.local(0x19, body.expect("multipart parsed before binding"), 0, 1)?;
            literal(pool, code, name)?;
            let kind = match *class {
                "java/lang/String" => 0,
                "java/io/InputStream" => 1,
                _ => 2,
            };
            code.op(&[0x03 + kind], 0, 1)?;
            code.indexed(
                0xb8,
                pool.member(
                    10,
                    entity::PARTS,
                    "namedPart",
                    "(Ljava/util/List;Ljava/lang/String;I)Ljava/lang/Object;",
                )?,
                3,
                1,
            )?;
            code.indexed(0xc0, pool.class(class)?, 1, 1)?;
        }
        Input::Body(_) => {
            code.local(0x19, body.expect("entity read before binding"), 0, 1)?;
        }
        Input::Path(capture, encoded) => path_value(pool, code, *capture, *encoded)?,
        Input::Query(key) => request_value(pool, code, "restQuery", Some(key))?,
        Input::EncodedQuery(key) => request_value(pool, code, "restEncodedQuery", Some(key))?,
        Input::Matrix(key) => request_value(pool, code, "restMatrix", Some(key))?,
        Input::EncodedMatrix(key) => request_value(pool, code, "restEncodedMatrix", Some(key))?,
        Input::Cookie(key) => request_value(pool, code, "restCookie", Some(key))?,
        Input::EncodedForm(key) => request_value(pool, code, "restEncodedForm", Some(key))?,
        Input::Form(key) => request_value(pool, code, "restForm", Some(key))?,
        Input::Header(key) => {
            let getter = "getHeader";
            code.op(&[0x2b], 0, 1)?;
            literal(pool, code, key)?;
            interface(
                code,
                pool.member(11, REQ, getter, "(Ljava/lang/String;)Ljava/lang/String;")?,
                2,
                1,
            )?;
        }
    }
    let slot = *next;
    *next += 1;
    code.local(0x3a, slot, 1, 0)?;
    locals.push(match input {
        Input::Part(_, class) => VerificationType::Object(pool.class(class)?),
        Input::Body(kind) => VerificationType::Object(pool.class(kind.class())?),
        _ => VerificationType::Object(pool.class(STRING)?),
    });
    parameter::bind_plan(pool, code, locals, next, slot, binding, converter)
}

fn invoke(
    pool: &mut Pool,
    code: &mut Code,
    shared: &[VerificationType],
    accept: u16,
    endpoint: &Endpoint,
    servlet: &str,
    checks: &mut validation::Checks,
) -> Result<u16> {
    let mut locals = shared.to_vec();
    let string = VerificationType::Object(pool.class(STRING)?);
    code.local(0x19, accept, 0, 1)?;
    literal(pool, code, &endpoint.media)?;
    code.indexed(
        0xb8,
        pool.member(
            10,
            "unjw/internal/ArchiveServletRequest",
            "selectResponseMedia",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        )?,
        2,
        1,
    )?;
    let selected = locals.len() as u16;
    code.local(0x3a, selected, 1, 0)?;
    locals.push(string);
    code.local(0x19, selected, 0, 1)?;
    emit_if(code, &locals, 0xc6, 1, |c| status(pool, c, 406))?;
    if endpoint.resource.uses_form() || endpoint.inputs.iter().any(Binding::uses_form) {
        request_value(pool, code, "restForm", None)?;
        emit_if(code, &locals, 0xc6, 1, |c| status(pool, c, 400))?;
    }
    let method = checks.resource_method(servlet, pool, endpoint)?;
    let body = if endpoint.readers {
        entity::read_provider(pool, code, &mut locals, endpoint, method.unwrap())?
    } else {
        entity::read(pool, code, &mut locals, &endpoint.inputs)?
    };
    let mut next = locals.len() as u16;
    let mut arguments = Vec::with_capacity(endpoint.inputs.len());
    let mut event_sink = None;
    let mut converters = validation::InjectionConverters { servlet, checks, enabled: endpoint.parameter_providers };
    for (index, binding) in endpoint.inputs.iter().enumerate() {
        if matches!(binding.input, Input::EventSink) {
            if let Some(slot) = event_sink {
                arguments.push(parameter::Argument::reference(slot));
                continue;
            }
            event_sink = Some(next);
        }
        let converter = if endpoint.parameter_providers
            && matches!(binding.input, Input::Path(..) | Input::Query(_) | Input::EncodedQuery(_)
                | Input::Header(_) | Input::Cookie(_) | Input::Form(_) | Input::EncodedForm(_) | Input::Matrix(_) | Input::EncodedMatrix(_))
        {
            Some(converters.checks.converter(servlet, pool, method.unwrap(), index, binding)?)
        } else {
            None
        };
        arguments.push(argument(pool, code, &mut locals, &mut next, body, binding, converter, &mut converters)?);
    }
    let class = &endpoint.resource.class;
    if endpoint.lifetime == Lifetime::Request {
        construct(pool, code, &mut locals, &mut next, &endpoint.resource, &mut converters)?;
    } else {
        registration::receiver(pool, code, &mut locals, &mut next, endpoint)?;
    }
    let validation = checks.bind(servlet, method, pool, code, &mut locals, &mut next, endpoint)?;
    let validation_start = code.position();
    if let Some(checks) = &validation {
        checks.before(pool, code, &locals, &endpoint.validation, &arguments)?;
    }
    let start;
    let response = if endpoint.validation.invalid_override {
        // Raise the declaration error inside the validation mapper range,
        // before the resource method can perform any side effects.
        start = code.position();
        code.op(&[0x57], 1, 0)?;
        code.indexed(0xbb, pool.class(VALIDATION_ERROR)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        literal(pool, code, &format!("Invalid @ValidateOnExecution on {class}.{}", endpoint.name))?;
        code.indexed(
            0xb7,
            pool.member(10, VALIDATION_ERROR, "<init>", "(Ljava/lang/String;)V")?,
            2,
            0,
        )?;
        code.op(&[0xbf], 1, 0)?;
        None
    } else {
        let mut argument_slots = 0;
        for argument in arguments {
            argument_slots += argument.load(code)?;
        }
        start = code.position();
        code.indexed(
            0xb6,
            pool.member(10, class, &endpoint.name, &endpoint.descriptor)?,
            1 + argument_slots,
            endpoint.output.is_some() as u16,
        )?;
        endpoint.output
    };
    let end = code.position();
    let mut validation_end = end;
    let handler_locals = locals.clone();
    let response_slot = next;
    if let Some(output) = response {
        let slot = next;
        next += 1;
        code.local(0x3a, slot, 1, 0)?;
        locals.push(VerificationType::Object(pool.class(output.class())?));
        if endpoint.validation.result
            && let Some(checks) = &validation
        {
            checks.after(pool, code, &locals, slot)?;
            validation_end = code.position();
        }
        code.local(0x19, slot, 0, 1)?;
        emit_if(code, &locals, 0xc6, 1, |c| status(pool, c, 204))?;
        if endpoint.writers || matches!(output, Entity::Response | Entity::Parts) {
            code.local(0x19, slot, 0, 1)?;
            if output != Entity::Response {
                code.local(0x19, selected, 0, 1)?;
                code.indexed(0xb8,pool.member(10,"jakarta/ws/rs/core/Response","ok","(Ljava/lang/Object;Ljava/lang/String;)Ljakarta/ws/rs/core/Response$ResponseBuilder;")?,2,1)?;
                code.indexed(
                    0xb6,
                    pool.member(
                        10,
                        "jakarta/ws/rs/core/Response$ResponseBuilder",
                        "build",
                        "()Ljakarta/ws/rs/core/Response;",
                    )?,
                    1,
                    1,
                )?;
            }
            write_response(pool, code, Some(selected), method, output != Entity::Response)?;
        } else {
            code.op(&[0x2c], 0, 1)?;
            code.local(0x19, selected, 0, 1)?;
            interface(
                code,
                pool.member(11, RES, "setContentType", "(Ljava/lang/String;)V")?,
                2,
                0,
            )?;
            entity::write(pool, code, slot, output)?;
        }
        code.op(&[0xb1], 0, 0)?;
    } else if !endpoint.validation.invalid_override {
        if let Some(slot) = event_sink {
            code.local(0x19, slot, 0, 1)?;
            code.indexed(0xb8, pool.member(10, "unjw/internal/ArchiveServletResponse", "restEventFinish", "(Ljakarta/ws/rs/sse/SseEventSink;)V")?, 1, 0)?;
            code.op(&[0xb1], 0, 0)?;
        } else {
            status(pool, code, 204)?;
        }
    }
    // A validation provider also covers the checks bracketing the call.
    // Never catch exceptions from writing an already committed response.
    let mut mapper_calls = Vec::new();
    for mapper in endpoint.mappers.iter() {
        let target = code.position();
        let class = pool.class(&mapper.error)?;
        // A violation thrown by return-value validation belongs to the
        // default 500 handler unless an application mapper handles it.
        let default_violation = mapper.holder.is_none() && mapper.error == VIOLATION;
        let (start, end) = if default_violation {
            (validation_start, end)
        } else if mapper.validation_error {
            (validation_start, validation_end)
        } else {
            (start, end)
        };
        code.add_handlers(vec![ExceptionHandler {
            start,
            end,
            target,
            class,
            annotations: Default::default(),
        }]);
        code.add_frames(vec![StackMap {
            offset: target,
            locals: handler_locals.clone(),
            stack: vec![VerificationType::Object(class)],
        }]);
        code.enter_block(1);
        if mapper.validation_error && mapper.holder.is_none() {
            code.op(&[0x57], 1, 0)?;
            status(pool, code, if default_violation { 400 } else { 500 })?;
            continue;
        }
        if let Some(holder) = &mapper.holder {
            code.indexed(0xb2, pool.member(9, holder, "INSTANCE", MAPPER_DESC)?, 0, 1)?;
            code.op(&[0x5f], 2, 2)?;
            let map = pool.member(
                11,
                "jakarta/ws/rs/ext/ExceptionMapper",
                "toResponse",
                "(Ljava/lang/Throwable;)Ljakarta/ws/rs/core/Response;",
            )?;
            let call_start = code.position();
            interface(code, map, 2, 1)?;
            mapper_calls.push((call_start, code.position()));
            let slot = response_slot;
            next = next.max(slot + 1);
            code.local(0x3a, slot, 1, 0)?;
            let mut mapped = handler_locals.clone();
            mapped.push(VerificationType::Object(
                pool.class("jakarta/ws/rs/core/Response")?,
            ));
            code.local(0x19, slot, 0, 1)?;
            emit_if(code, &mapped, 0xc6, 1, |c| status(pool, c, 204))?;
            code.local(0x19, slot, 0, 1)?;
        } else {
            code.indexed(
                0xb6,
                pool.member(
                    10,
                    &mapper.error,
                    "getResponse",
                    "()Ljakarta/ws/rs/core/Response;",
                )?,
                1,
                1,
            )?;
        }
        write_response(pool, code, Some(selected), None, false)?;
        code.op(&[0xb1], 0, 0)?;
    }
    // A mapper's own exception is a server error. Never feed it back
    // through the provider chain, even if another mapper could catch it.
    if !mapper_calls.is_empty() {
        let target = code.position();
        let class = pool.class("java/lang/RuntimeException")?;
        code.add_handlers(
            mapper_calls
                .into_iter()
                .map(|(start, end)| ExceptionHandler {
                    start,
                    end,
                    target,
                    class,
                    annotations: Default::default(),
                })
                .collect(),
        );
        code.add_frames(vec![StackMap {
            offset: target,
            locals: handler_locals,
            stack: vec![VerificationType::Object(class)],
        }]);
        code.enter_block(1);
        code.op(&[0x57], 1, 0)?;
        status(pool, code, 500)?;
    }
    Ok(next)
}

fn write_response(
    pool: &mut Pool,
    code: &mut Code,
    selected: Option<u16>,
    method: Option<u16>,
    direct: bool,
) -> Result<()> {
    code.op(&[0x2c], 0, 1)?;
    if let Some(selected) = selected {
        code.local(0x19, selected, 0, 1)?;
    } else {
        code.op(&[0x01], 0, 1)?;
    }
    if let Some(field) = method {
        code.indexed(0xb2, field, 0, 1)?;
    } else {
        code.op(&[0x01], 0, 1)?;
    }
    code.op(&[if direct { 0x04 } else { 0x03 }], 0, 1)?;
    let writer = pool.member(
        10,
        "unjw/internal/ArchiveServletResponse",
        "writeRestResponse",
        "(Ljakarta/ws/rs/core/Response;Ljakarta/servlet/http/HttpServletResponse;Ljava/lang/String;Ljava/lang/reflect/Method;Z)V",
    )?;
    code.indexed(0xb8, writer, 5, 0)
}
