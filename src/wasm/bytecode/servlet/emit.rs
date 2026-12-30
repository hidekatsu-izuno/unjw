use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::archive_runtime::{self as abi, Import},
};

use super::{Class, GET_STRING, HTTP_SERVICE, Method, Op, conditional};
use crate::wasm::bytecode::{
    Body, Signature,
    arrays::ARRAY_HEAP,
    collections,
    concat::word,
    documents::virtual_call,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
    standard, writers,
};

// Servlet text imports return a nullable char array. Only allocate the
// Java String for a present value (including an empty one).
fn nullable_text(code: &mut Vec<W<'static>>, string: u32, local: u32) {
    code.extend([
        W::LocalTee(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(local),
        W::StructNew(string),
        W::End,
    ]);
}

impl Method {
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        declaration: &MethodRef,
        signature: &Signature,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        // Zero is reserved for permanent unavailability.
        const SECONDS: u32 = exceptions::THROWABLE_FIELDS.len() as u32;
        let mut locals = Vec::new();
        match self.operation {
            Op::Abstract => code.push(W::Unreachable),
            Op::UnavailableInit {
                message,
                seconds,
                servlet,
            } => {
                let parent = linker
                    .classes
                    .load_builtin(Builtin::Servlet(Class::Exception));
                let constructor = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: Class::Exception.name().into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/lang/String;)V".into(),
                        },
                        parent,
                        class,
                    )?
                    .expect("ServletException constructor");
                code.extend([W::LocalGet(0), W::LocalGet(message), W::Call(constructor)]);
                if let Some(seconds) = seconds {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(seconds),
                        W::I32Const(-1),
                        W::LocalGet(seconds),
                        W::I32Const(0),
                        W::I32GtS,
                        W::Select,
                        set(class, SECONDS),
                    ]);
                }
                if let Some(servlet) = servlet {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(servlet),
                        set(class, SECONDS + 1),
                    ]);
                }
            }
            Op::UnavailableServlet => code.extend(get(class, SECONDS + 1, 0)),
            Op::Permanent => {
                code.extend(get(class, SECONDS, 0));
                code.push(W::I32Eqz);
            }
            Op::UnavailableSeconds => {
                code.push(W::I32Const(-1));
                code.extend(get(class, SECONDS, 0));
                code.extend(get(class, SECONDS, 0));
                code.extend([W::I32Eqz, W::Select]);
            }
            Op::Noop => {}
            Op::Null => code.push(W::RefNull(NULL_REF)),
            Op::EmptyEnumeration => {
                let array = linker.classes.load("[Ljava/lang/Object;")?;
                code.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
                collections::enumerate(1, linker, &mut code);
            }
            Op::LegacySessionContext => {
                let empty =
                    linker.builtin_instance(Builtin::Servlet(Class::LegacySessionContextImpl));
                let global = linker.global(crate::wasm::bytecode::Value::Ref(empty));
                code.extend([
                    W::GlobalGet(global),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(empty),
                    W::GlobalSet(global),
                    W::End,
                    W::GlobalGet(global),
                ]);
            }
            Op::LegacyLog => {
                let log =
                    virtual_method(class, Class::Context, "log", super::LOG_THROWABLE, linker)?;
                code.extend([W::LocalGet(0), W::LocalGet(2), W::LocalGet(1), W::Call(log)]);
            }
            Op::Super(owner) => {
                let target = MethodRef {
                    class: owner.parent().name().into(),
                    name: declaration.name.clone(),
                    descriptor: declaration.descriptor.clone(),
                };
                code.extend((0..signature.params.len() as u32).map(W::LocalGet));
                code.push(W::Call(linker.special_call(class, &target, false)?.0));
            }
            Op::DescriptorList(slot) => {
                // Each getter returns a fresh mutable copy, preserving item identity.
                let objects = linker.classes.load("[Ljava/lang/Object;")?;
                let list =
                    linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList));
                let array = ValType::Ref(RefType {
                    nullable: true,
                    heap_type: HeapType::Concrete(objects),
                });
                locals.extend([array, ValType::I32, array]);
                code.extend(get(class, slot, 0));
                code.extend([
                    cast(objects),
                    W::LocalTee(1),
                    W::ArrayLen,
                    W::LocalTee(2),
                    W::ArrayNewDefault(objects),
                    W::LocalTee(3),
                    W::I32Const(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::LocalGet(2),
                    W::ArrayCopy {
                        array_type_index_dst: objects,
                        array_type_index_src: objects,
                    },
                    W::I32Const(0),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::StructNew(list),
                ]);
            }
            Op::LookupContext => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::I64Const(0),
                    W::I32Const(abi::SERVLET_CONTEXT),
                ]);
                code.extend(standard::text(1, string, chars));
                code.extend([
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletText)),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(0),
                    W::End,
                ]);
            }
            Op::VirtualServerName => code.push(W::Call(word("unjw/localhost", linker))),
            Op::SensitiveHeader => sensitive_header(linker, &mut code)?,
            Op::EmptyString => code.push(W::Call(linker.string_literal(&[]).1)),
            Op::Init(owner) => {
                code.extend([W::LocalGet(0), cast(class), W::LocalGet(1), set(class, 0)]);
                invoke(class, owner, "init", "()V", 1, linker, &mut code)?;
            }
            Op::GetConfig | Op::ConfigName => code.extend(get(class, 0, 0)),
            Op::PageInclude => super::page_writer::include(class, &declaration.name, linker, &mut code)?,
            Op::ClassicTag => locals.extend(super::jsp_tags::classic(class, &declaration.name, linker, &mut code)?),
            Op::AdaptTag => locals.extend(super::jsp_tags::adapter(class, &declaration.name, linker, &mut code)?),
            Op::RenderFragment => locals.extend(super::tag_context::fragment(class, linker, &mut code)?),
            Op::RenderTextFragment => {
                code.extend([W::LocalGet(1),W::RefIsNull,W::If(BlockType::Result(PAYLOAD))]);
                code.extend(get(class,0,0));
                code.extend([
                    W::Call(virtual_method(class, Class::JspContext, "getOut", "()Ljakarta/servlet/jsp/JspWriter;", linker)?),
                    W::Else, W::LocalGet(1), W::End,
                ]);
                code.extend(get(class,1,0));
                code.push(W::Call(virtual_call(Builtin::Writer(writers::Class::Writer), "write", "(Ljava/lang/String;)V", linker)?));
            }
            Op::PageElCall => locals.extend(super::tag_context::page_el::emit(class, declaration, linker, &mut code)?),
            Op::PageFactoryCall => locals.extend(super::jsp_factory::emit(class, &declaration.name, linker, &mut code)?),
            Op::TagInfoCall => locals.extend(super::tag_info::emit(class, declaration, linker, &mut code)?),
            Op::TagAttributeCall => locals.extend(super::tag_attribute::emit(class, declaration, linker, &mut code)?),
            Op::TagLibraryCall => locals.extend(super::tag_library::emit(class, declaration, linker, &mut code)?),
            Op::JstlConfig => locals.extend(super::jstl_config::emit(class, declaration, linker, &mut code)?),
            Op::JstlConditional => locals.extend(super::jstl_conditional::emit(class, declaration, linker, &mut code)?),
            Op::JstlLocale => locals.extend(super::jstl_locale::emit(class, declaration, linker, &mut code)?),
            Op::JstlExpression => locals.extend(super::jstl_expression::emit(class, declaration, linker, &mut code)?),
            Op::JstlPermitted => locals.extend(super::jstl_permitted::emit(class, declaration, linker, &mut code)?),
            Op::JstlScriptFree => locals.extend(super::jstl_script_free::emit(class, declaration, linker, &mut code)?),
            Op::JstlLoop => locals.extend(super::jstl_loop::emit(class, declaration, linker, &mut code)?),
            Op::TagDataCall => locals.extend(super::tag_data::emit(class, declaration, linker, &mut code)?),
            Op::TagContextCall => locals.extend(super::tag_context::emit(class, declaration, linker, &mut code)?),
            Op::TagAncestor => super::jsp_tags::ancestor(class, linker, &mut code)?,
            Op::BodyOutput => locals.extend(super::page_writer::body(class, &declaration.name, linker, &mut code)?),
            Op::PageOutput => locals.extend(super::page_writer::emit(class, declaration, linker, &mut code)?),
            Op::FormatMessage => super::format_locale::format_message(class, linker, &mut code)?,
            Op::JstlFunction(join) => locals.extend(super::jstl_functions::emit(class, join, linker, &mut code)?),
            Op::EscapeXml => locals.extend(super::escape_xml::emit(linker, &mut code)?),
            Op::WriteOut => locals.extend(super::escape_xml::write_out(class, linker, &mut code)?),
            Op::FormatLocale(numeric) => locals.extend(super::format_locale::emit(class,numeric,linker,&mut code)?),
            Op::SqlControl(method) => locals.extend(method.emit(linker,&mut code)?),
            Op::DataSource(method) => locals.extend(method.emit(class,linker,&mut code)?),
            Op::ReadRows => locals.extend(super::sql_result::read(class,linker,&mut code)?),
            Op::ResultSupport(limit) => locals.extend(super::sql_result::support(class,limit,linker,&mut code)?),
            Op::ElResolverMethod(resolver) => locals.extend(resolver.emit(class, declaration, linker, &mut code)?),
            Op::ElStandard(ty) => locals.extend(super::el::standard::emit(ty, class, declaration, linker, &mut code)?),
            Op::El(op) => locals.extend(op.emit(class, linker, &mut code)?),
            Op::ElMetadata { reference, hash } => super::el::metadata(class, reference, hash, linker, &mut code)?,
            Op::StoreFields { start, count } => {
                for i in 0..count {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(i + 1),
                        set(class, start + i),
                    ]);
                }
            }
            Op::LocalizationInit { explicit_locale } => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, 0),
                    W::LocalGet(0),
                    cast(class),
                ]);
                if explicit_locale {
                    code.push(W::LocalGet(2));
                } else {
                    code.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(
                            Builtin::Collections(collections::Class::ResourceBundle),
                            "getLocale",
                            "()Ljava/util/Locale;",
                            linker,
                        )?),
                    ]);
                }
                code.push(set(class, 1));
            }
            Op::Field(index) => code.extend(get(class, index, 0)),
            Op::Number(value) => code.push(W::I32Const(value)),
            Op::ContextLoader => code.push(W::Call(linker.loader(linker.application_loader()))),
            Op::ContextResource(operation) => {
                locals.extend(operation.emit(linker, &mut code)?);
            }
            Op::PathTranslated => {
                locals.extend(super::path_translation::emit(class, linker, &mut code)?);
            }
            Op::ContextSettings(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::ContextLog(with_throwable) => {
                locals.extend(super::context_log::emit(with_throwable, linker, &mut code)?);
            }
            Op::ServletLog(with_throwable) => {
                super::context_log::servlet(class, with_throwable, linker, &mut code)?;
            }
            Op::SessionCookie(method) => return method.emit(class, linker, code),
            Op::SessionTracking(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::AddListener(source) => locals = source.emit(linker, &mut code)?,
            Op::CreateComponent(component) => {
                super::asynchronous::create_component(component, true, linker, &mut code)?;
                if component == Class::EventListener {
                    super::listeners::check_created_listener(linker, &mut code)?;
                }
                locals.extend([PAYLOAD, PAYLOAD]);
            }
            Op::Registration(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::EventConstructor => {
                let parent = linker.classes.load_builtin(super::EVENT_OBJECT);
                let constructor = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: super::EVENT_OBJECT.name().into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/lang/Object;)V".into(),
                        },
                        parent,
                        class,
                    )?
                    .expect("EventObject constructor");
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(constructor)]);
                for argument in 2..signature.params.len() as u32 {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(argument),
                        set(class, argument - 1),
                    ]);
                }
            }
            Op::ConfigDelegate(owner) => {
                let (api, getter, descriptor) = if owner == Class::GenericFilter {
                    (Class::FilterConfig, "getFilterConfig", super::FILTER_CONFIG)
                } else {
                    (Class::Config, "getServletConfig", super::CONFIG)
                };
                if declaration.name == "getServletName" {
                    code.extend(get(class, 0, 0));
                } else {
                    invoke(class, owner, getter, descriptor, 1, linker, &mut code)?;
                }
                code.extend((1..signature.params.len() as u32).map(W::LocalGet));
                let method = virtual_method(
                    class,
                    api,
                    &declaration.name,
                    &declaration.descriptor,
                    linker,
                )?;
                code.push(W::Call(method));
            }
            Op::HttpFilterDispatch => {
                for (argument, api, suffix) in [
                    (1, Class::HttpRequest, " not HttpServletRequest"),
                    (2, Class::HttpResponse, " not HttpServletResponse"),
                ] {
                    code.push(W::LocalGet(argument));
                    let expected = linker.classes.load_builtin(Builtin::Servlet(api));
                    linker.type_test(expected, &mut code);
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    crate::wasm::bytecode::concat::object_string(argument, linker, &mut code)?;
                    code.extend([
                        W::Call(word(suffix, linker)),
                        W::Call(linker.concatenate_strings(2)),
                        W::LocalSet(argument),
                    ]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::Servlet(Class::Exception)),
                        W::LocalGet(argument),
                        &mut code,
                    );
                    code.push(W::End);
                }
                invoke(
                    class,
                    Class::HttpFilter,
                    "doFilter",
                    super::HTTP_FILTER,
                    4,
                    linker,
                    &mut code,
                )?;
            }
            Op::PassFilter => {
                code.extend([
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_method(
                        class,
                        Class::FilterChain,
                        "doFilter",
                        super::SERVICE,
                        linker,
                    )?),
                ]);
            }
            Op::ConfigParameterNames => {
                code.extend(get(class, 1, 0));
                collections::enumerate(2, linker, &mut code);
            }
            Op::Attribute(operation) => {
                return operation.emit(class, linker, code);
            }
            Op::Session(operation) => return operation.emit(class, signature, linker, code),
            Op::Dispatch(operation) => return operation.emit(class, linker, code),
            Op::Async(operation) => return operation.emit(class, linker, code),
            Op::Upgrade(operation) => return operation.emit(class, linker, code),
            Op::Constraint(operation) => {
                locals = operation.emit(class, signature.params.len() as u32, linker, &mut code)?
            }
            Op::Multipart(operation) => return operation.emit(class, signature, linker, code),
            Op::ContinueFilter => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.continue_filters()?),
                ]);
            }
            Op::SetWrapped => {
                code.push(W::LocalGet(1));
                exceptions::check_nonnull(
                    &mut code,
                    1,
                    linker.exception(Builtin::IllegalArgumentException),
                );
                code.extend([
                    W::Drop,
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, 0),
                ]);
            }
            Op::GetWrapped => code.extend(get(class, 0, 0)),
            Op::IsWrapperFor(by_type) => {
                locals = super::wrappers::is_wrapper_for(class, by_type, linker, &mut code)?;
            }
            Op::RestrictedContext => restricted_context(&mut code, linker),
            Op::Delegate(api) => {
                code.extend(get(class, 0, 0));
                let target = linker.classes.load_builtin(Builtin::Servlet(api));
                let scratch = signature.params.len() as u32;
                linker.checked_cast(target, scratch, &mut code);
                locals.push(PAYLOAD);
                code.extend((1..scratch).map(W::LocalGet));
                let call = virtual_method(
                    class,
                    api,
                    &declaration.name,
                    &declaration.descriptor,
                    linker,
                )?;
                code.push(W::Call(call));
            }
            Op::Service => {
                for (argument, interface) in [(1, Class::HttpRequest), (2, Class::HttpResponse)] {
                    // HttpServlet wraps a failed cast in ServletException. A null
                    // reference passes the cast and reaches the HTTP overload.
                    let reference = linker.classes.load_builtin(Builtin::Servlet(interface));
                    code.extend([W::LocalGet(argument), W::RefIsNull, W::LocalGet(argument)]);
                    linker.type_test(reference, &mut code);
                    code.extend([W::I32Or, W::I32Eqz, W::If(BlockType::Empty)]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::Servlet(Class::Exception)),
                        W::Call(word("Non HTTP request or response", linker)),
                        &mut code,
                    );
                    code.push(W::End);
                }
                invoke(
                    class,
                    Class::Http,
                    "service",
                    HTTP_SERVICE,
                    3,
                    linker,
                    &mut code,
                )?;
            }
            Op::StaticService => {
                return super::static_output::service(class, linker, code);
            }
            Op::HttpService => {
                // Only the container request has a host token. Wrappers may
                // override getMethod(), and unknown verbs need their original text.
                let tag = 4 + conditional::LOCALS.len() as u32;
                // A command JAR can contain HttpServlet subclasses without a
                // deployment. In that case only the virtual getMethod path exists.
                if linker.servlet_deployment().is_some() {
                    let native = linker.builtin_instance(Builtin::Servlet(Class::RequestImpl));
                    code.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(HeapType::Concrete(native)),
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(get(native, 8, 1));
                    code.extend([W::LocalTee(tag), W::I32Eqz, W::If(BlockType::Empty)]);
                    code.extend(get(native, 0, 1));
                    code.extend([
                        W::Call(linker.import(Import::ServletDispatchMethod)),
                        W::LocalSet(tag),
                        W::End,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(tag),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_method(
                        class,
                        Class::HttpRequest,
                        "getMethod",
                        GET_STRING,
                        linker,
                    )?),
                    W::LocalSet(3),
                    W::End,
                ]);
                let equals = linker.string_equals();
                for (index, verb) in abi::SERVLET_VERBS.into_iter().enumerate() {
                    code.extend([
                        W::LocalGet(tag),
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(tag),
                        W::I32Const(index as i32 + 1),
                        W::I32Eq,
                        W::Else,
                        W::Call(word(verb, linker)),
                        W::LocalGet(3),
                        W::Call(equals),
                        W::End,
                        W::If(BlockType::Empty),
                    ]);
                    let method = match verb {
                        "GET" => "doGet",
                        "HEAD" => "doHead",
                        "PATCH" => "doPatch",
                        "POST" => "doPost",
                        "PUT" => "doPut",
                        "DELETE" => "doDelete",
                        "OPTIONS" => "doOptions",
                        "TRACE" => {
                            reject_trace(class, linker, &mut code)?;
                            code.extend([W::Return, W::End]);
                            continue;
                        }
                        _ => unreachable!(),
                    };
                    if matches!(verb, "GET" | "HEAD") {
                        conditional::emit(class, verb == "HEAD", linker, &mut code)?;
                    }
                    invoke(
                        class,
                        Class::Http,
                        method,
                        HTTP_SERVICE,
                        3,
                        linker,
                        &mut code,
                    )?;
                    code.extend([W::Return, W::End]);
                }
                super::methods::unknown(class, linker, &mut code)?;
                locals.push(PAYLOAD);
                locals.extend(conditional::LOCALS);
                locals.push(ValType::I32);
            }
            Op::LastModified => code.push(W::I64Const(-1)),
            // GenericServlet.init(config) stores the config before calling init().
            // Keep both hooks virtual so a page can supply its own lifecycle.
            Op::PageHook(name) => invoke(class, Class::JspBase, name, "()V", 1, linker, &mut code)?,
            Op::PageError(action) => locals.extend(action.emit(class, linker, &mut code)?),
            Op::ShortErrorData => {
                for (field, arg) in [(0, 1), (1, 2), (3, 3), (4, 4)] {
                    code.extend([W::LocalGet(0), cast(class), W::LocalGet(arg), set(class, field)]);
                }
            }
            Op::PageService => invoke(
                class,
                Class::JspBase,
                "_jspService",
                HTTP_SERVICE,
                3,
                linker,
                &mut code,
            )?,
            Op::Head => invoke(
                class,
                Class::Http,
                "doGet",
                HTTP_SERVICE,
                3,
                linker,
                &mut code,
            )?,
            Op::MethodNotAllowed => {
                locals = super::methods::not_allowed(class, &declaration.name, linker, &mut code)?;
            }
            Op::Options => super::methods::options(class, linker, &mut code)?,
            Op::TraceDisabled => reject_trace(class, linker, &mut code)?,
            Op::RestResourceIndex => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                for index in 0..3 {
                    code.extend(standard::text(index, string, chars));
                }
                code.push(W::Call(linker.import(Import::RestResourceIndex)));
            }
            Op::RestEvents => {
                crate::wasm::bytecode::rest::servlet_context(&declaration.name, linker, &mut code);
            }
            Op::RestConverter => {
                locals = crate::wasm::bytecode::rest::servlet_converter(&declaration.name, class, linker, &mut code)?;
            }
            Op::RestReadEntity => {
                locals = crate::wasm::bytecode::rest::servlet_reader(class, linker, &mut code)?;
            }
            Op::RestWriteResponse => {
                locals = crate::wasm::bytecode::rest::outbound::emit(class,linker, &mut code)?;
            }
            Op::RestResponseMedia => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                code.extend(standard::text(0, string, chars));
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::Call(linker.import(Import::RestResponseMedia)),
                ]);
                nullable_text(&mut code, string, 2);
                locals.push(PAYLOAD);
            }
            Op::RestEncodedPath => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                let local = signature.params.len() as u32;
                code.extend(get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::RestEncodedPath)),
                ]);
                nullable_text(&mut code, string, local);
                locals.push(PAYLOAD);
            }
            Op::Text(kind, name) => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                if matches!(
                    kind,
                    abi::SERVLET_CONTEXT
                        | abi::SERVLET_CONTEXT_REQUEST_ENCODING
                        | abi::SERVLET_CONTEXT_RESPONSE_ENCODING
                        | abi::SERVLET_CONTEXT_SERVER_INFO
                ) {
                    code.push(W::I64Const(0));
                } else {
                    code.extend(get(class, 0, 0));
                }
                code.push(W::I32Const(kind));
                if name {
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::If(BlockType::Result(array_ref())),
                        W::RefNull(ARRAY_HEAP),
                        W::Else,
                    ]);
                    code.extend(standard::text(1, string, chars));
                    code.push(W::End);
                } else {
                    code.push(W::RefNull(ARRAY_HEAP));
                }
                let local = signature.params.len() as u32;
                code.extend([
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletText)),
                ]);
                nullable_text(&mut code, string, local);
                locals.push(PAYLOAD);
            }
            Op::Parameters(method) => return method.emit(class, linker, code),
            Op::RequestHeader(method) => return method.emit(class, linker, code),
            Op::ContentLength(wide) => {
                code.extend(get(class, 0, 0));
                code.push(W::Call(linker.import(Import::ServletContentLength)));
                if !wide {
                    // Tomcat switches to the long getter at Integer.MAX_VALUE.
                    code.extend([
                        W::LocalTee(1),
                        W::I64Const(i64::from(i32::MAX)),
                        W::I64LtS,
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(1),
                        W::I32WrapI64,
                        W::Else,
                        W::I32Const(-1),
                        W::End,
                    ]);
                    locals.push(ValType::I64);
                }
            }
            Op::RequestOrigin(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::RequestIdentity(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Authentication(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::ProgramAuthentication(method) => {
                locals.extend(method.emit(class, linker, &mut code)?)
            }
            Op::Cookies(operation) => return operation.emit(class, linker, code),
            Op::CookieAttributes(operation) => return operation.emit(class, linker, code),
            Op::GetInput(reader) => {
                locals = super::request_reader::emit(class, reader, linker, &mut code)?;
            }
            Op::GetWriter | Op::GetOutputStream => {
                let writer = matches!(self.operation, Op::GetWriter);
                code.extend(get(class, 0, 0));
                // Selecting a writer cannot suspend on body backpressure.
                // Use the synchronous output control import for both modes.
                let action = if writer {
                    abi::SERVLET_OUTPUT_WRITER
                } else {
                    abi::SERVLET_OUTPUT_STREAM
                };
                code.extend([
                    W::I32Const(action),
                    W::I64Const(0),
                    W::Call(linker.import(Import::ServletResponseOutput)),
                ]);
                if writer {
                    code.extend([
                        W::LocalTee(1),
                        W::I32Const(abi::SERVLET_WRITER_UNSUPPORTED_ENCODING),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(virtual_method(
                            class,
                            Class::Response,
                            "getCharacterEncoding",
                            "()Ljava/lang/String;",
                            linker,
                        )?),
                        W::LocalSet(2),
                    ]);
                    exceptions::throw_new_with_message(
                        linker.exception(super::parameters::ENCODING_ERROR),
                        W::LocalGet(2),
                        &mut code,
                    );
                    code.extend([W::End, W::LocalGet(1)]);
                    locals.extend([ValType::I32, PAYLOAD]);
                }
                success(linker, &mut code);
                code.extend(get(class, 1, 0));
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                code.extend([W::LocalGet(0), cast(class)]);
                if writer {
                    // Writer.lock is the response, writeBuffer is lazy.
                    code.extend([W::LocalGet(0), W::RefNull(NULL_REF)]);
                }
                code.extend(get(class, 0, 0));
                if writer {
                    writers::response(2, linker, &mut code);
                } else {
                    code.push(W::StructNew(
                        linker.builtin_instance(Builtin::Servlet(Class::OutputImpl)),
                    ));
                }
                code.extend([set(class, 1), W::End]);
                code.extend(get(class, 1, 0));
            }
            Op::ResponseOutput(action) => {
                code.extend(get(class, 0, 0));
                code.push(W::I32Const(action));
                match signature.params.get(1) {
                    None => code.push(W::I64Const(0)),
                    Some(super::super::Value::Long) => code.push(W::LocalGet(1)),
                    _ => code.extend([W::LocalGet(1), W::I64ExtendI32S]),
                }
                code.push(W::Call(linker.import(Import::ServletResponseOutput)));
                if action == abi::SERVLET_OUTPUT_RESET {
                    code.extend([
                        W::LocalTee(1),
                        W::I32Const(1),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::RefNull(NULL_REF),
                        set(class, 1),
                        W::End,
                        W::LocalGet(1),
                    ]);
                    locals.push(ValType::I32);
                }
                if action != abi::SERVLET_OUTPUT_GET_BUFFER_SIZE {
                    success(linker, &mut code);
                }
            }
            Op::OutputStream(operation) => return operation.emit(class, linker, code),
            Op::ReadByteBuffer => {
                locals = super::input::read_buffer(class, linker, &mut code)?;
            }
            Op::ReadLine => locals = super::input::read_line(class, linker, &mut code)?,
            Op::ReadListener => {
                super::asynchronous::read_listener(class, linker, &mut code);
            }
            Op::RequestTrailers(operation) => {
                locals = operation.emit(class, linker, &mut code)?;
            }
            Op::ResponseTrailers(operation) => operation.emit(class, linker, &mut code),
            Op::ReadBody { array, range, fill } => {
                code.extend(get(class, 0, 0));
                read_arguments(array, range, linker, &mut code)?;
                let local = signature.params.len() as u32;
                code.extend([
                    W::I32Const(i32::from(fill)),
                    W::Call(linker.import(Import::ServletReadBody)),
                    W::LocalTee(local),
                    W::I32Const(abi::SERVLET_BODY_ERROR),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IOException),
                ));
                code.push(W::End);
                super::asynchronous::require_ready(local, linker, &mut code);
                code.push(W::LocalGet(local));
                locals.push(ValType::I32);
            }
            Op::ReadAll(limited) => {
                if limited {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(0),
                        W::I32LtS,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::IllegalArgumentException),
                    ));
                    code.push(W::End);
                }
                let bytes = linker.classes.load("[B")?;
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::SERVLET_BODY_BLOCKING),
                    W::Call(linker.import(Import::ServletBodyState)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalStateException),
                ));
                code.push(W::End);
                code.extend(get(class, 0, 0));
                code.extend([
                    if limited {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(-1)
                    },
                    empty(bytes),
                    W::Call(linker.import(Import::ServletReadAll)),
                ]);
                exceptions::check_nonnull(
                    &mut code,
                    signature.params.len() as u32,
                    linker.exception(Builtin::IOException),
                );
                locals.push(PAYLOAD);
            }
            Op::BodyState(state) => {
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(state),
                    W::Call(linker.import(Import::ServletBodyState)),
                ]);
                if state == abi::SERVLET_BODY_CLOSE {
                    code.push(W::Drop);
                }
            }
            Op::BodyReady => {
                if linker.classes.builtin(class) == Some(Builtin::Servlet(Class::InputImpl)) {
                    code.extend(get(class, 0, 0));
                    code.extend([
                        W::I32Const(abi::SERVLET_BODY_READY),
                        W::Call(linker.import(Import::ServletBodyState)),
                    ]);
                } else {
                    code.push(W::I32Const(1));
                }
            }
            Op::Status(read) => {
                code.extend(get(class, 0, 0));
                code.extend([
                    if read { W::I32Const(0) } else { W::LocalGet(1) },
                    W::Call(linker.import(Import::ServletStatus)),
                ]);
                if !read {
                    success(linker, &mut code);
                }
            }
            Op::SendError(message) => {
                return super::error::send_error(class, message, linker, code);
            }
            Op::IsCommitted => {
                code.extend(get(class, 0, 0));
                code.push(W::Call(linker.import(Import::ServletIsCommitted)));
            }
            Op::Header(mode) => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                code.extend(get(class, 0, 0));
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::Ref(RefType {
                        nullable: false,
                        heap_type: HeapType::Concrete(chars),
                    }))),
                    empty(chars),
                    W::Else,
                ]);
                code.extend(standard::text(2, string, chars));
                code.extend([
                    W::End,
                    W::I32Const(mode | abi::SERVLET_HEADER_NULL_VALUE),
                    W::I32Const(mode),
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::Select,
                    W::Call(linker.import(Import::ServletHeader)),
                ]);
                success(linker, &mut code);
            }
            Op::ResponseHeader(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::ResponseLocale(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Redirect => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                let result = signature.params.len() as u32;
                code.extend(get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(array_ref())),
                    W::RefNull(ARRAY_HEAP),
                    W::Else,
                ]);
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::End,
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::Call(linker.import(Import::ServletRedirect)),
                    W::LocalTee(result),
                    W::I32Const(abi::SERVLET_REDIRECT_BAD_INPUT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalArgumentException),
                ));
                code.extend([W::End, W::LocalGet(result)]);
                success(linker, &mut code);
                locals.push(ValType::I32);
            }
            Op::RedirectDefault { status, clear } => code.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                if status {
                    W::LocalGet(2)
                } else {
                    W::I32Const(302)
                },
                if clear {
                    W::LocalGet(2)
                } else {
                    W::I32Const(1)
                },
                W::Call(virtual_method(
                    class,
                    Class::HttpResponse,
                    "sendRedirect",
                    "(Ljava/lang/String;IZ)V",
                    linker,
                )?),
            ]),
            Op::Flush => {
                code.extend(get(class, 0, 0));
                code.extend([
                    W::RefNull(ARRAY_HEAP),
                    W::I32Const(-1),
                    W::Call(linker.import(Import::ServletWrite)),
                ]);
                super::output::check_host_write(1, linker, &mut code);
                locals.push(ValType::I32);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn parameter<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/String;")?;
    lookup_pairs(class, 1, array, linker, code);
    Ok(())
}

pub(super) fn lookup_pairs<R: Read + Seek>(
    class: u32,
    field: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let equals = linker.string_equals();
    let (params, index) = (2, 3);
    code.extend(get(class, field, 0));
    code.extend([
        W::LocalSet(params),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(params),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(params),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalGet(1),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::LocalGet(params),
        cast(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(array),
        W::Return,
        W::End,
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
}

fn reject_trace<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(2),
        W::I32Const(405),
        W::Call(virtual_method(
            class,
            Class::HttpResponse,
            "setStatus",
            "(I)V",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn read_arguments<R: Read + Seek>(
    array: bool,
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if array {
        let bytes = linker.classes.load("[B")?;
        code.push(W::LocalGet(1));
        exceptions::check_nonnull(code, 1, linker.exception(Builtin::NullPointerException));
        code.push(cast(bytes));
        if range {
            code.extend([
                W::LocalGet(2),
                W::LocalGet(1),
                cast(bytes),
                W::ArrayLen,
                W::I32GtU,
                W::LocalGet(3),
                W::LocalGet(1),
                cast(bytes),
                W::ArrayLen,
                W::LocalGet(2),
                W::I32Sub,
                W::I32GtU,
                W::I32Or,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::IndexOutOfBoundsException),
            ));
            code.extend([W::End, W::LocalGet(2), W::LocalGet(3)]);
        } else {
            code.extend([W::I32Const(0), W::LocalGet(1), cast(bytes), W::ArrayLen]);
        }
    } else {
        code.extend([W::RefNull(ARRAY_HEAP), W::I32Const(0), W::I32Const(1)]);
    }
    Ok(())
}

fn sensitive_header<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let locale = Builtin::Collections(collections::Class::Locale);
    let english = linker.object_constant(locale, "ENGLISH");
    let locale = linker.classes.load_builtin(locale);
    let lower = virtual_call(
        Builtin::String,
        "toLowerCase",
        "(Ljava/util/Locale;)Ljava/lang/String;",
        linker,
    )?;
    let starts = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        W::Call(linker.initialize(locale)),
        W::LocalGet(1),
        W::GlobalGet(english.index),
        W::Call(lower),
        W::LocalSet(1),
    ]);
    for prefix in [
        "authorization",
        "cookie",
        "x-forwarded",
        "forwarded",
        "proxy-authorization",
    ] {
        code.extend([
            W::LocalGet(1),
            W::Call(word(prefix, linker)),
            W::Call(starts),
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::I32Const(0));
    Ok(())
}

fn restricted_context<R: Read + Seek>(code: &mut Vec<W<'static>>, linker: &mut Linker<R>) {
    let message = word("Section 4.4 of the Servlet 3.0 specification does not permit this method to be called from a ServletContextListener that was not defined in web.xml, a web-fragment.xml file nor annotated with @WebListener", linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        W::Call(message),
        code,
    );
}

pub(super) fn virtual_method<R: Read + Seek>(
    from: u32,
    class: Class,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let reference = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker
        .virtual_call(from, &reference, Builtin::Servlet(class).is_interface())?
        .0)
}

fn invoke<R: Read + Seek>(
    from: u32,
    class: Class,
    name: &str,
    descriptor: &str,
    arguments: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend((0..arguments).map(W::LocalGet));
    code.push(W::Call(virtual_method(
        from, class, name, descriptor, linker,
    )?));
    Ok(())
}

fn success<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalStateException),
    ));
    code.push(W::End);
}

pub(super) fn array_ref() -> ValType {
    ValType::Ref(RefType {
        nullable: true,
        heap_type: ARRAY_HEAP,
    })
}

fn empty(class: u32) -> W<'static> {
    W::ArrayNewFixed {
        array_type_index: class,
        array_size: 0,
    }
}

pub(super) fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

pub(super) fn get(class: u32, field_index: u32, local: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]
}

pub(super) fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}
