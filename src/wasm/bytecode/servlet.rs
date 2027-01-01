//! Binary Servlet API types, deployment lifecycle and HTTP host imports.

mod asynchronous;
mod attributes;
mod authentication;
mod conditional;
mod constraints;
mod context_log;
mod context_settings;
mod cookie_attributes;
mod cookies;
pub(super) mod deployment;
mod dispatch;
mod emit;
mod error;
mod initializers;
mod input;
mod listeners;
mod escape_xml;
mod format_locale;
mod page_writer;
mod jsp_factory;
mod tag_info;
mod tag_attribute;
mod tag_library;
mod jstl_config;
mod jstl_conditional;
mod jstl_locale;
mod jstl_expression;
mod jstl_permitted;
mod jstl_script_free;
mod jstl_loop;
mod jstl_functions;
mod tag_data;
mod jsp_tags;
mod classic_tags;
mod tag_context;
mod sql_control;
mod sql_result;
mod sql_source;
mod el;
pub(super) use el::standard::message_context;
pub(super) use el::arithmetic_opcode;

pub(super) mod methods;
mod multipart;
pub(super) mod output;
mod page_error;
mod parameters;
mod path_translation;
mod program_authentication;
mod registration;
mod request_headers;
mod request_identity;
mod request_origin;
mod request_reader;
mod resources;
mod response_headers;
mod response_locale;
pub(super) mod response_trailers;
mod session_cookie;
pub(super) mod session_tracking;
mod sessions;
mod static_output;
mod trailers;
mod upgrade;
mod wrappers;

use request_identity::CONNECTION;
use response_trailers::{GET as GET_TRAILER_FIELDS, SET as SET_TRAILER_FIELDS};
pub(super) use sessions::{
    bean_session, binding as session_binding, consume as session_consume, expiry as session_expiry,
};

use wasm_encoder::ValType;

use crate::{
    java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, PROTECTED, PUBLIC, STATIC, VARARGS},
    wasm::archive_runtime as abi,
};

use super::{
    beans,
    collections::ENUMERATION,
    exceptions::{Builtin, PAYLOAD},
};

const EVENT_OBJECT: Builtin = Builtin::Beans(beans::Class::EventObject);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Scope {
    Request,
    Context,
    Session,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Servlet,
    Initializer,
    DefaultServlet,
    Generic,
    Http,
    JspPage,
    HttpJspPage,
    JspFactory,
    JspEngineInfo,
    JspApplicationContext,
    PageFactory,
    PageEngineInfo,
    PageApplication,
    JspBase,
    JspWriter,
    BodyContent,
    PageBody,
    JspTag,
    SimpleTag,
    Tag,
    IterationTag,
    BodyTag,
    TryCatchFinally,
    DynamicAttributes,
    JspContext,
    PageContext,
    TagContext,
    PageEl,
    PageResolver,
    PageVariables,
    PageFunctions,
    JspFragment,
    TextFragment,
    CompiledFragment,
    SimpleTagSupport,
    FunctionInfo,
    JspIdConsumer,
    PageData,
    TagAttributeInfo,
    TagData,
    TagExtraInfo,
    TagFileInfo,
    TagInfo,
    TagLibraryInfo,
    TagLibraryValidator,
    TagVariableInfo,
    ValidationMessage,
    VariableInfo,
    TagAdapter,
    TagSupport,
    BodyTagSupport,
    PageWriter,
    PageIncludeResponse,
    JspErrorData,
    Config,
    ConfigImpl,
    Context,
    JspConfig,
    JspConfigImpl,
    JspGroup,
    JspGroupImpl,
    Taglib,
    TaglibImpl,
    ContextImpl,
    RestrictedContext,
    SessionCookieConfig,
    SessionCookieConfigImpl,
    SessionCookieComparator,
    SessionTrackingMode,
    Registration,
    RegistrationDynamic,
    ServletRegistration,
    ServletRegistrationDynamic,
    ServletRegistrationImpl,
    HttpConstraintElement,
    HttpMethodConstraintElement,
    ServletSecurityElement,
    MultipartConfigElement,
    FilterRegistration,
    FilterRegistrationDynamic,
    FilterRegistrationImpl,
    EventListener,
    ContextListener,
    ContextAttributeListener,
    ContextEvent,
    ContextAttributeEvent,
    RequestListener,
    RequestAttributeListener,
    RequestEvent,
    RequestAttributeEvent,
    Filter,
    GenericFilter,
    HttpFilter,
    FilterConfig,
    FilterConfigImpl,
    FilterChain,
    FilterChainImpl,
    Dispatcher,
    DispatcherImpl,
    DispatcherType,
    Mapping,
    MappingImpl,
    MappingMatch,
    SqlResult,
    FormattingLocale,
    SqlSource,
    SqlResultImpl,
    SqlResultSupport,
    JstlConfig,
    JstlLocaleSupport,
    JstlConditional,
    LoopTag,
    SqlExecutionTag,
    IndexedValueExpression,
    IteratedExpression,
    IteratedValueExpression,
    JstlPermitted,
    JstlScriptFree,
    JstlLoopSupport,
    JstlLoopStatus,
    LoopTagStatus,
    LoopStatusImpl,
    LocalizationContext,
    Cookie,
    CookieViewMap,
    CookieViewSet,
    CookieViewValues,
    CookieViewIterator,
    CookieViewEntry,
    Request,
    HttpRequest,
    RequestWrapper,
    HttpRequestWrapper,
    RequestImpl,
    PushBuilder,
    Connection,
    ConnectionImpl,
    PrincipalImpl,
    UpgradeHandler,
    WebConnection,
    WebConnectionImpl,
    AsyncContext,
    AsyncContextImpl,
    AsyncListener,
    AsyncEvent,
    Part,
    PartImpl,
    PartInput,
    Session,
    SessionImpl,
    LegacySessionContext,
    LegacySessionContextImpl,
    SessionAccessor,
    SessionAccessorImpl,
    SessionListener,
    SessionAttributeListener,
    SessionBindingListener,
    SessionActivationListener,
    SessionIdListener,
    SessionEvent,
    SessionBindingEvent,
    AttributeEntry,
    Input,
    InputImpl,
    ReadListener,
    Output,
    OutputImpl,
    WriteListener,
    Response,
    HttpResponse,
    ResponseWrapper,
    HttpResponseWrapper,
    ResponseImpl,
    Exception,
    JspException,
    JspTagException,
    SkipPageException,
    ElContext,
    ElContextEvent,
    ElContextListener,
    JspImplicitResolver,
    JspImportResolver,
    JspScopedResolver,
    JspNotFoundResolver,
    ElResolver,
    ElIndex,
    ElListResolver,
    ElArrayResolver,
    ElMapResolver,
    ElBundleResolver,
    ElOptionalResolver,
    ElBeanNameELResolver,
    ElBeanResolver,
    ElStaticFieldResolver,
    ElRecordResolver,
    ElCompositeResolver,
    ElEvaluationListener,
    ElFunctionMapper,
    ElVariableMapper,
    ElManager,
    ElProcessor,
    ElStandardContext,
    ElFunctions,
    ElLocalBeans,
    ElFactory,
    ElFactoryImpl,
    ElLiteral,
    ElValueImpl,
    ElMethodImpl,
    ElNode,
    ElParser,
    ElEval,
    ElExpression,
    ElMethodExpression,
    ElValueExpression,
    ElException,
    ElMethodNotFoundException,
    ElPropertyNotFoundException,
    ElPropertyNotWritableException,
    ElValueReference,
    ElMethodInfo,
    ElMethodReference,
    ElLambdaExpression,
    ElClass,
    ElTypeConverter,
    ElBeanNameResolver,
    ElImportHandler,
    Unavailable,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Self::DefaultServlet => "unjw/internal/ArchiveDefaultServlet",
            Self::Servlet => "jakarta/servlet/Servlet",
            Self::Initializer => "jakarta/servlet/ServletContainerInitializer",
            Self::Generic => "jakarta/servlet/GenericServlet",
            Self::Http => "jakarta/servlet/http/HttpServlet",
            Self::JspPage => "jakarta/servlet/jsp/JspPage",
            Self::HttpJspPage => "jakarta/servlet/jsp/HttpJspPage",
            Self::JspFactory => "jakarta/servlet/jsp/JspFactory",
            Self::JspEngineInfo => "jakarta/servlet/jsp/JspEngineInfo",
            Self::JspApplicationContext => "jakarta/servlet/jsp/JspApplicationContext",
            Self::PageFactory => "unjw/internal/PageFactory",
            Self::PageEngineInfo => "unjw/internal/PageEngineInfo",
            Self::PageApplication => "unjw/internal/PageApplication",
            Self::JspBase => "unjw/internal/HttpJspBase",
            Self::JspWriter => "jakarta/servlet/jsp/JspWriter",
            Self::PageBody => "unjw/internal/PageBody",
            Self::BodyContent => "jakarta/servlet/jsp/tagext/BodyContent",
            Self::JspTag => "jakarta/servlet/jsp/tagext/JspTag",
            Self::SimpleTag => "jakarta/servlet/jsp/tagext/SimpleTag",
            Self::Tag => "jakarta/servlet/jsp/tagext/Tag",
            Self::IterationTag => "jakarta/servlet/jsp/tagext/IterationTag",
            Self::BodyTag => "jakarta/servlet/jsp/tagext/BodyTag",
            Self::TryCatchFinally => "jakarta/servlet/jsp/tagext/TryCatchFinally",
            Self::DynamicAttributes => "jakarta/servlet/jsp/tagext/DynamicAttributes",
            Self::JspContext => "jakarta/servlet/jsp/JspContext",
            Self::PageContext => "jakarta/servlet/jsp/PageContext",
            Self::TagContext => "unjw/internal/TagContext",
            Self::PageEl => "unjw/internal/PageELContext",
            Self::PageResolver => "unjw/internal/PageResolver",
            Self::PageVariables => "unjw/internal/PageVariables",
            Self::PageFunctions => "unjw/internal/PageFunctions",
            Self::JspFragment => "jakarta/servlet/jsp/tagext/JspFragment",
            Self::TextFragment => "unjw/internal/TextFragment",
            Self::CompiledFragment => "unjw/internal/CompiledFragment",
            Self::SimpleTagSupport => "jakarta/servlet/jsp/tagext/SimpleTagSupport",
            Self::FunctionInfo => "jakarta/servlet/jsp/tagext/FunctionInfo",
            Self::JspIdConsumer => "jakarta/servlet/jsp/tagext/JspIdConsumer",
            Self::PageData => "jakarta/servlet/jsp/tagext/PageData",
            Self::TagAttributeInfo => "jakarta/servlet/jsp/tagext/TagAttributeInfo",
            Self::TagData => "jakarta/servlet/jsp/tagext/TagData",
            Self::TagExtraInfo => "jakarta/servlet/jsp/tagext/TagExtraInfo",
            Self::TagFileInfo => "jakarta/servlet/jsp/tagext/TagFileInfo",
            Self::TagInfo => "jakarta/servlet/jsp/tagext/TagInfo",
            Self::TagLibraryInfo => "jakarta/servlet/jsp/tagext/TagLibraryInfo",
            Self::TagLibraryValidator => "jakarta/servlet/jsp/tagext/TagLibraryValidator",
            Self::TagVariableInfo => "jakarta/servlet/jsp/tagext/TagVariableInfo",
            Self::ValidationMessage => "jakarta/servlet/jsp/tagext/ValidationMessage",
            Self::VariableInfo => "jakarta/servlet/jsp/tagext/VariableInfo",
            Self::TagAdapter => "jakarta/servlet/jsp/tagext/TagAdapter",
            Self::TagSupport => "jakarta/servlet/jsp/tagext/TagSupport",
            Self::BodyTagSupport => "jakarta/servlet/jsp/tagext/BodyTagSupport",
            Self::PageWriter => "unjw/internal/PageWriter",
            Self::PageIncludeResponse => "unjw/internal/PageIncludeResponse",
            Self::JspErrorData => "jakarta/servlet/jsp/ErrorData",
            Self::Config => "jakarta/servlet/ServletConfig",
            Self::ConfigImpl => "unjw/internal/ArchiveServletConfig",
            Self::Context => "jakarta/servlet/ServletContext",
            Self::JspConfig => "jakarta/servlet/descriptor/JspConfigDescriptor",
            Self::JspConfigImpl => "unjw/internal/ArchiveJspConfigImpl",
            Self::JspGroup => "jakarta/servlet/descriptor/JspPropertyGroupDescriptor",
            Self::JspGroupImpl => "unjw/internal/ArchiveJspGroupImpl",
            Self::Taglib => "jakarta/servlet/descriptor/TaglibDescriptor",
            Self::TaglibImpl => "unjw/internal/ArchiveTaglibImpl",
            Self::ContextImpl => "unjw/internal/ArchiveServletContext",
            Self::RestrictedContext => "unjw/internal/RestrictedServletContext",
            Self::SessionCookieConfig => "jakarta/servlet/SessionCookieConfig",
            Self::SessionCookieConfigImpl => "unjw/internal/ArchiveSessionCookieConfig",
            Self::SessionCookieComparator => "unjw/internal/SessionCookieAttributeComparator",
            Self::SessionTrackingMode => "jakarta/servlet/SessionTrackingMode",
            Self::Registration => "jakarta/servlet/Registration",
            Self::RegistrationDynamic => "jakarta/servlet/Registration$Dynamic",
            Self::ServletRegistration => "jakarta/servlet/ServletRegistration",
            Self::ServletRegistrationDynamic => "jakarta/servlet/ServletRegistration$Dynamic",
            Self::ServletRegistrationImpl => "unjw/internal/ArchiveServletRegistration",
            Self::HttpConstraintElement => "jakarta/servlet/HttpConstraintElement",
            Self::HttpMethodConstraintElement => "jakarta/servlet/HttpMethodConstraintElement",
            Self::ServletSecurityElement => "jakarta/servlet/ServletSecurityElement",
            Self::MultipartConfigElement => "jakarta/servlet/MultipartConfigElement",
            Self::FilterRegistration => "jakarta/servlet/FilterRegistration",
            Self::FilterRegistrationDynamic => "jakarta/servlet/FilterRegistration$Dynamic",
            Self::FilterRegistrationImpl => "unjw/internal/ArchiveFilterRegistration",
            Self::EventListener => "java/util/EventListener",
            Self::ContextListener => "jakarta/servlet/ServletContextListener",
            Self::ContextAttributeListener => "jakarta/servlet/ServletContextAttributeListener",
            Self::ContextEvent => "jakarta/servlet/ServletContextEvent",
            Self::ContextAttributeEvent => "jakarta/servlet/ServletContextAttributeEvent",
            Self::RequestListener => "jakarta/servlet/ServletRequestListener",
            Self::RequestAttributeListener => "jakarta/servlet/ServletRequestAttributeListener",
            Self::RequestEvent => "jakarta/servlet/ServletRequestEvent",
            Self::RequestAttributeEvent => "jakarta/servlet/ServletRequestAttributeEvent",
            Self::Filter => "jakarta/servlet/Filter",
            Self::GenericFilter => "jakarta/servlet/GenericFilter",
            Self::HttpFilter => "jakarta/servlet/http/HttpFilter",
            Self::FilterConfig => "jakarta/servlet/FilterConfig",
            Self::FilterConfigImpl => "unjw/internal/ArchiveFilterConfig",
            Self::FilterChain => "jakarta/servlet/FilterChain",
            Self::FilterChainImpl => "unjw/internal/ArchiveFilterChain",
            Self::Dispatcher => "jakarta/servlet/RequestDispatcher",
            Self::DispatcherImpl => "unjw/internal/ArchiveRequestDispatcher",
            Self::DispatcherType => "jakarta/servlet/DispatcherType",
            Self::Mapping => "jakarta/servlet/http/HttpServletMapping",
            Self::MappingImpl => "unjw/internal/ArchiveServletMapping",
            Self::MappingMatch => "jakarta/servlet/http/MappingMatch",
            Self::SqlResult => "jakarta/servlet/jsp/jstl/sql/Result",
            Self::FormattingLocale => "unjw/internal/JstlFormat",
            Self::SqlSource => "unjw/internal/JstlDataSource",
            Self::SqlResultImpl => "unjw/internal/SqlResult",
            Self::SqlResultSupport => "jakarta/servlet/jsp/jstl/sql/ResultSupport",
            Self::JstlConfig => "jakarta/servlet/jsp/jstl/core/Config",
            Self::JstlLocaleSupport => "jakarta/servlet/jsp/jstl/fmt/LocaleSupport",
            Self::JstlConditional => "jakarta/servlet/jsp/jstl/core/ConditionalTagSupport",
            Self::LoopTag => "jakarta/servlet/jsp/jstl/core/LoopTag",
            Self::SqlExecutionTag => "jakarta/servlet/jsp/jstl/sql/SQLExecutionTag",
            Self::IndexedValueExpression => "jakarta/servlet/jsp/jstl/core/IndexedValueExpression",
            Self::IteratedExpression => "jakarta/servlet/jsp/jstl/core/IteratedExpression",
            Self::IteratedValueExpression => "jakarta/servlet/jsp/jstl/core/IteratedValueExpression",
            Self::JstlPermitted => "jakarta/servlet/jsp/jstl/tlv/PermittedTaglibsTLV",
            Self::JstlScriptFree => "jakarta/servlet/jsp/jstl/tlv/ScriptFreeTLV",
            Self::JstlLoopSupport => "jakarta/servlet/jsp/jstl/core/LoopTagSupport",
            Self::JstlLoopStatus => "jakarta/servlet/jsp/jstl/core/LoopTagSupport$1Status",
            Self::LoopTagStatus => "jakarta/servlet/jsp/jstl/core/LoopTagStatus",
            Self::LoopStatusImpl => "unjw/internal/LoopStatus",
            Self::LocalizationContext => "jakarta/servlet/jsp/jstl/fmt/LocalizationContext",
            Self::Cookie => "jakarta/servlet/http/Cookie",
            Self::CookieViewMap => "unjw/internal/CookieAttributes",
            Self::CookieViewSet => "unjw/internal/CookieAttributeSet",
            Self::CookieViewValues => "unjw/internal/CookieAttributeValues",
            Self::CookieViewIterator => "unjw/internal/CookieAttributeIterator",
            Self::CookieViewEntry => "unjw/internal/CookieAttributeEntry",
            Self::Request => "jakarta/servlet/ServletRequest",
            Self::HttpRequest => "jakarta/servlet/http/HttpServletRequest",
            Self::RequestWrapper => "jakarta/servlet/ServletRequestWrapper",
            Self::HttpRequestWrapper => "jakarta/servlet/http/HttpServletRequestWrapper",
            Self::RequestImpl => "unjw/internal/ArchiveServletRequest",
            Self::PushBuilder => "jakarta/servlet/http/PushBuilder",
            Self::Connection => "jakarta/servlet/ServletConnection",
            Self::ConnectionImpl => "unjw/internal/ArchiveServletConnection",
            Self::PrincipalImpl => "unjw/internal/ArchiveServletPrincipal",
            Self::UpgradeHandler => "jakarta/servlet/http/HttpUpgradeHandler",
            Self::WebConnection => "jakarta/servlet/http/WebConnection",
            Self::WebConnectionImpl => "unjw/internal/ArchiveWebConnection",
            Self::AsyncContext => "jakarta/servlet/AsyncContext",
            Self::AsyncContextImpl => "unjw/internal/ArchiveAsyncContext",
            Self::AsyncListener => "jakarta/servlet/AsyncListener",
            Self::AsyncEvent => "jakarta/servlet/AsyncEvent",
            Self::Part => "jakarta/servlet/http/Part",
            Self::PartImpl => "unjw/internal/ArchiveServletPart",
            Self::PartInput => "unjw/internal/ArchiveServletPartInputStream",
            Self::Session => "jakarta/servlet/http/HttpSession",
            Self::SessionImpl => "unjw/internal/ArchiveHttpSession",
            Self::LegacySessionContext => "jakarta/servlet/http/HttpSessionContext",
            Self::LegacySessionContextImpl => "unjw/internal/EmptyHttpSessionContext",
            Self::SessionAccessor => "jakarta/servlet/http/HttpSession$Accessor",
            Self::SessionAccessorImpl => "unjw/internal/ArchiveHttpSessionAccessor",
            Self::SessionListener => "jakarta/servlet/http/HttpSessionListener",
            Self::SessionAttributeListener => "jakarta/servlet/http/HttpSessionAttributeListener",
            Self::SessionActivationListener => "jakarta/servlet/http/HttpSessionActivationListener",
            Self::SessionBindingListener => "jakarta/servlet/http/HttpSessionBindingListener",
            Self::SessionIdListener => "jakarta/servlet/http/HttpSessionIdListener",
            Self::SessionEvent => "jakarta/servlet/http/HttpSessionEvent",
            Self::SessionBindingEvent => "jakarta/servlet/http/HttpSessionBindingEvent",
            Self::AttributeEntry => "unjw/internal/ServletAttributeEntry",
            Self::Input => "jakarta/servlet/ServletInputStream",
            Self::InputImpl => "unjw/internal/ArchiveServletInputStream",
            Self::ReadListener => "jakarta/servlet/ReadListener",
            Self::Output => "jakarta/servlet/ServletOutputStream",
            Self::OutputImpl => "unjw/internal/ArchiveServletOutputStream",
            Self::WriteListener => "jakarta/servlet/WriteListener",
            Self::Response => "jakarta/servlet/ServletResponse",
            Self::HttpResponse => "jakarta/servlet/http/HttpServletResponse",
            Self::ResponseWrapper => "jakarta/servlet/ServletResponseWrapper",
            Self::HttpResponseWrapper => "jakarta/servlet/http/HttpServletResponseWrapper",
            Self::ResponseImpl => "unjw/internal/ArchiveServletResponse",
            Self::Exception => "jakarta/servlet/ServletException",
            Self::JspException => "jakarta/servlet/jsp/JspException",
            Self::JspTagException => "jakarta/servlet/jsp/JspTagException",
            Self::SkipPageException => "jakarta/servlet/jsp/SkipPageException",
            Self::ElContext => "jakarta/el/ELContext",
            Self::ElContextEvent => "jakarta/el/ELContextEvent",
            Self::ElContextListener => "jakarta/el/ELContextListener",
            Self::JspImplicitResolver => "jakarta/servlet/jsp/el/ImplicitObjectELResolver",
            Self::JspImportResolver => "jakarta/servlet/jsp/el/ImportELResolver",
            Self::JspScopedResolver => "jakarta/servlet/jsp/el/ScopedAttributeELResolver",
            Self::JspNotFoundResolver => "jakarta/servlet/jsp/el/NotFoundELResolver",
            Self::ElResolver => "jakarta/el/ELResolver",
            Self::ElIndex => "unjw/internal/ElIndex",
            Self::ElListResolver => "jakarta/el/ListELResolver",
            Self::ElArrayResolver => "jakarta/el/ArrayELResolver",
            Self::ElMapResolver => "jakarta/el/MapELResolver",
            Self::ElBundleResolver => "jakarta/el/ResourceBundleELResolver",
            Self::ElOptionalResolver => "jakarta/el/OptionalELResolver",
            Self::ElBeanNameELResolver => "jakarta/el/BeanNameELResolver",
            Self::ElBeanResolver => "jakarta/el/BeanELResolver",
            Self::ElStaticFieldResolver => "jakarta/el/StaticFieldELResolver",
            Self::ElRecordResolver => "jakarta/el/RecordELResolver",
            Self::ElCompositeResolver => "jakarta/el/CompositeELResolver",
            Self::ElEvaluationListener => "jakarta/el/EvaluationListener",
            Self::ElFunctionMapper => "jakarta/el/FunctionMapper",
            Self::ElVariableMapper => "jakarta/el/VariableMapper",
            Self::ElManager => "jakarta/el/ELManager",
            Self::ElProcessor => "jakarta/el/ELProcessor",
            Self::ElStandardContext => "jakarta/el/StandardELContext",
            Self::ElFunctions => "unjw/internal/ELFunctions",
            Self::ElLocalBeans => "unjw/internal/ELLocalBeans",
            Self::ElFactory => "jakarta/el/ExpressionFactory",
            Self::ElFactoryImpl => "unjw/internal/ExpressionFactory",
            Self::ElLiteral => "unjw/internal/LiteralValueExpression",
            Self::ElValueImpl => "unjw/internal/DynamicValueExpression",
            Self::ElMethodImpl => "unjw/internal/DynamicMethodExpression",
            Self::ElNode => "unjw/internal/ElNode",
            Self::ElParser => "unjw/internal/ElParser",
            Self::ElEval => "unjw/internal/ElEval",
            Self::ElExpression => "jakarta/el/Expression",
            Self::ElMethodExpression => "jakarta/el/MethodExpression",
            Self::ElValueExpression => "jakarta/el/ValueExpression",
            Self::ElException => "jakarta/el/ELException",
            Self::ElMethodNotFoundException => "jakarta/el/MethodNotFoundException",
            Self::ElPropertyNotFoundException => "jakarta/el/PropertyNotFoundException",
            Self::ElPropertyNotWritableException => "jakarta/el/PropertyNotWritableException",
            Self::ElValueReference => "jakarta/el/ValueReference",
            Self::ElMethodInfo => "jakarta/el/MethodInfo",
            Self::ElMethodReference => "jakarta/el/MethodReference",
            Self::ElLambdaExpression => "jakarta/el/LambdaExpression",
            Self::ElTypeConverter => "jakarta/el/TypeConverter",
            Self::ElBeanNameResolver => "jakarta/el/BeanNameResolver",
            Self::ElImportHandler => "jakarta/el/ImportHandler",
            Self::ElClass => "jakarta/el/ELClass",
            Self::Unavailable => "jakarta/servlet/UnavailableException",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::Servlet,
        Self::Initializer,
        Self::DefaultServlet,
        Self::Generic,
        Self::Http,
        Self::JspPage,
        Self::HttpJspPage,
        Self::JspFactory,
        Self::JspEngineInfo,
        Self::JspApplicationContext,
        Self::PageFactory,
        Self::PageEngineInfo,
        Self::PageApplication,
        Self::JspBase,
        Self::JspWriter,
        Self::BodyContent,
        Self::PageBody,
        Self::JspTag,
        Self::SimpleTag,
        Self::Tag,
        Self::IterationTag,
        Self::BodyTag,
        Self::TryCatchFinally,
        Self::DynamicAttributes,
        Self::JspContext,
        Self::PageContext,
        Self::TagContext,
        Self::PageEl,
        Self::PageResolver,
        Self::PageVariables,
        Self::PageFunctions,
        Self::JspFragment,
        Self::TextFragment,
        Self::CompiledFragment,
        Self::SimpleTagSupport,
        Self::FunctionInfo,
        Self::JspIdConsumer,
        Self::PageData,
        Self::TagAttributeInfo,
        Self::TagData,
        Self::TagExtraInfo,
        Self::TagFileInfo,
        Self::TagInfo,
        Self::TagLibraryInfo,
        Self::TagLibraryValidator,
        Self::TagVariableInfo,
        Self::ValidationMessage,
        Self::VariableInfo,
        Self::TagAdapter,
        Self::TagSupport,
        Self::BodyTagSupport,
        Self::PageWriter,
        Self::PageIncludeResponse,
        Self::JspErrorData,
        Self::Config,
        Self::ConfigImpl,
        Self::Context,
        Self::JspConfig,
        Self::JspConfigImpl,
        Self::JspGroup,
        Self::JspGroupImpl,
        Self::Taglib,
        Self::TaglibImpl,
        Self::ContextImpl,
        Self::RestrictedContext,
        Self::SessionCookieConfig,
        Self::SessionCookieConfigImpl,
        Self::SessionCookieComparator,
        Self::SessionTrackingMode,
        Self::Registration,
        Self::RegistrationDynamic,
        Self::ServletRegistration,
        Self::ServletRegistrationDynamic,
        Self::ServletRegistrationImpl,
        Self::HttpConstraintElement,
        Self::HttpMethodConstraintElement,
        Self::ServletSecurityElement,
        Self::MultipartConfigElement,
        Self::FilterRegistration,
        Self::FilterRegistrationDynamic,
        Self::FilterRegistrationImpl,
        Self::EventListener,
        Self::ContextListener,
        Self::ContextAttributeListener,
        Self::ContextEvent,
        Self::ContextAttributeEvent,
        Self::RequestListener,
        Self::RequestAttributeListener,
        Self::RequestEvent,
        Self::RequestAttributeEvent,
        Self::Filter,
        Self::GenericFilter,
        Self::HttpFilter,
        Self::FilterConfig,
        Self::FilterConfigImpl,
        Self::FilterChain,
        Self::FilterChainImpl,
        Self::Dispatcher,
        Self::DispatcherImpl,
        Self::DispatcherType,
        Self::Mapping,
        Self::MappingImpl,
        Self::MappingMatch,
        Self::SqlResult,
        Self::FormattingLocale,
        Self::SqlSource,
        Self::SqlResultImpl,
        Self::SqlResultSupport,
        Self::JstlConfig,
        Self::JstlLocaleSupport,
        Self::JstlConditional,
        Self::LoopTag,
        Self::SqlExecutionTag,
        Self::IndexedValueExpression,
        Self::IteratedExpression,
        Self::IteratedValueExpression,
        Self::JstlPermitted,
        Self::JstlScriptFree,
        Self::JstlLoopSupport,
        Self::JstlLoopStatus,
        Self::LoopTagStatus,
        Self::LoopStatusImpl,
        Self::LocalizationContext,
        Self::Cookie,
        Self::CookieViewMap,
        Self::CookieViewSet,
        Self::CookieViewValues,
        Self::CookieViewIterator,
        Self::CookieViewEntry,
        Self::Request,
        Self::HttpRequest,
        Self::RequestWrapper,
        Self::HttpRequestWrapper,
        Self::RequestImpl,
        Self::PushBuilder,
        Self::Connection,
        Self::ConnectionImpl,
        Self::PrincipalImpl,
        Self::UpgradeHandler,
        Self::WebConnection,
        Self::WebConnectionImpl,
        Self::AsyncContext,
        Self::AsyncContextImpl,
        Self::AsyncListener,
        Self::AsyncEvent,
        Self::Part,
        Self::PartImpl,
        Self::PartInput,
        Self::Session,
        Self::SessionImpl,
        Self::LegacySessionContext,
        Self::LegacySessionContextImpl,
        Self::SessionAccessor,
        Self::SessionAccessorImpl,
        Self::SessionListener,
        Self::SessionAttributeListener,
        Self::SessionBindingListener,
        Self::SessionActivationListener,
        Self::SessionIdListener,
        Self::SessionEvent,
        Self::SessionBindingEvent,
        Self::AttributeEntry,
        Self::Input,
        Self::InputImpl,
        Self::ReadListener,
        Self::Output,
        Self::OutputImpl,
        Self::WriteListener,
        Self::Response,
        Self::HttpResponse,
        Self::ResponseWrapper,
        Self::HttpResponseWrapper,
        Self::ResponseImpl,
        Self::Exception,
        Self::JspException,
        Self::JspTagException,
        Self::SkipPageException,
        Self::ElContext,
        Self::ElContextEvent,
        Self::ElContextListener,
        Self::JspImplicitResolver,
        Self::JspImportResolver,
        Self::JspScopedResolver,
        Self::JspNotFoundResolver,
        Self::ElResolver,
        Self::ElIndex,
        Self::ElListResolver,
        Self::ElArrayResolver,
        Self::ElMapResolver,
        Self::ElBundleResolver,
        Self::ElOptionalResolver,
        Self::ElBeanNameELResolver,
        Self::ElBeanResolver,
        Self::ElStaticFieldResolver,
        Self::ElRecordResolver,
        Self::ElCompositeResolver,
        Self::ElEvaluationListener,
        Self::ElFunctionMapper,
        Self::ElVariableMapper,
        Self::ElManager,
        Self::ElProcessor,
        Self::ElStandardContext,
        Self::ElFunctions,
        Self::ElLocalBeans,
        Self::ElFactory,
        Self::ElFactoryImpl,
        Self::ElLiteral,
        Self::ElValueImpl,
        Self::ElMethodImpl,
        Self::ElNode,
        Self::ElParser,
        Self::ElEval,
        Self::ElExpression,
        Self::ElMethodExpression,
        Self::ElValueExpression,
        Self::ElException,
        Self::ElMethodNotFoundException,
        Self::ElPropertyNotFoundException,
        Self::ElPropertyNotWritableException,
        Self::ElValueReference,
        Self::ElMethodInfo,
        Self::ElMethodReference,
        Self::ElLambdaExpression,
        Self::ElClass,
        Self::ElTypeConverter,
        Self::ElBeanNameResolver,
        Self::ElImportHandler,
        Self::Unavailable,
    ];

    pub fn parent(self) -> Builtin {
        match self {
            Self::HttpMethodConstraintElement | Self::ServletSecurityElement => {
                Builtin::Servlet(Self::HttpConstraintElement)
            }
            Self::Http => Builtin::Servlet(Self::Generic),
            Self::PageFactory => Builtin::Servlet(Self::JspFactory),
            Self::PageEngineInfo => Builtin::Servlet(Self::JspEngineInfo),
            Self::JspBase => Builtin::Servlet(Self::Http),
            Self::PageContext => Builtin::Servlet(Self::JspContext),
            Self::TagContext => Builtin::Servlet(Self::PageContext),
            Self::PageEl | Self::ElStandardContext => Builtin::Servlet(Self::ElContext),
            Self::ElLocalBeans => Builtin::Servlet(Self::ElBeanNameResolver),
            Self::PageResolver | Self::JspImplicitResolver | Self::JspImportResolver | Self::JspScopedResolver | Self::JspNotFoundResolver => Builtin::Servlet(Self::ElResolver),
            Self::PageVariables => Builtin::Servlet(Self::ElVariableMapper),
            Self::PageFunctions | Self::ElFunctions => Builtin::Servlet(Self::ElFunctionMapper),
            Self::TextFragment | Self::CompiledFragment => Builtin::Servlet(Self::JspFragment),
            Self::JstlPermitted | Self::JstlScriptFree => Builtin::Servlet(Self::TagLibraryValidator),
            Self::JstlLoopSupport | Self::JstlConditional | Self::BodyTagSupport => Builtin::Servlet(Self::TagSupport),
            Self::JspWriter => Builtin::Writer(super::writers::Class::Writer),
            Self::PageBody => Builtin::Servlet(Self::BodyContent),
            Self::PageWriter | Self::BodyContent => Builtin::Servlet(Self::JspWriter),
            Self::PageIncludeResponse => Builtin::Servlet(Self::HttpResponseWrapper),
            Self::HttpFilter => Builtin::Servlet(Self::GenericFilter),
            Self::Input | Self::PartInput => Builtin::InputStream,
            Self::InputImpl => Builtin::Servlet(Self::Input),
            Self::Output => Builtin::OutputStream,
            Self::OutputImpl => Builtin::Servlet(Self::Output),
            Self::HttpRequestWrapper => Builtin::Servlet(Self::RequestWrapper),
            Self::HttpResponseWrapper => Builtin::Servlet(Self::ResponseWrapper),
            Self::ElFactoryImpl => Builtin::Servlet(Self::ElFactory),
            Self::IndexedValueExpression | Self::IteratedValueExpression | Self::ElLiteral | Self::ElValueImpl => Builtin::Servlet(Self::ElValueExpression),
            Self::ElMethodImpl => Builtin::Servlet(Self::ElMethodExpression),
            Self::ElMethodExpression | Self::ElValueExpression => Builtin::Servlet(Self::ElExpression),
            Self::ElTypeConverter | Self::ElArrayResolver | Self::ElListResolver | Self::ElMapResolver | Self::ElBundleResolver | Self::ElBeanNameELResolver | Self::ElBeanResolver | Self::ElStaticFieldResolver | Self::ElRecordResolver | Self::ElOptionalResolver | Self::ElCompositeResolver => Builtin::Servlet(Self::ElResolver),
            Self::ElException => Builtin::RuntimeException,
            Self::ElMethodNotFoundException
            | Self::ElPropertyNotFoundException
            | Self::ElPropertyNotWritableException => Builtin::Servlet(Self::ElException),
            Self::Exception | Self::JspException => Builtin::Exception,
            Self::JspTagException | Self::SkipPageException => Builtin::Servlet(Self::JspException),
            Self::Unavailable => Builtin::Servlet(Self::Exception),
            Self::DispatcherType | Self::MappingMatch | Self::SessionTrackingMode => Builtin::Enum,
            Self::ElContextEvent | Self::ContextEvent | Self::RequestEvent | Self::SessionEvent => EVENT_OBJECT,
            Self::ContextAttributeEvent => Builtin::Servlet(Self::ContextEvent),
            Self::RequestAttributeEvent => Builtin::Servlet(Self::RequestEvent),
            Self::SessionBindingEvent => Builtin::Servlet(Self::SessionEvent),
            Self::CookieViewMap => Builtin::Collections(super::collections::Class::AbstractMap),
            Self::CookieViewSet => Builtin::Collections(super::collections::Class::AbstractSet),
            Self::CookieViewValues => {
                Builtin::Collections(super::collections::Class::AbstractCollection)
            }
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        use Class::*;
        match self {
            ElExpression | ElValueReference => &[Builtin::Serializable],
            DefaultServlet | JspPage => &[Builtin::Servlet(Servlet)],
            HttpJspPage => &[Builtin::Servlet(JspPage)],
            PageApplication => &[Builtin::Servlet(JspApplicationContext)],
            JspBase => &[Builtin::Servlet(HttpJspPage)],
            TagData => &[Builtin::Cloneable],
            SimpleTag | Tag => &[Builtin::Servlet(JspTag)],
            SimpleTagSupport => &[Builtin::Servlet(SimpleTag)],
            TagAdapter | IterationTag => &[Builtin::Servlet(Tag)],
            BodyTag => &[Builtin::Servlet(IterationTag)],
            LoopTag => &[Builtin::Servlet(Tag)],
            TagSupport => &[Builtin::Servlet(IterationTag), Builtin::Serializable],
            BodyTagSupport => &[Builtin::Servlet(BodyTag)],
            Generic => &[
                Builtin::Servlet(Servlet),
                Builtin::Servlet(Config),
                Builtin::Serializable,
            ],
            ConfigImpl => &[Builtin::Servlet(Config)],
            JspConfigImpl => &[Builtin::Servlet(JspConfig)],
            JspGroupImpl => &[Builtin::Servlet(JspGroup)],
            TaglibImpl => &[Builtin::Servlet(Taglib)],
            ContextImpl | RestrictedContext => &[Builtin::Servlet(Context)],
            SessionCookieConfigImpl => &[Builtin::Servlet(SessionCookieConfig)],
            SessionCookieComparator => &[session_cookie::COMPARATOR_INTERFACE],
            RegistrationDynamic | ServletRegistration | FilterRegistration => {
                &[Builtin::Servlet(Registration)]
            }
            ServletRegistrationDynamic => &[
                Builtin::Servlet(ServletRegistration),
                Builtin::Servlet(RegistrationDynamic),
            ],
            FilterRegistrationDynamic => &[
                Builtin::Servlet(FilterRegistration),
                Builtin::Servlet(RegistrationDynamic),
            ],
            ServletRegistrationImpl => &[Builtin::Servlet(ServletRegistrationDynamic)],
            FilterRegistrationImpl => &[Builtin::Servlet(FilterRegistrationDynamic)],
            ContextListener
            | ContextAttributeListener
            | RequestListener
            | RequestAttributeListener
            | AsyncListener
            | SessionListener
            | SessionAttributeListener
            | SessionBindingListener
            | SessionActivationListener
            | ElContextListener
            | SessionIdListener => &[Builtin::Servlet(EventListener)],
            GenericFilter => &[
                Builtin::Servlet(Filter),
                Builtin::Servlet(FilterConfig),
                Builtin::Serializable,
            ],
            FilterConfigImpl => &[Builtin::Servlet(FilterConfig)],
            FilterChainImpl => &[Builtin::Servlet(FilterChain)],
            DispatcherImpl => &[Builtin::Servlet(Dispatcher)],
            MappingImpl => &[Builtin::Servlet(Mapping)],
            SqlSource => &*sql_source::INTERFACES,
            SqlResultImpl => &[Builtin::Servlet(SqlResult)],
            JstlLoopSupport => &[Builtin::Servlet(LoopTag), Builtin::Servlet(IterationTag), Builtin::Servlet(TryCatchFinally)],
            JstlLoopStatus | LoopStatusImpl => &[Builtin::Servlet(LoopTagStatus)],
            Cookie => &[Builtin::Serializable, Builtin::Cloneable],
            CookieViewIterator => &[Builtin::Collections(super::collections::Class::Iterator)],
            CookieViewEntry => &[Builtin::Collections(super::collections::Class::MapEntry)],
            HttpRequest => &[Builtin::Servlet(Request)],
            RequestWrapper => &[Builtin::Servlet(Request)],
            RequestImpl | HttpRequestWrapper => &[Builtin::Servlet(HttpRequest)],
            ConnectionImpl => &[Builtin::Servlet(Connection)],
            PrincipalImpl => &[Builtin::Crypto(super::crypto::Class::Principal)],
            WebConnection => &[Builtin::AutoCloseable],
            WebConnectionImpl => &[Builtin::Servlet(WebConnection)],
            AsyncContextImpl => &[Builtin::Servlet(AsyncContext)],
            PartImpl => &[Builtin::Servlet(Part)],
            SessionImpl => &[Builtin::Servlet(Session)],
            LegacySessionContextImpl => &[Builtin::Servlet(LegacySessionContext)],
            SessionAccessorImpl => &[Builtin::Servlet(SessionAccessor)],
            HttpResponse => &[Builtin::Servlet(Response)],
            ResponseWrapper => &[Builtin::Servlet(Response)],
            ResponseImpl | HttpResponseWrapper => &[Builtin::Servlet(HttpResponse)],
            _ => &[],
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Servlet
            | Self::Initializer
            | Self::Config
            | Self::Context
            | Self::Registration
            | Self::RegistrationDynamic
            | Self::ServletRegistration
            | Self::ServletRegistrationDynamic
            | Self::FilterRegistration
            | Self::FilterRegistrationDynamic
            | Self::ElContextListener
            | Self::EventListener
            | Self::ContextListener
            | Self::ContextAttributeListener
            | Self::RequestListener
            | Self::RequestAttributeListener
            | Self::Filter
            | Self::FilterConfig
            | Self::FilterChain
            | Self::Dispatcher
            | Self::Mapping
            | Self::Request
            | Self::HttpRequest
            | Self::JspApplicationContext
            | Self::JspPage
            | Self::HttpJspPage
            | Self::JspIdConsumer
            | Self::JspTag
            | Self::SimpleTag
            | Self::Tag
            | Self::IterationTag
            | Self::BodyTag
            | Self::TryCatchFinally
            | Self::DynamicAttributes
            | Self::JspConfig
            | Self::JspGroup
            | Self::Taglib
            | Self::PushBuilder
            | Self::Connection
            | Self::UpgradeHandler
            | Self::WebConnection
            | Self::AsyncContext
            | Self::AsyncListener
            | Self::Part
            | Self::Session
            | Self::LegacySessionContext
            | Self::SessionAccessor
            | Self::SessionCookieConfig
            | Self::SessionListener
            | Self::SessionAttributeListener
            | Self::SessionBindingListener
            | Self::SessionActivationListener
            | Self::SessionIdListener
            | Self::Response
            | Self::HttpResponse => PUBLIC | ABSTRACT | INTERFACE,
            Self::LoopTag | Self::SqlExecutionTag | Self::SqlResult | Self::LoopTagStatus | Self::WriteListener | Self::ReadListener => PUBLIC | ABSTRACT | INTERFACE,
            Self::IteratedExpression | Self::IndexedValueExpression | Self::IteratedValueExpression => PUBLIC | FINAL,
            Self::JstlLoopSupport | Self::JstlConditional
            | Self::ElContext
            | Self::ElResolver
            | Self::ElEvaluationListener
            | Self::ElFunctionMapper
            | Self::ElVariableMapper
            | Self::ElFactory
            | Self::ElExpression
            | Self::ElMethodExpression
            | Self::ElTypeConverter
            | Self::ElBeanNameResolver
            | Self::ElValueExpression => PUBLIC | ABSTRACT,
            Self::Generic
            | Self::Http
            | Self::PageData
            | Self::TagLibraryInfo
            | Self::TagExtraInfo
            | Self::TagLibraryValidator
            | Self::JspFactory
            | Self::JspEngineInfo
            | Self::JspBase
            | Self::JspWriter
            | Self::BodyContent
            | Self::JspContext
            | Self::PageContext
            | Self::JspFragment
            | Self::CompiledFragment
            | Self::GenericFilter
            | Self::HttpFilter
            | Self::Input
            | Self::Output => PUBLIC | ABSTRACT,
            Self::FormattingLocale
            | Self::JspErrorData
            | Self::PageWriter
            | Self::PageBody
            | Self::PageFactory
            | Self::PageEngineInfo
            | Self::ElFunctions
            | Self::ElLocalBeans
            | Self::ElFactoryImpl
            | Self::ElLiteral
            | Self::ElValueImpl
            | Self::ElMethodImpl
            | Self::ElNode
            | Self::ElParser
            | Self::ElEval
            | Self::PageApplication
            | Self::TagContext
            | Self::PageEl
            | Self::PageResolver
            | Self::PageVariables
            | Self::PageFunctions
            | Self::TextFragment
            | Self::PageIncludeResponse
            | Self::SqlSource
            | Self::SqlResultImpl
            | Self::JstlLoopStatus
            | Self::LoopStatusImpl
            | Self::DefaultServlet
            | Self::RequestImpl
            | Self::ConnectionImpl
            | Self::PrincipalImpl
            | Self::WebConnectionImpl
            | Self::AsyncContextImpl
            | Self::PartImpl
            | Self::PartInput
            | Self::SessionImpl
            | Self::LegacySessionContextImpl
            | Self::SessionAccessorImpl
            | Self::AttributeEntry
            | Self::ResponseImpl
            | Self::ConfigImpl
            | Self::JspConfigImpl
            | Self::JspGroupImpl
            | Self::TaglibImpl
            | Self::ContextImpl
            | Self::RestrictedContext
            | Self::SessionCookieConfigImpl
            | Self::SessionCookieComparator
            | Self::ServletRegistrationImpl
            | Self::FilterRegistrationImpl
            | Self::InputImpl
            | Self::OutputImpl
            | Self::FilterConfigImpl
            | Self::FilterChainImpl
            | Self::DispatcherImpl
            | Self::MappingImpl => PUBLIC | FINAL,
            Self::DispatcherType | Self::MappingMatch | Self::SessionTrackingMode => {
                PUBLIC | FINAL | ENUM
            }
            _ => PUBLIC,
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Generic | Self::GenericFilter | Self::RequestWrapper | Self::ResponseWrapper => {
                &[PAYLOAD]
            }
            Self::ConfigImpl | Self::FilterConfigImpl => &[PAYLOAD; 3],
            Self::JspConfigImpl | Self::TaglibImpl => &[PAYLOAD; 2],
            Self::JspGroupImpl => &[PAYLOAD; 13],
            Self::ContextImpl => &[
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD, // JSP configuration
            ],
            Self::RestrictedContext => &[PAYLOAD],
            Self::SessionCookieConfigImpl => session_cookie::FIELDS,
            Self::ServletRegistrationImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I64, // unavailable until, in milliseconds
            ],
            Self::FilterRegistrationImpl => {
                &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]
            }
            Self::HttpConstraintElement => &[PAYLOAD; 3],
            Self::HttpMethodConstraintElement | Self::ServletSecurityElement => &[PAYLOAD],
            Self::MultipartConfigElement => &[PAYLOAD, ValType::I64, ValType::I64, ValType::I32],
            Self::RequestEvent => &[PAYLOAD],
            Self::AsyncEvent => &[PAYLOAD; 4],
            Self::RequestAttributeEvent
            | Self::ContextAttributeEvent
            | Self::SessionBindingEvent => &[PAYLOAD; 2],
            Self::FilterChainImpl => &[ValType::I64, ValType::I32, PAYLOAD],
            Self::DispatcherImpl => &[PAYLOAD, ValType::I32],
            Self::MappingImpl => &[PAYLOAD; 4],
            Self::JspWriter => &[ValType::I32, ValType::I32],
            Self::BodyContent => &[PAYLOAD],
            Self::PageBody => &[PAYLOAD, ValType::I32],
            Self::SimpleTagSupport => &[PAYLOAD; 3],
            Self::FunctionInfo | Self::TagFileInfo => &[PAYLOAD; 3],
            Self::TagData | Self::TagExtraInfo | Self::TagLibraryValidator => &[PAYLOAD],
            Self::TagLibraryInfo => &[PAYLOAD; 10],
            Self::TagAttributeInfo => &[
                PAYLOAD, ValType::I32, PAYLOAD, ValType::I32, ValType::I32,
                PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD,
            ],
            Self::TagInfo => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32,
            ],
            Self::ValidationMessage => &[PAYLOAD; 2],
            Self::VariableInfo => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::TagVariableInfo => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::TagAdapter => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::JstlLoopSupport => &[
                ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32, ValType::I32,
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                ValType::I32, ValType::I32, ValType::I32, PAYLOAD,
            ],
            Self::JstlLoopStatus => &[PAYLOAD],
            Self::JstlPermitted => &[ValType::I32],
            Self::JstlScriptFree => &[ValType::I32; 4],
            Self::JstlConditional => &[ValType::I32, PAYLOAD, ValType::I32],
            Self::IndexedValueExpression => &[PAYLOAD; 2],
            Self::IteratedValueExpression => &[PAYLOAD, ValType::I32],
            Self::IteratedExpression => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            Self::TagSupport => &[PAYLOAD; 4],
            Self::PageApplication => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            Self::ElLiteral => &[PAYLOAD; 3],
            Self::ElProcessor => &[PAYLOAD; 2],
            Self::ElValueImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Self::ElMethodImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::ElNode => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::ElParser => &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::TagContext => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            Self::PageEl => &[PAYLOAD; 4],
            Self::PageResolver => &[PAYLOAD; 10],
            Self::PageVariables => &[PAYLOAD],
            Self::PageFunctions => &[],
            Self::TextFragment => &[PAYLOAD; 2],
            Self::CompiledFragment => &[PAYLOAD],
            Self::BodyTagSupport => &[PAYLOAD],
            Self::PageWriter => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::PageIncludeResponse => &[PAYLOAD],
            Self::JspErrorData => &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            // begin, end, step, current, index, count, first and last
            Self::LoopStatusImpl => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                ValType::I32, ValType::I32, ValType::I32, ValType::I32,
            ],
            Self::SqlSource => &[PAYLOAD; 4],
            Self::SqlResultImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::ElContext => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::ElImportHandler => &[PAYLOAD; 4],
            Self::ElStandardContext => &[PAYLOAD; 6],
            Self::ElManager | Self::ElFunctions | Self::ElLocalBeans => &[PAYLOAD],
            Self::ElArrayResolver | Self::ElListResolver | Self::ElMapResolver | Self::ElBeanResolver => &[ValType::I32],
            Self::ElCompositeResolver => &[PAYLOAD],
            Self::ElClass | Self::ElBeanNameELResolver => &[PAYLOAD],
            Self::ElMethodInfo => &[PAYLOAD; 3],
            Self::ElMethodReference | Self::ElLambdaExpression => &[PAYLOAD; 4],
            Self::ElValueReference | Self::LocalizationContext => &[PAYLOAD; 2],
            Self::Cookie => &[PAYLOAD; 3],
            Self::CookieViewMap => &[PAYLOAD],
            Self::CookieViewSet | Self::CookieViewValues => &[PAYLOAD, ValType::I32],
            Self::CookieViewIterator => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::CookieViewEntry => &[PAYLOAD; 3],
            Self::DefaultServlet | Self::InputImpl | Self::OutputImpl => &[ValType::I64],
            Self::RequestImpl => &[
                ValType::I64,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32, // Initial HTTP verb, zero for ordinary dispatch.
            ],
            Self::WebConnectionImpl => &[ValType::I64, PAYLOAD, PAYLOAD],
            Self::ConnectionImpl => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::PrincipalImpl => &[PAYLOAD],
            Self::AsyncContextImpl => &[
                ValType::I64,
                ValType::I64,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            Self::PartImpl => &[ValType::I64, ValType::I32],
            Self::PartInput => &[ValType::I64, ValType::I32, ValType::I64],
            Self::SessionImpl => &[ValType::I64, PAYLOAD, PAYLOAD, PAYLOAD],
            Self::SessionAccessorImpl => &[ValType::I64, PAYLOAD],
            Self::ResponseImpl => &[ValType::I64, PAYLOAD],
            Self::AttributeEntry => &[PAYLOAD; 3],
            Self::Unavailable => &[ValType::I32, PAYLOAD],
            _ => &[],
        }
    }

    fn wrapped_api(self) -> Option<Self> {
        Some(match self {
            Self::RestrictedContext => Self::Context,
            Self::RequestWrapper => Self::Request,
            Self::HttpRequestWrapper => Self::HttpRequest,
            Self::ResponseWrapper => Self::Response,
            Self::HttpResponseWrapper => Self::HttpResponse,
            _ => return None,
        })
    }
}

pub(super) const INIT: &str = "(Ljakarta/servlet/ServletConfig;)V";
const FILTER_CONFIG: &str = "()Ljakarta/servlet/FilterConfig;";
const HTTP_FILTER: &str = "(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;Ljakarta/servlet/FilterChain;)V";
const FILTER_INIT: &str = "(Ljakarta/servlet/FilterConfig;)V";
const FILTER: &str = "(Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljakarta/servlet/FilterChain;)V";
pub(super) const SERVICE: &str =
    "(Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;)V";
const HTTP_SERVICE: &str =
    "(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;)V";
const GET_STRING: &str = "()Ljava/lang/String;";
const QUERY_STRING: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const SET_STRING: &str = "(Ljava/lang/String;)V";
const LOG_THROWABLE: &str = "(Ljava/lang/String;Ljava/lang/Throwable;)V";
const SET_HEADER: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
const CONFIG: &str = "()Ljakarta/servlet/ServletConfig;";
const CONTEXT: &str = "()Ljakarta/servlet/ServletContext;";
const REQUEST_CONTEXT_FIELD: u32 = 3;
const CONTEXT_EVENT: &str = "(Ljakarta/servlet/ServletContextEvent;)V";
const CONTEXT_ATTRIBUTE_EVENT: &str = "(Ljakarta/servlet/ServletContextAttributeEvent;)V";
const REQUEST_EVENT: &str = "(Ljakarta/servlet/ServletRequestEvent;)V";
const REQUEST_ATTRIBUTE_EVENT: &str = "(Ljakarta/servlet/ServletRequestAttributeEvent;)V";
const SESSION_EVENT: &str = "(Ljakarta/servlet/http/HttpSessionEvent;)V";
const SESSION_BINDING_EVENT: &str = "(Ljakarta/servlet/http/HttpSessionBindingEvent;)V";
const SESSION_ID_CHANGED: &str = "(Ljakarta/servlet/http/HttpSessionEvent;Ljava/lang/String;)V";
const SESSION_ACCESSOR: &str = "()Ljakarta/servlet/http/HttpSession$Accessor;";
const SESSION_CONSUMER: &str = "(Ljava/util/function/Consumer;)V";
const SET_REQUEST: &str = "(Ljakarta/servlet/ServletRequest;)V";
const SET_RESPONSE: &str = "(Ljakarta/servlet/ServletResponse;)V";
const DISPATCHER: &str = "(Ljava/lang/String;)Ljakarta/servlet/RequestDispatcher;";

#[derive(Clone, Copy)]
enum Op {
    PageOutput,
    BodyOutput,
    TagAncestor,
    PageFactoryCall,
    TagInfoCall,
    TagAttributeCall,
    TagLibraryCall,
    JstlConfig,
    JstlConditional,
    JstlLocale,
    JstlExpression,
    JstlPermitted,
    JstlScriptFree,
    JstlLoop,
    TagDataCall,
    TagContextCall,
    PageElCall,
    RenderTextFragment,
    RenderFragment,
    AdaptTag,
    ClassicTag,
    PageInclude,
    EscapeXml,
    JstlFunction(bool),
    WriteOut,
    FormatMessage,
    FormatLocale(bool),
    SqlControl(sql_control::Method),
    DataSource(sql_source::Method),
    ReadRows,
    ResultSupport(bool),
    Abstract,
    Noop,
    Null,
    EmptyString,
    EmptyEnumeration,
    LegacySessionContext,
    LegacyLog,
    Super(Class),
    DescriptorList(u32),
    LookupContext,
    VirtualServerName,
    SensitiveHeader,
    Init(Class),
    UnavailableInit {
        message: u32,
        seconds: Option<u32>,
        servlet: Option<u32>,
    },
    UnavailableServlet,
    Permanent,
    UnavailableSeconds,
    HttpFilterDispatch,
    PassFilter,
    GetConfig,
    ConfigName,
    StoreFields { start: u32, count: u32 },
    El(el::Operation),
    ElStandard(Class),
    ElResolverMethod(el::Resolver),
    ElMetadata { reference: bool, hash: bool },
    LocalizationInit { explicit_locale: bool },
    Field(u32),
    Number(i32),
    ContextLoader,
    ContextResource(resources::Operation),
    ContextSettings(context_settings::Method),
    ContextLog(bool),
    RestrictedContext,
    ServletLog(bool),
    SessionCookie(session_cookie::Method),
    SessionTracking(session_tracking::Method),
    AddListener(listeners::Source),
    CreateComponent(Class),
    Registration(registration::Method),
    EventConstructor,
    ContinueFilter,
    Dispatch(dispatch::Operation),
    SetWrapped,
    GetWrapped,
    IsWrapperFor(bool),
    Delegate(Class),
    ConfigDelegate(Class),
    ConfigParameterNames,
    Cookies(cookies::Operation),
    CookieAttributes(cookie_attributes::Operation),
    Attribute(attributes::Operation),
    Session(sessions::Operation),
    Service,
    StaticService,
    HttpService,
    PageHook(&'static str),
    PageService,
    PageError(page_error::Action),
    ShortErrorData,
    LastModified,
    Head,
    MethodNotAllowed,
    Options,
    TraceDisabled,
    Text(i32, bool),
    RestResponseMedia,
    RestEvents,
    RestConverter,
    RestReadEntity,
    RestWriteResponse,
    RestEncodedPath,
    RestResourceIndex,
    GetInput(bool),
    Parameters(parameters::Method),
    Constraint(constraints::Method),
    Multipart(multipart::Method),
    ReadBody {
        array: bool,
        range: bool,
        fill: bool,
    },
    ReadAll(bool),
    BodyState(i32),
    BodyReady,
    RequestHeader(request_headers::Method),
    RequestIdentity(request_identity::Method),
    Authentication(authentication::Method),
    ProgramAuthentication(program_authentication::Method),
    ContentLength(bool),
    RequestOrigin(request_origin::Method),
    PathTranslated,
    RequestTrailers(trailers::Operation),
    ResponseLocale(response_locale::Method),
    ResponseTrailers(response_trailers::Method),
    ReadByteBuffer,
    ReadLine,
    ReadListener,
    Async(asynchronous::Operation),
    Upgrade(upgrade::Operation),
    GetWriter,
    GetOutputStream,
    ResponseOutput(i32),
    OutputStream(output::Method),
    Status(bool),
    SendError(bool),
    IsCommitted,
    Header(i32),
    ResponseHeader(response_headers::Method),
    Redirect,
    RedirectDefault {
        status: bool,
        clear: bool,
    },
    Flush,
}

#[derive(Clone, Copy)]
pub(super) struct Method {
    operation: Op,
    pub flags: u16,
}

use Class::*;
use asynchronous::EVENT as ASYNC_EVENT;
use conditional::GET_LAST_MODIFIED;
use initializers::ON_STARTUP;
use request_reader::GET_READER;
use upgrade::{INIT as UPGRADE_INIT, INPUT as WEB_INPUT, OUTPUT as WEB_OUTPUT, UPGRADE};

impl Method {
    runtime_methods! {
        class, name, descriptor => Op;
            (SqlSource, "close", "(Ljava/sql/Connection;)V") => Op::SqlControl(sql_control::Method::Close),
            (SqlSource, "rollback", "(Ljava/sql/Connection;I)V") => Op::SqlControl(sql_control::Method::Restore(true)),
            (SqlSource, "restore", "(Ljava/sql/Connection;I)V") => Op::SqlControl(sql_control::Method::Restore(false)),
            (SqlSource, "commit", "(Ljava/sql/Connection;)V") => Op::SqlControl(sql_control::Method::Commit),
            (SqlSource, "begin", "(Ljava/sql/Connection;I)I") => Op::SqlControl(sql_control::Method::Begin),
            (SqlSource, "openTransaction", "(Ljavax/sql/DataSource;)Ljava/sql/Connection;") => Op::SqlControl(sql_control::Method::Open(true)),
            (SqlSource, "open", "(Ljavax/sql/DataSource;)Ljava/sql/Connection;") => Op::SqlControl(sql_control::Method::Open(false)),
            (FormattingLocale, "formatMessage", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;") => Op::FormatMessage,
            (FormattingLocale, "length", "(Ljava/lang/Object;Ljava/lang/String;)I") => Op::JstlFunction(false),
            (FormattingLocale, "join", "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;") => Op::JstlFunction(true),
            (FormattingLocale, "escapeXml", "(Ljava/lang/String;Z)Ljava/lang/String;") => Op::EscapeXml,
            (FormattingLocale, "writeOut", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/String;Z)V") => Op::WriteOut,
            (FormattingLocale, "numberLocale", "(Ljava/util/Locale;Ljakarta/servlet/http/HttpServletRequest;)Ljava/util/Locale;") => Op::FormatLocale(true),
            (FormattingLocale, "dateLocale", "(Ljava/util/Locale;Ljakarta/servlet/http/HttpServletRequest;)Ljava/util/Locale;") => Op::FormatLocale(false),
            (SqlSource, "resolve", "(Ljava/lang/Object;)Ljavax/sql/DataSource;") => Op::DataSource(sql_source::Method::Resolve),
            (SqlSource, "isolation", "(Ljava/lang/String;)I") => Op::DataSource(sql_source::Method::Isolation),
            (SqlSource, "isWrapperFor", "(Ljava/lang/Class;)Z") => Op::DataSource(sql_source::Method::Wrapper),
            (SqlSource, "unwrap", "(Ljava/lang/Class;)Ljava/lang/Object;") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "getParentLogger", "()Ljava/util/logging/Logger;") => Op::DataSource(sql_source::Method::Logger),
            (SqlSource, "setLoginTimeout", "(I)V") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "getLoginTimeout", "()I") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "setLogWriter", "(Ljava/io/PrintWriter;)V") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "getLogWriter", "()Ljava/io/PrintWriter;") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "getConnection", "(Ljava/lang/String;Ljava/lang/String;)Ljava/sql/Connection;") => Op::DataSource(sql_source::Method::Unsupported),
            (SqlSource, "getConnection", "()Ljava/sql/Connection;") => Op::DataSource(sql_source::Method::Connect),
            (SqlSource, "create", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljavax/sql/DataSource;") => Op::DataSource(sql_source::Method::Create),
            (SqlResultSupport, "<init>", "()V") => Op::Noop,
            (SqlResultSupport, "toResult", "(Ljava/sql/ResultSet;)Ljakarta/servlet/jsp/jstl/sql/Result;") => Op::ResultSupport(false),
            (SqlResultSupport, "toResult", "(Ljava/sql/ResultSet;I)Ljakarta/servlet/jsp/jstl/sql/Result;") => Op::ResultSupport(true),
            (SqlResultImpl, "read", "(Ljava/sql/ResultSet;II)Ljakarta/servlet/jsp/jstl/sql/Result;") => Op::ReadRows,
            (SqlResult | SqlResultImpl, "getRows", "()[Ljava/util/SortedMap;") => Op::Field(0),
            (SqlResult | SqlResultImpl, "getRowsByIndex", "()[[Ljava/lang/Object;") => Op::Field(1),
            (SqlResult | SqlResultImpl, "getColumnNames", "()[Ljava/lang/String;") => Op::Field(2),
            (SqlResult | SqlResultImpl, "getRowCount", "()I") => Op::Field(3),
            (SqlResult | SqlResultImpl, "isLimitedByMaxRows", "()Z") => Op::Field(4),
            (LoopStatusImpl, "<init>", "(Ljava/lang/Integer;Ljava/lang/Integer;Ljava/lang/Integer;)V") => Op::StoreFields { start: 0, count: 3 },
            (LoopStatusImpl, "update", "(Ljava/lang/Object;IIZZ)V") => Op::StoreFields { start: 3, count: 5 },
            (LoopTagStatus | LoopStatusImpl, "getBegin", "()Ljava/lang/Integer;") => Op::Field(0),
            (LoopTagStatus | LoopStatusImpl, "getEnd", "()Ljava/lang/Integer;") => Op::Field(1),
            (LoopTagStatus | LoopStatusImpl, "getStep", "()Ljava/lang/Integer;") => Op::Field(2),
            (LoopTagStatus | LoopStatusImpl, "getCurrent", "()Ljava/lang/Object;") => Op::Field(3),
            (LoopTagStatus | LoopStatusImpl, "getIndex", "()I") => Op::Field(4),
            (LoopTagStatus | LoopStatusImpl, "getCount", "()I") => Op::Field(5),
            (LoopTagStatus | LoopStatusImpl, "isFirst", "()Z") => Op::Field(6),
            (LoopTagStatus | LoopStatusImpl, "isLast", "()Z") => Op::Field(7),
            (LocalizationContext, "<init>", "()V") => Op::Noop,
            (LocalizationContext, "<init>", "(Ljava/util/ResourceBundle;)V") => Op::LocalizationInit { explicit_locale: false },
            (LocalizationContext, "<init>", "(Ljava/util/ResourceBundle;Ljava/util/Locale;)V") => Op::LocalizationInit { explicit_locale: true },
            (LocalizationContext, "getResourceBundle", "()Ljava/util/ResourceBundle;") => Op::Field(0),
            (LocalizationContext, "getLocale", "()Ljava/util/Locale;") => Op::Field(1),
            (Unavailable, "<init>", "(Ljava/lang/String;I)V") => Op::UnavailableInit { message: 1, seconds: Some(2), servlet: None },
            // Servlet-bearing overloads were removed in Servlet 6. Keep them for
            // applications compiled against earlier Jakarta and Java EE APIs.
            (Unavailable, "<init>", "(Ljakarta/servlet/Servlet;Ljava/lang/String;)V") => Op::UnavailableInit { message: 2, seconds: None, servlet: Some(1) },
            (Unavailable, "<init>", "(ILjakarta/servlet/Servlet;Ljava/lang/String;)V") => Op::UnavailableInit { message: 3, seconds: Some(1), servlet: Some(2) },
            (Unavailable, "getServlet", "()Ljakarta/servlet/Servlet;") => Op::UnavailableServlet,
            (Unavailable, "isPermanent", "()Z") => Op::Permanent,
            (Unavailable, "getUnavailableSeconds", "()I") => Op::UnavailableSeconds,
            (Generic | Http | JspBase | GenericFilter | HttpFilter, "<init>", "()V") => Op::Noop,
            (JspWriter, "<init>", "(IZ)V") => Op::PageOutput,
            (BodyContent, "<init>", "(Ljakarta/servlet/jsp/JspWriter;)V") => Op::BodyOutput,
            (BodyContent, "flush" | "clearBody", "()V") => Op::BodyOutput,
            (BodyContent, "getEnclosingWriter", "()Ljakarta/servlet/jsp/JspWriter;") => Op::Field(page_writer::ENCLOSING),
            (BodyContent, "getReader", "()Ljava/io/Reader;") => Op::Abstract,
            (BodyContent, "getString", GET_STRING) => Op::Abstract,
            (BodyContent, "writeOut", "(Ljava/io/Writer;)V") => Op::Abstract,
            (JspWriter, "getBufferSize", "()I") => Op::Field(page_writer::SIZE),
            (JspWriter, "isAutoFlush", "()Z") => Op::Field(page_writer::AUTO),
            (PageWriter, "<init>", "(IZLjava/io/Writer;)V") => Op::PageOutput,
            (PageWriter, "drain", "()V") => Op::PageOutput,
            (PageWriter, "writeText", "([CII)V") => Op::PageOutput,
            (PageIncludeResponse, "<init>", "(Ljakarta/servlet/http/HttpServletResponse;Ljava/io/PrintWriter;)V") => Op::PageInclude,
            (PageIncludeResponse, "getOutputStream", "()Ljakarta/servlet/ServletOutputStream;") => Op::PageInclude,
            (PageIncludeResponse, "flushBuffer", "()V") => Op::PageInclude,
            (PageIncludeResponse, "getWriter", "()Ljava/io/PrintWriter;") => Op::Field(1),
            (PageBody, "<init>", "(Ljakarta/servlet/jsp/JspWriter;Ljava/io/Writer;)V") => Op::PageOutput,
            (PageBody, "getString", GET_STRING) => Op::PageOutput,
            (PageBody, "getReader", "()Ljava/io/Reader;") => Op::PageOutput,
            (PageBody, "writeOut", "(Ljava/io/Writer;)V") => Op::PageOutput,
            (PageBody, "clear" | "clearBuffer" | "close" | "newLine" | "println", "()V") => Op::PageOutput,
            (PageWriter | PageBody, "write", "([CII)V" | "(Ljava/lang/String;II)V" | SET_STRING) => Op::PageOutput,
            (JspWriter | PageWriter | PageBody, "getRemaining", "()I") => if class == JspWriter { Op::Abstract } else { Op::PageOutput },
            (JspWriter | PageWriter, "clear" | "clearBuffer" | "flush" | "close" | "newLine" | "println", "()V") => if class == JspWriter { Op::Abstract } else { Op::PageOutput },
            (JspWriter | PageWriter | PageBody, "print" | "println", "(Z)V" | "(C)V" | "(I)V" | "(J)V" | "(F)V" | "(D)V" | "([C)V" | SET_STRING | "(Ljava/lang/Object;)V") => if class == JspWriter { Op::Abstract } else { Op::PageOutput },
            (JspFactory | JspEngineInfo, "<init>", "()V") => Op::Noop,
            (JspFactory, "setDefaultFactory", "(Ljakarta/servlet/jsp/JspFactory;)V") => Op::PageFactoryCall,
            (JspFactory, "getDefaultFactory", "()Ljakarta/servlet/jsp/JspFactory;") => Op::PageFactoryCall,
            (JspFactory | PageFactory, "getEngineInfo", "()Ljakarta/servlet/jsp/JspEngineInfo;") => if class == JspFactory { Op::Abstract } else { Op::PageFactoryCall },
            (JspFactory | PageFactory, "getPageContext", "(Ljakarta/servlet/Servlet;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljava/lang/String;ZIZ)Ljakarta/servlet/jsp/PageContext;") => if class == JspFactory { Op::Abstract } else { Op::PageFactoryCall },
            (JspFactory | PageFactory, "releasePageContext", "(Ljakarta/servlet/jsp/PageContext;)V") => if class == JspFactory { Op::Abstract } else { Op::PageFactoryCall },
            (JspFactory | PageFactory, "getJspApplicationContext", "(Ljakarta/servlet/ServletContext;)Ljakarta/servlet/jsp/JspApplicationContext;") => if class == JspFactory { Op::Abstract } else { Op::PageFactoryCall },
            (JspEngineInfo | PageEngineInfo, "getSpecificationVersion", GET_STRING) => if class == JspEngineInfo { Op::Abstract } else { Op::PageFactoryCall },
            (JspApplicationContext | PageApplication, "getExpressionFactory", "()Ljakarta/el/ExpressionFactory;") => if class == JspApplicationContext { Op::Abstract } else { Op::PageFactoryCall },
            (JspApplicationContext | PageApplication, "addELResolver", "(Ljakarta/el/ELResolver;)V") => if class == JspApplicationContext { Op::Abstract } else { Op::PageFactoryCall },
            (JspApplicationContext | PageApplication, "addELContextListener", "(Ljakarta/el/ELContextListener;)V") => if class == JspApplicationContext { Op::Abstract } else { Op::PageFactoryCall },
            (JspPage, "jspInit" | "jspDestroy", "()V") => Op::Abstract,
            (HttpJspPage | JspBase, "_jspService", HTTP_SERVICE) => Op::Abstract,
            (JspBase, "jspInit" | "jspDestroy", "()V") => Op::Noop,
            (JspBase, "init", "()V") => Op::PageHook("jspInit"),
            (JspBase, "destroy", "()V") => Op::PageHook("jspDestroy"),
            (JspBase, "doGet" | "doPost", HTTP_SERVICE) => Op::PageService,
            (JspBase, "handlePageFailure", "(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;Ljava/lang/Throwable;Ljava/lang/String;)V") => Op::PageError(page_error::Action::Forward),
            (JspBase, "enterErrorPage", HTTP_SERVICE) => Op::PageError(page_error::Action::Enter),
            (JspBase, "pageException", "(Ljakarta/servlet/http/HttpServletRequest;)Ljava/lang/Throwable;") => Op::PageError(page_error::Action::Exception),
            (JspBase, "pageErrorData", "(Ljakarta/servlet/http/HttpServletRequest;)Ljakarta/servlet/jsp/ErrorData;") => Op::PageError(page_error::Action::Data),
            (JspErrorData, "<init>", "(Ljava/lang/Throwable;ILjava/lang/String;Ljava/lang/String;)V") => Op::ShortErrorData,
            (JspErrorData, "<init>", "(Ljava/lang/Throwable;ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Op::StoreFields {start:0,count:6},
            (JspErrorData, "getThrowable", "()Ljava/lang/Throwable;") => Op::Field(0),
            (JspErrorData, "getStatusCode", "()I") => Op::Field(1),
            (JspErrorData, "getMethod", GET_STRING) => Op::Field(2),
            (JspErrorData, "getRequestURI", GET_STRING) => Op::Field(3),
            (JspErrorData, "getServletName", GET_STRING) => Op::Field(4),
            (JspErrorData, "getQueryString", GET_STRING) => Op::Field(5),
            (Initializer, "onStartup", ON_STARTUP) => Op::Abstract,
            (Servlet, "init", INIT) => Op::Abstract,
            (Servlet | Generic, "service", SERVICE) => Op::Abstract,
            (Servlet, "destroy", "()V") => Op::Abstract,
            (Servlet, "getServletConfig", CONFIG) => Op::Abstract,
            (Servlet, "getServletInfo", GET_STRING) => Op::Abstract,
            (Http, "init", INIT) => Op::Super(class),
            (Input, "readAllBytes", "()[B") => Op::Super(class),
            (Input, "readNBytes", "(I)[B" | "([BII)I") => Op::Super(class),
            (Output, "close", "()V") => Op::Super(class),
            (Generic, "init", INIT) => Op::Init(class),
            (Generic, "init" | "destroy", "()V") => Op::Noop,
            (Generic, "getServletConfig", CONFIG) => Op::GetConfig,
            (Generic, "getServletInfo", GET_STRING) => Op::EmptyString,
            (Generic, "getServletName", GET_STRING) => Op::ConfigDelegate(class),
            (Generic | GenericFilter, "getInitParameter", QUERY_STRING) => Op::ConfigDelegate(class),
            (Generic | GenericFilter, "getInitParameterNames", ENUMERATION) => Op::ConfigDelegate(class),
            (Generic | GenericFilter, "getServletContext", CONTEXT) => Op::ConfigDelegate(class),
            (Generic, "log", SET_STRING | LOG_THROWABLE) => Op::ServletLog(descriptor == LOG_THROWABLE),
            (Config, "getServletName", GET_STRING) => Op::Abstract,
            (Config, "getInitParameter", QUERY_STRING) => Op::Abstract,
            (ConfigImpl, "getServletName", GET_STRING) => Op::ConfigName,
            (ConfigImpl, "getInitParameter", QUERY_STRING) => Op::Registration(registration::Method::Parameter),
            (Config | FilterConfig, "getInitParameterNames", ENUMERATION) => Op::Abstract,
            (ConfigImpl | FilterConfigImpl, "getInitParameterNames", ENUMERATION) => Op::Registration(registration::Method::ParameterNames),
            (Config | FilterConfig, "getServletContext", CONTEXT) => Op::Abstract,
            (ConfigImpl | FilterConfigImpl, "getServletContext", CONTEXT) => Op::Field(2),
            (Request | RequestImpl, "getServletContext", CONTEXT) => Op::Field(REQUEST_CONTEXT_FIELD),
            (Context | ContextImpl, "getServletContextName", GET_STRING) => Op::Field(0),
            (Context, "getServerInfo", GET_STRING) => Op::Abstract,
            (ContextImpl, "getServerInfo", GET_STRING) => Op::Text(abi::SERVLET_CONTEXT_SERVER_INFO, false),
            (Context, "log", SET_STRING | LOG_THROWABLE) => Op::Abstract,
            (ContextImpl, "log", SET_STRING | LOG_THROWABLE) => Op::ContextLog(descriptor == LOG_THROWABLE),
            (Context | ContextImpl, "declareRoles", "([Ljava/lang/String;)V") => Op::ContextSettings(context_settings::Method::DeclareRoles),
            (Context | ContextImpl, "getJspConfigDescriptor", "()Ljakarta/servlet/descriptor/JspConfigDescriptor;") => Op::Field(10),
            (JspConfig | JspConfigImpl, "getTaglibs", "()Ljava/util/Collection;") => Op::DescriptorList(0),
            (JspConfig | JspConfigImpl, "getJspPropertyGroups", "()Ljava/util/Collection;") => Op::DescriptorList(1),
            (JspGroup | JspGroupImpl, "getUrlPatterns", "()Ljava/util/Collection;") => Op::DescriptorList(0),
            (JspGroup | JspGroupImpl, "getIncludePreludes", "()Ljava/util/Collection;") => Op::DescriptorList(1),
            (JspGroup | JspGroupImpl, "getIncludeCodas", "()Ljava/util/Collection;") => Op::DescriptorList(2),
            (JspGroup | JspGroupImpl, "getElIgnored", GET_STRING) => Op::Field(3),
            (JspGroup | JspGroupImpl, "getErrorOnELNotFound", GET_STRING) => Op::Field(4),
            (JspGroup | JspGroupImpl, "getPageEncoding", GET_STRING) => Op::Field(5),
            (JspGroup | JspGroupImpl, "getScriptingInvalid", GET_STRING) => Op::Field(6),
            (JspGroup | JspGroupImpl, "getIsXml", GET_STRING) => Op::Field(7),
            (JspGroup | JspGroupImpl, "getDeferredSyntaxAllowedAsLiteral", GET_STRING) => Op::Field(8),
            (JspGroup | JspGroupImpl, "getTrimDirectiveWhitespaces", GET_STRING) => Op::Field(9),
            (JspGroup | JspGroupImpl, "getDefaultContentType", GET_STRING) => Op::Field(10),
            (JspGroup | JspGroupImpl, "getBuffer", GET_STRING) => Op::Field(11),
            (JspGroup | JspGroupImpl, "getErrorOnUndeclaredNamespace", GET_STRING) => Op::Field(12),
            (Taglib | TaglibImpl, "getTaglibURI", GET_STRING) => Op::Field(0),
            (Taglib | TaglibImpl, "getTaglibLocation", GET_STRING) => Op::Field(1),
            (Context | ContextImpl, "getContext", "(Ljava/lang/String;)Ljakarta/servlet/ServletContext;") => Op::LookupContext,
            (Context | ContextImpl, "getVirtualServerName", GET_STRING) => Op::VirtualServerName,
            (Context | ContextImpl, "getContextPath", GET_STRING) => Op::Text(abi::SERVLET_CONTEXT, false),
            (Context | ContextImpl, "getInitParameter", QUERY_STRING) => Op::ContextSettings(context_settings::Method::GetParameter),
            (Context | ContextImpl, "getInitParameterNames", ENUMERATION) => Op::ConfigParameterNames,
            (Context | ContextImpl, "setInitParameter", "(Ljava/lang/String;Ljava/lang/String;)Z") => Op::ContextSettings(context_settings::Method::SetParameter),
            (Context | ContextImpl, "getMajorVersion", "()I") => Op::Number(6),
            (Context | ContextImpl, "getMinorVersion", "()I") => Op::Number(1),
            (Context | ContextImpl, "getEffectiveMajorVersion", "()I") => Op::Field(2),
            (Context | ContextImpl, "getEffectiveMinorVersion", "()I") => Op::Field(3),
            (Context | ContextImpl, "getSessionTimeout", "()I") => Op::Field(context_settings::SESSION_TIMEOUT),
            (Context | ContextImpl, "setSessionTimeout", "(I)V") => Op::ContextSettings(context_settings::Method::SetSessionTimeout),
            (Context, "getSessionCookieConfig", "()Ljakarta/servlet/SessionCookieConfig;") => Op::Abstract,
            (ContextImpl, "getSessionCookieConfig", "()Ljakarta/servlet/SessionCookieConfig;") => Op::Field(session_cookie::CONTEXT_CONFIG),
            (Context, "getDefaultSessionTrackingModes" | "getEffectiveSessionTrackingModes", "()Ljava/util/Set;") => Op::Abstract,
            (Context, "setSessionTrackingModes", "(Ljava/util/Set;)V") => Op::Abstract,
            (ContextImpl, "getDefaultSessionTrackingModes" | "getEffectiveSessionTrackingModes", "()Ljava/util/Set;") => Op::SessionTracking(session_tracking::Method::Get(name == "getEffectiveSessionTrackingModes")),
            (ContextImpl, "setSessionTrackingModes", "(Ljava/util/Set;)V") => Op::SessionTracking(session_tracking::Method::Set),
            (SessionCookieConfig, "getName" | "getComment" | "getDomain" | "getPath", GET_STRING) => Op::Abstract,
            (SessionCookieConfig, "setName" | "setComment" | "setDomain" | "setPath", SET_STRING) => Op::Abstract,
            (SessionCookieConfig, "isHttpOnly" | "isSecure", "()Z") => Op::Abstract,
            (SessionCookieConfig, "setHttpOnly" | "setSecure", "(Z)V") => Op::Abstract,
            (SessionCookieConfig, "getMaxAge", "()I") => Op::Abstract,
            (SessionCookieConfig, "setMaxAge", "(I)V") => Op::Abstract,
            (SessionCookieConfig, "getAttribute", QUERY_STRING) => Op::Abstract,
            (SessionCookieConfig, "getAttributes", "()Ljava/util/Map;") => Op::Abstract,
            (SessionCookieConfig, "setAttribute", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::Abstract,
            (SessionCookieConfigImpl, "getName", GET_STRING) => Op::SessionCookie(session_cookie::Method::Name),
            (SessionCookieConfigImpl, "setName", SET_STRING) => Op::SessionCookie(session_cookie::Method::SetName),
            (SessionCookieConfigImpl, "getComment", GET_STRING) => Op::SessionCookie(session_cookie::Method::Comment(false)),
            (SessionCookieConfigImpl, "setComment", SET_STRING) => Op::SessionCookie(session_cookie::Method::Comment(true)),
            (SessionCookieConfigImpl, "getDomain", GET_STRING) => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Domain, false)),
            (SessionCookieConfigImpl, "setDomain", SET_STRING) => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Domain, true)),
            (SessionCookieConfigImpl, "getPath", GET_STRING) => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Path, false)),
            (SessionCookieConfigImpl, "setPath", SET_STRING) => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Path, true)),
            (SessionCookieConfigImpl, "isHttpOnly", "()Z") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::HttpOnly, false)),
            (SessionCookieConfigImpl, "setHttpOnly", "(Z)V") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::HttpOnly, true)),
            (SessionCookieConfigImpl, "isSecure", "()Z") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Secure, false)),
            (SessionCookieConfigImpl, "setSecure", "(Z)V") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::Secure, true)),
            (SessionCookieConfigImpl, "getMaxAge", "()I") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::MaxAge, false)),
            (SessionCookieConfigImpl, "setMaxAge", "(I)V") => Op::SessionCookie(session_cookie::Method::Typed(session_cookie::Kind::MaxAge, true)),
            (SessionCookieConfigImpl, "getAttribute", QUERY_STRING) => Op::SessionCookie(session_cookie::Method::Attribute),
            (SessionCookieConfigImpl, "getAttributes", "()Ljava/util/Map;") => Op::SessionCookie(session_cookie::Method::Attributes),
            (SessionCookieConfigImpl, "setAttribute", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::SessionCookie(session_cookie::Method::SetAttribute),
            (SessionCookieComparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I") => Op::SessionCookie(session_cookie::Method::Compare),
            (Context | ContextImpl, "getRequestCharacterEncoding", GET_STRING) => Op::Text(abi::SERVLET_CONTEXT_REQUEST_ENCODING, false),
            (Context | ContextImpl, "getResponseCharacterEncoding", GET_STRING) => Op::Text(abi::SERVLET_CONTEXT_RESPONSE_ENCODING, false),
            (Context | ContextImpl, "setRequestCharacterEncoding" | "setResponseCharacterEncoding", SET_STRING) => Op::Parameters(parameters::Method::SetContextEncoding(name == "setResponseCharacterEncoding")),
            (Context, "setRequestCharacterEncoding" | "setResponseCharacterEncoding", "(Ljava/nio/charset/Charset;)V") => Op::Parameters(parameters::Method::ContextCharset(name == "setResponseCharacterEncoding")),
            (Context | ContextImpl, "getClassLoader", "()Ljava/lang/ClassLoader;") => Op::ContextLoader,
            (Context | ContextImpl, "getResource", "(Ljava/lang/String;)Ljava/net/URL;") => Op::ContextResource(resources::Operation::Url),
            (Context | ContextImpl, "getResourceAsStream", "(Ljava/lang/String;)Ljava/io/InputStream;") => Op::ContextResource(resources::Operation::Stream),
            (Context | ContextImpl, "getResourcePaths", "(Ljava/lang/String;)Ljava/util/Set;") => Op::ContextResource(resources::Operation::Paths),
            (Context | ContextImpl, "getMimeType", QUERY_STRING) => Op::ContextResource(resources::Operation::MimeType),
            (Context | Request, "getRealPath", QUERY_STRING) => Op::Abstract,
            (ContextImpl | RequestImpl, "getRealPath", QUERY_STRING) => Op::Null,
            (Context, "getServlet", "(Ljava/lang/String;)Ljakarta/servlet/Servlet;") => Op::Abstract,
            (ContextImpl, "getServlet", "(Ljava/lang/String;)Ljakarta/servlet/Servlet;") => Op::Null,
            (Context, "getServlets" | "getServletNames", ENUMERATION) => Op::Abstract,
            (ContextImpl, "getServlets" | "getServletNames", ENUMERATION) => Op::EmptyEnumeration,
            (Context, "log", "(Ljava/lang/Exception;Ljava/lang/String;)V") => Op::Abstract,
            (ContextImpl, "log", "(Ljava/lang/Exception;Ljava/lang/String;)V") => Op::LegacyLog,
            (Session | SessionImpl, "getSessionContext", "()Ljakarta/servlet/http/HttpSessionContext;") => Op::LegacySessionContext,
            (LegacySessionContext, "getSession", "(Ljava/lang/String;)Ljakarta/servlet/http/HttpSession;") => Op::Abstract,
            (LegacySessionContextImpl, "getSession", "(Ljava/lang/String;)Ljakarta/servlet/http/HttpSession;") => Op::Null,
            (LegacySessionContext, "getIds", ENUMERATION) => Op::Abstract,
            (LegacySessionContextImpl, "getIds", ENUMERATION) => Op::EmptyEnumeration,
            (Context | ContextImpl, "createServlet", "(Ljava/lang/Class;)Ljakarta/servlet/Servlet;") => Op::CreateComponent(Servlet),
            (Context | ContextImpl, "createFilter", "(Ljava/lang/Class;)Ljakarta/servlet/Filter;") => Op::CreateComponent(Filter),
            (Context | ContextImpl, "addListener", "(Ljava/util/EventListener;)V") => Op::AddListener(listeners::Source::Instance),
            (Context | ContextImpl, "addListener", "(Ljava/lang/Class;)V") => Op::AddListener(listeners::Source::Class),
            (Context | ContextImpl, "addListener", SET_STRING) => Op::AddListener(listeners::Source::Name),
            (Context | ContextImpl, "createListener", "(Ljava/lang/Class;)Ljava/util/EventListener;") => Op::CreateComponent(EventListener),
            (Context | ContextImpl, "getServletRegistration", "(Ljava/lang/String;)Ljakarta/servlet/ServletRegistration;") => Op::Registration(registration::Method::Lookup(false)),
            (Context | ContextImpl, "addJspFile", "(Ljava/lang/String;Ljava/lang/String;)Ljakarta/servlet/ServletRegistration$Dynamic;") => Op::Registration(registration::Method::AddServlet(registration::Source::JspFile)),
            (Context | ContextImpl, "addServlet", "(Ljava/lang/String;Ljava/lang/String;)Ljakarta/servlet/ServletRegistration$Dynamic;") => Op::Registration(registration::Method::AddServlet(registration::Source::Name)),
            (Context | ContextImpl, "addServlet", "(Ljava/lang/String;Ljava/lang/Class;)Ljakarta/servlet/ServletRegistration$Dynamic;") => Op::Registration(registration::Method::AddServlet(registration::Source::Class)),
            (Context | ContextImpl, "addServlet", "(Ljava/lang/String;Ljakarta/servlet/Servlet;)Ljakarta/servlet/ServletRegistration$Dynamic;") => Op::Registration(registration::Method::AddServlet(registration::Source::Instance)),
            (Context | ContextImpl, "addFilter", "(Ljava/lang/String;Ljava/lang/String;)Ljakarta/servlet/FilterRegistration$Dynamic;") => Op::Registration(registration::Method::AddFilter(registration::Source::Name)),
            (Context | ContextImpl, "addFilter", "(Ljava/lang/String;Ljava/lang/Class;)Ljakarta/servlet/FilterRegistration$Dynamic;") => Op::Registration(registration::Method::AddFilter(registration::Source::Class)),
            (Context | ContextImpl, "addFilter", "(Ljava/lang/String;Ljakarta/servlet/Filter;)Ljakarta/servlet/FilterRegistration$Dynamic;") => Op::Registration(registration::Method::AddFilter(registration::Source::Instance)),
            (Context | ContextImpl, "getFilterRegistration", "(Ljava/lang/String;)Ljakarta/servlet/FilterRegistration;") => Op::Registration(registration::Method::Lookup(true)),
            (Context | ContextImpl, "getServletRegistrations" | "getFilterRegistrations", "()Ljava/util/Map;") => Op::Registration(registration::Method::Catalog(name == "getFilterRegistrations")),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "getName", GET_STRING) => Op::Field(0),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "getClassName", GET_STRING) => Op::Field(2),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "getInitParameter", QUERY_STRING) => Op::Registration(registration::Method::Parameter),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "getInitParameters", "()Ljava/util/Map;") => Op::Registration(registration::Method::Parameters),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "setInitParameter", "(Ljava/lang/String;Ljava/lang/String;)Z") => Op::Registration(registration::Method::SetParameter),
            (Registration | ServletRegistrationImpl | FilterRegistrationImpl, "setInitParameters", "(Ljava/util/Map;)Ljava/util/Set;") => Op::Registration(registration::Method::SetParameters),
            (RegistrationDynamic | ServletRegistrationImpl | FilterRegistrationImpl, "setAsyncSupported", "(Z)V") => Op::Registration(registration::Method::AsyncSupported(class == FilterRegistrationImpl)),
            (ServletRegistrationDynamic | ServletRegistrationImpl, "setServletSecurity", "(Ljakarta/servlet/ServletSecurityElement;)Ljava/util/Set;") => Op::Registration(registration::Method::SetSecurity),
            (ServletRegistrationDynamic | ServletRegistrationImpl, "setRunAsRole", SET_STRING) => Op::Registration(registration::Method::RunAs),
            (ServletRegistrationDynamic | ServletRegistrationImpl, "setLoadOnStartup", "(I)V") => Op::Registration(registration::Method::LoadOnStartup),
            (ServletRegistrationDynamic | ServletRegistrationImpl, "setMultipartConfig", "(Ljakarta/servlet/MultipartConfigElement;)V") => Op::Multipart(multipart::Method::SetConfig),
            (HttpConstraintElement, "<init>", "()V") => Op::Constraint(constraints::Method::Default),
            (HttpConstraintElement, "<init>", "(Ljakarta/servlet/annotation/ServletSecurity$EmptyRoleSemantic;)V") => Op::Constraint(constraints::Method::Semantic),
            (HttpConstraintElement, "<init>", "(Ljakarta/servlet/annotation/ServletSecurity$TransportGuarantee;[Ljava/lang/String;)V") => Op::Constraint(constraints::Method::Transport),
            (HttpConstraintElement, "<init>", "(Ljakarta/servlet/annotation/ServletSecurity$EmptyRoleSemantic;Ljakarta/servlet/annotation/ServletSecurity$TransportGuarantee;[Ljava/lang/String;)V") => Op::Constraint(constraints::Method::Full),
            (HttpConstraintElement, "getEmptyRoleSemantic", "()Ljakarta/servlet/annotation/ServletSecurity$EmptyRoleSemantic;") => Op::Field(0),
            (HttpConstraintElement, "getTransportGuarantee", "()Ljakarta/servlet/annotation/ServletSecurity$TransportGuarantee;") => Op::Field(1),
            (HttpConstraintElement, "getRolesAllowed", "()[Ljava/lang/String;") => Op::Field(2),
            (HttpMethodConstraintElement, "<init>", SET_STRING) => Op::Constraint(constraints::Method::Named(false)),
            (HttpMethodConstraintElement, "<init>", "(Ljava/lang/String;Ljakarta/servlet/HttpConstraintElement;)V") => Op::Constraint(constraints::Method::Named(true)),
            (HttpMethodConstraintElement, "getMethodName", GET_STRING) => Op::Field(3),
            (ServletSecurityElement, "<init>", "()V") => Op::Constraint(constraints::Method::Security(false,false)),
            (ServletSecurityElement, "<init>", "(Ljakarta/servlet/HttpConstraintElement;)V") => Op::Constraint(constraints::Method::Security(true,false)),
            (ServletSecurityElement, "<init>", "(Ljava/util/Collection;)V") => Op::Constraint(constraints::Method::Security(false,true)),
            (ServletSecurityElement, "<init>", "(Ljakarta/servlet/HttpConstraintElement;Ljava/util/Collection;)V") => Op::Constraint(constraints::Method::Security(true,true)),
            (ServletSecurityElement, "<init>", "(Ljakarta/servlet/annotation/ServletSecurity;)V") => Op::Constraint(constraints::Method::Annotation),
            (ServletSecurityElement, "getMethodNames" | "getHttpMethodConstraints", "()Ljava/util/Collection;") => Op::Constraint(constraints::Method::Snapshot(name == "getMethodNames")),
            (MultipartConfigElement, "<init>", "(Ljava/lang/String;)V") => Op::Multipart(multipart::Method::ConfigDefaults),
            (MultipartConfigElement, "<init>", "(Ljava/lang/String;JJI)V") => Op::Multipart(multipart::Method::ConfigValues),
            (MultipartConfigElement, "<init>", "(Ljakarta/servlet/annotation/MultipartConfig;)V") => Op::Multipart(multipart::Method::ConfigAnnotation),
            (MultipartConfigElement, "getLocation", GET_STRING) => Op::Field(multipart::LOCATION),
            (MultipartConfigElement, "getMaxFileSize", "()J") => Op::Field(multipart::MAX_FILE),
            (MultipartConfigElement, "getMaxRequestSize", "()J") => Op::Field(multipart::MAX_REQUEST),
            (MultipartConfigElement, "getFileSizeThreshold", "()I") => Op::Field(multipart::THRESHOLD),
            (ServletRegistration | ServletRegistrationImpl, "getMappings", "()Ljava/util/Collection;") => Op::Registration(registration::Method::ServletMappings(false)),
            (ServletRegistration | ServletRegistrationImpl, "addMapping", "([Ljava/lang/String;)Ljava/util/Set;") => Op::Registration(registration::Method::ServletMappings(true)),
            (ServletRegistration | ServletRegistrationImpl, "getRunAsRole", GET_STRING) => Op::Field(4),
            (FilterRegistration | FilterRegistrationImpl, "getServletNameMappings" | "getUrlPatternMappings", "()Ljava/util/Collection;") => Op::Registration(registration::Method::FilterMappings(name == "getServletNameMappings")),
            (FilterRegistration | FilterRegistrationImpl, "addMappingForServletNames" | "addMappingForUrlPatterns", "(Ljava/util/EnumSet;Z[Ljava/lang/String;)V") => Op::Registration(registration::Method::AddFilterMappings(name == "addMappingForServletNames")),
            (ContextEvent, "<init>", "(Ljakarta/servlet/ServletContext;)V") => Op::EventConstructor,
            (ContextEvent, "getServletContext", CONTEXT) => Op::Field(0),
            (ContextAttributeEvent, "<init>", "(Ljakarta/servlet/ServletContext;Ljava/lang/String;Ljava/lang/Object;)V") => Op::EventConstructor,
            (ContextAttributeEvent, "getName", GET_STRING) => Op::Field(1),
            (ContextAttributeEvent, "getValue", "()Ljava/lang/Object;") => Op::Field(2),
            (ContextListener, "contextInitialized" | "contextDestroyed", CONTEXT_EVENT) => Op::Noop,
            (ContextAttributeListener, "attributeAdded" | "attributeReplaced" | "attributeRemoved", CONTEXT_ATTRIBUTE_EVENT) => Op::Noop,
            (RequestEvent, "<init>", "(Ljakarta/servlet/ServletContext;Ljakarta/servlet/ServletRequest;)V") => Op::EventConstructor,
            (RequestEvent, "getServletContext", CONTEXT) => Op::Field(0),
            (RequestEvent, "getServletRequest", "()Ljakarta/servlet/ServletRequest;") => Op::Field(1),
            (RequestAttributeEvent, "<init>", "(Ljakarta/servlet/ServletContext;Ljakarta/servlet/ServletRequest;Ljava/lang/String;Ljava/lang/Object;)V") => Op::EventConstructor,
            (RequestAttributeEvent, "getName", GET_STRING) => Op::Field(2),
            (RequestAttributeEvent, "getValue", "()Ljava/lang/Object;") => Op::Field(3),
            (RequestListener, "requestInitialized" | "requestDestroyed", REQUEST_EVENT) => Op::Noop,
            (RequestAttributeListener, "attributeAdded" | "attributeReplaced" | "attributeRemoved", REQUEST_ATTRIBUTE_EVENT) => Op::Noop,
            (SessionEvent, "<init>", "(Ljakarta/servlet/http/HttpSession;)V") => Op::EventConstructor,
            (SessionEvent, "getSession", "()Ljakarta/servlet/http/HttpSession;") => Op::Field(0),
            (SessionBindingEvent, "<init>", "(Ljakarta/servlet/http/HttpSession;Ljava/lang/String;)V" | "(Ljakarta/servlet/http/HttpSession;Ljava/lang/String;Ljava/lang/Object;)V") => Op::EventConstructor,
            (SessionBindingEvent, "getName", GET_STRING) => Op::Field(1),
            (SessionBindingEvent, "getValue", "()Ljava/lang/Object;") => Op::Field(2),
            (SessionListener, "sessionCreated" | "sessionDestroyed", SESSION_EVENT) => Op::Noop,
            (SessionAttributeListener, "attributeAdded" | "attributeReplaced" | "attributeRemoved", SESSION_BINDING_EVENT) => Op::Noop,
            (SessionActivationListener, "sessionWillPassivate" | "sessionDidActivate", SESSION_EVENT) => Op::Noop,
            (SessionBindingListener, "valueBound" | "valueUnbound", SESSION_BINDING_EVENT) => Op::Noop,
            (SessionIdListener, "sessionIdChanged", SESSION_ID_CHANGED) => Op::Abstract,
            (GenericFilter, "init", FILTER_INIT) => Op::Init(class),
            (GenericFilter, "init", "()V") => Op::Noop,
            (GenericFilter, "getFilterConfig", FILTER_CONFIG) => Op::GetConfig,
            (GenericFilter, "getFilterName", GET_STRING) => Op::ConfigDelegate(class),
            (HttpFilter, "doFilter", FILTER) => Op::HttpFilterDispatch,
            (HttpFilter, "doFilter", HTTP_FILTER) => Op::PassFilter,
            (Filter, "init", FILTER_INIT) => Op::Noop,
            (Filter, "destroy", "()V") => Op::Noop,
            (Filter, "doFilter", FILTER) => Op::Abstract,
            (FilterConfig, "getFilterName", GET_STRING) => Op::Abstract,
            (FilterConfig, "getInitParameter", QUERY_STRING) => Op::Abstract,
            (FilterConfigImpl, "getFilterName", GET_STRING) => Op::ConfigName,
            (FilterConfigImpl, "getInitParameter", QUERY_STRING) => Op::Registration(registration::Method::Parameter),
            (FilterChain, "doFilter", SERVICE) => Op::Abstract,
            (FilterChainImpl, "doFilter", SERVICE) => Op::ContinueFilter,
            (Context | ContextImpl, "getRequestDispatcher", DISPATCHER) => Op::Dispatch(dispatch::Operation::Lookup(abi::DISPATCH_ABSOLUTE)),
            (Context | ContextImpl, "getNamedDispatcher", DISPATCHER) => Op::Dispatch(dispatch::Operation::Lookup(abi::DISPATCH_NAMED)),
            (Request | RequestImpl, "getRequestDispatcher", DISPATCHER) => Op::Dispatch(dispatch::Operation::Lookup(abi::DISPATCH_RELATIVE)),
            (Request | RequestImpl, "getDispatcherType", "()Ljakarta/servlet/DispatcherType;") => Op::Dispatch(dispatch::Operation::Type),
            (Request | RequestImpl, "isAsyncSupported", "()Z") => Op::Async(asynchronous::Operation::State(abi::ASYNC_SUPPORTED)),
            (Request | RequestImpl, "isAsyncStarted", "()Z") => Op::Async(asynchronous::Operation::State(abi::ASYNC_STARTED)),
            (Request | RequestImpl, "startAsync", "()Ljakarta/servlet/AsyncContext;") => Op::Async(asynchronous::Operation::Start(false)),
            (Request | RequestImpl, "startAsync", "(Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;)Ljakarta/servlet/AsyncContext;") => Op::Async(asynchronous::Operation::Start(true)),
            (Request | RequestImpl, "getAsyncContext", "()Ljakarta/servlet/AsyncContext;") => Op::Async(asynchronous::Operation::Context),
            (HttpRequest | RequestImpl, "upgrade", UPGRADE) => Op::Upgrade(upgrade::Operation::Start),
            (UpgradeHandler, "init", UPGRADE_INIT) => Op::Abstract,
            (UpgradeHandler, "destroy", "()V") => Op::Abstract,
            (WebConnection, "getInputStream", WEB_INPUT) => Op::Abstract,
            (WebConnection, "getOutputStream", WEB_OUTPUT) => Op::Abstract,
            (WebConnectionImpl, "getInputStream", WEB_INPUT) => Op::Field(1),
            (WebConnectionImpl, "getOutputStream", WEB_OUTPUT) => Op::Field(2),
            (WebConnectionImpl, "close", "()V") => Op::Upgrade(upgrade::Operation::Close),
            (AsyncContext | AsyncContextImpl, "getRequest", "()Ljakarta/servlet/ServletRequest;") => Op::Async(asynchronous::Operation::Value(2)),
            (AsyncContext | AsyncContextImpl, "getResponse", "()Ljakarta/servlet/ServletResponse;") => Op::Async(asynchronous::Operation::Value(3)),
            (AsyncContext | AsyncContextImpl, "hasOriginalRequestAndResponse", "()Z") => Op::Async(asynchronous::Operation::Value(5)),
            (AsyncContext | AsyncContextImpl, "start", "(Ljava/lang/Runnable;)V") => Op::Async(asynchronous::Operation::Queue),
            (AsyncContext | AsyncContextImpl, "complete", "()V") => Op::Async(asynchronous::Operation::Complete),
            (AsyncContext | AsyncContextImpl, "setTimeout", "(J)V") => Op::Async(asynchronous::Operation::SetTimeout),
            (AsyncContext | AsyncContextImpl, "getTimeout", "()J") => Op::Async(asynchronous::Operation::Timeout),
            (AsyncContext | AsyncContextImpl, "dispatch", "()V") => Op::Async(asynchronous::Operation::Dispatch(0)),
            (AsyncContext | AsyncContextImpl, "dispatch", "(Ljava/lang/String;)V") => Op::Async(asynchronous::Operation::Dispatch(1)),
            (AsyncContext | AsyncContextImpl, "dispatch", "(Ljakarta/servlet/ServletContext;Ljava/lang/String;)V") => Op::Async(asynchronous::Operation::Dispatch(2)),
            (AsyncContext | AsyncContextImpl, "addListener", "(Ljakarta/servlet/AsyncListener;)V") => Op::Async(asynchronous::Operation::Listen(false)),
            (AsyncContext | AsyncContextImpl, "addListener", "(Ljakarta/servlet/AsyncListener;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;)V") => Op::Async(asynchronous::Operation::Listen(true)),
            (AsyncContext | AsyncContextImpl, "createListener", "(Ljava/lang/Class;)Ljakarta/servlet/AsyncListener;") => Op::Async(asynchronous::Operation::CreateListener),
            (AsyncListener, "onComplete" | "onTimeout" | "onError" | "onStartAsync", ASYNC_EVENT) => Op::Abstract,
            (AsyncEvent, "<init>", "(Ljakarta/servlet/AsyncContext;)V") => Op::Async(asynchronous::Operation::Event(false, None)),
            (AsyncEvent, "<init>", "(Ljakarta/servlet/AsyncContext;Ljava/lang/Throwable;)V") => Op::Async(asynchronous::Operation::Event(false, Some(2))),
            (AsyncEvent, "<init>", "(Ljakarta/servlet/AsyncContext;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;)V") => Op::Async(asynchronous::Operation::Event(true, None)),
            (AsyncEvent, "<init>", "(Ljakarta/servlet/AsyncContext;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljava/lang/Throwable;)V") => Op::Async(asynchronous::Operation::Event(true, Some(4))),
            (AsyncEvent, "getAsyncContext", "()Ljakarta/servlet/AsyncContext;") => Op::Field(0),
            (AsyncEvent, "getSuppliedRequest", "()Ljakarta/servlet/ServletRequest;") => Op::Field(1),
            (AsyncEvent, "getSuppliedResponse", "()Ljakarta/servlet/ServletResponse;") => Op::Field(2),
            (AsyncEvent, "getThrowable", "()Ljava/lang/Throwable;") => Op::Field(3),
            (Dispatcher, "forward" | "include", SERVICE) => Op::Abstract,
            (DispatcherImpl, "forward", SERVICE) => Op::Dispatch(dispatch::Operation::Call(abi::DISPATCH_FORWARD)),
            (DispatcherImpl, "include", SERVICE) => Op::Dispatch(dispatch::Operation::Call(abi::DISPATCH_INCLUDE)),
            (DispatcherType, "values", "()[Ljakarta/servlet/DispatcherType;") => Op::Dispatch(dispatch::Operation::Values),
            (DispatcherType, "valueOf", "(Ljava/lang/String;)Ljakarta/servlet/DispatcherType;") => Op::Dispatch(dispatch::Operation::ValueOf),
            (SessionTrackingMode, "values", "()[Ljakarta/servlet/SessionTrackingMode;") => Op::Dispatch(dispatch::Operation::Values),
            (SessionTrackingMode, "valueOf", "(Ljava/lang/String;)Ljakarta/servlet/SessionTrackingMode;") => Op::Dispatch(dispatch::Operation::ValueOf),
            (MappingMatch, "values", "()[Ljakarta/servlet/http/MappingMatch;") => Op::Dispatch(dispatch::Operation::Values),
            (MappingMatch, "valueOf", "(Ljava/lang/String;)Ljakarta/servlet/http/MappingMatch;") => Op::Dispatch(dispatch::Operation::ValueOf),
            (HttpRequest, "getHttpServletMapping", "()Ljakarta/servlet/http/HttpServletMapping;") => Op::Dispatch(dispatch::Operation::DefaultMapping),
            (RequestImpl, "getHttpServletMapping", "()Ljakarta/servlet/http/HttpServletMapping;") => Op::Dispatch(dispatch::Operation::Mapping),
            (Mapping, "getPattern" | "getMatchValue" | "getServletName", GET_STRING) => Op::Abstract,
            (Mapping, "getMappingMatch", "()Ljakarta/servlet/http/MappingMatch;") => Op::Abstract,
            (MappingImpl, "getPattern", GET_STRING) => Op::Field(0),
            (MappingImpl, "getMatchValue", GET_STRING) => Op::Field(1),
            (MappingImpl, "getServletName", GET_STRING) => Op::Field(2),
            (MappingImpl, "getMappingMatch", "()Ljakarta/servlet/http/MappingMatch;") => Op::Field(3),
            (Cookie, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::Cookies(cookies::Operation::Constructor),
            (Cookie, "getName", GET_STRING) => Op::Field(cookies::NAME),
            (Cookie, "getValue", GET_STRING) => Op::Field(cookies::VALUE),
            (Cookie, "setValue", SET_STRING) => Op::Cookies(cookies::Operation::Value),
            (Cookie, "clone", "()Ljava/lang/Object;") => Op::Cookies(cookies::Operation::Clone),
            (Cookie, "equals", "(Ljava/lang/Object;)Z") => Op::Cookies(cookies::Operation::Equals),
            // Follow Tomcat's Object rendering so diagnostics never expose the cookie value.
            (Cookie, "toString", GET_STRING) => Op::Super(class),
            (Cookie, "hashCode", "()I") => Op::Cookies(cookies::Operation::Hash),
            (Cookie, "getComment", GET_STRING) => Op::Null,
            (Cookie, "setComment", SET_STRING) => Op::Noop,
            (Cookie, "setVersion", "(I)V") => Op::Noop,
            (Cookie, "getVersion", "()I") => Op::Number(0),
            (Cookie, "getAttribute", QUERY_STRING) => Op::Cookies(cookies::Operation::GetAttribute(None)),
            (Cookie, "setAttribute", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::Cookies(cookies::Operation::SetAttribute(None)),
            (Cookie, "getAttributes", "()Ljava/util/Map;") => Op::Cookies(cookies::Operation::Attributes),
            (CookieViewMap | CookieViewSet | CookieViewValues, "size", "()I") => Op::CookieAttributes(cookie_attributes::Operation::Size),
            (CookieViewMap, "get", "(Ljava/lang/Object;)Ljava/lang/Object;") => Op::CookieAttributes(cookie_attributes::Operation::Get(false)),
            (CookieViewMap, "containsKey", "(Ljava/lang/Object;)Z") => Op::CookieAttributes(cookie_attributes::Operation::Get(true)),
            (CookieViewMap, "containsValue", "(Ljava/lang/Object;)Z") => Op::CookieAttributes(cookie_attributes::Operation::ContainsValue),
            (CookieViewMap, "keySet", "()Ljava/util/Set;") => Op::CookieAttributes(cookie_attributes::Operation::KeySet),
            (CookieViewMap, "values", "()Ljava/util/Collection;") => Op::CookieAttributes(cookie_attributes::Operation::Values),
            (CookieViewMap, "entrySet", "()Ljava/util/Set;") => Op::CookieAttributes(cookie_attributes::Operation::EntrySet),
            (CookieViewSet, "contains", "(Ljava/lang/Object;)Z") => Op::CookieAttributes(cookie_attributes::Operation::SetContains),
            (CookieViewSet | CookieViewValues, "iterator", "()Ljava/util/Iterator;") => Op::CookieAttributes(cookie_attributes::Operation::Iterator),
            (CookieViewIterator, "hasNext", "()Z") => Op::CookieAttributes(cookie_attributes::Operation::HasNext),
            (CookieViewIterator, "next", "()Ljava/lang/Object;") => Op::CookieAttributes(cookie_attributes::Operation::Next),
            (CookieViewEntry, "getKey", "()Ljava/lang/Object;") => Op::CookieAttributes(cookie_attributes::Operation::EntryKey),
            (CookieViewEntry, "getValue", "()Ljava/lang/Object;") => Op::CookieAttributes(cookie_attributes::Operation::EntryValue),
            (CookieViewEntry, "equals", "(Ljava/lang/Object;)Z") => Op::CookieAttributes(cookie_attributes::Operation::EntryDelegate("equals", "(Ljava/lang/Object;)Z")),
            (CookieViewEntry, "hashCode", "()I") => Op::CookieAttributes(cookie_attributes::Operation::EntryDelegate("hashCode", "()I")),
            (CookieViewEntry, "toString", GET_STRING) => Op::CookieAttributes(cookie_attributes::Operation::EntryDelegate("toString", GET_STRING)),
            (Cookie, "getDomain", GET_STRING) => Op::Cookies(cookies::Operation::GetAttribute(Some(cookies::Attribute::Domain))),
            (Cookie, "setDomain", SET_STRING) => Op::Cookies(cookies::Operation::SetAttribute(Some(cookies::Attribute::Domain))),
            (Cookie, "getMaxAge", "()I") => Op::Cookies(cookies::Operation::GetAttribute(Some(cookies::Attribute::MaxAge))),
            (Cookie, "setMaxAge", "(I)V") => Op::Cookies(cookies::Operation::SetAttribute(Some(cookies::Attribute::MaxAge))),
            (Cookie, "getPath", GET_STRING) => Op::Cookies(cookies::Operation::GetAttribute(Some(cookies::Attribute::Path))),
            (Cookie, "setPath", SET_STRING) => Op::Cookies(cookies::Operation::SetAttribute(Some(cookies::Attribute::Path))),
            (Cookie, "getSecure", "()Z") => Op::Cookies(cookies::Operation::GetAttribute(Some(cookies::Attribute::Secure))),
            (Cookie, "setSecure", "(Z)V") => Op::Cookies(cookies::Operation::SetAttribute(Some(cookies::Attribute::Secure))),
            (Cookie, "isHttpOnly", "()Z") => Op::Cookies(cookies::Operation::GetAttribute(Some(cookies::Attribute::HttpOnly))),
            (Cookie, "setHttpOnly", "(Z)V") => Op::Cookies(cookies::Operation::SetAttribute(Some(cookies::Attribute::HttpOnly))),
            (HttpRequest | RequestImpl, "getCookies", "()[Ljakarta/servlet/http/Cookie;") => Op::Cookies(cookies::Operation::Request),
            (HttpResponse | ResponseImpl, "addCookie", "(Ljakarta/servlet/http/Cookie;)V") => Op::Cookies(cookies::Operation::Add),
            (RequestWrapper, "<init>" | "setRequest", SET_REQUEST) => Op::SetWrapped,
            (ResponseWrapper, "<init>" | "setResponse", SET_RESPONSE) => Op::SetWrapped,
            (HttpRequestWrapper, "<init>", "(Ljakarta/servlet/http/HttpServletRequest;)V") => Op::SetWrapped,
            (HttpResponseWrapper, "<init>", "(Ljakarta/servlet/http/HttpServletResponse;)V") => Op::SetWrapped,
            (RequestWrapper, "getRequest", "()Ljakarta/servlet/ServletRequest;") => Op::GetWrapped,
            (ResponseWrapper, "getResponse", "()Ljakarta/servlet/ServletResponse;") => Op::GetWrapped,
            (RequestWrapper, "isWrapperFor", "(Ljakarta/servlet/ServletRequest;)Z") => Op::IsWrapperFor(false),
            (ResponseWrapper, "isWrapperFor", "(Ljakarta/servlet/ServletResponse;)Z") => Op::IsWrapperFor(false),
            (RequestWrapper | ResponseWrapper, "isWrapperFor", "(Ljava/lang/Class;)Z") => Op::IsWrapperFor(true),
            (Http, "service", SERVICE) => Op::Service,
            (DefaultServlet, "service", SERVICE) => Op::StaticService,
            (Http, "service", HTTP_SERVICE) => Op::HttpService,
            (Http, "getLastModified", GET_LAST_MODIFIED) => Op::LastModified,
            (Http, "doHead", HTTP_SERVICE) => Op::Head,
            (
                Http,
                "doGet" | "doPatch" | "doPost" | "doPut" | "doDelete",
                HTTP_SERVICE,
            ) => Op::MethodNotAllowed,
            (Http, "doOptions", HTTP_SERVICE) => Op::Options,
            (Http, "isSensitiveHeader", "(Ljava/lang/String;)Z") => Op::SensitiveHeader,
            (HttpRequest | RequestImpl, "newPushBuilder", "()Ljakarta/servlet/http/PushBuilder;") => Op::Null,
            (PushBuilder, "method" | "queryString" | "sessionId" | "removeHeader" | "path", "(Ljava/lang/String;)Ljakarta/servlet/http/PushBuilder;") => Op::Abstract,
            (PushBuilder, "setHeader" | "addHeader", "(Ljava/lang/String;Ljava/lang/String;)Ljakarta/servlet/http/PushBuilder;") => Op::Abstract,
            (PushBuilder, "push", "()V") => Op::Abstract,
            (PushBuilder, "getMethod" | "getQueryString" | "getSessionId" | "getPath", GET_STRING) => Op::Abstract,
            (PushBuilder, "getHeaderNames", "()Ljava/util/Set;") => Op::Abstract,
            (PushBuilder, "getHeader", QUERY_STRING) => Op::Abstract,
            (Http, "doTrace", HTTP_SERVICE) => Op::TraceDisabled,
            (Request | RequestImpl, "getParameter", QUERY_STRING) => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::FIRST)),
            (Request | RequestImpl, "getParameterValues", "(Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::VALUES)),
            (Request | RequestImpl, "getParameterNames", ENUMERATION) => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::NAMES)),
            (Request | RequestImpl, "getParameterMap", "()Ljava/util/Map;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::MAP)),
            (Request | RequestImpl, "getCharacterEncoding", GET_STRING) => Op::Text(abi::SERVLET_REQUEST_ENCODING, false),
            (Request | RequestImpl, "getProtocol", GET_STRING) => Op::Text(abi::servlet_request_origin::PROTOCOL, false),
            (Request, "getRequestId", GET_STRING) => Op::Abstract,
            (Request, "getProtocolRequestId", GET_STRING) => Op::Abstract,
            (Request, "getServletConnection", CONNECTION) => Op::Abstract,
            (RequestImpl, "getRequestId", GET_STRING) => Op::RequestIdentity(request_identity::Method::Id),
            (RequestImpl, "getProtocolRequestId", GET_STRING) => Op::RequestIdentity(request_identity::Method::ProtocolId),
            (RequestImpl, "getServletConnection", CONNECTION) => Op::RequestIdentity(request_identity::Method::Connection),
            (Connection, "getConnectionId" | "getProtocol" | "getProtocolConnectionId", GET_STRING) => Op::Abstract,
            (Connection, "isSecure", "()Z") => Op::Abstract,
            (ConnectionImpl, "getConnectionId", GET_STRING) => Op::Field(0),
            (ConnectionImpl, "getProtocol", GET_STRING) => Op::Field(1),
            (ConnectionImpl, "getProtocolConnectionId", GET_STRING) => Op::EmptyString,
            (ConnectionImpl, "isSecure", "()Z") => Op::Field(2),
            (Request | RequestImpl, "getScheme", GET_STRING) => Op::Text(abi::servlet_request_origin::SCHEME, false),
            (Request | RequestImpl, "getServerName", GET_STRING) => Op::Text(abi::servlet_request_origin::SERVER_NAME, false),
            (Request | RequestImpl, "getRemoteAddr" | "getRemoteHost", GET_STRING) => Op::Text(abi::servlet_request_origin::REMOTE_ADDR, false),
            (Request | RequestImpl, "getLocalAddr", GET_STRING) => Op::Text(abi::servlet_request_origin::LOCAL_ADDR, false),
            (Request | RequestImpl, "getLocalName", GET_STRING) => Op::Text(abi::servlet_request_origin::LOCAL_NAME, false),
            (Request | RequestImpl, "getServerPort", "()I") => Op::RequestOrigin(request_origin::Method::Number(abi::servlet_request_origin::SERVER_PORT)),
            (Request | RequestImpl, "getRemotePort", "()I") => Op::RequestOrigin(request_origin::Method::Number(abi::servlet_request_origin::REMOTE_PORT)),
            (Request | RequestImpl, "getLocalPort", "()I") => Op::RequestOrigin(request_origin::Method::Number(abi::servlet_request_origin::LOCAL_PORT)),
            (Request, "isSecure", "()Z") => Op::Abstract,
            (RequestImpl, "isSecure", "()Z") => Op::RequestOrigin(request_origin::Method::Number(abi::servlet_request_origin::SECURE)),
            (Request | RequestImpl, "getContentType", GET_STRING) => Op::Text(abi::SERVLET_REQUEST_CONTENT_TYPE, false),
            (Request | RequestImpl, "getContentLength", "()I") => Op::ContentLength(false),
            (Request | RequestImpl, "getContentLengthLong", "()J") => Op::ContentLength(true),
            (Request | RequestImpl, "getLocale", "()Ljava/util/Locale;") => Op::RequestHeader(request_headers::Method::Locale(false)),
            (Request | RequestImpl, "getLocales", ENUMERATION) => Op::RequestHeader(request_headers::Method::Locale(true)),
            (Request | RequestImpl, "setCharacterEncoding", SET_STRING) => Op::Parameters(parameters::Method::SetEncoding(false)),
            (Request, "setCharacterEncoding", "(Ljava/nio/charset/Charset;)V") => Op::Parameters(parameters::Method::DefaultCharset),
            (RequestImpl, "setCharacterEncoding", "(Ljava/nio/charset/Charset;)V") => Op::Parameters(parameters::Method::SetEncoding(true)),
            (Request | RequestImpl, "getInputStream", "()Ljakarta/servlet/ServletInputStream;") => Op::GetInput(false),
            (Request | RequestImpl, "getReader", GET_READER) => Op::GetInput(true),
            (Request | RequestImpl | Context | ContextImpl | Session | SessionImpl, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => {
                Op::Attribute(attributes::Operation::Get)
            },
            (Request | RequestImpl | Context | ContextImpl | Session | SessionImpl, "setAttribute", "(Ljava/lang/String;Ljava/lang/Object;)V") => {
                Op::Attribute(attributes::Operation::Set)
            },
            (Request | RequestImpl | Context | ContextImpl | Session | SessionImpl, "removeAttribute", SET_STRING) => Op::Attribute(attributes::Operation::Remove),
            (Request | RequestImpl | Context | ContextImpl | Session | SessionImpl, "getAttributeNames", ENUMERATION) => Op::Attribute(attributes::Operation::Names),
            (Session | SessionImpl, "getServletContext", CONTEXT) => Op::Field(abi::SESSION_CONTEXT_FIELD),
            (Session | SessionImpl, "getValue", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::Attribute(attributes::Operation::Get),
            (Session | SessionImpl, "putValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::Attribute(attributes::Operation::Set),
            (Session | SessionImpl, "removeValue", SET_STRING) => Op::Attribute(attributes::Operation::Remove),
            (Session | SessionImpl, "getValueNames", "()[Ljava/lang/String;") => Op::Attribute(attributes::Operation::NamesArray),
            (Session | SessionImpl, "getId", GET_STRING) => Op::Session(sessions::Operation::Id),
            (Session, "getAccessor", SESSION_ACCESSOR) => Op::Null,
            (SessionImpl, "getAccessor", SESSION_ACCESSOR) => Op::Session(sessions::Operation::Accessor),
            (SessionAccessor, "access", SESSION_CONSUMER) => Op::Abstract,
            (SessionAccessorImpl, "access", SESSION_CONSUMER) => Op::Session(sessions::Operation::Access),
            (Session | SessionImpl, "getCreationTime", "()J") => Op::Session(sessions::Operation::State(abi::SESSION_CREATED)),
            (Session | SessionImpl, "getLastAccessedTime", "()J") => Op::Session(sessions::Operation::State(abi::SESSION_ACCESSED)),
            (Session | SessionImpl, "getMaxInactiveInterval", "()I") => Op::Session(sessions::Operation::State(abi::SESSION_INTERVAL)),
            (Session | SessionImpl, "setMaxInactiveInterval", "(I)V") => Op::Session(sessions::Operation::State(abi::SESSION_SET_INTERVAL)),
            (Session | SessionImpl, "isNew", "()Z") => Op::Session(sessions::Operation::State(abi::SESSION_NEW)),
            (Session | SessionImpl, "invalidate", "()V") => Op::Session(sessions::Operation::State(abi::SESSION_INVALIDATE)),
            (HttpRequest | RequestImpl, "getSession", "()Ljakarta/servlet/http/HttpSession;" | "(Z)Ljakarta/servlet/http/HttpSession;") => Op::Session(sessions::Operation::Get),
            (HttpRequest | RequestImpl, "getPart", "(Ljava/lang/String;)Ljakarta/servlet/http/Part;") => Op::Multipart(multipart::Method::Get(true)),
            (HttpRequest | RequestImpl, "getParts", "()Ljava/util/Collection;") => Op::Multipart(multipart::Method::Get(false)),
            (Part | PartImpl, "getName", GET_STRING) => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::NAME)),
            (Part | PartImpl, "getSubmittedFileName", GET_STRING) => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::FILENAME)),
            (Part | PartImpl, "getContentType", GET_STRING) => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::CONTENT_TYPE)),
            (Part | PartImpl, "getHeader", QUERY_STRING) => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::HEADER)),
            (Part | PartImpl, "getHeaders", "(Ljava/lang/String;)Ljava/util/Collection;") => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::HEADERS)),
            (Part | PartImpl, "getHeaderNames", "()Ljava/util/Collection;") => Op::Multipart(multipart::Method::Text(abi::servlet_multipart::HEADER_NAMES)),
            (Part | PartImpl, "getSize", "()J") => Op::Multipart(multipart::Method::Action(abi::servlet_multipart::SIZE)),
            (Part | PartImpl, "delete", "()V") => Op::Multipart(multipart::Method::Action(abi::servlet_multipart::DELETE)),
            (Part | PartImpl, "write", SET_STRING) => Op::Multipart(multipart::Method::Action(abi::servlet_multipart::WRITE)),
            (Part | PartImpl, "getInputStream", "()Ljava/io/InputStream;") => Op::Multipart(multipart::Method::Action(abi::servlet_multipart::OPEN)),
            (PartInput, "read", "()I") => Op::Multipart(multipart::Method::Read { array: false, range: false }),
            (PartInput, "read", "([B)I" | "([BII)I") => Op::Multipart(multipart::Method::Read { array: true, range: descriptor == "([BII)I" }),
            (PartInput, "available", "()I") => Op::Multipart(multipart::Method::Available),
            (PartInput, "close", "()V") => Op::Multipart(multipart::Method::Close),
            (HttpRequest | RequestImpl, "getRequestedSessionId", GET_STRING) => Op::Session(sessions::Operation::Text(abi::SESSION_REQUESTED_ID)),
            (HttpRequest | RequestImpl, "changeSessionId", GET_STRING) => Op::Session(sessions::Operation::Text(abi::SESSION_ROTATE_ID)),
            (HttpRequest | RequestImpl, "isRequestedSessionIdValid", "()Z") => Op::Session(sessions::Operation::State(abi::SESSION_REQUESTED_VALID)),
            (HttpRequest | RequestImpl, "isRequestedSessionIdFromCookie", "()Z") => Op::Session(sessions::Operation::State(abi::SESSION_REQUESTED_COOKIE)),
            (HttpRequest | RequestImpl, "isRequestedSessionIdFromURL" | "isRequestedSessionIdFromUrl", "()Z") => Op::Session(sessions::Operation::State(abi::SESSION_REQUESTED_URL)),
            (InputImpl, "read", "()I") => Op::ReadBody {
                array: false,
                range: false,
                fill: false,
            },
            (InputImpl, "read", "([B)I") => Op::ReadBody {
                array: true,
                range: false,
                fill: false,
            },
            (InputImpl, "read" | "readNBytes", "([BII)I") => Op::ReadBody {
                array: true,
                range: true,
                fill: name == "readNBytes",
            },
            (InputImpl, "readAllBytes", "()[B") => Op::ReadAll(false),
            (Input | InputImpl, "read", "(Ljava/nio/ByteBuffer;)I") => Op::ReadByteBuffer,
            (Input | InputImpl, "readLine", "([BII)I") => Op::ReadLine,
            (Input, "<init>", "()V") => Op::Noop,
            (Input | InputImpl, "setReadListener", "(Ljakarta/servlet/ReadListener;)V") => Op::ReadListener,
            (ReadListener, "onDataAvailable" | "onAllDataRead", "()V") => Op::Abstract,
            (ReadListener, "onError", "(Ljava/lang/Throwable;)V") => Op::Abstract,
            (InputImpl, "readNBytes", "(I)[B") => Op::ReadAll(true),
            (InputImpl, "available", "()I") => Op::BodyState(abi::SERVLET_BODY_AVAILABLE),
            (Input | InputImpl, "isFinished", "()Z") => Op::BodyState(abi::SERVLET_BODY_FINISHED),
            (Input | InputImpl, "isReady", "()Z") => Op::BodyReady,
            (InputImpl, "close", "()V") => Op::BodyState(abi::SERVLET_BODY_CLOSE),
            (RequestImpl, "restMatrix", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_MATRIX, true),
            (RequestImpl, "restMatrixValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_MATRIX_VALUES)),
            (RequestImpl, "restEncodedMatrix", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_ENCODED_MATRIX, true),
            (RequestImpl, "restEncodedMatrixValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_ENCODED_MATRIX_VALUES)),
            (RequestImpl, "restEncodedPath", "(Ljakarta/servlet/http/HttpServletRequest;II)Ljava/lang/String;") => Op::RestEncodedPath,
            (RequestImpl, "restEncodedQuery", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_ENCODED_QUERY, true),
            (RequestImpl, "restEncodedQueryValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_ENCODED_QUERY_VALUES)),
            (RequestImpl, "restQueryValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_QUERY_VALUES)),
            (RequestImpl, "restFormValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_FORM_VALUES)),
            (RequestImpl, "restEncodedFormValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_ENCODED_FORM_VALUES)),
            (RequestImpl, "restHeaderValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_HEADER_VALUES)),
            (RequestImpl, "restCookieValues", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;") => Op::Parameters(parameters::Method::Get(abi::servlet_parameters::REST_COOKIE_VALUES)),
            (RequestImpl, "restQuery", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::SERVLET_PARAMETER, true),
            (RequestImpl, "restCookie", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_COOKIE, true),
            (RequestImpl, "restForm", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_FORM, true),
            (RequestImpl, "restEncodedForm", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/String;") => Op::Text(abi::REST_ENCODED_FORM, true),
            (RequestImpl, "selectResource", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I") => Op::RestResourceIndex,
            (ResponseImpl, "restSse", "()Ljakarta/ws/rs/sse/Sse;") => Op::RestEvents,
            (ResponseImpl, "restEventSink", "(Ljakarta/servlet/http/HttpServletResponse;)Ljakarta/ws/rs/sse/SseEventSink;") => Op::RestEvents,
            (ResponseImpl, "restEventFinish", "(Ljakarta/ws/rs/sse/SseEventSink;)V") => Op::RestEvents,
            (RequestImpl, "prepareRestConverter", "(Ljava/lang/reflect/Method;ILjava/lang/String;Z)[Ljava/lang/Object;") => Op::RestConverter,
            (RequestImpl, "prepareRestConstructor", "(Ljava/lang/reflect/Constructor;ILjava/lang/String;Z)[Ljava/lang/Object;") => Op::RestConverter,
            (RequestImpl, "prepareRestSetter", "(Ljava/lang/reflect/Method;ILjava/lang/String;Z)[Ljava/lang/Object;") => Op::RestConverter,
            (RequestImpl, "prepareRestField", "(Ljava/lang/reflect/Field;ILjava/lang/String;Z)[Ljava/lang/Object;") => Op::RestConverter,
            (RequestImpl, "convertRestParameter", "([Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;") => Op::RestConverter,
            (RequestImpl, "readRestEntity", "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/reflect/Method;ILjava/lang/String;)[Ljava/lang/Object;") => Op::RestReadEntity,
            (ResponseImpl, "writeRestResponse", "(Ljakarta/ws/rs/core/Response;Ljakarta/servlet/http/HttpServletResponse;Ljava/lang/String;Ljava/lang/reflect/Method;Z)V") => Op::RestWriteResponse,
            (RequestImpl, "selectResponseMedia", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;") => Op::RestResponseMedia,
            (HttpRequest | RequestImpl, "getHeader", QUERY_STRING) => {
                Op::Text(abi::SERVLET_HEADER_VALUE, true)
            },
            (HttpRequest | RequestImpl, "getHeaderNames", ENUMERATION) => Op::RequestHeader(request_headers::Method::Names),
            (HttpRequest, "getAuthType" | "getRemoteUser", GET_STRING) => Op::Abstract,
            (RequestImpl, "getAuthType", GET_STRING) => Op::Text(abi::servlet_authentication::AUTH_TYPE, false),
            (RequestImpl, "getRemoteUser", GET_STRING) => Op::Text(abi::servlet_authentication::REMOTE_USER, false),
            (HttpRequest, "getUserPrincipal", "()Ljava/security/Principal;") => Op::Abstract,
            (RequestImpl, "getUserPrincipal", "()Ljava/security/Principal;") => Op::Authentication(authentication::Method::Principal),
            (PrincipalImpl, "getName" | "toString", GET_STRING) => Op::Field(0),
            (HttpRequest, "isUserInRole", "(Ljava/lang/String;)Z") => Op::Abstract,
            (RequestImpl, "isUserInRole", "(Ljava/lang/String;)Z") => Op::Authentication(authentication::Method::Role),
            (HttpRequest, "authenticate", "(Ljakarta/servlet/http/HttpServletResponse;)Z") => Op::Abstract,
            (HttpRequest, "login", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::Abstract,
            (HttpRequest, "logout", "()V") => Op::Abstract,
            (RequestImpl, "authenticate", "(Ljakarta/servlet/http/HttpServletResponse;)Z") => Op::ProgramAuthentication(program_authentication::Method::Authenticate),
            (RequestImpl, "login", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::ProgramAuthentication(program_authentication::Method::Login),
            (RequestImpl, "logout", "()V") => Op::ProgramAuthentication(program_authentication::Method::Logout),
            (HttpRequest | RequestImpl, "getHeaders", "(Ljava/lang/String;)Ljava/util/Enumeration;") => Op::RequestHeader(request_headers::Method::Values),
            (HttpRequest | RequestImpl, "getIntHeader", "(Ljava/lang/String;)I") => Op::RequestHeader(request_headers::Method::Integer),
            (HttpRequest | RequestImpl, "getDateHeader", "(Ljava/lang/String;)J") => Op::RequestHeader(request_headers::Method::Date),
            (HttpRequest | RequestImpl, "getRequestURL", "()Ljava/lang/StringBuffer;") => Op::RequestOrigin(request_origin::Method::Url),
            (HttpRequest, "isTrailerFieldsReady", "()Z") => Op::RequestTrailers(trailers::Operation::DefaultReady),
            (HttpRequest, "getTrailerFields", "()Ljava/util/Map;") => Op::RequestTrailers(trailers::Operation::DefaultMap),
            (RequestImpl, "isTrailerFieldsReady", "()Z") => Op::BodyState(abi::SERVLET_BODY_TRAILERS_READY),
            (RequestImpl, "getTrailerFields", "()Ljava/util/Map;") => Op::RequestTrailers(trailers::Operation::Read),
            (HttpRequest | RequestImpl, "getMethod", GET_STRING) => {
                Op::Text(abi::SERVLET_METHOD, false)
            },
            (HttpRequest | RequestImpl, "getRequestURI", GET_STRING) => {
                Op::Text(abi::SERVLET_URI, false)
            },
            (HttpRequest | RequestImpl, "getQueryString", GET_STRING) => {
                Op::Text(abi::SERVLET_QUERY, false)
            },
            (HttpRequest | RequestImpl, "getServletPath", GET_STRING) => {
                Op::Text(abi::SERVLET_PATH, false)
            },
            (HttpRequest | RequestImpl, "getPathInfo", GET_STRING) => {
                Op::Text(abi::SERVLET_PATH_INFO, false)
            },
            (HttpRequest, "getPathTranslated", GET_STRING) => Op::Abstract,
            (RequestImpl, "getPathTranslated", GET_STRING) => Op::PathTranslated,
            (HttpRequest | RequestImpl, "getContextPath", GET_STRING) => {
                Op::Text(abi::SERVLET_REQUEST_CONTEXT_PATH, false)
            },
            (Response | ResponseImpl, "getWriter", "()Ljava/io/PrintWriter;") => Op::GetWriter,
            (Response | ResponseImpl, "getOutputStream", "()Ljakarta/servlet/ServletOutputStream;") => Op::GetOutputStream,
            (Response | ResponseImpl, "getContentType", GET_STRING) => Op::Text(abi::SERVLET_CONTENT_TYPE, false),
            (Response | ResponseImpl, "getCharacterEncoding", GET_STRING) => Op::Text(abi::SERVLET_RESPONSE_ENCODING, false),
            (Response, "getLocale", "()Ljava/util/Locale;") => Op::Abstract,
            (Response, "setLocale", "(Ljava/util/Locale;)V") => Op::Abstract,
            (ResponseImpl, "getLocale", "()Ljava/util/Locale;") => Op::ResponseLocale(response_locale::Method::Get),
            (ResponseImpl, "setLocale", "(Ljava/util/Locale;)V") => Op::ResponseLocale(response_locale::Method::Set),
            (HttpResponse, "setTrailerFields", SET_TRAILER_FIELDS) => Op::ResponseTrailers(response_trailers::Method::DefaultSet),
            (HttpResponse, "getTrailerFields", GET_TRAILER_FIELDS) => Op::Null,
            (ResponseImpl, "setTrailerFields", SET_TRAILER_FIELDS) => Op::ResponseTrailers(response_trailers::Method::Set),
            (ResponseImpl, "getTrailerFields", GET_TRAILER_FIELDS) => Op::ResponseTrailers(response_trailers::Method::Get),
            (Response | ResponseImpl, "setContentLength", "(I)V") => Op::ResponseOutput(abi::SERVLET_OUTPUT_LENGTH),
            (Response | ResponseImpl, "setContentLengthLong", "(J)V") => Op::ResponseOutput(abi::SERVLET_OUTPUT_LENGTH),
            (Response | ResponseImpl, "resetBuffer", "()V") => Op::ResponseOutput(abi::SERVLET_OUTPUT_RESET_BUFFER),
            (Response | ResponseImpl, "reset", "()V") => Op::ResponseOutput(abi::SERVLET_OUTPUT_RESET),
            (Response | ResponseImpl, "getBufferSize", "()I") => Op::ResponseOutput(abi::SERVLET_OUTPUT_GET_BUFFER_SIZE),
            (Response | ResponseImpl, "setBufferSize", "(I)V") => Op::ResponseOutput(abi::SERVLET_OUTPUT_SET_BUFFER_SIZE),
            (Response | ResponseImpl, "setContentType", SET_STRING) => Op::Parameters(parameters::Method::ResponseText(abi::SERVLET_RESPONSE_MEDIA_TYPE, false)),
            (Response | ResponseImpl, "setCharacterEncoding", SET_STRING) => Op::Parameters(parameters::Method::ResponseText(abi::SERVLET_RESPONSE_CHARSET, false)),
            (ResponseImpl, "setCharacterEncoding", "(Ljava/nio/charset/Charset;)V") => Op::Parameters(parameters::Method::ResponseText(abi::SERVLET_RESPONSE_CHARSET, true)),
            (Response, "setCharacterEncoding", "(Ljava/nio/charset/Charset;)V") => Op::Parameters(parameters::Method::DefaultResponseCharset),
            (Response | ResponseImpl, "isCommitted", "()Z") => Op::IsCommitted,
            (Response | ResponseImpl, "flushBuffer", "()V") => Op::Flush,
            (HttpResponse | ResponseImpl, "setHeader", SET_HEADER) => Op::Header(0),
            (HttpResponse | ResponseImpl, "addHeader", SET_HEADER) => Op::Header(1),
            (HttpResponse | ResponseImpl, "containsHeader", "(Ljava/lang/String;)Z") => Op::ResponseHeader(response_headers::Method::Contains),
            (HttpResponse | ResponseImpl, "getHeader", QUERY_STRING) => Op::Text(abi::SERVLET_RESPONSE_HEADER_VALUE, true),
            (HttpResponse | ResponseImpl, "getHeaderNames", "()Ljava/util/Collection;") => Op::ResponseHeader(response_headers::Method::Names),
            (HttpResponse | ResponseImpl, "getHeaders", "(Ljava/lang/String;)Ljava/util/Collection;") => Op::ResponseHeader(response_headers::Method::Values),
            (HttpResponse | ResponseImpl, "setDateHeader" | "addDateHeader", "(Ljava/lang/String;J)V") => Op::ResponseHeader(response_headers::Method::Number { append: name == "addDateHeader", integer: false }),
            (HttpResponse | ResponseImpl, "setIntHeader" | "addIntHeader", "(Ljava/lang/String;I)V") => Op::ResponseHeader(response_headers::Method::Number { append: name == "addIntHeader", integer: true }),
            (HttpResponse | ResponseImpl, "setStatus", "(I)V" | "(ILjava/lang/String;)V") => Op::Status(false),
            (HttpResponse | ResponseImpl, "getStatus", "()I") => Op::Status(true),
            (HttpResponse | ResponseImpl, "sendError", "(I)V" | "(ILjava/lang/String;)V") => Op::SendError(descriptor != "(I)V"),
            (HttpResponse | ResponseImpl, "encodeURL" | "encodeRedirectURL" | "encodeUrl" | "encodeRedirectUrl", QUERY_STRING) => Op::Session(sessions::Operation::EncodeUrl),
            (HttpResponse | ResponseImpl, "sendRedirect", "(Ljava/lang/String;IZ)V") => Op::Redirect,
            (HttpResponse, "sendRedirect", SET_STRING | "(Ljava/lang/String;I)V" | "(Ljava/lang/String;Z)V") => Op::RedirectDefault {
                status: descriptor == "(Ljava/lang/String;I)V",
                clear: descriptor == "(Ljava/lang/String;Z)V",
            },
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(el::operation_signatures(class))
            .chain(tag_info::operation_signatures(class))
            .chain(tag_attribute::operation_signatures(class))
            .chain(tag_library::operation_signatures(class))
            .chain(jstl_config::operation_signatures(class))
            .chain(jstl_conditional::operation_signatures(class))
            .chain(jstl_locale::operation_signatures(class))
            .chain(jstl_expression::operation_signatures(class))
            .chain(jstl_permitted::operation_signatures(class))
            .chain(jstl_script_free::operation_signatures(class))
            .chain(jstl_loop::operation_signatures(class))
            .chain(tag_data::operation_signatures(class))
            .chain(jsp_tags::signatures(class))
            .chain(output::Method::operation_signatures(class))
            .chain(
                class
                    .wrapped_api()
                    .into_iter()
                    .flat_map(Self::operation_signatures),
            )
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        let operation = if let Some(operation) = Self::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = el::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = tag_info::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = tag_attribute::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = tag_library::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_config::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_conditional::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_locale::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_expression::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_permitted::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_script_free::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jstl_loop::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = tag_data::operation(class, name, descriptor) {
            operation
        } else if let Some(operation) = jsp_tags::find(class, name, descriptor) {
            operation
        } else if let Some(method) = output::Method::find(class, name, descriptor) {
            Op::OutputStream(method)
        } else {
            let api = class.wrapped_api()?;
            let inherited = Self::operation(api, name, descriptor)?;
            if class != RestrictedContext {
                Op::Delegate(api)
            } else if matches!(inherited, Op::Parameters(parameters::Method::ContextCharset(_))) {
                inherited
            } else {
                match name {
                    "setInitParameter"
                    | "addServlet"
                    | "addJspFile"
                    | "createServlet"
                    | "getServletRegistration"
                    | "getServletRegistrations"
                    | "addFilter"
                    | "createFilter"
                    | "getFilterRegistration"
                    | "getFilterRegistrations"
                    | "getSessionCookieConfig"
                    | "setSessionTrackingModes"
                    | "addListener"
                    | "createListener"
                    | "declareRoles"
                    | "setSessionTimeout"
                    | "setRequestCharacterEncoding"
                    | "setResponseCharacterEncoding" => Op::RestrictedContext,
                    // Use Servlet 6 read access for all descriptors, including
                    // legacy javax applications. Registration remains restricted.
                    _ => Op::Delegate(api),
                }
            }
        };
        let abstract_api = matches!(
            class,
            Servlet
                | Config
                | SqlResult
                | LoopTagStatus
                | JspConfig
                | JspGroup
                | Taglib
                | Context
                | Registration
                | RegistrationDynamic
                | ServletRegistration
                | ServletRegistrationDynamic
                | FilterRegistration
                | FilterRegistrationDynamic
                | Request
                | HttpRequest
                | AsyncContext
                | Part
                | Session
                | Response
                | HttpResponse
                | Input
        ) && !matches!(
            operation,
            Op::Null
                | Op::RedirectDefault { .. }
                | Op::ReadByteBuffer
                | Op::ReadLine
                | Op::Dispatch(dispatch::Operation::DefaultMapping)
                | Op::Super(_)
                | Op::RequestTrailers(_)
                | Op::ResponseTrailers(_)
                | Op::Parameters(
                    parameters::Method::DefaultCharset
                        | parameters::Method::ContextCharset(_)
                        | parameters::Method::DefaultResponseCharset
                )
        ) && !(class == Input && name == "<init>");
        let flags = if matches!(operation, Op::TagAncestor) {
            PUBLIC | STATIC | FINAL
        } else if class == TagExtraInfo && matches!(name, "setTagInfo" | "getTagInfo") {
            PUBLIC | FINAL
        } else if class == JstlPermitted && name == "validate" {
            PUBLIC | crate::java::classfile::SYNCHRONIZED
        } else if class == JstlLoopSupport && matches!(name, "getDelims" | "validateBegin" | "validateEnd" | "validateStep") {
            PROTECTED
        } else if class == JstlLoopSupport && matches!(name, "next" | "hasNext" | "prepare")
            || class == JstlConditional && name == "condition" {
            PROTECTED | ABSTRACT
        } else if matches!(class, JstlLocaleSupport | JstlConfig) && name != "<init>"
            || class == TagAttributeInfo && name == "getIdAttribute"
            || class == JspFactory && matches!(name, "getDefaultFactory" | "setDefaultFactory")
            || class == ElFactory && name == "newInstance"
            || class == ElManager && name == "getExpressionFactory"
            || matches!(class, ElIndex | ElEval | DispatcherType | MappingMatch | SessionTrackingMode)
            || matches!(operation, Op::Parameters(parameters::Method::Get(mode)) if abi::servlet_parameters::is_rest_values(mode))
            || matches!(operation, Op::EscapeXml | Op::JstlFunction(_) | Op::WriteOut | Op::FormatMessage | Op::FormatLocale(_) | Op::SqlControl(_) | Op::DataSource(sql_source::Method::Resolve | sql_source::Method::Create | sql_source::Method::Isolation) | Op::ReadRows | Op::ResultSupport(_) | Op::RestResponseMedia | Op::RestEvents | Op::RestConverter | Op::RestReadEntity | Op::RestWriteResponse | Op::RestResourceIndex | Op::RestEncodedPath | Op::Text(abi::SERVLET_PARAMETER | abi::REST_COOKIE | abi::REST_FORM | abi::REST_ENCODED_FORM | abi::REST_MATRIX | abi::REST_ENCODED_MATRIX | abi::REST_ENCODED_QUERY, true))
        {
            PUBLIC | STATIC
        } else if abstract_api
            || matches!(
                operation,
                Op::Abstract | Op::OutputStream(output::Method::Abstract)
            )
        {
            PUBLIC | ABSTRACT
        } else if matches!(class, Http | JspBase)
            && (matches!(operation, Op::LastModified | Op::SensitiveHeader)
                || name.starts_with("do")
                || name == "service" && descriptor == HTTP_SERVICE)
        {
            PROTECTED
        } else if matches!(operation, Op::PassFilter)
            || class == SimpleTagSupport && matches!(name, "getJspContext" | "getJspBody")
            || matches!(class, Input | Output | JspWriter | BodyContent | TagLibraryInfo) && name == "<init>"
        {
            PROTECTED
        } else {
            PUBLIC
        };
        let flags = if matches!(
            operation,
            Op::Constraint(constraints::Method::Transport | constraints::Method::Full)
                | Op::ContextSettings(context_settings::Method::DeclareRoles)
                | Op::Registration(
                    registration::Method::ServletMappings(true)
                        | registration::Method::AddFilterMappings(_)
                )
        ) || class == RestrictedContext && name == "declareRoles"
            || class == ElLambdaExpression && name == "invoke" {
            flags | VARARGS
        } else {
            flags
        };
        let operation = if flags & ABSTRACT != 0 {
            Op::Abstract
        } else {
            operation
        };
        Some(Self { operation, flags })
    }
}
