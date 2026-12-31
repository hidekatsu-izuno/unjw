use super::constant_dynamic::api as bootstraps;
use std::io::{Read, Seek};

pub(super) mod access_flags;
pub(super) mod call_site;
mod char_sequence;
pub(super) mod character;
mod class_value;
pub(super) mod comparator;
pub(super) mod configuration;
pub(super) mod environment;
pub(super) mod functional;
mod hex_format;
pub(super) mod instrumentation;
pub(super) mod layer;
pub(super) mod lookup;
pub(super) mod management;
mod math;
pub(super) mod method_handle;
pub(super) mod mh_proxies;
pub(super) mod lambda_metafactory;
pub(super) mod method_type;
mod modifier;
pub(super) mod module;
pub(super) mod module_metadata;
pub(super) mod module_reader;
pub(super) mod native_library;
mod runtime_version;
mod objects;
pub(super) mod package;
pub(super) mod predicate;
pub(super) mod scoped;
mod walker;
pub(super) mod template;
pub(super) mod var_handle;

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, MethodRef, NATIVE, PUBLIC, STATIC};
use crate::java::module_descriptor::DirectiveKind;
use crate::wasm::archive_runtime::{Import, string_case as case};

use super::{
    Body, Value,
    boxing::{Primitive, exact, min_max},
    classes::OBJECT,
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
    standard,
    threads::shutdown,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    AccessController,
    CharSequence,
    Instrumentation,
    ArchiveInstrumentation,
    ClassDefinition,
    CharacterSubset,
    UnicodeBlock,
    UnicodeScript,
    Walker, WalkerOption, StackFrame, FrameImpl,
    ClassValue,
    FormatProcessor,
    Template,
    TemplateProcessor,
    TemplateLinkage,
    TemplateProcessorImpl,
    TemplateImpl,
    SimpleTemplate,
    ScopedValue,
    ScopedCarrier,
    ClassFileTransformer,
    Math,
    StrictMath,
    StringConcatFactory,
    ObjectMethods,
    SwitchBootstraps,
    ExactConversionsSupport,
    Package,
    Module,
    ModuleLayer,
    LayerController,
    ComposedModuleFinder,
    PathModuleFinder,
    Configuration,
    ResolvedModule,
    ModuleReference,
    ModuleReferenceImpl,
    ModuleFinder,
    SystemModuleFinder,
    ModuleReader,
    ArchiveModuleReader,
    ModuleBuilder,
    ModuleDescriptor,
    ModuleDirective(DirectiveKind),
    ModuleModifier(module_metadata::ModifierClass),
    ModuleVersion,
    Access(access_flags::Class),
    ReflectModifier,
    Runtime,
    RuntimeVersion,
    MethodHandlesLookup,
    LookupClassOption,
    MethodHandles,
    LambdaMetafactory,
    LambdaProxyHandler,
    MethodHandleProxies,
    MethodHandleProxyHandler,
    ConstantBootstraps,
    VarHandle,
    AdaptedVarHandle,
    ArrayVarHandle,
    VarHandleDesc,
    VarHandleAccessMode,
    ByteBufferVarHandle,
    ByteArrayVarHandle,
    FieldVarHandle,
    SegmentVarHandle,
    SwitchPoint,
    CallSite,
    ConstantCallSite,
    MutableCallSite,
    VolatileCallSite,
    MethodHandle,
    MethodHandleInfo,
    HandleInfoImpl,
    MethodType,
    KeyComparator,
    ChainedComparator,
    NullComparator,
    FunctionAdapter(functional::Kind),
    PredicateAdapter(predicate::Kind),
    HexFormat,
    OrderComparator(comparator::order::Kind),
    Management(management::Class),
    EnvironmentMap,
}

impl Class {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        Self::ALL
            .iter()
            .copied()
            .chain(
                management::jmx::extensions()
                    .map(|k| Self::Management(management::Class::Jmx(k))),
            )
            .chain(
                management::telemetry::signals::classes()
                    .chain(management::telemetry::values::classes())
                    .map(|k| Self::Management(management::Class::Telemetry(k))),
            )
            .chain(
                management::rmi::Class::ALL
                    .iter()
                    .copied()
                    .map(|k| Self::Management(management::Class::Rmi(k))),
            )
    }
    const ALL: &[Self] = &[
        Self::AccessController,
        Self::EnvironmentMap,
        Self::CharSequence,
        Self::Instrumentation,
        Self::ArchiveInstrumentation,
        Self::ClassDefinition,
        Self::CharacterSubset,
        Self::UnicodeBlock,
        Self::UnicodeScript,
        Self::Walker, Self::WalkerOption, Self::StackFrame, Self::FrameImpl,
        Self::ClassValue,
        Self::FormatProcessor,
        Self::Template,
        Self::TemplateProcessor,
        Self::TemplateLinkage,
        Self::TemplateProcessorImpl,
        Self::TemplateImpl,
        Self::SimpleTemplate,
        Self::ScopedValue,
        Self::ScopedCarrier,
        Self::ClassFileTransformer,
        Self::Math,
        Self::StrictMath,
        Self::StringConcatFactory,
        Self::ObjectMethods,
        Self::SwitchBootstraps,
        Self::ExactConversionsSupport,
        Self::Package,
        Self::Module,
        Self::ModuleLayer,
        Self::LayerController,
        Self::ComposedModuleFinder,
        Self::PathModuleFinder,
        Self::Configuration,
        Self::ResolvedModule,
        Self::ModuleReference,
        Self::ModuleReferenceImpl,
        Self::ModuleFinder,
        Self::SystemModuleFinder,
        Self::ModuleReader,
        Self::ArchiveModuleReader,
        Self::ModuleBuilder,
        Self::ModuleDescriptor,
        Self::ModuleDirective(DirectiveKind::Requires),
        Self::ModuleDirective(DirectiveKind::Exports),
        Self::ModuleDirective(DirectiveKind::Opens),
        Self::ModuleDirective(DirectiveKind::Provides),
        Self::ModuleModifier(module_metadata::ModifierClass::Module),
        Self::ModuleModifier(module_metadata::ModifierClass::Requires),
        Self::ModuleModifier(module_metadata::ModifierClass::Exports),
        Self::ModuleModifier(module_metadata::ModifierClass::Opens),
        Self::ModuleVersion,
        Self::Access(access_flags::Class::Flag),
        Self::Access(access_flags::Class::Location),
        Self::Access(access_flags::Class::Format),
        Self::ReflectModifier,
        Self::Runtime,
        Self::RuntimeVersion,
        Self::MethodHandlesLookup,
        Self::LookupClassOption,
        Self::MethodHandles,
        Self::LambdaMetafactory,
        Self::LambdaProxyHandler,
        Self::MethodHandleProxies,
        Self::MethodHandleProxyHandler,
        Self::ConstantBootstraps,
        Self::VarHandle,
        Self::AdaptedVarHandle,
        Self::ArrayVarHandle,
        Self::VarHandleDesc,
        Self::VarHandleAccessMode,
        Self::ByteBufferVarHandle,
        Self::ByteArrayVarHandle,
        Self::FieldVarHandle,
        Self::SegmentVarHandle,
        Self::SwitchPoint,
        Self::CallSite,
        Self::ConstantCallSite,
        Self::MutableCallSite,
        Self::VolatileCallSite,
        Self::MethodHandle,
        Self::MethodHandleInfo,
        Self::HandleInfoImpl,
        Self::MethodType,
        Self::KeyComparator,
        Self::ChainedComparator,
        Self::NullComparator,
        Self::FunctionAdapter(functional::Kind::Consumer),
        Self::FunctionAdapter(functional::Kind::BiConsumer),
        Self::FunctionAdapter(functional::Kind::IntConsumer),
        Self::FunctionAdapter(functional::Kind::LongConsumer),
        Self::FunctionAdapter(functional::Kind::DoubleConsumer),
        Self::FunctionAdapter(functional::Kind::IntUnaryOperator),
        Self::FunctionAdapter(functional::Kind::LongUnaryOperator),
        Self::FunctionAdapter(functional::Kind::DoubleUnaryOperator),
        Self::FunctionAdapter(functional::Kind::UnaryOperator),
        Self::FunctionAdapter(functional::Kind::BinaryOperator),
        Self::FunctionAdapter(functional::Kind::BiFunction),
        Self::PredicateAdapter(predicate::Kind::Reference),
        Self::PredicateAdapter(predicate::Kind::Pair),
        Self::PredicateAdapter(predicate::Kind::Int),
        Self::PredicateAdapter(predicate::Kind::Long),
        Self::PredicateAdapter(predicate::Kind::Double),
        Self::HexFormat,
        Self::OrderComparator(comparator::order::Kind::Natural),
        Self::OrderComparator(comparator::order::Kind::ReverseNatural),
        Self::OrderComparator(comparator::order::Kind::Wrapper),
        Self::OrderComparator(comparator::order::Kind::CaseInsensitive),
        Self::OrderComparator(comparator::order::Kind::AsciiInsensitive),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Attributes,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttributesBuilder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttributeKey,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttributeType,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttrsImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttrsBuilderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::AttrKeyImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::KeyOrder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Composite,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Bag,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagBuilder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagEntry,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagMeta,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagBuilderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagEntryImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagMetaImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::W3cBag,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::BagWriter,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Propagators,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::PropagatorsImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::NoopPropagator,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TracerProvider,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Tracer,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TracerBuilder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanBuilder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TracerProviderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TracerImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TracerBuilderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanBuilderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::StateBuilder,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::StateBuilderImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Span,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanContext,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Flags,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::State,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Implicit,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Setter,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Getter,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Propagator,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::W3c,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::TraceId,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanId,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::SpanContextImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::FlagsImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::StateImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Context,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::ContextImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Key,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::KeyImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Scope,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::ScopeImpl,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::FixedService,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::CurrentService,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::FixedScheduled,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::CurrentScheduled,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedExecutor,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedRunnable,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedCallable,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedSupplier,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedFunction,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedBiFunction,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedConsumer,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::WrappedBiConsumer,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Global,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Api,
        )),
        Self::Management(management::Class::Telemetry(
            management::telemetry::Class::Noop,
        )),
        Self::Management(management::Class::Factory),
        Self::Management(management::Class::Platform),
        Self::Management(management::Class::Standard),
        Self::Management(management::Class::Extended),
        Self::Management(management::Class::Bean),
        Self::Management(management::Class::ObjectName),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ServerConnection,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ServerFactory,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::PlatformAdapter,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::LoaderRepo)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::PrivateLoader,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::DefaultRepo)),
        Self::Management(management::Class::Jmx(management::jmx::Class::LegacyRepo)),
        Self::Management(management::Class::Jmx(management::jmx::Class::RepoImpl)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Server)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ServerImpl)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ServerNotification)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Query)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Dynamic)),
        Self::Management(management::Class::Jmx(management::jmx::Class::StandardAdapter)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Registration)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Instance)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Record)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Descriptor)),
        Self::Management(management::Class::Jmx(management::jmx::Class::DescriptorRead)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ImmutableDescriptor)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Feature)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Info)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Attribute)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::AttributeList,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::AttributeInfo,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ConstructorInfo,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::OperationInfo,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ParameterInfo,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationInfo,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::Notification)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Timer)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Addressable)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Authenticator)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectionNotification)),
        Self::Management(management::Class::Jmx(management::jmx::Class::JmxPrincipal)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ProviderException)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ServerErrorException)),
        Self::Management(management::Class::Jmx(management::jmx::Class::TargetedNotification)),
        Self::Management(management::Class::Jmx(management::jmx::Class::NotificationResult)),
        Self::Management(management::Class::Jmx(management::jmx::Class::Connector)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorServer)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorServerFactory)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorServerProvider)),
        Self::Management(management::Class::Jmx(management::jmx::Class::SubjectPermission)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorFactory)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ProviderLoader)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorProvider)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ConnectorServerMBean)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ServerForwarder)),
        Self::Management(management::Class::Jmx(management::jmx::Class::ServiceUrl)),
        Self::Management(management::Class::Jmx(management::jmx::Class::TimerMBean)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::TimerNotification,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::TimerEntry)),
        Self::Management(management::Class::Jmx(management::jmx::Class::TimerAlarm)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationListener,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationFilter,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationBroadcaster,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationEmitter,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationSupport,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationEntry,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationMatch,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ServerListener,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::NotificationJob,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ListenerNotFound,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::Exception)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::OperationsException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::MalformedName,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::InstanceNotFound,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::AlreadyExists,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::NotCompliant)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::AttributeNotFound,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::InvalidAttribute,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::Introspection,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ServiceNotFound,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::MBeanException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::RegistrationException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::ReflectionException,
        )),
        Self::Management(management::Class::Jmx(management::jmx::Class::RuntimeBase)),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::RuntimeOperationsException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::RuntimeMBeanException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::RuntimeErrorException,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::BadStringOperation,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::BadBinaryOperation,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::BadAttributeValue,
        )),
        Self::Management(management::Class::Jmx(
            management::jmx::Class::InvalidApplication,
        )),
        Self::Management(management::Class::LockInfo),
        Self::Management(management::Class::MonitorInfo),
        Self::Management(management::Class::ThreadContract),
        Self::Management(management::Class::ThreadBean),
        Self::Management(management::Class::ThreadInfo),
        Self::Management(management::Class::RuntimeContract),
        Self::Management(management::Class::RuntimeBean),
        Self::Management(management::Class::ClassLoadingContract),
        Self::Management(management::Class::ClassLoadingBean),
        Self::Management(management::Class::CompilationContract),
        Self::Management(management::Class::CompilationBean),
        Self::Management(management::Class::PlatformLoggingContract),
        Self::Management(management::Class::PlatformLoggingBean),
        Self::Management(management::Class::MemoryContract),
        Self::Management(management::Class::MemoryBean),
        Self::Management(management::Class::MemoryUsage),
        Self::Management(management::Class::MemoryNotificationInfo),
        Self::Management(management::Class::BufferPoolContract),
        Self::Management(management::Class::BufferPoolBean),
        Self::Management(management::Class::MemoryPoolContract),
        Self::Management(management::Class::MemoryPoolBean),
        Self::Management(management::Class::MemoryType),
        Self::Management(management::Class::MemoryManager),
        Self::Management(management::Class::Collector),
        Self::Management(management::Class::CollectorBean),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::AccessController => "java/security/AccessController",
            Self::CharSequence => "java/lang/CharSequence",
            Self::Instrumentation => "java/lang/instrument/Instrumentation",
            Self::ArchiveInstrumentation => "unjw/internal/ArchiveInstrumentation",
            Self::FormatProcessor => "java/util/FormatProcessor",
            Self::Template => "java/lang/StringTemplate",
            Self::TemplateProcessor => "java/lang/StringTemplate$Processor",
            Self::TemplateLinkage => "java/lang/StringTemplate$Processor$Linkage",
            Self::TemplateProcessorImpl => "unjw/internal/TemplateProcessor",
            Self::TemplateImpl => "java/lang/runtime/StringTemplateImpl",
            Self::SimpleTemplate => {
                "java/lang/runtime/StringTemplateImplFactory$SimpleStringTemplate"
            }
            Self::ScopedValue => "java/lang/ScopedValue",
            Self::ScopedCarrier => "java/lang/ScopedValue$Carrier",
            Self::UnicodeBlock => "java/lang/Character$UnicodeBlock",
            Self::Walker => "java/lang/StackWalker",
            Self::WalkerOption => "java/lang/StackWalker$Option",
            Self::StackFrame => "java/lang/StackWalker$StackFrame",
            Self::FrameImpl => "unjw/internal/StackFrame",
            Self::UnicodeScript => "java/lang/Character$UnicodeScript",
            Self::CharacterSubset => "java/lang/Character$Subset",
            Self::ClassValue => "java/lang/ClassValue",
            Self::ClassDefinition => "java/lang/instrument/ClassDefinition",
            Self::ClassFileTransformer => "java/lang/instrument/ClassFileTransformer",
            Self::Math => "java/lang/Math",
            Self::StrictMath => "java/lang/StrictMath",
            Self::StringConcatFactory => "java/lang/invoke/StringConcatFactory",
            Self::ObjectMethods => "java/lang/runtime/ObjectMethods",
            Self::SwitchBootstraps => "java/lang/runtime/SwitchBootstraps",
            Self::ExactConversionsSupport => "java/lang/runtime/ExactConversionsSupport",
            Self::Package => "java/lang/Package",
            Self::Module => "java/lang/Module",
            Self::LayerController => "java/lang/ModuleLayer$Controller",
            Self::ComposedModuleFinder => "unjw/internal/ComposedModuleFinder",
            Self::PathModuleFinder => "unjw/internal/PathModuleFinder",
            Self::ModuleLayer => "java/lang/ModuleLayer",
            Self::Configuration => "java/lang/module/Configuration",
            Self::ResolvedModule => "java/lang/module/ResolvedModule",
            Self::ModuleReference => "java/lang/module/ModuleReference",
            Self::ModuleReferenceImpl => "jdk/internal/module/ModuleReferenceImpl",
            Self::ModuleFinder => "java/lang/module/ModuleFinder",
            Self::SystemModuleFinder => "unjw/internal/SystemModuleFinder",
            Self::ModuleReader => "java/lang/module/ModuleReader",
            Self::ArchiveModuleReader => "unjw/internal/ArchiveModuleReader",
            Self::ModuleBuilder => "java/lang/module/ModuleDescriptor$Builder",
            Self::ModuleDescriptor => "java/lang/module/ModuleDescriptor",
            Self::ModuleDirective(kind) => module_metadata::directive_class_name(kind),
            Self::ModuleModifier(kind) => kind.name(),
            Self::ModuleVersion => "java/lang/module/ModuleDescriptor$Version",
            Self::Access(class) => class.name(),
            Self::ReflectModifier => "java/lang/reflect/Modifier",
            Self::Runtime => "java/lang/Runtime",
            Self::RuntimeVersion => "java/lang/Runtime$Version",
            Self::MethodHandlesLookup => "java/lang/invoke/MethodHandles$Lookup",
            Self::LookupClassOption => "java/lang/invoke/MethodHandles$Lookup$ClassOption",
            Self::LambdaMetafactory => "java/lang/invoke/LambdaMetafactory",
            Self::LambdaProxyHandler => crate::wasm::dynamic_class::LAMBDA_PROXY_HANDLER,
            Self::MethodHandleProxies => "java/lang/invoke/MethodHandleProxies",
            Self::MethodHandleProxyHandler => crate::wasm::dynamic_class::HANDLE_PROXY_HANDLER,
            Self::MethodHandles => "java/lang/invoke/MethodHandles",
            Self::ConstantBootstraps => bootstraps::NAME,
            Self::VarHandle => "java/lang/invoke/VarHandle",
            Self::AdaptedVarHandle => "unjw/internal/AdaptedVarHandle",
            Self::ArrayVarHandle => "unjw/internal/ArrayVarHandle",
            Self::VarHandleDesc => "java/lang/invoke/VarHandle$VarHandleDesc",
            Self::VarHandleAccessMode => "java/lang/invoke/VarHandle$AccessMode",
            Self::ByteBufferVarHandle => "unjw/internal/ByteBufferViewVarHandle",
            Self::ByteArrayVarHandle => "unjw/internal/ByteArrayViewVarHandle",
            Self::FieldVarHandle => "unjw/internal/FieldVarHandle",
            Self::SegmentVarHandle => "unjw/internal/SegmentVarHandle",
            Self::SwitchPoint => "java/lang/invoke/SwitchPoint",
            Self::CallSite => "java/lang/invoke/CallSite",
            Self::ConstantCallSite => "java/lang/invoke/ConstantCallSite",
            Self::MutableCallSite => "java/lang/invoke/MutableCallSite",
            Self::VolatileCallSite => "java/lang/invoke/VolatileCallSite",
            Self::MethodHandle => "java/lang/invoke/MethodHandle",
            Self::MethodHandleInfo => "java/lang/invoke/MethodHandleInfo",
            Self::HandleInfoImpl => "java/lang/invoke/InfoFromMemberName",
            Self::MethodType => "java/lang/invoke/MethodType",
            Self::KeyComparator => "unjw/internal/KeyComparator",
            Self::ChainedComparator => "unjw/internal/ChainedComparator",
            Self::NullComparator => "java/util/Comparators$NullComparator",
            Self::FunctionAdapter(kind) => kind.name(),
            Self::PredicateAdapter(kind) => kind.name(),
            Self::HexFormat => "java/util/HexFormat",
            Self::OrderComparator(kind) => kind.name(),
            Self::Management(class) => class.name(),
            Self::EnvironmentMap => "java/lang/ProcessEnvironment$StringEnvironment",
        }
    }
}

pub(super) const CHAR_SEQUENCE_METHODS: &[(&str, &str)] = &[
    ("length", "()I"),
    ("charAt", "(I)C"),
    ("subSequence", "(II)Ljava/lang/CharSequence;"),
    ("toString", "()Ljava/lang/String;"),
    ("isEmpty", "()Z"),
    ("chars", "()Ljava/util/stream/IntStream;"),
    ("codePoints", "()Ljava/util/stream/IntStream;"),
];

#[derive(Clone, Copy)]
pub(super) enum Method {
    DoPrivileged(super::security_domain::privileged::ControllerMethod),
    AccessContext,
    AccessCheck,
    SystemSecurityManager(bool),
    NativeLibrary {
        operation: native_library::Operation,
        system: bool,
    },
    SequenceIsEmpty,
    SequenceStream(bool),
    SequenceCompare,
    SequenceGetChars,
    CharCount,
    CodePointRange {
        first: i32,
        last: i32,
    },
    SurrogatePair,
    ToCodePoint,
    SurrogateUnit {
        high: bool,
    },
    ToChars {
        write_destination: bool,
    },
    CodePointAt {
        limited: bool,
    },
    CodePointCount,
    CharacterCase(i32),
    Identifier(i32),
    CharacterQuery(crate::java::identifier::CharacterProperty),
    ForDigit,
    Min(Primitive),
    Max(Primitive),
    IntegerAbs {
        long: bool,
    },
    Clamp(Primitive),
    MultiplyFull,
    FloatingAbs {
        double: bool,
    },
    Random,
    Sqrt,
    Floor,
    Ceil,
    Rint,
    Round {
        double: bool,
    },
    FloatingNeighbor {
        double: bool,
        upward: bool,
    },
    FloatingAfter {
        double: bool,
    },
    Exponent {
        double: bool,
    },
    Ulp {
        double: bool,
    },
    CopySign {
        double: bool,
    },
    Signum {
        double: bool,
    },
    Instrumentation {
        method: instrumentation::Method,
        abstract_method: bool,
    },
    Template(template::Method),
    Scoped(scoped::Method),
    Walker(walker::Method),
    CharacterPoint { array: bool, before: bool, limited: bool },
    CharacterWalk { array: bool, count: bool },
    CharacterSpace,
    CharacterReverse,
    CharacterString,
    CharacterName,
    EnumDescriptor,
    CharacterDescriptor,
    CharacterCodePoint,
    ScriptValues,
    ScriptValueOf,
    BlockLookup(bool),
    ScriptLookup(bool),
    SubsetInit,
    SubsetName,
    SubsetEquals,
    SubsetHash,
    ClassValue(class_value::Method),
    Definition(Option<u32>),
    TransformClass {
        module: bool,
    },
    MultiplyHigh {
        signed: bool,
    },
    FusedMultiplyAdd {
        double: bool,
    },
    Trigonometric(Import),
    FloatingBinary(Import),
    FloatingUnary(crate::wasm::archive_runtime::math::Unary),
    Angles(bool),
    ExactConversion(exact::Conversion),
    IntegerExact(math::integer::Method),
    Package(package::Method),
    Lookup(lookup::Method),
    CallSite(call_site::Method),
    MethodHandle(method_handle::Method),
    LambdaFactory(lambda_metafactory::Method),
    HandleProxy(mh_proxies::Method),
    Bootstrap(bootstraps::Method),
    MethodType(method_type::Method),
    VarHandle(var_handle::Method),
    ModuleName,
    ModuleIsNamed,
    ModuleNativeAccess,
    ModuleLoader,
    ModuleToString,
    ModuleResource,
    ModuleQuery(module::Query),
    ModuleUpdate(module::Update),
    ModuleLayer(layer::Method),
    ResolvedModule(configuration::Method),
    ModuleMetadata(module_metadata::Method),
    ModuleDirective(module_metadata::DirectiveMethod),
    ModuleVersion(module_metadata::VersionMethod),
    Access(access_flags::Method),
    ReflectModifier(modifier::Method),
    ModuleReader(module_reader::Method),
    ObjectsEqual,
    Objects(objects::Method),
    Comparator(comparator::Method),
    Functional(functional::Method),
    Predicate(predicate::Method),
    HexFormat(hex_format::Method),
    Version,
    AvailableProcessors,
    RuntimeMemory(Import),
    RuntimeGc,
    RunFinalization {
        system: bool,
    },
    Management(management::Method),
    Shutdown(shutdown::Method),
    VersionComponent(u32),
    VersionParse,
    VersionToString,
    VersionDetail(runtime_version::Action),
    GetProperty {
        default: bool,
    },
    SetProperty {
        clear: bool,
    },
    GetProperties,
    LineSeparator,
    SetProperties,
    GetEnvironment,
    SystemConsole,
    InheritedChannel,
    EnvironmentSnapshot,
    EnvironmentLookup(environment::Method),
    CollectGarbage,
}

runtime_methods! {
    class, name, descriptor => Method;
    (Class::Math, "min", "(II)I") => Method::Min(Primitive::Int),
    (Class::Math, "min", "(JJ)J") => Method::Min(Primitive::Long),
    (Class::Math, "min", "(FF)F") => Method::Min(Primitive::Float),
    (Class::Math, "min", "(DD)D") => Method::Min(Primitive::Double),
    (Class::Math, "max", "(II)I") => Method::Max(Primitive::Int),
    (Class::Math, "max", "(JJ)J") => Method::Max(Primitive::Long),
    (Class::Math, "max", "(FF)F") => Method::Max(Primitive::Float),
    (Class::Math, "max", "(DD)D") => Method::Max(Primitive::Double),
    (Class::Math, "multiplyFull", "(II)J") => Method::MultiplyFull,
    (Class::Math, "clamp", "(JII)I") => Method::Clamp(Primitive::Int),
    (Class::Math, "clamp", "(JJJ)J") => Method::Clamp(Primitive::Long),
    (Class::Math, "clamp", "(FFF)F") => Method::Clamp(Primitive::Float),
    (Class::Math, "clamp", "(DDD)D") => Method::Clamp(Primitive::Double),
    (Class::Math, "sin", "(D)D") => Method::Trigonometric(Import::MathSin),
    (Class::Math, "cos", "(D)D") => Method::Trigonometric(Import::MathCos),
    (Class::Math, "toDegrees", "(D)D") => Method::Angles(true),
    (Class::Math, "toRadians", "(D)D") => Method::Angles(false),
    (Class::Math, "pow", "(DD)D") => Method::FloatingBinary(Import::MathPow),
    (Class::Math, "atan2", "(DD)D") => Method::FloatingBinary(Import::MathAtan2),
    (Class::Math, "hypot", "(DD)D") => Method::FloatingBinary(Import::MathHypot),
    (Class::Math, "IEEEremainder", "(DD)D") => Method::FloatingBinary(Import::MathRemainder),
    (Class::Math, "scalb", "(DI)D") => Method::FloatingBinary(Import::MathScaleDouble),
    (Class::Math, "scalb", "(FI)F") => Method::FloatingBinary(Import::MathScaleFloat),
    (Class::Math, "abs", "(I)I" | "(J)J") => Method::IntegerAbs { long: descriptor == "(J)J" },
    (Class::Math, "abs", "(F)F" | "(D)D") => Method::FloatingAbs { double: descriptor == "(D)D" },
    (Class::Math, "random", "()D") => Method::Random,
    (Class::Math, "sqrt", "(D)D") => Method::Sqrt,
    (Class::Math, "floor", "(D)D") => Method::Floor,
    (Class::Math, "ceil", "(D)D") => Method::Ceil,
    (Class::Math, "rint", "(D)D") => Method::Rint,
    (Class::Math, "round", "(F)I" | "(D)J") => Method::Round { double: descriptor == "(D)J" },
    (Class::Math, "nextUp" | "nextDown", "(F)F" | "(D)D") =>
        Method::FloatingNeighbor { double: descriptor == "(D)D", upward: name == "nextUp" },
    (Class::Math, "nextAfter", "(FD)F" | "(DD)D") => Method::FloatingAfter { double: descriptor == "(DD)D" },
    (Class::Math, "getExponent", "(F)I" | "(D)I") => Method::Exponent { double: descriptor == "(D)I" },
    (Class::Math, "ulp", "(F)F" | "(D)D") => Method::Ulp { double: descriptor == "(D)D" },
    (Class::Math, "copySign", "(FF)F" | "(DD)D") => Method::CopySign { double: descriptor == "(DD)D" },
    (Class::Math, "signum", "(F)F" | "(D)D") => Method::Signum { double: descriptor == "(D)D" },
    (Class::Math, "multiplyHigh" | "unsignedMultiplyHigh", "(JJ)J") => Method::MultiplyHigh { signed: name == "multiplyHigh" },
    (Class::Math, "fma", "(FFF)F" | "(DDD)D") => Method::FusedMultiplyAdd { double: descriptor == "(DDD)D" },
}

pub(super) const TRANSFORM_CLASS: &str = "(Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/lang/Class;Ljava/security/ProtectionDomain;[B)[B";
pub(super) const TRANSFORM_MODULE_CLASS: &str = "(Ljava/lang/Module;Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/lang/Class;Ljava/security/ProtectionDomain;[B)[B";

impl Method {
    const CHARACTER_QUERIES: &[(&str, &[&str], crate::java::identifier::CharacterProperty)] = {
        use crate::java::identifier::CharacterProperty::*;
        &[
            ("isJavaLetter", &["(C)Z"], IsJavaIdentifierStart),
            ("isJavaLetterOrDigit", &["(C)Z"], IsJavaIdentifierPart),
            ("isEmoji", &["(I)Z"], Emoji),
            ("isEmojiPresentation", &["(I)Z"], EmojiPresentation),
            ("isEmojiModifier", &["(I)Z"], EmojiModifier),
            ("isEmojiModifierBase", &["(I)Z"], EmojiModifierBase),
            ("isEmojiComponent", &["(I)Z"], EmojiComponent),
            ("isExtendedPictographic", &["(I)Z"], ExtendedPictographic),
            ("isDigit", &["(C)Z", "(I)Z"], IsDigit),
            ("isDefined", &["(C)Z", "(I)Z"], IsDefined),
            ("isLetter", &["(C)Z", "(I)Z"], IsLetter),
            ("isLetterOrDigit", &["(C)Z", "(I)Z"], IsLetterOrDigit),
            ("isAlphabetic", &["(I)Z"], IsAlphabetic),
            ("isIdeographic", &["(I)Z"], IsIdeographic),
            ("isSpaceChar", &["(C)Z", "(I)Z"], IsSpaceChar),
            ("isWhitespace", &["(C)Z", "(I)Z"], IsWhitespace),
            ("isISOControl", &["(C)Z", "(I)Z"], IsIsoControl),
            (
                "isIdentifierIgnorable",
                &["(C)Z", "(I)Z"],
                IsIdentifierIgnorable,
            ),
            (
                "isUnicodeIdentifierStart",
                &["(C)Z", "(I)Z"],
                IsUnicodeIdentifierStart,
            ),
            (
                "isUnicodeIdentifierPart",
                &["(C)Z", "(I)Z"],
                IsUnicodeIdentifierPart,
            ),
            ("isMirrored", &["(C)Z", "(I)Z"], IsMirrored),
            ("getType", &["(C)I", "(I)I"], Type),
            ("getDirectionality", &["(C)B", "(I)B"], Directionality),
            ("getNumericValue", &["(C)I", "(I)I"], NumericValue),
            ("digit", &["(CI)I", "(II)I"], DigitValue),
        ]
    };
    const METHODS: &[(Builtin, &str, &str, Self)] = &[
        (Builtin::Language(Class::UnicodeScript), "values", "()[Ljava/lang/Character$UnicodeScript;", Self::ScriptValues),
        (Builtin::Language(Class::UnicodeScript), "valueOf", "(Ljava/lang/String;)Ljava/lang/Character$UnicodeScript;", Self::ScriptValueOf),
        (Builtin::Wrapper(Primitive::Char), "describeConstable", "()Ljava/util/Optional;", Self::CharacterDescriptor),
        (Builtin::Wrapper(Primitive::Char), "getName", "(I)Ljava/lang/String;", Self::CharacterName),
        (Builtin::Wrapper(Primitive::Char), "codePointOf", "(Ljava/lang/String;)I", Self::CharacterCodePoint),
        (Builtin::Wrapper(Primitive::Char), "codePointAt", "(Ljava/lang/CharSequence;I)I", Self::CharacterPoint {array:false,before:false,limited:false}),
        (Builtin::Wrapper(Primitive::Char), "codePointBefore", "(Ljava/lang/CharSequence;I)I", Self::CharacterPoint {array:false,before:true,limited:false}),
        (Builtin::Wrapper(Primitive::Char), "codePointBefore", "([CI)I", Self::CharacterPoint {array:true,before:true,limited:false}),
        (Builtin::Wrapper(Primitive::Char), "codePointBefore", "([CII)I", Self::CharacterPoint {array:true,before:true,limited:true}),
        (Builtin::Wrapper(Primitive::Char), "codePointCount", "(Ljava/lang/CharSequence;II)I", Self::CharacterWalk {array:false,count:true}),
        (Builtin::Wrapper(Primitive::Char), "offsetByCodePoints", "(Ljava/lang/CharSequence;II)I", Self::CharacterWalk {array:false,count:false}),
        (Builtin::Wrapper(Primitive::Char), "offsetByCodePoints", "([CIIII)I", Self::CharacterWalk {array:true,count:false}),
        (Builtin::Wrapper(Primitive::Char), "reverseBytes", "(C)C", Self::CharacterReverse),
        (Builtin::Wrapper(Primitive::Char), "isSpace", "(C)Z", Self::CharacterSpace),
        (Builtin::Wrapper(Primitive::Char), "toString", "(I)Ljava/lang/String;", Self::CharacterString),
        (Builtin::Language(Class::UnicodeBlock), "forName", "(Ljava/lang/String;)Ljava/lang/Character$UnicodeBlock;", Self::BlockLookup(true)),
        (Builtin::Language(Class::UnicodeScript), "forName", "(Ljava/lang/String;)Ljava/lang/Character$UnicodeScript;", Self::ScriptLookup(true)),
        (Builtin::Language(Class::UnicodeBlock), "of", "(I)Ljava/lang/Character$UnicodeBlock;", Self::BlockLookup(false)),
        (Builtin::Language(Class::UnicodeBlock), "of", "(C)Ljava/lang/Character$UnicodeBlock;", Self::BlockLookup(false)),
        (Builtin::Language(Class::UnicodeScript), "of", "(I)Ljava/lang/Character$UnicodeScript;", Self::ScriptLookup(false)),
        (
            Builtin::Language(Class::CharacterSubset),
            "<init>",
            "(Ljava/lang/String;)V",
            Self::SubsetInit,
        ),
        (
            Builtin::Language(Class::CharacterSubset),
            "toString",
            "()Ljava/lang/String;",
            Self::SubsetName,
        ),
        (
            Builtin::Language(Class::CharacterSubset),
            "equals",
            "(Ljava/lang/Object;)Z",
            Self::SubsetEquals,
        ),
        (
            Builtin::Language(Class::CharacterSubset),
            "hashCode",
            "()I",
            Self::SubsetHash,
        ),
        (
            Builtin::Language(Class::ClassValue),
            "<init>",
            "()V",
            Self::ClassValue(class_value::Method::Init),
        ),
        (
            Builtin::Language(Class::ClassValue),
            "computeValue",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
            Self::ClassValue(class_value::Method::Compute),
        ),
        (
            Builtin::Language(Class::ClassValue),
            "remove",
            "(Ljava/lang/Class;)V",
            Self::ClassValue(class_value::Method::Remove),
        ),
        (
            Builtin::Language(Class::ClassValue),
            "get",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
            Self::ClassValue(class_value::Method::Get),
        ),
        (
            Builtin::Language(Class::ClassDefinition),
            "<init>",
            "(Ljava/lang/Class;[B)V",
            Self::Definition(None),
        ),
        (
            Builtin::Language(Class::ClassDefinition),
            "getDefinitionClass",
            "()Ljava/lang/Class;",
            Self::Definition(Some(0)),
        ),
        (
            Builtin::Language(Class::ClassDefinition),
            "getDefinitionClassFile",
            "()[B",
            Self::Definition(Some(1)),
        ),
        (
            Builtin::Language(Class::ClassFileTransformer),
            "transform",
            TRANSFORM_CLASS,
            Self::TransformClass { module: false },
        ),
        (
            Builtin::Language(Class::ClassFileTransformer),
            "transform",
            TRANSFORM_MODULE_CLASS,
            Self::TransformClass { module: true },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "forDigit",
            "(II)C",
            Self::ForDigit,
        ),
        (Builtin::System, "gc", "()V", Self::CollectGarbage),
        (
            Builtin::System,
            "getSecurityManager",
            "()Ljava/lang/SecurityManager;",
            Self::SystemSecurityManager(false),
        ),
        (
            Builtin::System,
            "setSecurityManager",
            "(Ljava/lang/SecurityManager;)V",
            Self::SystemSecurityManager(true),
        ),
        (
            Builtin::System,
            "runFinalization",
            "()V",
            Self::RunFinalization { system: true },
        ),
        (
            Builtin::Language(Class::AccessController),
            "getContext",
            "()Ljava/security/AccessControlContext;",
            Self::AccessContext,
        ),
        (
            Builtin::Language(Class::AccessController),
            "checkPermission",
            "(Ljava/security/Permission;)V",
            Self::AccessCheck,
        ),
        (
            Builtin::Language(Class::Module),
            "getName",
            "()Ljava/lang/String;",
            Self::ModuleName,
        ),
        (
            Builtin::Language(Class::Module),
            "isNamed",
            "()Z",
            Self::ModuleIsNamed,
        ),
        (
            Builtin::Language(Class::Module),
            "isNativeAccessEnabled",
            "()Z",
            Self::ModuleNativeAccess,
        ),
        (
            Builtin::Language(Class::Module),
            "getClassLoader",
            "()Ljava/lang/ClassLoader;",
            Self::ModuleLoader,
        ),
        (
            Builtin::Language(Class::Module),
            "toString",
            "()Ljava/lang/String;",
            Self::ModuleToString,
        ),
        (
            Builtin::Language(Class::Module),
            "getResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
            Self::ModuleResource,
        ),
        (
            Builtin::Language(Class::Module),
            "getLayer",
            "()Ljava/lang/ModuleLayer;",
            Self::ModuleLayer(layer::Method::GetLayer),
        ),
        (Builtin::Language(Class::ModuleLayer), "defineModules", "(Ljava/lang/module/Configuration;Ljava/util/function/Function;)Ljava/lang/ModuleLayer;", Self::ModuleLayer(layer::Method::Define{associated:false,mapping:true,many:false})),
        (Builtin::Language(Class::ModuleLayer), "defineModulesWithOneLoader", "(Ljava/lang/module/Configuration;Ljava/lang/ClassLoader;)Ljava/lang/ModuleLayer;", Self::ModuleLayer(layer::Method::Define{associated:false,mapping:false,many:false})),
        (Builtin::Language(Class::ModuleLayer), "defineModulesWithManyLoaders", "(Ljava/lang/module/Configuration;Ljava/lang/ClassLoader;)Ljava/lang/ModuleLayer;", Self::ModuleLayer(layer::Method::Define{associated:false,mapping:false,many:true})),
        (Builtin::Language(Class::Configuration), "resolve", "(Ljava/lang/module/ModuleFinder;Ljava/lang/module/ModuleFinder;Ljava/util/Collection;)Ljava/lang/module/Configuration;", Self::ModuleLayer(layer::Method::Resolve(false, false))),
        (Builtin::Language(Class::Configuration), "resolveAndBind", "(Ljava/lang/module/ModuleFinder;Ljava/lang/module/ModuleFinder;Ljava/util/Collection;)Ljava/lang/module/Configuration;", Self::ModuleLayer(layer::Method::Resolve(false, true))),
        (Builtin::Language(Class::ModuleLayer), "defineModules", "(Ljava/lang/module/Configuration;Ljava/util/List;Ljava/util/function/Function;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Define{associated:true,mapping:true,many:false})),
        (Builtin::Language(Class::ModuleLayer), "defineModulesWithOneLoader", "(Ljava/lang/module/Configuration;Ljava/util/List;Ljava/lang/ClassLoader;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Define{associated:true,mapping:false,many:false})),
        (Builtin::Language(Class::ModuleLayer), "defineModulesWithManyLoaders", "(Ljava/lang/module/Configuration;Ljava/util/List;Ljava/lang/ClassLoader;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Define{associated:true,mapping:false,many:true})),
        (Builtin::Language(Class::Configuration), "resolve", "(Ljava/lang/module/ModuleFinder;Ljava/util/List;Ljava/lang/module/ModuleFinder;Ljava/util/Collection;)Ljava/lang/module/Configuration;", Self::ModuleLayer(layer::Method::Resolve(true, false))),
        (Builtin::Language(Class::Configuration), "resolveAndBind", "(Ljava/lang/module/ModuleFinder;Ljava/util/List;Ljava/lang/module/ModuleFinder;Ljava/util/Collection;)Ljava/lang/module/Configuration;", Self::ModuleLayer(layer::Method::Resolve(true, true))),
        (Builtin::Language(Class::LayerController), "layer", "()Ljava/lang/ModuleLayer;", Self::ModuleLayer(layer::Method::Controlled)),
        (Builtin::Language(Class::LayerController), "addReads", "(Ljava/lang/Module;Ljava/lang/Module;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Change(module::Update::Read))),
        (Builtin::Language(Class::LayerController), "addOpens", "(Ljava/lang/Module;Ljava/lang/String;Ljava/lang/Module;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Change(module::Update::Open))),
        (Builtin::Language(Class::LayerController), "addExports", "(Ljava/lang/Module;Ljava/lang/String;Ljava/lang/Module;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::Change(module::Update::Export))),
        (Builtin::Language(Class::LayerController), "enableNativeAccess", "(Ljava/lang/Module;)Ljava/lang/ModuleLayer$Controller;", Self::ModuleLayer(layer::Method::EnableNative)),
        (Builtin::Language(Class::ModuleFinder), "compose", "([Ljava/lang/module/ModuleFinder;)Ljava/lang/module/ModuleFinder;", Self::ModuleLayer(layer::Method::Compose)),
        (Builtin::Language(Class::ComposedModuleFinder), "find", "(Ljava/lang/String;)Ljava/util/Optional;", Self::ModuleLayer(layer::Method::FindComposed)),
        (Builtin::Language(Class::ComposedModuleFinder), "findAll", "()Ljava/util/Set;", Self::ModuleLayer(layer::Method::AllComposed)),
        (Builtin::Language(Class::ResolvedModule), "equals", "(Ljava/lang/Object;)Z", Self::ResolvedModule(configuration::Method::Equals)),
        (Builtin::Language(Class::ResolvedModule), "hashCode", "()I", Self::ResolvedModule(configuration::Method::Hash)),
        (Builtin::Language(Class::ModuleFinder), "of", "([Ljava/nio/file/Path;)Ljava/lang/module/ModuleFinder;", Self::ModuleLayer(layer::Method::Finder)),
        (Builtin::Language(Class::PathModuleFinder), "find", "(Ljava/lang/String;)Ljava/util/Optional;", Self::ModuleLayer(layer::Method::FindPath)),
        (Builtin::Language(Class::PathModuleFinder), "findAll", "()Ljava/util/Set;", Self::ModuleLayer(layer::Method::AllPath)),
        (
            Builtin::Language(Class::ModuleLayer),
            "boot",
            "()Ljava/lang/ModuleLayer;",
            Self::ModuleLayer(layer::Method::Instance(true)),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "empty",
            "()Ljava/lang/ModuleLayer;",
            Self::ModuleLayer(layer::Method::Instance(false)),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "parents",
            "()Ljava/util/List;",
            Self::ModuleLayer(layer::Method::Parents),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "modules",
            "()Ljava/util/Set;",
            Self::ModuleLayer(layer::Method::Modules),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "findModule",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleLayer(layer::Method::FindModule),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "findLoader",
            "(Ljava/lang/String;)Ljava/lang/ClassLoader;",
            Self::ModuleLayer(layer::Method::FindLoader),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "toString",
            "()Ljava/lang/String;",
            Self::ModuleLayer(layer::Method::ToString),
        ),
        (
            Builtin::Language(Class::ModuleLayer),
            "configuration",
            "()Ljava/lang/module/Configuration;",
            Self::ModuleLayer(layer::Method::Configuration),
        ),
        (
            Builtin::Language(Class::Configuration),
            "empty",
            "()Ljava/lang/module/Configuration;",
            Self::ModuleLayer(layer::Method::Instance(false)),
        ),
        (
            Builtin::Language(Class::Configuration),
            "parents",
            "()Ljava/util/List;",
            Self::ModuleLayer(layer::Method::Parents),
        ),
        (
            Builtin::Language(Class::Configuration),
            "modules",
            "()Ljava/util/Set;",
            Self::ModuleLayer(layer::Method::Modules),
        ),
        (
            Builtin::Language(Class::Configuration),
            "findModule",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleLayer(layer::Method::FindModule),
        ),
        (
            Builtin::Language(Class::Configuration),
            "toString",
            "()Ljava/lang/String;",
            Self::ModuleLayer(layer::Method::ToString),
        ),
        (
            Builtin::Language(Class::ResolvedModule),
            "name",
            "()Ljava/lang/String;",
            Self::ResolvedModule(configuration::Method::Name),
        ),
        (
            Builtin::Language(Class::ResolvedModule),
            "configuration",
            "()Ljava/lang/module/Configuration;",
            Self::ResolvedModule(configuration::Method::Configuration),
        ),
        (
            Builtin::Language(Class::ResolvedModule),
            "reads",
            "()Ljava/util/Set;",
            Self::ResolvedModule(configuration::Method::Reads),
        ),
        (
            Builtin::Language(Class::ResolvedModule),
            "toString",
            "()Ljava/lang/String;",
            Self::ResolvedModule(configuration::Method::ToString),
        ),
        (
            Builtin::Language(Class::ResolvedModule),
            "reference",
            "()Ljava/lang/module/ModuleReference;",
            Self::ResolvedModule(configuration::Method::Reference),
        ),
        (
            Builtin::Language(Class::Module),
            "getDescriptor",
            "()Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::OfModule),
        ),
        (
            Builtin::Language(Class::Module),
            "getPackages",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::ModulePackages),
        ),
        (
            Builtin::Language(Class::ModuleReference),
            "descriptor",
            "()Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::Descriptor),
        ),
        (
            Builtin::Language(Class::ModuleReference),
            "location",
            "()Ljava/util/Optional;",
            Self::ModuleMetadata(module_metadata::Method::Location),
        ),
        (
            Builtin::Language(Class::ModuleReference),
            "<init>",
            "(Ljava/lang/module/ModuleDescriptor;Ljava/net/URI;)V",
            Self::ModuleReader(module_reader::Method::ReferenceInit),
        ),
        (
            Builtin::Language(Class::ModuleReference),
            "open",
            "()Ljava/lang/module/ModuleReader;",
            Self::ModuleReader(module_reader::Method::Abstract),
        ),
        (
            Builtin::Language(Class::ModuleReferenceImpl),
            "open",
            "()Ljava/lang/module/ModuleReader;",
            Self::ModuleReader(module_reader::Method::OpenReference),
        ),
        (
            Builtin::Language(Class::ModuleFinder),
            "ofSystem",
            "()Ljava/lang/module/ModuleFinder;",
            Self::ModuleLayer(layer::Method::SystemFinder),
        ),
        (
            Builtin::Language(Class::ModuleFinder),
            "find",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleLayer(layer::Method::Abstract),
        ),
        (
            Builtin::Language(Class::ModuleFinder),
            "findAll",
            "()Ljava/util/Set;",
            Self::ModuleLayer(layer::Method::Abstract),
        ),
        (
            Builtin::Language(Class::SystemModuleFinder),
            "find",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleLayer(layer::Method::FindSystem),
        ),
        (
            Builtin::Language(Class::SystemModuleFinder),
            "findAll",
            "()Ljava/util/Set;",
            Self::ModuleLayer(layer::Method::AllSystem),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "find",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::Abstract),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "open",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::DefaultOpen),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "read",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::DefaultRead),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "release",
            "(Ljava/nio/ByteBuffer;)V",
            Self::ModuleReader(module_reader::Method::Release),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "list",
            "()Ljava/util/stream/Stream;",
            Self::ModuleReader(module_reader::Method::Abstract),
        ),
        (
            Builtin::Language(Class::ModuleReader),
            "close",
            "()V",
            Self::ModuleReader(module_reader::Method::Abstract),
        ),
        (
            Builtin::Language(Class::ArchiveModuleReader),
            "find",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::Find),
        ),
        (
            Builtin::Language(Class::ArchiveModuleReader),
            "open",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::Open),
        ),
        (
            Builtin::Language(Class::ArchiveModuleReader),
            "read",
            "(Ljava/lang/String;)Ljava/util/Optional;",
            Self::ModuleReader(module_reader::Method::Read),
        ),
        (
            Builtin::Language(Class::ArchiveModuleReader),
            "list",
            "()Ljava/util/stream/Stream;",
            Self::ModuleReader(module_reader::Method::List),
        ),
        (
            Builtin::Language(Class::ArchiveModuleReader),
            "close",
            "()V",
            Self::ModuleReader(module_reader::Method::Close),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "name",
            "()Ljava/lang/String;",
            Self::ModuleMetadata(module_metadata::Method::Name),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "isAutomatic",
            "()Z",
            Self::ModuleMetadata(module_metadata::Method::Automatic),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "isOpen",
            "()Z",
            Self::ModuleMetadata(module_metadata::Method::Open),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "packages",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Packages),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "uses",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Uses),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "requires",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Directives(DirectiveKind::Requires)),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "exports",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Directives(DirectiveKind::Exports)),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "opens",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Directives(DirectiveKind::Opens)),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "provides",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Directives(DirectiveKind::Provides)),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "modifiers",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::Modifiers),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "accessFlags",
            "()Ljava/util/Set;",
            Self::ModuleMetadata(module_metadata::Method::AccessFlags),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "rawVersion",
            "()Ljava/util/Optional;",
            Self::ModuleMetadata(module_metadata::Method::RawVersion),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "version",
            "()Ljava/util/Optional;",
            Self::ModuleMetadata(module_metadata::Method::Version),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "parse",
            "(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Version;",
            Self::ModuleVersion(module_metadata::VersionMethod::Parse),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "compareTo",
            "(Ljava/lang/module/ModuleDescriptor$Version;)I",
            Self::ModuleVersion(module_metadata::VersionMethod::Compare),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "compareTo",
            "(Ljava/lang/Object;)I",
            Self::ModuleVersion(module_metadata::VersionMethod::CompareBridge),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "equals",
            "(Ljava/lang/Object;)Z",
            Self::ModuleVersion(module_metadata::VersionMethod::Equals),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "hashCode",
            "()I",
            Self::ModuleVersion(module_metadata::VersionMethod::Hash),
        ),
        (
            Builtin::Language(Class::ModuleVersion),
            "toString",
            "()Ljava/lang/String;",
            Self::ModuleVersion(module_metadata::VersionMethod::ToString),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "mainClass",
            "()Ljava/util/Optional;",
            Self::ModuleMetadata(module_metadata::Method::MainClass),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "read",
            "(Ljava/io/InputStream;)Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::Read {
                buffer: false,
                supplier: false,
            }),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "read",
            "(Ljava/io/InputStream;Ljava/util/function/Supplier;)Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::Read {
                buffer: false,
                supplier: true,
            }),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "read",
            "(Ljava/nio/ByteBuffer;)Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::Read {
                buffer: true,
                supplier: false,
            }),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "read",
            "(Ljava/nio/ByteBuffer;Ljava/util/function/Supplier;)Ljava/lang/module/ModuleDescriptor;",
            Self::ModuleMetadata(module_metadata::Method::Read {
                buffer: true,
                supplier: true,
            }),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "compareTo",
            "(Ljava/lang/module/ModuleDescriptor;)I",
            Self::ModuleMetadata(module_metadata::Method::Compare),
        ),
        (
            Builtin::Language(Class::ModuleDescriptor),
            "compareTo",
            "(Ljava/lang/Object;)I",
            Self::ModuleMetadata(module_metadata::Method::CompareBridge),
        ),
        (
            Builtin::Language(Class::Module),
            "addReads",
            "(Ljava/lang/Module;)Ljava/lang/Module;",
            Self::ModuleUpdate(module::Update::Read),
        ),
        (
            Builtin::Language(Class::Module),
            "addExports",
            "(Ljava/lang/String;Ljava/lang/Module;)Ljava/lang/Module;",
            Self::ModuleUpdate(module::Update::Export),
        ),
        (
            Builtin::Language(Class::Module),
            "addOpens",
            "(Ljava/lang/String;Ljava/lang/Module;)Ljava/lang/Module;",
            Self::ModuleUpdate(module::Update::Open),
        ),
        (
            Builtin::Language(Class::Module),
            "addUses",
            "(Ljava/lang/Class;)Ljava/lang/Module;",
            Self::ModuleUpdate(module::Update::Use),
        ),
        (
            Builtin::Language(Class::Module),
            "canRead",
            "(Ljava/lang/Module;)Z",
            Self::ModuleQuery(module::Query::Read),
        ),
        (
            Builtin::Language(Class::Module),
            "canUse",
            "(Ljava/lang/Class;)Z",
            Self::ModuleQuery(module::Query::Use),
        ),
        (
            Builtin::Language(Class::Module),
            "isExported",
            "(Ljava/lang/String;)Z",
            Self::ModuleQuery(module::Query::Package {
                open: false,
                qualified: false,
            }),
        ),
        (
            Builtin::Language(Class::Module),
            "isExported",
            "(Ljava/lang/String;Ljava/lang/Module;)Z",
            Self::ModuleQuery(module::Query::Package {
                open: false,
                qualified: true,
            }),
        ),
        (
            Builtin::Language(Class::Module),
            "isOpen",
            "(Ljava/lang/String;)Z",
            Self::ModuleQuery(module::Query::Package {
                open: true,
                qualified: false,
            }),
        ),
        (
            Builtin::Language(Class::Module),
            "isOpen",
            "(Ljava/lang/String;Ljava/lang/Module;)Z",
            Self::ModuleQuery(module::Query::Package {
                open: true,
                qualified: true,
            }),
        ),
        (
            Builtin::Objects,
            "equals",
            "(Ljava/lang/Object;Ljava/lang/Object;)Z",
            Self::ObjectsEqual,
        ),
        (
            Builtin::System,
            "getProperty",
            "(Ljava/lang/String;)Ljava/lang/String;",
            Self::GetProperty { default: false },
        ),
        (
            Builtin::System,
            "getProperty",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            Self::GetProperty { default: true },
        ),
        (
            Builtin::System,
            "setProperty",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            Self::SetProperty { clear: false },
        ),
        (
            Builtin::System,
            "clearProperty",
            "(Ljava/lang/String;)Ljava/lang/String;",
            Self::SetProperty { clear: true },
        ),
        (
            Builtin::System,
            "getProperties",
            "()Ljava/util/Properties;",
            Self::GetProperties,
        ),
        (
            Builtin::System,
            "lineSeparator",
            "()Ljava/lang/String;",
            Self::LineSeparator,
        ),
        (
            Builtin::System,
            "setProperties",
            "(Ljava/util/Properties;)V",
            Self::SetProperties,
        ),
        (
            Builtin::System,
            "load",
            native_library::NAME,
            Self::NativeLibrary {
                operation: native_library::Operation::LoadPath,
                system: true,
            },
        ),
        (
            Builtin::System,
            "loadLibrary",
            native_library::NAME,
            Self::NativeLibrary {
                operation: native_library::Operation::LoadName,
                system: true,
            },
        ),
        (
            Builtin::System,
            "mapLibraryName",
            native_library::MAPPED_NAME,
            Self::NativeLibrary {
                operation: native_library::Operation::MapName,
                system: true,
            },
        ),
        (
            Builtin::System,
            "getenv",
            "(Ljava/lang/String;)Ljava/lang/String;",
            Self::GetEnvironment,
        ),
        (
            Builtin::System,
            "getenv",
            "()Ljava/util/Map;",
            Self::EnvironmentSnapshot,
        ),
        (Builtin::System, "console", "()Ljava/io/Console;", Self::SystemConsole),
        (
            Builtin::System,
            "inheritedChannel",
            "()Ljava/nio/channels/Channel;",
            Self::InheritedChannel,
        ),
        (
            Builtin::Language(Class::CharSequence),
            "chars",
            "()Ljava/util/stream/IntStream;",
            Self::SequenceStream(false),
        ),
        (
            Builtin::Language(Class::CharSequence),
            "codePoints",
            "()Ljava/util/stream/IntStream;",
            Self::SequenceStream(true),
        ),
        (
            Builtin::Language(Class::CharSequence),
            "isEmpty",
            "()Z",
            Self::SequenceIsEmpty,
        ),
        (
            Builtin::Language(Class::CharSequence),
            "compare",
            "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I",
            Self::SequenceCompare,
        ),
        (
            Builtin::Language(Class::CharSequence),
            "getChars",
            "(II[CI)V",
            Self::SequenceGetChars,
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "charCount",
            "(I)I",
            Self::CharCount,
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isValidCodePoint",
            "(I)Z",
            Self::CodePointRange {
                first: 0,
                last: 0x10ffff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isBmpCodePoint",
            "(I)Z",
            Self::CodePointRange {
                first: 0,
                last: 0xffff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isSupplementaryCodePoint",
            "(I)Z",
            Self::CodePointRange {
                first: 0x10000,
                last: 0x10ffff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isHighSurrogate",
            "(C)Z",
            Self::CodePointRange {
                first: 0xd800,
                last: 0xdbff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isLowSurrogate",
            "(C)Z",
            Self::CodePointRange {
                first: 0xdc00,
                last: 0xdfff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isSurrogate",
            "(C)Z",
            Self::CodePointRange {
                first: 0xd800,
                last: 0xdfff,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isSurrogatePair",
            "(CC)Z",
            Self::SurrogatePair,
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toCodePoint",
            "(CC)I",
            Self::ToCodePoint,
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toChars",
            "(I)[C",
            Self::ToChars {
                write_destination: false,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toChars",
            "(I[CI)I",
            Self::ToChars {
                write_destination: true,
            },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "codePointAt",
            "([CI)I",
            Self::CodePointAt { limited: false },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "codePointAt",
            "([CII)I",
            Self::CodePointAt { limited: true },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "codePointCount",
            "([CII)I",
            Self::CodePointCount,
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "highSurrogate",
            "(I)C",
            Self::SurrogateUnit { high: true },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "lowSurrogate",
            "(I)C",
            Self::SurrogateUnit { high: false },
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toLowerCase",
            "(C)C",
            Self::CharacterCase(case::LOWER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toLowerCase",
            "(I)I",
            Self::CharacterCase(case::LOWER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toUpperCase",
            "(C)C",
            Self::CharacterCase(case::UPPER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toUpperCase",
            "(I)I",
            Self::CharacterCase(case::UPPER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toTitleCase",
            "(C)C",
            Self::CharacterCase(case::TITLE),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "toTitleCase",
            "(I)I",
            Self::CharacterCase(case::TITLE),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isLowerCase",
            "(C)Z",
            Self::CharacterCase(case::IS_LOWER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isLowerCase",
            "(I)Z",
            Self::CharacterCase(case::IS_LOWER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isUpperCase",
            "(C)Z",
            Self::CharacterCase(case::IS_UPPER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isUpperCase",
            "(I)Z",
            Self::CharacterCase(case::IS_UPPER),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isTitleCase",
            "(C)Z",
            Self::CharacterCase(case::IS_TITLE),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isTitleCase",
            "(I)Z",
            Self::CharacterCase(case::IS_TITLE),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isJavaIdentifierStart",
            "(I)Z",
            Self::Identifier(1),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isJavaIdentifierPart",
            "(I)Z",
            Self::Identifier(2),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isJavaIdentifierStart",
            "(C)Z",
            Self::Identifier(1),
        ),
        (
            Builtin::Wrapper(Primitive::Char),
            "isJavaIdentifierPart",
            "(C)Z",
            Self::Identifier(2),
        ),
        (
            Builtin::Language(Class::Runtime),
            "version",
            "()Ljava/lang/Runtime$Version;",
            Self::Version,
        ),
        (
            Builtin::Language(Class::Runtime),
            "availableProcessors",
            "()I",
            Self::AvailableProcessors,
        ),
        (
            Builtin::Language(Class::Runtime),
            "totalMemory",
            "()J",
            Self::RuntimeMemory(Import::HeapTotalMemory),
        ),
        (
            Builtin::Language(Class::Runtime),
            "freeMemory",
            "()J",
            Self::RuntimeMemory(Import::HeapFreeMemory),
        ),
        (
            Builtin::Language(Class::Runtime),
            "maxMemory",
            "()J",
            Self::RuntimeMemory(Import::HeapMaxMemory),
        ),
        (
            Builtin::Language(Class::Runtime),
            "gc",
            "()V",
            Self::RuntimeGc,
        ),
        (
            Builtin::Language(Class::Runtime),
            "load",
            native_library::NAME,
            Self::NativeLibrary {
                operation: native_library::Operation::LoadPath,
                system: false,
            },
        ),
        (
            Builtin::Language(Class::Runtime),
            "loadLibrary",
            native_library::NAME,
            Self::NativeLibrary {
                operation: native_library::Operation::LoadName,
                system: false,
            },
        ),
        (
            Builtin::Language(Class::Runtime),
            "runFinalization",
            "()V",
            Self::RunFinalization { system: false },
        ),
        (Builtin::Language(Class::RuntimeVersion), "version", "()Ljava/util/List;", Self::VersionDetail(runtime_version::Action::Numbers)),
        (Builtin::Language(Class::RuntimeVersion), "pre", "()Ljava/util/Optional;", Self::VersionDetail(runtime_version::Action::Pre)),
        (Builtin::Language(Class::RuntimeVersion), "build", "()Ljava/util/Optional;", Self::VersionDetail(runtime_version::Action::Build)),
        (Builtin::Language(Class::RuntimeVersion), "optional", "()Ljava/util/Optional;", Self::VersionDetail(runtime_version::Action::Optional)),
        (Builtin::Language(Class::RuntimeVersion), "compareTo", "(Ljava/lang/Runtime$Version;)I", Self::VersionDetail(runtime_version::Action::Compare)),
        (Builtin::Language(Class::RuntimeVersion), "compareTo", "(Ljava/lang/Object;)I", Self::VersionDetail(runtime_version::Action::Bridge)),
        (Builtin::Language(Class::RuntimeVersion), "compareToIgnoreOptional", "(Ljava/lang/Runtime$Version;)I", Self::VersionDetail(runtime_version::Action::Ignore)),
        (Builtin::Language(Class::RuntimeVersion), "equals", "(Ljava/lang/Object;)Z", Self::VersionDetail(runtime_version::Action::Equal)),
        (Builtin::Language(Class::RuntimeVersion), "equalsIgnoreOptional", "(Ljava/lang/Object;)Z", Self::VersionDetail(runtime_version::Action::EqualIgnore)),
        (Builtin::Language(Class::RuntimeVersion), "hashCode", "()I", Self::VersionDetail(runtime_version::Action::Hash)),
        (
            Builtin::Language(Class::RuntimeVersion),
            "feature",
            "()I",
            Self::VersionComponent(0),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "interim",
            "()I",
            Self::VersionComponent(1),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "update",
            "()I",
            Self::VersionComponent(2),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "patch",
            "()I",
            Self::VersionComponent(3),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "major",
            "()I",
            Self::VersionComponent(0),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "minor",
            "()I",
            Self::VersionComponent(1),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "security",
            "()I",
            Self::VersionComponent(2),
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "parse",
            "(Ljava/lang/String;)Ljava/lang/Runtime$Version;",
            Self::VersionParse,
        ),
        (
            Builtin::Language(Class::RuntimeVersion),
            "toString",
            "()Ljava/lang/String;",
            Self::VersionToString,
        ),
    ];

    pub fn find(builtin: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        if matches!(
            builtin,
            instrumentation::INTERFACE | instrumentation::IMPLEMENTATION
        ) {
            return instrumentation::Method::METHODS.iter().find_map(
                |&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor)).then_some(Self::Instrumentation {
                        method: operation,
                        abstract_method: builtin == instrumentation::INTERFACE,
                    })
                },
            );
        }
        if builtin == environment::MAP {
            return environment::Method::operation(Class::EnvironmentMap, name, descriptor)
                .map(Self::EnvironmentLookup);
        }
        if let Some(method) =
            super::security_domain::privileged::ControllerMethod::find(builtin, name, descriptor)
        {
            return Some(Self::DoPrivileged(method));
        }
        if let Builtin::Language(class) = builtin
            && let Some(method) = template::Method::operation(class, name, descriptor)
        {
            return Some(Self::Template(method));
        }
        if let Builtin::Language(class @ (Class::Walker | Class::WalkerOption | Class::StackFrame | Class::FrameImpl)) = builtin {
            return walker::Method::operation(class, name, descriptor).map(Self::Walker);
        }
        if let Builtin::Language(class @ (Class::ScopedValue | Class::ScopedCarrier)) = builtin {
            return scoped::Method::operation(class, name, descriptor).map(Self::Scoped);
        }
        if let Builtin::Language(class) = builtin
            && let Some(method) = call_site::Method::operation(class, name, descriptor)
        {
            return Some(Self::CallSite(method));
        }
        if builtin == bootstraps::BUILTIN {
            return bootstraps::Method::METHODS.iter().find_map(|&(n, d, op)| {
                ((name, descriptor) == (n, d)).then_some(Self::Bootstrap(op))
            });
        }
        if let Some(method) = lambda_metafactory::Method::find(builtin, name, descriptor) {
            return Some(Self::LambdaFactory(method));
        }
        if let Some(method) = mh_proxies::Method::find(builtin, name, descriptor) {
            return Some(Self::HandleProxy(method));
        }
        if let Some(method) = method_handle::Method::find(builtin, name, descriptor) {
            return Some(Self::MethodHandle(method));
        }
        if let Some(method) = var_handle::Method::find(builtin, name, descriptor) {
            return Some(Self::VarHandle(method));
        }
        if builtin == shutdown::RUNTIME
            && let Some(method) =
                shutdown::Method::METHODS
                    .iter()
                    .find_map(|&(method, signature, operation)| {
                        ((method, signature) == (name, descriptor)).then_some(operation)
                    })
        {
            return Some(Self::Shutdown(method));
        }
        if builtin == method_type::BUILTIN {
            return method_type::Method::METHODS.iter().find_map(
                |&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor))
                        .then_some(Self::MethodType(operation))
                },
            );
        }
        if builtin == lookup::BUILTIN {
            return lookup::Method::METHODS
                .iter()
                .find_map(|&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor)).then_some(Self::Lookup(operation))
                });
        }
        if builtin == lookup::FACTORY {
            return lookup::Method::FACTORIES
                .iter()
                .find_map(|&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor)).then_some(Self::Lookup(operation))
                });
        }
        if builtin == lookup::CLASS_OPTION {
            return lookup::Method::OPTION_METHODS.iter().find_map(
                |&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor)).then_some(Self::Lookup(operation))
                },
            );
        }
        if builtin == Builtin::Language(Class::Package) {
            return package::Method::operation(Class::Package, name, descriptor).map(Self::Package);
        }
        if let Builtin::Language(Class::Access(class)) = builtin {
            return access_flags::Method::operation(class, name, descriptor).map(Self::Access);
        }
        if let Builtin::Language(Class::Management(class)) = builtin {
            return management::Method::find(class, name, descriptor).map(Self::Management);
        }
        if builtin == Builtin::Language(Class::ReflectModifier) {
            return modifier::Method::METHODS
                .iter()
                .find_map(|&(method, signature, operation)| {
                    ((method, signature) == (name, descriptor))
                        .then_some(Self::ReflectModifier(operation))
                });
        }
        if let Builtin::Language(class) = builtin
            && let Some(method) = module_metadata::directive_method(class, name, descriptor)
        {
            return Some(Self::ModuleDirective(method));
        }
        if let Some(method) = comparator::Method::find(builtin, name, descriptor) {
            return Some(Self::Comparator(method));
        }
        if let Some(method) = functional::Method::find(builtin, name, descriptor) {
            return Some(Self::Functional(method));
        }
        if let Some(method) = predicate::Method::find(builtin, name, descriptor) {
            return Some(Self::Predicate(method));
        }
        if let Some(method) = hex_format::Method::operation(builtin, name, descriptor) {
            return Some(Self::HexFormat(method));
        }
        if matches!(builtin, Builtin::Language(Class::Math | Class::StrictMath))
            && let Some(method) = operation(Class::Math, name, descriptor).or_else(|| {
                math::integer::Method::find(
                    name,
                    descriptor,
                    builtin == Builtin::Language(Class::StrictMath),
                )
                .map(Self::IntegerExact)
            })
        {
            return Some(method);
        }
        if builtin == Builtin::Language(Class::ExactConversionsSupport) {
            return exact::Conversion::find(name, descriptor).map(Self::ExactConversion);
        }
        if matches!(builtin, Builtin::Language(Class::Math | Class::StrictMath))
            && descriptor == "(D)D"
            && let Some(&(_, operation)) = crate::wasm::archive_runtime::math::Unary::METHODS
                .iter()
                .find(|&&(method, _)| method == name)
        {
            return Some(Self::FloatingUnary(operation));
        }
        if builtin == Builtin::Objects
            && let Some(method) = objects::Method::find(name, descriptor)
        {
            return Some(Self::Objects(method));
        }
        if builtin == Builtin::Wrapper(Primitive::Char)
            && let Some(&(_, _, property)) =
                Self::CHARACTER_QUERIES
                    .iter()
                    .find(|&&(method, signatures, _)| {
                        name == method && signatures.contains(&descriptor)
                    })
        {
            return Some(Self::CharacterQuery(property));
        }
        Self::METHODS
            .iter()
            .find_map(|&(class, method, signature, operation)| {
                ((class, method, signature) == (builtin, name, descriptor)).then_some(operation)
            })
    }

    pub fn signatures(builtin: Builtin) -> impl Iterator<Item = (&'static str, &'static str)> {
        let queries = if builtin == Builtin::Wrapper(Primitive::Char) {
            Self::CHARACTER_QUERIES
        } else {
            &[]
        };
        Self::METHODS
            .iter()
            .filter_map(move |&(class, name, descriptor, _)| {
                (class == builtin).then_some((name, descriptor))
            })
            .chain(
                matches!(
                    builtin,
                    instrumentation::INTERFACE | instrumentation::IMPLEMENTATION
                )
                .then_some(instrumentation::Method::METHODS)
                .into_iter()
                .flatten()
                .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == environment::MAP)
                    .then(|| environment::Method::operation_signatures(Class::EnvironmentMap))
                    .into_iter()
                    .flatten(),
            )
            .chain(queries.iter().flat_map(|&(name, descriptors, _)| {
                descriptors
                    .iter()
                    .map(move |&descriptor| (name, descriptor))
            }))
            .chain(
                (builtin == Builtin::Objects)
                    .then(objects::Method::signatures)
                    .into_iter()
                    .flatten(),
            )
            .chain(comparator::Method::signatures(builtin))
            .chain(functional::Method::signatures(builtin))
            .chain(predicate::Method::signatures(builtin))
            .chain(hex_format::Method::operation_signatures(builtin))
            .chain(scoped::Method::signatures(builtin))
            .chain(walker::Method::signatures(builtin))
            .chain(template::Method::signatures(builtin))
            .chain(call_site::Method::signatures(builtin))
            .chain(method_handle::Method::signatures(builtin))
            .chain(lambda_metafactory::Method::signatures(builtin))
            .chain(mh_proxies::Method::signatures(builtin))
            .chain(
                bootstraps::Method::METHODS
                    .iter()
                    .filter_map(move |&(n, d, _)| {
                        (builtin == bootstraps::BUILTIN).then_some((n, d))
                    }),
            )
            .chain(var_handle::Method::signatures(builtin))
            .chain(super::security_domain::privileged::ControllerMethod::signatures(builtin))
            .chain(
                match builtin {
                    Builtin::Language(Class::Management(class)) => {
                        Some(management::Method::signatures(class))
                    }
                    _ => None,
                }
                .into_iter()
                .flatten(),
            )
            .chain(
                (builtin == Builtin::Language(Class::ReflectModifier))
                    .then_some(modifier::Method::METHODS)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == shutdown::RUNTIME)
                    .then_some(&shutdown::Method::METHODS)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == method_type::BUILTIN)
                    .then_some(&method_type::Method::METHODS)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == lookup::BUILTIN)
                    .then_some(&lookup::Method::METHODS)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == lookup::FACTORY)
                    .then_some(&lookup::Method::FACTORIES)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == lookup::CLASS_OPTION)
                    .then_some(&lookup::Method::OPTION_METHODS)
                    .into_iter()
                    .flatten()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
            .chain(
                (builtin == Builtin::Language(Class::ExactConversionsSupport))
                    .then(exact::Conversion::signatures)
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (builtin == Builtin::Language(Class::Package))
                    .then(|| package::Method::operation_signatures(Class::Package))
                    .into_iter()
                    .flatten(),
            )
            .chain(
                match builtin {
                    Builtin::Language(Class::Access(class)) => {
                        Some(access_flags::Method::operation_signatures(class))
                    }
                    _ => None,
                }
                .into_iter()
                .flatten(),
            )
            .chain(
                match builtin {
                    Builtin::Language(class) => Some(module_metadata::directive_signatures(class)),
                    _ => None,
                }
                .into_iter()
                .flatten(),
            )
            .chain(
                matches!(builtin, Builtin::Language(Class::Math | Class::StrictMath))
                    .then(|| {
                        crate::wasm::archive_runtime::math::Unary::METHODS
                            .into_iter()
                            .map(|(name, _)| (name, "(D)D"))
                    })
                    .into_iter()
                    .flatten(),
            )
            .chain(
                matches!(builtin, Builtin::Language(Class::Math | Class::StrictMath))
                    .then(|| {
                        operation_signatures(Class::Math).chain(math::integer::Method::signatures())
                    })
                    .into_iter()
                    .flatten(),
            )
    }

    pub fn since(self) -> u16 {
        match self {
            Self::EnumDescriptor => 12,
            Self::CharacterDescriptor => 15,
            Self::CharacterString => 11,
            Self::CharacterCodePoint => 9,
            Self::CharacterQuery(property) if property as i32 >= crate::java::identifier::CharacterProperty::Emoji as i32 => 21,
            Self::Instrumentation { method, .. } => method.since(),
            Self::TransformClass { module: true } => 9,
            Self::ExactConversion(_) => 23,
            Self::HexFormat(_) => 17,
            Self::IntegerExact(method) => method.since(),
            Self::Clamp(_) => 21,
            Self::MultiplyFull => 9,
            Self::MultiplyHigh { signed: true } | Self::FusedMultiplyAdd { .. } => 9,
            Self::MultiplyHigh { signed: false } => 18,
            Self::SequenceIsEmpty => 15,
            Self::SequenceCompare => 11,
            Self::SequenceGetChars => 24,
            Self::Lookup(method) => method.since(),
            Self::MethodType(method) => method.since(),
            Self::MethodHandle(method) => method.since(),
            Self::Bootstrap(bootstraps::Method::Cast) => 15,
            Self::Bootstrap(_) => 11,
            Self::VarHandle(method) => method.since(),
            Self::Access(method) => method.since(),
            Self::Management(method) => method.since(),
            Self::ModuleMetadata(module_metadata::Method::AccessFlags)
            | Self::ModuleDirective(module_metadata::DirectiveMethod::AccessFlags(_)) => 20,
            Self::ModuleLayer(layer::Method::EnableNative) => 22,
            Self::Template(_) | Self::ModuleNativeAccess => 21,
            Self::Scoped(method) => method.since(),
            Self::Walker(method) => method.since(),
            Self::Objects(method) => method.since(),
            Self::Functional(_) => 8,
            Self::Predicate(method) => method.since(),
            Self::Version
            | Self::VersionDetail(_)
            | Self::VersionParse
            | Self::VersionComponent(_)
            | Self::VersionToString
            | Self::ModuleName
            | Self::ModuleIsNamed
            | Self::ModuleLoader
            | Self::ModuleToString
            | Self::ModuleResource
            | Self::ModuleUpdate(_)
            | Self::ModuleQuery(_)
            | Self::ResolvedModule(_)
            | Self::ModuleMetadata(_)
            | Self::ModuleDirective(_)
            | Self::ModuleVersion(_)
            | Self::ModuleReader(_)
            | Self::ModuleLayer(_) => 9,
            _ => 8,
        }
    }

    pub fn access(self, release: u16) -> u16 {
        if let Self::Instrumentation {
            method,
            abstract_method,
        } = self
        {
            return method.access(abstract_method);
        }
        if matches!(self, Self::ScriptLookup(true) | Self::BlockLookup(true)) {
            return PUBLIC | STATIC | crate::java::classfile::FINAL;
        }
        if matches!(self, Self::SubsetInit) {
            return crate::java::classfile::PROTECTED;
        }
        if matches!(self, Self::SubsetName | Self::SubsetEquals | Self::SubsetHash) {
            return PUBLIC | crate::java::classfile::FINAL;
        }
        if let Self::ClassValue(method) = self {
            return method.access();
        }
        if let Self::ModuleReader(method) = self {
            return method.access();
        }
        if let Self::ReflectModifier(method) = self {
            return method.access(release);
        }
        if let Self::Management(method) = self {
            return method.flags(release);
        }
        if let Self::CallSite(call_site::Method::Hook) = self {
            return crate::java::classfile::PROTECTED;
        }
        if let Self::Comparator(method) = self {
            return method.access();
        }
        PUBLIC
            | match self {
                Self::Definition(_) => 0,
                Self::TransformClass { module: false } if release < 9 => ABSTRACT,
                Self::TransformClass { .. } => 0,
                Self::Functional(method) => method.flags(),
                Self::Predicate(method) => method.flags(),
                Self::HexFormat(method) => method.flags(),
                Self::ModuleLayer(layer::Method::Abstract) => ABSTRACT,
                Self::ModuleLayer(layer::Method::Compose | layer::Method::Finder) => STATIC | crate::java::classfile::VARARGS,
                Self::ModuleLayer(layer::Method::Instance(_) | layer::Method::SystemFinder | layer::Method::Define { associated:true,.. } | layer::Method::Resolve(true, _)) => {
                    STATIC
                }
                Self::ModuleLayer(_) => 0,
                Self::ResolvedModule(_) => 0,
                Self::ModuleMetadata(method) => method.flags(),
                Self::ModuleDirective(method) => method.flags(),
                Self::ModuleVersion(method) => method.flags(),
                Self::Access(method) => method.flags(),
                Self::DoPrivileged(method) => method.flags(release),
                Self::MethodType(method) => method.flags(),
                Self::Template(method) => method.flags(),
                Self::Scoped(method) => method.flags(),
                Self::Walker(method) => method.flags(),
                Self::CallSite(method) => method.flags(),
                Self::MethodHandle(method) => method.flags(),
                Self::LambdaFactory(method) => method.flags(),
                Self::HandleProxy(method) => method.flags(),
                Self::Bootstrap(bootstraps::Method::Invoke) => {
                    STATIC | crate::java::classfile::VARARGS
                }
                Self::Bootstrap(_) => STATIC,
                Self::VarHandle(method) => method.flags(),
                Self::Lookup(method) => method.flags(),
                Self::EnvironmentLookup(_) => 0,
                Self::Shutdown(method) => method.flags(),
                Self::AvailableProcessors | Self::RuntimeMemory(_) | Self::RuntimeGc => NATIVE,
                Self::NativeLibrary {
                    operation: native_library::Operation::MapName,
                    ..
                } => STATIC | NATIVE,
                Self::NativeLibrary { system, .. } => {
                    if system {
                        STATIC
                    } else {
                        0
                    }
                }
                Self::RunFinalization { system } => {
                    if system {
                        STATIC
                    } else {
                        0
                    }
                }
                Self::VersionDetail(runtime_version::Action::Bridge) => crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC,
                Self::VersionDetail(_) => 0,
                Self::Package(package::Method::Caller(_)) => STATIC,
                Self::EnumDescriptor => crate::java::classfile::FINAL,
                Self::CharacterDescriptor
                | Self::SequenceIsEmpty
                | Self::SequenceStream(_)
                | Self::SequenceGetChars
                | Self::VersionComponent(_)
                | Self::VersionToString
                | Self::Package(_)
                | Self::ModuleName
                | Self::ModuleIsNamed
                | Self::ModuleNativeAccess
                | Self::ModuleLoader
                | Self::ModuleToString
                | Self::ModuleResource
                | Self::ModuleUpdate(_)
                | Self::ModuleQuery(_) => 0,
                _ => STATIC,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::FloatingAbs { double } => {
                math::floating_abs(double, linker.classes.target_release(), &mut code);
            }
            Self::Random => {
                let owner = super::collections::random::OWNER;
                let random = linker.builtin_instance(owner);
                let key = if linker.classes.builtin(class)
                    == Some(Builtin::Language(Class::StrictMath))
                {
                    "java/lang/StrictMath/random"
                } else {
                    "java/lang/Math/random"
                };
                let generator = linker.builtin_global(key, Value::Ref(random));
                let init = MethodRef {
                    class: owner.name().into(),
                    name: "<init>".into(),
                    descriptor: "()V".into(),
                };
                let constructor = linker
                    .construct(class, &init, random, random)?
                    .context("missing Random constructor")?;
                let draw = super::documents::virtual_call(owner, "nextDouble", "()D", linker)?;
                locals.push(PAYLOAD);
                code.extend([
                    W::GlobalGet(generator),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Call(linker.initialize(random)),
                    W::StructNewDefault(random),
                    W::LocalTee(0),
                    W::Call(constructor),
                    W::LocalGet(0),
                    W::GlobalSet(generator),
                    W::End,
                    W::GlobalGet(generator),
                    W::Call(draw),
                ]);
            }
            Self::MultiplyFull => code.extend([W::LocalGet(0), W::I64ExtendI32S, W::LocalGet(1), W::I64ExtendI32S, W::I64Mul]),
            Self::Clamp(ty) => math::clamp(ty,class,linker,&mut code)?,
            Self::Sqrt => code.extend([W::LocalGet(0), W::F64Sqrt]),
            Self::Floor => code.extend([W::LocalGet(0), W::F64Floor]),
            Self::Ceil => code.extend([W::LocalGet(0), W::F64Ceil]),
            Self::Rint => code.extend([W::LocalGet(0), W::F64Nearest]),
            Self::Round { double } => locals.extend(math::round(double, &mut code)),
            Self::FloatingNeighbor { double, upward } => {
                math::floating_neighbor(double, upward, &mut code)
            }
            Self::FloatingAfter { double } => math::next_after(double, &mut code),
            Self::Exponent { double } => math::exponent(double, &mut code),
            Self::Ulp { double } => locals.extend(math::ulp(
                double,
                linker.classes.target_release(),
                &mut code,
            )),
            Self::CopySign { double } => math::copy_sign(
                double,
                linker.classes.builtin(class) == Some(Builtin::Language(Class::StrictMath)),
                &mut code,
            ),
            Self::Signum { double } => math::signum(double, &mut code),
            Self::Instrumentation {
                method,
                abstract_method,
            } => {
                if abstract_method {
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::AbstractMethodError),
                    ));
                } else {
                    locals = method.emit(class, linker, &mut code)?;
                }
            }
            Self::CharacterPoint { array, before, limited } => {
                locals = character::traversal::point(array, before, limited, linker, &mut code)?;
            }
            Self::CharacterWalk { array, count } => {
                locals = character::traversal::walk(array, count, linker, &mut code)?;
            }
            Self::EnumDescriptor => {
                super::class_file::constants::describe_enum(class, linker, &mut code)?;
            }
            Self::CharacterDescriptor => {
                super::class_file::constants::character(class, linker, &mut code)?;
            }
            Self::CharacterName => {
                character::validate_code_point(class, 0, linker, &mut code)?;
                let chars = linker.classes.load("[C")?;
                locals.push(PAYLOAD);
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(i32::from(linker.classes.target_release())),
                    W::I32Const(0),
                    W::ArrayNewDefault(chars),
                    W::Call(linker.import(Import::CharacterName)),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(super::link::NULL_REF),
                    W::Else,
                    W::LocalGet(1),
                    W::RefCastNonNull(HeapType::Concrete(chars)),
                    W::StructNew(linker.runtime_string()),
                    W::End,
                ]);
            }
            Self::CharacterCodePoint => {
                super::documents::nonnull(0, linker, &mut code);
                let chars = linker.classes.load("[C")?;
                code.extend(standard::text(0, linker.runtime_string(), chars));
                locals.push(ValType::I32);
                code.extend([
                    W::I32Const(i32::from(linker.classes.target_release())),
                    W::Call(linker.import(Import::CharacterCodePoint)),
                    W::LocalTee(1),
                    W::I32Const(-1),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(linker.exception(Builtin::IllegalArgumentException)));
                code.extend([W::End, W::LocalGet(1)]);
            }
            Self::CharacterString => {
                character::to_chars(class, false, linker, &mut code)?;
                let chars = linker.classes.load("[C")?;
                code.extend([W::RefCastNonNull(HeapType::Concrete(chars)), W::StructNew(linker.runtime_string())]);
            }
            Self::CharacterReverse => code.extend([
                W::LocalGet(0), W::I32Const(255), W::I32And, W::I32Const(8), W::I32Shl,
                W::LocalGet(0), W::I32Const(8), W::I32ShrU, W::I32Or,
            ]),
            Self::CharacterSpace => {
                code_point_range(0, 9, 10, &mut code);
                code_point_range(0, 12, 13, &mut code);
                code.extend([W::I32Or, W::LocalGet(0), W::I32Const(32), W::I32Eq, W::I32Or]);
            }
            Self::ScriptValues => super::enums::values(Builtin::Language(Class::UnicodeScript), linker, &mut code)?,
            Self::ScriptValueOf => super::enums::value_of(Builtin::Language(Class::UnicodeScript), linker, &mut code),
            Self::ScriptLookup(by_name) | Self::BlockLookup(by_name) => {
                use crate::java::identifier::{block, script, CharacterProperty};
                let release = linker.classes.target_release();
                let is_block = matches!(self, Self::BlockLookup(_));
                let (owner, names, lookup, property) = if is_block {
                    (Class::UnicodeBlock, block::names(release), Import::UnicodeBlockName, CharacterProperty::UnicodeBlock)
                } else {
                    (Class::UnicodeScript, script::names(release), Import::UnicodeScriptName, CharacterProperty::UnicodeScript)
                };
                let builtin = Builtin::Language(owner);
                code.push(W::Call(linker.initialize(class)));
                for _ in names {
                    code.push(W::Block(BlockType::Empty));
                }
                if by_name {
                    super::documents::nonnull(0, linker, &mut code);
                    let chars = linker.classes.load("[C")?;
                    code.extend(standard::text(0, linker.runtime_string(), chars));
                    code.extend([
                        W::I32Const(i32::from(release)),
                        W::Call(linker.import(lookup)),
                    ]);
                } else {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(i32::from(release)),
                        W::I32Const(property as i32),
                        W::I32Const(0),
                        W::Call(linker.import(Import::CharacterProperty)),
                    ]);
                }
                code.extend([
                    W::LocalTee(1),
                    W::I32Const(-1),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                locals.push(ValType::I32);
                code.extend(exceptions::throw_new(linker.exception(Builtin::IllegalArgumentException)));
                code.push(W::End);
                if is_block && !by_name {
                    code.extend([
                        W::LocalGet(1), W::I32Const(-2), W::I32Eq,
                        W::If(BlockType::Empty),
                        W::RefNull(super::link::NULL_REF),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(1),
                    W::BrTable(std::borrow::Cow::Owned((0..names.len() as u32).collect()), 0),
                ]);
                for &name in names {
                    code.extend([
                        W::End,
                        W::GlobalGet(linker.object_constant(builtin, name).index),
                        W::Return,
                    ]);
                }
            }
            Self::SubsetInit => {
                super::documents::nonnull(1, linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    super::documents::cast(class),
                    W::LocalGet(1),
                    W::StructSet { struct_type_index: class, field_index: 0 },
                ]);
            }
            Self::SubsetName => super::documents::field(class, 0, 0, &mut code),
            Self::SubsetEquals => code.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq]),
            Self::SubsetHash => code.extend([
                W::LocalGet(0),
                W::Call(super::instant::static_call(
                    class, Builtin::System, "identityHashCode", "(Ljava/lang/Object;)I", linker,
                )?),
            ]),
            Self::ClassValue(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Definition(Some(index)) => super::documents::field(class, index, 0, &mut code),
            Self::Definition(None) => {
                for arg in 1..=2 {
                    super::documents::nonnull(arg, linker, &mut code);
                }
                for index in 0..=1 {
                    code.extend([
                        W::LocalGet(0),
                        super::documents::cast(class),
                        W::LocalGet(index + 1),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: index,
                        },
                    ]);
                }
            }
            Self::TransformClass { module } => {
                if module {
                    let transform = super::documents::virtual_call(
                        Builtin::Language(Class::ClassFileTransformer),
                        "transform",
                        TRANSFORM_CLASS,
                        linker,
                    )?;
                    code.extend(std::iter::once(0).chain(2..=6).map(W::LocalGet));
                    code.push(W::Call(transform));
                } else if linker.classes.target_release() >= 9 {
                    code.push(W::RefNull(super::link::NULL_REF));
                } else {
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::AbstractMethodError),
                    ));
                }
            }
            Self::MultiplyHigh { signed } => locals.extend(math::multiply_high(signed, &mut code)),
            Self::FusedMultiplyAdd { double } => {
                let operation = if double {
                    Import::MathFmaDouble
                } else {
                    Import::MathFmaFloat
                };
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.import(operation)),
                ]);
            }
            Self::Trigonometric(import) => {
                let import = if linker.classes.builtin(class) == Some(Builtin::Language(Class::StrictMath)) {
                    match import { Import::MathSin => Import::StrictSin, _ => Import::StrictCos }
                } else { import };
                code.extend([W::LocalGet(0), W::Call(linker.import(import))])
            }
            Self::FloatingBinary(operation) => {
                let operation = if linker.classes.builtin(class) == Some(Builtin::Language(Class::StrictMath)) {
                    match operation {
                        Import::MathPow => Import::StrictPow,
                        Import::MathAtan2 => Import::StrictAtan2,
                        Import::MathHypot => Import::StrictHypot,
                        other => other,
                    }
                } else { operation };
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.import(operation)),
                ]);
            }
            Self::FloatingUnary(operation) => {
                let import = if linker.classes.builtin(class) == Some(Builtin::Language(Class::StrictMath)) {
                    Import::StrictUnary
                } else { Import::MathUnary };
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(operation as i32),
                    W::Call(linker.import(import)),
                ]);
            }
            Self::Angles(degrees) => {
                code.push(W::LocalGet(0));
                if linker.classes.target_release() == 8 {
                    let half_turn = W::F64Const(180.0.into());
                    let pi = W::F64Const(std::f64::consts::PI.into());
                    code.extend(if degrees {
                        [half_turn, W::F64Mul, pi, W::F64Div]
                    } else {
                        [half_turn, W::F64Div, pi, W::F64Mul]
                    });
                } else {
                    let scale = if degrees {
                        180.0 / std::f64::consts::PI
                    } else {
                        std::f64::consts::PI / 180.0
                    };
                    code.extend([W::F64Const(scale.into()), W::F64Mul]);
                }
            }
            Self::ExactConversion(conversion) => conversion.emit(0, &mut code),
            Self::IntegerExact(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Self::Package(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Lookup(method) => locals = method.emit(class, linker, &mut code)?,
            Self::MethodType(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Template(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Walker(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Scoped(method) => locals = method.emit(linker, &mut code)?,
            Self::CallSite(method) => locals = method.emit(linker, &mut code)?,
            Self::LambdaFactory(method) => locals = method.emit(class, linker, &mut code)?,
            Self::HandleProxy(method) => locals = method.emit(class, linker, &mut code)?,
            Self::MethodHandle(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Bootstrap(method) => locals = method.emit(class, linker, &mut code)?,
            Self::VarHandle(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Objects(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ModuleNativeAccess => {
                module::native_access(class, linker, &mut code);
                locals = vec![ValType::I32];
            }
            Self::ModuleUpdate(op) => return module::update(op, None, linker, code),
            Self::ModuleQuery(query) => locals = query.emit(class, linker, &mut code)?,
            Self::ModuleLayer(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ResolvedModule(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ModuleMetadata(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ModuleDirective(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ModuleVersion(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Access(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ReflectModifier(method) => locals = method.emit(linker, &mut code),
            Self::ModuleReader(method) => locals = method.emit(class, linker, &mut code)?,
            Self::ModuleToString => module::to_string(class, linker, &mut code)?,
            Self::ModuleResource => {
                return super::resource::module::Access::Module.emit(None, linker, code);
            }
            Self::Comparator(method) => locals = method.emit(linker, &mut code)?,
            Self::Functional(method) => locals = method.emit(linker, &mut code)?,
            Self::Predicate(method) => locals = method.emit(linker, &mut code)?,
            Self::HexFormat(method) => locals = method.emit(class, linker, &mut code)?,
            Self::DoPrivileged(method) => locals = method.emit(class, linker, &mut code)?,
            Self::AccessContext => {
                locals = super::security_domain::context::controller_get(class, linker, &mut code)?;
            }
            Self::AccessCheck => {
                super::security_domain::context::controller_check(class, linker, &mut code)?;
            }
            Self::SystemSecurityManager(set) => {
                super::security_domain::manager::system_manager(set, linker, &mut code);
            }
            Self::SequenceStream(points) => {
                super::streams::sequence_stream(points, linker, &mut code);
            }
            Self::SequenceIsEmpty => {
                let length = super::documents::virtual_call(
                    Builtin::Language(Class::CharSequence),
                    "length",
                    "()I",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(length), W::I32Eqz]);
            }
            Self::SequenceCompare => locals = char_sequence::compare(linker, &mut code)?,
            Self::SequenceGetChars => char_sequence::get_chars(class, linker, &mut code)?,
            Self::CharCount => code.extend([
                W::LocalGet(0),
                W::I32Const(0x10000),
                W::I32GeS,
                W::I32Const(1),
                W::I32Add,
            ]),
            Self::CodePointRange { first, last } => {
                code_point_range(0, first, last, &mut code);
            }
            Self::SurrogatePair => {
                code_point_range(0, 0xd800, 0xdbff, &mut code);
                code_point_range(1, 0xdc00, 0xdfff, &mut code);
                code.push(W::I32And);
            }
            Self::ToCodePoint => character::combine_surrogates(0, 1, &mut code),
            Self::SurrogateUnit { high } => {
                character::surrogate(0, high, &mut code);
            }
            Self::ToChars { write_destination } => {
                locals.extend_from_slice(character::to_chars(
                    class,
                    write_destination,
                    linker,
                    &mut code,
                )?);
            }
            Self::CodePointAt { limited } => {
                locals.extend(character::array::code_point_at(limited, linker, &mut code)?);
            }
            Self::CodePointCount => {
                locals.extend(character::array::code_point_count(linker, &mut code)?);
            }
            Self::CharacterCase(operation) => code.extend([
                W::LocalGet(0),
                W::I32Const(operation),
                W::I32Const(i32::from(linker.classes.target_release())),
                W::Call(linker.import(Import::CharacterCase)),
            ]),
            Self::Identifier(mask) => code.extend([
                W::LocalGet(0),
                W::I32Const(i32::from(linker.classes.target_release())),
                W::Call(linker.import(Import::IdentifierFlags)),
                W::I32Const(mask),
                W::I32And,
                W::I32Const(mask),
                W::I32Eq,
            ]),
            Self::CharacterQuery(property) => {
                use crate::java::identifier::CharacterProperty::{DigitValue, IsDigit};
                let ascii = matches!(property, IsDigit);
                if ascii {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(128),
                        W::I32LtU,
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(0),
                        W::I32Const(i32::from(b'0')),
                        W::I32Sub,
                        W::I32Const(10),
                        W::I32LtU,
                        W::Else,
                    ]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(i32::from(linker.classes.target_release())),
                    W::I32Const(property as i32),
                    if matches!(property, DigitValue) {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::Call(linker.import(Import::CharacterProperty)),
                ]);
                if ascii {
                    code.push(W::End);
                }
            }
            Self::ForDigit => code.extend([
                W::LocalGet(1),
                W::I32Const(2),
                W::I32Sub,
                W::I32Const(34),
                W::I32LeU,
                W::LocalGet(0),
                W::LocalGet(1),
                W::I32LtU,
                W::I32And,
                W::If(BlockType::Result(ValType::I32)),
                W::LocalGet(0),
                W::I32Const(i32::from(b'0')),
                W::I32Const(i32::from(b'a' - 10)),
                W::LocalGet(0),
                W::I32Const(10),
                W::I32LtU,
                W::Select,
                W::I32Add,
                W::Else,
                W::I32Const(0),
                W::End,
            ]),
            Self::IntegerAbs { long } => {
                let (zero, subtract, nonnegative) = if long {
                    (W::I64Const(0), W::I64Sub, W::I64GeS)
                } else {
                    (W::I32Const(0), W::I32Sub, W::I32GeS)
                };
                code.extend([
                    W::LocalGet(0),
                    zero.clone(),
                    W::LocalGet(0),
                    subtract,
                    W::LocalGet(0),
                    zero,
                    nonnegative,
                    W::Select,
                ]);
            }
            Self::Min(primitive) | Self::Max(primitive) => {
                min_max(primitive, matches!(self, Self::Min(_)), &mut code)
            }
            Self::ModuleName | Self::ModuleIsNamed | Self::ModuleLoader => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: if matches!(self, Self::ModuleLoader) {
                            module::LOADER
                        } else {
                            0
                        },
                    },
                ]);
                if matches!(self, Self::ModuleIsNamed) {
                    code.extend([W::RefIsNull, W::I32Eqz]);
                }
            }
            Self::ObjectsEqual => {
                let method = MethodRef {
                    class: Builtin::Object.name().into(),
                    name: "equals".into(),
                    descriptor: "(Ljava/lang/Object;)Z".into(),
                };
                let (equals, _) = linker.virtual_call(OBJECT, &method, false)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(equals),
                ]);
            }
            Self::Version => code.push(W::Call(linker.runtime_version())),
            Self::AvailableProcessors => {
                code.push(W::Call(linker.import(Import::AvailableProcessors)));
            }
            Self::RuntimeMemory(import) => code.push(W::Call(linker.import(import))),
            Self::RuntimeGc => code.push(W::Call(linker.import(Import::CollectGarbage))),
            Self::RunFinalization { system } => {
                locals = super::finalization::drain(u32::from(!system), linker, &mut code)?;
            }
            Self::Management(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Shutdown(method) => locals = method.emit(linker, &mut code)?,
            Self::VersionDetail(method) => locals = method.emit(class, linker, &mut code)?,
            Self::VersionComponent(index) => {
                let array = linker.classes.load("[I")?;
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: 1,
                    },
                    W::RefCastNonNull(HeapType::Concrete(array)),
                    W::I32Const(index as i32),
                    W::ArrayGet(array),
                ]);
            }
            Self::VersionToString => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                    W::RefCastNonNull(HeapType::Concrete(linker.runtime_string())),
                ]);
            }
            Self::VersionParse => {
                let array = linker.classes.load("[I")?;
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                let version = linker.builtin_instance(Builtin::Language(Class::RuntimeVersion));
                code.push(W::LocalGet(0));
                exceptions::check_nonnull(
                    &mut code,
                    0,
                    linker.exception(Builtin::NullPointerException),
                );
                code.push(W::Drop);
                code.extend(standard::text(0, string, chars));
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(array),
                    W::Call(linker.import(Import::ParseRuntimeVersion)),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalArgumentException),
                ));
                code.extend([
                    W::End,
                    W::LocalGet(1),
                    W::RefCastNonNull(HeapType::Concrete(array)),
                    W::I32Const(0),
                    W::ArrayGet(array),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NumberFormatException),
                ));
                code.extend([
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::StructNew(version),
                ]);
                locals.push(PAYLOAD);
            }
            Self::GetProperty { .. } | Self::SetProperty { .. } => {
                let default = matches!(self, Self::GetProperty { default: true });
                let setter = if let Self::SetProperty { clear } = self {
                    Some(clear)
                } else {
                    None
                };
                locals.extend(super::system_properties::named(
                    setter, default, linker, &mut code,
                )?);
            }
            Self::GetProperties => {
                locals.extend(super::system_properties::get_all(class, linker, &mut code)?);
            }
            Self::LineSeparator => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let value = linker.builtin_global("java/lang/System/lineSeparator", Value::Ref(string));
                code.extend([
                    W::GlobalGet(value),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::ArrayNewFixed {
                        array_type_index: chars,
                        array_size: 0,
                    },
                    W::Call(linker.import(Import::SystemLineSeparator)),
                    W::StructNew(string),
                    W::GlobalSet(value),
                    W::End,
                    W::GlobalGet(value),
                ]);
            }
            Self::SetProperties => super::system_properties::replace(linker, &mut code),
            // WASI stdin/stdout streams do not imply a controlling terminal.
            Self::SystemConsole => code.push(W::RefNull(super::link::NULL_REF)),
            Self::InheritedChannel => locals.extend(
                super::filesystem::path::channel::socket::inherited::emit(linker, &mut code)?,
            ),
            Self::NativeLibrary { operation, system } => {
                locals.extend(operation.emit(system, false, linker, &mut code)?);
            }
            Self::EnvironmentSnapshot => {
                locals.extend(super::system_properties::environment(
                    class, linker, &mut code,
                )?);
            }
            Self::EnvironmentLookup(method) => {
                locals.extend(method.emit(class, linker, &mut code)?)
            }
            Self::CollectGarbage => code.push(W::Call(linker.import(Import::CollectGarbage))),
            Self::GetEnvironment => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                super::documents::nonnull(0, linker, &mut code);
                code.extend(standard::text(0, string, chars));
                code.extend([
                    W::Call(linker.import(Import::SystemEnvironment)),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(HeapType::Concrete(string)),
                    W::Else,
                    W::LocalGet(1),
                    W::StructNew(string),
                    W::End,
                ]);
                locals.push(PAYLOAD);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn code_point_range(local: u32, first: i32, last: i32, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(local));
    if first != 0 {
        code.extend([W::I32Const(first), W::I32Sub]);
    }
    code.extend([W::I32Const(last - first), W::I32LeU]);
}
