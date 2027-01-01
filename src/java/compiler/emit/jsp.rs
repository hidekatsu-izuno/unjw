//! Lower a translated JSP to a servlet using the compiler's classfile writer.
use super::classfile::{Code, Member, Pool, StackMap, VerificationType};
use super::servlet::{REQ, RES, finish_class, interface, literal, method, subclass_constructor};
use anyhow::Result;

mod arithmetic;
mod assignment;
pub(crate) use arithmetic::Arithmetic;
mod capture;
mod fragment;
mod tag_file;
mod tag_function;
pub(crate) use tag_file::{BodyInvocation, TagFile, TagVariable, Visibility};
pub(crate) use tag_function::{CustomTag, ScriptAttribute, TagFunction};
mod catching;
mod closure;
mod collection;
mod wide;
pub(crate) use collection::Collection;
mod comparison;
mod cookies;
mod dispatch;
pub(crate) mod deferred;
mod element;
pub(crate) use element::{Element, ElementAttribute};
mod page_map;
mod parameters;
pub(crate) use comparison::Comparison;
pub(crate) use parameters::RequestMap;
mod formatting;
mod messages;
pub(crate) use formatting::{FormatKind, FormatSpec, NumberOptions};
pub(crate) const XML_ESCAPES: [(u8, &str); 5] = [
    (b'&', "&amp;"),
    (b'<', "&lt;"),
    (b'>', "&gt;"),
    (b'\'', "&#039;"),
    (b'"', "&#034;"),
];

mod functions;
mod imports;
pub(crate) use imports::Import;
mod index;
mod iteration;
mod logical;
mod property;
use capture::Sink;
pub(crate) use iteration::Iteration;
pub(crate) use property::Beans;
mod scopes;
mod scripting;
mod servlet_properties;
mod sql;
mod url;
mod xml_tags;
use functions::{Function, Helpers};
pub(crate) use scopes::Scope;
pub(crate) use sql::{ISOLATION_LEVELS, Update};
pub(crate) use url::{PARAM_DESC, URL_DESC, Url};
pub(crate) use xml_tags::{XPath, XmlParse, XmlTransform};

pub(crate) enum Capture {
    Set(String, Option<Scope>),
    Output(Option<Value>, Value),
}

pub(crate) enum ActionValue {
    Direct(Value),
    Body(Vec<Part>),
}

pub(crate) enum ScriptValue {
    Attribute(Box<ActionValue>),
    Raw(Box<Value>),
    Test(Box<Value>),
    Bound(Box<Value>),
    Loop(Box<Iteration>),
    BeanLookup(String, Scope, Option<String>, String),
    Classic(Box<CustomTag>),
}

// Both the Java superclass and the bytecode override must use the same
// parameter layout. The receiver counts towards the JVM's 255 slots.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ScriptArguments {
    #[default]
    None,
    Direct(u16),
    Array,
    TagAttribute { text: bool },
    TagFile,
}

// Compute the layout only once all callbacks are known. Four implicit
// parameters and the receiver precede the beans. Callbacks need three
// further context objects and early termination needs one boolean array.
pub(crate) fn script_layout(beans: usize, fragments: &[ScriptFragment]) -> (bool, bool) {
    let control = fragments.iter().any(|f| f.control);
    let fixed = if fragments.is_empty() { 5 } else { 8 } + usize::from(control);
    (control, beans > 255 - fixed)
}

pub(crate) struct ScriptFragment {
    pub arguments: ScriptArguments,
    pub parent: bool,
    pub xml: bool,
    pub id: usize,
    pub parts: Vec<Part>,
    pub control: bool,
    pub value: Option<ScriptValue>,
}

pub(crate) enum Part {
    ScriptSource(String),
    Script(usize, Vec<(String, String)>, Vec<ScriptFragment>),
    UseBean(String, Scope, Option<String>, String, Vec<Part>),
    GetProperty(String, String),
    SetProperty(String, String, Value),
    SetPropertyBody(String, String, Vec<Part>),
    AllProperties(String, String),
    ParameterProperty(String, String, String),
    CustomTag(Box<CustomTag>),
    TagFile(Box<TagFile>),
    DoBody(BodyInvocation),
    Transaction(Option<Value>, Option<Value>, Vec<Part>),
    SqlUpdate(Box<Update>, Vec<Part>),
    SqlParam(Option<Value>, Vec<Part>),
    SqlDate(Value, Value),
    XmlParse(Box<XmlParse>, Vec<Part>),
    XmlTransform(Box<XmlTransform>, Vec<Part>),
    XmlParam(Value, Option<Value>, Vec<Part>),
    Bundle(Value, Option<Value>, Vec<Part>),
    SetBundle(Value, String, Scope),
    Message(
        Option<Value>,
        Option<Value>,
        Option<(String, Scope)>,
        Vec<Part>,
    ),
    MessageParam(Option<Value>, Vec<Part>),
    TimeZone(Value, Vec<Part>),
    FormatSpec(Box<FormatSpec>, Vec<Part>),
    SetLocale {
        key: String,
        scope: Scope,
        value: Value,
        variant: Option<Value>,
    },
    RequestEncoding(Option<Value>),
    Element(Box<Element>),
    Catch(Option<String>, Vec<Part>),
    Property {
        target: Value,
        key: Value,
        value: Option<Value>,
        body: Vec<Part>,
    },
    Url(Box<Url>, Vec<Part>),
    Param {
        name: Value,
        value: Option<Value>,
        body: Vec<Part>,
    },
    Loop(Box<Iteration>, Vec<Part>),
    Capture {
        target: Capture,
        body: Vec<Part>,
    },
    Text(String),
    Variable {
        key: String,
        scope: Option<Scope>,
        value: Option<Value>,
    },
    Expression(Value),
    Choose {
        branches: Vec<(Vec<Part>, Value, Vec<Part>)>,
        otherwise: Option<(Vec<Part>, Vec<Part>)>,
    },
    Dispatch {
        page: ActionValue,
        params: Vec<(String, ActionValue)>,
        forward: bool,
        flush: bool,
    },
}

pub(crate) enum LambdaBody {
    Expression(Box<Value>),
    MissingArgument(String),
}

pub(crate) enum Value {
    XPath(Box<XPath>),
    TimeZone(Box<Value>),
    Literal(String),
    Composite(Vec<Value>),
    Collection(Collection),
    Assign(Box<Value>, Box<Value>),
    Sequence(Vec<Value>),
    LambdaCall(usize, Vec<Value>, LambdaBody),
    Closure(usize, usize, Box<Value>),
    Invoke(Box<Value>, Vec<Value>),
    LambdaArgument(usize),
    Integer(i64),
    Double(f64),
    Boolean(bool),
    Null,
    Truth(Box<Value>, bool),
    Select(Box<Value>, Box<Value>, Box<Value>),
    Saved(u16),
    SavedElement(u16, u16),
    JavaExpression(String),
    Provider(String),
    SqlSource(Box<[Option<Value>; 4]>),
    SqlLookup(Box<Value>),
    Member(String, String),
    ScopedMember(Box<Value>, String),
    Index(Box<Value>, Box<Value>),
    Compare(Comparison, Box<Value>, Box<Value>),
    Math(Arithmetic, Box<Value>, Box<Value>),
    Negate(Box<Value>),
    Function(Function, Vec<Value>, Box<str>),
    TagFunction(Box<TagFunction>, Vec<Value>),
    Output {
        value: Box<Value>,
        default: Option<Box<Value>>,
        escape: Box<Value>,
    },
    Empty {
        value: Box<Value>,
        negate: bool,
    },
    RequestMap(RequestMap),
    PageMap,
    PageContext,
    Parameter(Box<Value>),
    ParameterValues(Box<Value>),
    Header(Box<Value>),
    Cookie(Box<Value>),
    Cookies,
    HeaderValues(Box<Value>),
    Attribute(Box<Value>),
    ApplicationAttribute(Box<Value>),
    PageAttribute(Box<Value>),
    SessionAttribute(Box<Value>),
    Lookup(String),
    InitParameter(Box<Value>),
    ServletProperty(&'static servlet_properties::Getter),
}

const PAGE_WRITER: &str = "unjw/internal/PageWriter";
const BASE: &str = "unjw/internal/HttpJspBase";
const CONTEXT: &str = "jakarta/servlet/ServletContext";
pub(crate) struct PageSettings<'a> {
    pub script_parent: Option<&'a str>,
    pub content_type: &'a str,
    pub buffer: i32,
    pub auto_flush: bool,
    pub info: Option<&'a str>,
    pub error_page: Option<&'a str>,
    pub is_error_page: bool,
    pub error_context: bool,
    pub session: bool,
    pub strict_el: bool,
    pub dynamic_page: bool,
    pub page_map: bool,
    pub custom_tags: bool,
    pub resolve_items: bool,
    pub deferred_names: &'a std::collections::BTreeSet<String>,
    pub classic_tags: &'a std::collections::BTreeSet<String>,
    pub id_consumers: &'a std::collections::BTreeSet<String>,
    pub invocation: bool,
}

pub(crate) fn servlet(
    name: &str,
    release: u16,
    settings: PageSettings<'_>,
    parts: &[Part],
    classes: &mut std::collections::BTreeMap<String, Vec<u8>>,
    beans: &mut Option<Beans>,
    scan: impl FnOnce() -> Result<Beans>,
) -> Result<Vec<u8>> {
    let PageSettings {
        script_parent,
        content_type,
        buffer,
        auto_flush,
        info,
        error_page,
        is_error_page,
        error_context,
        session,
        dynamic_page,
        strict_el,
        page_map,
        custom_tags,
        resolve_items,
        deferred_names,
        classic_tags,
        id_consumers,
        invocation,
    } = settings;
    let mut helpers = Helpers {
        name,
        methods: vec![],
        strict_el,
        release,
        invocation: None,
        wide_numbers: false,
        generated: Default::default(),
        slots: Default::default(),
        cookie_map: false,
        request_maps: Default::default(),
        page_array: None,
        page_map: None,
        custom_tags,
        resolve_items,
        deferred_names,
        fragment_parent: None,
        script_beans: Default::default(),
        script_control: false,
        script_xml: None,
        tag_body: None,
        tag_fragments: Default::default(),
        tag_variables: None,
        classic_tags,
        id_consumers,
        next_tag_id: 0,
        captures: None,
        loops: vec![],
        zone: None,
        bundle: None,
        message_args: None,
        transactions: vec![],
        sql_args: None,
        transformer: None,
        query: None,
        readers: vec![],
        protected: error_page.is_some(),
        properties: Default::default(),
        session,
    };
    let mut pool = Pool::default();
    let mut get = Code::default();
    if is_error_page {
        get.op(&[0x2a, 0x2b, 0x2c], 0, 3)?;
        get.indexed(
            0xb6,
            pool.member(10, BASE, "enterErrorPage", super::servlet::SERVICE)?,
            3,
            0,
        )?;
    }
    get.op(&[0x2c], 0, 1)?;
    literal(&mut pool, &mut get, content_type)?;
    interface(
        &mut get,
        pool.member(11, RES, "setContentType", "(Ljava/lang/String;)V")?,
        2,
        0,
    )?;
    if session {
        get.op(&[0x2b], 0, 1)?;
        interface(
            &mut get,
            pool.member(
                11,
                REQ,
                "getSession",
                "()Ljakarta/servlet/http/HttpSession;",
            )?,
            1,
            1,
        )?;
        get.op(&[0x57], 1, 0)?;
    }
    get.indexed(0xbb, pool.class(PAGE_WRITER)?, 0, 1)?;
    get.op(&[0x59], 1, 2)?;
    get.indexed(0x13, pool.integer(buffer)?, 0, 1)?;
    get.op(&[if auto_flush { 0x04 } else { 0x03 }, 0x2c], 0, 2)?;
    interface(
        &mut get,
        pool.member(11, RES, "getWriter", "()Ljava/io/PrintWriter;")?,
        1,
        1,
    )?;
    get.indexed(
        0xb7,
        pool.member(10, PAGE_WRITER, "<init>", "(IZLjava/io/Writer;)V")?,
        4,
        0,
    )?;
    get.op(&[0x4e], 1, 0)?;
    let locals =
        [name, REQ, RES, PAGE_WRITER].map(|class| pool.class(class).map(VerificationType::Object));
    let mut locals = locals.into_iter().collect::<Result<Vec<_>>>()?;
    if page_map {
        if !classes.contains_key(page_map::VIEW) {
            classes.insert(page_map::VIEW.into(), page_map::generate(release)?);
        }
        helpers.properties.servlet = true;
        helpers.init_page_map(&mut pool, &mut get, &mut locals, error_context, custom_tags)?;
        if custom_tags {
            tag_function::init_context(&mut pool, &mut get, &mut helpers, &mut locals)?;
        }
    } else {
        helpers.allocate_slots(parts, dynamic_page, &mut pool, &mut get, &mut locals)?;
    }
    if invocation {
        if !classes.contains_key(closure::CONTEXT) {
            classes.insert(closure::CONTEXT.into(), closure::context(release)?);
        }
        helpers.init_invocation(&mut pool, &mut get, &mut locals)?;
    }
    for part in parts {
        if let Part::Script(_, bindings, _) = part {
            for (id, ty) in bindings {
                if !helpers.script_beans.contains_key(id) {
                    let slot = u16::try_from(locals.len())?;
                    helpers.script_beans.insert(id.clone(), slot);
                    get.op(&[0x01], 0, 1)?;
                    get.local(0x3a, slot, 1, 0)?;
                    locals.push(VerificationType::Object(pool.class(ty)?));
                }
            }
        }
    }
    let mut max_locals = u16::try_from(locals.len())?;
    let render_start = get.position();
    if render(
        &mut pool,
        &mut get,
        &mut helpers,
        parts,
        &locals,
        &mut max_locals,
        Sink::Response,
    )? {
        get.op(&[0x2d], 0, 1)?;
        get.indexed(0xb6, pool.member(10, PAGE_WRITER, "drain", "()V")?, 1, 0)?;
        get.op(&[0xb1], 0, 0)?;
    }
    if custom_tags {
        // A handler may stop the page without discarding its buffered text.
        // Inner c:catch and cleanup handlers precede this one.
        let end = get.position();
        catching::typed(
            &mut pool,
            &mut get,
            &locals[..4],
            render_start,
            end,
            "jakarta/servlet/jsp/SkipPageException",
        )?;
        get.op(&[0x57, 0x2d], 1, 1)?;
        get.indexed(0xb6, pool.member(10, PAGE_WRITER, "drain", "()V")?, 1, 0)?;
        get.op(&[0xb1], 0, 0)?;
    }
    if let Some(target) = error_page {
        // Install this last. Inner catches and resource cleanup get the
        // first opportunity to handle a failure in the translated body.
        let end = get.position();
        catching::handler(&mut pool, &mut get, &locals[..3], render_start, end)?;
        get.op(&[0x4e], 1, 0)?;
        get.op(&[0x2a, 0x2b, 0x2c, 0x2d], 0, 4)?;
        literal(&mut pool, &mut get, target)?;
        get.indexed(0xb6,pool.member(10,BASE,"handlePageFailure","(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;Ljava/lang/Throwable;Ljava/lang/String;)V")?,5,0)?;
        get.op(&[0xb1], 0, 0)?;
    }
    if helpers.methods.iter().any(|m| m.name == "importLocal") {
        imports::generate(classes, release)?;
    }
    if helpers.wide_numbers && !classes.contains_key(wide::CLASS) {
        classes.insert(wide::CLASS.into(), wide::generate(release)?);
    }
    classes.append(&mut helpers.generated);
    if custom_tags {
        // Make the views available to TagContext.getELContext. The linker
        // includes them only when an application reaches these getters.
        helpers.request_maps.extend([
            RequestMap::Request,
            RequestMap::Application,
            RequestMap::Session,
            RequestMap::Sessionless,
            RequestMap::Parameter,
            RequestMap::ParameterValues,
            RequestMap::Header,
            RequestMap::HeaderValues,
            RequestMap::InitParameter,
        ]);
        helpers.cookie_map = true;
    }
    for view in &helpers.request_maps {
        if !classes.contains_key(view.class()) {
            classes.insert(view.class().into(), view.generate(release)?);
        }
    }
    if helpers.cookie_map && !classes.contains_key(cookies::VIEW) {
        classes.insert(cookies::VIEW.into(), cookies::map_class(release)?);
    }
    if helpers.properties.needs_beans() && beans.is_none() {
        *beans = Some(scan()?);
    }
    if let Some(beans) = beans.as_ref() {
        property::emit_parameters(beans, &mut pool, &mut helpers)?;
    }
    std::mem::take(&mut helpers.properties).emit(&mut pool, beans.as_ref(), &mut helpers)?;
    if let Some(info) = info {
        let mut body = Code::default();
        literal(&mut pool, &mut body, info)?;
        body.op(&[0xb0], 1, 0)?;
        helpers.methods.push(Member {
            name: "getServletInfo".into(),
            descriptor: "()Ljava/lang/String;".into(),
            access: crate::java::classfile::PUBLIC,
            body: Some(body.body(1, vec![], vec![])?),
            annotations: Default::default(),
            exceptions: vec![],
            parameters: vec![],
            signature: None,
        });
    }
    let mut service = method("_jspService", get, max_locals)?;
    service.access = crate::java::classfile::PUBLIC;
    service.exceptions = vec![
        "jakarta/servlet/ServletException".into(),
        "java/io/IOException".into(),
    ];
    let parent = script_parent.unwrap_or(BASE);
    helpers
        .methods
        .extend([subclass_constructor(&mut pool, parent)?, service]);
    finish_class(pool, name, parent, release, &[], &helpers.methods)
}

fn jump(code: &mut Code) -> Result<usize> {
    let offset = code.position();
    code.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
    Ok(offset)
}

fn frame(code: &mut Code, locals: &[VerificationType]) {
    code.add_frames(vec![StackMap {
        offset: code.position(),
        locals: locals.to_vec(),
        stack: vec![],
    }]);
}

// A named attribute is rendered exactly once, before evaluating the
// enclosing action. Literal text needs no temporary output buffer.
fn attribute_body(
    body: &[Part],
    pool: &mut Pool,
    get: &mut Code,
    helpers: &mut Helpers<'_>,
    locals: &[VerificationType],
    max_locals: &mut u16,
) -> Result<Value> {
    Ok(match body {
        [] => Value::Literal(String::new()),
        [Part::Text(s)] if s.len() <= 30000 => Value::Literal(s.clone()),
        _ => {
            capture::rendered(body, pool, get, helpers, locals, max_locals)?;
            let slot = u16::try_from(locals.len())?;
            get.local(0x3a, slot, 1, 0)?;
            Value::Saved(slot)
        }
    })
}

// A forward returns from the entire page, even inside a conditional.
fn render(
    pool: &mut Pool,
    get: &mut Code,
    helpers: &mut Helpers<'_>,
    parts: &[Part],
    locals: &[VerificationType],
    max_locals: &mut u16,
    sink: Sink,
) -> Result<bool> {
    for part in parts {
        match part {
            Part::UseBean(id, scope, class, ty, body) => property::use_bean(
                id,
                *scope,
                class.as_deref(),
                ty,
                body,
                pool,
                get,
                helpers,
                locals,
                max_locals,
                sink,
            )?,
            Part::AllProperties(id, owner) => property::parameters(id, owner, pool, get, helpers)?,
            Part::SetProperty(id, key, value) => {
                property::set_jsp(id, key, value, pool, get, helpers)?
            }
            Part::SetPropertyBody(id, key, body) => {
                let value = attribute_body(body, pool, get, helpers, locals, max_locals)?;
                property::set_jsp(id, key, &value, pool, get, helpers)?
            }
            Part::GetProperty(id, key) => {
                sink.load(get)?;
                helpers.lookup_identifier(pool, get, id, false)?;
                property::read_loaded(helpers, pool, get, &Value::Lookup(id.clone()), key)?;
                get.indexed(
                    0xb8,
                    pool.member(
                        10,
                        "java/lang/String",
                        "valueOf",
                        "(Ljava/lang/Object;)Ljava/lang/String;",
                    )?,
                    1,
                    1,
                )?;
                sink.write(pool, get)?;
            }
            Part::ParameterProperty(id, key, param) => {
                property::parameter(id, key, param, pool, get, helpers, locals, max_locals)?
            }
            Part::ScriptSource(_) => anyhow::bail!("untranslated Java source in a JSP tag"),
            Part::Script(id, bindings, fragments) => {
                let (control, packed) = script_layout(bindings.len(), fragments);
                let stop = u16::try_from(locals.len())?;
                if control {
                    // One flag for the block, shared across all loop iterations.
                    // The user script stays void and may use a bare return.
                    *max_locals = (*max_locals).max(stop + 1);
                    get.op(&[0x04], 0, 1)?;
                    get.op(&[0xbc, 4], 1, 1)?;
                    get.local(0x3a, stop, 1, 0)?;
                }
                get.op(&[0x2a, 0x2b, 0x2c, 0x2d], 0, 4)?;
                get.local(0x19, helpers.page_map.expect("script context") + 2, 0, 1)?;
                let mut desc = String::from(
                    "(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;Ljakarta/servlet/jsp/JspWriter;Ljakarta/servlet/jsp/PageContext;",
                );
                let bean_slots = if packed {
                    get.indexed(0x13, pool.integer(i32::try_from(bindings.len())?)?, 0, 1)?;
                    get.indexed(0xbd, pool.class("java/lang/Object")?, 1, 1)?;
                    for (index, (name, _)) in bindings.iter().enumerate() {
                        get.op(&[0x59], 1, 2)?;
                        get.indexed(0x13, pool.integer(i32::try_from(index)?)?, 0, 1)?;
                        get.local(0x19, helpers.script_beans[name], 0, 1)?;
                        get.op(&[0x53], 3, 0)?;
                    }
                    desc.push_str("[Ljava/lang/Object;");
                    1
                } else {
                    for (name, ty) in bindings {
                        get.local(0x19, helpers.script_beans[name], 0, 1)?;
                        desc.push_str(&format!("L{ty};"));
                    }
                    u16::try_from(bindings.len())?
                };
                if !fragments.is_empty() {
                    let scope = helpers.page_map.expect("script context");
                    get.local(0x19, scope, 0, 1)?;
                    get.local(0x19, scope + 1, 0, 1)?;
                    if let Some(slot) = helpers.invocation {
                        get.local(0x19, slot, 0, 1)?;
                    } else {
                        get.op(&[0x01], 0, 1)?;
                    }
                    desc.push_str("Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;");
                    for fragment in fragments {
                        scripting::fragment(fragment, pool, helpers, locals)?;
                    }
                }
                if control {
                    get.local(0x19, stop, 0, 1)?;
                    desc.push_str("[Z");
                }
                desc.push_str(")V");
                get.indexed(
                    0xb6,
                    pool.member(
                        10,
                        &format!("{}Scripts", helpers.name),
                        &format!("_unjwBlock{id}"),
                        &desc,
                    )?,
                    5 + bean_slots + u16::from(control)
                        + if fragments.is_empty() { 0 } else { 3 },
                    0,
                )?;
                if control {
                    get.local(0x19, stop, 0, 1)?;
                    get.op(&[0x03], 0, 1)?;
                    get.op(&[0x33], 2, 1)?;
                    let mut exit = Code::default();
                    exit.op(&[0xb1], 0, 0)?;
                    functions::skip(get, 0x99, locals, exit)?;
                }
            }
            Part::SqlDate(value, kind) => sql::date(value, kind, pool, get, helpers)?,
            Part::Transaction(source, level, body) => {
                if !sql::transaction(
                    source.as_ref(),
                    level.as_ref(),
                    body,
                    pool,
                    get,
                    helpers,
                    locals,
                    max_locals,
                    sink,
                )? {
                    return Ok(false);
                }
            }
            Part::SqlParam(value, body) => {
                sql::parameter(value.as_ref(), body, pool, get, helpers, locals, max_locals)?
            }
            Part::SqlUpdate(spec, body) => {
                spec.emit(body, pool, get, helpers, locals, max_locals)?
            }
            Part::XmlTransform(spec, body) => {
                spec.emit(body, pool, get, helpers, locals, max_locals, sink)?
            }
            Part::XmlParam(name, value, body) => xml_tags::parameter(
                name,
                value.as_ref(),
                body,
                pool,
                get,
                helpers,
                locals,
                max_locals,
            )?,
            Part::XmlParse(spec, body) => {
                spec.emit(body, pool, get, helpers, locals, max_locals)?
            }
            Part::Catch(var, body) => catching::emit(
                var.as_deref(),
                body,
                pool,
                get,
                helpers,
                locals,
                max_locals,
                sink,
            )?,
            Part::Property {
                target,
                key,
                value,
                body,
            } => property::set(
                target,
                key,
                value.as_ref(),
                body,
                pool,
                get,
                helpers,
                locals,
                max_locals,
            )?,
            Part::Url(url, body) => {
                if !url.emit(body, pool, get, helpers, locals, max_locals, sink)? {
                    return Ok(false);
                }
            }
            Part::Param { name, value, body } => url::parameter(
                name,
                value.as_ref(),
                body,
                pool,
                get,
                helpers,
                locals,
                max_locals,
            )?,
            Part::Element(element) => {
                if !element.emit(pool, get, helpers, locals, max_locals, sink)? {
                    return Ok(false);
                }
            }
            Part::Loop(spec, body) => {
                spec.emit(body, pool, get, helpers, locals, max_locals, sink)?
            }
            Part::Choose {
                branches,
                otherwise,
            } => {
                // Jasper emits the whitespace between all branches even after
                // a match. Keep a local per nested choice to skip later tests.
                let slot = u16::try_from(locals.len())?;
                *max_locals = (*max_locals).max(slot + 1);
                get.op(&[0x03], 0, 1)?;
                get.local(0x36, slot, 1, 0)?;
                let mut state = locals.to_vec();
                state.push(VerificationType::Integer);
                for (space, test, body) in branches {
                    render(pool, get, helpers, space, &state, max_locals, sink)?;
                    get.local(0x15, slot, 0, 1)?;
                    get.op(&[0x99, 0, 8], 1, 0)?;
                    let already_matched = jump(get)?;
                    frame(get, &state);
                    test.test(pool, get, helpers)?;
                    // The selected body can exceed the signed short branch range.
                    get.op(&[0x9a, 0, 8], 1, 0)?; // ifne over goto_w
                    let miss = jump(get)?;
                    frame(get, &state);
                    get.op(&[0x04], 0, 1)?;
                    get.local(0x36, slot, 1, 0)?;
                    render(pool, get, helpers, body, &state, max_locals, sink)?;
                    for exit in [miss, already_matched] {
                        get.patch_jump(exit, exit + 1, get.position())?;
                    }
                    frame(get, &state);
                }
                if let Some((space, body)) = otherwise {
                    render(pool, get, helpers, space, &state, max_locals, sink)?;
                    get.local(0x15, slot, 0, 1)?;
                    get.op(&[0x99, 0, 8], 1, 0)?;
                    let skip = jump(get)?;
                    frame(get, &state);
                    render(pool, get, helpers, body, &state, max_locals, sink)?;
                    get.patch_jump(skip, skip + 1, get.position())?;
                    frame(get, &state);
                }
                // Separate this frame from the enclosing branch's join.
                get.op(&[0x00], 0, 0)?;
            }
            Part::Capture { target, body } => {
                target.emit(body, pool, get, helpers, locals, max_locals, sink)?;
            }
            Part::Variable { key, scope, value } => {
                helpers.variable(pool, get, locals, key, *scope, value.as_ref())?;
            }
            Part::Bundle(..) | Part::SetBundle(..) | Part::Message(..) | Part::MessageParam(..) => {
                messages::emit(part, pool, get, helpers, locals, max_locals, sink)?;
            }
            Part::FormatSpec(spec, body) => {
                spec.emit(body, pool, get, helpers, locals, max_locals, sink)?
            }
            Part::TimeZone(value, body) => {
                let slot = u16::try_from(locals.len())?;
                formatting::time_zone(pool, get, helpers, value)?;
                get.local(0x3a, slot, 1, 0)?;
                let mut state = locals.to_vec();
                state.push(VerificationType::Object(pool.class(formatting::ZONE)?));
                let outer = helpers.zone.replace(slot);
                capture::rendered(body, pool, get, helpers, &state, max_locals)?;
                helpers.zone = outer;
                get.local(0x3a, slot, 1, 0)?;
                sink.load(get)?;
                get.local(0x19, slot, 0, 1)?;
                sink.write(pool, get)?;
            }
            Part::SetLocale {
                key,
                scope,
                value,
                variant,
            } => {
                let slot = u16::try_from(locals.len())?;
                *max_locals = (*max_locals).max(u16::try_from(locals.len() + 1)?);
                formatting::set_locale(pool, get, helpers, value, variant.as_ref())?;
                get.local(0x3a, slot, 1, 0)?;
                helpers.variable(
                    pool,
                    get,
                    locals,
                    key,
                    Some(*scope),
                    Some(&Value::Saved(slot)),
                )?;
                formatting::response_locale(pool, get, helpers.session, slot)?;
            }
            Part::RequestEncoding(encoding) => {
                formatting::request_encoding(pool, get, helpers, locals, encoding.as_ref())?;
            }
            Part::TagFile(tag) => {
                if !tag.emit(pool, get, helpers, locals, max_locals, sink)? {
                    return Ok(false);
                }
            }
            Part::DoBody(var) => {
                tag_file::do_body(pool, get, helpers, locals, max_locals, sink, var)?
            }
            Part::CustomTag(tag) => {
                tag.emit(pool, get, helpers, locals, max_locals, sink)?;
            }
            Part::Text(text) => {
                // Bound the modified UTF-8 length without splitting a scalar.
                let mut rest = text.as_str();
                while !rest.is_empty() {
                    let (chunk, tail) = rest.split_at(rest.floor_char_boundary(30000));
                    sink.load(get)?;
                    literal(pool, get, chunk)?;
                    sink.write(pool, get)?;
                    rest = tail;
                }
            }
            Part::Expression(value) => {
                tag_function::evaluated_expression(pool, get, helpers, locals)?;
                if let Value::Output { value, default, escape } = value
                    && value.object_property()
                {
                    sink.out(value, default.as_deref(), escape, None, pool, get, helpers)?;
                } else {
                    sink.load(get)?;
                    value.emit(pool, get, helpers)?;
                    sink.write(pool, get)?;
                }
            }
            Part::Dispatch {
                page,
                params,
                forward,
                flush,
            } => {
                // Evaluate the target and all parameters before committing
                // the response. An EL exception can still be caught here.
                let saved;
                let page = match page {
                    ActionValue::Direct(value) => value,
                    ActionValue::Body(body) => {
                        saved = attribute_body(body, pool, get, helpers, locals, max_locals)?;
                        &saved
                    }
                };
                // Render parameter bodies with an empty operand stack, including
                // branch targets and exception handlers inside nested actions.
                dispatch::target(pool, get, helpers, page, params, locals, max_locals)?;
                if *forward && helpers.fragment_parent.is_some() {
                    get.local(0x19, helpers.page_map.expect("tag context") + 2, 0, 1)?;
                    get.op(&[0x5f], 2, 2)?;
                    get.indexed(
                        0xb6,
                        pool.member(
                            10,
                            "jakarta/servlet/jsp/PageContext",
                            "forward",
                            "(Ljava/lang/String;)V",
                        )?,
                        2,
                        0,
                    )?;
                    // A return would only leave the generated fragment method.
                    let stop = "jakarta/servlet/jsp/SkipPageException";
                    get.indexed(0xbb, pool.class(stop)?, 0, 1)?;
                    get.op(&[0x59], 1, 2)?;
                    get.indexed(0xb7, pool.member(10, stop, "<init>", "()V")?, 1, 0)?;
                    get.op(&[0xbf], 1, 0)?;
                    return Ok(false);
                }
                get.op(&[0x2b], 0, 1)?;
                get.op(&[0x5f], 2, 2)?;
                dispatch::invoke(pool, get, *forward, *flush, sink, locals, max_locals)?;
                if *forward {
                    scripting::stop_page(pool, get, helpers)?;
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

fn el_string(pool: &mut Pool) -> Result<u16> {
    pool.member(
        10,
        "unjw/internal/ElIndex",
        "stringArgument",
        "(Ljava/lang/Object;)Ljava/lang/String;",
    )
}

impl Value {
    fn emit(&self, pool: &mut Pool, code: &mut Code, helpers: &mut Helpers<'_>) -> Result<()> {
        self.emit_or(pool, code, helpers, None)
    }

    fn emit_or(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
        default: Option<&Value>,
    ) -> Result<()> {
        if let Self::Composite(parts) = self {
            // Emitting a flat list keeps stack depth bounded for long
            // attributes and evaluates each expression once, left to right.
            if let [only] = parts.as_slice() {
                return only.emit(pool, code, helpers);
            }
            if let [left, right] = parts.as_slice() {
                return Arithmetic::Concat.emit(pool, code, helpers, left, right);
            }
            let builder = "java/lang/StringBuilder";
            code.indexed(0xbb, pool.class(builder)?, 0, 1)?;
            code.op(&[0x59], 1, 2)?;
            code.indexed(0xb7, pool.member(10, builder, "<init>", "()V")?, 1, 0)?;
            let append = pool.member(
                10,
                builder,
                "append",
                "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
            )?;
            for value in parts {
                value.emit(pool, code, helpers)?;
                code.indexed(0xb6, append, 2, 1)?;
            }
            return code.indexed(
                0xb6,
                pool.member(10, builder, "toString", "()Ljava/lang/String;")?,
                1,
                1,
            );
        }
        if let Self::Function(function, args, prefix) = self {
            return function.emit(prefix, args, pool, code, helpers, false);
        }
        if let Self::Output {
            value,
            default,
            escape,
        } = self
        {
            value.emit_or(pool, code, helpers, default.as_deref())?;
            return helpers.escape_xml(pool, code, escape, None);
        }
        if matches!(self, Self::Compare(..) | Self::Empty { .. }) {
            self.test(pool, code, helpers)?;
            return code.indexed(
                0xb8,
                pool.member(10, "java/lang/Boolean", "toString", "(Z)Ljava/lang/String;")?,
                1,
                1,
            );
        }
        if let Self::Double(n) = self {
            code.indexed(0x14, pool.double(n.to_bits())?, 0, 2)?;
            return code.indexed(
                0xb8,
                pool.member(10, "java/lang/Double", "toString", "(D)Ljava/lang/String;")?,
                2,
                1,
            );
        }
        if let Self::Integer(n) = self {
            return literal(pool, code, &n.to_string());
        }
        if let Self::Boolean(value) = self {
            return literal(pool, code, if *value { "true" } else { "false" });
        }
        if let Self::Literal(text) = self {
            return literal(pool, code, text);
        }
        self.emit_property(pool, code, helpers)?;
        if default.is_none() && self.object_property() {
            return code.indexed(0xb8, el_string(pool)?, 1, 1);
        }
        if let Some(default) = default {
            default.emit(pool, code, helpers)?;
        } else {
            literal(pool, code, "")?;
        }
        code.indexed(
            0xb8,
            pool.member(
                10,
                "java/util/Objects",
                "toString",
                "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;",
            )?,
            2,
            1,
        )
    }

    fn object_property(&self) -> bool {
        if self.tokens() {
            return true;
        }
        if let Self::ServletProperty(getter) = self {
            return !getter.is_string();
        }
        matches!(
            self,
            Self::Null
                | Self::TagFunction(..)
                | Self::Provider(_)
                | Self::SqlLookup(_)
                | Self::Assign(..)
                | Self::Closure(..)
                | Self::Invoke(..)
                | Self::LambdaCall(..)
                | Self::LambdaArgument(_)
                | Self::Sequence(_)
                | Self::Collection(_)
                | Self::SqlSource(_)
                | Self::Select(..)
                | Self::Truth(..)
                | Self::Attribute(_)
                | Self::ApplicationAttribute(_)
                | Self::ParameterValues(_)
                | Self::HeaderValues(_)
                | Self::Cookie(_)
                | Self::PageContext
                | Self::PageMap
                | Self::RequestMap(_)
                | Self::Cookies
                | Self::PageAttribute(_)
                | Self::SessionAttribute(_)
                | Self::Lookup(_)
                | Self::Member(..)
                | Self::ScopedMember(..)
                | Self::Index(..)
        )
    }

    // Keep the runtime type for EL operators and functions which inspect it.
    fn emit_raw(&self, pool: &mut Pool, code: &mut Code, helpers: &mut Helpers<'_>) -> Result<()> {
        match self {
            Self::Boolean(value) => {
                code.op(&[if *value { 0x04 } else { 0x03 }], 0, 1)?;
                code.indexed(
                    0xb8,
                    pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                    1,
                    1,
                )
            }
            Self::Double(n) => {
                code.indexed(0x14, pool.double(n.to_bits())?, 0, 2)?;
                code.indexed(
                    0xb8,
                    pool.member(10, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;")?,
                    2,
                    1,
                )
            }
            Self::Integer(n) => {
                code.indexed(0x14, pool.long(*n)?, 0, 2)?;
                code.indexed(
                    0xb8,
                    pool.member(10, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;")?,
                    2,
                    1,
                )
            }
            Self::Function(function, args, prefix) => {
                function.emit(prefix, args, pool, code, helpers, true)
            }
            Self::Compare(..) | Self::Empty { .. } => {
                self.test(pool, code, helpers)?;
                code.indexed(
                    0xb8,
                    pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                    1,
                    1,
                )
            }
            Self::Literal(_) | Self::Composite(_) | Self::Output { .. } => {
                self.emit(pool, code, helpers)
            }
            _ => self.emit_property(pool, code, helpers),
        }
    }

    fn emit_property(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        match self {
            Self::Math(op, left, right) => return op.emit(pool, code, helpers, left, right),
            Self::Negate(value) => {
                value.emit_raw(pool, code, helpers)?;
                return helpers.numeric_call(
                    pool,
                    code,
                    "elNegate",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    1,
                    value.may_be_wide(),
                );
            }
            Self::XPath(path) => return path.emit(pool, code, helpers),
            Self::TimeZone(value) => return formatting::time_zone(pool, code, helpers, value),
            Self::Cookie(key) => return cookies::emit(pool, code, helpers, Some(key)),
            Self::TagFunction(function, args) => return function.emit(args, pool, code, helpers),
            Self::Function(function, args, prefix) if self.tokens() => {
                return function.emit(prefix, args, pool, code, helpers, true);
            }
            Self::Provider(text) => {
                helpers.deferred_context(pool, code)?;
                literal(pool, code, text)?;
                return code.indexed(
                    0xb8,
                    pool.member(10, iteration::DEFERRED, "evaluate", "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;)Ljava/lang/Object;")?,
                    2,
                    1,
                );
            }
            Self::PageContext => return helpers.load_page_context(code),
            Self::PageMap => return helpers.load_page_map(pool, code),
            Self::RequestMap(view) => return view.emit(pool, code, helpers),
            Self::Cookies => return cookies::emit(pool, code, helpers, None),
            Self::Null => return code.op(&[0x01], 0, 1),
            Self::Truth(value, negate) => {
                value.test(pool, code, helpers)?;
                if *negate {
                    code.op(&[0x04], 0, 1)?;
                    code.op(&[0x82], 2, 1)?;
                }
                return code.indexed(
                    0xb8,
                    pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                    1,
                    1,
                );
            }
            Self::Select(test, yes, no) => return helpers.select(pool, code, test, yes, no),
            Self::Index(base, key) => return helpers.indexed_value(pool, code, base, key),
            Self::ScopedMember(base, key) => return property::read(helpers, pool, code, base, key),
            Self::Member(name, key) => return helpers.loop_member(pool, code, name, key),
            Self::SqlLookup(value) => {
                value.emit_raw(pool, code, helpers)?;
                return sql::resolve(pool, code);
            }
            Self::Assign(target, value) => {
                return assignment::emit(pool, code, helpers, target, value);
            }
            Self::LambdaArgument(index) => {
                return helpers.load_captured(code, logical::Input::Argument(*index));
            }
            Self::Closure(base, arity, expr) => {
                return helpers.closure(pool, code, *base, *arity, expr);
            }
            Self::Invoke(function, args) => return helpers.call_value(pool, code, function, args),
            Self::LambdaCall(base, args, body) => {
                return helpers.invoke_lambda(pool, code, *base, args, body);
            }
            Self::Sequence(expressions) => {
                let (last, preceding) = expressions.split_last().expect("nonempty EL sequence");
                for expression in preceding {
                    expression.emit_raw(pool, code, helpers)?;
                    code.op(&[0x57], 1, 0)?;
                }
                return last.emit_raw(pool, code, helpers);
            }
            Self::Collection(literal) => return literal.emit(pool, code, helpers),
            Self::SqlSource(args) => {
                for argument in args.iter() {
                    if let Some(value) = argument {
                        value.emit(pool, code, helpers)?;
                    } else {
                        code.op(&[0x01], 0, 1)?;
                    }
                }
                return code.indexed(0xb8, pool.member(10, "unjw/internal/JstlDataSource", "create",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljavax/sql/DataSource;")?, 4, 1);
            }
            Self::JavaExpression(_) => anyhow::bail!("untranslated JSP attribute expression"),
            Self::Saved(slot) => return code.local(0x19, *slot, 0, 1),
            Self::SavedElement(slot, index) => {
                code.local(0x19, *slot, 0, 1)?;
                code.indexed(0x13, pool.integer(i32::from(*index))?, 0, 1)?;
                return code.op(&[0x32], 2, 1);
            }
            Self::PageAttribute(key) => return helpers.page_attribute(pool, code, key),
            Self::Lookup(key) => return helpers.lookup(pool, code, key),
            Self::SessionAttribute(key) => return helpers.session_value(pool, code, key),
            _ => {}
        }
        if let Self::ServletProperty(getter) = self {
            return getter.emit(pool, code, helpers);
        }
        code.op(&[0x2b], 0, 1)?;
        const STRING: &str = "(Ljava/lang/String;)Ljava/lang/String;";
        const OBJECT: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
        let (owner, key, getter, desc) = match self {
            Self::ParameterValues(key) => (
                REQ,
                key,
                "getParameterValues",
                "(Ljava/lang/String;)[Ljava/lang/String;",
            ),
            Self::Parameter(key) => (REQ, key, "getParameter", STRING),
            Self::Header(key) => (REQ, key, "getHeader", STRING),
            Self::HeaderValues(key) => (
                REQ,
                key,
                "getHeaders",
                "(Ljava/lang/String;)Ljava/util/Enumeration;",
            ),
            Self::Attribute(key) => (REQ, key, "getAttribute", OBJECT),
            Self::ApplicationAttribute(key) => (CONTEXT, key, "getAttribute", OBJECT),
            Self::InitParameter(key) => (CONTEXT, key, "getInitParameter", STRING),
            Self::Cookie(_)
            | Self::PageContext
            | Self::PageMap
            | Self::RequestMap(_)
            | Self::Cookies
            | Self::PageAttribute(_)
            | Self::Lookup(_)
            | Self::Member(..)
            | Self::ScopedMember(..)
            | Self::Index(..)
            | Self::SessionAttribute(_)
            | Self::XPath(_)
            | Self::TimeZone(_)
            | Self::Literal(_)
            | Self::Assign(..)
            | Self::Closure(..)
            | Self::Invoke(..)
            | Self::LambdaCall(..)
            | Self::LambdaArgument(_)
            | Self::Sequence(_)
            | Self::Collection(_)
            | Self::Composite(_)
            | Self::Boolean(_)
            | Self::Null
            | Self::Truth(..)
            | Self::Select(..)
            | Self::SqlLookup(_)
            | Self::SqlSource(_)
            | Self::Provider(_)
            | Self::JavaExpression(_)
            | Self::SavedElement(..)
            | Self::Saved(_)
            | Self::Function(..)
            | Self::TagFunction(..)
            | Self::Output { .. }
            | Self::Double(_)
            | Self::Integer(_)
            | Self::Math(..)
            | Self::Negate(_)
            | Self::Compare(..)
            | Self::Empty { .. }
            | Self::ServletProperty(_) => {
                unreachable!()
            }
        };
        if owner == CONTEXT {
            interface(
                code,
                pool.member(
                    11,
                    REQ,
                    "getServletContext",
                    "()Ljakarta/servlet/ServletContext;",
                )?,
                1,
                1,
            )?;
        }
        key.emit(pool, code, helpers)?;
        interface(code, pool.member(11, owner, getter, desc)?, 2, 1)?;
        if matches!(self, Self::HeaderValues(_)) {
            helpers.call(
                pool,
                code,
                "headerValues",
                "(Ljava/util/Enumeration;)[Ljava/lang/String;",
                1,
            )?;
        }
        Ok(())
    }
}
