//! Class and member linkage for archive entry points.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    io::{Read, Seek},
    rc::Rc,
};

use anyhow::{Context, Result, bail, ensure};
use wasm_encoder::{
    AbstractHeapType, BlockType, CodeSection, ConstExpr, CustomSection, DataCountSection,
    ElementSection, Elements, EntityType, ExportKind, ExportSection, FunctionSection,
    GlobalSection, GlobalType, HeapType, ImportSection, Instruction as W, MemorySection,
    MemoryType, Module, RefType,
    TableSection, TableType, TagKind, TagSection, TagType, TypeSection, ValType,
};

use crate::java::{
    JavaVersion,
    binary_archive::{BinaryArchive, Kind},
    classfile::{
        ABSTRACT, ENUM, FINAL, FieldRef, INTERFACE, Literal, MethodRef, NATIVE, PRIVATE, PROTECTED,
        PUBLIC, STATIC, SYNCHRONIZED, SYNTHETIC,
    },
};
use crate::wasm::{
    archive_runtime::{self, Import},
    dynamic_class,
};

use super::{
    Body, Signature, Value,
    annotation::{
        declarations as annotation_declarations, instances, queries as annotation_queries,
    },
    arrays::{
        ArrayCopy, Component, DynamicArrays, Helper as ArrayHelper, RuntimeArrayTypes, TypeTests,
    },
    body::Emission,
    boxing::Primitive,
    classes::{Classes, NestHostFailure, OBJECT, package},
    collections::{self, resource_bundle::load as bundles},
    command::{self, Launch},
    concat, concurrent,
    data::{PassiveData, TextData},
    declarations::{object_constant_access, object_constant_declared_type, object_constants},
    enums,
    exceptions::{self, Builtin, BuiltinMethod, LinkageFailure, PAYLOAD, TAG},
    field_type, lambda, lower,
    platform::{self, NamedModule},
    proxy, record,
    reflection::{self, Call, Hint, Kind as MemberKind, Member, Operation, Registry, generic},
    resource::{
        self, Table, object_input::graph as object_graph, object_output::graph as output_graph,
    },
    services,
    servlet::{self, deployment},
    stack_trace, standard, streams,
    threads::{self, scheduler, shutdown},
};

#[cfg(feature = "swing")]
#[path = "../../../crates/unjw-swing/bridge/link/mod.rs"]
mod swing;
#[cfg(feature = "remote-rmi")]
mod remote_rmi;
mod batches;
mod compute;
mod isolation;
mod builtin_entries;
pub(in crate::wasm) use builtin_entries::{
    builtin_reflection_uses_caller, builtin_static_field, compile_builtin_dispatch,
    compile_builtin_proxy, compile_builtin_proxy_default, compile_builtin_reflection,
    compile_builtin_static_field, compile_resolution_throwable, inherited_builtin_field,
};
use builtin_entries::{emit_proxy_default, emit_runtime_proxy};
#[cfg(test)]
pub(super) mod size_profile;
mod browser;
pub use browser::{compile_binary_browser, compile_binary_display};
pub(super) mod builder_join;
mod class_names;
mod discovery;
mod discovery_vm;
pub(super) mod jsp_getters;
mod enum_view;
mod final_methods;
mod handle_metadata;
pub(super) mod immediate;
mod launcher_agent;
mod literal_hash;
mod module_linkage;
mod remainder;
mod shared_mirrors;
mod simple_methods;
mod sparse_switch;
mod validation;
pub(super) use discovery_vm::Param as SyntheticParam;
mod invocation;

use batches::Batches;

pub(super) const CLASS_INITIALIZER: &str = "<clinit>";
pub(super) const CONSTRUCTOR: &str = "<init>";

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) enum PackageLocation {
    Platform,
    ClassPath,
    Module(usize),
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct PackageKey {
    name: String,
    loader: u8,
    location: PackageLocation,
}

use deployment::injection::Bean;

#[derive(Clone, Eq, Hash, PartialEq)]
enum Task {
    Compute(compute::Phase),
    Method(MethodRef),
    ResolvedAccessError,
    ThrowingDefault {
        class: Option<u32>,
        name: String,
        exception: u32,
        message: u32,
    },
    ArrayMethod(MethodRef, lower::ArrayProof),
    InternalMethod(MethodRef, lower::Reduction),
    EnumView(MethodRef),
    EnumSnapshot,
    LiteralProxyClass(MethodRef),
    AnnotationInvoke(u32, instances::Method),
    ProxyInvoke(u32, u32, MethodRef),
    InvokeProxyDefault(u32),
    InheritedProxyDefault,
    ProxyDefaultEntry(u32, MethodRef),
    ProxyMethodObject(u32, u32),
    ProxyDeclaredExecutables(u32, MemberKind),
    ProxyConstructor(u32),
    ProxyClassLookup(u32),
    LambdaWriteReplace(u32),
    RuntimeProxyCreate,
    RuntimeProxyTypes(Vec<u32>),
    RuntimeProxyVisible,
    RuntimeProxyModule,
    RuntimeProxyInvalid,
    SyntheticInvocationEntry(u32, MethodRef),
    EmptyAnnotations,
    RepeatableAnnotations,
    DeclarationAnnotations(annotation_declarations::Source),
    QueryAnnotation(annotation_queries::Query),
    GenericQuery(generic::Query),
    GenericTypeFactory(generic::types::Class),
    GenericQueryPage(generic::Query, u32),
    GenericDefault(generic::Query),
    AnnotatedTypePage(u32),
    ParameterPage(u32),
    ParameterAnnotationPage(u32),
    EnclosingExecutable(MemberKind),
    DefinedEnclosingExecutable(MemberKind),
    LinkedFinalMethods,
    FormatLocale,
    ServletTrailerSupplier,
    ServletAllow,
    FieldUpdaterAccess(u32),
    FieldUpdaterFactory(concurrent::field_updater::Kind, u32, u32, u32),
    MonitorBody(MethodRef),
    Monitor(super::monitor::Operation),
    MonitorAcquisitionDepth,
    ManagementThreadSnapshot,
    LinkedClassCount,
    ThreadContention(threads::contention::Action),
    MonitorContention,
    Thread(scheduler::Operation),
    LockQueue(super::concurrent::locks::queue::Operation),
    Reference(super::references::Helper),
    Initialize(u32),
    ArenaGrow,
    ArenaAlloc(u32),
    TreeFold(u32, u32),
    RegisterFinalizable,
    SaveInitializationError,
    DrainTaskScopes,
    Virtual(VirtualCall),
    HandleInvoke(u32, MethodRef),
    ReleaseDependents,
    ReleaseRequestBean,
    CdiAnnotationRoles,
    ValidateCdiQualifiers,
    MergeCdiQualifiers,
    CdiLookup,
    SelectedPoint,
    ContextAccess,
    DestroyClient,
    CdiTypedReferences,
    CdiAnnotatedTypes,
    InjectionPoints,
    EventPoints,
    EventTypes,
    EventLiterals,
    InstanceWildcards,
    CdiMatchingTypes,
    InstanceLiterals,
    InstanceClasses,
    BeanSession,
    ClientProxy(u32, u32),
    ExtensionClient(u32, u32, i32, u32),
    ClientInvoke(u32, u32, MethodRef),
    DecoratorInvoke(u32, u32, MethodRef),
    DirectDecorator(u32, usize, MethodRef),
    DecoratorSelf(u32, u32, MethodRef),
    AroundInvoke(u32, u32, MethodRef),
    LifecycleInvoke(u32),
    InvocationContext(u32, MethodRef),
    BeanFactory(Bean),
    TransientInjection(usize),
    OverrideInjection,
    Discovery(usize),
    SyntheticDispose(usize),
    QualifierPredicate(usize),
    Dispose(Option<u32>, MethodRef),
    UnboxInjection(Primitive),
    ProviderTarget(Bean),
    DirectHandleAdapter(usize),
    DirectHandleMember,
    DirectHandleKind,
    DirectHandlePage(usize),
    HandleDispatch,
    HandleConversion,
    ExplicitHandleConversion,
    HandleFind(bool, super::language::method_handle::member::Search),
    HandleFindConstructor(u32),
    HandleBind(u32),
    HandleFindSpecial,
    SpecialAdapter,
    HandleConstruct,
    DirectHandleDispatch,
    VarHandleAccess(MethodRef),
    LazyVariableAccess(super::language::var_handle::lazy::Path, bool, u32),
    FieldHandleFind(super::language::var_handle::fields::Access, bool, u32),
    HandleFieldSearch(u32),
    NestHost,
    Nestmates,
    Array(ArrayHelper),
    DeepArrayText,
    ManagementData(super::language::management::open_data::Mapping),
    FromOpenValue,
    ValidateOpenType,
    ArrayCopyMessage,
    ArrayCopy,
    CharBuffer(super::nio::char_buffer::Helper),
    FillInputBuffer,
    Import(Import),
    SignalHost(crate::wasm::signals::Host),
    SignalPoll,
    Start(u32),
    LauncherSetup(Option<command::Agent>, u32),
    Main(Launch),
    BrowserLoop,
    BrowserPaintable,
    BootPhase(Launch, command::boot::Phase),
    ScheduleMain(u32),
    MainWithScopes(u32),
    Literal(Rc<[u16]>),
    LiteralHash(u32),
    LiteralHashSet(u32, u32),
    KnownStringEncoding(i32),
    KnownStringDecoding {
        range: bool,
    },
    CompactMatch([i64; 3]),
    DfaMatch(u32),
    MethodType(super::language::method_type::Constant),
    MethodHandlesLookup(u32),
    InternMethodType,
    CreateMethodType,
    RenderMethodType(bool),
    DynamicConstant(u32, u16),
    MethodHandleLiteral(u32, u16),
    CopyConstantFailure,
    BuiltinClassStream,
    ResourceSearch,
    ResourceUrlByAddress,
    NativeUrlConstructor,
    UrlHandlerLookup,
    ModuleUpdate(super::language::module::Update, u32),
    ModuleLinkage(u32, u16, u32, Option<u32>),
    ModuleResourceEntry,
    ModuleResourceAllowed,
    ModuleResourceNames,
    ScopedResource(resource::module::Access, u32),
    Resources(resource::Lookup),
    IndexedResources(resource::Lookup),
    Mirror(u32),
    AgentMirror(u32),
    ProxyOriginMirror(u32),
    ClassPackage,
    Package(PackageKey, Option<usize>, Option<usize>),
    LoaderPackageMap,
    AgentManifestPackage,
    RegisterLoaderPackage,
    RegisterPackageName(String, u8, bool),
    DefinedClassPackage,
    CallerPackageQuery(resource::packages::CallerQuery, u8),
    BootstrapPackageQuery(resource::packages::CallerQuery),
    ProtectionDomain(
        u8,
        Option<String>,
        Option<super::security_domain::SignerChains>,
    ),
    ArchiveCodeSigners(super::security_domain::SignerChains),
    Loader(u8),
    LoaderRegisterParallel(u32),
    #[cfg(feature = "native-access")]
    NativeLoad(bool, bool),
    #[cfg(feature = "native-access")]
    NativeLoaderId,
    #[cfg(feature = "native-access")]
    CheckNativeAccess,
    #[cfg(feature = "native-access")]
    NativeLoaderLookup,
    LoaderRecordInitiation,
    NamedModule(NamedModule),
    ArchiveModule(usize),
    ModuleGraph(super::language::layer::View, bool),
    ModuleGraphLookup(super::language::layer::View),
    ResolvedModule(String),
    ModuleMetadataLookup(super::language::module_metadata::Kind),
    ModuleDescriptorWithPackages(String),
    ModuleMetadata(super::language::module_metadata::Kind, String),
    CurrentThread,
    MainThread,
    ThreadGroupRoot(bool),
    VirtualThreadGroup,
    RuntimeVersion,
    RuntimeInstance,
    GuestExit,
    ResolveClass,
    AgentClassLookup,
    ResolveClassPage(u32),
    ArchiveClassMissingDependency(String, exceptions::DefinitionTrace, u8),
    ResolveLinkageClass,
    VerifyHandlerType,
    LoadVerificationClass,
    ThrowVerifyError,
    ThrowNegativeArraySize,
    NewImplicitNpe,
    DecimalOverflow {
        boundary: bool,
    },
    DatePatternPreset(archive_runtime::zoned_date_time::pattern::Plan, bool),
    FloatingRemainder(Value),
    CheckedLongRemainder,
    SingleThreadedScan,
    ScratchAvailable,
    ForName(u8),
    ReflectForName(u32),
    LoaderStep(resource::delegation::Step),
    LookupInitialization(super::language::lookup::initialization::Step),
    ForNameLookup,
    ForNameWithoutInitialization {
        public_call: bool,
    },
    ForNameLiteral(u8, u32),
    ForNameAbsent(u8),
    ForNameSet {
        scope: u8,
        classes: Vec<u32>,
        has_absent: bool,
    },
    ServiceLoad(u32, services::LoaderChoice),
    JdbcDriverManager(u8, super::sql::manager::drivers::Operation),
    ServiceAccess(u32),
    ArrayClass,
    ShallowSize,
    InitializeMirror,
    ShouldInitializeMirror,
    SerializationLookup,
    SerializationLookupPage(i32),
    SerializationFactory(resource::serialization::Target),
    NormalizeSerialPersistentFields,
    SerializationHook(resource::serialization::hooks::Kind),
    SerializationHookTarget(resource::serialization::hooks::Kind, u32),
    InitializeSerialFilters,
    ObjectGraph(object_graph::Helper),
    ObjectGraphFactory(u32, u32),
    AllocateStreamProxy,
    ProxyStreamDescriptor,
    ObjectGraphField(u32, u32),
    ObjectGraphRecord(u32),
    ObjectInputCallback(u32),
    ObjectOutputGraph(output_graph::Helper),
    ObjectOutputFactory(u32),
    ObjectOutputDescriptor(resource::serialization::Target),
    ObjectOutputFields(u32),
    ObjectOutputDefaultFields(u32),
    CastDetail,
    ClassAssignable,
    DefinedClassAssignable,
    RawClassInterfaces,
    DefinedPermittedSubclasses,
    MessageTemporal,
    SealedSubtypeAllowed,
    MemberClassNames,
    CheckMemberClassAccess,
    CacheMemberClassError,
    ConstructResolutionThrowable(String, bool),
    AnnotationMetadata,
    DynamicAnnotationMetadata,
    ClassNewInstance(u32, u32),
    PrimitiveMirror(Primitive),
    SharedArrayMirrorId,
    LocalMirrorIndex,
    StandardStreamDelegate,
    LookupDefinedConstructor(bool),
    DefinedVirtualImport(String, MethodRef),
    BuiltinReceiver(String, bool),
    BuiltinVirtualImport(bool, MethodRef, &'static str),
    SyntheticVirtualImport(MethodRef, bool),
    DispatchEntry(u32, DispatchEntryKind, MethodRef),
    ArchiveClassId(u32),
    EnumerateDefinedMembers(MemberKind, bool),
    QueryDefinedMethods(bool, bool),
    QuerySpecialMethod,
    QueryLauncherMethod,
    SpecialDeclaration,
    DefinedMethodMetadata,
    DeclaredPublicMethods,
    DeclaredPublicFields,
    EnumerateDefinedFields(bool),
    QueryDefinedFields(bool, bool),
    DefinedClassReflection(u32, dynamic_class::ClassMetadata),
    DefinedRecordAccessor,
    DefinedDeclarationAnnotation(u32, bool, archive_runtime::method_metadata::Query),
    ArchiveClassAnnotations,
    InheritableAnnotation,
    DefinedFieldReflection(u32, archive_runtime::method_metadata::Query),
    DefinedExecutableReflection(
        MemberKind,
        u32,
        u32,
        archive_runtime::method_metadata::Owner,
        archive_runtime::method_metadata::Query,
    ),
    AccessDefinedField(u32, Call),
    AccessLinkedBuiltinField(u32, Call),
    CheckDefinedMemberAccess,
    OverrideDefinedMemberAccess,
    DefinedFieldStorage(u32, usize, bool),
    SymbolicField(dynamic_class::FieldOperation, String),
    BuiltinStaticField(FieldRef),
    SymbolicInvocation(dynamic_class::InvocationKind, String),
    InvocationEntry {
        caller: u32,
        actual: Option<u32>,
        synthetic: bool,
        kind: dynamic_class::InvocationKind,
        interface: bool,
        target: MethodRef,
    },
    ThrowFieldLinkage,
    ReflectMissingExecutable,
    InitializeAwtComponent,
    InitializeNioProvider(bool),
    ReadDefinedParameters,
    AllocateDefinedObject(u32, i32),
    UnsafeAllocatePage(Box<[u32]>),
    AllocateResolvedObject,
    AllocateLinkedArray(u32),
    MemberConstraint(i32, i32, String),
    ConstrainedCall {
        target: u32,
        descriptor: String,
        receiver: Option<u32>,
        check: u32,
    },
    ConstructDefinedObject(MethodRef),
    ResolvedConstructor(u32, u16, MethodRef),
    ResolvedConstructorImport(String),
    ScopedReflectLookup(MethodRef),
    FindBeanMethod,
    DeploymentSource(String, bool),
    VerifyReflectClass,
    CheckClassPreparation,
    InvokeDefinedMember(MemberKind),
    InvokeDefinedSpecial,
    CheckReflectiveExecutableAccess(MemberKind),
    CanAccessMember(MemberKind),
    LinkedMethodOrigin,
    LinkedMethodDetails,
    LinkedReflectionMetadata(archive_runtime::method_metadata::Owner),
    LocalReflectionMetadata(
        archive_runtime::method_metadata::Owner,
        archive_runtime::method_metadata::Query,
    ),
    LinkedMemberFactory(archive_runtime::method_metadata::Owner),
    LinkedFieldStorage,
    RegisterLinkedParameter,
    ReflectionClassIndex,
    ProxyExecutableAdapter(u32, Call),
    InitializeDefinedClass,
    ReadClassDataElement,
    UnboxDefinedArgument,
    ReflectInvoke(u32, Call),
    ReflectRoute(Call),
    ReflectRoutePage(Call, u32),
    ReflectOverride(u32, reflection::Override),
    OverrideReflectiveMember(MemberKind),
    ReflectHelper(reflection::InvokeHelper),
    ReflectAdapter(u32, Call),
    NestHostFailure(NestHostFailure),
    MissingClassCause {
        legacy_symbol: Option<(u32, String)>,
        missing: String,
    },
    ReflectCallerAdapter(u32, u32),
    BuiltinReflectiveEntry(Option<u32>, MethodRef),
    Dynamic(u32, u16, Option<u32>, Option<Box<(MethodRef, usize)>>),
    BootstrapSite(u32, u16, MethodRef, usize),
    LambdaInvoke(u32, usize),
    IntegralChars,
    ConcatStrings(u32),
    SparseSwitch(u32),
    BitSetHelper(collections::BitSetHelper),
    ListHelper(collections::ListHelper),
    TreeSetHelper(collections::TreeSetHelper, bool),
    DequeHelper(collections::DequeHelper),
    StreamHelper(streams::Helper),
    MapHelper(collections::map::Helper),
    MapReservation(collections::map::Reservation),
    EnumMapNull,
    BundleRequest(bundles::Scope, bundles::Request),
    ClearBundleEntries(Option<bundles::Scope>),
    JmxReconnect,
    BundleConstructor,
    BundleCandidate(bundles::Scope),
    BundlePath(bundles::Scope),
    BundleFactory(bundles::Source),
    PackedBundle,
    PropertyLookup(Vec<u8>),
    PreparedLoad(Vec<u8>),
    SharedPropertiesLoad(u32),
    UnlinkFork,
    Services(services::Helper),
    SharedProviders(u8),
    ExportProviders(u8),
    StackCapture(stack_trace::Capture),
    StackPrint(stack_trace::Sink),
    FutureRefresh,
    FutureSupport(concurrent::stages::Support),
    HttpUpload(super::http::upload::Support),
    DomNode,
    Servlet(deployment::Phase),
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct VirtualCall {
    receiver: u32,
    method: MethodRef,
    origin: VirtualOrigin,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum VirtualOrigin {
    Bytecode,
    // Interface references are resolved in the caller's constant pool.
    Interface(u32),
    Accessor,
}

#[derive(Clone)]
struct MethodSlot {
    owner: u32,
    access: u16,
    method: MethodRef,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum DispatchTarget {
    Method(u32),
    // A conflicting or reabstracted default resolves to a throwing stub.
    ThrowingMethod(u32),
    Exception(u32, Option<u32>),
}

impl DispatchTarget {
    pub(super) fn emit(self, code: &mut Vec<W<'static>>) {
        match self {
            Self::Method(index) => code.push(W::Call(index)),
            Self::ThrowingMethod(index) => code.extend([W::Call(index), W::Unreachable]),
            Self::Exception(class, message) => emit_dispatch_exception(class, message, code),
        }
    }
}

fn emit_dispatch_exception(class: u32, message: Option<u32>, code: &mut Vec<W<'static>>) {
    if let Some(text) = message {
        exceptions::throw_new_with_message(class, W::Call(text), code);
    } else {
        code.extend(exceptions::throw_new(class));
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum DispatchEntryKind {
    Builtin(bool),
    LambdaInherited,
}

enum ForNameCandidate {
    Linked(u32),
    Absent,
}

struct DirectAdapter {
    reference_kind: u8,
    body: Option<Body>,
    owner: u32,
    target: Option<MethodRef>,
}

pub(super) struct FieldSlot {
    pub owner: u32,
    pub index: u32,
    pub kind: Value,
    pub receiver: u32,
    pub is_final: bool,
    pub constraint: Option<u32>,
}

#[derive(Clone, Copy)]
struct ClassName {
    hash: u32,
    literal: u32,
    scope: u8,
    mirror: Option<u32>,
}

#[derive(Clone, Copy)]
enum RuntimeProxyState {
    Ready {
        class: u32,
        loader: u32,
        module: u32,
    },
    Missing(proxy::MissingType),
    Incompatible(u32),
}

type ProxyDeclarations = Rc<proxy::Declarations>;

pub(super) struct Linker<R> {
    pub classes: Classes<R>,
    queue: Vec<Task>,
    indices: HashMap<Task, u32>,
    pub(super) forwarded_handles: indexmap::IndexSet<lower::Forward>,
    pub(super) consumed_results: HashMap<u32, Option<HashSet<MethodRef>>>,
    // Literal tasks use a separate index so hits can borrow UTF-16 slices.
    literal_indices: HashMap<Rc<[u16]>, u32>,
    pub(super) match_literals: BTreeMap<Vec<u16>, u32>,
    implicit_npe_sites: u8,
    regex_candidates: archive_runtime::regex::dfa::Candidates,
    hint_sets: Vec<Vec<u32>>,
    lookup_parameters: Vec<String>,
    dependents: Option<deployment::injection::Dependents>,
    bean_factories: HashMap<Bean, Body>,
    injection_bodies: Vec<Option<Body>>,
    client_proxies: HashMap<Bean, u32>,
    extension_clients: HashMap<(u32, i32), u32>,
    serialized_clients: Vec<resource::serialization::hooks::Client>,
    interception: invocation::Plans,
    pub(super) client_factories: HashMap<u32, (u32, bool)>,
    pub(super) points: deployment::injection::Points,
    pub(super) event_points: deployment::injection::EventPoints,
    pub(super) event_types: deployment::injection::event::EventTypes,
    event_literals: deployment::injection::event::EventLiterals,
    pub(super) typed_references: deployment::injection::TypedReferences,
    pub(super) matching_types: deployment::injection::MatchingTypes,
    pub(super) instance_types: deployment::injection::InstanceTypes,
    pub(super) transaction_globals: Option<[u32; 3]>,
    pub(super) cdi_managers: HashMap<i32, u32>,
    pub(super) cdi_contexts: HashMap<&'static str, u32>,
    context_ids: HashMap<Bean, i32>,
    pub(super) context_operations: Vec<W<'static>>,
    pub(super) client_destruction: Vec<W<'static>>,
    pub(super) contextual_callbacks: Vec<Vec<u32>>,
    pub(super) bean_path: Vec<Bean>,
    pub(super) bean_discovery: deployment::injection::Discovery,
    pub(super) bean_subtypes: Option<HashMap<String, Vec<String>>>,
    pub(super) bean_bindings: HashMap<deployment::injection::Request, Bean>,
    pub(super) servlet_singletons: Vec<(u32, Vec<u32>)>,
    handle_adapters: Vec<DirectAdapter>,
    // Resolved non-virtual function and complete handle type, including receiver.
    pub(super) special_adapters: HashMap<(u32, u32), u32>,
    pub(super) handle_features: super::language::method_handle::Features,
    special_lookup: super::language::method_handle::special::Registry,
    signatures: HashMap<String, Signature>,
    globals: Vec<Value>,
    array_templates: BTreeMap<u32, u32>,
    fields: HashMap<FieldRef, u32>,
    finalizer_owner: Option<u32>,
    allocated: BTreeSet<u32>,
    callback_receivers: BTreeSet<u32>,
    implementations: HashMap<VirtualCall, BTreeMap<u32, DispatchTarget>>,
    uses_exceptions: bool,
    identity_counter: Option<u32>,
    pub(super) zone_providers: [Option<u32>; 2],
    monitors: Option<u32>,
    thread_contention_globals: Option<threads::contention::Globals>,
    thread_globals: Option<scheduler::Globals>,
    thread_callback_flag: Option<u32>,
    scoped_slot_mask: Option<u32>,
    shutdown_globals: Option<shutdown::Globals>,
    request_classes: Option<Vec<String>>,
    interleavable_requests: bool,
    compute: Option<compute::State>,
    thread_scheduling: bool,
    pub(super) browser: Option<super::desktop::widgets::Display>,
    #[cfg(feature = "swing")]
    pub(super) headless_events: Option<super::desktop::widgets::HeadlessEvents>,
    command_status: Option<u32>,
    dynamic_arrays: Option<DynamicArrays>,
    known_levels: Option<u32>,
    logging_registry: Option<super::logging::jul::logger::Registry>,
    system_policy: Option<u32>,
    pub(super) awt_repaint_rate: Option<u32>,
    pub(super) nio_providers: [Option<u32>; 2],
    pub(super) nio_pool_metrics: [[Option<u32>; 3]; 2],
    log_record_sequence: Option<u32>,
    jmx_connection_sequence: Option<u32>,
    verification_failures: HashMap<u32, VerificationFailure>,
    checked_verification: HashSet<u32>,
    deferred_archive_verification: BTreeSet<u32>,
    data: PassiveData,
    pub(super) resources: archive_runtime::resources::Builder,
    streams: [Option<u32>; 2],
    streams_initialized: [Option<u32>; 2],
    standard_input: Option<resource::buffered::InputField>,
    standard_line_input: Option<u32>,
    serial_filter: Option<(u32, u32)>,
    socket_factories: [Option<u32>; 2],
    datagram_factory: Option<u32>,
    serial_factory: Option<(u32, u32, u32)>,
    common_fork_pool: Option<u32>,
    foreign_memory: Option<(u32, u32)>,
    #[cfg(feature = "native-access")]
    pub(super) foreign_symbols: Option<u32>,
    pub(super) image_registry: Option<u32>,
    pub(super) image_provider_removal: bool,
    ipp_service: Option<u32>,
    print_registry: Option<[u32; 2]>,
    image_io_cache: Option<(u32, u32)>,
    ssl_default: Option<u32>,
    https_defaults: [Option<u32>; 2],
    pending_agent_member: bool,
    pub(super) pending_jsp_getters: Option<BTreeSet<String>>,
    pub(super) websocket_index: Option<std::rc::Rc<super::websocket::ClientIndex>>,
    pub(super) websocket_clients: Option<std::rc::Rc<Vec<super::websocket::ClientPlan>>>,
    agent_verification_loads: BTreeMap<u32, Vec<u32>>,
    pub(super) agent_classes: Option<super::language::instrumentation::loaded::Registry>,
    pub(super) signal_handlers: Option<u32>,
    pub(super) signal_countdown: Option<u32>,
    pub(super) form_encoding: Option<u32>,
    jdbc_settings: Option<super::sql::manager::Settings>,
    proxy_default: Option<(u32, u32)>,
    http_redirects_disabled: Option<u32>,
    url_connection_default_interaction: Option<u32>,
    url_connection_default_caching: Option<u32>,
    url_connection_protocol_caching: Option<u32>,
    pub(super) cdi_providers: Option<super::cdi::spi::providers::Globals>,
    pub(super) cdi_build_services: Option<u32>,
    response_cache_default: Option<u32>,
    authenticator_default: Option<u32>,
    default_locale: Option<u32>,
    empty_http_headers: Option<u32>,
    pub(super) jmx_query_server: Option<u32>,
    pub(super) jmx_empty_arrays: [Option<u32>; 3],
    pub(super) jndi_builders: [Option<u32>; 2],
    pub(super) rowbase_globals: Option<super::rowbase::Globals>,
    pub(super) auth_config_factory: Option<u32>,
    pub(super) sasl_disabled: Option<u32>,
    pub(super) login_configuration: Option<u32>,
    default_charset: Option<u32>,
    charset_instances: Option<u32>,
    pub(super) jaxp_initialization_failed: [Option<u32>; 2],
    identity_scope: Option<u32>,
    format_locale: Option<u32>,
    display_locale: Option<u32>,
    pub(super) dom_providers: [Option<u32>; 4],
    filesystem_singletons: [Option<u32>; super::filesystem::path::system::SINGLETON_COUNT],
    loading_filesystem_providers: Option<u32>,
    module_bundle_caches: HashMap<bundles::Scope, u32>,
    loader_bundle_cache: Option<u32>,
    bundle_sources: Option<Vec<(String, bundles::Source)>>,
    bundle_catalogues: HashMap<bundles::Scope, Vec<bundles::Entry>>,
    resource_table: Option<Table>,
    pub(super) jar_url_index: Option<(i64, Option<i64>)>,
    pub(super) stream_ranges: HashMap<Vec<u16>, [i32; 3]>,
    pub(super) web_payload: Option<i64>,
    service_catalogue: Option<services::Catalogue>,
    el_fallback: Option<(u32, u32)>,
    pub(super) changes_context_loader: bool,
    trace_layout: Option<stack_trace::CaptureLayout>,
    monitor_snapshots: bool,
    synchronizer_tracking: Option<u32>,
    object_class: bool,
    mirrors: BTreeMap<u32, u32>,
    class_lookup: bool,
    application_image: bool,
    discovery_image: bool,
    pub(super) runtime_class_definition: bool,
    reflection_requester: Option<String>,
    reflection_executable: Option<(u32, u32)>,
    owns_module_graph: bool,
    shared_type_layout: bool,
    pub(super) archive_shared_providers: u8,
    uses_scratch_memory: bool,
    uses_arena_memory: bool,
    arena: lower::arena::Plan,
    arena_ptr_global: Option<u32>,
    arena_cap_global: Option<u32>,
    defined_object: Option<(u32, i32)>,
    imported_globals: BTreeMap<u32, (&'static str, String)>,
    synthetic_transfers: Option<u32>,
    registered_receivers: Option<u32>,
    proxy_signature_interfaces: BTreeSet<u32>,
    proxy_origin_mirrors: BTreeMap<u32, u32>,
    proxy_namespace: Option<u32>,
    runtime_proxy: Option<RuntimeProxyState>,
    optional_synthetic_dispatch: bool,
    resolution_errors: HashMap<(u32, String), u32>,
    module_operand: Option<module_linkage::Operand>,
    archive_globals: BTreeMap<u32, String>,
    imported_references: BTreeMap<u32, (i32, u32)>,
    read_defined_object_class: Option<u32>,
    classpath_scanned: bool,
    unlinked_class_names: Vec<ClassName>,
    class_names: BTreeMap<u32, ClassName>,
    mirror_initializers: BTreeMap<u32, u32>,
    sealed_subtype_names: BTreeMap<u32, Vec<u32>>,
    member_class_names: BTreeMap<u32, Vec<u32>>,
    enum_lookup: Option<enums::Lookup>,
    nest_failure_states: HashMap<String, u32>,
    reflection: Registry,
    pub(super) rest_contracts: Option<super::rest::ContractIndex>,
    pub(super) rest_injection: Option<Rc<super::rest::InjectionPlan>>,
    pub(super) rest_dispatch: Option<Rc<super::rest::Dispatch>>,
    reflection_permissions: BTreeMap<u32, u32>,
    pub(super) annotation_instances: instances::Instances,
    proxies: proxy::Plan,
    proxy_declarations: std::cell::RefCell<HashMap<u32, ProxyDeclarations>>,
    declaration_annotations: Option<annotation_declarations::Declarations>,
    class_packages: BTreeMap<u32, Option<u32>>,
    package_objects: HashMap<PackageKey, u32>,
    package_registrations: BTreeMap<u32, Option<u32>>,
    pub(super) generic_queries: generic::Plan,
    lambdas: HashMap<u32, lambda::Lambda>,
    pub(super) servlet_lifecycle_flags: HashMap<u32, u32>,
    servlet: Option<deployment::Plan>,
    pub(super) rest_delegate: Option<u32>,
    jaxb_converter: Option<(u32, u32)>,
    pub(super) jsp_factory: Option<(u32, u32)>,
    servlet_default_locale: Option<(u32, u32)>,
}

const INITIALIZED: i32 = 2;

impl<R: Read + Seek> Linker<R> {
    // Only application entry points supply module metadata to the runtime.
    // Generated adapters and newly defined classes use their caller's graph.
    fn application(archive: BinaryArchive<R>, target: JavaVersion, preview: bool) -> Self {
        let mut linker = Self::new(archive, target, preview);
        linker.application_image = true;
        linker.owns_module_graph = target.release() >= 9;
        linker.classes.live_hierarchy = linker.owns_module_graph;
        linker
    }

    fn deployment(
        archive: BinaryArchive<R>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
    ) -> Self {
        let mut linker = Self::application(archive, target, preview);
        if linker.classes.native_classes().is_none() {
            linker
                .classes
                .set_builtin_abi(dynamic_class::BuiltinAbi::SharedState);
        }
        linker.classes.remap_servlet_namespace(remap);
        linker
    }

    fn configure_deployment(&mut self) -> Result<()> {
        if let Some(roots) = self.classes.native_classes() {
            // In a single image there are no foreign receivers. Use the local
            // virtual tables and reflection adapters, including retained classes.
            for name in roots.to_vec() {
                let class = self
                    .classes
                    .load(&name)
                    .with_context(|| format!("loading --keep-class {}", name.replace('/', ".")))?;
                self.class_mirror(class);
            }
        } else {
            self.classes.enable_archive_linkage()?;
        }
        Ok(())
    }

    fn new(archive: BinaryArchive<R>, target: JavaVersion, preview: bool) -> Self {
        let mut bean_discovery = deployment::injection::Discovery::default();
        bean_discovery.xml_selection = archive.cdi_xml_alternatives;
        Self {
            classes: Classes::new(archive, target, preview),
            queue: Vec::new(),
            indices: HashMap::new(),
            forwarded_handles: indexmap::IndexSet::new(),
            consumed_results: HashMap::new(),
            literal_indices: HashMap::new(),
            match_literals: BTreeMap::new(),
            implicit_npe_sites: 0,
            regex_candidates: Default::default(),
            hint_sets: Vec::new(),
            lookup_parameters: Vec::new(),
            dependents: None,
            bean_factories: HashMap::new(),
            injection_bodies: Vec::new(),
            client_proxies: HashMap::new(),
            extension_clients: HashMap::new(),
            serialized_clients: Vec::new(),
            interception: invocation::Plans::default(),
            client_factories: HashMap::new(),
            points: Default::default(),
            event_points: Default::default(),
            event_types: Default::default(),
            event_literals: Default::default(),
            typed_references: Default::default(),
            matching_types: Default::default(),
            instance_types: Default::default(),
            transaction_globals: None,
            cdi_managers: HashMap::new(),
            cdi_contexts: HashMap::new(),
            context_ids: HashMap::new(),
            context_operations: Vec::new(),
            client_destruction: Vec::new(),
            contextual_callbacks: Vec::new(),
            bean_path: Vec::new(),
            bean_discovery,
            bean_subtypes: None,
            bean_bindings: HashMap::new(),
            servlet_singletons: Vec::new(),
            handle_adapters: Vec::new(),
            special_adapters: HashMap::new(),
            handle_features: Default::default(),
            special_lookup: Default::default(),
            signatures: HashMap::new(),
            globals: Vec::new(),
            array_templates: BTreeMap::new(),
            fields: HashMap::new(),
            finalizer_owner: None,
            allocated: BTreeSet::new(),
            callback_receivers: BTreeSet::new(),
            implementations: HashMap::new(),
            uses_exceptions: false,
            identity_counter: None,
            zone_providers: [None; 2],
            monitors: None,
            thread_contention_globals: None,
            thread_globals: None,
            thread_callback_flag: None,
            scoped_slot_mask: None,
            shutdown_globals: None,
            request_classes: None,
            interleavable_requests: false,
            compute: None,
            thread_scheduling: false,
            browser: None,
            #[cfg(feature = "swing")]
            headless_events: None,
            command_status: None,
            dynamic_arrays: None,
            known_levels: None,
            logging_registry: None,
            system_policy: None,
            awt_repaint_rate: None,
            nio_providers: [None; 2],
            nio_pool_metrics: [[None; 3]; 2],
            log_record_sequence: None,
            jmx_connection_sequence: None,
            verification_failures: HashMap::new(),
            checked_verification: HashSet::new(),
            deferred_archive_verification: BTreeSet::new(),
            data: PassiveData::default(),
            resources: Default::default(),
            streams: [None; 2],
            streams_initialized: [None; 2],
            standard_input: None,
            standard_line_input: None,
            serial_filter: None,
            socket_factories: [None; 2],
            datagram_factory: None,
            serial_factory: None,
            common_fork_pool: None,
            image_registry: None,
            image_provider_removal: false,
            ipp_service: None,
            print_registry: None,
            image_io_cache: None,
            foreign_memory: None,
            #[cfg(feature = "native-access")]
            foreign_symbols: None,
            ssl_default: None,
            https_defaults: [None; 2],
            pending_agent_member: false,
            pending_jsp_getters: None,
            websocket_clients: None,
            websocket_index: None,
            agent_verification_loads: BTreeMap::new(),
            agent_classes: None,
            signal_handlers: None,
            signal_countdown: None,
            form_encoding: None,
            jdbc_settings: None,
            proxy_default: None,
            http_redirects_disabled: None,
            url_connection_default_interaction: None,
            url_connection_default_caching: None,
            url_connection_protocol_caching: None,
            cdi_providers: None,
            cdi_build_services: None,
            response_cache_default: None,
            authenticator_default: None,
            default_locale: None,
            empty_http_headers: None,
            jmx_query_server: None,
            jmx_empty_arrays: [None; 3],
            jndi_builders: [None; 2],
            rowbase_globals: None,
            auth_config_factory: None,
            sasl_disabled: None,
            login_configuration: None,
            default_charset: None,
            charset_instances: None,
            jaxp_initialization_failed: [None; 2],
            identity_scope: None,
            format_locale: None,
            display_locale: None,
            dom_providers: [None; 4],
            filesystem_singletons: [None; super::filesystem::path::system::SINGLETON_COUNT],
            loading_filesystem_providers: None,
            module_bundle_caches: HashMap::new(),
            loader_bundle_cache: None,
            bundle_sources: None,
            bundle_catalogues: HashMap::new(),
            resource_table: None,
            jar_url_index: None,
            stream_ranges: HashMap::new(),
            web_payload: None,
            service_catalogue: None,
            el_fallback: None,
            changes_context_loader: false,
            trace_layout: None,
            monitor_snapshots: false,
            synchronizer_tracking: None,
            object_class: false,
            mirrors: BTreeMap::new(),
            class_lookup: false,
            application_image: false,
            discovery_image: false,
            runtime_class_definition: false,
            reflection_requester: None,
            reflection_executable: None,
            owns_module_graph: false,
            shared_type_layout: false,
            archive_shared_providers: 0,
            uses_scratch_memory: false,
            uses_arena_memory: false,
            arena: lower::arena::Plan::default(),
            arena_ptr_global: None,
            arena_cap_global: None,
            defined_object: None,
            imported_globals: BTreeMap::new(),
            synthetic_transfers: None,
            registered_receivers: None,
            proxy_signature_interfaces: BTreeSet::new(),
            proxy_origin_mirrors: BTreeMap::new(),
            proxy_namespace: None,
            runtime_proxy: None,
            optional_synthetic_dispatch: false,
            resolution_errors: HashMap::new(),
            module_operand: None,
            archive_globals: BTreeMap::new(),
            imported_references: BTreeMap::new(),
            read_defined_object_class: None,
            classpath_scanned: false,
            unlinked_class_names: Vec::new(),
            class_names: BTreeMap::new(),
            mirror_initializers: BTreeMap::new(),
            sealed_subtype_names: BTreeMap::new(),
            member_class_names: BTreeMap::new(),
            enum_lookup: None,
            nest_failure_states: HashMap::new(),
            reflection: Registry::default(),
            rest_contracts: None,
            rest_injection: None,
            rest_dispatch: None,
            reflection_permissions: BTreeMap::new(),
            annotation_instances: instances::Instances::default(),
            proxies: proxy::Plan::default(),
            proxy_declarations: Default::default(),
            declaration_annotations: None,
            class_packages: BTreeMap::new(),
            package_objects: HashMap::new(),
            package_registrations: BTreeMap::new(),
            generic_queries: generic::Plan::default(),
            lambdas: HashMap::new(),
            servlet_lifecycle_flags: HashMap::new(),
            servlet: None,
            rest_delegate: None,
            jaxb_converter: None,
            jsp_factory: None,
            servlet_default_locale: None,
        }
    }

    fn request(&mut self, task: Task) -> u32 {
        *self.indices.entry(task.clone()).or_insert_with(|| {
            let index = self.queue.len() as u32;
            self.queue.push(task);
            index
        })
    }

    pub fn initialize(&mut self, class: u32) -> u32 {
        self.request(Task::Initialize(class))
    }

    fn verification_failure(&mut self, class: u32, name: &str) -> VerificationFailure {
        if let Some(&failure) = self.verification_failures.get(&class) {
            return failure;
        }
        let failure = VerificationFailure {
            exception: self.exception(Builtin::NoClassDefFoundError),
            message: concat::word(name, self),
            cause: Some(self.request(Task::MissingClassCause {
                legacy_symbol: None,
                missing: name.into(),
            })),
        };
        self.verification_failures.insert(class, failure);
        failure
    }

    fn invalid_bytecode(&mut self, class: u32, detail: &str) -> VerificationFailure {
        let failure = VerificationFailure {
            exception: self.exception(Builtin::VerifyError),
            message: concat::word(detail, self),
            cause: None,
        };
        self.verification_failures.insert(class, failure);
        failure
    }

    fn check_class_verification(&mut self, class: u32) {
        if !self.checked_verification.insert(class) {
            return;
        }
        let mut pending = vec![class];
        let mut parent = self.classes.parent(class);
        while let Some(class) = parent {
            if !self.checked_verification.insert(class) {
                break;
            }
            pending.push(class);
            parent = self.classes.parent(class);
        }
        let mut inherited =
            parent.and_then(|class| self.verification_failures.get(&class).copied());
        for class in pending.into_iter().rev() {
            if let Some(failure) = inherited {
                self.verification_failures.entry(class).or_insert(failure);
            } else if let Some(file) = self.classes.file(class) {
                let caught = file
                    .methods
                    .iter()
                    .filter_map(|method| method.code.as_ref())
                    .flat_map(|code| &code.handlers)
                    .filter_map(|handler| handler.class.as_deref());
                for name in caught {
                    // Loading a missing handler type is a verification error for the owner.
                    // A Class mirror can still exist until linking is requested at run time.
                    match self.classes.load(name) {
                        Err(error) => {
                            if let Some(missing) = missing_catch_class(&error) {
                                inherited = Some(self.verification_failure(class, missing));
                                break;
                            }
                        }
                        Ok(handler) => {
                            let throwable = self.classes.load_builtin(Builtin::Throwable);
                            if !self.classes.is_assignable(handler, throwable) {
                                let detail =
                                    format!("{name} is not a subclass of java.lang.Throwable");
                                inherited = Some(self.invalid_bytecode(class, &detail));
                                break;
                            }
                        }
                    }
                }
                if inherited.is_none() {
                    let runtime_defined = self.classes.defined_identity(class).is_some();
                    let can_defer = self.classes.archive_key(class).is_some();
                    let mut deferred = false;
                    let mut loads = Vec::new();
                    let track = self.agent_classes.is_some() && can_defer;
                    let verified = lower::verify_with_loads(
                        &file,
                        track.then_some(&mut loads),
                        |actual, expected| {
                            if runtime_defined {
                                Ok(true)
                            } else {
                                match self.verification_reference(actual, expected) {
                                    Err(error)
                                        if can_defer && missing_catch_class(&error).is_some() =>
                                    {
                                        deferred = true;
                                        Ok(true)
                                    }
                                    result => result,
                                }
                            }
                        },
                    );
                    if verified.is_ok() && !loads.is_empty() {
                        let mut mirrors = Vec::new();
                        let mut seen = BTreeSet::new();
                        for name in loads {
                            if let Ok(target) = self.classes.load(&name)
                                && target != class
                                && self.agent_searchable(target)
                                && seen.insert(target)
                            {
                                mirrors.push(self.lookup_mirror(target).1);
                            }
                        }
                        self.agent_verification_loads.insert(class, mirrors);
                    }
                    if let Err(error) = verified {
                        inherited = Some(if let Some(missing) = missing_catch_class(&error) {
                            self.verification_failure(class, missing)
                        } else {
                            self.invalid_bytecode(class, &format!("{error:#}"))
                        });
                    } else if deferred {
                        self.deferred_archive_verification.insert(class);
                        self.request(Task::ArchiveClassId(class));
                        self.check_class_preparation();
                        self.request(Task::ThrowVerifyError);
                        self.load_verification_class();
                    }
                }
            }
        }
    }

    pub(super) fn verifies_references_at_runtime(&self, class: u32) -> bool {
        self.deferred_archive_verification.contains(&class)
            || self.classes.defined_identity(class).is_some()
    }

    fn verification_reference(&mut self, actual: &str, expected: &str) -> Result<bool> {
        let target = self.classes.load(expected)?;
        if actual.starts_with('[') {
            return Ok(self.classes.is_interface(target)
                && matches!(expected, "java/lang/Cloneable" | "java/io/Serializable"));
        }
        if self.classes.is_interface(target) {
            return Ok(true);
        }
        let source = self.classes.load(actual)?;
        Ok(self.classes.is_assignable(source, target))
    }

    pub(super) fn uses_runtime_modules(&self) -> bool {
        // Built-in dispatch adapters also run in separate images. Unlike
        // defined-class images they have no shared class layout.
        self.shared_type_layout || self.runtime_class_definition
    }

    pub fn enable_runtime_class_definition(&mut self) -> Result<()> {
        ensure!(
            self.classes.native_classes().is_none(),
            "native output cannot generate new classes at run time (defineClass or dynamic proxy)"
        );
        if !self.runtime_class_definition && self.application_image {
            if self.classes.target_release() >= 9 {
                for (i, service) in super::text::spi::PROVIDERS.into_iter().enumerate() {
                    if self.classes.declares_service(Builtin::Text(service)) {
                        self.request(Task::ExportProviders(i as u8));
                    }
                }
            }
            if services::shared::has_bundle_control(self) {
                self.request(Task::ExportProviders(services::shared::BUNDLE_CONTROL));
            }
        }
        self.runtime_class_definition = true;
        self.check_class_preparation();
        self.request(Task::ThrowVerifyError);
        self.request(Task::LoadVerificationClass);
        self.read_defined_object_class = Some(self.import(Import::ReadDefinedObjectClass));
        if self.classes.archive_linkage_enabled() {
            self.request(Task::ResolveLinkageClass);
            self.request(Task::VerifyHandlerType);
        }
        self.dynamic_arrays()?;
        Ok(())
    }

    pub fn annotation_metadata(&mut self) -> u32 {
        self.request(Task::AnnotationMetadata)
    }

    pub(super) fn inheritable_annotation(&mut self) -> u32 {
        self.request(Task::InheritableAnnotation)
    }

    pub fn monitor(&mut self, operation: super::monitor::Operation) -> u32 {
        self.request(Task::Monitor(operation))
    }

    pub(super) fn monitor_acquisition_depth(&mut self) -> u32 {
        self.request(Task::MonitorAcquisitionDepth)
    }

    pub(super) fn management_thread_snapshot(&mut self) -> u32 {
        self.request(Task::ManagementThreadSnapshot)
    }

    pub(super) fn linked_class_count(&mut self) -> u32 {
        self.request(Task::LinkedClassCount)
    }

    pub(super) fn enable_monitor_snapshots(&mut self) -> Result<stack_trace::CaptureLayout> {
        self.monitor_snapshots = true;
        self.enable_stack_traces()
    }

    pub fn synchronizer_tracking(&mut self) -> u32 {
        *self.synchronizer_tracking.get_or_insert_with(|| {
            let index = self.globals.len() as u32;
            self.globals.push(Value::Int);
            index
        })
    }

    pub(super) fn thread_compute_guard(&mut self) -> Option<Vec<W<'static>>> {
        if !self.thread_scheduling || !self.application_image || self.servlet.is_some()
            || self.discovery_image || crate::wasm::split::enabled() { return None; }
        let threads = self.thread_globals();
        Some(vec![
            W::GlobalGet(threads.current), W::RefIsNull, W::I32Eqz,
            W::GlobalGet(threads.tick_active), W::I32And,
            W::GlobalGet(self.thread_callback_flag()), W::I32Eqz, W::I32And,
            W::GlobalGet(self.monitor_table()), W::RefIsNull, W::I32And,
        ])
    }

    // Keep the ticket on this continuation until the result is ready.
    // A retry discards the placeholder value on the back edge.
    pub(super) fn thread_compute_wait(&mut self, job: u32) -> Vec<W<'static>> {
        let threads = self.thread_globals();
        vec![
            W::Loop(BlockType::Result(ValType::I32)),
            scheduler::pause(self),
            W::LocalGet(job),
            W::GlobalGet(threads.tick_active),
            W::Call(self.import(Import::ThreadComputeJoin)),
            W::I32Eqz,
            W::BrIf(0),
            W::End,
        ]
    }

    pub fn thread_op(&mut self, operation: scheduler::Operation) -> u32 {
        self.thread_scheduling = true;
        self.request(Task::Thread(operation))
    }

    pub(super) fn thread_cpu_schedule(&self) -> Option<u32> {
        // CallbackWait has its own schedule import. Its presence alone must
        // not add a host call to every ordinary thread switch.
        self.indices.get(&Task::Import(Import::ThreadCpuMetric))?;
        self.indices
            .get(&Task::Import(Import::ThreadCpuSchedule))
            .copied()
    }

    pub(super) fn thread_contention(&mut self, action: threads::contention::Action) -> u32 {
        self.request(Task::ThreadContention(action))
    }

    pub(super) fn thread_contention_globals(&mut self) -> threads::contention::Globals {
        if let Some(globals) = self.thread_contention_globals {
            return globals;
        }
        let globals = threads::contention::Globals::new(self);
        self.thread_contention_globals = Some(globals);
        globals
    }

    pub fn lock_queue(&mut self, operation: super::concurrent::locks::queue::Operation) -> u32 {
        self.request(Task::LockQueue(operation))
    }

    pub(super) fn jaxb_converter(&mut self) -> (u32, u32) {
        if let Some(slots) = self.jaxb_converter {
            return slots;
        }
        let ty = self.classes.load_builtin(Builtin::Object);
        let provider = self.builtin_global("jakarta/xml/bind/DatatypeConverter/provider", Value::Ref(ty));
        let initialized = self.builtin_global("jakarta/xml/bind/DatatypeConverter/initialized", Value::Int);
        self.jaxb_converter = Some((provider, initialized));
        (provider, initialized)
    }

    pub fn scoped_slot_mask(&mut self) -> u32 {
        if let Some(mask) = self.scoped_slot_mask {
            return mask;
        }
        let mask = self.builtin_global("java/lang/ScopedValue/slotMask", Value::Int);
        self.scoped_slot_mask = Some(mask);
        mask
    }

    pub fn save_initialization_error(&mut self) -> u32 {
        self.request(Task::SaveInitializationError)
    }

    pub(super) fn thread_callback_flag(&mut self) -> u32 {
        if let Some(flag) = self.thread_callback_flag {
            return flag;
        }
        let flag = self.builtin_global(dynamic_class::THREAD_CALLBACK, Value::Int);
        self.thread_callback_flag = Some(flag);
        flag
    }

    pub fn thread_globals(&mut self) -> scheduler::Globals {
        if let Some(globals) = self.thread_globals {
            return globals;
        }
        let globals = scheduler::Globals::new(self);
        self.thread_globals = Some(globals);
        globals
    }

    pub fn shutdown_globals(&mut self) -> shutdown::Globals {
        if let Some(globals) = self.shutdown_globals {
            return globals;
        }
        let status = self.command_status();
        let globals = shutdown::Globals::new(self, status);
        self.shutdown_globals = Some(globals);
        globals
    }

    pub fn guest_exit(&mut self) -> u32 {
        self.request(Task::GuestExit)
    }

    pub fn runtime_instance(&mut self) -> u32 {
        self.request(Task::RuntimeInstance)
    }

    pub(super) fn browser_paintable(&mut self) -> u32 {
        self.request(Task::BrowserPaintable)
    }

    pub(super) fn browser_loop(&mut self) -> u32 {
        self.request(Task::BrowserLoop)
    }

    fn command_status(&mut self) -> u32 {
        if let Some(status) = self.command_status {
            return status;
        }
        let status = self.builtin_global("java/lang/Runtime/exitStatus", Value::Int);
        self.command_status = Some(status);
        status
    }

    pub fn monitor_contention(&mut self) -> u32 {
        self.request(Task::MonitorContention)
    }

    pub fn reference(&mut self, operation: super::references::Helper) -> u32 {
        self.request(Task::Reference(operation))
    }

    pub fn monitor_table(&mut self) -> u32 {
        if let Some(index) = self.monitors {
            return index;
        }
        let entry = self.classes.load_builtin(Builtin::MonitorEntry);
        // A callback may re-enter a lock acquired in a different image.
        // Share its owner and recursion depth with the guest thread state.
        let index = self.builtin_global("unjw/internal/MonitorEntry/head", Value::Ref(entry));
        self.monitors = Some(index);
        index
    }

    pub fn known_levels(&mut self) -> u32 {
        if let Some(index) = self.known_levels {
            return index;
        }
        let class = self.classes.load_builtin(Builtin::LoggingLevel);
        let index = self.builtin_global("java/util/logging/Level/known", Value::Ref(class));
        self.known_levels = Some(index);
        index
    }

    pub fn logging_registry(&mut self) -> super::logging::jul::logger::Registry {
        if let Some(registry) = self.logging_registry {
            return registry;
        }
        let registry = super::logging::jul::logger::Registry::new(self);
        self.logging_registry = Some(registry);
        registry
    }

    pub(super) fn system_policy(&mut self) -> u32 {
        if let Some(policy) = self.system_policy {
            return policy;
        }
        let class = self
            .classes
            .load_builtin(super::security_domain::Class::Policy.builtin());
        let policy = self.builtin_global("java/security/Policy/system", Value::Ref(class));
        self.system_policy = Some(policy);
        policy
    }

    pub fn log_record_sequence(&mut self) -> u32 {
        if let Some(sequence) = self.log_record_sequence {
            return sequence;
        }
        let sequence = self.builtin_global("java/util/logging/LogRecord/sequence", Value::Long);
        self.log_record_sequence = Some(sequence);
        sequence
    }

    pub fn jmx_connection_sequence(&mut self) -> u32 {
        if let Some(sequence) = self.jmx_connection_sequence {
            return sequence;
        }
        let sequence = self.builtin_global(
            "javax/management/remote/JMXConnectorServer/sequence",
            Value::Long,
        );
        self.jmx_connection_sequence = Some(sequence);
        sequence
    }

    pub fn archive_bundle(&mut self) -> u32 {
        self.request(Task::BundleRequest(
            bundles::Scope::Archive,
            bundles::Request::Default,
        ))
    }

    pub fn runtime_version(&mut self) -> u32 {
        self.request(Task::RuntimeVersion)
    }

    pub(super) fn signal_host(&mut self, op: crate::wasm::signals::Host) -> u32 {
        self.request(Task::SignalHost(op))
    }

    pub(super) fn enable_signal_poll(&mut self) {
        if self.signal_countdown.is_none() {
            self.signal_countdown = Some(self.builtin_global("sun/misc/Signal/countdown", Value::Int));
        }
        self.request(Task::SignalPoll);
        self.signal_host(crate::wasm::signals::Host::LimitWait);
    }

    pub(super) fn signal_poll(&self) -> Option<u32> {
        self.indices.get(&Task::SignalPoll).copied()
    }

    pub fn import(&mut self, import: Import) -> u32 {
        self.request(Task::Import(import))
    }

    pub(super) fn finalizer_owner(&mut self) -> u32 {
        if let Some(owner) = self.finalizer_owner {
            return owner;
        }
        let owner = self.global(Value::Long);
        self.finalizer_owner = Some(owner);
        owner
    }

    pub fn future_refresh(&mut self) -> u32 {
        self.request(Task::FutureRefresh)
    }

    pub fn future_support(&mut self, support: concurrent::stages::Support) -> u32 {
        self.request(Task::FutureSupport(support))
    }

    pub fn http_upload(&mut self, support: super::http::upload::Support) -> u32 {
        self.request(Task::HttpUpload(support))
    }

    pub fn dom_node(&mut self) -> u32 {
        self.request(Task::DomNode)
    }

    pub fn continue_filters(&mut self) -> Result<u32> {
        ensure!(
            self.servlet
                .as_ref()
                .is_some_and(deployment::Plan::has_filters),
            "FilterChain requires a deployment with registered filters"
        );
        Ok(self.request(Task::Servlet(deployment::Phase::Continue)))
    }

    pub fn servlet_phase(&mut self, phase: deployment::Phase) -> u32 {
        self.request(Task::Servlet(phase))
    }

    pub(super) fn servlet_trailer_supplier(&mut self) -> u32 {
        self.request(Task::ServletTrailerSupplier)
    }

    pub(super) fn servlet_allow(&mut self) -> u32 {
        self.request(Task::ServletAllow)
    }

    pub(super) fn servlet_default_locale(&mut self, class: u32) -> Result<u32> {
        if let Some((global, _)) = self.servlet_default_locale {
            return Ok(global);
        }
        let getter = self.call(
            class,
            &MethodRef {
                class: "java/util/Locale".into(),
                name: "getDefault".into(),
                descriptor: "()Ljava/util/Locale;".into(),
            },
            false,
        )?;
        let locale = self.classes.load("java/util/Locale")?;
        let global = self.global(Value::Ref(locale));
        self.servlet_default_locale = Some((global, getter));
        Ok(global)
    }

    pub(super) fn servlet_deployment(&mut self) -> Option<&mut deployment::Plan> {
        self.servlet.as_mut()
    }

    pub fn has_servlet_error_pages(&self) -> bool {
        self.servlet
            .as_ref()
            .is_some_and(deployment::Plan::has_errors)
    }

    pub fn notify_servlet_attribute(&mut self, scope: servlet::Scope) -> Option<u32> {
        self.servlet
            .as_ref()
            .is_some_and(|plan| plan.has_attribute_listeners(scope))
            .then(|| self.servlet_phase(deployment::Phase::AttributeChange(scope)))
    }

    pub fn distributable_sessions(&self) -> bool {
        self.servlet.as_ref().is_some_and(|plan| plan.distributable)
    }

    pub fn session_store_writer(&self) -> Option<(u32, u32)> {
        self.servlet.as_ref().and_then(|plan| plan.session_store_writer())
    }

    pub fn session_store_removal(&self) -> Option<(u32, u32)> {
        self.servlet.as_ref().and_then(|plan| plan.session_store_removal())
    }

    pub fn session_event(&mut self, phase: deployment::Phase) -> Option<u32> {
        self.servlet
            .as_ref()
            .is_some_and(|plan| plan.has_session_event(phase))
            .then(|| self.servlet_phase(phase))
    }

    pub fn dynamic_call(
        &mut self,
        owner: u32,
        index: u16,
        current: &MethodRef,
        offset: usize,
    ) -> Result<(Signature, u32)> {
        let file = self
            .classes
            .file(owner)
            .context("missing invokedynamic caller")?;
        let site = file.dynamic_call(index)?;
        let signature = self.signature(&site.descriptor)?;
        // Specialize only exact bootstrap handles. Other overloads on the
        // same owner still need normal JVM resolution and a catchable error
        // at the individual instruction, even if the class is well known.
        let needs_bootstrap = if lambda::is_bootstrap(&site) {
            !matches!(
                lambda::bootstrap(&file, &site, self.classes.target_release())?,
                lambda::Bootstrap::Direct
            )
        } else if super::language::template::is_bootstrap(&site)
            || super::switch::is_bootstrap(&site, self.classes.target_release())
        {
            false
        } else if record::is_bootstrap(&site, self.classes.target_release()) {
            record::requires_resolution(&file, &site)
        } else if concat::is_bootstrap(&site, self.classes.target_release()) {
            concat::wrong_arity(&site)
                || concat::type_error(&site, &signature, self).is_some()
                || concat::requires_resolution(&file, &site, signature.params.len())?
        } else {
            true
        };
        // Distinct bytecode instructions can share a CONSTANT_InvokeDynamic.
        let resolve = needs_bootstrap
            .then(|| self.request(Task::BootstrapSite(owner, index, current.clone(), offset)));
        // Lowered switches, lambdas and records have no BootstrapSite task, but
        // failed class arguments still need per-instruction replay state.
        let release = self.classes.target_release();
        let instruction = (resolve.is_none()
            && (super::switch::is_bootstrap(&site, release)
                || lambda::is_bootstrap(&site)
                || record::is_bootstrap(&site, release)))
            .then(|| Box::new((current.clone(), offset)));
        Ok((
            signature,
            self.request(Task::Dynamic(owner, index, resolve, instruction)),
        ))
    }

    pub fn dynamic_constant(&mut self, owner: u32, index: u16) -> Result<(Value, u32)> {
        let file = self
            .classes
            .file(owner)
            .context("missing dynamic constant caller")?;
        let site = file
            .dynamic_constant(index)?
            .context("expected a dynamic constant")?;
        let kind = field_type(&site.descriptor, |name| self.classes.load(name))?;
        Ok((kind, self.request(Task::DynamicConstant(owner, index))))
    }

    pub fn method_handle_literal(&mut self, owner: u32, index: u16) -> (Value, u32) {
        let class = self
            .classes
            .load_builtin(super::language::method_handle::HANDLE);
        (
            Value::Ref(class),
            self.request(Task::MethodHandleLiteral(owner, index)),
        )
    }

    // ldc and bootstrap arguments share the same CONSTANT_MethodType entry.
    // Check access in the caller before using the globally interned value.
    pub fn emit_method_type_literal(
        &mut self,
        owner: u32,
        index: u16,
        descriptor: &str,
        code: &mut Vec<W<'static>>,
    ) -> Result<u32> {
        let class = self
            .classes
            .load_builtin(super::language::method_type::BUILTIN);
        self.begin_module_descriptor(owner, index);
        let result = self.method_type_constant(owner, descriptor);
        code.extend(self.finish_module_operand().into_iter().map(W::Call));
        match result {
            Ok(function) => code.push(W::Call(function)),
            Err(error) => {
                super::lower::linkage_throw(self, error, 0, Some(Value::Ref(class)), code)?
            }
        }
        Ok(class)
    }

    pub fn method_type_constant(&mut self, owner: u32, descriptor: &str) -> Result<u32> {
        let signature = super::language::method_type::Constant::resolve(owner, descriptor, self)?;
        Ok(self.request(Task::MethodType(signature)))
    }

    pub fn intern_method_type(&mut self) -> u32 {
        self.request(Task::InternMethodType)
    }

    pub fn create_method_type(&mut self) -> u32 {
        self.request(Task::CreateMethodType)
    }

    pub fn render_method_type(&mut self, descriptor: bool) -> u32 {
        self.request(Task::RenderMethodType(descriptor))
    }

    pub(super) fn forward_entry(&mut self, plan: lower::Forward) -> u32 {
        let helper = plan.helper.clone();
        let unused = plan.omitted_parameters();
        let (id, _) = self.forwarded_handles.insert_full(plan);
        self.request(Task::InternalMethod(
            helper,
            lower::Reduction::forwarding(id as u32, unused),
        ))
    }

    // Return the symbolic owner's interface bit only when lookup agrees
    // with a fixed bytecode call. A failed proof must keep the lookup, including
    // its checked exception and the point where argument evaluation starts.
    pub(super) fn fixed_method_lookup(
        &mut self,
        from: u32,
        target: &MethodRef,
        is_virtual: bool,
    ) -> Option<bool> {
        let class = self.classes.load(&target.class).ok()?;
        let slot = self.resolve_method(class, target, false).ok()?;
        if slot.access & (NATIVE | SYNCHRONIZED) != 0
            || (slot.access & STATIC != 0) == is_virtual
            || (slot.owner != class && slot.access & PUBLIC == 0)
        {
            return None;
        }
        if is_virtual
            && (self.classes.is_interface(class)
                || slot.access & PRIVATE != 0
                || (slot.access | self.classes.file(class)?.access) & FINAL == 0)
        {
            return None;
        }
        for id in [class, slot.owner] {
            if self.classes.builtin(id).is_some()
                || self.classes.defined_identity(id).is_some()
                || self.classes.missing_verification_dependency(id).is_some()
                || self.verifies_references_at_runtime(id)
                || self.agent_searchable(id)
                || self.caller_loader_scope(from) != self.caller_loader_scope(id)
                || self.classes.archive_module(from) != self.classes.archive_module(id)
                || !self
                    .classes
                    .same_defining_loader(self.classes.name(from), self.classes.name(id))
            {
                return None;
            }
        }
        self.check_class_access(from, class).ok()?;
        self.check_member_access(
            from,
            slot.owner,
            slot.access,
            &target.name,
            &target.descriptor,
        )
        .ok()?;
        let file = self.classes.file(slot.owner)?;
        file.methods
            .iter()
            .any(|m| m.name == target.name && m.descriptor == target.descriptor && m.code.is_some())
            .then(|| self.classes.is_interface(class))
    }

    pub fn constant_handle_owner(
        &mut self,
        owner: u32,
        target: &MethodRef,
        interface: bool,
    ) -> Result<(u32, bool, u32)> {
        let class = self.method_owner(owner, target, interface)?;
        let method = self.find_method(class, target, target.name == CONSTRUCTOR)?;
        Ok((
            class,
            method.access & crate::java::classfile::VARARGS != 0,
            method.owner,
        ))
    }

    pub fn copy_constant_failure(&mut self) -> u32 {
        self.request(Task::CopyConstantFailure)
    }

    pub fn register_lambda(&mut self, class: u32, lambda: lambda::Lambda) {
        self.allocated.insert(class);
        self.lambdas.insert(class, lambda);
    }

    pub fn register_annotation_instance(&mut self, class: u32) {
        self.allocated.insert(class);
    }

    pub fn register_reflection_object(&mut self, class: u32, code: &mut Vec<W<'static>>) {
        if self.cross_image_classes() && self.classes.shared_builtin_state() {
            let (Value::Ref(mirror), get_mirror) = self.class_mirror(class) else {
                unreachable!();
            };
            code.extend([
                W::Call(get_mirror),
                W::RefCastNonNull(HeapType::Concrete(mirror)),
                W::Call(self.import(Import::RegisterReflectionObject)),
            ]);
        }
    }

    pub(super) fn generic_type_factory(&mut self, kind: generic::types::Class) -> u32 {
        self.request(Task::GenericTypeFactory(kind))
    }

    pub fn empty_annotations(&mut self) -> u32 {
        self.request(Task::EmptyAnnotations)
    }

    pub fn repeatable_annotations(&mut self) -> u32 {
        self.request(Task::RepeatableAnnotations)
    }

    pub fn declaration_annotations(&mut self, source: annotation_declarations::Source) -> u32 {
        self.request(Task::DeclarationAnnotations(source))
    }

    pub fn query_annotation(&mut self, query: annotation_queries::Query) -> u32 {
        self.request(Task::QueryAnnotation(query))
    }

    pub fn generic_query(&mut self, query: generic::Query) -> u32 {
        self.request(Task::GenericQuery(query))
    }

    pub(super) fn defined_record_accessor(&mut self) -> u32 {
        self.request(Task::DefinedRecordAccessor)
    }

    pub fn enclosing_executable(&mut self, kind: MemberKind) -> u32 {
        self.request(Task::EnclosingExecutable(kind))
    }

    pub fn lambda_initializer(&mut self, class: u32) -> Option<u32> {
        (!self.default_interfaces(class).is_empty()).then(|| self.initialize(class))
    }

    pub fn bit_set_helper(&mut self, helper: collections::BitSetHelper) -> u32 {
        self.request(Task::BitSetHelper(helper))
    }

    pub fn list_helper(&mut self, helper: collections::ListHelper) -> u32 {
        self.request(Task::ListHelper(helper))
    }

    pub fn tree_set_helper(&mut self, helper: collections::TreeSetHelper) -> u32 {
        self.request(Task::TreeSetHelper(helper, false))
    }

    pub fn tree_map_helper(&mut self, helper: collections::TreeSetHelper) -> u32 {
        self.request(Task::TreeSetHelper(helper, true))
    }

    pub fn deque_helper(&mut self, helper: collections::DequeHelper) -> u32 {
        self.request(Task::DequeHelper(helper))
    }

    pub fn stream_helper(&mut self, helper: streams::Helper) -> u32 {
        self.request(Task::StreamHelper(helper))
    }

    pub fn map_reservation(&mut self, op: collections::map::Reservation) -> u32 {
        self.request(Task::MapReservation(op))
    }

    pub fn map_helper(&mut self, helper: collections::map::Helper) -> u32 {
        self.request(Task::MapHelper(helper))
    }

    pub(super) fn shared_providers(&mut self, index: u8) -> u32 {
        self.request(Task::SharedProviders(index))
    }

    pub(super) fn el_fallback_type(&mut self, service: u32) -> u32 {
        let builtin = Builtin::Servlet(super::servlet::Class::ElFactoryImpl);
        if self.servlet.is_none()
            || self.classes.separate_application_loader()
            || !self.classes.declares_el_provider()
        {
            return self.builtin_instance(builtin);
        }
        let ty = self.classes.load_builtin(builtin);
        self.el_fallback = Some((service, ty));
        ty
    }

    pub fn service_helper(&mut self, helper: services::Helper) -> u32 {
        self.request(Task::Services(helper))
    }

    pub fn service_access(&mut self, caller: u32) -> u32 {
        self.classes.nest_host(caller);
        self.request(Task::ServiceAccess(caller))
    }

    pub fn integral_chars(&mut self) -> u32 {
        self.request(Task::IntegralChars)
    }

    pub fn concatenate_strings(&mut self, count: u32) -> u32 {
        self.request(Task::ConcatStrings(count))
    }

    pub fn object_to_string(&mut self) -> Result<u32> {
        let method = MethodRef {
            class: Builtin::Object.name().into(),
            name: "toString".into(),
            descriptor: "()Ljava/lang/String;".into(),
        };
        Ok(self.virtual_call(OBJECT, &method, false)?.0)
    }

    pub fn object_clone(&mut self) -> u32 {
        self.request(Task::Method(MethodRef {
            class: Builtin::Object.name().into(),
            name: "clone".into(),
            descriptor: "()Ljava/lang/Object;".into(),
        }))
    }

    pub(super) fn literal_units(&self, id: u32) -> Option<&[u16]> {
        match &self.queue[id as usize] {
            Task::Literal(units) => Some(units.as_ref()),
            _ => None,
        }
    }

    pub fn string_literal(&mut self, value: &[u16]) -> (Value, u32) {
        let class = self.runtime_string();
        let id = if let Some(&id) = self.literal_indices.get(value) {
            id
        } else {
            let id = self.queue.len() as u32;
            let units = Rc::<[u16]>::from(value);
            self.queue.push(Task::Literal(Rc::clone(&units)));
            self.literal_indices.insert(units, id);
            id
        };
        (Value::Ref(class), id)
    }

    pub fn runtime_string(&mut self) -> u32 {
        self.builtin_instance(Builtin::String)
    }

    pub fn builtin_instance(&mut self, builtin: Builtin) -> u32 {
        let class = self.classes.load_builtin(builtin);
        self.allocated.insert(class);
        class
    }

    pub fn jdbc_settings(&mut self) -> super::sql::manager::Settings {
        if let Some(settings) = self.jdbc_settings {
            return settings;
        }
        let settings = super::sql::manager::Settings::allocate(self);
        self.jdbc_settings = Some(settings);
        settings
    }

    pub fn socket_factory(&mut self, server: bool) -> u32 {
        let index = usize::from(server);
        if let Some(slot) = self.socket_factories[index] {
            return slot;
        }
        let class = self.classes.load_builtin(Builtin::Crypto(super::crypto::Class::SocketImplFactory));
        let name = if server { "java/net/ServerSocket/factory" } else { "java/net/Socket/factory" };
        let slot = self.builtin_global(name, Value::Ref(class));
        self.socket_factories[index] = Some(slot);
        slot
    }

    pub fn datagram_factory(&mut self) -> u32 {
        if let Some(slot) = self.datagram_factory {
            return slot;
        }
        let class = self.classes.load_builtin(Builtin::Crypto(super::crypto::Class::DatagramSocketImplFactory));
        let slot = self.builtin_global("java/net/DatagramSocket/factory", Value::Ref(class));
        self.datagram_factory = Some(slot);
        slot
    }

    pub fn serial_factory(&mut self) -> (u32, u32, u32) {
        if let Some(pair) = self.serial_factory {
            return pair;
        }
        let class = self.classes.load_builtin(Builtin::Sam(super::sam::BINARY_OPERATOR));
        let factory = self.builtin_global("java/io/ObjectInputFilter$Config/serialFilterFactory", Value::Ref(class));
        let locked = self.builtin_global("java/io/ObjectInputFilter$Config/filterFactoryNoReplace", Value::Int);
        let string = self.runtime_string();
        let error = self.builtin_global("java/io/ObjectInputFilter$Config/invalidFactoryMessage", Value::Ref(string));
        self.serial_factory = Some((factory, locked, error));
        (factory, locked, error)
    }

    pub fn initialize_serial_filters(&mut self) -> u32 {
        self.request(Task::InitializeSerialFilters)
    }

    pub fn serial_filter(&mut self) -> (u32, u32) {
        if let Some(index) = self.serial_filter {
            return index;
        }
        let class = self.classes.load_builtin(Builtin::Serialization(
            super::resource::serialization::Class::Filter,
        ));
        let index = self.builtin_global(
            "java/io/ObjectInputFilter$Config/serialFilter",
            Value::Ref(class),
        );
        let string = self.runtime_string();
        let error = self.builtin_global(
            "java/io/ObjectInputFilter$Config/invalidFilterMessage",
            Value::Ref(string),
        );
        self.serial_filter = Some((index, error));
        (index, error)
    }

    pub fn common_fork_pool(&mut self, pool: u32) -> u32 {
        if let Some(index) = self.common_fork_pool {
            return index;
        }
        let index =
            self.builtin_global("java/util/concurrent/ForkJoinPool/common", Value::Ref(pool));
        self.common_fork_pool = Some(index);
        index
    }

    pub fn foreign_memory(&mut self) -> (u32, u32) {
        if let Some(slots) = self.foreign_memory {
            return slots;
        }
        let arena = self
            .classes
            .load_builtin(Builtin::Foreign(super::foreign::Class::ArenaImpl));
        let slots = (
            self.builtin_global("java/lang/foreign/nextAddress", Value::Long),
            self.builtin_global("java/lang/foreign/globalArena", Value::Ref(arena)),
        );
        self.foreign_memory = Some(slots);
        slots
    }

    pub fn print_registry(&mut self) -> [u32; 2] {
        if let Some(slots) = self.print_registry {
            return slots;
        }
        let slots = [
            self.builtin_global("javax/print/services", Value::Ref(OBJECT)),
            self.builtin_global("javax/print/providers", Value::Ref(OBJECT)),
        ];
        self.print_registry = Some(slots);
        slots
    }

    pub fn printer_service(&mut self) -> u32 {
        if let Some(slot) = self.ipp_service {
            return slot;
        }
        let slot = self.builtin_global("javax/print/ippService", Value::Ref(OBJECT));
        self.ipp_service = Some(slot);
        slot
    }

    pub fn image_io_cache(&mut self) -> (u32, u32) {
        if let Some(slots) = self.image_io_cache {
            return slots;
        }
        let file = self.classes.load_builtin(Builtin::File);
        let slots = (
            self.builtin_global("javax/imageio/ImageIO/cacheDisabled", Value::Int),
            self.builtin_global("javax/imageio/ImageIO/cacheDirectory", Value::Ref(file)),
        );
        self.image_io_cache = Some(slots);
        slots
    }

    pub fn https_default(&mut self, factory: bool) -> u32 {
        let index = usize::from(factory);
        if let Some(slot) = self.https_defaults[index] {
            return slot;
        }
        let key = if factory {
            "javax/net/ssl/HttpsURLConnection/factory"
        } else {
            "javax/net/ssl/HttpsURLConnection/verifier"
        };
        let slot = self.builtin_global(key, Value::Ref(OBJECT));
        self.https_defaults[index] = Some(slot);
        slot
    }

    pub fn ssl_default(&mut self) -> u32 {
        if let Some(default) = self.ssl_default {
            return default;
        }
        let class = self.builtin_instance(Builtin::Crypto(super::crypto::Class::SslContext));
        let default = self.builtin_global("javax/net/ssl/SSLContext/default", Value::Ref(class));
        self.ssl_default = Some(default);
        default
    }

    pub(super) fn prepare_event_handler_proxy(&mut self) {
        if self.classes.shared_builtin_state() && self.proxies.event_handler_registration.is_empty() {
            self.proxies.event_handler_registration = proxy::event_handler_registration(self);
        }
    }

    pub(super) fn handle_proxy_entry(&mut self, handler: Builtin, descriptor: &str) -> u32 {
        self.request(Task::Method(MethodRef {
            class: handler.name().into(),
            name: "invoke".into(),
            descriptor: descriptor.into(),
        }))
    }

    pub(super) fn handle_proxy_default(&mut self, caller: u32) -> u32 {
        self.request(Task::InvokeProxyDefault(caller))
    }

    pub fn proxy_default(&mut self) -> (u32, u32) {
        if let Some(default) = self.proxy_default {
            return default;
        }
        let selector = self
            .classes
            .load_builtin(Builtin::Http(super::http::Class::ProxySelector));
        let default = (
            self.builtin_global("java/net/ProxySelector/default", Value::Ref(selector)),
            self.builtin_global("java/net/ProxySelector/initialized", Value::Int),
        );
        self.proxy_default = Some(default);
        default
    }

    pub fn global(&mut self, value: Value) -> u32 {
        let index = self.globals.len() as u32;
        self.globals.push(value);
        index
    }

    /// Type witness for host imports that allocate a fresh result. Never
    /// use for a Java-visible array, even an empty one: identity is observable.
    pub(super) fn array_template(&mut self, ty: u32) -> W<'static> {
        if let Some(&global) = self.array_templates.get(&ty) {
            return W::GlobalGet(global);
        }
        let global = self.global(Value::Ref(ty));
        self.array_templates.insert(ty, global);
        W::GlobalGet(global)
    }

    pub fn builtin_global(&mut self, name: &str, value: Value) -> u32 {
        let index = self.global(value);
        if self.classes.shared_builtin_state() {
            self.imported_globals.insert(
                index,
                (dynamic_class::BUILTIN_STATE_MODULE, name.to_owned()),
            );
        }
        index
    }

    // A shared global bypasses the ordinary cross-image function boundary.
    // Record the Java class before another image can invoke an override.
    pub fn publish_shared_object(&mut self, local: u32, code: &mut Vec<W<'static>>) {
        if self.cross_image_classes() && self.classes.shared_builtin_state() {
            code.extend([
                W::LocalGet(local),
                W::Call(self.import(Import::PublishSharedObject)),
            ]);
        }
    }

    fn synthetic_transfers(&mut self) -> u32 {
        if let Some(global) = self.synthetic_transfers {
            return global;
        }
        let global = self.builtin_global(dynamic_class::SYNTHETIC_TRANSFERS, Value::Int);
        self.synthetic_transfers = Some(global);
        global
    }

    fn registered_receivers(&mut self) -> u32 {
        if let Some(global) = self.registered_receivers {
            return global;
        }
        let global = self.builtin_global(dynamic_class::REGISTERED_RECEIVERS, Value::Int);
        self.registered_receivers = Some(global);
        global
    }

    fn class_global(&mut self, class: u32, name: &str, value: Value) -> u32 {
        if matches!(name, "initialization" | "initialization-error")
            && self.classes.builtin(class) == Some(Builtin::Desktop(super::desktop::Class::Component))
        {
            return self.builtin_global(&format!("java/awt/Component/{name}"), value);
        }
        let index = self.global(value);
        // A factory stored by the application can be used again after a JDBC
        // callback. Retain the exact built-in target in both images so that
        // fresh rows use the caller's local JDBC and proxy dispatch tables.
        if let Value::Ref(contract) = value
            && name.starts_with("field/")
            && self.classes.shared_mirrors()
            && let Some(implementation) =
                super::rowset::Class::for_contract(self.classes.name(contract))
        {
            let receiver = self.builtin_instance(Builtin::RowSet(implementation));
            self.callback_receivers.insert(receiver);
        }
        if let Some(identity) = self.classes.defined_identity(class) {
            // Apply the transfer at global relocation, including reflective
            // accessors and field handles that do not pass through getstatic.
            if identity.archive.is_some() && value.is_reference() && name.starts_with("field/") {
                let transfer = self.import(Import::TransferArchiveStaticReference);
                self.imported_references
                    .insert(index, (identity.id, transfer));
            }
            self.imported_globals.insert(
                index,
                (
                    dynamic_class::STATE_MODULE,
                    format!("{}/{name}", identity.id),
                ),
            );
        } else if let Some(key) = self.classes.archive_key(class) {
            self.archive_globals.insert(
                index,
                crate::wasm::dynamic_class::archive_global_export(&key, name),
            );
        }
        index
    }

    pub fn class_resolution_error(&mut self, owner: u32, name: &str) -> u32 {
        let key = (owner, dynamic_class::resolution_error_key(name));
        if let Some(&global) = self.resolution_errors.get(&key) {
            return global;
        }
        let global = self.class_global(owner, &key.1, Value::Ref(OBJECT));
        self.resolution_errors.insert(key, global);
        self.uses_exceptions = true;
        global
    }

    // Zero-initialized globals give HttpURLConnection its default of following redirects.
    pub fn http_redirects_disabled(&mut self) -> u32 {
        if let Some(slot) = self.http_redirects_disabled {
            return slot;
        }
        let slot = self.builtin_global("java/net/HttpURLConnection/redirectsDisabled", Value::Int);
        self.http_redirects_disabled = Some(slot);
        slot
    }

    pub fn url_connection_default_interaction(&mut self) -> u32 {
        if let Some(slot) = self.url_connection_default_interaction {
            return slot;
        }
        let slot = self.builtin_global("java/net/URLConnection/allowUserInteraction", Value::Int);
        self.url_connection_default_interaction = Some(slot);
        slot
    }

    pub fn url_connection_default_caching(&mut self) -> u32 {
        if let Some(slot) = self.url_connection_default_caching {
            return slot;
        }
        // A zero-initialized slot indicates the default-enabled state.
        let slot = self.builtin_global("java/net/URLConnection/cacheDisabled", Value::Int);
        self.url_connection_default_caching = Some(slot);
        slot
    }

    pub fn url_connection_protocol_caching(&mut self) -> u32 {
        if let Some(slot) = self.url_connection_protocol_caching {
            return slot;
        }
        let map = self
            .classes
            .load_builtin(Builtin::Collections(collections::Class::HashMap));
        let slot = self.builtin_global("java/net/URLConnection/protocolCaches", Value::Ref(map));
        self.url_connection_protocol_caching = Some(slot);
        slot
    }

    pub fn response_cache_default(&mut self) -> u32 {
        if let Some(default) = self.response_cache_default {
            return default;
        }
        let class = self
            .classes
            .load_builtin(Builtin::Http(super::http::Class::ResponseCache));
        let default = self.builtin_global("java/net/ResponseCache/default", Value::Ref(class));
        self.response_cache_default = Some(default);
        default
    }

    pub fn authenticator_default(&mut self) -> u32 {
        if let Some(default) = self.authenticator_default {
            return default;
        }
        let class = self
            .classes
            .load_builtin(Builtin::Http(super::http::Class::Authenticator));
        let default = self.builtin_global("java/net/Authenticator/default", Value::Ref(class));
        self.authenticator_default = Some(default);
        default
    }

    pub fn default_locale(&mut self) -> u32 {
        if let Some(global) = self.default_locale {
            return global;
        }
        let class = self.builtin_instance(Builtin::Collections(collections::Class::Locale));
        let global = self.builtin_global("java/util/Locale/default", Value::Ref(class));
        self.default_locale = Some(global);
        global
    }

    pub fn charset_instances(&mut self, array: u32) -> u32 {
        if let Some(global) = self.charset_instances {
            return global;
        }
        let global = self.builtin_global("java/nio/charset/Charset/instances", Value::Ref(array));
        self.charset_instances = Some(global);
        global
    }

    pub fn default_charset(&mut self) -> u32 {
        if let Some(global) = self.default_charset {
            return global;
        }
        let charset = self.builtin_instance(Builtin::Document(super::documents::Class::Charset));
        let global = self.builtin_global("java/nio/charset/Charset/default", Value::Ref(charset));
        self.default_charset = Some(global);
        global
    }

    pub(super) fn message_temporal(&mut self) -> u32 {
        self.request(Task::MessageTemporal)
    }

    pub(super) fn identity_scope_slot(&mut self, class: u32) -> u32 {
        if let Some(slot) = self.identity_scope {
            return slot;
        }
        let slot = self.builtin_global("java/security/IdentityScope/scope", Value::Ref(class));
        self.identity_scope = Some(slot);
        slot
    }

    pub fn format_locale_slot(&mut self) -> u32 {
        if let Some(global) = self.format_locale {
            return global;
        }
        let class = self.builtin_instance(Builtin::Collections(collections::Class::Locale));
        let global = self.builtin_global("java/util/Locale/format", Value::Ref(class));
        self.format_locale = Some(global);
        global
    }

    pub fn format_locale(&mut self) -> u32 {
        self.request(Task::FormatLocale)
    }

    pub(super) fn display_locale_slot(&mut self) -> u32 {
        if let Some(global) = self.display_locale {
            return global;
        }
        let class = self.builtin_instance(Builtin::Collections(collections::Class::Locale));
        let global = self.builtin_global("java/util/Locale/display", Value::Ref(class));
        self.display_locale = Some(global);
        global
    }

    pub fn empty_http_headers(&mut self) -> u32 {
        if let Some(global) = self.empty_http_headers {
            return global;
        }
        let class = self.builtin_instance(Builtin::Http(super::http::Class::Headers));
        let global = self.builtin_global("java/net/http/HttpHeaders/empty", Value::Ref(class));
        self.empty_http_headers = Some(global);
        global
    }

    pub fn filesystem_singleton(
        &mut self,
        singleton: super::filesystem::path::system::Singleton,
        builtin: Builtin,
    ) -> u32 {
        let index = singleton as usize;
        if let Some(global) = self.filesystem_singletons[index] {
            return global;
        }
        let value = Value::Ref(self.classes.load_builtin(builtin));
        let global =
            self.builtin_global(&format!("java/nio/file/FileSystems/{singleton:?}"), value);
        self.filesystem_singletons[index] = Some(global);
        global
    }

    pub fn loading_filesystem_providers(&mut self) -> u32 {
        if let Some(global) = self.loading_filesystem_providers {
            return global;
        }
        let global = self.builtin_global("java/nio/file/FileSystems/loading", Value::Int);
        self.loading_filesystem_providers = Some(global);
        global
    }

    pub fn bundle_cache(&mut self, scope: bundles::Scope, entry: u32) -> u32 {
        if !matches!(
            scope,
            bundles::Scope::Module { .. } | bundles::Scope::Named(_)
        ) {
            return self.loader_bundle_cache(entry);
        }
        if let Some(&global) = self.module_bundle_caches.get(&scope) {
            return global;
        }
        let global = self.global(Value::Ref(entry));
        self.module_bundle_caches.insert(scope, global);
        global
    }

    pub fn loader_bundle_cache(&mut self, entry: u32) -> u32 {
        if let Some(global) = self.loader_bundle_cache {
            return global;
        }
        let global = self.builtin_global("java/util/ResourceBundle/loaderCache", Value::Ref(entry));
        self.loader_bundle_cache = Some(global);
        global
    }

    pub fn jmx_reconnect(&mut self) -> u32 {
        self.request(Task::JmxReconnect)
    }

    pub fn bundle_constructor(&mut self) -> u32 {
        self.request(Task::BundleConstructor)
    }

    pub fn bundle_candidate(&mut self, scope: bundles::Scope) -> u32 {
        self.request(Task::BundleCandidate(scope))
    }

    pub fn bundle_path(&mut self, scope: bundles::Scope) -> u32 {
        self.request(Task::BundlePath(scope))
    }

    pub fn unlink_fork(&mut self) -> u32 {
        self.request(Task::UnlinkFork)
    }

    pub fn shared_properties_load(&mut self, data: Vec<u8>) -> u32 {
        let target = self.prepared_load(data);
        self.request(Task::SharedPropertiesLoad(target))
    }

    pub fn prepared_load(&mut self, data: Vec<u8>) -> u32 {
        self.request(Task::PreparedLoad(data))
    }

    pub fn property_lookup(&mut self, data: Vec<u8>) -> u32 {
        self.request(Task::PropertyLookup(data))
    }

    pub fn packed_bundle(&mut self) -> u32 {
        self.request(Task::PackedBundle)
    }

    pub fn bundle_factory(&mut self, source: bundles::Source) -> u32 {
        self.request(Task::BundleFactory(source))
    }

    pub fn clear_bundle_entries(&mut self, caller: Option<bundles::Scope>) -> u32 {
        self.request(Task::ClearBundleEntries(caller))
    }

    // Emit after reachability analysis. Clearing the loader must not create
    // a cache for every hypothetical caller/target pair in the module graph.
    fn clear_bundle_body(&self, caller: Option<bundles::Scope>) -> Body {
        let mut globals: Vec<_> = self.module_bundle_caches.iter()
            .filter(|(scope, _)| caller.is_none_or(|origin| {
                **scope == origin || matches!(scope, bundles::Scope::Module {caller,..} if *caller == origin.caller())
            }))
            .map(|(_, &cache)| cache)
            .collect();
        globals.sort_unstable();
        let mut code = Vec::with_capacity(2 * globals.len() + 1);
        for cache in globals {
            code.extend([W::RefNull(NULL_REF), W::GlobalSet(cache)]);
        }
        code.push(W::End);
        Body::new([], code)
    }

    pub fn bundle_request(&mut self, scope: bundles::Scope, request: bundles::Request) -> u32 {
        self.request(Task::BundleRequest(scope, request))
    }

    fn index_bundles(&mut self) -> Result<Vec<(String, bundles::Source)>> {
        let mut sources = Vec::new();
        for name in self.classes.bundle_class_names() {
            let class = self
                .classes
                .load(&name)
                .with_context(|| format!("loading resource bundle {name}"))?;
            if self.classes.access(class) & ABSTRACT == 0
                && self.classes.file(class).is_some_and(|file| {
                    file.methods.iter().any(|method| {
                        method.name == CONSTRUCTOR
                            && method.descriptor == "()V"
                            && method.access & PUBLIC != 0
                    })
                })
            {
                sources.push((name.replace('/', "."), bundles::Source::Class(class)));
            }
        }
        for (name, resource) in self.classes.resource_names() {
            let Ok(name) = String::from_utf16(&name) else {
                continue;
            };
            if let Some(stem) = name.strip_suffix(".properties")
                && !stem.contains('.')
            {
                for entry in resource.entries {
                    sources.push((stem.replace('/', "."), bundles::Source::Properties(entry)));
                }
            }
        }
        Ok(sources)
    }

    // An SPI provider looks up bundles only in its own module. Keep all
    // deployment sources here, including private packages and duplicate paths.
    pub fn provider_bundles(&mut self) -> Result<Vec<(String, bundles::Source, Option<String>)>> {
        if self.bundle_sources.is_none() {
            self.bundle_sources = Some(self.index_bundles()?);
        }
        Ok(self
            .bundle_sources
            .as_ref()
            .unwrap()
            .iter()
            .map(|(name, source)| {
                let owner = match *source {
                    bundles::Source::Class(class) => self
                        .classes
                        .archive_module(class)
                        .map(|id| &self.classes.archive_modules()[&id]),
                    bundles::Source::Properties(entry) => self.classes.resource_module(entry),
                };
                (
                    name.clone(),
                    *source,
                    owner.map(|module| module.name.clone()),
                )
            })
            .collect())
    }

    pub fn bundle_entries(&mut self, scope: bundles::Scope) -> Result<Vec<bundles::Entry>> {
        if let Some(entries) = self.bundle_catalogues.get(&scope) {
            return Ok(entries.clone());
        }
        if matches!(scope, bundles::Scope::Named(_)) {
            return Ok(Vec::new());
        }
        if self.bundle_sources.is_none() {
            self.bundle_sources = Some(self.index_bundles()?);
        }
        let mut entries = Vec::new();
        let mut properties = HashSet::new();
        let caller = scope
            .caller()
            .map(|unit| self.classes.archive_modules()[&unit].name.clone());
        for (name, source) in self.bundle_sources.as_ref().unwrap() {
            let source = *source;
            let owner = match source {
                bundles::Source::Class(class) => self
                    .classes
                    .archive_module(class)
                    .map(|id| &self.classes.archive_modules()[&id]),
                bundles::Source::Properties(entry) => self.classes.resource_module(entry),
            };
            if let Some(module) = owner {
                let package = name.rsplit_once('.').map_or("", |(pkg, _)| pkg);
                let direct = matches!(scope, bundles::Scope::Module { target, .. }
                    if self.classes.archive_modules()[&target].name == module.name);
                // A direct module lookup checks qualified opens against the caller.
                // Loader fallback can find classes via loadClass, but getResource
                // can only see properties in unconditionally open packages.
                let recipient = if direct || matches!(source, bundles::Source::Class(_)) {
                    caller.as_deref()
                } else {
                    None
                };
                if module.packages.contains(package)
                    && !self
                        .classes
                        .module_package_access(&module.name, package, recipient, true)
                {
                    continue;
                }
            }
            if matches!(source, bundles::Source::Properties(_)) && !properties.insert(name) {
                continue;
            }
            entries.push(bundles::Entry {
                name: name.clone(),
                source,
            });
        }
        self.bundle_catalogues.insert(scope, entries.clone());
        Ok(entries)
    }

    pub fn passive_data(&mut self, data: Vec<u8>) -> u32 {
        self.data.append(data)
    }

    pub fn passive_utf16(&mut self, units: &[u16]) -> Result<TextData> {
        self.data.append_utf16(units)
    }

    pub fn resources(&mut self, lookup: resource::Lookup) -> u32 {
        if self.classes.has_launcher_agent() && self.classes.system_loader().is_none() {
            self.request(Task::Resources(lookup))
        } else {
            self.indexed_resources(lookup)
        }
    }

    pub fn indexed_resources(&mut self, lookup: resource::Lookup) -> u32 {
        self.request(Task::IndexedResources(lookup))
    }

    pub fn module_resource_entry(&mut self) -> u32 {
        self.request(Task::ModuleResourceEntry)
    }

    pub fn module_resource_allowed(&mut self) -> u32 {
        self.request(Task::ModuleResourceAllowed)
    }

    fn scoped_resource(&mut self, access: resource::module::Access, from: u32) -> u32 {
        let caller = self.classes.defining_class(from);
        self.request(Task::ScopedResource(access, caller))
    }

    pub fn resource_url_by_address(&mut self) -> u32 {
        self.request(Task::ResourceUrlByAddress)
    }

    pub fn native_url_constructor(&mut self) -> u32 {
        self.request(Task::NativeUrlConstructor)
    }

    pub fn url_handler_lookup(&mut self) -> u32 {
        self.request(Task::UrlHandlerLookup)
    }

    pub(super) fn nest_host(&mut self) -> u32 {
        self.request(Task::NestHost)
    }

    pub(super) fn nestmates(&mut self) -> u32 {
        self.request(Task::Nestmates)
    }

    pub(super) fn load_verification_class(&mut self) -> u32 {
        self.request(Task::LoadVerificationClass)
    }

    pub(super) fn boot_phase(&mut self, launch: Launch, phase: command::boot::Phase) -> u32 {
        self.request(Task::BootPhase(launch, phase))
    }

    pub(super) fn lookup_initialization(
        &mut self,
        step: super::language::lookup::initialization::Step,
    ) -> u32 {
        self.request(Task::LookupInitialization(step))
    }

    pub(super) fn loader_step(&mut self, step: resource::delegation::Step) -> u32 {
        self.request(Task::LoaderStep(step))
    }

    // The one-argument overload supplies its caller's loader internally.
    // It does not invoke the public three-argument overload.
    pub(super) fn for_name_lookup(&mut self) -> u32 {
        self.request(Task::ForNameLookup)
    }

    pub(super) fn for_name_without_initialization(&mut self) -> u32 {
        self.request(Task::ForNameWithoutInitialization { public_call: false })
    }

    pub(super) fn enable_constructor_handles(&mut self) -> Result<()> {
        self.reflect_call(OBJECT, Call::Construct)?;
        Ok(())
    }

    pub(super) fn find_reflected_special(&mut self) -> u32 {
        self.special_lookup.reflected = true;
        self.request(Task::HandleFindSpecial)
    }

    pub(super) fn find_special(
        &mut self,
        owner: Option<Hint>,
        name: Option<Hint>,
        caller: Option<Hint>,
    ) -> u32 {
        let class_id = |hint| match hint {
            Some(Hint::ClassLiteral(class) | Hint::ClassByName(class)) => Some(class),
            _ => None,
        };
        let caller = class_id(caller);
        let owner = class_id(owner);
        if let Some(names) = self.member_names(name) {
            for name in names {
                self.special_lookup.query(caller, owner, Some(name));
            }
        } else {
            self.special_lookup.query(caller, owner, None);
        }
        self.request(Task::HandleFindSpecial)
    }

    pub(super) fn dependents(&mut self) -> Result<&mut deployment::injection::Dependents> {
        if self.dependents.is_none() {
            let array = self.classes.load("[Ljava/lang/Object;")?;
            let head = self.global(Value::Ref(array));
            let release = self.request(Task::ReleaseDependents);
            self.dependents = Some(deployment::injection::Dependents::new(head, array, release));
        }
        Ok(self.dependents.as_mut().unwrap())
    }

    pub(super) fn provider_target(&mut self, bean: Bean) -> u32 {
        self.request(Task::ProviderTarget(bean))
    }

    pub(super) fn bean_session(&mut self) -> u32 {
        self.request(Task::BeanSession)
    }

    pub(super) fn cdi_matching_types(&mut self) -> u32 {
        self.request(Task::CdiMatchingTypes)
    }

    pub(super) fn instance_wildcards(&mut self) -> u32 {
        self.request(Task::InstanceWildcards)
    }

    pub(super) fn instance_type_check(&mut self, literal: bool) -> u32 {
        self.request(if literal {
            Task::InstanceLiterals
        } else {
            Task::InstanceClasses
        })
    }

    pub(super) fn event_literal_lookup(&mut self) -> u32 {
        self.request(Task::EventLiterals)
    }

    pub(super) fn event_type_lookup(&mut self) -> u32 {
        self.request(Task::EventTypes)
    }

    pub(super) fn event_point_lookup(&mut self) -> u32 {
        self.request(Task::EventPoints)
    }

    pub(super) fn cdi_typed_references(&mut self) -> u32 {
        self.request(Task::CdiTypedReferences)
    }

    pub(super) fn cdi_annotated_types(&mut self) -> u32 {
        self.request(Task::CdiAnnotatedTypes)
    }

    pub(super) fn override_injection(&mut self) -> u32 {
        self.request(Task::OverrideInjection)
    }

    pub(super) fn injection_points(&mut self) -> u32 {
        self.request(Task::InjectionPoints)
    }

    pub(super) fn injection_member(
        &mut self,
        owner: u32,
        target: &MethodRef,
        code: &mut Vec<W<'static>>,
    ) -> Result<u32> {
        self.injection_member_id(owner, target, Some(code))
    }

    // Type variables need the declaration ID without emitting a Method object.
    pub(super) fn injection_member_id(
        &mut self,
        owner: u32,
        target: &MethodRef,
        code: Option<&mut Vec<W<'static>>>,
    ) -> Result<u32> {
        self.enable_reflection()?;
        let mut registry = std::mem::take(&mut self.reflection);
        let result = registry.injection_member(owner, target, self, code);
        self.reflection = registry;
        result
    }

    pub(super) fn serialization_constructor(
        &mut self,
        owner: u32,
        method: &MethodRef,
        target: u32,
    ) -> Result<(u32, u32)> {
        self.enable_reflection()?;
        let mut registry = std::mem::take(&mut self.reflection);
        let result = registry.handle_member(owner, MemberKind::Constructor, method, self);
        self.reflection = registry;
        let original = result?.context("missing serialization constructor")?;
        let mut member = self.reflection.members[original as usize].clone();
        member.serialization_target = Some(target);
        member.adapters.clear();
        // Keep this adapter out of getDeclaredConstructors and normal lookup.
        let id = self.reflection.members.len() as u32;
        self.reflection.members.push(member);
        Ok((original, id))
    }

    pub(super) fn context_id(&mut self, bean: &Bean) -> i32 {
        let next = self.context_ids.len() as i32;
        *self.context_ids.entry(bean.clone()).or_insert(next)
    }

    pub(super) fn context_factory(&mut self, bean: &Bean) -> u32 {
        self.request(Task::BeanFactory(bean.clone()))
    }

    pub(super) fn cdi_lookup(&mut self) -> u32 {
        self.request(Task::CdiLookup)
    }

    pub(super) fn selected_point(&mut self) -> u32 {
        self.request(Task::SelectedPoint)
    }

    pub(super) fn merge_cdi_qualifiers(&mut self) -> u32 {
        self.request(Task::MergeCdiQualifiers)
    }

    pub(super) fn validate_cdi_qualifiers(&mut self) -> u32 {
        self.request(Task::ValidateCdiQualifiers)
    }

    pub(super) fn cdi_annotation_roles(&mut self) -> u32 {
        self.request(Task::CdiAnnotationRoles)
    }

    pub(super) fn context_access(&mut self) -> u32 {
        self.request(Task::ContextAccess)
    }

    pub(super) fn destroy_client(&mut self) -> u32 {
        self.request(Task::DestroyClient)
    }

    // Extension-owned scopes must keep their raw factory available to
    // Contextual.create. Cache only the client by declaration and archive.
    pub(super) fn extension_client(
        &mut self,
        ty: u32,
        identifier: u32,
        archive: i32,
        produced: bool,
    ) -> u32 {
        if let Some(&factory) = self.extension_clients.get(&(identifier, archive)) {
            return factory;
        }
        let class = self.classes.define_client_proxy(ty);
        self.allocated.insert(class);
        let global = self.global(Value::Ref(class));
        let factory = self.request(Task::ClientProxy(class, global));
        let actual = self.request(Task::ExtensionClient(ty, identifier, archive, global));
        self.client_factories.insert(class, (actual, produced));
        self.serialized_clients
            .push(resource::serialization::hooks::Client {
                identifier,
                archive,
                global,
                factory,
            });
        self.extension_clients
            .insert((identifier, archive), factory);
        factory
    }

    pub(super) fn client_proxy(&mut self, bean: &Bean, parent: u32) -> (u32, u32, u32) {
        let class = self.classes.define_client_proxy(parent);
        self.allocated.insert(class);
        let global = self.global(Value::Ref(class));
        let factory = self.request(Task::ClientProxy(class, global));
        let identifier = bean.passivation_id(self);
        self.serialized_clients
            .push(resource::serialization::hooks::Client {
                identifier,
                archive: 0,
                global,
                factory,
            });
        self.client_proxies.insert(bean.clone(), factory);
        (class, factory, global)
    }

    pub(super) fn contextual_instance(&self, bean: &Bean) -> Option<u32> {
        self.indices.get(&Task::BeanFactory(bean.clone())).copied()
    }

    pub(super) fn bean_factory(&self, bean: &Bean) -> Option<u32> {
        self.client_proxies
            .get(bean)
            .or_else(|| self.indices.get(&Task::BeanFactory(bean.clone())))
            .copied()
    }

    pub(super) fn unbox_injection(&mut self, primitive: Primitive) -> u32 {
        self.request(Task::UnboxInjection(primitive))
    }

    pub(super) fn disposer(&mut self, holder: u32, method: MethodRef) -> u32 {
        self.request(Task::Dispose(Some(holder), method))
    }

    pub(super) fn direct_disposer(&mut self, method: MethodRef) -> u32 {
        self.request(Task::Dispose(None, method))
    }

    pub(super) fn synthetic_disposer(&mut self, body: Body) -> u32 {
        let id = self.injection_bodies.len();
        self.injection_bodies.push(Some(body));
        self.request(Task::SyntheticDispose(id))
    }

    pub(super) fn qualifier_predicate(&mut self, body: Body) -> u32 {
        let id = self.injection_bodies.len();
        self.injection_bodies.push(Some(body));
        self.request(Task::QualifierPredicate(id))
    }

    pub(super) fn transient_injection(&mut self, body: Body) -> u32 {
        let id = self.injection_bodies.len();
        self.injection_bodies.push(Some(body));
        self.request(Task::TransientInjection(id))
    }

    pub(super) fn register_bean_factory(&mut self, bean: Bean, body: Body) -> u32 {
        self.bean_factories.insert(bean.clone(), body);
        self.request(Task::BeanFactory(bean))
    }

    pub(super) fn direct_handle_kind(&mut self) -> u32 {
        self.request(Task::DirectHandleKind)
    }

    pub(super) fn direct_handle_member(&mut self) -> Result<u32> {
        self.enable_reflection()?;
        Ok(self.request(Task::DirectHandleMember))
    }

    pub(super) fn direct_handle_adapter(
        &mut self,
        owner: u32,
        handle: &crate::java::classfile::MethodHandle,
        body: Body,
    ) -> u32 {
        self.register_adapter(owner, handle.kind, Some(handle.target.clone()), body)
    }

    pub(super) fn synthetic_adapter(&mut self, owner: u32, body: Body) -> u32 {
        self.register_adapter(owner, 0, None, body)
    }

    fn register_adapter(
        &mut self,
        owner: u32,
        reference_kind: u8,
        target: Option<MethodRef>,
        body: Body,
    ) -> u32 {
        let index = self.handle_adapters.len();
        self.handle_adapters.push(DirectAdapter {
            reference_kind,
            body: Some(body),
            owner,
            target,
        });
        self.request(Task::DirectHandleAdapter(index));
        index as u32
    }

    pub(super) fn handle_method_type(
        &mut self,
        caller: u32,
        parameters: &[reflection::Type],
        result: reflection::Type,
    ) -> Result<u32> {
        let signature =
            super::language::method_type::Constant::for_handle(caller, parameters, result, self)?;
        Ok(self.request(Task::MethodType(signature)))
    }

    pub(super) fn direct_handle_dispatch(&mut self) -> u32 {
        self.request(Task::DirectHandleDispatch)
    }

    pub(super) fn explicit_handle_conversion(&mut self) -> u32 {
        self.request(Task::ExplicitHandleConversion)
    }

    pub(super) fn handle_conversion(&mut self) -> u32 {
        self.request(Task::HandleConversion)
    }

    pub(super) fn handle_dispatch(&mut self) -> u32 {
        self.request(Task::HandleDispatch)
    }

    pub(super) fn constructor_handle_dispatch(&mut self) -> u32 {
        self.request(Task::HandleConstruct)
    }

    pub(super) fn lazy_variable_access(
        &mut self,
        path: super::language::var_handle::lazy::Path,
        write: bool,
        target: u32,
    ) -> u32 {
        self.request(Task::LazyVariableAccess(path, write, target))
    }

    pub fn handle_field_search(&mut self, target: Option<Hint>, name: Option<Hint>) -> Result<u32> {
        let owners = target
            .as_ref()
            .and_then(|hint| self.class_candidates(hint))
            .map(|classes| {
                classes
                    .iter()
                    .flat_map(|&root| {
                        self.classes.ancestors(root).flat_map(|class| {
                            std::iter::once(class)
                                .chain(self.classes.superinterfaces(class).iter().copied())
                        })
                    })
                    .collect()
            });
        self.enable_reflection()?;
        self.reflection
            .query(MemberKind::Field, owners, self.member_names(name));
        let enumerator = self.scoped_declared_fields(false);
        Ok(self.request(Task::HandleFieldSearch(enumerator)))
    }

    pub fn module_resource_names(&mut self) -> u32 {
        self.request(Task::ModuleResourceNames)
    }

    // A literal mirror of a class in the ordinary unnamed application archive
    // has a known defining loader. No virtual URL / JarURLConnection fallback
    // needs to be linked solely for this call.
    pub(super) fn builtin_stream(
        &mut self,
        owner: u32,
        literal: Option<u32>,
        code: &mut Vec<W<'static>>,
    ) -> Result<bool> {
        if self.classes.archive_unit(owner).is_none()
            || self.classes.separate_application_loader()
            || !self.classes.archive_modules().is_empty()
            || self.classes.defined_identity(owner).is_some()
            || self.verifies_references_at_runtime(owner)
            || self.caller_loader_scope(owner) != resource::SYSTEM
        {
            return Ok(false);
        }
        let class = self.classes.name(owner);
        let prefix = class.rfind('/').map(|n| class[..=n].to_owned());
        if let Some(id) = literal
            && let Task::Literal(path) = &self.queue[id as usize]
        {
            let name = if let Some(rest) = path.strip_prefix(&[u16::from(b'/')]) {
                rest.to_vec()
            } else {
                prefix
                    .as_deref()
                    .unwrap_or("")
                    .encode_utf16()
                    .chain(path.iter().copied())
                    .collect()
            };
            let table = self.resource_table()?;
            let remap = self.classes.servlet_namespace_remapped()
                && name.iter().copied().take(6).eq("javax/".encode_utf16());
            if !remap && let Some(&[start, length, flags]) = self.stream_ranges.get(&name) {
                code.extend([
                    W::Drop,
                    W::Drop,
                    W::I32Const(start),
                    W::I32Const(start),
                    W::I32Const(start + length),
                    W::I32Const(flags),
                    W::I64Const(table.payload),
                    W::StructNew(table.stream),
                ]);
                return Ok(true);
            }
        }
        code.push(W::Call(self.request(Task::BuiltinClassStream)));
        Ok(true)
    }

    pub fn resource_table(&mut self) -> Result<Table> {
        if let Some(table) = self.resource_table {
            return Ok(table);
        }
        let table = Table::build(self)?;
        self.resource_table = Some(table);
        Ok(table)
    }

    pub fn stack_capture(&mut self, capture: stack_trace::Capture) -> u32 {
        self.request(Task::StackCapture(capture))
    }

    pub fn stack_print(&mut self, sink: stack_trace::Sink) -> u32 {
        self.request(Task::StackPrint(sink))
    }

    pub fn enable_stack_traces(&mut self) -> Result<stack_trace::CaptureLayout> {
        if let Some(layout) = self.trace_layout {
            return Ok(layout);
        }
        let layout = stack_trace::CaptureLayout::new(self)?;
        self.stack_capture(stack_trace::Capture::Ensure);
        self.trace_layout = Some(layout);
        Ok(layout)
    }

    pub(super) fn agent_member_target(&mut self, owner: u32, target: u32) -> bool {
        if owner == target
            || !self.agent_searchable(target)
            || self.classes.archive_key(owner).is_none()
            || self.classes.native_classes().is_some()
        {
            return false;
        }
        if self.indices.contains_key(&Task::AgentClassLookup) {
            return true;
        }
        self.pending_agent_member = true;
        false
    }

    pub(super) fn agent_type_target(&mut self, owner: u32, class: u32) -> bool {
        // An array inherits its defining loader from the innermost
        // reference component. Primitive arrays cannot be shadowed.
        self.classes
            .array_element_class(class)
            .is_some_and(|element| self.agent_member_target(owner, element))
    }

    pub(super) fn agent_searchable(&self, class: u32) -> bool {
        self.agent_classes.is_some()
            && self.classes.file(class).is_some()
            && self.classes.archive_module(class).is_none()
            && matches!(
                self.class_scope(Some(class)).0,
                resource::SYSTEM | resource::APPLICATION
            )
    }

    // User lookups delegate to the parent. Internal class definitions must
    // still be able to obtain their own mirror without delegating.
    pub(super) fn lookup_mirror(&mut self, class: u32) -> (Value, u32) {
        let (kind, raw) = self.class_mirror(class);
        if self.agent_searchable(class) {
            (kind, self.request(Task::AgentMirror(class)))
        } else {
            (kind, raw)
        }
    }

    pub fn class_mirror(&mut self, class: u32) -> (Value, u32) {
        self.check_class_verification(class);
        let kind = Value::Ref(self.builtin_instance(Builtin::Class));
        (kind, self.request(Task::Mirror(class)))
    }

    pub(super) fn proxy_origin_mirror(&mut self, class: u32) -> Option<u32> {
        (self.classes.shared_builtin_state() && self.classes.is_linked_proxy(class))
            .then(|| self.request(Task::ProxyOriginMirror(class)))
    }

    fn proxy_origin_global(&mut self, class: u32, kind: Value) -> u32 {
        if let Some(&global) = self.proxy_origin_mirrors.get(&class) {
            return global;
        }
        let global = self.global(kind);
        self.proxy_origin_mirrors.insert(class, global);
        global
    }

    pub(super) fn runtime_proxy_factory(&mut self) -> proxy::RuntimeFactory {
        let callbacks = [
            self.request(Task::RuntimeProxyVisible),
            self.request(Task::RuntimeProxyModule),
            self.request(Task::RuntimeProxyInvalid),
        ];
        proxy::runtime_factory(self, callbacks)
    }

    // Even with no imported archive layouts a runtime-defined class may
    // receive its parent's Class mirror. Never dispatch its image-local
    // number against the child image's serialization factories.
    pub(super) fn serialization_class_index(&mut self) -> Option<u32> {
        self.classes.has_runtime_definitions()
            .then(|| self.request(Task::ReflectionClassIndex))
    }

    pub fn serialization_lookup(&mut self) -> u32 {
        self.request(Task::SerializationLookup)
    }

    pub fn proxy_stream_descriptor(&mut self) -> u32 {
        self.request(Task::ProxyStreamDescriptor)
    }

    pub fn serialization_factory(&mut self, target: resource::serialization::Target) -> u32 {
        if let resource::serialization::Target::Linked(class) = target
            && self.classes.is_linked_proxy(class)
        {
            return self.proxy_stream_descriptor();
        }
        self.request(Task::SerializationFactory(target))
    }

    pub fn normalize_serial_persistent_fields(&mut self) -> u32 {
        self.request(Task::NormalizeSerialPersistentFields)
    }

    pub fn serialization_hook(&mut self, kind: resource::serialization::hooks::Kind) -> u32 {
        self.request(Task::SerializationHook(kind))
    }

    pub fn serialization_callback(
        &mut self,
        callback: resource::serialization::hooks::Callback,
        class: u32,
    ) -> Option<u32> {
        let method = callback.method(class, self)?;
        Some(self.request(Task::Method(method)))
    }

    pub fn object_graph(&mut self, helper: object_graph::Helper) -> u32 {
        self.request(Task::ObjectGraph(helper))
    }

    pub fn object_output_graph(&mut self, helper: output_graph::Helper) -> u32 {
        self.request(Task::ObjectOutputGraph(helper))
    }

    pub fn object_output_descriptor(&mut self, target: resource::serialization::Target) -> u32 {
        self.request(Task::ObjectOutputDescriptor(target))
    }

    pub fn object_output_fields(&mut self, class: u32) -> u32 {
        self.request(Task::ObjectOutputFields(class))
    }

    pub fn object_output_default_fields(&mut self, class: u32) -> u32 {
        self.request(Task::ObjectOutputDefaultFields(class))
    }

    pub fn class_package(&mut self) -> u32 {
        self.request(Task::ClassPackage)
    }

    pub fn loader_package_map(&mut self) -> u32 {
        self.request(Task::LoaderPackageMap)
    }

    pub(super) fn agent_manifest_package(&mut self) -> u32 {
        self.request(Task::AgentManifestPackage)
    }

    pub fn register_loader_package(&mut self) -> u32 {
        self.request(Task::RegisterLoaderPackage)
    }

    pub fn defined_class_package(&mut self) -> u32 {
        self.request(Task::DefinedClassPackage)
    }

    fn package_name_registration(&self, class: u32) -> Option<Task> {
        let release = self.classes.target_release();
        if self.discovery_image
            || release < 9
            || self.classes.component(class).is_some()
            || self.classes.defined_identity(class).is_some()
            || self.classes.is_linked_proxy(class)
            || (self.classes.file(class).is_none() && self.classes.builtin(class).is_none())
        {
            return None;
        }
        let (loader, platform) = self.class_scope(Some(class));
        let unnamed = platform.is_none() && self.classes.archive_module(class).is_none();
        (unnamed || release < 17).then(|| {
            let name = package(self.classes.name(class)).replace('/', ".");
            Task::RegisterPackageName(name, loader, unnamed)
        })
    }

    pub(super) fn linked_final_methods(&mut self) -> u32 {
        self.request(Task::LinkedFinalMethods)
    }

    pub fn bootstrap_package(&mut self) -> u32 {
        self.package_for_class(OBJECT)
            .expect("java.lang runtime package")
    }

    pub fn bootstrap_package_query(&mut self, query: resource::packages::CallerQuery) -> u32 {
        self.request(Task::BootstrapPackageQuery(query))
    }

    fn caller_package_query(&mut self, caller: u32, query: resource::packages::CallerQuery) -> u32 {
        self.request(Task::CallerPackageQuery(
            query,
            self.caller_loader_scope(caller),
        ))
    }

    pub fn linked_packages(&self) -> Vec<(u32, String, PackageLocation)> {
        let mut packages: Vec<_> = self
            .package_objects
            .iter()
            .map(|(key, &global)| (global, key.name.clone(), key.location.clone()))
            .collect();
        packages.sort_unstable_by_key(|(global, _, _)| *global);
        packages
    }

    fn expand_packages(&mut self) {
        let runtime_proxy_packages =
            self.classes.shared_builtin_state() && self.classes.target_release() >= 9;
        if self.indices.contains_key(&Task::ClassPackage) {
            if self.classes.shared_builtin_state() {
                // Canonicalize packages through the defining loader even when
                // the image only uses Class.getPackage, without loader queries.
                self.loader_package_map();
            }
            if self.runtime_class_definition {
                self.defined_class_package();
            }
            for class in self.reflected_classes() {
                if self.class_packages.contains_key(&class) {
                    continue;
                }
                let package = if runtime_proxy_packages && self.classes.is_linked_proxy(class) {
                    None
                } else {
                    self.package_for_class(class)
                };
                self.class_packages.insert(class, package);
            }
        }
        if self.indices.contains_key(&Task::LoaderPackageMap) {
            self.register_loader_package();
            let classes: BTreeSet<_> = self
                .queue
                .iter()
                .filter_map(|task| match *task {
                    Task::Mirror(class) | Task::Initialize(class) => Some(class),
                    _ => None,
                })
                .collect();
            for class in classes {
                if self.package_registrations.contains_key(&class)
                    || self.has_split_package(class)
                    || (runtime_proxy_packages && self.classes.is_linked_proxy(class))
                {
                    continue;
                }
                let package = self.package_for_class(class);
                self.package_registrations.insert(class, package);
            }
            let scopes: BTreeSet<_> = self.package_objects.keys().map(|key| key.loader).collect();
            for scope in scopes {
                if scope != 0 {
                    self.loader(scope);
                }
            }
        }
    }

    fn package_for_class(&mut self, class: u32) -> Option<u32> {
        let key = self.package_key(class)?;
        let owner = self.classes.defining_class(class);
        let origin = self.classes.archive_unit(owner);
        if !self.package_objects.contains_key(&key) {
            let class = self.builtin_instance(Builtin::Language(super::language::Class::Package));
            let global = self.global(Value::Ref(class));
            self.package_objects.insert(key.clone(), global);
        }
        let predefine = if key.loader == resource::APPLICATION
            && key.location == PackageLocation::ClassPath
            && self.classes.split_package(&key.name)
        {
            origin.and_then(|unit| self.classes.boot_package_predefinition(owner, unit))
        } else {
            None
        };
        Some(self.request(Task::Package(key, origin, predefine)))
    }

    // Class definition loads the superclass and every direct superinterface,
    // including marker interfaces that are never initialized. Check sealing
    // before entering <clinit> so a rejected load can be retried.
    pub(super) fn hierarchy_packages(&mut self, class: u32) -> Vec<u32> {
        if (!self.classes.has_split_packages() && !self.agent_system_packages())
            || self.classes.archive_unit(class).is_none()
        {
            return Vec::new();
        }
        let mut pending = vec![class];
        let mut seen = HashSet::new();
        let mut registrations = Vec::new();
        while let Some(current) = pending.pop() {
            if !seen.insert(current) || self.classes.archive_unit(current).is_none() {
                continue;
            }
            if self.has_split_package(current)
                && let Some(register) = self.package_for_class(current)
                && !registrations.contains(&register)
            {
                registrations.push(register);
            }
            pending.extend(self.classes.interfaces(current).iter().rev().copied());
            if !self.classes.is_interface(current) {
                pending.extend(self.classes.parent(current));
            }
        }
        registrations
    }

    fn agent_system_packages(&self) -> bool {
        self.classes.has_launcher_agent() && self.classes.system_loader().is_none()
    }

    fn has_split_package(&self, class: u32) -> bool {
        let name = package(self.classes.name(class));
        self.classes.archive_unit(class).is_some()
            && self.classes.archive_module(class).is_none()
            && (self.classes.split_package(name)
                || (!name.is_empty()
                    && self.agent_system_packages()
                    && self.class_scope(Some(class)).0 == resource::SYSTEM))
    }

    fn package_key(&self, class: u32) -> Option<PackageKey> {
        if self.classes.component(class).is_some() {
            return None;
        }
        let owner = self.classes.defining_class(class);
        let name = package(self.classes.name(owner));
        if name.is_empty() && self.classes.target_release() < 9 {
            return None;
        }
        let (loader, _) = self.class_scope(Some(owner));
        let location = if let Some(unit) = self.classes.archive_module(owner) {
            PackageLocation::Module(unit)
        } else if self.is_application_class(owner) {
            PackageLocation::ClassPath
        } else {
            PackageLocation::Platform
        };
        Some(PackageKey {
            name: name.to_owned(),
            loader,
            location,
        })
    }

    fn package_definition(
        &mut self,
        key: PackageKey,
        origin: Option<usize>,
        predefine: Option<usize>,
    ) -> Definition {
        use super::language::{Class, package};

        let section = format!("{}/", key.name);
        let mut attributes = Default::default();
        let location = match key.location {
            PackageLocation::ClassPath if !key.name.is_empty() => origin.and_then(|unit| {
                attributes = package::ATTRIBUTES.map(|name| {
                    self.classes
                        .package_attribute(unit, &section, name)
                        .map(str::to_owned)
                });
                self.classes
                    .package_attribute(unit, &section, "Sealed")
                    .is_some_and(|value| value.eq_ignore_ascii_case("true"))
                    .then(|| self.classes.archive_location(unit))
            }),
            PackageLocation::ClassPath => None,
            PackageLocation::Module(unit) => Some(self.classes.archive_location(unit)),
            // Before JPMS, core Java packages inherited the rt.jar manifest.
            PackageLocation::Platform
                if self.classes.target_release() == 8 && key.name.starts_with("java/") =>
            {
                attributes = package::legacy_runtime_attributes();
                None
            }
            PackageLocation::Platform => {
                platform::module_of(self.classes.target_release(), &key.name)
                    .map(|module| format!("jrt:/{}", module.name))
            }
        };
        let class = self.builtin_instance(Builtin::Language(Class::Package));
        let global = self.package_objects[&key];
        let name = key.name.replace('/', ".");
        let fields = package::fields(
            &name,
            global,
            origin,
            &attributes,
            location.as_deref(),
            self,
        );
        let mut preparation = Vec::new();
        if let Some(unit) = predefine {
            let define = self.request(Task::Package(key.clone(), Some(unit), None));
            preparation.extend([
                W::GlobalGet(global),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Call(define),
                W::Drop,
                W::End,
            ]);
        }
        let mut validation = Vec::new();
        if let Some(unit) = origin
            && key.location == PackageLocation::ClassPath
            && (self.classes.split_package(&key.name)
                || (key.loader == resource::SYSTEM
                    && !key.name.is_empty()
                    && self.agent_system_packages()))
        {
            validation.extend(package::verify_origin(
                class,
                global,
                unit,
                &name,
                location.is_some(),
                key.loader,
                self,
            ));
        }
        Definition::Package {
            class,
            global,
            loader: key.loader,
            fields,
            preparation,
            validation,
        }
    }

    pub fn class_assignable(&mut self) -> u32 {
        self.request(Task::ClassAssignable)
    }

    fn cross_image_classes(&self) -> bool {
        self.classes.archive_linkage_enabled() || self.runtime_class_definition
    }

    pub(super) fn custom_rendered_image(&mut self) -> bool {
        use super::desktop::Class::{BufferedImage, RenderedImage};
        if self.uses_runtime_modules() {
            return true;
        }
        let rendered = self.classes.load_builtin(Builtin::Desktop(RenderedImage));
        let buffered = self.classes.load_builtin(Builtin::Desktop(BufferedImage));
        self.allocated.iter().any(|&id| {
            self.classes.is_assignable(id, rendered) && !self.classes.is_subclass(id, buffered)
        })
    }

    pub(super) fn image_codec_reachable(&mut self, read: bool) -> bool {
        use super::imagespi::Class::{CodecSpi, ImageReaderSpi, ImageWriterSpi};
        let category = Builtin::ImageSpi(if read { ImageReaderSpi } else { ImageWriterSpi });
        if self.classes.declares_service(category) {
            return true;
        }
        if !self.image_registry_reachable() {
            return false;
        }
        if self.image_provider_removal {
            return true;
        }
        // Stream creation alone can initialize the registry. Keep the direct
        // codec path when its built-ins have no competitors and cannot be removed.
        let ty = self.classes.load_builtin(category);
        self.allocated.iter().any(|&id| {
            !matches!(self.classes.builtin(id), Some(Builtin::ImageSpi(CodecSpi(..))))
                && self.classes.is_subclass(id, ty)
        })
    }

    pub(super) fn image_registry_reachable(&self) -> bool {
        self.image_registry.is_some()
            || (self.classes.shared_builtin_state() && self.uses_runtime_modules())
    }

    fn defer_optional_linkage(&self) -> bool {
        self.optional_synthetic_dispatch
            || self.indices.contains_key(&Task::InitializeMirror)
            || !self.reflection.invokes.is_empty()
    }

    pub(super) fn raw_class_interfaces(&mut self) -> u32 {
        self.request(Task::RawClassInterfaces)
    }

    pub fn object_class_function(&mut self) -> u32 {
        self.request(Task::Method(MethodRef {
            class: Builtin::Object.name().into(),
            name: "getClass".into(),
            descriptor: "()Ljava/lang/Class;".into(),
        }))
    }

    #[cfg(feature = "native-access")]
    pub(super) fn native_load(&mut self, system: bool, named: bool) -> u32 {
        self.request(Task::NativeLoad(system, named))
    }

    #[cfg(feature = "native-access")]
    pub(super) fn check_native_access(&mut self) -> u32 {
        self.request(Task::CheckNativeAccess)
    }

    #[cfg(feature = "native-access")]
    pub(super) fn native_loader_id(&mut self) -> u32 {
        self.request(Task::NativeLoaderId)
    }

    #[cfg(feature = "native-access")]
    pub(super) fn native_loader_lookup(&mut self) -> u32 {
        self.request(Task::NativeLoaderLookup)
    }

    fn loader_register_parallel(&mut self, caller: u32) -> u32 {
        let caller = self.classes.defining_class(caller);
        self.request(Task::LoaderRegisterParallel(caller))
    }

    pub fn find_loaded_class(&mut self) -> u32 {
        self.request(Task::Method(MethodRef {
            class: Builtin::ClassLoader.name().into(),
            name: "findLoadedClass".into(),
            descriptor: "(Ljava/lang/String;)Ljava/lang/Class;".into(),
        }))
    }

    pub fn sealed_subtype_allowed(&mut self) -> u32 {
        self.request(Task::SealedSubtypeAllowed)
    }

    pub(super) fn member_class_helpers(&mut self) -> [u32; 3] {
        let [access, error] = self.class_resolution_checks();
        [self.request(Task::MemberClassNames), access, error]
    }

    pub(super) fn class_resolution_checks(&mut self) -> [u32; 2] {
        [
            self.request(Task::CheckMemberClassAccess),
            self.request(Task::CacheMemberClassError),
        ]
    }

    pub(super) fn dynamic_class_constant(&self, owner: u32, index: u16, name: &str) -> bool {
        if self.classes.name(owner) == name
            || name.starts_with('[') && !name.trim_start_matches('[').starts_with('L')
        {
            return false;
        }
        if self.classes.defined_identity(owner).is_some() {
            return true;
        }
        // Archive classes can bind ordinary references directly. A member class
        // entry can also be resolved by Class.getDeclaredClasses().
        self.classes.archive_key(owner).is_some()
            && self.classes.file(owner).is_some_and(|file| {
                file.declared_member_classes
                    .iter()
                    .any(|(entry, _)| *entry == index)
            })
    }

    pub(super) fn defer_missing_class_constant(&self, owner: u32, error: &anyhow::Error) -> bool {
        self.classes.archive_key(owner).is_some()
            && error
                .downcast_ref::<LinkageFailure>()
                .is_some_and(|failure| failure.class == Builtin::NoClassDefFoundError)
    }

    pub(super) fn emit_class_constant(
        &mut self,
        owner: u32,
        index: u16,
        code: &mut Vec<W<'static>>,
    ) -> Result<Value> {
        let (kind, mirror) = self.class_mirror(owner);
        let Value::Ref(class) = kind else {
            unreachable!("invalid Class mirror type")
        };
        code.extend([
            W::Call(mirror),
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::I32Const(i32::from(index)),
        ]);
        self.resolve_class_constant(code)?;
        Ok(kind)
    }

    // The declaring mirror and its CONSTANT_Class index are on the stack.
    pub(super) fn resolve_class_constant(&mut self, code: &mut Vec<W<'static>>) -> Result<()> {
        let chars = self.classes.load("[C")?;
        let [access, cache] = self.class_resolution_checks();
        code.extend([
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::RefFunc(self.load_verification_class()),
            W::RefFunc(access),
            W::RefFunc(cache),
            W::Call(self.import(Import::ResolveClassConstant)),
        ]);
        Ok(())
    }

    pub(super) fn emit_symbolic_field(
        &mut self,
        owner: u32,
        index: u16,
        class_index: u16,
        field: &FieldRef,
        operation: dynamic_class::FieldOperation,
        current: &MethodRef,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let (_, mirror) = self.class_mirror(owner);
        let chars = self.classes.load("[C")?;
        let initializer = if operation.is_static() {
            CLASS_INITIALIZER
        } else {
            CONSTRUCTOR
        };
        let descriptor = self
            .classes
            .original_descriptor(&field.descriptor)
            .into_owned();
        if operation.write() {
            code.extend(narrow(&descriptor));
        }
        let access = self.request(Task::SymbolicField(operation, descriptor));
        self.request(Task::ThrowFieldLinkage);
        self.check_defined_member_access();
        code.push(W::Call(mirror));
        self.emit_class_constant(owner, class_index, code)?;
        code.extend([
            W::I32Const(i32::from(index)),
            W::I32Const(i32::from(current.name == initializer)),
            W::ArrayNewFixed {
                array_type_index: chars,
                array_size: 0,
            },
            W::Call(access),
        ]);
        Ok(())
    }

    pub(super) fn emit_symbolic_invocation(
        &mut self,
        owner: u32,
        index: u16,
        class_index: u16,
        descriptor: &str,
        kind: dynamic_class::InvocationKind,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let (_, mirror) = self.class_mirror(owner);
        let descriptor = self.classes.original_descriptor(descriptor).into_owned();
        let invoke = self.request(Task::SymbolicInvocation(kind, descriptor));
        code.push(W::Call(mirror));
        self.emit_class_constant(owner, class_index, code)?;
        code.extend([W::I32Const(i32::from(index)), W::Call(invoke)]);
        Ok(())
    }

    fn expand_member_class_names(&mut self) {
        if !self.indices.contains_key(&Task::MemberClassNames) {
            return;
        }
        for class in self.reflected_classes() {
            if self.member_class_names.contains_key(&class)
                || self.classes.defined_identity(class).is_some()
            {
                continue;
            }
            let Some(file) = self.classes.file(class) else {
                continue;
            };
            let literals = file
                .declared_member_classes
                .iter()
                .map(|(_, name)| concat::word(name, self))
                .collect();
            self.member_class_names.insert(class, literals);
        }
    }

    fn expand_sealed_subtype_names(&mut self) {
        if !self.indices.contains_key(&Task::SealedSubtypeAllowed) {
            return;
        }
        let pending: Vec<_> = (0..self.classes.count())
            .filter(|class| !self.sealed_subtype_names.contains_key(class))
            .filter_map(|class| {
                let file = self.classes.file(class)?;
                file.permitted_subclasses.as_ref()?;
                Some((class, file))
            })
            .collect();
        for (class, file) in pending {
            let names = file
                .permitted_subclasses
                .as_ref()
                .unwrap()
                .iter()
                .map(|name| concat::word(&name.replace('/', "."), self))
                .collect();
            self.sealed_subtype_names.insert(class, names);
        }
    }

    pub fn record_class_initiation(&mut self) -> u32 {
        self.request(Task::LoaderRecordInitiation)
    }

    fn class_new_instance(&mut self, caller: u32, receiver: Option<Hint>) -> Result<u32> {
        // Class.newInstance performs a declared no-arg constructor lookup.
        // Preserve the class literal or inferred set through this implicit call.
        let method = MethodRef {
            class: Builtin::Class.name().into(),
            name: "getDeclaredConstructor".into(),
            descriptor: "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;".into(),
        };
        let lookup = self
            .scoped_reflection_lookup(
                caller,
                Operation::Lookup {
                    kind: MemberKind::Constructor,
                    public: false,
                },
                &method,
                receiver,
                [None, None],
            )?
            .unwrap_or_else(|| self.no_arg_lookup(method));
        Ok(self.request(Task::ClassNewInstance(caller, lookup)))
    }

    pub fn enum_map_null(&mut self) -> u32 {
        self.request(Task::EnumMapNull)
    }

    pub fn primitive_mirror(&mut self, primitive: Primitive) -> (Value, u32) {
        let kind = Value::Ref(self.builtin_instance(Builtin::Class));
        (kind, self.request(Task::PrimitiveMirror(primitive)))
    }

    pub fn primitive_type_field(
        &mut self,
        field: &FieldRef,
        is_static: bool,
        write: bool,
    ) -> Result<Option<(Value, u32)>> {
        if field.name == "TYPE"
            && field.descriptor == "Ljava/lang/Class;"
            && let Some(primitive) = Primitive::by_wrapper(&field.class)
        {
            ensure!(
                is_static && !write,
                "{}.TYPE is a static final field",
                field.class
            );
            return Ok(Some(self.primitive_mirror(primitive)));
        }
        Ok(None)
    }

    pub fn wrapper_factory(&mut self, primitive: Primitive) -> u32 {
        self.builtin_instance(Builtin::Wrapper(primitive));
        self.request(Task::Method(MethodRef {
            class: primitive.wrapper().into(),
            name: "valueOf".into(),
            descriptor: primitive.factory_descriptor(),
        }))
    }

    pub fn string_equals(&mut self) -> u32 {
        self.request(Task::Method(MethodRef {
            class: Builtin::String.name().into(),
            name: "equals".into(),
            descriptor: "(Ljava/lang/Object;)Z".into(),
        }))
    }

    pub(super) fn enable_reflection(&mut self) -> Result<()> {
        if self.reflection.layout.is_none() {
            self.reflection.layout = Some(reflection::Layout::new(self)?);
        }
        Ok(())
    }

    pub fn reflected_classes(&self) -> BTreeSet<u32> {
        let mut classes = BTreeSet::new();
        for task in &self.queue {
            if let Task::Mirror(owner) = *task {
                classes.extend(self.classes.ancestors(owner));
                classes.extend(self.classes.superinterfaces(owner));
            }
        }
        classes
    }

    pub fn reflected_declarations(&self, owner: u32, kind: MemberKind) -> Vec<(u16, MethodRef)> {
        if self.proxies.contains(owner) {
            return match kind {
                MemberKind::Method => self.proxies.declarations(owner, self),
                MemberKind::Constructor => vec![(
                    PUBLIC,
                    MethodRef {
                        class: self.classes.name(owner).into(),
                        name: CONSTRUCTOR.into(),
                        descriptor: "(Ljava/lang/reflect/InvocationHandler;)V".into(),
                    },
                )],
                MemberKind::Field => self.proxies.fields(owner, self),
            };
        }
        if let Some(lambda) = self.lambdas.get(&owner) {
            if kind != MemberKind::Method {
                return Vec::new();
            }
            return lambda.declarations(self.classes.name(owner), self.classes.target_release());
        }
        if let Some(methods) = self.classes.boot_loader_methods(owner) {
            return methods.iter().filter(|(_, method)| match kind {
                MemberKind::Constructor => method.name == CONSTRUCTOR,
                MemberKind::Method => !method.name.starts_with('<'),
                MemberKind::Field => false,
            }).cloned().collect();
        }
        if let Some(file) = self.classes.file(owner) {
            if kind == MemberKind::Field {
                return file
                    .fields
                    .iter()
                    .map(|field| {
                        (
                            field.access,
                            FieldRef {
                                class: file.name.clone(),
                                name: field.name.clone(),
                                descriptor: field.descriptor.clone(),
                            },
                        )
                    })
                    .collect();
            }
            return file
                .methods
                .iter()
                .filter(|method| {
                    if kind == MemberKind::Constructor {
                        method.name == CONSTRUCTOR
                    } else {
                        !method.name.starts_with('<')
                    }
                })
                .map(|method| {
                    (
                        method.access,
                        MethodRef {
                            class: file.name.clone(),
                            name: method.name.clone(),
                            descriptor: method.descriptor.clone(),
                        },
                    )
                })
                .collect();
        }
        self.classes
            .builtin(owner)
            .map_or_else(Vec::new, |builtin| {
                super::declarations::members(builtin, kind, self.classes.target_release())
            })
    }

    pub(super) fn proxy_executable_adapter(&mut self, id: u32, call: Call) -> u32 {
        self.request(Task::ProxyExecutableAdapter(id, call))
    }

    pub fn reflect_adapter(&mut self, id: u32, call: Call) -> u32 {
        self.request(Task::ReflectAdapter(id, call))
    }

    pub fn reflect_helper(&mut self, helper: reflection::InvokeHelper) -> u32 {
        self.request(Task::ReflectHelper(helper))
    }

    pub fn reflect_caller_adapter(&mut self, id: u32, caller: u32) -> u32 {
        self.request(Task::ReflectCallerAdapter(id, caller))
    }

    pub(super) fn reflect_caller_target(&mut self, member: &Member, caller: u32) -> Result<u32> {
        #[cfg(feature = "native-access")]
        if super::native_access::needs_caller(&member.reference) {
            return Ok(self.reflect_target(member));
        }
        Ok(if resource::lookup::is_caller_for_name(&member.reference) {
            self.request(Task::ReflectForName(self.classes.defining_class(caller)))
        } else if super::language::lookup::is_original(&member.reference) {
            self.request(Task::MethodHandlesLookup(
                self.classes.defining_class(caller),
            ))
        } else if proxy::defaults::is_call(&member.reference) {
            self.request(Task::InvokeProxyDefault(
                self.classes.defining_class(caller),
            ))
        } else if let Some(op) = super::language::module::operation(&member.reference) {
            self.request(Task::ModuleUpdate(op, self.classes.defining_class(caller)))
        } else if let Some(query) = super::language::package::caller_query(&member.reference) {
            self.caller_package_query(caller, query)
        } else if let Some(access) = member.scoped_resource {
            self.scoped_resource(access, caller)
        } else if member.reference.class == Builtin::ClassLoader.name()
            && resource::parallel::is_registration(&member.reference)
        {
            self.loader_register_parallel(caller)
        } else if let Some(mode) = member.access_override() {
            self.request(Task::ReflectOverride(caller, mode))
        } else if let Some(call) = member.reflective_call() {
            self.reflect_call(caller, call)?
        } else if let Some(kind) = concurrent::field_updater::Kind::factory(&member.reference) {
            let caller = self.classes.defining_class(caller);
            self.field_updater_factory(kind, caller, None, None)?
        } else {
            self.class_new_instance(caller, None)?
        })
    }

    pub fn reflect_target(&mut self, member: &Member) -> u32 {
        let method = member.reference.clone();
        if self.proxies.contains(member.owner) {
            if member.access & PRIVATE != 0 && method.name == "writeReplace"
                && self.proxies.lambda(member.owner).is_some_and(|shape| shape.serializable)
            {
                return self.request(Task::LambdaWriteReplace(member.owner));
            }
            if member.access & STATIC != 0 && proxy::is_lookup(&method) {
                return self.request(Task::ProxyClassLookup(member.owner));
            }
            if member.kind == MemberKind::Constructor {
                return self.request(Task::ProxyConstructor(member.owner));
            }
            if let Some((owner, declaration)) =
                self.proxies
                    .method(member.owner, &method.name, &method.descriptor, self)
            {
                return self.request(Task::ProxyInvoke(member.owner, owner, declaration));
            }
        }
        if let Some(index) = self
            .lambdas
            .get(&member.owner)
            .and_then(|lambda| lambda.method(&method))
        {
            return self.request(Task::LambdaInvoke(member.owner, index));
        }
        if member.kind == MemberKind::Constructor || member.access & (PRIVATE | STATIC) != 0 {
            self.request(Task::Method(method))
        } else {
            self.request(Task::Virtual(VirtualCall {
                receiver: member.owner,
                method,
                origin: if self.classes.target_release() >= 21 {
                    VirtualOrigin::Accessor
                } else {
                    VirtualOrigin::Bytecode
                },
            }))
        }
    }

    pub(super) fn proxy_method_exceptions(&mut self, member: &Member) -> Option<BTreeSet<u32>> {
        if self.proxies.contains(member.owner)
            && member.access & STATIC != 0
            && proxy::is_lookup(&member.reference)
        {
            return Some(BTreeSet::from([
                self.exception(Builtin::IllegalAccessException)
            ]));
        }
        let (owner, declaration) = self.proxies.method(
            member.owner,
            &member.reference.name,
            &member.reference.descriptor,
            self,
        )?;
        Some(proxy::checked_exceptions(
            member.owner,
            owner,
            &declaration,
            self,
        ))
    }

    pub fn reflect_allocate(&mut self, owner: u32) -> Result<()> {
        self.classes.allocate(owner)?;
        self.allocated.insert(owner);
        Ok(())
    }

    pub(super) fn is_proxy_class(&self, class: u32) -> bool {
        self.proxies.contains(class)
    }

    pub(super) fn proxy_field_getter(&mut self, member: &Member) -> Result<u32> {
        let class = member.owner;
        let index = member
            .reference
            .name
            .strip_prefix('m')
            .context("invalid proxy cache field")?
            .parse::<usize>()?;
        let target = self
            .proxies
            .cached_methods(class, self)
            .get(index)
            .context("missing proxy cache field")?;
        let (owner, method) = self
            .proxies
            .method(class, &target.name, &target.descriptor, self)
            .context("missing proxy cache method")?;
        self.proxy_method_object(class, owner, &method)
    }

    // Interface declarations are immutable within this linker. Cache by
    // class id (not name) so equal names in different loaders stay distinct.
    // Keep original positions, including non-public and static methods.
    pub(super) fn proxy_declarations(&self, owner: u32) -> ProxyDeclarations {
        if let Some(table) = self.proxy_declarations.borrow().get(&owner) {
            #[cfg(test)]
            size_profile::proxy_table(table.methods.len(), true);
            return Rc::clone(table);
        }
        let table = Rc::new(proxy::Declarations::new(
            self.reflected_declarations(owner, MemberKind::Method),
        ));
        if self.classes.is_interface(owner) || owner == OBJECT {
            #[cfg(test)]
            size_profile::proxy_table(table.methods.len(), false);
            self.proxy_declarations
                .borrow_mut()
                .insert(owner, Rc::clone(&table));
        }
        table
    }

    pub(super) fn proxy_method_object(
        &mut self,
        class: u32,
        owner: u32,
        reference: &MethodRef,
    ) -> Result<u32> {
        self.enable_reflection()?;
        let mut reflection = std::mem::take(&mut self.reflection);
        let member = reflection.force_method(owner, reference, self);
        self.reflection = reflection;
        let member = member?;
        Ok(self.request(Task::ProxyMethodObject(class, member)))
    }

    pub(super) fn register_proxy_interfaces<'a>(
        &mut self,
        interfaces: impl IntoIterator<Item = &'a str>,
    ) -> bool {
        let list: Option<Vec<_>> = interfaces
            .into_iter()
            .map(|name| self.classes.load(name).ok())
            .collect();
        if let Some(list) = list {
            self.proxies.register(list);
            true
        } else {
            false
        }
    }

    // A factory can pass its Class argument directly to the proxy
    // constructor. Hint the existing loader-aware factory without changing
    // the call or assuming other callers always pass the same interface.
    fn hint_proxy_factory(&mut self, method: &MethodSlot, argument: Option<Hint>) {
        // All EventHandler.create overloads build a singleton Class[] inside
        // the SDK. Literal-array detection cannot see it at the call site.
        // Register each possible listener separately, keeping the usual
        // loader checks and the dynamic fallback for other callers.
        if self.classes.builtin(method.owner)
            == Some(Builtin::Beans(super::beans::Class::EventHandler))
            && method.method.name == "create"
            && method.access & STATIC != 0
        {
            let Some(candidates) = argument.as_ref().and_then(|arg| self.class_candidates(arg))
            else {
                return;
            };
            let candidates = candidates.to_vec();
            for interface in candidates {
                if self.classes.is_interface(interface) {
                    self.proxies.register(vec![interface]);
                }
            }
            return;
        }
        let Some(Hint::ClassLiteral(interface)) = argument else {
            return;
        };
        if self.servlet.is_none()
            || !method.method.descriptor.starts_with("(Ljava/lang/Class;")
            || method.access & (STATIC | FINAL | PRIVATE) == 0
                && self.classes.access(method.owner) & FINAL == 0
            || self.classes.builtin(interface).is_none()
            || !self.classes.is_interface(interface)
        {
            return;
        }
        if let Some(file) = self.classes.file(method.owner)
            && lower::forwards_proxy_interface(&file, &method.method)
        {
            self.proxies.register(vec![interface]);
        }
    }

    pub(super) fn proxy_interfaces(&self, class: u32) -> &[u32] {
        self.proxies.interfaces(class)
    }

    pub(super) fn proxy_loaders(&self, interfaces: &[u32], base: u32) -> Vec<(u8, u32)> {
        let visible = |scope| {
            interfaces.iter().all(|&interface| {
                resource::loader_can_see(self.class_scope(Some(interface)).0, scope)
            })
        };
        let mut private = interfaces
            .iter()
            .copied()
            .filter(|&class| self.classes.reflected_modifiers(class) & PUBLIC == 0);
        if let Some(owner) = private.next() {
            let scope = self.class_scope(Some(owner)).0;
            let name = self.classes.name(owner);
            if !visible(scope)
                || private.any(|class| {
                    let other = self.classes.name(class);
                    package(other) != package(name)
                        || self.class_scope(Some(class)).0 != scope
                        || self.classes.archive_module(class) != self.classes.archive_module(owner)
                        || !self.classes.same_defining_loader(name, other)
                })
            {
                return Vec::new();
            }
            return vec![(scope, owner)];
        }
        let scope = [
            0,
            resource::PLATFORM,
            resource::SYSTEM,
            resource::APPLICATION,
        ]
        .into_iter()
        .find(|&scope| visible(scope))
        .expect("application loader can see linked interfaces");
        let owner = interfaces
            .iter()
            .copied()
            .find(|&class| self.class_scope(Some(class)).0 == scope);
        let mut loaders = vec![(scope, owner.unwrap_or(base))];
        let application = self.application_loader();
        if interfaces.len() > 1 {
            for scope in [resource::PLATFORM, resource::SYSTEM] {
                if scope != application
                    && (scope != resource::PLATFORM || self.classes.target_release() >= 9)
                    && visible(scope)
                    && loaders.iter().all(|(known, _)| *known != scope)
                {
                    loaders.push((scope, owner.unwrap_or(base)));
                }
            }
        }
        if application != scope
            && visible(application)
            && let Some(owner) = self.classes.java_types().find(|&class| {
                self.classes.component(class).is_none() && self.is_application_class(class)
            })
        {
            loaders.push((application, owner));
        }
        loaders
    }

    pub fn reflect_access(
        &mut self,
        from: u32,
        caller: super::classes::ReflectedType,
        member: &Member,
    ) -> reflection::Access {
        use reflection::Access;
        let (allowed, same_package) = self.classes.reflect_type_access(caller, member.owner);
        if !allowed {
            return Access::Denied;
        }
        match self.member_access_allowed(from, member.owner, member.access, Some(same_package)) {
            Ok(true) => {}
            Ok(false) => return Access::Denied,
            Err(failure) => return Access::NestFailure(self.nest_host_failure(failure)),
        }
        if member.access & (STATIC | PROTECTED) == PROTECTED && !same_package {
            return match member.kind {
                MemberKind::Constructor => Access::Denied,
                _ => Access::Receiver(from),
            };
        }
        Access::Allowed
    }

    pub fn nest_host_failure(&mut self, failure: NestHostFailure) -> u32 {
        self.request(Task::NestHostFailure(failure))
    }

    pub fn missing_class_cause(&mut self, owner: u32, symbol: &str, missing: &str) -> u32 {
        self.request(Task::MissingClassCause {
            legacy_symbol: (self.classes.target_release() <= 11).then(|| (owner, symbol.into())),
            missing: missing.into(),
        })
    }

    fn emit_missing_class_cause(&mut self, legacy: bool, missing: &str) -> Definition {
        let mut code = Vec::new();
        if legacy {
            // Older HotSpot versions save the error message after the first
            // failed resolution, but do not retain the loader's exception.
            let seen = self.global(Value::Int);
            code.extend([
                W::GlobalGet(seen),
                W::If(BlockType::Empty),
                W::RefNull(NULL_REF),
                W::Return,
                W::End,
                W::I32Const(1),
                W::GlobalSet(seen),
            ]);
        }
        let class = self.exception(Builtin::ClassNotFoundException);
        let name = concat::word(&missing.replace('/', "."), self);
        code.extend(exceptions::new_throwable(
            class,
            W::RefNull(NULL_REF),
            W::Call(name),
            true,
        ));
        code.push(W::End);
        Definition::Method(
            Signature {
                params: Vec::new(),
                result: Some(Value::Ref(class)),
            },
            Body::new([], code),
        )
    }

    fn emit_nest_host_failure(&mut self, failure: NestHostFailure) -> Definition {
        let seen = if let Some(&slot) = self.nest_failure_states.get(&failure.member) {
            slot
        } else {
            let slot = self.global(Value::Int);
            self.nest_failure_states
                .insert(failure.member.clone(), slot);
            slot
        };
        let not_found = self.exception(Builtin::ClassNotFoundException);
        let no_class = self.exception(Builtin::NoClassDefFoundError);
        let binary_name = concat::word(&failure.missing.replace('/', "."), self);
        let missing_name = concat::word(&failure.missing, self);
        let host_message = concat::word(&failure.to_string(), self);
        // HotSpot keeps the missing dependency in the member's constant pool.
        // A later resolution recreates the linkage error without the loader's cause.
        let mut code = vec![
            W::GlobalGet(seen),
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::I32Const(1),
            W::GlobalSet(seen),
        ];
        code.extend(exceptions::new_throwable(
            not_found,
            W::RefNull(NULL_REF),
            W::Call(binary_name),
            true,
        ));
        code.extend([W::End, W::LocalSet(0)]);
        for message in [missing_name, host_message] {
            code.extend(exceptions::new_throwable(
                no_class,
                W::LocalGet(0),
                W::Call(message),
                true,
            ));
            code.push(W::LocalSet(0));
        }
        code.extend([W::LocalGet(0), W::Throw(TAG), W::End]);
        Definition::Method(
            Signature {
                params: Vec::new(),
                result: None,
            },
            Body::new([PAYLOAD], code),
        )
    }

    fn loader_type(&self, scope: u8) -> Builtin {
        if scope == resource::APPLICATION && self.classes.separate_application_loader() {
            Builtin::BootClassLoader
        } else {
            Builtin::ArchiveClassLoader
        }
    }

    pub fn loader(&mut self, scope: u8) -> u32 {
        self.builtin_instance(self.loader_type(scope));
        self.request(Task::Loader(scope))
    }

    pub fn drain_task_scopes(&mut self) -> u32 {
        self.request(Task::DrainTaskScopes)
    }

    pub fn current_thread(&mut self) -> u32 {
        self.builtin_instance(Builtin::Thread);
        self.request(Task::CurrentThread)
    }

    pub(super) fn main_thread_group(&mut self) -> u32 {
        self.request(Task::ThreadGroupRoot(false))
    }

    pub(super) fn system_thread_group(&mut self) -> u32 {
        self.request(Task::ThreadGroupRoot(true))
    }

    pub(super) fn virtual_thread_group(&mut self) -> u32 {
        self.request(Task::VirtualThreadGroup)
    }

    pub(super) fn enable_agent_class_lookup(&mut self) {
        self.request(Task::AgentClassLookup);
    }

    pub fn resolve_class(&mut self) -> u32 {
        self.class_lookup = true;
        if self.classes.shared_builtin_state() && !self.classes.archive_linkage_enabled() {
            self.import(Import::ResolveArchiveClassName);
        }
        self.request(Task::ResolveClass)
    }

    pub(super) fn shallow_size(&mut self) -> u32 {
        self.request(Task::ShallowSize)
    }

    pub fn array_class(&mut self) -> u32 {
        self.request(Task::ArrayClass)
    }

    pub(super) fn shared_array_mirror_id(&mut self) -> Option<u32> {
        self.classes
            .shared_mirrors()
            .then(|| self.request(Task::SharedArrayMirrorId))
    }

    pub fn dynamic_arrays(&mut self) -> Result<DynamicArrays> {
        if let Some(arrays) = self.dynamic_arrays {
            return Ok(arrays);
        }
        for primitive in Primitive::VALUES {
            self.classes.load(&format!("[{}", primitive.descriptor()))?;
        }
        let arrays = DynamicArrays {
            heap: self.classes.define_dynamic_array()?,
            mirror: self.builtin_instance(Builtin::Class),
            read_class: self.import(Import::ReadArrayClass),
            register_class: self.import(Import::RegisterArrayClass),
            object_class: self.object_class_function(),
            assignable: self.class_assignable(),
        };
        self.dynamic_arrays = Some(arrays);
        Ok(arrays)
    }

    pub fn bootstrap_domain(&mut self) -> u32 {
        self.request(Task::ProtectionDomain(0, None, None))
    }

    pub fn should_initialize_mirror(&mut self) -> u32 {
        self.request(Task::ShouldInitializeMirror)
    }

    pub fn initialize_mirror(&mut self) -> u32 {
        self.request(Task::InitializeMirror)
    }

    pub(super) fn initialize_defined_class(&mut self) -> u32 {
        self.request(Task::InitializeDefinedClass)
    }

    pub(super) fn enable_class_data_element_reader(&mut self) {
        self.request(Task::ReadClassDataElement);
    }

    pub(super) fn check_class_preparation(&mut self) -> u32 {
        self.request(Task::CheckClassPreparation)
    }

    fn for_name(&mut self, caller: u32) -> u32 {
        self.request(Task::ForName(self.caller_loader_scope(caller)))
    }

    // Class sets hold class IDs and string sets hold literal function IDs.
    // Neither needs a runtime dispatch function merely to record a merge.
    pub(super) fn lookup_parameter_hint(&mut self, descriptor: String) -> Hint {
        let id = self.lookup_parameters.len() as u32;
        self.lookup_parameters.push(descriptor);
        Hint::LookupParameters(id)
    }

    fn store_hint_set(&mut self, values: Vec<u32>) -> u32 {
        let id = self.hint_sets.len() as u32;
        self.hint_sets.push(values);
        id
    }

    pub(super) fn merge_hint(&mut self, left: Hint, right: Hint) -> Option<Hint> {
        use Hint::*;
        if left == right {
            return Some(left);
        }
        let mut values = Vec::new();
        let mut classes = None;
        for hint in [left, right] {
            let class = match hint {
                ClassLiteral(_) | ClassByName(_) | ClassSet(_) => true,
                StringLiteral(_) | StringSet(_) => false,
                _ => return None,
            };
            if classes.replace(class).is_some_and(|old| old != class) {
                return None;
            }
            match hint {
                ClassLiteral(id) | ClassByName(id) | StringLiteral(id) => values.push(id),
                ClassSet(id) | StringSet(id) => {
                    values.extend_from_slice(&self.hint_sets[id as usize])
                }
                _ => unreachable!(),
            }
        }
        values.sort_unstable();
        values.dedup();
        // Bound compile-time work for large switches. A lost hint simply
        // selects the unrestricted lookup.
        if values.len() > 64 {
            return None;
        }
        for hint in [left, right] {
            if let ClassSet(id) | StringSet(id) = hint
                && self.hint_sets[id as usize] == values
            {
                return Some(hint);
            }
        }
        let id = self.store_hint_set(values);
        Some(if classes? {
            ClassSet(id)
        } else {
            StringSet(id)
        })
    }

    pub(super) fn class_name_hint(&mut self, receiver: Option<Hint>) -> Option<Hint> {
        let candidates = self.class_candidates(&receiver?)?.to_vec();
        let mut names = Vec::with_capacity(candidates.len());
        for class in candidates {
            if self.classes.defining_class(class) != class
                || self.classes.defined_identity(class).is_some()
            {
                return None;
            }
            let name: Vec<u16> = self.classes.binary_name(class).encode_utf16().collect();
            names.push(self.string_literal(&name).1);
        }
        names.sort_unstable();
        names.dedup();
        match names.as_slice() {
            [] => None,
            [literal] => Some(Hint::StringLiteral(*literal)),
            _ => Some(Hint::StringSet(self.store_hint_set(names))),
        }
    }

    fn for_name_with_hint(&mut self, caller: u32, hint: Option<Hint>) -> Option<u32> {
        let scope = self.caller_loader_scope(caller);
        let literals = match hint? {
            Hint::StringLiteral(literal) => {
                let task = match self.for_name_candidate(scope, literal)? {
                    ForNameCandidate::Linked(class) => Task::ForNameLiteral(scope, class),
                    ForNameCandidate::Absent => Task::ForNameAbsent(scope),
                };
                return Some(self.request(task));
            }
            Hint::StringSet(set) => self.hint_sets[set as usize].clone(),
            _ => return None,
        };
        let mut classes = Vec::with_capacity(literals.len());
        let mut has_absent = false;
        for literal in literals {
            match self.for_name_candidate(scope, literal)? {
                ForNameCandidate::Linked(class) => classes.push(class),
                ForNameCandidate::Absent => has_absent = true,
            }
        }
        if classes.is_empty() {
            return Some(self.request(Task::ForNameAbsent(scope)));
        }
        classes.sort_unstable();
        classes.dedup();
        Some(self.request(Task::ForNameSet {
            scope,
            classes,
            has_absent,
        }))
    }

    fn for_name_candidate(&mut self, scope: u8, literal: u32) -> Option<ForNameCandidate> {
        let Task::Literal(units) = &self.queue[literal as usize] else {
            return None;
        };
        if !archive_runtime::valid_binary_class_name(units) {
            return None;
        }
        let name = String::from_utf16(units).ok()?.replace('.', "/");
        // An alias names a different binary mirror. The general lookup path
        // normalizes it before checking the loader's initiating-class table.
        if self.classes.servlet_namespace_remapped()
            && (crate::java::classfile::jakarta_suffix(&name, '/').is_some()
                || self
                    .classes
                    .jakarta_aliases
                    .as_ref()
                    .is_some_and(|a| a.contains_key(&name)))
        {
            return None;
        }
        if name.starts_with("unjw/internal/") {
            return None;
        }
        let class = match self.classes.load(&name) {
            Ok(class) => class,
            Err(error) => {
                let failure = error.downcast_ref::<LinkageFailure>()?;
                return (failure.class == Builtin::NoClassDefFoundError
                    && failure.message.as_deref() == Some(name.as_str()))
                .then_some(ForNameCandidate::Absent);
            }
        };
        if self.classes.defining_class(class) != class
            || self.classes.name(class) != name
            || (self.classes.file(class).is_none() && self.classes.builtin(class).is_none())
            || !self.classes.system_type_available(class)
        {
            return None;
        }
        if !resource::loader_can_see(self.class_scope(Some(class)).0, scope) {
            return None;
        }
        Some(ForNameCandidate::Linked(class))
    }

    fn caller_loader_scope(&self, caller: u32) -> u8 {
        self.class_scope(Some(self.classes.defining_class(caller)))
            .0
    }

    pub fn application_loader(&self) -> u8 {
        if self.classes.separate_application_loader() {
            resource::APPLICATION
        } else {
            resource::SYSTEM
        }
    }

    fn is_application_class(&self, class: u32) -> bool {
        self.classes.file(class).is_some()
            || self.classes.launcher_class(self.classes.name(class))
            || self
                .classes
                .builtin(class)
                .is_some_and(|ty| {
                    // Optional OpenTelemetry types have already won resolution
                    // here. Keep them out of java.base without adding them to
                    // the unconditional platform class catalogue.
                    super::declarations::application_class(ty)
                        || ty.name().starts_with("io/opentelemetry/")
                })
    }

    pub(super) fn class_scope(&self, element: Option<u32>) -> (u8, Option<NamedModule>) {
        if let Some(class) = element.filter(|&class| self.is_application_class(class)) {
            let owner = self.classes.defining_class(class);
            if self.classes.extension_class(self.classes.name(owner)) {
                return (resource::PLATFORM, None);
            }
            if self.classes.launcher_class(self.classes.name(owner)) {
                return (resource::SYSTEM, None);
            }
            return (self.application_loader(), None);
        }
        let release = self.classes.target_release();
        if release < 9 {
            return (0, None);
        }
        let module = element
            .and_then(|class| platform::module_of(release, package(self.classes.name(class))))
            .unwrap_or(NamedModule::BASE);
        (module.loader, Some(module))
    }

    fn module_for_mirror(&mut self, scope: u8, module: Option<NamedModule>) -> Vec<W<'static>> {
        if self.classes.target_release() < 9 {
            return vec![W::RefNull(NULL_REF)];
        }
        if let Some(module) = module {
            return vec![W::Call(self.request(Task::NamedModule(module)))];
        }
        let loader = self.loader(scope);
        let module = self.request(Task::Method(MethodRef {
            class: Builtin::ClassLoader.name().into(),
            name: "getUnnamedModule".into(),
            descriptor: "()Ljava/lang/Module;".into(),
        }));
        vec![W::Call(loader), W::Call(module)]
    }

    pub fn module_graph(&mut self, view: super::language::layer::View, boot: bool) -> u32 {
        self.request(Task::ModuleGraph(view, boot))
    }

    pub fn module_graph_lookup(&mut self, view: super::language::layer::View) -> u32 {
        self.request(Task::ModuleGraphLookup(view))
    }

    pub fn resolved_module(&mut self, name: &str) -> u32 {
        self.request(Task::ResolvedModule(name.to_owned()))
    }

    pub fn module_metadata(&mut self, kind: super::language::module_metadata::Kind) -> u32 {
        self.request(Task::ModuleMetadataLookup(kind))
    }

    pub fn module_metadata_for(
        &mut self,
        kind: super::language::module_metadata::Kind,
        name: &str,
    ) -> u32 {
        self.request(Task::ModuleMetadata(kind, name.to_owned()))
    }

    pub fn boot_module(&mut self, name: &str) -> u32 {
        let task = if let Some(module) = platform::module_named(self.classes.target_release(), name)
        {
            Task::NamedModule(module)
        } else {
            let (&unit, _) = self
                .classes
                .archive_modules()
                .iter()
                .find(|(_, module)| module.name == name)
                .expect("resolved archive module");
            Task::ArchiveModule(unit)
        };
        self.request(task)
    }

    fn module_definition(&mut self, name: &str, loader: W<'static>) -> Definition {
        let builtin = Builtin::Language(super::language::Class::Module);
        let id = self.classes.module_id(name);
        let fields = [W::Call(concat::word(name, self)), loader, W::I32Const(id)]
            .into_iter()
            .chain(std::iter::repeat_n(W::RefNull(NULL_REF), 5))
            .chain([W::I32Const(0)]);
        if !self.classes.shared_builtin_state() {
            return self.singleton(builtin, fields);
        }
        let class = self.builtin_instance(builtin);
        let kind = Value::Ref(class);
        let global = self.global(kind);
        let descriptor = self.request(Task::ModuleDescriptorWithPackages(name.to_owned()));
        let registration = [
            W::GlobalGet(global),
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::RefFunc(descriptor),
            W::Call(self.import(Import::RegisterOriginModuleDescriptor)),
        ];
        Definition::Method(
            Signature {
                params: Vec::new(),
                result: Some(kind),
            },
            resource::registered_singleton(class, global, fields, registration),
        )
    }

    fn protection_domain(&mut self, class: u32) -> Result<u32> {
        let owner = self.classes.defining_class(class);
        let (scope, module) = self.class_scope(Some(owner));
        if self.classes.component(class).is_some() || scope == 0 {
            return Ok(self.request(Task::ProtectionDomain(0, None, None)));
        }
        let location = if let Some(module) = module {
            Some(format!("jrt:/{}", module.name))
        } else {
            self.classes
                .archive_unit(owner)
                .map(|unit| self.classes.archive_location(unit))
        };
        let signers = self
            .classes
            .archive_signer_chains(owner)
            .map(super::security_domain::encode_signers)
            .transpose()?;
        Ok(self.request(Task::ProtectionDomain(scope, location, signers)))
    }

    fn mirror_definition(&mut self, class: u32) -> Result<Definition> {
        if let Some(identity) = self.classes.defined_identity(class) {
            let mirror = self.builtin_instance(Builtin::Class);
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(Value::Ref(mirror)),
                },
                Body::new(
                    [],
                    [
                        W::I32Const(identity.id),
                        W::Call(self.import(Import::ReadDefinedClassMirror)),
                        W::End,
                    ]
                    .into(),
                ),
            ));
        }
        if let Some(Component::Reference(component)) = self.classes.component(class)
            && self
                .classes
                .array_element_class(class)
                .is_some_and(|element| self.classes.defined_identity(element).is_some())
        {
            let (kind, component) = self.class_mirror(component);
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(kind),
                },
                Body::new(
                    [],
                    vec![W::Call(component), W::Call(self.array_class()), W::End],
                ),
            ));
        }
        let element = self
            .classes
            .array_element_class(class)
            .map(|element| self.classes.defining_class(element));
        let (scope, module) = self.class_scope(element);
        let scope = self.proxies.loader_scope(class).unwrap_or(scope);
        let runtime = match self.runtime_proxy {
            Some(RuntimeProxyState::Ready {
                class: proxy,
                loader,
                module,
            }) if proxy == class => Some((loader, module)),
            _ => None,
        };
        let package_name = if self.classes.is_linked_proxy(class) {
            package(self.classes.name(class)).replace('/', ".")
        } else {
            element.map_or("java.lang".to_owned(), |element| {
                package(self.classes.name(element)).replace('/', ".")
            })
        };
        let package_name = concat::word(&package_name, self);
        let mut prefix = W::RefNull(NULL_REF);
        if let Some(element) = element {
            let name = package(self.classes.name(element));
            if !name.is_empty() {
                let units: Vec<_> = name.encode_utf16().chain([u16::from(b'/')]).collect();
                prefix = W::Call(self.string_literal(&units).1);
            }
        }
        let name: Vec<_> = self.classes.binary_name(class).encode_utf16().collect();
        let name = self.string_literal(&name).1;
        let simple: Vec<_> = self.classes.simple_name(class).encode_utf16().collect();
        let simple = self.string_literal(&simple).1;
        let module = if let Some((_, module)) = runtime {
            vec![W::GlobalGet(module)]
        } else if let Some(unit) = element.and_then(|class| self.classes.archive_module(class)) {
            vec![W::Call(self.request(Task::ArchiveModule(unit)))]
        } else {
            self.module_for_mirror(scope, module)
        };
        let mut flags = self.classes.access(class);
        // Runtime classes and generated lambdas lack a backing classfile.
        // Proxy generators omit ACC_SUPER, unlike ordinary javac classes.
        if self.classes.file(class).is_none()
            && self.classes.component(class).is_none()
            && !self.classes.is_interface(class)
            && !self.classes.is_linked_proxy(class)
        {
            flags |= 0x0020; // ACC_SUPER
        }
        let modifiers = self.classes.reflected_modifiers(class);
        let record = self
            .classes
            .file(class)
            .is_some_and(|file| file.record_components().is_some());
        let kind = (i32::from(self.proxies.lambda(class).is_some()) * dynamic_class::LAMBDA_CLASS_KIND)
            | resource::parallel::builtin_kind(self.classes.builtin(class))
            | (i32::from(record) * resource::class_type::RECORD)
            | (i32::from(self.classes.is_sealed(class)) * resource::class_type::SEALED)
            | (i32::from(self.classes.is_linked_proxy(class)) * dynamic_class::PROXY_CLASS_KIND);
        let (nesting, enclosing) = resource::class_type::linked_enclosure(class, self);
        let component = match self.classes.component(class) {
            Some(Component::Reference(component)) => Some(self.class_mirror(component).1),
            Some(Component::Primitive(descriptor)) => {
                let component = Primitive::of(descriptor).expect("primitive array component");
                Some(self.primitive_mirror(component).1)
            }
            None => None,
        };
        let domain = self.protection_domain(class)?;
        let rank = self
            .classes
            .name(class)
            .bytes()
            .take_while(|&byte| byte == b'[')
            .count();
        let superclass = if self.classes.is_interface(class) {
            None
        } else {
            self.classes.parent(class)
        };
        let superclass = superclass
            .map(|parent| W::Call(self.class_mirror(parent).1))
            .unwrap_or(W::RefNull(NULL_REF));
        let register = self.hierarchy_packages(class);
        let fields = register
            .into_iter()
            .flat_map(|function| [W::Call(function), W::Drop])
            .chain([
                W::I32Const(i32::from(scope)),
                prefix,
                W::Call(name),
                W::I32Const(self.classes.mirror_id(class)),
            ])
            .chain(module)
            .chain([
                W::I32Const(i32::from(flags)),
                W::I32Const(kind | nesting),
                W::Call(domain),
                component.map_or(W::RefNull(NULL_REF), W::Call),
                W::RefNull(NULL_REF),
                W::I32Const(rank as i32),
                superclass,
                runtime.map_or(W::RefNull(NULL_REF), |(loader, _)| W::GlobalGet(loader)),
                W::Call(simple),
                W::Call(package_name),
                enclosing,
                W::RefNull(NULL_REF),
                W::I32Const(i32::from(modifiers)),
                W::RefNull(NULL_REF),
            ]);
        if let Some(component) = component {
            let mirror = self.builtin_instance(Builtin::Class);
            let heap = HeapType::Concrete(mirror);
            let cache = resource::lookup::ARRAY_CACHE;
            let mut code = vec![
                W::Call(component),
                W::LocalSet(0),
                W::LocalGet(0),
                W::RefCastNonNull(heap),
                W::StructGet {
                    struct_type_index: mirror,
                    field_index: cache,
                },
                W::LocalTee(1),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::RefCastNonNull(heap),
            ];
            code.extend(fields);
            code.extend([
                W::StructNew(mirror),
                W::LocalTee(1),
                W::StructSet {
                    struct_type_index: mirror,
                    field_index: cache,
                },
            ]);
            if let Some(registry) = self.agent_classes {
                registry.record(W::LocalGet(1), &mut code);
            }
            code.extend([W::End, W::LocalGet(1), W::End]);
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(Value::Ref(mirror)),
                },
                Body::new([PAYLOAD, PAYLOAD], code),
            ));
        }
        if let Some(key) = self.classes.archive_key(class) {
            self.initialize(class);
            let mirror = self.builtin_instance(Builtin::Class);
            let loader = self.builtin_instance(Builtin::ClassLoader);
            let loader_function = self.loader(scope);
            let chars = self.classes.load("[C")?;
            let string = self.runtime_string();
            let key = concat::word(&crate::wasm::dynamic_class::binding_member(&key), self);
            let array = self.classes.load("[Ljava/lang/Class;")?;
            let parents: Vec<_> = self
                .classes
                .parent(class)
                .into_iter()
                .chain(self.classes.interfaces(class).iter().copied())
                .filter(|&parent| self.classes.archive_key(parent).is_some())
                .collect();
            let global = self.global(Value::Ref(mirror));
            let mut registration = Vec::new();
            resource::enforce_class_initiation(
                W::Call(loader_function),
                W::GlobalGet(global),
                W::Call(name),
                Some(global),
                self,
                &mut registration,
            )?;
            registration.extend([
                W::GlobalGet(global),
                W::RefCastNonNull(HeapType::Concrete(mirror)),
                W::Call(loader_function),
                W::RefCastNonNull(HeapType::Concrete(loader)),
                W::Call(key),
                W::RefCastNonNull(HeapType::Concrete(string)),
                W::StructGet {
                    struct_type_index: string,
                    field_index: 0,
                },
                W::RefCastNonNull(HeapType::Concrete(chars)),
            ]);
            let parent_count = parents.len() as u32;
            registration.extend(
                parents
                    .into_iter()
                    .map(|parent| W::Call(self.class_mirror(parent).1)),
            );
            registration.extend([
                W::ArrayNewFixed {
                    array_type_index: array,
                    array_size: parent_count,
                },
                W::I32Const(i32::from(self.classes.target_release())),
                W::I32Const(i32::from(self.classes.preview_enabled())),
                W::I32Const(i32::from(self.classes.servlet_namespace_remapped())),
                W::Call(self.import(Import::RegisterArchiveClass)),
            ]);
            registration.extend(self.class_hierarchy_registration(class, mirror, global)?);
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(Value::Ref(mirror)),
                },
                self.registered_mirror(class, mirror, global, fields, registration),
            ));
        }
        if !self.discovery_image
            && self.classes.target_release() >= 11
            && let Some(file) = self.classes.file(class)
            && (file.nest_host.is_some() || !file.nest_members.is_empty())
        {
            let mirror = self.builtin_instance(Builtin::Class);
            let kind = Value::Ref(mirror);
            let global = self.global(kind);
            let mut registration = resource::class_type::nest::register(
                global,
                scope,
                file.nest_host.as_deref(),
                &file.nest_members,
                self,
            )?;
            if self.cross_image_classes() {
                registration.extend(self.class_hierarchy_registration(class, mirror, global)?);
            }
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(kind),
                },
                self.registered_mirror(class, mirror, global, fields, registration),
            ));
        }
        if self.cross_image_classes() {
            let mirror = self.builtin_instance(Builtin::Class);
            let kind = Value::Ref(mirror);
            let global = self.global(kind);
            let proxy = self.classes.shared_builtin_state() && self.classes.is_linked_proxy(class);
            let origin = if proxy {
                self.proxy_origin_global(class, kind)
            } else {
                global
            };
            let mut registration = Vec::new();
            if proxy {
                registration.extend([W::GlobalGet(global), W::GlobalSet(origin)]);
            }
            registration.extend(self.class_hierarchy_registration(class, mirror, origin)?);
            if self.classes.shared_builtin_state() {
                for (key, function) in self.synthetic_methods(class) {
                    registration.extend([
                        W::GlobalGet(origin),
                        W::RefCastNonNull(HeapType::Concrete(mirror)),
                        W::Call(concat::word(&key, self)),
                        W::RefFunc(function),
                        W::Call(self.import(Import::RegisterSyntheticMethod)),
                    ]);
                }
            }
            if proxy {
                if self.proxy_namespace.is_none() {
                    self.proxy_namespace = Some(self.global(Value::Int));
                }
                registration.extend([
                    W::GlobalGet(origin),
                    W::RefCastNonNull(HeapType::Concrete(mirror)),
                    if let Some((loader, _)) = runtime {
                        W::GlobalGet(loader)
                    } else if scope == 0 {
                        W::RefNull(NULL_REF)
                    } else {
                        W::Call(self.loader(scope))
                    },
                    W::I32Const(class as i32),
                    W::Call(self.import(if self.proxies.lambda(class).is_some() {
                        Import::InternLambdaProxyClass
                    } else {
                        Import::InternProxyClass
                    })),
                    W::GlobalSet(global),
                ]);
                // Runtime lambdas belong to their lookup class's module.
                // ConfigureProxyModule would replace it with jdk.proxyN.
                if self.proxies.lambda(class).is_none()
                    && self.classes.target_release() >= 9
                    && self.classes.access(class) & crate::java::classfile::PUBLIC != 0
                {
                    let interfaces = self.proxy_interfaces(class).to_vec();
                    let types = proxy::signature_types(&interfaces, runtime.is_none(), self)?;
                    let array = self.classes.load("[Ljava/lang/Class;")?;
                    let base = self.boot_module("java.base");
                    let module =
                        self.builtin_instance(Builtin::Language(super::language::Class::Module));
                    let configure = self.import(Import::ConfigureProxyModule);
                    registration.extend([
                        W::GlobalGet(origin),
                        W::RefCastNonNull(HeapType::Concrete(mirror)),
                        W::GlobalGet(global),
                        W::RefCastNonNull(HeapType::Concrete(mirror)),
                    ]);
                    registration.extend(types.iter().map(|&ty| W::Call(self.class_mirror(ty).1)));
                    registration.extend([
                        W::ArrayNewFixed {
                            array_type_index: array,
                            array_size: types.len() as u32,
                        },
                        W::Call(base),
                        W::RefCastNonNull(HeapType::Concrete(module)),
                    ]);
                    let legacy = self.classes.target_release() <= 11;
                    if legacy {
                        registration.extend([
                            W::GlobalGet(global),
                            W::RefCastNonNull(HeapType::Concrete(mirror)),
                            W::StructGet {
                                struct_type_index: mirror,
                                field_index: resource::lookup::DEFINING_LOADER,
                            },
                            W::Call(self.request(Task::RuntimeProxyModule)),
                            W::RefCastNullable(HeapType::Concrete(module)),
                        ]);
                    } else {
                        registration.push(W::RefNull(HeapType::Concrete(module)));
                    }
                    registration.extend([W::I32Const(i32::from(legacy)), W::Call(configure)]);
                }
                self.enable_reflection()?;
                registration.extend([
                    W::GlobalGet(global),
                    W::RefCastNonNull(HeapType::Concrete(mirror)),
                    W::RefFunc(
                        self.request(Task::ProxyDeclaredExecutables(class, MemberKind::Method)),
                    ),
                    W::RefFunc(self.request(Task::ProxyDeclaredExecutables(
                        class,
                        MemberKind::Constructor,
                    ))),
                    W::Call(self.import(Import::RegisterProxyExecutables)),
                    W::GlobalGet(global),
                    W::RefCastNonNull(HeapType::Concrete(mirror)),
                    W::RefFunc(
                        self.request(Task::ProxyDeclaredExecutables(class, MemberKind::Field)),
                    ),
                    W::Call(self.import(Import::RegisterProxyFields)),
                ]);
            }
            if self.classes.shared_mirror_id(class).is_some() {
                registration.extend([
                    W::GlobalGet(global),
                    W::RefCastNonNull(HeapType::Concrete(mirror)),
                    W::Call(self.import(Import::InternBuiltinClass)),
                    W::GlobalSet(global),
                ]);
            }
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: Some(kind),
                },
                self.registered_mirror(class, mirror, global, fields, registration),
            ));
        }
        let mirror = self.builtin_instance(Builtin::Class);
        let kind = Value::Ref(mirror);
        let global = self.global(kind);
        Ok(Definition::Method(
            Signature {
                params: Vec::new(),
                result: Some(kind),
            },
            self.registered_mirror(class, mirror, global, fields, Vec::new()),
        ))
    }

    fn registered_mirror(
        &mut self,
        class: u32,
        mirror: u32,
        global: u32,
        fields: impl IntoIterator<Item = W<'static>>,
        mut registration: Vec<W<'static>>,
    ) -> Body {
        if let Some(registry) = self.agent_classes {
            // Loading an archive class resolves its direct supertypes using
            // its defining loader. A Boot parent may own the actual class.
            if self.classes.file(class).is_some() {
                let scope = self.caller_loader_scope(class);
                let parents: Vec<_> = self
                    .classes
                    .parent(class)
                    .into_iter()
                    .chain(self.classes.interfaces(class).iter().copied())
                    .collect();
                for parent in parents {
                    let function = self.class_mirror(parent).1;
                    if self.caller_loader_scope(parent) != scope && scope != 0 {
                        let name = self.classes.binary_name(parent);
                        registration.extend([
                            W::Call(self.loader(scope)),
                            W::Call(concat::word(&name, self)),
                            W::Call(function),
                            W::Call(self.record_class_initiation()),
                        ]);
                    } else {
                        registration.extend([W::Call(function), W::Drop]);
                    }
                }
            }
            if self.agent_searchable(class) {
                let name = self.classes.binary_name(class);
                let scope = self.caller_loader_scope(class);
                registration.extend([
                    W::Call(self.loader(scope)),
                    W::Call(concat::word(&name, self)),
                    W::GlobalGet(global),
                    W::Call(self.record_class_initiation()),
                ]);
            }
            registry.record(W::GlobalGet(global), &mut registration);
        }
        resource::registered_singleton(mirror, global, fields, registration)
    }

    fn synthetic_methods(&mut self, class: u32) -> BTreeMap<String, u32> {
        if let Some(proxy) = self.annotation_instances.proxy(class).cloned() {
            return proxy
                .dispatches()
                .map(|(name, descriptor, method)| {
                    let descriptor = self.classes.original_descriptor(&descriptor);
                    let key = format!("{name}{descriptor}");
                    (key, self.request(Task::AnnotationInvoke(class, method)))
                })
                .collect();
        }
        if self.proxies.contains(class) {
            self.optional_synthetic_dispatch = true;
            return self
                .proxies
                .declarations(class, self)
                .into_iter()
                .filter_map(|(_, signature)| {
                    let (owner, method) =
                        self.proxies
                            .method(class, &signature.name, &signature.descriptor, self)?;
                    let descriptor = self.classes.original_descriptor(&method.descriptor);
                    let key = format!("{}{descriptor}", method.name);
                    Some((key, self.request(Task::ProxyInvoke(class, owner, method))))
                })
                .collect();
        }
        let Some(lambda) = self.lambdas.get(&class) else {
            return BTreeMap::new();
        };
        self.optional_synthetic_dispatch = true;
        let methods = lambda.declarations(self.classes.name(class), self.classes.target_release());
        let mut functions = BTreeMap::new();
        for (index, (access, method)) in methods.into_iter().enumerate() {
            if access & PRIVATE != 0 {
                continue;
            }
            let descriptor = self.classes.original_descriptor(&method.descriptor);
            let key = format!("{}{descriptor}", method.name);
            functions.insert(key, self.request(Task::LambdaInvoke(class, index)));
        }

        // Discover the inherited signatures here. Selection in the entry
        // uses the whole hierarchy, including abstract redeclarations.
        for interface in self.classes.superinterfaces(class).clone() {
            for (access, method) in self.reflected_declarations(interface, MemberKind::Method) {
                if access & (PUBLIC | PRIVATE | STATIC) != PUBLIC {
                    continue;
                }
                let descriptor = self.classes.original_descriptor(&method.descriptor);
                let key = format!("{}{descriptor}", method.name);
                functions.entry(key).or_insert_with(|| {
                    self.request(Task::DispatchEntry(
                        class,
                        DispatchEntryKind::LambdaInherited,
                        method,
                    ))
                });
            }
        }
        functions
    }

    fn class_hierarchy_registration(
        &mut self,
        class: u32,
        mirror: u32,
        global: u32,
    ) -> Result<Vec<W<'static>>> {
        let interfaces = self.classes.interfaces(class).to_vec();
        let array = self.classes.load("[Ljava/lang/Class;")?;
        let mut code = vec![
            W::GlobalGet(global),
            W::RefCastNonNull(HeapType::Concrete(mirror)),
        ];
        code.extend(
            interfaces
                .iter()
                .map(|&interface| W::Call(self.class_mirror(interface).1)),
        );
        code.extend([
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: interfaces.len() as u32,
            },
            W::I32Const(if self.classes.builtin(class).is_none() {
                0
            } else if self.classes.portable_builtins() {
                3
            } else {
                1
            }),
            W::Call(self.import(Import::RegisterClassHierarchy)),
        ]);
        Ok(code)
    }

    // Runtime-defined classes execute in separate Wasm images within the
    // same Java runtime. Share only objects whose identity is independent
    // of the defining class loader and of the archive's module graph.
    fn shared_singleton(
        &mut self,
        name: &str,
        builtin: Builtin,
        fields: impl IntoIterator<Item = W<'static>>,
    ) -> Definition {
        let class = self.builtin_instance(builtin);
        let kind = Value::Ref(class);
        let global = self.builtin_global(name, kind);
        Definition::Method(
            Signature { params: Vec::new(), result: Some(kind) },
            resource::singleton(class, global, fields),
        )
    }

    fn singleton(
        &mut self,
        builtin: Builtin,
        fields: impl IntoIterator<Item = W<'static>>,
    ) -> Definition {
        let class = self.builtin_instance(builtin);
        let kind = Value::Ref(class);
        let global = self.global(kind);
        Definition::Method(
            Signature {
                params: Vec::new(),
                result: Some(kind),
            },
            resource::singleton(class, global, fields),
        )
    }

    fn expand_mirrors(&mut self) {
        if !self.object_class {
            return;
        }
        let classes: Vec<_> = self
            .allocated
            .iter()
            .copied()
            // A shared classifier can be queried for a nested value
            // allocated by another image. Always provide the Object fallback.
            .chain(self.classes.shared_builtin_state().then_some(OBJECT))
            .chain(
                self.classes
                    .java_types()
                    .filter(|&class| self.classes.component(class).is_some()),
            )
            .filter(|class| !self.mirrors.contains_key(class))
            .collect();
        for class in classes {
            let function = self.class_mirror(class).1;
            self.mirrors.insert(class, function);
        }
    }

    // A runtime proxy may live in a different image. A freshly linked
    // invoke() there cannot identify objects reachable only through fields
    // of the application handler (e.g. ClassGraph's anonymous Callable).
    fn expand_proxy_handlers(&mut self) -> Result<()> {
        let handler = self.classes.load_builtin(proxy::HANDLER);
        let method = MethodRef {
            class: proxy::HANDLER.name().into(),
            name: "invoke".into(),
            descriptor: proxy::INVOKE.into(),
        };
        let candidates: Vec<_> = self.allocated.iter().copied().filter(|&id| {
            !self.proxies.application_handlers.contains(&id)
                && self.classes.file(id).is_some()
                && self.classes.defined_identity(id).is_none()
                && self.classes.is_assignable(id, handler)
        }).collect();
        for id in candidates {
            self.proxies.application_handlers.insert(id);
            let Ok(selected) = self.select_virtual(id, handler, &method)? else {
                continue;
            };
            if selected.access & (PUBLIC | STATIC | ABSTRACT) != PUBLIC
                || self.classes.file(selected.owner).is_none()
            {
                continue;
            }
            let entry = self.request(Task::Method(selected.method));
            let classify = self.object_class_function();
            let mirror = self.class_mirror(id).1;
            let class = self.classes.load_builtin(Builtin::Class);
            let register = self.import(Import::RegisterHandleProxy);
            self.proxies.application_registration.extend([
                W::LocalGet(2),
                W::RefTestNonNull(HeapType::Concrete(id)),
                W::If(BlockType::Empty),
                W::LocalGet(2),
                W::Call(classify),
                W::Call(mirror),
                W::RefEq,
                W::If(BlockType::Empty),
                W::LocalGet(2),
                W::RefCastNonNull(HeapType::Concrete(id)),
                W::Call(mirror),
                W::RefCastNonNull(HeapType::Concrete(class)),
                W::RefFunc(entry),
                W::RefFunc(classify),
                W::Call(register),
                W::End,
                W::End,
            ]);
        }
        Ok(())
    }

    fn expand_proxies(&mut self) -> Result<()> {
        if !self.proxies.needed {
            return Ok(());
        }
        // Runtime images can create platform proxies on demand. Keep local
        // interfaces in the archive so their package and loader are available
        // even when the caller supplies a mutable array of Class objects.
        let runtime_factory = self.classes.shared_builtin_state();
        if runtime_factory && self.proxies.dynamic_interfaces {
            self.expand_proxy_handlers()?;
        }
        let candidates = if self.proxies.dynamic_interfaces {
            self.queue.as_slice()
        } else {
            &[]
        };
        let mut interfaces: Vec<_> = candidates
            .iter()
            .filter_map(|task| match *task {
                Task::Mirror(class)
                    if self.classes.is_interface(class)
                        && (!runtime_factory || self.classes.builtin(class).is_none())
                        && !self.classes.is_sealed(class) =>
                {
                    Some(class)
                }
                _ => None,
            })
            .collect();
        interfaces.sort_unstable();
        interfaces.dedup();
        // RMI collects remote interfaces from the complete superclass chain.
        // Keep the same order as the guest stub factory, including inherited
        // marker interfaces, without linking unrelated proxy combinations.
        if self
            .classes
            .loaded("unjw/internal/RmiLocalRef")
            .is_some_and(|id| self.allocated.contains(&id))
            && let Some(remote) = self.classes.loaded("java/rmi/Remote")
        {
            for &class in &self.allocated {
                if self.classes.file(class).is_none() || !self.classes.is_assignable(class, remote)
                {
                    continue;
                }
                let chain: Vec<_> = self.classes.ancestors(class).collect();
                let mut list = Vec::new();
                for owner in chain.into_iter().rev() {
                    for &itf in self.classes.interfaces(owner) {
                        if self.classes.is_assignable(itf, remote) && !list.contains(&itf) {
                            list.push(itf);
                        }
                    }
                }
                self.proxies.register(list);
            }
        }
        let mut proxies = std::mem::take(&mut self.proxies);
        let result = proxies.expand(&interfaces, self);
        self.proxies = proxies;
        result
    }

    fn expand_serialization(&mut self) {
        use resource::serialization::Target;

        if !self.indices.contains_key(&Task::SerializationLookup) {
            return;
        }
        let targets: Vec<_> = self
            .queue
            .iter()
            .filter_map(|task| match *task {
                Task::Mirror(class) => Some(Target::Linked(class)),
                Task::PrimitiveMirror(primitive) => Some(Target::Primitive(primitive)),
                _ => None,
            })
            .collect();
        for target in targets {
            self.serialization_factory(target);
        }
    }

    fn expand_object_graph(&mut self) {
        if !self
            .indices
            .contains_key(&Task::ObjectGraph(object_graph::Helper::Allocate))
        {
            return;
        }
        // A WAR can receive metadata written earlier in the deployment,
        // even when this entry point only reads object streams.
        if !self.cdi_managers.is_empty() {
            use super::cdi::Class::{BeanMetadata, SerializedBean, SerializedManager};
            self.classes.load_builtin(Builtin::Cdi(SerializedManager));
            if self
                .allocated
                .iter()
                .any(|&ty| self.classes.builtin(ty) == Some(Builtin::Cdi(BeanMetadata)))
            {
                self.classes.load_builtin(Builtin::Cdi(SerializedBean));
            }
        }
        // An input stream can contain lambdas even in a read-only application.
        self.classes.load_builtin(Builtin::Serialization(
            resource::serialization::Class::Lambda,
        ));
        let serializable = self.classes.load_builtin(Builtin::Serializable);
        let targets: Vec<_> = self
            .classes
            .java_types()
            .filter(|&class| self.classes.is_assignable(class, serializable))
            .filter(|&class| {
                !self.classes.is_interface(class)
                    && (self.classes.file(class).is_some()
                        || resource::serialization::platform::linked(class, self).is_some())
            })
            .collect();
        for class in targets {
            if self.classes.is_linked_proxy(class) {
                // Generated proxies are allocated by the loader-aware proxy factory.
                continue;
            }
            let name = self.classes.binary_name(class);
            let literal = concat::word(&name, self);
            self.request(Task::ObjectGraphFactory(class, literal));
            self.request(Task::ObjectGraphField(class, literal));
            if self
                .indices
                .contains_key(&Task::ObjectGraph(object_graph::Helper::ReadCallback))
                && resource::serialization::hooks::Callback::Read
                    .method(class, self)
                    .is_some()
            {
                self.request(Task::ObjectInputCallback(class));
            }
            self.expand_serialization_hook(
                resource::serialization::hooks::Kind::ReadResolve,
                class,
            );
            if self
                .indices
                .contains_key(&Task::ObjectGraph(object_graph::Helper::ConstructRecord))
                && self
                    .classes
                    .file(class)
                    .is_some_and(|file| file.record_components().is_some())
            {
                self.request(Task::ObjectGraphRecord(class));
            }
        }
        if self
            .indices
            .contains_key(&Task::ObjectGraph(object_graph::Helper::LinkedClass))
        {
            let components: Vec<_> = self.object_graph_linked_classes().collect();
            for class in components {
                let name = self.classes.binary_name(class);
                concat::word(&name, self);
                self.class_mirror(class);
            }
        }
    }

    fn object_graph_linked_classes(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.classes.count()).filter(|&class| {
            (self.classes.file(class).is_some() || self.classes.builtin(class).is_some())
                && self.classes.defining_class(class) == class
                && self.classes.system_type_available(class)
                // Only the browser stream reader can resolve the page's
                // serializable FontMetrics implementation. Class.forName
                // and ordinary class lookup still hide internal classes.
                && (!self.classes.name(class).starts_with("unjw/internal/")
                    || (self.browser.is_some()
                        && self.classes.builtin(class)
                            == Some(Builtin::Desktop(super::desktop::Class::BrowserFontMetrics))))
        })
    }

    fn expand_object_output(&mut self) {
        if !self
            .indices
            .contains_key(&Task::ObjectOutputGraph(output_graph::Helper::Object))
        {
            return;
        }
        let serializable = self.classes.load_builtin(Builtin::Serializable);
        let targets: Vec<_> = self
            .allocated
            .iter()
            .copied()
            .filter(|&class| self.classes.is_assignable(class, serializable))
            .collect();
        for class in targets {
            if self.classes.file(class).is_some()
                || self.classes.builtin(class)
                    == Some(Builtin::Collections(collections::Class::RandomWrapper))
                || resource::serialization::platform::linked(class, self).is_some()
            {
                self.request(Task::ObjectOutputFactory(class));
            }
            // A replacement may supply the entire wire representation for a
            // class with no direct object stream layout.
            self.expand_serialization_hook(
                resource::serialization::hooks::Kind::WriteReplace,
                class,
            );
        }
        let arrays: Vec<_> = self
            .classes
            .java_types()
            .filter(|&class| self.classes.component(class).is_some())
            .collect();
        for array in arrays {
            self.request(Task::ObjectOutputFactory(array));
        }
        let mirrors: Vec<_> = self
            .queue
            .iter()
            .filter_map(|task| match *task {
                Task::Mirror(class) => Some(resource::serialization::Target::Linked(class)),
                Task::PrimitiveMirror(primitive) => {
                    Some(resource::serialization::Target::Primitive(primitive))
                }
                _ => None,
            })
            .collect();
        for target in mirrors {
            if let resource::serialization::Target::Linked(class) = target
                && (self.classes.name(class).starts_with("unjw/internal/")
                    || !output_graph::supports_descriptor(class, self))
            {
                continue;
            }
            self.object_output_descriptor(target);
        }
    }

    fn expand_serialization_hook(
        &mut self,
        kind: resource::serialization::hooks::Kind,
        class: u32,
    ) {
        if self.indices.contains_key(&Task::SerializationHook(kind))
            && (kind.method(class, self).is_some()
                || (kind == resource::serialization::hooks::Kind::WriteReplace
                    && self
                        .lambdas
                        .get(&class)
                        .and_then(lambda::Lambda::replacement)
                        .is_some()))
        {
            self.request(Task::SerializationHookTarget(kind, class));
        }
    }

    fn expand_class_names(&mut self) -> Result<()> {
        if self.dynamic_arrays.is_some() {
            let targets: Vec<_> = self
                .queue
                .iter()
                .filter_map(|task| match task {
                    Task::Array(ArrayHelper::Test(class)) => Some(*class),
                    _ => None,
                })
                .filter(|class| !self.indices.contains_key(&Task::Mirror(*class)))
                .collect();
            for target in targets {
                self.class_mirror(target);
            }
        }
        if self.indices.contains_key(&Task::ArrayClass) {
            let arrays: Vec<_> = self
                .classes
                .java_types()
                .filter(|&class| self.classes.component(class).is_some())
                .filter(|&class| !self.indices.contains_key(&Task::Mirror(class)))
                .collect();
            for class in arrays {
                self.class_mirror(class);
            }
        }
        self.expand_named_classes();
        // A runtime proxy is compiled in a separate image. Its signature
        // mirrors must also be resolvable through the defining image's
        // loader, including types only mentioned by built-in interfaces.
        if self.application_image && self.indices.contains_key(&Task::RuntimeProxyVisible) {
            let interfaces: Vec<_> = self.class_names.keys().copied()
                .filter(|&id| self.classes.builtin(id).is_some() && self.classes.is_interface(id))
                .filter(|id| !self.proxy_signature_interfaces.contains(id))
                .collect();
            self.proxy_signature_interfaces.extend(&interfaces);
            if !interfaces.is_empty() {
                proxy::load_builtin_signatures(&interfaces, self);
                self.expand_named_classes();
            }
        }
        if self.indices.contains_key(&Task::InitializeMirror) {
            let classes: Vec<_> = self
                .class_names
                .keys()
                .copied()
                .filter(|class| !self.mirror_initializers.contains_key(class))
                .collect();
            for class in classes {
                let initialize = self.initialize(class);
                self.mirror_initializers.insert(class, initialize);
            }
        }
        Ok(())
    }

    fn expand_named_classes(&mut self) {
        if !self.class_lookup {
            return;
        }
        if !self.classpath_scanned {
            self.classpath_scanned = true;
            let application = self.application_loader();
            let names = match self.classes.native_classes() {
                Some(roots) => roots.to_vec(),
                None => self.classes.classpath_class_names(),
            };
            for name in names {
                if let Err(error) = self.classes.load(&name) {
                    let scope = if self.classes.extension_class(&name) {
                        resource::PLATFORM
                    } else if self.classes.launcher_class(&name) {
                        resource::SYSTEM
                    } else {
                        application
                    };
                    let dependency = error
                        .downcast_ref::<LinkageFailure>()
                        .filter(|failure| {
                            failure.class == Builtin::NoClassDefFoundError
                                || failure.definitions.direct.is_some()
                        })
                        .and_then(|failure| {
                            Some((failure.message.as_deref()?, failure.definitions))
                        })
                        .filter(|(missing, trace)| trace.direct.is_some() || *missing != name);
                    let mirror = dependency.map(|(missing, mut depth)| {
                        // A regular JAR is defined by the system loader.
                        if application == resource::SYSTEM {
                            depth.system += depth.application;
                            depth.application = 0;
                        }
                        if scope == resource::SYSTEM && application != scope {
                            // Match the delegated lookup before the parent-only record.
                            let delegated = self.request(Task::ArchiveClassMissingDependency(
                                missing.into(),
                                depth,
                                application,
                            ));
                            let record =
                                self.class_name_record(&name, application, Some(delegated));
                            self.unlinked_class_names.push(record);
                        }
                        self.request(Task::ArchiveClassMissingDependency(
                            missing.into(),
                            depth,
                            scope,
                        ))
                    });
                    let record = self.class_name_record(&name, scope, mirror);
                    self.unlinked_class_names.push(record);
                }
            }
        }
        let classes: Vec<_> = (0..self.classes.count())
            .filter(|&class| {
                !self.class_names.contains_key(&class)
                    && self.classes.component(class).is_none()
                    && (self.classes.file(class).is_some() || self.classes.builtin(class).is_some())
                    && self.classes.system_type_available(class)
                    && !self.classes.name(class).starts_with("unjw/internal/")
            })
            .collect();
        for class in classes {
            let name = self.classes.name(class).to_owned();
            let mirror = self.lookup_mirror(class).1;
            let scope = self.class_scope(Some(class)).0;
            let record = self.class_name_record(&name, scope, Some(mirror));
            self.class_names.insert(class, record);
        }
    }

    fn class_name_record(&mut self, name: &str, scope: u8, mirror: Option<u32>) -> ClassName {
        let name: Vec<_> = name.replace('/', ".").encode_utf16().collect();
        let hash = name.iter().fold(0u32, |hash, &unit| {
            hash.wrapping_mul(31).wrapping_add(u32::from(unit))
        });
        let literal = self.string_literal(&name).1;
        ClassName {
            hash,
            literal,
            scope,
            mirror,
        }
    }

    fn initialize_mirror_body(&self) -> Body {
        let mirror = self
            .classes
            .loaded(Builtin::Class.name())
            .expect("class mirror type");
        let mut code = Vec::new();
        super::documents::field(mirror, reflection::CLASS_ID, 0, &mut code);
        code.push(W::LocalSet(1));
        if let Some(&initialize) = self.indices.get(&Task::InitializeDefinedClass) {
            code.extend([
                W::LocalGet(1),
                W::I32Const(dynamic_class::CLASS_ID_BASE),
                W::I32GeS,
                W::LocalGet(1),
                W::I32Const(i32::MAX),
                W::I32Ne,
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Call(initialize),
                W::Return,
                W::End,
            ]);
        }
        for (&class, &initialize) in &self.mirror_initializers {
            code.extend([
                W::LocalGet(1),
                W::I32Const(class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::Call(initialize),
                W::Return,
                W::End,
            ]);
        }
        code.push(W::End);
        Body::new([ValType::I32], code)
    }

    fn array_mirrors(&self) -> impl Iterator<Item = (Component, u32, Option<(i32, u32)>)> + '_ {
        self.classes.java_types().filter_map(|class| {
            if self
                .classes
                .array_element_class(class)
                .is_some_and(|leaf| self.classes.defined_identity(leaf).is_some())
            {
                return None;
            }
            let component = self.classes.component(class)?;
            let mirror = match component {
                Component::Reference(class) => Some((
                    self.classes.mirror_id(class),
                    self.indices[&Task::Mirror(class)],
                )),
                Component::Primitive(_) => None,
            };
            Some((component, self.indices[&Task::Mirror(class)], mirror))
        })
    }

    fn expand_enum_lookup(&mut self) -> Result<()> {
        let Some(mut lookup) = self.enum_lookup.take() else {
            return Ok(());
        };
        for class in 0..self.classes.count() {
            if self
                .classes
                .parent(class)
                .and_then(|id| self.classes.builtin(id))
                != Some(Builtin::Enum)
            {
                continue;
            }
            if let Some(declaring) = &mut lookup.declaring {
                declaring
                    .entry(class)
                    .or_insert_with(|| self.class_mirror(class).1);
            }
            if !lookup.inspect_constants
                || !self.indices.contains_key(&Task::Mirror(class))
                || lookup.classes.contains_key(&class)
            {
                continue;
            }
            let constants = if let Some(builtin) = self.classes.builtin(class)
                && let Some(names) = enums::constants(builtin, self.classes.target_release())
            {
                names
                    .iter()
                    .map(|&name| {
                        let field = self.object_constant(builtin, name).index;
                        let name = self
                            .string_literal(&name.encode_utf16().collect::<Vec<_>>())
                            .1;
                        (name, field)
                    })
                    .collect()
            } else if let Some(file) = self.classes.file(class)
                && file.access & ENUM != 0
            {
                let mut constants = Vec::new();
                for (index, field) in file.fields.iter().enumerate() {
                    if field.access & (ENUM | STATIC) != ENUM | STATIC
                        || field.descriptor != format!("L{};", file.name)
                    {
                        continue;
                    }
                    let reference = FieldRef {
                        class: file.name.clone(),
                        name: field.name.clone(),
                        descriptor: field.descriptor.clone(),
                    };
                    let storage = self.field_storage(class, &file, index, &reference)?;
                    let name = self
                        .string_literal(&field.name.encode_utf16().collect::<Vec<_>>())
                        .1;
                    constants.push((name, storage.index));
                }
                constants
            } else {
                continue;
            };
            let name = self.classes.name(class);
            let array = self.classes.load(&format!("[L{name};"))?;
            lookup.classes.insert(
                class,
                enums::EnumClass {
                    array,
                    initializer: self.initialize(class),
                    constants,
                },
            );
        }
        self.enum_lookup = Some(lookup);
        Ok(())
    }

    fn object_class_body(&self, mut code: Vec<W<'static>>) -> Body {
        let transferred = self
            .indices
            .get(&Task::Import(Import::ReadTransferredObjectClass));
        if let Some(&read) = transferred {
            code.extend([
                W::LocalGet(0),
                W::Call(read),
                W::LocalTee(1),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Return,
                W::End,
            ]);
        }
        if let Some(arrays) = self.dynamic_arrays {
            arrays.if_array(0, &mut code);
            arrays.read(0, &mut code);
            code.extend([W::Return, W::End]);
        }
        if let Some(read) = self
            .read_defined_object_class
            .filter(|_| transferred.is_none())
        {
            let structure = HeapType::Abstract {
                shared: false,
                ty: wasm_encoder::AbstractHeapType::Struct,
            };
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(structure),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::RefCastNonNull(structure),
                W::Call(read),
                W::LocalTee(1),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Return,
                W::End,
                W::End,
            ]);
        }
        for (&class, &mirror) in self.mirrors.iter().rev() {
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(HeapType::Concrete(class)),
                W::If(BlockType::Empty),
                W::Call(mirror),
                W::Return,
                W::End,
            ]);
        }
        code.extend([W::Unreachable, W::End]);
        let lookup = transferred.is_some() || self.read_defined_object_class.is_some();
        Body::new(lookup.then_some(PAYLOAD), code)
    }

    pub fn exception(&mut self, builtin: Builtin) -> u32 {
        self.uses_exceptions = true;
        let class = self.classes.load_builtin(builtin);
        self.allocated.insert(class);
        class
    }

    pub fn catch_type(&mut self, class: Option<&str>) -> Result<u32> {
        self.uses_exceptions = true;
        let throwable = self.classes.load_builtin(Builtin::Throwable);
        let class = class
            .map(|name| self.classes.load(name))
            .transpose()
            .map_err(|error| {
                if let Some(missing) = missing_catch_class(&error) {
                    lower::MissingVerificationClass(missing.to_owned()).into()
                } else {
                    error
                }
            })?
            .unwrap_or(throwable);
        ensure!(
            self.classes.is_subclass(class, throwable),
            "{} is not a Throwable",
            self.classes.name(class)
        );
        Ok(class)
    }

    pub fn allocate(&mut self, from: u32, class: &str) -> Result<u32> {
        let class = self.classes.load(class)?;
        self.check_class_access(from, class)?;
        ensure!(
            self.classes.access(class) & (ABSTRACT | INTERFACE) == 0,
            LinkageFailure::with_message(
                Builtin::InstantiationError,
                format_args!("{}", self.classes.binary_name(class)),
            )
        );
        self.classes.allocate(class)?;
        self.allocated.insert(class);
        Ok(class)
    }

    pub(super) fn new_object(&mut self, class: u32) -> W<'static> {
        if let Some(identity) = self.classes.defined_identity(class) {
            return W::Call(self.request(Task::AllocateDefinedObject(class, identity.id)));
        }
        if let Some((defined, id)) = self.defined_object
            && class == defined
        {
            W::Call(self.request(Task::AllocateDefinedObject(class, id)))
        } else {
            W::StructNewDefault(class)
        }
    }

    pub(super) fn allocate_resolved_object(&mut self) -> u32 {
        self.request(Task::AllocateResolvedObject)
    }

    pub(super) fn unsafe_allocate_page(&mut self, owners: &[u32]) -> u32 {
        self.request(Task::UnsafeAllocatePage(owners.into()))
    }

    pub(super) fn resolved_constructor(
        &mut self,
        owner: u32,
        index: u16,
        method: &MethodRef,
    ) -> u32 {
        self.request(Task::ResolvedConstructor(owner, index, method.clone()))
    }

    fn linked_array_allocator(&mut self, class: u32) -> Option<u32> {
        self.classes
            .array_element_class(class)
            .filter(|&leaf| self.classes.defined_identity(leaf).is_some())
            .map(|_| self.request(Task::AllocateLinkedArray(class)))
    }

    pub(super) fn new_array(&mut self, class: u32) -> W<'static> {
        self.linked_array_allocator(class)
            .map_or(W::ArrayNewDefault(class), W::Call)
    }

    pub fn cast_target(&mut self, from: u32, name: &str) -> Result<u32> {
        let class = self.classes.load(name)?;
        self.check_class_access(from, class)?;
        Ok(class)
    }

    pub fn signature(&mut self, descriptor: &str) -> Result<Signature> {
        if let Some(signature) = self.signatures.get(descriptor) {
            return Ok(signature.clone());
        }
        let signature =
            Signature::parse(descriptor, |class| self.classes.verification_type(class))?;
        // A descriptor may contain a nominal reference whose class has not
        // been loaded. Symbolic instructions still resolve their own targets.
        self.signatures
            .insert(descriptor.to_owned(), signature.clone());
        Ok(signature)
    }

    // A callback can receive objects allocated exclusively by the caller.
    // Retain virtual targets even when there is no local constructor call.
    fn retain_callback_receivers(&mut self, signature: &Signature) {
        for &param in &signature.params {
            self.retain_callback_receiver(param);
        }
    }

    pub(super) fn retain_callback_receiver(&mut self, value: Value) {
        if let Value::Ref(ty) = value
            && self.classes.builtin(ty).is_some()
            && self.classes.access(ty) & (ABSTRACT | INTERFACE) == 0
        {
            if self.classes.shared_mirrors() && ty != OBJECT {
                self.callback_receivers.insert(ty);
            }
            self.allocated.insert(ty);
        }
    }

    pub fn assignable(&self, actual: Value, expected: Value) -> bool {
        match (actual, expected) {
            (Value::Ref(actual), Value::Ref(expected)) => {
                self.classes.verification_assignable(actual, expected)
            }
            (Value::Null, Value::Ref(_)) => true,
            _ => actual == expected,
        }
    }

    pub fn validate_open_type_helper(&mut self) -> u32 {
        self.request(Task::ValidateOpenType)
    }

    pub fn management_data(&mut self, mapping: super::language::management::open_data::Mapping) -> u32 {
        self.request(Task::ManagementData(mapping))
    }

    pub fn from_open_value_helper(&mut self) -> u32 {
        self.request(Task::FromOpenValue)
    }

    pub fn deep_array_text(&mut self) -> u32 {
        self.request(Task::DeepArrayText)
    }

    pub fn array_helper(&mut self, operation: ArrayHelper) -> u32 {
        if let ArrayHelper::Multi {
            mut array,
            dimensions,
        } = operation
        {
            for dimension in 0..dimensions {
                self.linked_array_allocator(array);
                if dimension + 1 < dimensions {
                    let Some(Component::Reference(component)) = self.classes.component(array)
                    else {
                        break;
                    };
                    array = component;
                }
            }
        }
        self.request(Task::Array(operation))
    }

    pub(super) fn scratch_available(&mut self) -> u32 {
        self.request(Task::ScratchAvailable)
    }

    pub(super) fn single_threaded_scan(&mut self) -> u32 {
        self.request(Task::SingleThreadedScan)
    }

    pub(super) fn checked_long_remainder(&mut self) -> u32 {
        self.request(Task::CheckedLongRemainder)
    }

    pub(super) fn floating_remainder(&mut self, kind: Value) -> u32 {
        self.request(Task::FloatingRemainder(kind))
    }

    pub(super) fn decimal_overflow(&mut self, boundary: bool) -> u32 {
        self.request(Task::DecimalOverflow { boundary })
    }

    pub(super) fn throw_negative_array_size(&mut self) -> u32 {
        self.request(Task::ThrowNegativeArraySize)
    }

    pub(super) fn implicit_npe_factory(&mut self) -> Option<u32> {
        // Avoid adding a function for programs with only a few checks.
        self.implicit_npe_sites = self.implicit_npe_sites.saturating_add(1);
        (self.implicit_npe_sites > 8).then(|| self.request(Task::NewImplicitNpe))
    }

    pub fn char_buffer_helper(&mut self, operation: super::nio::char_buffer::Helper) -> u32 {
        self.request(Task::CharBuffer(operation))
    }

    pub fn fill_input_buffer(&mut self) -> u32 {
        self.request(Task::FillInputBuffer)
    }

    pub fn type_test(&mut self, expected: u32, code: &mut Vec<W<'static>>) {
        if expected == OBJECT {
            code.extend([W::RefIsNull, W::I32Eqz]);
        } else if self.cross_image_classes()
            || self.classes.is_interface(expected)
            || matches!(
                self.classes.component(expected),
                Some(Component::Reference(_))
            )
        {
            code.push(W::Call(self.array_helper(ArrayHelper::Test(expected))));
        } else {
            code.push(W::RefTestNonNull(HeapType::Concrete(expected)));
        }
    }

    pub fn checked_cast(&mut self, class: u32, temporary: u32, code: &mut Vec<W<'static>>) {
        self.checked_cast_impl(class, temporary, false, code);
    }

    pub fn bytecode_cast(&mut self, class: u32, temporary: u32, code: &mut Vec<W<'static>>) {
        self.checked_cast_impl(class, temporary, true, code);
    }

    pub fn cast_failure(&mut self, source: u32, target: W<'static>, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(source),
            target,
            W::Call(self.request(Task::CastDetail)),
            W::LocalSet(source),
        ]);
        exceptions::throw_new_with_message(
            self.exception(Builtin::ClassCastException),
            W::LocalGet(source),
            code,
        );
    }

    fn checked_cast_impl(
        &mut self,
        class: u32,
        temporary: u32,
        detailed: bool,
        code: &mut Vec<W<'static>>,
    ) {
        if class == OBJECT {
            return;
        }
        code.extend([
            W::LocalTee(temporary),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(temporary),
        ]);
        self.type_test(class, code);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        if detailed {
            let target = self.class_mirror(class).1;
            self.cast_failure(temporary, W::Call(target), code);
        } else {
            code.extend(exceptions::throw_new(
                self.exception(Builtin::ClassCastException),
            ));
        }
        code.extend([W::End, W::End, W::LocalGet(temporary)]);
    }

    pub fn call(&mut self, from: u32, target: &MethodRef, interface: bool) -> Result<u32> {
        self.call_with_hint(from, target, interface, None, None, false)
    }

    pub fn call_with_hint(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
        first_argument: Option<Hint>,
        second_argument: Option<Hint>,
        literal_proxy: bool,
    ) -> Result<u32> {
        self.call_with_proof(
            from,
            target,
            interface,
            [first_argument, second_argument],
            literal_proxy,
            (None, None),
        )
    }

    pub(super) fn call_with_proof(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
        [first_argument, second_argument]: [Option<Hint>; 2],
        literal_proxy: bool,
        (proof, reduction): (Option<lower::ArrayProof>, Option<lower::Reduction>),
    ) -> Result<u32> {
        ensure!(
            !target.name.starts_with('<'),
            "invokestatic cannot call {}",
            target.name
        );
        if !interface
            && target.class == "java/lang/System"
            && target.name == "arraycopy"
            && target.descriptor == "(Ljava/lang/Object;ILjava/lang/Object;II)V"
        {
            return Ok(self.request(Task::ArrayCopy));
        }
        // Java 8 invokestatic resolves the actual owner even if a replacement
        // library changed a class into an interface or vice versa.
        let class = if self.classes.target_release() == 8 {
            let class = self.classes.load(&target.class)?;
            self.check_class_access(from, class)?;
            class
        } else {
            self.method_owner(from, target, interface)?
        };
        let method = self.resolve_method(class, target, false)?;
        self.check_member_access(
            from,
            method.owner,
            method.access,
            &target.name,
            &target.descriptor,
        )?;
        ensure!(
            method.access & STATIC != 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("{}.{} is an instance method", target.class, target.name),
            )
        );
        self.hint_proxy_factory(&method, first_argument);
        if self.classes.builtin(method.owner) == Some(Builtin::Class) {
            if resource::lookup::is_caller_for_name(target) {
                return Ok(self
                    .for_name_with_hint(from, first_argument)
                    .unwrap_or_else(|| self.for_name(from)));
            }
            // A platform class mentioned only by name has no symbolic
            // class reference. Retain its mirror without initializing it or
            // bypassing the requested loader and module identity checks.
            if target.name == "forName" {
                let names = match target.descriptor.as_str() {
                    resource::lookup::MODULE_DESCRIPTOR => second_argument,
                    resource::lookup::LOADER_DESCRIPTOR => first_argument,
                    _ => None,
                };
                if let Some(names) = self.member_names(names) {
                    for name in names {
                        let units = name.encode_utf16().collect::<Vec<_>>();
                        if let Some((_, 0, leaf)) = archive_runtime::class_name_parts(&units)
                            && let Ok(binary) = String::from_utf16(leaf)
                        {
                            let internal = binary.replace('.', "/");
                            if Builtin::by_name(&internal).is_some() {
                                let _ = self.classes.load(&internal);
                            }
                        }
                    }
                }
            }
            if target.name == "forName"
                && target.descriptor == resource::lookup::LOADER_DESCRIPTOR
                && matches!(second_argument, Some(Hint::IntZero))
            {
                return Ok(self.request(Task::ForNameWithoutInitialization { public_call: true }));
            }
        }
        if self.classes.builtin(method.owner) == Some(Builtin::ClassLoader)
            && resource::parallel::is_registration(target)
        {
            return Ok(self.loader_register_parallel(from));
        }
        if let Some(query) = super::language::package::caller_query(&method.method) {
            return Ok(self.caller_package_query(from, query));
        }
        let caller = self.classes.defining_class(from);
        if self.classes.builtin(method.owner) == Some(Builtin::AccessibleObject)
            && method.method.name == "setAccessible"
            && method.method.descriptor == reflection::bulk::DESCRIPTOR
        {
            self.enable_reflection()?;
            return Ok(self.request(Task::ReflectOverride(caller, reflection::Override::Bulk)));
        }
        if proxy::defaults::is_call(&method.method) {
            return Ok(self.request(Task::InvokeProxyDefault(caller)));
        }
        if let Some(kind) = concurrent::field_updater::Kind::factory(&method.method) {
            // For reference updaters the field name is the third argument.
            let name = if kind.primitive().is_some() {
                second_argument
            } else {
                None
            };
            return self.field_updater_factory(kind, caller, first_argument, name);
        }
        if let Some(BuiltinMethod::Sql(super::sql::Method::Manager(
            super::sql::manager::Method::Drivers(operation),
        ))) = self
            .classes
            .builtin_method(method.owner, &target.name, &target.descriptor)
            && operation.caller_sensitive()
        {
            return Ok(self.request(Task::JdbcDriverManager(
                self.caller_loader_scope(caller),
                operation,
            )));
        }
        if super::language::lookup::is_original(&method.method) {
            return Ok(self.request(Task::MethodHandlesLookup(caller)));
        }
        if let Some(BuiltinMethod::Services(services::Method::Load(choice))) = self
            .classes
            .builtin_method(method.owner, &target.name, &target.descriptor)
            && self.classes.target_release() >= 9
            && self.classes.file(caller).is_some()
        {
            return Ok(self.request(Task::ServiceLoad(caller, choice)));
        }
        if let Some(BuiltinMethod::Collections(collections::Method::ResourceBundle(
            collections::resource_bundle::Method::Load(operation),
        ))) = self
            .classes
            .builtin_method(method.owner, &target.name, &target.descriptor)
        {
            let scope = match (
                self.classes.archive_module(from),
                self.class_scope(Some(from)).1,
            ) {
                (Some(unit), _) => bundles::Scope::Module {
                    target: unit,
                    caller: Some(unit),
                },
                (_, Some(module)) => bundles::Scope::Named(module),
                _ if self.classes.defined_identity(from).is_some() => bundles::Scope::Defined(from),
                _ => bundles::Scope::Archive,
            };
            return Ok(self.request(Task::BundleRequest(scope, operation)));
        }
        let check = self.member_constraint(from, method.owner, &target.descriptor);
        #[cfg(test)]
        let first_argument = first_argument
            .filter(|_| target.name != "ofPattern" || !super::measure_aot::BASELINE_PATTERNS.get());
        let function = self.request(
            if let Some(Hint::StringLiteral(literal)) = first_argument
                && target.name == "ofPattern"
                && let Some(BuiltinMethod::ZonedDateTime(
                    super::zoned_date_time::Class::Formatter,
                    super::zoned_date_time::Method::Pattern(with_locale),
                )) = self
                    .classes
                    .builtin_method(method.owner, &target.name, &target.descriptor)
                && let Some(id) = self
                    .literal_units(literal)
                    .and_then(archive_runtime::zoned_date_time::pattern::Plan::compile)
            {
                Task::DatePatternPreset(id, with_locale)
            } else if literal_proxy {
                Task::LiteralProxyClass(method.method)
            } else if let Some(proof) = proof
                && check.is_none()
                && method.method == *target
                && lower::needs_array_entry(target, proof, self)
            {
                // Request the ordinary entry only if another caller actually
                // needs it. Reflection and indirect calls still use Task::Method.
                Task::ArrayMethod(method.method, proof)
            } else if let Some(reduction) = reduction
                && check.is_none()
                && method.method == *target
            {
                Task::InternalMethod(method.method, reduction)
            } else {
                Task::Method(method.method)
            },
        );
        Ok(self.constrained_call(function, &target.descriptor, None, check))
    }

    pub fn construct(
        &mut self,
        from: u32,
        target: &MethodRef,
        class: u32,
        receiver: u32,
    ) -> Result<Option<u32>> {
        self.construct_with_literal(from, target, class, receiver, None)
    }

    fn literal_codec(&self, hint: Option<Hint>) -> Option<i32> {
        let Hint::StringLiteral(id) = hint? else {
            return None;
        };
        let Task::Literal(units) = &self.queue[id as usize] else {
            return None;
        };
        if units.len() > 32 || self.classes.declares_charset_provider() {
            return None;
        }
        let name = String::from_utf16(units).ok()?;
        archive_runtime::charsets::registry(self.classes.target_release()).encoding_kind(&name)
    }

    pub(super) fn construct_with_literal(
        &mut self,
        from: u32,
        target: &MethodRef,
        class: u32,
        receiver: u32,
        literal: Option<(Hint, &mut Vec<W<'static>>)>,
    ) -> Result<Option<u32>> {
        self.check_class_access(from, class)?;
        if class == OBJECT {
            ensure!(
                target.descriptor == "()V",
                "missing java.lang.Object constructor {}",
                target.descriptor
            );
            return Ok((receiver != OBJECT).then(|| self.request(Task::RegisterFinalizable)));
        }
        let method = self.resolve_method(class, target, true)?;
        self.check_member_access(from, class, method.access, CONSTRUCTOR, &target.descriptor)?;
        ensure!(
            method.access & STATIC == 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("constructor must be an instance method"),
            )
        );
        if method.access & PROTECTED != 0 && !self.same_package(from, class) {
            ensure!(
                self.classes.is_subclass(receiver, from),
                "incompatible protected constructor receiver"
            );
        }
        let check = self.member_constraint(from, method.owner, &target.descriptor);
        if check.is_none()
            && self.classes.builtin(method.owner) == Some(Builtin::String)
            && matches!(
                target.descriptor.as_str(),
                "([BLjava/lang/String;)V" | "([BIILjava/lang/String;)V"
            )
            && let Some((hint, code)) = literal
            && let Some(kind) = self.literal_codec(Some(hint))
        {
            // Keep evaluation of the name, sharing one body per constructor shape.
            code.extend([W::Drop, W::I32Const(kind)]);
            let range = target.descriptor.starts_with("([BI");
            return Ok(Some(self.request(Task::KnownStringDecoding { range })));
        }
        let function = self.request(Task::Method(method.method));
        Ok(Some(self.constrained_call(
            function,
            &target.descriptor,
            Some(class),
            check,
        )))
    }

    pub fn virtual_call(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
    ) -> Result<(u32, u32)> {
        self.virtual_call_with_hints(from, target, interface, None, [None; 3])
    }

    pub fn virtual_call_with_hints(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
        receiver_hint: Option<Hint>,
        [first_argument, second_argument, last_argument]: [Option<Hint>; 3],
    ) -> Result<(u32, u32)> {
        ensure!(
            !target.name.starts_with('<'),
            "virtual invocation cannot call {}",
            target.name
        );
        let symbolic = self.method_owner(from, target, interface)?;
        if self.classes.builtin(symbolic) == Some(super::language::method_handle::HANDLE)
            && matches!(target.name.as_str(), "invoke" | "invokeExact")
        {
            // Resolve before emitting the receiver null check. Returning a
            // linkage failure here lets the bytecode caller throw it at the
            // invoke instruction after evaluating the arguments.
            let site = self.method_type_constant(from, &target.descriptor)?;
            return Ok((
                self.request(Task::HandleInvoke(site, target.clone())),
                symbolic,
            ));
        }
        if self.classes.builtin(symbolic)
            == Some(Builtin::Language(super::language::Class::VarHandle))
            && super::language::var_handle::is_access(&target.name)
        {
            return Ok((
                self.request(Task::VarHandleAccess(target.clone())),
                symbolic,
            ));
        }
        if self.classes.component(symbolic).is_some()
            && target.name == "clone"
            && target.descriptor == "()Ljava/lang/Object;"
        {
            return Ok((self.array_helper(ArrayHelper::Clone), symbolic));
        }
        let method = self.resolve_method(symbolic, target, false)?;
        self.check_member_access(
            from,
            method.owner,
            method.access,
            &target.name,
            &target.descriptor,
        )?;
        ensure!(
            method.access & STATIC == 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("{}.{} is a static method", target.class, target.name),
            )
        );
        let receiver =
            self.protected_receiver(from, symbolic, method.owner, method.access, &target.name)?;
        self.hint_proxy_factory(&method, first_argument);
        // A dynamic initializer can publish descriptors through static fields
        // even when this image never calls their factories.
        if self.classes.shared_builtin_state() {
            // A foreign executor can receive these tasks without having
            // called any CompletableFuture factory in its own image.
            if target.class == "java/lang/Runnable" && target.name == "run" {
                use concurrent::Class::{AsyncRun, AsyncStage, AsyncSupply};
                for task in [AsyncRun, AsyncSupply, AsyncStage] {
                    let receiver = self.builtin_instance(Builtin::Concurrent(task));
                    self.callback_receivers.insert(receiver);
                }
            }
            // A loader-defined factory can return a pipeline to an image that
            // has never constructed one. Retain only the corresponding stream
            // family, including the views held by a concatenated source.
            use super::streams::Class as StreamClass;
            if let Some(Builtin::Streams(api)) = self.classes.builtin(symbolic) {
                use StreamClass::*;
                let receivers: &[_] = match api {
                    Base if matches!(target.name.as_str(), "isParallel" | "onClose" | "close") =>
                        &[Pipeline, IntPipeline, LongPipeline, DoublePipeline],
                    Stream => &[Pipeline, SpliteratorCursor, ReferenceSplit, ReferenceConcatSplit],
                    IntStream => &[IntPipeline, IntSplit, IntConcatSplit],
                    LongStream => &[LongPipeline, LongSplit, LongConcatSplit],
                    DoubleStream => &[DoublePipeline, DoubleSplit, DoubleConcatSplit],
                    _ => &[],
                };
                for &receiver in receivers {
                    self.builtin_instance(Builtin::Streams(receiver));
                }
            }
            // A stream terminal operation may run in a different image from
            // LocalDate.datesUntil, the only factory of this LongFunction.
            if target.class == "java/util/function/LongFunction" && target.name == "apply" {
                let mapper = self.builtin_instance(Builtin::Streams(super::streams::Class::DateMapper));
                self.callback_receivers.insert(mapper);
            }
            // A date-time or ZoneRules passed between images can carry a zone
            // whose factory only ran in the other image. ZoneId is abstract.
            // Retain both concrete targets for getId() and getRules().
            use super::zoned_date_time::Class::{ZoneId, ZoneOffset, ZoneRegion};
            if self.classes.builtin(symbolic) == Some(ZoneId.builtin()) {
                for zone in [ZoneRegion, ZoneOffset] {
                    let receiver = self.builtin_instance(zone.builtin());
                    self.callback_receivers.insert(receiver);
                }
            }
            use super::class_file::Class::{
                ClassDesc, ClassSymbol, ConstantDesc, MethodSymbol, MethodTypeDesc, OfField,
                OfMethod, TypeDescriptor,
            };
            if let Some(Builtin::ClassFileApi(api)) = self.classes.builtin(symbolic) {
                if matches!(api, ClassDesc | ConstantDesc | TypeDescriptor | OfField) {
                    self.builtin_instance(Builtin::ClassFileApi(ClassSymbol));
                }
                if matches!(
                    api,
                    MethodTypeDesc | ConstantDesc | TypeDescriptor | OfMethod
                ) {
                    self.builtin_instance(Builtin::ClassFileApi(MethodSymbol));
                }
            }
        }
        let builtin = self.classes.builtin(method.owner);
        if builtin == Some(Builtin::String)
            && target.name == "matches"
            && target.descriptor == "(Ljava/lang/String;)Z"
            && let Some(Hint::StringLiteral(id)) = first_argument
            && let Task::Literal(source) = &self.queue[id as usize]
        {
            if let Some(plan) = archive_runtime::regex::compact::compile(source) {
                return Ok((self.request(Task::CompactMatch(plan)), receiver));
            }
            #[cfg(test)]
            if super::measure_aot::BASELINE_PATTERNS.get() {
                return self.virtual_call(from, target, interface);
            }
            if self.regex_candidates.add(source, self.classes.target_release()) {
                // Keep a normal resolved target for stripped sections, cold
                // dynamic modules, unsupported syntax and budget misses.
                let (slow, _) = self.virtual_call(from, target, interface)?;
                return Ok((self.request(Task::DfaMatch(slow)), receiver));
            }
        }
        if builtin == Some(Builtin::String)
            && target.name == "getBytes"
            && target.descriptor == "(Ljava/lang/String;)[B"
            && let Some(kind) = self.literal_codec(first_argument)
        {
            return Ok((self.request(Task::KnownStringEncoding(kind)), receiver));
        }
        if builtin == Some(super::language::lookup::BUILTIN)
            && target.name == "bind"
            && target.descriptor == super::language::method_handle::binding::BIND
            && matches!(
                second_argument,
                Some(Hint::StringLiteral(_) | Hint::StringSet(_))
            )
        {
            let lookup = MethodRef {
                class: target.class.clone(),
                name: "findVirtual".into(),
                descriptor: super::language::method_handle::member::FIND.into(),
            };
            let (find, _) = self.virtual_call_with_hints(
                from,
                &lookup,
                false,
                receiver_hint,
                [None, second_argument, None],
            )?;
            return Ok((self.request(Task::HandleBind(find)), receiver));
        }
        if builtin == Some(super::language::lookup::BUILTIN)
            && target.name == "findSpecial"
            && target.descriptor == super::language::method_handle::special::FIND
        {
            return Ok((
                self.find_special(first_argument, second_argument, last_argument),
                receiver,
            ));
        }
        if builtin == Some(super::language::lookup::BUILTIN)
            && target.name == "findConstructor"
            && target.descriptor == super::language::method_handle::member::FIND_CONSTRUCTOR
            && matches!(
                first_argument,
                Some(Hint::ClassLiteral(_) | Hint::ClassByName(_) | Hint::ClassSet(_))
            )
        {
            let method = MethodRef {
                class: Builtin::Class.name().into(),
                name: "getDeclaredConstructor".into(),
                descriptor: super::language::method_handle::member::CONSTRUCTOR_LOOKUP.into(),
            };
            let (search, _) =
                self.virtual_call_with_hints(from, &method, false, first_argument, [None; 3])?;
            return Ok((self.request(Task::HandleFindConstructor(search)), receiver));
        }
        if builtin == Some(super::language::lookup::BUILTIN)
            && target.descriptor == super::language::method_handle::member::FIND
            && matches!(target.name.as_str(), "findStatic" | "findVirtual")
            && (matches!(
                first_argument,
                Some(Hint::ClassLiteral(_) | Hint::ClassByName(_) | Hint::ClassSet(_))
            ) || matches!(
                second_argument,
                Some(Hint::StringLiteral(_) | Hint::StringSet(_))
            ))
        {
            let mut search = |name: &str| {
                let method = MethodRef {
                    class: Builtin::Class.name().into(),
                    name: name.into(),
                    descriptor: super::language::method_handle::member::LOOKUP.into(),
                };
                self.virtual_call_with_hints(
                    from,
                    &method,
                    false,
                    first_argument,
                    [second_argument, None, None],
                )
                .map(|(function, _)| function)
            };
            let declared = search("getDeclaredMethod")?;
            let public = search("getMethod")?;
            // Keep invoker factories out of ordinary scoped method searches.
            let is_static = target.name == "findStatic";
            use super::language::{method_handle, var_handle};
            let owners = first_argument
                .as_ref()
                .and_then(|h| self.class_candidates(h));
            let may_target = |class| {
                !is_static
                    && owners.is_none_or(|ids| {
                        ids.iter()
                            .any(|&id| self.classes.builtin(id) == Some(class))
                    })
            };
            let names = self.member_names(second_argument);
            let search = method_handle::member::Search {
                declared,
                public,
                multiple_interfaces: !is_static
                    && owners.is_none_or(|ids| {
                        ids.iter()
                            .any(|&id| self.classes.superinterfaces(id).len() > 1)
                    }),
                array_clone: !is_static
                    && owners.is_none_or(|ids| {
                        ids.iter().any(|&id| self.classes.name(id).starts_with('['))
                    })
                    && names.as_ref().is_none_or(|n| n.contains("clone")),
                method_invoker: may_target(method_handle::HANDLE)
                    && names
                        .as_ref()
                        .is_none_or(|n| n.contains("invoke") || n.contains("invokeExact")),
                var_invoker: self.classes.target_release() >= 9
                    && may_target(var_handle::HANDLE)
                    && names.as_ref().is_none_or(|n| {
                        var_handle::modes::ACCESS
                            .iter()
                            .any(|(name, _, _)| n.contains(*name))
                    }),
            };
            let task = Task::HandleFind(is_static, search);
            return Ok((self.request(task), receiver));
        }
        if builtin == Some(super::language::lookup::BUILTIN) {
            use super::language::{
                method_handle::fields::FIND,
                var_handle::fields::{Access, FIND as VAR_FIND},
            };
            let field = match (target.name.as_str(), target.descriptor.as_str()) {
                ("findVarHandle", VAR_FIND) => Some((Access::Variable, false)),
                ("findStaticVarHandle", VAR_FIND) => Some((Access::Variable, true)),
                ("findGetter", FIND) => Some((Access::Getter, false)),
                ("findStaticGetter", FIND) => Some((Access::Getter, true)),
                ("findSetter", FIND) => Some((Access::Setter, false)),
                ("findStaticSetter", FIND) => Some((Access::Setter, true)),
                _ => None,
            };
            if let Some((access, is_static)) = field {
                let search = self.handle_field_search(first_argument, second_argument)?;
                return Ok((
                    self.request(Task::FieldHandleFind(access, is_static, search)),
                    receiver,
                ));
            }
        }
        if builtin == Some(Builtin::Language(super::language::Class::Module))
            && let Some(op) = super::language::module::operation(target)
        {
            let caller = self.classes.defining_class(from);
            return Ok((self.request(Task::ModuleUpdate(op, caller)), receiver));
        }
        if builtin.is_some()
            && self.classes.target_release() >= 9
            && let Some(access) = resource::module::Access::method(target)
        {
            return Ok((self.scoped_resource(access, from), receiver));
        }
        if builtin == Some(Builtin::Class)
            && target.name == "newInstance"
            && target.descriptor == "()Ljava/lang/Object;"
        {
            return Ok((self.class_new_instance(from, receiver_hint)?, receiver));
        }
        if builtin == Some(Builtin::ClassLoader)
            && target.name == "loadClass"
            && self.classes.native_classes().is_none()
        {
            // Link the full name table for calls in the application. Creating a reflective
            // adapter for loadClass by itself should not pull in every host API.
            self.classes.load_runtime_classes();
        }
        if let Some(builtin) = builtin
            && let Some(operation) = Operation::find(builtin, &target.name, &target.descriptor)
        {
            if let Operation::Call(call) = operation {
                if call == Call::Invoke {
                    if receiver_hint == Some(Hint::RecordAccessor) {
                        self.reflection.record_accessors = true;
                        return Ok((self.scoped_invoke(from)?, receiver));
                    }
                    let names = match receiver_hint {
                        Some(Hint::MethodName(id)) => Some(Hint::StringLiteral(id)),
                        Some(Hint::MethodNameSet(id)) => Some(Hint::StringSet(id)),
                        _ => None,
                    };
                    if let Some(names) = self.member_names(names) {
                        // Keep every owner and overload. An untracked Method.invoke
                        // anywhere in the image still widens this shared dispatch.
                        self.reflection.invoked_names.extend(names);
                        return Ok((self.scoped_invoke(from)?, receiver));
                    }
                }
                return Ok((self.reflect_call(from, call)?, receiver));
            }
            if let Some(mode) = operation.access_override() {
                self.enable_reflection()?;
                return Ok((self.request(Task::ReflectOverride(from, mode)), receiver));
            }
            if builtin == Builtin::Class
                && let Some(function) = self.scoped_reflection_lookup(
                    from,
                    operation,
                    &method.method,
                    receiver_hint,
                    [first_argument, second_argument],
                )?
            {
                return Ok((function, receiver));
            }
        }
        let check = self.member_constraint(from, method.owner, &target.descriptor);
        let origin = if interface && self.classes.file(symbolic).is_some() {
            VirtualOrigin::Interface(from)
        } else {
            VirtualOrigin::Bytecode
        };
        if let Some(Hint::ExactClass(exact)) = receiver_hint
            && !self.classes.is_interface(exact)
            && self.classes.is_assignable(exact, symbolic)
            && let Ok(DispatchTarget::Method(direct)) =
                self.virtual_target_from(exact, method.owner, interface, &method.method, origin)
        {
            return Ok((
                self.constrained_call(direct, &target.descriptor, Some(symbolic), check),
                if interface { OBJECT } else { receiver },
            ));
        }
        let index = self.request(Task::Virtual(VirtualCall {
            receiver: symbolic,
            method: method.method,
            origin,
        }));
        // The verifier accepts any reference for invokeinterface's receiver.
        Ok((
            self.constrained_call(index, &target.descriptor, Some(symbolic), check),
            if interface { OBJECT } else { receiver },
        ))
    }

    pub(super) fn request_scratch_memory(&mut self) -> bool {
        if crate::wasm::split::enabled() {
            return false;
        }
        self.uses_scratch_memory = true;
        true
    }

    pub(super) fn configure_arena(&mut self) {
        if crate::wasm::split::enabled()
            || self.agent_classes.is_some()
            || self.runtime_class_definition
            || self.classes.system_loader().is_some()
        {
            return;
        }
        self.arena = lower::arena::Plan::analyze(&mut self.classes);
    }

    pub(super) fn arena_plan_is_empty(&self) -> bool {
        self.arena.is_empty()
    }

    pub(super) fn arena_class(&self, class: u32) -> Option<&lower::arena::ClassLayout> {
        if self.arena.is_empty() || self.classes.defined_identity(class).is_some() {
            return None;
        }
        self.arena.class(self.classes.name(class))
    }

    // A field access can survive even when no allocation site is reachable.
    // Every load/store in that method still needs a declared memory at validation.
    pub(super) fn arena_field_layout(&mut self, owner: u32) -> Option<&lower::arena::ClassLayout> {
        if self.arena.is_empty() || self.classes.defined_identity(owner).is_some() {
            return None;
        }
        let layout = self.arena.class(self.classes.name(owner))?;
        self.uses_arena_memory = true;
        Some(layout)
    }

    pub(super) fn arena_class_by_name(&self, name: &str) -> Option<&lower::arena::ClassLayout> {
        self.arena.class(name)
    }

    pub(super) fn arena_method_allocs(
        &self,
        class: &str,
        name: &str,
        descriptor: &str,
    ) -> Option<&std::collections::BTreeSet<String>> {
        self.arena.method_allocates(class, name, descriptor)
    }

    pub(super) fn arena_method_is_root(&self, owner: u32, current: &MethodRef) -> bool {
        if self.arena.is_empty() || self.classes.defined_identity(owner).is_some() {
            return false;
        }
        let owner_name = self.classes.name(owner);
        if self.arena.class(owner_name).is_some() {
            return false;
        }
        if self.arena.descriptor_mentions_arena(&current.descriptor) {
            return false;
        }
        self.arena
            .method_allocates(owner_name, &current.name, &current.descriptor)
            .is_some()
    }

    pub(super) fn arena_method_returns_arena(&self, descriptor: &str) -> bool {
        self.arena.return_mentions_arena(descriptor)
    }

    pub(super) fn arena_ptr_global(&mut self) -> u32 {
        self.uses_arena_memory = true;
        if let Some(g) = self.arena_ptr_global {
            return g;
        }
        let g = self.global(Value::Int);
        self.arena_ptr_global = Some(g);
        g
    }

    pub(super) fn arena_cap_global(&mut self) -> u32 {
        self.uses_arena_memory = true;
        if let Some(g) = self.arena_cap_global {
            return g;
        }
        let g = self.global(Value::Int);
        self.arena_cap_global = Some(g);
        g
    }

    pub(super) fn ordinary_target(&self, function: u32) -> Option<&MethodRef> {
        match self.queue.get(function as usize)? {
            Task::Method(m) => Some(m),
            _ => None,
        }
    }

    pub(super) fn tree_fold(&mut self, build: u32, fold: u32) -> u32 {
        self.request(Task::TreeFold(build, fold))
    }

    pub(super) fn recursive_target(&self, function: u32, method: &MethodRef) -> bool {
        matches!(self.queue.get(function as usize), Some(Task::InternalMethod(m, r)) if m == method && r.recursive)
    }

    pub(super) fn is_arena_growth(&self,function: u32) -> bool {
        matches!(self.queue.get(function as usize), Some(Task::ArenaGrow))
    }

    pub(super) fn arena_cursor(&self,g: u32) -> bool { self.arena_ptr_global == Some(g) }

    pub(super) fn arena_bound(&self,g: u32) -> bool {
        self.arena_cursor(g) || self.arena_cap_global == Some(g)
    }

    pub(super) fn small_allocator(&self, function: u32) -> Option<u32> {
        let Task::ArenaAlloc(class) = self.queue.get(function as usize)? else {
            return None;
        };
        (self.arena_class(*class)?.fields.len() <= 4).then_some(*class)
    }

    pub(super) fn arena_grow_fn(&mut self) -> u32 {
        self.request(Task::ArenaGrow)
    }

    pub(super) fn arena_alloc_fn(&mut self, class: u32) -> u32 {
        self.uses_arena_memory = true;
        let _ = self.arena_ptr_global();
        let _ = self.arena_cap_global();
        self.request(Task::ArenaAlloc(class))
    }

    pub(super) fn reduction(&self, function: u32) -> Option<lower::Reduction> {
        match self.queue.get(function as usize) {
            Some(Task::InternalMethod(_, reduction)) => Some(*reduction),
            _ => None,
        }
    }

    pub(super) fn direct_method(&self, function: u32, method: &MethodRef) -> bool {
        matches!(&self.queue[function as usize], Task::Method(target) if target == method)
    }

    pub(super) fn exact_virtual_method(
        &self,
        function: u32,
        receiver: u32,
        method: &MethodRef,
    ) -> bool {
        matches!(&self.queue[function as usize], Task::Virtual(call)
            if call.receiver == receiver && call.origin == VirtualOrigin::Bytecode && &call.method == method)
    }

    // virtual_body always checks its receiver before selecting an implementation.
    pub fn checks_virtual_receiver(&self, function: u32) -> bool {
        matches!(self.queue[function as usize], Task::Virtual(_))
    }

    pub(super) fn annotation_bound_is_open(&self, base: u32) -> bool {
        // A user implementation (including Proxy) can return any Class despite
        // the generic signature. Recheck as the set of receivers grows.
        self.classes.builtin(base)
            == Some(Builtin::Annotation(super::annotation::Class::Annotation))
            && (!self.application_image
                || self.uses_runtime_modules()
                || self.allocated.iter().any(|&id| {
                    !self.classes.is_interface(id)
                        && self.classes.is_assignable(id, base)
                        && self.annotation_instances.proxy(id).is_none()
                }))
    }

    // Use the resolved lookup task, never just a matching method name on a
    // user class. The normal frame merge drops the hint on uncertain paths.
    pub(super) fn reflected_name_hint(&self, function: u32, argument: Option<Hint>) -> Option<Hint> {
        if let Task::ScopedReflectLookup(method) = &self.queue[function as usize]
            && method.class == "java/lang/Class"
            && matches!(method.name.as_str(), "getMethod" | "getDeclaredMethod")
        {
            return match argument {
                Some(Hint::StringLiteral(id)) => Some(Hint::MethodName(id)),
                Some(Hint::StringSet(id)) => Some(Hint::MethodNameSet(id)),
                _ => None,
            };
        }
        None
    }

    pub fn get_class_hint(&mut self, function: u32, receiver: Option<Value>) -> Option<Hint> {
        // RecordComponent is final. Follow the resolved Method result through
        // locals only while the verifier retains its unambiguous origin.
        if let Task::Virtual(call) = &self.queue[function as usize]
            && call.method.name == "getAccessor"
            && call.method.descriptor == "()Ljava/lang/reflect/Method;"
            && self.classes.builtin(call.receiver) == Some(Builtin::RecordComponent)
        {
            return Some(Hint::RecordAccessor);
        }
        if let Task::Virtual(call) = &self.queue[function as usize]
            && call.method.name == "annotationType"
            && call.method.descriptor == "()Ljava/lang/Class;"
            && self.classes.builtin(call.receiver)
                == Some(Builtin::Annotation(super::annotation::Class::Annotation))
        {
            return Some(Hint::ClassBound(call.receiver));
        }
        if let Task::ForNameSet {
            classes,
            has_absent,
            ..
        } = &self.queue[function as usize]
        {
            let partial = *has_absent;
            let id = self.store_hint_set(classes.clone());
            return Some(if partial {
                Hint::ArchiveConstructorOwners(id)
            } else {
                Hint::ClassSet(id)
            });
        }
        if let Task::ForNameLiteral(scope, class) = &self.queue[function as usize] {
            let singleton = *scope == 0
                || (self.classes.builtin(*class).is_some()
                    && self.classes.name(*class).starts_with("java/"));
            return Some(if singleton {
                Hint::ClassLiteral(*class)
            } else {
                // The loader can already have a runtime-defined class of the same name.
                Hint::ClassByName(*class)
            });
        }
        let Some(Value::Ref(class)) = receiver else {
            return None;
        };
        // Verification permits arbitrary references where an interface is expected.
        // Array mirrors can also represent dynamically allocated array layouts.
        if class == OBJECT
            || self.classes.is_interface(class)
            || self.classes.component(class).is_some()
        {
            return None;
        }
        match &self.queue[function as usize] {
            Task::Virtual(call)
                if call.method.class == Builtin::Object.name()
                    && call.method.name == "getClass"
                    && call.method.descriptor == "()Ljava/lang/Class;" =>
            {
                Some(Hint::ClassBound(class))
            }
            _ => None,
        }
    }

    fn class_candidates<'a>(&'a self, hint: &'a Hint) -> Option<&'a [u32]> {
        match hint {
            Hint::ClassLiteral(id) | Hint::ClassByName(id) => Some(std::slice::from_ref(id)),
            Hint::ClassSet(id) => Some(&self.hint_sets[*id as usize]),
            _ => None,
        }
    }

    // Keep the complete set or fall back to unrestricted member lookup.
    // Skipping one undecodable literal could discard a real declaration.
    fn member_names(&self, hint: Option<Hint>) -> Option<BTreeSet<String>> {
        let literals = match hint.as_ref()? {
            Hint::StringLiteral(id) => std::slice::from_ref(id),
            Hint::StringSet(id) => self.hint_sets[*id as usize].as_slice(),
            _ => return None,
        };
        literals
            .iter()
            .map(|&id| match &self.queue[id as usize] {
                Task::Literal(units) => String::from_utf16(units).ok(),
                _ => None,
            })
            .collect()
    }

    fn scoped_reflection_lookup(
        &mut self,
        from: u32,
        operation: Operation,
        method: &MethodRef,
        receiver: Option<Hint>,
        [first_argument, second_argument]: [Option<Hint>; 2],
    ) -> Result<Option<u32>> {
        let (Operation::Lookup { kind, public } | Operation::Enumerate { kind, public }) =
            operation
        else {
            return Ok(None);
        };
        let names =
            if matches!(operation, Operation::Lookup { .. }) && kind != MemberKind::Constructor {
                self.member_names(first_argument)
            } else {
                None
            };
        let parameters = match (operation, first_argument, second_argument) {
            (
                Operation::Lookup {
                    kind: MemberKind::Constructor,
                    ..
                },
                Some(Hint::LookupParameters(id)),
                _,
            )
            | (
                Operation::Lookup {
                    kind: MemberKind::Method,
                    ..
                },
                _,
                Some(Hint::LookupParameters(id)),
            ) => Some(self.lookup_parameters[id as usize].clone()),
            _ => None,
        };
        let inherited = public && kind != MemberKind::Constructor;
        let eager = self.servlet.is_some() && kind == MemberKind::Method;
        if eager && let Some(names) = &names {
            self.reflection.named_methods.extend(names.iter().cloned());
        }
        if let Some(Hint::ClassBound(base) | Hint::InterfaceBound(base)) = receiver {
            let literal = (self.classes.builtin(from)
                == Some(Builtin::CdiLiteral(
                    super::cdiliteral::Class::AnnotationLiteral,
                )))
            .then_some(from);
            self.reflection.query_subclasses(
                kind,
                base,
                inherited,
                matches!(receiver, Some(Hint::InterfaceBound(_))),
                names,
                parameters,
                literal,
            );
        } else {
            let candidates = match receiver.as_ref() {
                Some(Hint::ArchiveConstructorOwners(id)) if kind == MemberKind::Constructor => {
                    Some(self.hint_sets[*id as usize].as_slice())
                }
                other => other.and_then(|hint| self.class_candidates(hint)),
            };
            let owners: Option<BTreeSet<u32>> = candidates.map(|classes| {
                if inherited {
                    classes
                        .iter()
                        .flat_map(|&class| {
                            self.classes
                                .ancestors(class)
                                .chain(self.classes.superinterfaces(class).iter().copied())
                        })
                        .collect()
                } else {
                    classes.iter().copied().collect()
                }
            });
            if eager && names.is_none() && let Some(owners) = &owners {
                self.reflection.method_owners.extend(owners.iter().copied());
            }
            if owners.is_none() && names.is_none() && parameters.is_none() {
                return Ok(None);
            }
            self.reflection
                .query_parameters(kind, owners, names, parameters);
        }
        self.enable_reflection()?;
        Ok(Some(
            self.request(Task::ScopedReflectLookup(method.clone())),
        ))
    }

    pub(super) fn field_updater_factory(
        &mut self,
        kind: concurrent::field_updater::Kind,
        caller: u32,
        target: Option<Hint>,
        name: Option<Hint>,
    ) -> Result<u32> {
        let declared_field = MethodRef {
            class: Builtin::Class.name().into(),
            name: "getDeclaredField".into(),
            descriptor: "(Ljava/lang/String;)Ljava/lang/reflect/Field;".into(),
        };
        let (lookup, _) = self.virtual_call_with_hints(
            caller,
            &declared_field,
            false,
            target,
            [name, None, None],
        )?;
        self.enable_reflection()?;
        self.reflection
            .invokes
            .insert((caller, Call::Get(kind.primitive())));
        let policy = self.request(Task::FieldUpdaterAccess(caller));
        Ok(self.request(Task::FieldUpdaterFactory(kind, caller, lookup, policy)))
    }

    /// Only after an exact Method.getDeclaringClass() identity check. The
    /// receiver may still override the method, so retain virtual dispatch.
    pub(super) fn invoke_declared_by(&mut self, from: u32, owner: u32) -> Result<u32> {
        self.reflection.invoked_owners.insert(owner);
        self.scoped_invoke(from)
    }

    /// Only for a Method returned by the built-in JavaBeans reader selection.
    /// A general Method.invoke discovered later widens the shared route.
    pub(super) fn invoke_bean_reader(&mut self, from: u32) -> Result<u32> {
        self.reflection.bean_readers = true;
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_remote_method(&mut self, from: u32, remote: u32) -> Result<u32> {
        self.reflection.remote_interface = Some(remote);
        self.scoped_invoke(from)
    }

    pub(super) fn use_custom_bean_accessors(&mut self) {
        self.reflection.custom_bean_accessors = true;
    }

    pub(super) fn invoke_bean_property(&mut self, from: u32, write: bool) -> Result<u32> {
        self.invoke_bean_property_on(from, write, None)
    }

    // A typed property protocol can only invoke instance accessors on its
    // receiver type. Widen to all allocated beans if protocols overlap.
    pub(super) fn invoke_bean_property_on(
        &mut self,
        from: u32,
        write: bool,
        receiver: Option<u32>,
    ) -> Result<u32> {
        if self.reflection.bean_arities == 0 {
            self.reflection.bean_receiver = receiver;
        } else if self.reflection.bean_receiver != receiver {
            self.reflection.bean_receiver = None;
        }
        self.reflection.bean_arities |= if write { 2 } else { 1 };
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_model_operation(&mut self, from: u32) -> Result<u32> {
        self.reflection.model_operations = true;
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_annotation_member(&mut self, from: u32, annotation: u32) -> Result<u32> {
        self.reflection.annotation_members = Some(annotation);
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_literal_member(&mut self, from: u32, annotation: u32) -> Result<u32> {
        self.reflection.literal_members = Some((from, annotation));
        self.scoped_invoke(from)
    }

    pub(super) fn record_method_lookup(&mut self) -> Result<u32> {
        self.enable_reflection()?;
        let record = self.classes.load_builtin(Builtin::Record);
        self.reflection.query_subclasses(
            MemberKind::Method,
            record,
            true,
            false,
            None,
            Some("()".into()),
            None,
        );
        Ok(self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: "getMethod".into(),
            descriptor: "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;".into(),
        })))
    }

    pub(super) fn invoke_record_method(&mut self, from: u32) -> Result<u32> {
        self.reflection.record_methods = true;
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_agent_main(&mut self, from: u32) -> Result<u32> {
        self.reflection.invoked_names.insert("agentmain".to_owned());
        for params in ["(Ljava/lang/String;Ljava/lang/instrument/Instrumentation;)", "(Ljava/lang/String;)"] {
            self.reflection.query_parameters(
                MemberKind::Method,
                None,
                Some(["agentmain".to_owned()].into_iter().collect()),
                Some(params.to_owned()),
            );
        }
        self.scoped_invoke(from)
    }

    pub(super) fn launcher_method_lookup(&mut self) -> u32 {
        self.request(Task::QueryLauncherMethod)
    }

    pub(super) fn invoke_alternate_main(&mut self, from: u32) -> Result<u32> {
        self.reflection.invoked_names.insert("main".to_owned());
        self.reflection.query_parameters(
            MemberKind::Method,
            None,
            Some(["main".to_owned()].into_iter().collect()),
            None,
        );
        self.scoped_invoke(from)
    }

    pub(super) fn invoke_public_static_method(&mut self, from: u32) -> Result<u32> {
        self.reflection.public_static_methods = true;
        self.scoped_invoke(from)
    }

    fn scoped_invoke(&mut self, from: u32) -> Result<u32> {
        self.enable_reflection()?;
        self.reflection.invokes.insert((from, Call::Invoke));
        Ok(self.request(Task::ReflectInvoke(from, Call::Invoke)))
    }

    fn no_arg_lookup(&mut self, method: MethodRef) -> u32 {
        self.reflection
            .query_parameters(MemberKind::Constructor, None, None, Some("()".into()));
        self.request(Task::ScopedReflectLookup(method))
    }

    // Keep all candidate classes, including runtime definitions. Only the
    // argument list is known. Resolution and access checks still run normally.
    pub(super) fn no_arg_constructor(&mut self, caller: u32, public: bool) -> Result<(u32, u32)> {
        let construct = self.invoke_no_arg_constructor(caller)?;
        let lookup = self.no_arg_lookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: if public {
                "getConstructor"
            } else {
                "getDeclaredConstructor"
            }
            .into(),
            descriptor: "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;".into(),
        });
        Ok((lookup, construct))
    }

    fn invoke_no_arg_constructor(&mut self, caller: u32) -> Result<u32> {
        self.reflection.no_arg_construct = true;
        self.scoped_construct(caller)
    }

    /// The descriptor XML decoder only invokes public constructors looked
    /// up with the exact parameter list [String.class].
    pub(super) fn invoke_string_constructor(&mut self, from: u32) -> Result<u32> {
        self.scoped_construct(from)
    }

    // ForkJoinTask copies exceptions only with public () or (Throwable)
    // constructors of the thrown class. Avoid linking unrelated constructors.
    pub(super) fn fork_exception_constructor(&mut self, caller: u32) -> Result<(u32, u32)> {
        self.reflection.provider_construct = true;
        let create = self.scoped_construct(caller)?;
        let throwable = self.classes.load_builtin(Builtin::Throwable);
        for parameters in ["()", "(Ljava/lang/Throwable;)"] {
            self.reflection.query_subclasses(
                MemberKind::Constructor,
                throwable,
                false,
                false,
                None,
                Some(parameters.to_owned()),
                None,
            );
        }
        let lookup = self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: "getConstructor".into(),
            descriptor: "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;".into(),
        }));
        Ok((lookup, create))
    }

    // Provider.Service uses getConstructor or (on Java 8) getConstructors.
    // Only public zero-argument or single-reference constructors can match.
    pub(super) fn invoke_provider_constructor(&mut self) -> Result<u32> {
        self.reflection.provider_construct = true;
        self.scoped_construct(OBJECT)
    }

    fn scoped_construct(&mut self, from: u32) -> Result<u32> {
        self.enable_reflection()?;
        self.reflection.invokes.insert((from, Call::Construct));
        Ok(self.request(Task::ReflectInvoke(from, Call::Construct)))
    }

    fn reflect_call(&mut self, from: u32, call: Call) -> Result<u32> {
        if call == Call::Construct {
            self.reflection.unrestricted_construct = true;
        }
        if call == Call::Invoke {
            self.reflection.unrestricted_invoke = true;
        }
        self.enable_reflection()?;
        if call != Call::CanAccess {
            self.reflection.invokes.insert((from, call));
        }
        Ok(self.request(Task::ReflectInvoke(from, call)))
    }

    pub fn special_call(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
    ) -> Result<(u32, u32)> {
        let (selected, check) = self.special_method(from, target, interface)?;
        let index = self.request(Task::Method(selected.method));
        Ok((
            self.constrained_call(index, &target.descriptor, Some(from), check),
            from,
        ))
    }

    fn invocation_target(
        &mut self,
        from: u32,
        actual: Option<u32>,
        synthetic: bool,
        target: &MethodRef,
        kind: dynamic_class::InvocationKind,
        interface: bool,
    ) -> Result<(DispatchTarget, Option<u32>)> {
        use dynamic_class::InvocationKind;
        if kind.is_static() {
            return Ok((
                DispatchTarget::Method(self.call(from, target, interface)?),
                None,
            ));
        }
        if kind == InvocationKind::Special {
            let (selected, constraint) = self.special_method(from, target, interface)?;
            let dispatch = if actual.is_some() {
                DispatchTarget::Method(self.request(Task::Method(selected.method)))
            } else {
                DispatchTarget::Exception(self.exception(Builtin::NullPointerException), None)
            };
            return Ok((dispatch, constraint));
        }
        let symbolic = self.method_owner(from, target, interface)?;
        let resolved = self.resolve_method(symbolic, target, false)?;
        self.check_member_access(
            from,
            resolved.owner,
            resolved.access,
            &target.name,
            &target.descriptor,
        )?;
        ensure!(
            resolved.access & STATIC == 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("{}.{} is a static method", target.class, target.name)
            )
        );
        let receiver = self.protected_receiver(
            from,
            symbolic,
            resolved.owner,
            resolved.access,
            &target.name,
        )?;
        let constraint = self.member_constraint(from, resolved.owner, &target.descriptor);
        let dispatch = if synthetic {
            DispatchTarget::Method(
                self.request(Task::SyntheticInvocationEntry(symbolic, resolved.method)),
            )
        } else if let Some(actual) = actual {
            if !self.classes.is_assignable(actual, symbolic) {
                DispatchTarget::Exception(
                    self.exception(Builtin::IncompatibleClassChangeError),
                    None,
                )
            } else if !self.classes.is_assignable(actual, receiver) {
                DispatchTarget::Exception(self.exception(Builtin::IllegalAccessError), None)
            } else {
                self.virtual_target(
                    actual,
                    resolved.owner,
                    kind == InvocationKind::Interface,
                    &resolved.method,
                )?
            }
        } else {
            DispatchTarget::Exception(self.exception(Builtin::NullPointerException), None)
        };
        Ok((dispatch, constraint))
    }

    pub(super) fn invocation_error_message(
        &self,
        target: &MethodRef,
        kind: dynamic_class::InvocationKind,
        interface: bool,
        error: &mut anyhow::Error,
    ) {
        let Some(failure) = error.downcast_mut::<LinkageFailure>() else {
            return;
        };
        if failure.message.is_some()
            || !matches!(
                failure.class,
                Builtin::NoSuchMethodError | Builtin::IncompatibleClassChangeError
            )
        {
            return;
        }
        let Some(symbolic) = self.classes.loaded(&target.class) else {
            return;
        };
        use dynamic_class::InvocationKind;
        let release = self.classes.target_release();
        let wrong_owner = interface != self.classes.is_interface(symbolic);
        // For an inherited method HotSpot reports the declaring class after
        // successful resolution. Java 8 keeps the constant pool owner.
        let owner = if release >= 9
            && !wrong_owner
            && failure.class == Builtin::IncompatibleClassChangeError
        {
            self.resolve_method(symbolic, target, false)
                .map_or(symbolic, |m| m.owner)
        } else {
            symbolic
        };
        let owner = self.classes.binary_name(owner);
        let descriptor = self.classes.original_descriptor(&target.descriptor);
        let Ok(member) = method_display(release, &owner, &target.name, &descriptor) else {
            return;
        };
        failure.message = Some(if failure.class == Builtin::NoSuchMethodError {
            member
        } else if wrong_owner && matches!(kind, InvocationKind::Virtual | InvocationKind::Interface)
        {
            if interface {
                format!("Found class {owner}, but interface was expected")
            } else {
                format!("Found interface {owner}, but class was expected")
            }
        } else if wrong_owner {
            let reference = if interface {
                "Methodref"
            } else {
                "InterfaceMethodref"
            };
            format!("Method {member} must be {reference} constant")
        } else if kind.is_static() {
            format!("Expected static method {member}")
        } else if kind == InvocationKind::Interface {
            format!("Expected instance not static method {member}")
        } else {
            format!("Expecting non-static method {member}")
        });
    }

    pub(super) fn reflect_missing_executable(&mut self) -> u32 {
        self.request(Task::ReflectMissingExecutable)
    }

    pub(super) fn defined_constructors(&mut self, public: bool) -> u32 {
        self.request(Task::EnumerateDefinedMembers(
            MemberKind::Constructor,
            public,
        ))
    }

    pub(super) fn special_declaration(&mut self) -> u32 {
        self.request(Task::SpecialDeclaration)
    }

    pub(super) fn runtime_special_method(&mut self) -> u32 {
        self.request(Task::QuerySpecialMethod)
    }

    pub(super) fn invoke_defined_special(&mut self) -> u32 {
        self.request(Task::InvokeDefinedSpecial)
    }

    pub(super) fn deployment_source(&mut self, name: &str) -> u32 {
        self.request(Task::DeploymentSource(name.into(), true))
    }

    pub(super) fn find_bean_method(&mut self) -> u32 {
        self.request(Task::FindBeanMethod)
    }

    // Internal Introspector passes record the subset they inspect.
    // Public Class.getMethods and BeanInfo.getMethodDescriptors retain
    // their own unrestricted queries when either becomes reachable.
    pub(super) fn bean_methods(&mut self, scope: reflection::BeanMethods) -> Result<u32> {
        self.enable_reflection()?;
        self.reflection.bean_methods(scope);
        Ok(self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: "getMethods".into(),
            descriptor: "()[Ljava/lang/reflect/Method;".into(),
        })))
    }

    // A Class lookup registers its owners and names before requesting these
    // callbacks. An ordinary getDeclaredMethods/Fields call here would turn
    // even a single literal lookup into an unfiltered query.
    pub(super) fn scoped_declared_methods(&mut self, public: bool) -> u32 {
        if public {
            return self.request(Task::DeclaredPublicMethods);
        }
        self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: "getDeclaredMethods".into(),
            descriptor: "()[Ljava/lang/reflect/Method;".into(),
        }))
    }

    // Reuse the method candidates registered by handle lookup. Re-reflecting
    // a bridge must not turn a scoped lookup into a query over all classes.
    pub(super) fn scoped_method_lookup(&mut self, public: bool) -> u32 {
        self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: if public {
                "getMethod"
            } else {
                "getDeclaredMethod"
            }
            .into(),
            descriptor: super::language::method_handle::member::LOOKUP.into(),
        }))
    }

    pub(super) fn scoped_declared_fields(&mut self, public: bool) -> u32 {
        if public {
            return self.request(Task::DeclaredPublicFields);
        }
        self.request(Task::ScopedReflectLookup(MethodRef {
            class: Builtin::Class.name().into(),
            name: "getDeclaredFields".into(),
            descriptor: "()[Ljava/lang/reflect/Field;".into(),
        }))
    }

    pub(super) fn check_defined_member_access(&mut self) -> u32 {
        self.request(Task::CheckDefinedMemberAccess)
    }

    pub(super) fn defined_method_metadata(&mut self) -> u32 {
        self.request(Task::DefinedMethodMetadata)
    }

    pub(super) fn public_method_lookup(&mut self) -> Result<u32> {
        self.enable_reflection()?;
        // Proxy default dispatch bypasses Class.getMethod and its query registration.
        self.reflection.query(MemberKind::Method, None, None);
        Ok(self.request(Task::QueryDefinedMethods(true, true)))
    }

    pub(super) fn linked_member_factory(&mut self, kind: MemberKind) -> Option<u32> {
        use archive_runtime::method_metadata::Owner;
        let owner = match kind {
            MemberKind::Method => Owner::Method,
            MemberKind::Constructor => Owner::Constructor,
            MemberKind::Field => Owner::Field,
        };
        self.classes
            .shared_builtin_state()
            .then(|| self.request(Task::LinkedMemberFactory(owner)))
    }

    pub(super) fn linked_parameter_registration(&mut self) -> Option<u32> {
        self.classes
            .shared_builtin_state()
            .then(|| self.request(Task::RegisterLinkedParameter))
    }

    pub(super) fn linked_method_origin(&mut self) -> u32 {
        self.request(Task::LinkedMethodOrigin)
    }

    pub(super) fn linked_field_storage(&mut self) -> u32 {
        self.request(Task::LinkedFieldStorage)
    }

    pub(super) fn reflected_field_route(&mut self, call: Call) -> u32 {
        self.request(Task::ReflectRoute(call))
    }

    pub(super) fn linked_method_details(&mut self) -> u32 {
        self.request(Task::LinkedMethodDetails)
    }

    pub(super) fn linked_reflection_metadata(
        &mut self,
        owner: archive_runtime::method_metadata::Owner,
    ) -> u32 {
        self.request(Task::LinkedReflectionMetadata(owner))
    }

    pub(super) fn local_reflection_metadata(
        &mut self,
        owner: archive_runtime::method_metadata::Owner,
        query: archive_runtime::method_metadata::Query,
    ) -> u32 {
        self.request(Task::LocalReflectionMetadata(owner, query))
    }

    fn linked_reflection_query(
        &self,
        method: &MethodRef,
    ) -> Option<(
        archive_runtime::method_metadata::Owner,
        archive_runtime::method_metadata::Query,
    )> {
        let owner = archive_runtime::method_metadata::Owner::of(&method.class)?;
        let query = owner.find(
            self.classes.target_release(),
            &method.name,
            &method.descriptor,
        )?;
        (query.field_metadata().is_some()
            && owner == archive_runtime::method_metadata::Owner::Field
            || query.executable_metadata(owner).is_some()
            || self.classes.shared_builtin_state())
        .then_some((owner, query))
    }

    pub(super) fn linked_reflection_accessor(
        &mut self,
        owner: archive_runtime::method_metadata::Owner,
        name: &str,
        descriptor: &str,
    ) -> u32 {
        self.request(Task::Method(MethodRef {
            class: owner.class().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        }))
    }

    pub(super) fn reflection_executable(&self, member: u32) -> Option<u32> {
        self.reflection_executable
            .filter(|&(id, _)| id == member)
            .map(|(_, global)| global)
    }

    pub(super) fn reflection_class_index(&mut self) -> Option<u32> {
        self.classes
            .has_linked_archive_types()
            .then(|| self.request(Task::ReflectionClassIndex))
    }

    pub fn constant_special_handle(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
    ) -> Result<(u32, bool, u32)> {
        let (selected, check) = self.special_method(from, target, interface)?;
        self.check_member_access(
            from,
            selected.owner,
            selected.access,
            &target.name,
            &target.descriptor,
        )?;
        // OpenJDK 11 and 17 try to repeat this lookup from the interface's absent superclass.
        ensure!(
            self.classes.target_release() >= 21
                || target.class != "java/lang/Object"
                || !self.classes.is_interface(from),
            LinkageFailure::with_message(
                Builtin::IllegalArgumentException,
                format_args!("nothing to resolve")
            )
        );
        let varargs = selected.access & crate::java::classfile::VARARGS != 0;
        let index = self.request(Task::Method(selected.method));
        Ok((
            self.constrained_call(index, &target.descriptor, Some(from), check),
            varargs,
            selected.owner,
        ))
    }

    fn special_method(
        &mut self,
        from: u32,
        target: &MethodRef,
        interface: bool,
    ) -> Result<(MethodSlot, Option<u32>)> {
        ensure!(
            !target.name.starts_with('<'),
            "invalid special call to {}",
            target.name
        );
        let symbolic = self.method_owner(from, target, interface)?;
        ensure!(
            if interface {
                from == symbolic || self.classes.interfaces(from).contains(&symbolic)
            } else {
                self.classes.is_subclass(from, symbolic)
            },
            LinkageFailure::with_message(
                Builtin::IncompatibleClassChangeError,
                format_args!(
                    "invokespecial requires the current type, a superclass or a direct superinterface"
                )
            )
        );
        let resolved = self.resolve_method(symbolic, target, false)?;
        self.check_member_access(
            from,
            resolved.owner,
            resolved.access,
            &target.name,
            &target.descriptor,
        )?;
        let check = self.member_constraint(from, resolved.owner, &target.descriptor);
        ensure!(
            resolved.access & STATIC == 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("invokespecial requires an instance method"),
            )
        );
        let selected = if !interface && from != symbolic {
            let parent = self.classes.parent(from).context("missing superclass")?;
            self.resolve_method(parent, target, false)?
        } else {
            resolved
        };
        ensure!(
            selected.access & STATIC == 0,
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!("invokespecial requires an instance method"),
            )
        );
        ensure!(
            selected.access & ABSTRACT == 0,
            LinkageFailure::new(
                Builtin::AbstractMethodError,
                format_args!("invokespecial requires a concrete method"),
            )
        );
        Ok((selected, check))
    }

    fn method_owner(&mut self, from: u32, reference: &MethodRef, interface: bool) -> Result<u32> {
        let owner = self.classes.load(&reference.class)?;
        self.check_class_access(from, owner)?;
        ensure!(
            interface == self.classes.is_interface(owner),
            LinkageFailure::new(
                Builtin::IncompatibleClassChangeError,
                format_args!(
                    "method reference has the wrong kind for {}",
                    reference.class
                ),
            )
        );
        Ok(owner)
    }

    fn member_constraint(&mut self, from: u32, owner: u32, descriptor: &str) -> Option<u32> {
        let from = self.classes.defined_identity(from)?;
        let owner = self.classes.defined_identity(owner)?;
        let descriptor = self.classes.original_descriptor(descriptor);
        if from.loader == owner.loader
            || !dynamic_class::descriptor_classes(&descriptor)
                .any(|name| !name.starts_with("java/"))
        {
            return None;
        }
        Some(self.request(Task::MemberConstraint(
            from.id,
            owner.id,
            descriptor.into_owned(),
        )))
    }

    fn constrained_call(
        &mut self,
        target: u32,
        descriptor: &str,
        receiver: Option<u32>,
        check: Option<u32>,
    ) -> u32 {
        if let Some(check) = check {
            self.request(Task::ConstrainedCall {
                target,
                descriptor: descriptor.into(),
                receiver,
                check,
            })
        } else {
            target
        }
    }

    // Spring Boot Loader 4.2 uses getDeclaredMethod and setAccessible.
    // Invocation uses a null receiver, even when the selected method is an
    // instance method. Do not fall back to another overload in that case.
    fn boot_main(&self, initial: u32, no_args: bool) -> Option<MethodSlot> {
        let file = self.classes.file(initial)?;
        let method = ["([Ljava/lang/String;)", "()"]
            .into_iter()
            .take(if no_args { 2 } else { 1 })
            .find_map(|params| {
                file.methods
                    .iter()
                    .find(|method| method.name == "main" && method.descriptor.starts_with(params))
            })?;
        Some(MethodSlot {
            owner: initial,
            access: method.access,
            method: MethodRef {
                class: self.classes.name(initial).into(),
                name: method.name.clone(),
                descriptor: method.descriptor.clone(),
            },
        })
    }

    // Java 21 preview ranks declarations before checking the return type.
    // Inherited static methods and interface defaults are not candidates.
    fn preview_main_21(&self, initial: u32) -> Option<MethodSlot> {
        for owner in self.classes.ancestors(initial) {
            let Some(file) = self.classes.file(owner) else {
                continue;
            };
            let candidate = file
                .methods
                .iter()
                .filter(|method| {
                    method.name == "main"
                        && method.access & (PRIVATE | SYNTHETIC) == 0
                        && (owner == initial || method.access & STATIC == 0)
                        && (method.descriptor.starts_with("()")
                            || method.descriptor.starts_with("([Ljava/lang/String;)"))
                })
                .min_by_key(|method| {
                    (
                        method.access & STATIC == 0,
                        method.descriptor.starts_with("()"),
                    )
                });
            if let Some(method) = candidate {
                return Some(MethodSlot {
                    owner,
                    access: method.access,
                    method: MethodRef {
                        class: self.classes.name(owner).into(),
                        name: method.name.clone(),
                        descriptor: method.descriptor.clone(),
                    },
                });
            }
        }
        None
    }

    fn find_method(&self, class: u32, reference: &MethodRef, exact: bool) -> Result<MethodSlot> {
        self.find_method_with(class, reference, exact, false)
    }

    pub(super) fn special_adapter(&mut self) -> u32 {
        self.request(Task::SpecialAdapter)
    }

    fn resolve_method(&self, class: u32, reference: &MethodRef, exact: bool) -> Result<MethodSlot> {
        self.find_method_with(class, reference, exact, true)
    }

    fn find_method_with(
        &self,
        class: u32,
        reference: &MethodRef,
        exact: bool,
        symbolic: bool,
    ) -> Result<MethodSlot> {
        let declaration = |owner| self.method_declaration(owner, reference, symbolic);
        let declared = if exact {
            declaration(class)
        } else if self.classes.is_interface(class) {
            declaration(class).or_else(|| {
                declaration(OBJECT).filter(|method| method.access & (PUBLIC | STATIC) == PUBLIC)
            })
        } else {
            self.classes.ancestors(class).find_map(declaration)
        };
        if let Some(method) = declared {
            return Ok(method);
        }
        if !exact {
            let candidates = self.inherited_interface_methods(class, reference, symbolic);
            if let Ok(method) = self.default_method(&candidates) {
                return Ok(method.clone());
            }
            if let Some(method) = candidates.into_iter().next() {
                return Ok(method);
            }
        }
        let detail = format!(
            "missing method {}.{}{}",
            reference.class, reference.name, reference.descriptor
        );
        // A runtime class can have API members that unjw has yet to implement.
        let object_method = matches!(
            (reference.name.as_str(), reference.descriptor.as_str()),
            ("clone", "()Ljava/lang/Object;")
                | ("hashCode", "()I")
                | (
                    "notify" | "notifyAll" | "wait" | "finalize" | "registerNatives",
                    "()V"
                )
                | ("wait", "(J)V" | "(JI)V")
        );
        // A declaration from another Java release is a proven linkage
        // failure. Keep diagnostics for runtime APIs we cannot implement yet.
        // Check only after normal resolution, since an inherited method may
        // still be available on a profile without the override.
        let unavailable = |owner| {
            self.classes
                .builtin(owner)
                .and_then(|builtin| builtin.method(&reference.name, &reference.descriptor))
                .is_some_and(|method| !method.available(self.classes.target_release()))
        };
        let version_mismatch = if exact {
            unavailable(class)
        } else {
            self.classes
                .ancestors(class)
                .chain(self.classes.superinterfaces(class).iter().copied())
                .any(unavailable)
        };
        // The public bootstrap methods on these factories have complete
        // declarations. An unresolved overload is a linkage failure even
        // when the symbolic owner is supplied by the runtime.
        use super::language::Class as Language;
        let bootstrap_factory = matches!(
            self.classes.builtin(class),
            Some(Builtin::Language(
                Language::LambdaMetafactory
                    | Language::StringConcatFactory
                    | Language::ObjectMethods
                    | Language::SwitchBootstraps
            ))
        );
        if version_mismatch
            || bootstrap_factory
            || self.classes.file(class).is_some()
                && (exact || self.archive_member_hierarchy(class) && !object_method)
        {
            return Err(
                LinkageFailure::new(Builtin::NoSuchMethodError, format_args!("{detail}")).into(),
            );
        }
        bail!("{detail}")
    }

    fn archive_member_hierarchy(&self, class: u32) -> bool {
        self.classes.file(class).is_some()
            && self
                .classes
                .ancestors(class)
                .chain(self.classes.superinterfaces(class).iter().copied())
                .all(|owner| {
                    self.classes
                        .builtin(owner)
                        .is_none_or(|builtin| builtin == Builtin::Object || builtin.is_marker())
                })
    }

    fn declared_method(&self, owner: u32, reference: &MethodRef) -> Option<MethodSlot> {
        self.method_declaration(owner, reference, false)
    }

    fn method_declaration(
        &self,
        owner: u32,
        reference: &MethodRef,
        symbolic: bool,
    ) -> Option<MethodSlot> {
        let mut method = reference.clone();
        method.class = self.classes.name(owner).into();
        let access = if self.proxies.contains(owner) {
            if reference.name == CONSTRUCTOR
                && reference.descriptor == "(Ljava/lang/reflect/InvocationHandler;)V"
            {
                PUBLIC
            } else {
                self.proxies
                    .method(owner, &reference.name, &reference.descriptor, self)?;
                PUBLIC | FINAL
            }
        } else if self.classes.builtin(owner).is_some() {
            self.classes
                .builtin_method(owner, &reference.name, &reference.descriptor)?
                .access(self.classes.target_release())
        } else {
            let file = self.classes.file(owner)?;
            let declared = file.methods.iter().find(|method| {
                method.name == reference.name
                    && (method.descriptor == reference.descriptor
                        || symbolic
                            && self.classes.original_descriptor(&method.descriptor)
                                == self.classes.original_descriptor(&reference.descriptor))
            })?;
            method.descriptor.clone_from(&declared.descriptor);
            declared.access
        };
        Some(MethodSlot {
            owner,
            access,
            method,
        })
    }

    fn inherited_interface_methods(
        &self,
        class: u32,
        method: &MethodRef,
        symbolic: bool,
    ) -> Vec<MethodSlot> {
        self.classes
            .superinterfaces(class)
            .iter()
            .copied()
            .filter_map(|owner| self.method_declaration(owner, method, symbolic))
            .filter(|method| method.access & (PRIVATE | STATIC) == 0)
            .collect()
    }

    fn maximal_defaults<'a>(
        &self,
        candidates: &'a [MethodSlot],
    ) -> impl Iterator<Item = &'a MethodSlot> {
        candidates
            .iter()
            .filter(|method| method.access & ABSTRACT == 0)
            .filter(|method| {
                !candidates.iter().any(|other| {
                    other.owner != method.owner
                        && self.classes.is_assignable(other.owner, method.owner)
                })
            })
    }

    fn default_method<'a>(
        &self,
        candidates: &'a [MethodSlot],
    ) -> std::result::Result<&'a MethodSlot, Builtin> {
        let mut defaults = self.maximal_defaults(candidates);
        let method = defaults.next().ok_or(Builtin::AbstractMethodError)?;
        if defaults.next().is_some() {
            Err(Builtin::IncompatibleClassChangeError)
        } else {
            Ok(method)
        }
    }

    pub fn field(
        &mut self,
        from: u32,
        current: &MethodRef,
        reference: &FieldRef,
        is_static: bool,
        write: bool,
    ) -> Result<FieldSlot> {
        self.field_slot(from, Some(current), reference, is_static, write)
            .map_err(|mut error| {
                if let Some(failure) = error.downcast_mut::<LinkageFailure>()
                    && failure.message.is_none()
                    && let Some(symbolic) = self.classes.loaded(&reference.class)
                {
                    let owner = self.classes.binary_name(symbolic);
                    let name = &reference.name;
                    failure.message = match failure.class {
                        Builtin::NoSuchFieldError => Some(dynamic_class::missing_field_message(
                            self.classes.target_release(),
                            &owner,
                            name,
                            &self.classes.original_descriptor(&reference.descriptor),
                        )),
                        Builtin::IncompatibleClassChangeError => {
                            let kind = if is_static { "static" } else { "non-static" };
                            Some(format!("Expected {kind} field {owner}.{name}"))
                        }
                        _ => None,
                    };
                }
                error
            })
    }

    pub fn constant_field(
        &mut self,
        from: u32,
        reference: &FieldRef,
        is_static: bool,
    ) -> Result<FieldSlot> {
        self.field_slot(from, None, reference, is_static, false)
    }

    fn field_slot(
        &mut self,
        from: u32,
        current: Option<&MethodRef>,
        reference: &FieldRef,
        is_static: bool,
        write: bool,
    ) -> Result<FieldSlot> {
        let symbolic = self.classes.load(&reference.class)?;
        self.check_class_access(from, symbolic)?;
        if let Some(slot) = self.system_stream(symbolic, reference, is_static, write)? {
            return Ok(slot);
        }
        let mut pending = vec![symbolic];
        let mut visited = HashSet::new();
        while let Some(owner) = pending.pop() {
            if !visited.insert(owner) {
                continue;
            }
            if let Some(slot) = super::cdi::spi::providers::field(self, owner, reference) {
                self.check_member_access(
                    from,
                    owner,
                    super::cdi::spi::providers::ACCESS,
                    &reference.name,
                    &reference.descriptor,
                )?;
                ensure!(
                    is_static,
                    LinkageFailure::new(
                        Builtin::IncompatibleClassChangeError,
                        format_args!("{}.{} is a static field", reference.class, reference.name)
                    )
                );
                return Ok(slot);
            }
            if let Some(slot) = self.object_constant_field(owner, reference, is_static, write)? {
                let builtin = self.classes.builtin(owner).expect("runtime constant owner");
                self.check_member_access(
                    from,
                    owner,
                    object_constant_access(builtin),
                    &reference.name,
                    &reference.descriptor,
                )?;
                return Ok(slot);
            }
            if let Some(field) = self.literal_field(owner, reference) {
                self.check_member_access(
                    from,
                    owner,
                    field.access,
                    &reference.name,
                    &reference.descriptor,
                )?;
                ensure!(
                    is_static,
                    LinkageFailure::new(
                        Builtin::IncompatibleClassChangeError,
                        format_args!("{}.{} is a static field", reference.class, reference.name)
                    )
                );
                ensure!(
                    !write,
                    LinkageFailure::new(
                        Builtin::IllegalAccessError,
                        format_args!("{}.{} is a final field", reference.class, reference.name)
                    )
                );
                return Ok(self.literal_constant(owner, field));
            }
            if let Some((mut slot, access)) = self.builtin_instance_field(owner, reference) {
                self.check_member_access(
                    from,
                    owner,
                    access,
                    &reference.name,
                    &reference.descriptor,
                )?;
                ensure!(
                    !is_static,
                    LinkageFailure::new(
                        Builtin::IncompatibleClassChangeError,
                        format_args!(
                            "{}.{} is an instance field",
                            reference.class, reference.name
                        ),
                    )
                );
                ensure!(
                    access & FINAL == 0
                        || !write
                        || from == owner
                            && current.is_some_and(|method| method.name == CONSTRUCTOR),
                    LinkageFailure::new(
                        Builtin::IllegalAccessError,
                        format_args!(
                            "final field {}.{} must be written in {CONSTRUCTOR}",
                            reference.class, reference.name
                        ),
                    )
                );
                slot.receiver =
                    self.protected_receiver(from, symbolic, owner, access, &reference.name)?;
                return Ok(slot);
            }
            if !self.classes.is_interface(owner) {
                pending.extend(self.classes.parent(owner));
            }
            pending.extend(self.classes.interfaces(owner).iter().rev().copied());
            let Some(file) = self.classes.file(owner) else {
                continue;
            };
            let Some(position) = file.fields.iter().position(|field| {
                field.name == reference.name
                    && (field.descriptor == reference.descriptor
                        || self.classes.original_descriptor(&field.descriptor)
                            == self.classes.original_descriptor(&reference.descriptor))
            }) else {
                continue;
            };
            let field = &file.fields[position];
            self.check_member_access(
                from,
                owner,
                field.access,
                &field.name,
                &reference.descriptor,
            )?;
            ensure!(
                (field.access & STATIC != 0) == is_static,
                LinkageFailure::new(
                    Builtin::IncompatibleClassChangeError,
                    format_args!("static/instance mismatch on {}.{}", file.name, field.name),
                )
            );
            let receiver = if is_static {
                symbolic
            } else {
                self.protected_receiver(from, symbolic, owner, field.access, &field.name)?
            };
            if field.access & FINAL != 0 && write {
                let initializer = if is_static {
                    CLASS_INITIALIZER
                } else {
                    CONSTRUCTOR
                };
                // Java 8 and earlier classfiles can update their own final fields
                // outside the initializer, even when loaded by a newer JVM.
                if from != owner
                    || file.version.major >= 53 && !current.is_some_and(|m| m.name == initializer)
                {
                    let kind = if is_static { "static" } else { "non-static" };
                    let class = self.classes.binary_name(owner);
                    let reason = if from != owner {
                        let caller = self.classes.binary_name(from);
                        format!("a different class ({caller}) than the field's declaring class")
                    } else {
                        let method = current.context("final field write without caller")?;
                        format!(
                            "a different method ({}) than the initializer method {initializer} ",
                            method.name
                        )
                    };
                    let message = format!(
                        "Update to {kind} final field {class}.{} attempted from {reason}",
                        field.name
                    );
                    let failure = if self.classes.target_release() == 8 {
                        LinkageFailure::new(Builtin::IllegalAccessError, format_args!("{message}"))
                    } else {
                        LinkageFailure::with_message(
                            Builtin::IllegalAccessError,
                            format_args!("{message}"),
                        )
                    };
                    return Err(failure.into());
                }
            }
            let mut slot = self.field_storage(owner, &file, position, reference)?;
            slot.receiver = receiver;
            if field.descriptor != reference.descriptor {
                slot.kind = field_type(&reference.descriptor, |name| {
                    self.classes.verification_type(name)
                })?;
            }
            slot.constraint = self.member_constraint(from, owner, &reference.descriptor);
            return Ok(slot);
        }
        let detail = format!(
            "missing field {}.{}:{}",
            reference.class, reference.name, reference.descriptor
        );
        if self.archive_member_hierarchy(symbolic) {
            return Err(
                LinkageFailure::new(Builtin::NoSuchFieldError, format_args!("{detail}")).into(),
            );
        }
        bail!("{detail}")
    }

    pub fn reflected_field_storage(&mut self, member: &Member) -> Result<FieldSlot> {
        let owner = member.owner;
        if let Some(slot) = super::cdi::spi::providers::field(self, owner, &member.reference) {
            return Ok(slot);
        }
        if let Some((slot, _)) = self.builtin_instance_field(owner, &member.reference) {
            return Ok(slot);
        }
        if let Some(slot) = self.system_stream(owner, &member.reference, true, false)? {
            return Ok(slot);
        }
        if let Some(slot) = self.object_constant_field(owner, &member.reference, true, false)? {
            return Ok(slot);
        }
        if let Some(field) = self.literal_field(owner, &member.reference) {
            return Ok(self.literal_constant(owner, field));
        }
        let file = self.classes.file(owner).with_context(|| {
            format!(
                "missing reflected field layout for {}.{}:{}",
                member.reference.class, member.reference.name, member.reference.descriptor,
            )
        })?;
        let position = file
            .fields
            .iter()
            .position(|field| {
                field.name == member.reference.name
                    && field.descriptor == member.reference.descriptor
            })
            .context("missing reflected field declaration")?;
        self.field_storage(owner, &file, position, &member.reference)
    }

    fn builtin_instance_field(
        &mut self,
        owner: u32,
        reference: &FieldRef,
    ) -> Option<(FieldSlot, u16)> {
        let (index, kind, access) = match (
            self.classes.builtin(owner)?,
            reference.name.as_str(),
            reference.descriptor.as_str(),
        ) {
            (
                builtin @ (Builtin::Midi(_)
                | Builtin::Sampled(_)
                | Builtin::JndiEvent(_)
                | Builtin::JndiName(super::jndiname::Class::ResolveResult)
                | Builtin::Jndi(super::jndi::Class::Basic | super::jndi::Class::Initial)
                | Builtin::JndiDir(_)
                | Builtin::ImageSpi(_)
                | Builtin::ImageMeta(_)
                | Builtin::ImageStream(_)
                | Builtin::Accessibility(_)),
                name,
                descriptor,
            ) => {
                let (fields, offset) = match builtin {
                    Builtin::Midi(k) => (k.instance_fields(), 0),
                    Builtin::Sampled(k) => (k.instance_fields(), 0),
                    Builtin::JndiEvent(k) => (k.instance_fields(), 1),
                    Builtin::JndiName(_) => (super::jndi::RESOLVE_FIELDS, 0),
                    Builtin::Jndi(super::jndi::Class::Basic) => (super::jndi::CONTROL_FIELDS, 0),
                    Builtin::Jndi(_) => (super::jndi::FIELDS, 0),
                    Builtin::JndiDir(k) => (k.instance_fields(), 0),
                    Builtin::ImageSpi(k) => (k.instance_fields(), k.offset()),
                    Builtin::ImageMeta(k) => (
                        k.instance_fields(),
                        if k == super::imagemeta::Class::InvalidTree {
                            5
                        } else {
                            0
                        },
                    ),
                    Builtin::ImageStream(k) => (k.instance_fields(), 0),
                    Builtin::Accessibility(k) => (k.instance_fields(), 0),
                    _ => unreachable!(),
                };
                let (index, &(access, _, _)) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, (_, field, ty))| name == *field && descriptor == *ty)?;
                let value = if descriptor == "Ljavax/swing/text/AttributeSet;" {
                    Value::Ref(OBJECT)
                } else {
                    field_type(descriptor, |name| self.classes.load(name)).ok()?
                };
                ((offset + index) as u32, value, access)
            }
            (Builtin::BeanContext(kind), name, descriptor) => {
                use super::beancontext::Class::*;
                let (index, &(access, _, _)) = kind
                    .instance_fields()
                    .iter()
                    .enumerate()
                    .find(|(_, (_, field, ty))| name == *field && descriptor == *ty)?;
                let inherited = match kind {
                    Event => 1,
                    MembershipEvent | ServiceAvailableEvent | ServiceRevokedEvent => 2,
                    Support => ChildSupport.fields().len(),
                    ServicesSupport => ChildSupport.fields().len() + Support.fields().len(),
                    _ => 0,
                };
                let value = match descriptor {
                    "Z" | "I" => Value::Int,
                    _ => Value::Ref(
                        self.classes
                            .load(descriptor.strip_prefix('L')?.strip_suffix(';')?)
                            .ok()?,
                    ),
                };
                ((inherited + index) as u32, value, access)
            }
            (Builtin::Script(kind), name, descriptor) => {
                let (index, &(access, _, _)) = kind
                    .instance_fields()
                    .iter()
                    .enumerate()
                    .find(|(_, (_, field, ty))| name == *field && descriptor == *ty)?;
                let ty = descriptor.strip_prefix('L')?.strip_suffix(';')?;
                (
                    index as u32,
                    Value::Ref(self.classes.load(ty).ok()?),
                    access,
                )
            }
            (Builtin::RowBase(super::rowbase::Class::Base), name, descriptor) => {
                let index = match (name, descriptor) {
                    ("binaryStream", "Ljava/io/InputStream;") => 0,
                    ("unicodeStream", "Ljava/io/InputStream;") => 1,
                    ("asciiStream", "Ljava/io/InputStream;") => 2,
                    ("charStream", "Ljava/io/Reader;") => 3,
                    _ => return None,
                };
                let ty = descriptor.strip_prefix('L')?.strip_suffix(';')?;
                (index, Value::Ref(self.classes.load(ty).ok()?), PROTECTED)
            }
            (
                Builtin::Document(super::documents::Class::StringBufferInputStream),
                "buffer",
                "Ljava/lang/String;",
            ) => (
                super::documents::string_buffer_input::BUFFER,
                Value::Ref(self.classes.load_builtin(Builtin::String)),
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::StringBufferInputStream), "pos", "I") => (
                super::documents::string_buffer_input::POS,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::StringBufferInputStream), "count", "I") => {
                (
                    super::documents::string_buffer_input::COUNT,
                    Value::Int,
                    PROTECTED,
                )
            }
            (Builtin::Document(super::documents::Class::PipedInputStream), "buffer", "[B") => (
                super::documents::pipe::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::PipedInputStream), "in", "I") => {
                (super::documents::pipe::INPUT, Value::Int, PROTECTED)
            }
            (Builtin::Document(super::documents::Class::PipedInputStream), "out", "I") => {
                (super::documents::pipe::OUTPUT, Value::Int, PROTECTED)
            }
            (Builtin::Proxy, "h", "Ljava/lang/reflect/InvocationHandler;") => (
                0,
                Value::Ref(self.classes.load_builtin(proxy::HANDLER)),
                PROTECTED,
            ),
            (Builtin::FilterOutputStream, "out", "Ljava/io/OutputStream;") => (
                super::print_stream::OUT,
                Value::Ref(self.classes.load_builtin(Builtin::OutputStream)),
                PROTECTED,
            ),
            (Builtin::UrlConnection, "url", "Ljava/net/URL;") => (
                0,
                Value::Ref(self.classes.load_builtin(Builtin::Url)),
                PROTECTED,
            ),
            (
                owner @ (Builtin::UrlConnection | Builtin::HttpUrlConnection | Builtin::JarUrlConnection),
                name,
                descriptor,
            ) => {
                let (slot, kind) = resource::connection_field(self, owner, name, descriptor)?;
                (slot, kind, PROTECTED)
            }
            (Builtin::BufferedOutputStream, "buf", "[B") => (
                resource::output::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::BufferedOutputStream, "count", "I") => {
                (resource::output::COUNT, Value::Int, PROTECTED)
            }
            (Builtin::Rest(class), "store", "Ljava/util/Map;") if class.name() == "jakarta/ws/rs/core/AbstractMultivaluedMap" => {
                (0, Value::Ref(self.classes.load("java/util/Map").ok()?), PROTECTED | FINAL)
            }
            (Builtin::Jaxb(super::jaxb::Class::JAXBElement), name, descriptor) => {
                let (index, &(access, _, _)) = super::jaxb::ELEMENT_FIELDS.iter().enumerate()
                    .find(|(_, (_, field, ty))| name == *field && descriptor == *ty)?;
                let ty = if descriptor == "Z" { Value::Int } else {
                    Value::Ref(self.classes.load(descriptor.strip_prefix('L')?.strip_suffix(';')?).ok()?)
                };
                (index as u32, ty, access)
            }
            (Builtin::Servlet(class), name, descriptor) if !super::declarations::jstl_fields(class).is_empty() => {
                let (index, &(access, _, _)) = super::declarations::jstl_fields(class)
                    .iter().enumerate()
                    .find(|(_, (_, field, ty))| name == *field && descriptor == *ty)?;
                let ty = match descriptor {
                    "I" | "Z" => Value::Int,
                    _ => Value::Ref(self.classes.load(descriptor.strip_prefix('L')?.strip_suffix(';')?).ok()?),
                };
                let offset = if class == super::servlet::Class::JstlLoopSupport { 4 } else { 0 };
                (index as u32 + offset, ty, access)
            }
            (Builtin::Servlet(super::servlet::Class::TagLibraryInfo), name, descriptor) => {
                let index = super::declarations::TAG_LIBRARY_FIELDS
                    .iter()
                    .position(|(_, field, ty)| name == *field && descriptor == *ty)?;
                let ty = if descriptor.starts_with('[') {
                    descriptor
                } else {
                    descriptor.strip_prefix('L')?.strip_suffix(';')?
                };
                (index as u32, Value::Ref(self.classes.load(ty).ok()?), PROTECTED)
            }
            (Builtin::Servlet(super::servlet::Class::TagSupport), "id", "Ljava/lang/String;") => (
                0,
                Value::Ref(self.classes.load_builtin(Builtin::String)),
                PROTECTED,
            ),
            (
                Builtin::Servlet(super::servlet::Class::TagSupport),
                "pageContext",
                "Ljakarta/servlet/jsp/PageContext;",
            ) => (
                1,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Servlet(super::servlet::Class::PageContext)),
                ),
                PROTECTED | crate::java::classfile::TRANSIENT,
            ),
            (
                Builtin::Servlet(super::servlet::Class::BodyTagSupport),
                "bodyContent",
                "Ljakarta/servlet/jsp/tagext/BodyContent;",
            ) => (
                4,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Servlet(super::servlet::Class::BodyContent)),
                ),
                PROTECTED | crate::java::classfile::TRANSIENT,
            ),
            (Builtin::Servlet(super::servlet::Class::JspWriter), "bufferSize", "I") => {
                (super::writers::OUT, Value::Int, PROTECTED)
            }
            (Builtin::Servlet(super::servlet::Class::JspWriter), "autoFlush", "Z") => {
                (super::writers::OUT + 1, Value::Int, PROTECTED)
            }
            (Builtin::Writer(super::writers::Class::Writer), "lock", "Ljava/lang/Object;") => (
                super::writers::LOCK,
                Value::Ref(self.classes.load_builtin(Builtin::Object)),
                PROTECTED,
            ),
            (
                Builtin::Writer(
                    super::writers::Class::FilterWriter | super::writers::Class::PrintWriter,
                ),
                "out",
                "Ljava/io/Writer;",
            ) => (
                super::writers::OUT,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Writer(super::writers::Class::Writer)),
                ),
                PROTECTED,
            ),
            (Builtin::BufferedInputStream, "buf", "[B") => (
                resource::buffered::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED | crate::java::classfile::VOLATILE,
            ),
            (Builtin::BufferedInputStream, "count", "I") => (
                resource::buffered::COUNT,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::BufferedInputStream, "pos", "I") => (
                resource::buffered::POSITION,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::BufferedInputStream, "markpos", "I") => (
                resource::buffered::MARK,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::BufferedInputStream, "marklimit", "I") => (
                resource::buffered::MARK_LIMIT,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::CharArrayReader), "buf", "[C") => (
                super::documents::array_reader::ARRAY,
                Value::Ref(self.classes.load("[C").ok()?),
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::CharArrayReader), "pos", "I") => (
                super::documents::array_reader::POSITION,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::CharArrayReader), "markedPos", "I") => (
                super::documents::array_reader::MARK,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::CharArrayReader), "count", "I") => (
                super::documents::array_reader::LIMIT,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::ByteArrayInputStream, "buf", "[B") => (
                resource::byte_array::ARRAY,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::ByteArrayInputStream, "pos", "I") => {
                (resource::byte_array::POSITION, Value::Int, PROTECTED)
            }
            (Builtin::ByteArrayInputStream, "mark", "I") => {
                (resource::byte_array::MARK, Value::Int, PROTECTED)
            }
            (Builtin::ByteArrayInputStream, "count", "I") => {
                (resource::byte_array::END, Value::Int, PROTECTED)
            }
            (Builtin::Document(super::documents::Class::ByteArrayOutput), "buf", "[B") => (
                super::documents::streams::BYTE_BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::ByteArrayOutput), "count", "I") => {
                (super::documents::streams::BYTE_COUNT, Value::Int, PROTECTED)
            }
            (Builtin::Writer(super::writers::Class::CharArrayWriter), "buf", "[C") => (
                super::writers::char_array::BUFFER,
                Value::Ref(self.classes.load("[C").ok()?),
                PROTECTED,
            ),
            (Builtin::Writer(super::writers::Class::CharArrayWriter), "count", "I") => {
                (super::writers::char_array::COUNT, Value::Int, PROTECTED)
            }
            (Builtin::DataOutputStream, "written", "I") => {
                (resource::data_output::WRITTEN, Value::Int, PROTECTED)
            }
            (Builtin::Document(super::documents::Class::XmlStreamError), name, descriptor) => {
                let index = match (name, descriptor) {
                    ("location", "Ljavax/xml/stream/Location;") => 5,
                    ("nested", "Ljava/lang/Throwable;") => 6,
                    _ => return None,
                };
                (index, field_type(descriptor, |name| self.classes.load(name)).ok()?, PROTECTED)
            }
            (Builtin::Document(super::documents::Class::StreamTokenizer), "ttype", "I") => (
                super::documents::stream_tokenizer::TTYPE,
                Value::Int,
                PUBLIC,
            ),
            (Builtin::Document(super::documents::Class::StreamTokenizer), "nval", "D") => (
                super::documents::stream_tokenizer::NVAL,
                Value::Double,
                PUBLIC,
            ),
            (
                Builtin::Document(super::documents::Class::StreamTokenizer),
                "sval",
                "Ljava/lang/String;",
            ) => (
                super::documents::stream_tokenizer::SVAL,
                Value::Ref(self.classes.load_builtin(Builtin::String)),
                PUBLIC,
            ),
            (Builtin::Text(super::text::Class::DateFormat), "numberFormat", "Ljava/text/NumberFormat;") => (
                super::text::date_format::NUMBER,
                Value::Ref(self.classes.load_builtin(Builtin::Text(super::text::Class::NumberFormat))),
                PROTECTED,
            ),
            (Builtin::Text(super::text::Class::DateFormat), "calendar", "Ljava/util/Calendar;") => {
                (
                    super::text::date_format::CALENDAR,
                    Value::Ref(
                        self.classes
                            .load_builtin(Builtin::Calendar(super::calendar::Class::Calendar)),
                    ),
                    PROTECTED,
                )
            }
            (
                Builtin::ZipReader(super::zip_reader::Class::DeflaterInput),
                "def",
                "Ljava/util/zip/Deflater;",
            ) => (
                super::zip_reader::inflating::DEF,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Deflater)),
                ),
                PROTECTED | FINAL,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::DeflaterInput), "buf", "[B") => (
                super::zip_reader::inflating::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED | FINAL,
            ),
            (
                Builtin::ZipReader(super::zip_reader::Class::InflaterOutput),
                "inf",
                "Ljava/util/zip/Inflater;",
            ) => (
                super::zip_reader::output::DEF,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Inflater)),
                ),
                PROTECTED | FINAL,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::InflaterOutput), "buf", "[B") => (
                super::zip_reader::output::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED | FINAL,
            ),
            (
                Builtin::ZipReader(super::zip_reader::Class::Deflating),
                "def",
                "Ljava/util/zip/Deflater;",
            ) => (
                super::zip_reader::output::DEF,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Deflater)),
                ),
                PROTECTED,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::Deflating), "buf", "[B") => (
                super::zip_reader::output::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (
                Builtin::ZipReader(super::zip_reader::Class::Inflating),
                "inf",
                "Ljava/util/zip/Inflater;",
            ) => (
                super::zip_reader::inflating::DEF,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Inflater)),
                ),
                PROTECTED,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::Inflating), "buf", "[B") => (
                super::zip_reader::inflating::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::Inflating), "len", "I") => (
                super::zip_reader::inflating::BUFFER_LEN,
                Value::Int,
                PROTECTED,
            ),
            (
                Builtin::ZipReader(super::zip_reader::Class::GzipOutput),
                "crc",
                "Ljava/util/zip/CRC32;",
            ) => (
                super::zip_reader::output::CRC,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Crc)),
                ),
                PROTECTED,
            ),
            (
                Builtin::ZipReader(super::zip_reader::Class::Attributes),
                "map",
                "Ljava/util/Map;",
            ) => (
                super::zip_reader::manifest::attributes::BACKING,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Collections(collections::Class::Map)),
                ),
                PROTECTED,
            ),
            (Builtin::Crypto(super::crypto::Class::InterruptedIo), "bytesTransferred", "I") => {
                (exceptions::io::BYTES_TRANSFERRED, Value::Int, PUBLIC)
            }
            (Builtin::Crypto(super::crypto::Class::SealedObject), "encodedParams", "[B") => {
                (0, Value::Ref(self.classes.load("[B").ok()?), PROTECTED)
            }
            (Builtin::IoException(exceptions::io::Class::InvalidClass), "classname", "Ljava/lang/String;") => (
                exceptions::io::INVALID_CLASS_NAME,
                Value::Ref(self.classes.load_builtin(Builtin::String)),
                PUBLIC,
            ),
            (Builtin::IoException(exceptions::io::Class::OptionalData), "length", "I") => {
                (exceptions::io::OPTIONAL_LENGTH, Value::Int, PUBLIC)
            }
            (
                Builtin::ZipReader(super::zip_reader::Class::GzipInput),
                "crc",
                "Ljava/util/zip/CRC32;",
            ) => (
                super::zip_reader::gzip_input::CRC,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::ZipReader(super::zip_reader::Class::Crc)),
                ),
                PROTECTED,
            ),
            (Builtin::ZipReader(super::zip_reader::Class::GzipInput), "eos", "Z") => {
                (super::zip_reader::gzip_input::EOS, Value::Int, PROTECTED)
            }
            (Builtin::IoException(exceptions::io::Class::OptionalData), "eof", "Z") => {
                (exceptions::io::OPTIONAL_EOF, Value::Int, PUBLIC)
            }
            (
                Builtin::IoException(exceptions::io::Class::WriteAborted),
                "detail",
                "Ljava/lang/Exception;",
            ) => (
                exceptions::io::ABORT_DETAIL,
                Value::Ref(self.classes.load_builtin(Builtin::Exception)),
                PUBLIC,
            ),
            (Builtin::FilterInputStream, "in", "Ljava/io/InputStream;") => (
                resource::filter::IN,
                Value::Ref(self.classes.load_builtin(Builtin::InputStream)),
                PROTECTED | crate::java::classfile::VOLATILE,
            ),
            (Builtin::SequenceInputStream, "e", "Ljava/util/Enumeration;") => (
                resource::sequence::ELEMENTS,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Collections(collections::Class::Enumeration)),
                ),
                if self.classes.target_release() >= 21 {
                    PRIVATE | FINAL
                } else {
                    0
                },
            ),
            (Builtin::SequenceInputStream, "in", "Ljava/io/InputStream;") => (
                resource::sequence::CURRENT,
                Value::Ref(self.classes.load_builtin(Builtin::InputStream)),
                if self.classes.target_release() >= 21 {
                    PRIVATE
                } else {
                    0
                },
            ),
            (Builtin::PushbackInputStream, "buf", "[B") => (
                resource::data_input::pushback::BUFFER,
                Value::Ref(self.classes.load("[B").ok()?),
                PROTECTED,
            ),
            (Builtin::PushbackInputStream, "pos", "I") => (
                resource::data_input::pushback::POSITION,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::Crypto(super::crypto::Class::Signature), "state", "I") => (4, Value::Int, PROTECTED),
            (Builtin::Crypto(super::crypto::Class::SignatureSpi), "appRandom", "Ljava/security/SecureRandom;") => (
                1, Value::Ref(self.classes.load_builtin(Builtin::Crypto(super::crypto::Class::SecureRandom))), PROTECTED,
            ),
            (Builtin::DigestOutputStream, "digest", "Ljava/security/MessageDigest;") => (
                resource::output::DIGEST,
                Value::Ref(self.classes.load_builtin(Builtin::Crypto(super::crypto::Class::MessageDigest))),
                PROTECTED,
            ),
            (Builtin::DigestInputStream, "digest", "Ljava/security/MessageDigest;") => (
                resource::filter::DIGEST,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Crypto(super::crypto::Class::MessageDigest)),
                ),
                PROTECTED,
            ),
            (
                Builtin::Document(
                    super::documents::Class::DomException
                    | super::documents::Class::EventException
                    | super::documents::Class::RangeException
                    | super::documents::Class::LSException,
                ),
                "code",
                "S",
            ) => (super::documents::dom::EXCEPTION_CODE, Value::Int, PUBLIC),
            (
                Builtin::Document(super::documents::Class::CharacterReader),
                "lock",
                "Ljava/lang/Object;",
            ) => (super::documents::READER_LOCK, Value::Ref(OBJECT), PROTECTED),
            (
                Builtin::Document(super::documents::Class::FilterReader),
                "in",
                "Ljava/io/Reader;",
            ) => (
                super::documents::READER_FIELDS,
                Value::Ref(
                    self.classes
                        .load_builtin(Builtin::Document(super::documents::Class::CharacterReader)),
                ),
                PROTECTED,
            ),
            (Builtin::Document(super::documents::Class::CharacterReader), "skipBuffer", "[C") => (
                super::documents::READER_SKIP_BUFFER,
                Value::Ref(self.classes.load("[C").ok()?),
                PRIVATE,
            ),
            (Builtin::Concurrent(concurrent::Class::AtomicInteger), "value", "I") => (
                concurrent::ATOMIC_VALUE,
                Value::Int,
                PRIVATE | crate::java::classfile::VOLATILE,
            ),
            (Builtin::Instant, "seconds", "J") => {
                (super::instant::SECONDS, Value::Long, PRIVATE | FINAL)
            }
            (Builtin::Instant, "nanos", "I") => {
                (super::instant::NANOS, Value::Int, PRIVATE | FINAL)
            }
            (Builtin::Period, "years", "I") => (super::period::YEARS, Value::Int, PRIVATE | FINAL),
            (Builtin::Period, "months", "I") => {
                (super::period::MONTHS, Value::Int, PRIVATE | FINAL)
            }
            (Builtin::Period, "days", "I") => (super::period::DAYS, Value::Int, PRIVATE | FINAL),
            (Builtin::DateTimeParseException, "parsedString", "Ljava/lang/String;") => (
                super::temporal::PARSED_TEXT,
                Value::Ref(self.runtime_string()),
                PRIVATE | FINAL,
            ),
            (
                Builtin::Collections(collections::Class::IllformedLocaleException),
                "_errIdx",
                "I",
            ) => (collections::locale::ERROR_INDEX, Value::Int, PRIVATE),
            (Builtin::DateTimeParseException, "errorIndex", "I") => {
                (super::temporal::ERROR_INDEX, Value::Int, PRIVATE | FINAL)
            }
            (Builtin::Concurrent(concurrent::Class::AtomicLong), "value", "J") => (
                concurrent::ATOMIC_VALUE,
                Value::Long,
                PRIVATE | crate::java::classfile::VOLATILE,
            ),
            (Builtin::Concurrent(concurrent::Class::AtomicIntegerArray), "array", "[I") => (
                concurrent::ATOMIC_VALUE,
                Value::Ref(self.classes.load("[I").ok()?),
                PRIVATE | FINAL,
            ),
            (Builtin::Concurrent(concurrent::Class::AtomicLongArray), "array", "[J") => (
                concurrent::ATOMIC_VALUE,
                Value::Ref(self.classes.load("[J").ok()?),
                PRIVATE | FINAL,
            ),
            (
                Builtin::Concurrent(concurrent::Class::AtomicReferenceArray),
                "array",
                "[Ljava/lang/Object;",
            ) => (
                concurrent::ATOMIC_VALUE,
                Value::Ref(self.classes.load("[Ljava/lang/Object;").ok()?),
                PRIVATE | FINAL,
            ),
            (Builtin::Collections(collections::Class::Uuid), "mostSigBits", "J") => {
                (collections::uuid::MOST, Value::Long, PRIVATE | FINAL)
            }
            (Builtin::Collections(collections::Class::Uuid), "leastSigBits", "J") => {
                (collections::uuid::LEAST, Value::Long, PRIVATE | FINAL)
            }
            (Builtin::Desktop(k @ (super::desktop::Class::IIOParam | super::desktop::Class::ImageReadParam | super::desktop::Class::ImageWriteParam)), name, descriptor) => {
                let (fields, offset) = super::desktop::image_params::declared(k);
                let index = fields.iter().position(|&(_, n, d)| name == n && descriptor == d)?;
                let ty = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                ((offset + index) as u32, ty, PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::SampleModel), name, descriptor) => {
                let (slot, ty) = match (name, descriptor) {
                    ("width", "I") => (0, Value::Int),
                    ("height", "I") => (1, Value::Int),
                    ("numBands", "I") => (5, Value::Int),
                    ("dataType", "I") => (3, Value::Int),
                    _ => return None,
                };
                (slot, ty, PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::ComponentSampleModel), name, descriptor) => {
                let (slot, ty) = match (name, descriptor) {
                    ("bandOffsets", "[I") => (6, Value::Ref(self.classes.load("[I").ok()?)),
                    ("bankIndices", "[I") => (4, Value::Ref(self.classes.load("[I").ok()?)),
                    ("numBands", "I") => (11, Value::Int),
                    ("numBanks", "I") => (8, Value::Int),
                    ("scanlineStride", "I") => (7, Value::Int),
                    ("pixelStride", "I") => (10, Value::Int),
                    _ => return None,
                };
                (slot, ty, PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::ImageTypeSpecifier), name, descriptor) => {
                let (slot, class) = match (name, descriptor) {
                    ("colorModel", "Ljava/awt/image/ColorModel;") => (1, "java/awt/image/ColorModel"),
                    ("sampleModel", "Ljava/awt/image/SampleModel;") => (2, "java/awt/image/SampleModel"),
                    _ => return None,
                };
                (slot, Value::Ref(self.classes.load(class).ok()?), PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::Raster), name, descriptor) => {
                let (slot, ty) = match (name, descriptor) {
                    ("sampleModel", "Ljava/awt/image/SampleModel;") => (11, Value::Ref(self.classes.load("java/awt/image/SampleModel").ok()?)),
                    ("dataBuffer", "Ljava/awt/image/DataBuffer;") => (12, Value::Ref(self.classes.load("java/awt/image/DataBuffer").ok()?)),
                    ("minX", "I") => (9, Value::Int),
                    ("minY", "I") => (10, Value::Int),
                    ("width", "I") => (0, Value::Int),
                    ("height", "I") => (1, Value::Int),
                    ("sampleModelTranslateX", "I") => (6, Value::Int),
                    ("sampleModelTranslateY", "I") => (7, Value::Int),
                    ("numBands", "I") => (13, Value::Int),
                    ("numDataElements", "I") => (14, Value::Int),
                    ("parent", "Ljava/awt/image/Raster;") => (8, Value::Ref(self.classes.load("java/awt/image/Raster").ok()?)),
                    _ => return None,
                };
                (slot, ty, PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::ColorModel), "pixel_bits", "I") => (1, Value::Int, PROTECTED),
            (Builtin::Desktop(super::desktop::Class::ColorModel), "transferType", "I") => (2, Value::Int, PROTECTED),
            (Builtin::Desktop(super::desktop::Class::DataBuffer), name, descriptor) => {
                let (slot, ty) = match (name, descriptor) {
                    ("dataType", "I") => (0, Value::Int),
                    ("size", "I") => (1, Value::Int),
                    ("banks", "I") => (2, Value::Int),
                    ("offsets", "[I") => (3, Value::Ref(self.classes.load("[I").ok()?)),
                    ("offset", "I") => (5, Value::Int),
                    _ => return None,
                };
                (slot, ty, PROTECTED)
            }
            (Builtin::Desktop(super::desktop::Class::GlyphJustificationInfo), name, descriptor) => {
                let (slot, ty) = match (name, descriptor) {
                    ("weight", "F") => (0, Value::Float),
                    ("growAbsorb", "Z") => (1, Value::Int),
                    ("growPriority", "I") => (2, Value::Int),
                    ("growLeftLimit", "F") => (3, Value::Float),
                    ("growRightLimit", "F") => (4, Value::Float),
                    ("shrinkAbsorb", "Z") => (5, Value::Int),
                    ("shrinkPriority", "I") => (6, Value::Int),
                    ("shrinkLeftLimit", "F") => (7, Value::Float),
                    ("shrinkRightLimit", "F") => (8, Value::Float),
                    _ => return None,
                };
                (slot, ty, PUBLIC | FINAL)
            }
            (Builtin::Desktop(super::desktop::Class::QuadFloat), name, "F") => {
                (super::desktop::curve::slot(name, false)?, Value::Float, PUBLIC)
            }
            (Builtin::Desktop(super::desktop::Class::QuadDouble), name, "D") => {
                (super::desktop::curve::slot(name, false)?, Value::Double, PUBLIC)
            }
            (Builtin::Desktop(super::desktop::Class::CubicFloat), name, "F") => {
                (super::desktop::curve::slot(name, true)?, Value::Float, PUBLIC)
            }
            (Builtin::Desktop(super::desktop::Class::CubicDouble), name, "D") => {
                (super::desktop::curve::slot(name, true)?, Value::Double, PUBLIC)
            }
            (super::desktop::line::FLOAT, name, "F") => {
                (super::desktop::line::slot(name)?, Value::Float, PUBLIC)
            }
            (super::desktop::line::DOUBLE, name, "D") => {
                (super::desktop::line::slot(name)?, Value::Double, PUBLIC)
            }
            (super::desktop::arc::FLOAT, name, "F") => {
                (super::desktop::arc::slot(name)?, Value::Float, PUBLIC)
            }
            (super::desktop::arc::DOUBLE, name, "D") => {
                (super::desktop::arc::slot(name)?, Value::Double, PUBLIC)
            }
            (super::desktop::rectangle::ROUND_FLOAT, name, "F") => {
                (super::desktop::rectangle::round_slot(name)?, Value::Float, PUBLIC)
            }
            (super::desktop::rectangle::ROUND_DOUBLE, name, "D") => {
                (super::desktop::rectangle::round_slot(name)?, Value::Double, PUBLIC)
            }
            (super::desktop::rectangle::FLOAT | super::desktop::rectangle::ELLIPSE_FLOAT, name, "F") => {
                (super::desktop::rectangle::slot(name)?, Value::Float, PUBLIC)
            }
            (super::desktop::rectangle::DOUBLE | super::desktop::rectangle::ELLIPSE_DOUBLE, name, "D") => (
                super::desktop::rectangle::slot(name)?,
                Value::Double,
                PUBLIC,
            ),
            (Builtin::Desktop(super::desktop::Class::Image), "accelerationPriority", "F") => (0, Value::Float, PROTECTED),
            (Builtin::Desktop(super::desktop::Class::VolatileImage), "transparency", "I") => (1, Value::Int, PROTECTED),
            (Builtin::Desktop(super::desktop::Class::AWTEventMulticaster), name @ ("a" | "b"), "Ljava/util/EventListener;") =>
                (u32::from(name == "b"), Value::Ref(self.classes.load("java/util/EventListener").ok()?), PROTECTED | FINAL),
            (Builtin::Desktop(super::desktop::Class::Toolkit), "desktopProperties", "Ljava/util/Map;") =>
                (1, Value::Ref(self.classes.load("java/util/Map").ok()?), PROTECTED | FINAL),
            (Builtin::Desktop(super::desktop::Class::Toolkit), "desktopPropsSupport", "Ljava/beans/PropertyChangeSupport;") =>
                (2, Value::Ref(self.classes.load("java/beans/PropertyChangeSupport").ok()?), PROTECTED | FINAL),
            (Builtin::Desktop(super::desktop::Class::FontMetrics), "font", "Ljava/awt/Font;") =>
                (0, Value::Ref(self.classes.load_builtin(Builtin::Desktop(super::desktop::Class::Font))), PROTECTED),
            (Builtin::Desktop(super::desktop::Class::Polygon), name, descriptor) => {
                let (slot, flags) = match (name, descriptor) {
                    ("npoints", "I") => (0, PUBLIC),
                    ("xpoints", "[I") => (1, PUBLIC),
                    ("ypoints", "[I") => (2, PUBLIC),
                    ("bounds", "Ljava/awt/Rectangle;") => (3, PROTECTED),
                    _ => return None,
                };
                (slot, field_type(descriptor, |name| self.classes.load(name)).ok()?, flags)
            }
            (super::desktop::rectangle::OWNER, name, "I") => {
                (super::desktop::rectangle::slot(name)?, Value::Int, PUBLIC)
            }
            (super::desktop::widgets::legacy::OWNER, name, descriptor) => {
                let slot = super::desktop::widgets::legacy::FIELDS.iter().position(|&(_, n, d)| n == name && d == descriptor)?;
                (slot as u32, field_type(descriptor, |name| self.classes.load(name)).ok()?, PUBLIC)
            }
            (owner @ (super::desktop::widgets::bag::MANAGER | super::desktop::widgets::bag::CELL), name, descriptor) => {
                use super::desktop::widgets::bag;
                let fields = if owner == bag::MANAGER {bag::TRACKS} else {bag::FIELDS};
                let slot = fields.iter().position(|&(_, n, d)| n == name && d == descriptor)?;
                (slot as u32, field_type(descriptor, |name| self.classes.load(name)).ok()?, PUBLIC)
            }
            (owner @ (super::desktop::point::DIMENSION | super::desktop::point::INSETS), name, "I") => {
                (super::desktop::point::size_slot(owner, name)?, Value::Int, PUBLIC)
            }
            (Builtin::Desktop(super::desktop::Class::Font), name, descriptor) => {
                let slot = match (name, descriptor) {
                    ("name","Ljava/lang/String;") => 0,
                    ("style","I") => 1,
                    ("pointSize","F") => 2,
                    ("size","I") => 4,
                    _ => return None,
                };
                (slot, field_type(descriptor, |name| self.classes.load(name)).ok()?, PROTECTED)
            }
            (super::desktop::point::OWNER, name, "I") => {
                (super::desktop::point::slot(name)?, Value::Int, PUBLIC)
            }
            (super::desktop::point::FLOAT, name, "F") => {
                (super::desktop::point::slot(name)?, Value::Float, PUBLIC)
            }
            (super::desktop::point::DOUBLE, name, "D") => {
                (super::desktop::point::slot(name)?, Value::Double, PUBLIC)
            }
            (Builtin::Compiler(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (
                Builtin::JndiName(super::jndiname::Class::CompoundName),
                "mySyntax",
                "Ljava/util/Properties;",
            ) => (
                0,
                Value::Ref(self.classes.load("java/util/Properties").ok()?),
                crate::java::classfile::PROTECTED | 0x80,
            ),
            (Builtin::Naming(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (Builtin::Renderable(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (Builtin::Prefs(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (
                Builtin::Crypto(
                    class @ (super::crypto::Class::HttpsConnection
                    | super::crypto::Class::SocketImpl
                    | super::crypto::Class::DatagramSocketImpl),
                ),
                name,
                descriptor,
            ) => {
                let &(index, access, _, _) = class.socket_impl_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (Builtin::Beans(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (super::class_file::handles::KIND, "refKind", "I") => (2, Value::Int, PUBLIC | FINAL),
            (super::class_file::handles::KIND, "isInterface", "Z") => {
                (3, Value::Int, PUBLIC | FINAL)
            }
            (
                Builtin::Transaction(
                    super::transaction::Class::SystemException
                    | super::transaction::Class::XAException,
                ),
                "errorCode",
                "I",
            ) => (super::transaction::ERROR_CODE, Value::Int, PUBLIC),
            (Builtin::Sql(class), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (Builtin::Language(super::language::Class::Management(class)), name, descriptor) => {
                let &(index, access, _, _) = class.instance_fields().iter().find(
                    |&&(_, _, field_name, field_descriptor)| {
                        field_name == name && field_descriptor == descriptor
                    },
                )?;
                let kind = field_type(descriptor, |name| self.classes.load(name)).ok()?;
                (index, kind, access)
            }
            (
                Builtin::CommandLine(super::command_line::Class::UnmatchedQuote),
                "variableName",
                "Ljava/lang/String;",
            ) => (
                super::command_line::VARIABLE_NAME,
                Value::Ref(self.runtime_string()),
                PUBLIC | FINAL,
            ),
            (Builtin::Calendar(super::calendar::Class::Calendar), name, descriptor) => {
                let index = super::calendar::PROTECTED_FIELDS.iter()
                    .position(|&(_, n, d)| n == name && d == descriptor)?;
                let kind = match descriptor {
                    "J" => Value::Long,
                    "Z" => Value::Int,
                    _ => Value::Ref(self.classes.load(descriptor).ok()?),
                };
                (crate::wasm::archive_runtime::calendar::FIELDS + index as u32, kind, PROTECTED)
            }
            (Builtin::Collections(collections::Class::AbstractList), "modCount", "I") => {
                (collections::LIST_MOD_COUNT, Value::Int, PROTECTED)
            }
            (
                Builtin::Collections(collections::Class::Properties),
                "defaults",
                "Ljava/util/Properties;",
            ) => (
                collections::map::PROPERTY_DEFAULTS,
                Value::Ref(owner),
                collections::map::defaults_field_access(self.classes.target_release()),
            ),
            (
                Builtin::Collections(collections::Class::Vector),
                "elementData",
                "[Ljava/lang/Object;",
            ) => (
                collections::vector::ELEMENT_DATA,
                Value::Ref(self.classes.load("[Ljava/lang/Object;").ok()?),
                PROTECTED,
            ),
            (Builtin::Collections(collections::Class::Vector), "elementCount", "I") => {
                (collections::vector::ELEMENT_COUNT, Value::Int, PROTECTED)
            }
            (Builtin::Collections(collections::Class::Vector), "capacityIncrement", "I") => (
                collections::vector::CAPACITY_INCREMENT,
                Value::Int,
                PROTECTED,
            ),
            (Builtin::MissingResourceException, "className", "Ljava/lang/String;") => (
                exceptions::RESOURCE_CLASS,
                Value::Ref(self.runtime_string()),
                PRIVATE,
            ),
            (Builtin::MissingResourceException, "key", "Ljava/lang/String;") => (
                exceptions::RESOURCE_KEY,
                Value::Ref(self.runtime_string()),
                PRIVATE,
            ),
            (
                Builtin::Collections(collections::Class::ResourceBundle),
                "parent",
                "Ljava/util/ResourceBundle;",
            ) => (collections::BUNDLE_PARENT, Value::Ref(owner), PROTECTED),
            _ => return None,
        };
        Some((
            FieldSlot {
                owner,
                receiver: owner,
                index,
                kind,
                is_final: access & FINAL != 0,
                constraint: None,
            },
            access,
        ))
    }

    fn literal_field(
        &self,
        owner: u32,
        reference: &FieldRef,
    ) -> Option<&'static super::declarations::LiteralField> {
        let builtin = self.classes.builtin(owner)?;
        super::declarations::literal_fields(builtin, self.classes.target_release())
            .find(|field| reference.name == field.name && reference.descriptor == field.descriptor)
    }

    fn literal_constant(
        &mut self,
        owner: u32,
        field: &super::declarations::LiteralField,
    ) -> FieldSlot {
        let kind = match &field.value {
            Literal::Number(number) => Value::literal(*number).0,
            Literal::String(units) => self.string_literal(units).0,
            Literal::Class(_) => unreachable!("class tokens are not literal field values"),
        };
        let reference = FieldRef {
            class: self.classes.name(owner).into(),
            name: field.name.into(),
            descriptor: field.descriptor.into(),
        };
        let index = *self.fields.entry(reference).or_insert_with(|| {
            let index = self.globals.len() as u32;
            self.globals.push(kind);
            index
        });
        FieldSlot {
            owner,
            index,
            kind,
            receiver: owner,
            is_final: field.access & FINAL != 0,
            constraint: None,
        }
    }

    fn initialize_literals(&self, owner: u32) -> Vec<W<'static>> {
        let Some(builtin) = self.classes.builtin(owner) else {
            return Vec::new();
        };
        let mut code = Vec::new();
        for field in super::declarations::literal_fields(builtin, self.classes.target_release()) {
            let reference = FieldRef {
                class: self.classes.name(owner).into(),
                name: field.name.into(),
                descriptor: field.descriptor.into(),
            };
            let Some(&slot) = self.fields.get(&reference) else {
                continue;
            };
            let value = match &field.value {
                Literal::Number(number) => Value::literal(*number).1,
                Literal::String(units) => W::Call(self.literal_indices[units.as_slice()]),
                Literal::Class(_) => unreachable!("class tokens are not literal field values"),
            };
            code.extend([value, W::GlobalSet(slot)]);
        }
        code
    }

    fn field_storage(
        &mut self,
        owner: u32,
        file: &crate::java::classfile::ClassFile,
        position: usize,
        reference: &FieldRef,
    ) -> Result<FieldSlot> {
        let field = &file.fields[position];
        let kind = field_type(&field.descriptor, |name| {
            self.classes.verification_type(name)
        })?;
        let index = if field.access & STATIC != 0 {
            if let Some(constant) = field.constant
                && let Literal::String(units) = file.literal(constant)?
            {
                self.string_literal(&units);
            }
            let mut field_ref = reference.clone();
            field_ref.class = file.name.clone();
            field_ref.descriptor.clone_from(&field.descriptor);
            if let Some(&index) = self.fields.get(&field_ref) {
                index
            } else {
                let descriptor = self.classes.original_descriptor(&field.descriptor);
                let name = format!("field/{}/{descriptor}", field.name);
                let index = self.class_global(owner, &name, kind);
                self.fields.insert(field_ref, index);
                index
            }
        } else {
            let local = file.fields[..position]
                .iter()
                .filter(|field| field.access & STATIC == 0)
                .count();
            self.classes.field_index(owner, local)
        };
        Ok(FieldSlot {
            owner,
            index,
            kind,
            receiver: owner,
            is_final: field.access & FINAL != 0,
            constraint: None,
        })
    }

    fn defined_field_storage(
        &mut self,
        owner: u32,
        position: usize,
        write: bool,
    ) -> Result<Definition> {
        let file = self
            .classes
            .file(owner)
            .context("missing runtime-defined field layout")?;
        let field = &file.fields[position];
        let reference = FieldRef {
            class: file.name.clone(),
            name: field.name.clone(),
            descriptor: field.descriptor.clone(),
        };
        let slot = self.field_storage(owner, &file, position, &reference)?;
        let static_field = field.access & STATIC != 0;
        let mut params = Vec::new();
        let mut code = Vec::new();
        if !static_field {
            params.push(Value::Ref(OBJECT));
            code.extend([W::LocalGet(0), W::RefCastNonNull(HeapType::Concrete(owner))]);
        }
        if write {
            code.push(W::LocalGet(params.len() as u32));
            code.extend(narrow(&field.descriptor));
            params.push(slot.kind);
        }
        code.extend([
            match (static_field, write) {
                (true, false) => W::GlobalGet(slot.index),
                (true, true) => W::GlobalSet(slot.index),
                (false, false) => W::StructGet {
                    struct_type_index: owner,
                    field_index: slot.index,
                },
                (false, true) => W::StructSet {
                    struct_type_index: owner,
                    field_index: slot.index,
                },
            },
            W::End,
        ]);
        Ok(Definition::Method(
            Signature {
                params,
                result: (!write).then_some(slot.kind),
            },
            Body::new([], code),
        ))
    }

    fn system_stream(
        &mut self,
        class: u32,
        reference: &FieldRef,
        is_static: bool,
        write: bool,
    ) -> Result<Option<FieldSlot>> {
        if self.classes.builtin(class) != Some(Builtin::System) {
            return Ok(None);
        }
        let slot = match (reference.name.as_str(), reference.descriptor.as_str()) {
            ("out", "Ljava/io/PrintStream;") => self.system_stream_slot(class, 0),
            ("err", "Ljava/io/PrintStream;") => self.system_stream_slot(class, 1),
            ("in", "Ljava/io/InputStream;") => {
                let stream = self.classes.load_builtin(Builtin::InputStream);
                FieldSlot {
                    owner: class,
                    index: self.standard_input()?.index,
                    kind: Value::Ref(stream),
                    receiver: class,
                    is_final: true,
                    constraint: None,
                }
            }
            _ => return Ok(None),
        };
        check_static_final_field("java/lang/System", &reference.name, is_static, write)?;
        Ok(Some(slot))
    }

    pub(super) fn standard_input(&mut self) -> Result<resource::buffered::InputField> {
        if let Some(input) = self.standard_input {
            return Ok(input);
        }
        let input = resource::buffered::InputField::new(self)?;
        self.standard_input = Some(input);
        Ok(input)
    }

    pub(super) fn standard_line_input(&mut self) -> u32 {
        if let Some(input) = self.standard_line_input {
            return input;
        }
        let kind =
            self.builtin_instance(Builtin::Document(super::documents::Class::BufferedReader));
        let input = self.builtin_global("java/lang/IO/buffered-reader", Value::Ref(kind));
        self.standard_line_input = Some(input);
        input
    }

    pub(super) fn standard_output(&mut self) -> (u32, u32) {
        let class = self.classes.load_builtin(Builtin::System);
        let stream = self.system_stream_slot(class, 0);
        (self.initialize(class), stream.index)
    }

    fn publish_standard_stream(&mut self, code: &mut Vec<W<'static>>) {
        if self.classes.shared_builtin_state() {
            self.request(Task::StandardStreamDelegate);
            code.extend([
                W::LocalGet(0),
                W::Call(self.import(Import::PublishStandardStream)),
            ]);
        }
    }

    pub fn standard_error(&mut self) -> (u32, u32) {
        let class = self.classes.load_builtin(Builtin::System);
        let stream = self.system_stream_slot(class, 1);
        (self.initialize(class), stream.index)
    }

    fn system_stream_slot(&mut self, class: u32, slot: usize) -> FieldSlot {
        let stream = self.builtin_instance(Builtin::PrintStream);
        let kind = Value::Ref(stream);
        let index = if let Some(index) = self.streams[slot] {
            index
        } else {
            let (name, initialized) = [
                ("java/lang/System/out", "java/lang/System/out-initialized"),
                ("java/lang/System/err", "java/lang/System/err-initialized"),
            ][slot];
            let index = self.builtin_global(name, kind);
            self.streams[slot] = Some(index);
            self.streams_initialized[slot] = Some(self.builtin_global(initialized, Value::Int));
            index
        };
        FieldSlot {
            owner: class,
            index,
            kind,
            receiver: class,
            is_final: true,
            constraint: None,
        }
    }

    fn object_constant_field(
        &mut self,
        owner: u32,
        reference: &FieldRef,
        is_static: bool,
        write: bool,
    ) -> Result<Option<FieldSlot>> {
        let Some(builtin) = self.classes.builtin(owner) else {
            return Ok(None);
        };
        if !object_constants(builtin, self.classes.target_release())
            .is_some_and(|names| names.contains(&reference.name.as_str()))
            || reference.descriptor
                != super::declarations::object_descriptor(builtin, &reference.name)
        {
            return Ok(None);
        }
        check_static_final_field(builtin.name(), &reference.name, is_static, write)?;
        Ok(Some(self.object_constant(builtin, &reference.name)))
    }

    pub fn object_constant(&mut self, builtin: Builtin, name: &str) -> FieldSlot {
        let name = if builtin == Builtin::NioPath(super::filesystem::path::Class::AclPermission) {
            super::filesystem::path::acl::canonical(name)
        } else if builtin == Builtin::LocalTime && name == "MIDNIGHT" {
            "MIN"
        } else if builtin == Builtin::Desktop(super::desktop::Class::PageMediaType) {
            super::desktop::attributes::media_name(name)
        } else if builtin == super::desktop::color::CLASS {
            super::desktop::color::constant_name(name).unwrap_or(name)
        } else {
            name
        };
        let constant_type = object_constant_declared_type(builtin, name);
        let owner = if builtin == resource::serialization::CONSTANTS
            || builtin == Builtin::Unsupported(super::unsupported::Class::Handler)
            || builtin == Builtin::Document(super::documents::Class::Value)
            || builtin == Builtin::Language(super::language::Class::Template)
        {
            self.classes.load_builtin(builtin)
        } else {
            self.builtin_instance(builtin)
        };
        let reference = FieldRef {
            class: builtin.name().into(),
            name: name.into(),
            descriptor: super::declarations::object_descriptor(builtin, name),
        };
        let kind = if reference.descriptor.starts_with('[') {
            Value::Ref(
                self.classes
                    .load(&reference.descriptor)
                    .expect("platform constant array"),
            )
        } else {
            Value::Ref(self.classes.load_builtin(constant_type))
        };
        let index = if let Some(&index) = self.fields.get(&reference) {
            index
        } else {
            // The initializer tests the first slot for null. Share the entire
            // group so an already initialized constant never masks local slots.
            let index = self.builtin_global(&format!("{}/{name}", builtin.name()), kind);
            self.fields.insert(reference, index);
            index
        };
        FieldSlot {
            owner,
            index,
            kind,
            receiver: owner,
            is_final: true,
            constraint: None,
        }
    }

    pub(super) fn check_class_access(&mut self, from: u32, target: u32) -> Result<()> {
        let Some(target) = self.classes.array_element_class(target) else {
            return Ok(());
        };
        self.record_hierarchy_operand(from, target);
        let result = self.classes.check_type_access(
            self.classes.name(self.classes.defining_class(from)),
            target,
            super::classes::TypeAccess::Reference,
        );
        if let Err(error) = &result
            && self.defer_module_access(from, target, error)
        {
            return Ok(());
        }
        result
    }

    fn member_access_allowed(
        &mut self,
        from: u32,
        owner: u32,
        flags: u16,
        same_package: Option<bool>,
    ) -> std::result::Result<bool, NestHostFailure> {
        if flags & PUBLIC != 0 || from == owner {
            return Ok(true);
        }
        if flags & PRIVATE != 0 {
            let caller = self.classes.resolve_nest_host(from)?;
            return Ok(caller == self.classes.resolve_nest_host(owner)?);
        }
        Ok(
            same_package.unwrap_or_else(|| self.same_package(from, owner))
                || flags & PROTECTED != 0 && self.classes.is_subclass(from, owner),
        )
    }

    fn check_member_access(
        &mut self,
        from: u32,
        owner: u32,
        flags: u16,
        name: &str,
        descriptor: &str,
    ) -> Result<()> {
        if self
            .member_access_allowed(from, owner, flags, None)
            .map_err(|failure| {
                anyhow::Error::new(LinkageFailure::with_message(
                    Builtin::NoClassDefFoundError,
                    format_args!("{failure}"),
                ))
                .context(failure)
            })?
        {
            return Ok(());
        }
        let release = self.classes.target_release();
        let caller = self.classes.binary_name(from);
        let class = self.classes.binary_name(owner);
        let member = if descriptor.starts_with('(') {
            let descriptor = self.classes.original_descriptor(descriptor);
            let signature = method_display(release, &class, name, &descriptor)?;
            format!("method {signature}")
        } else {
            format!("field {class}.{name}")
        };
        let message = if release == 8 {
            format!("tried to access {member} from class {caller}")
        } else {
            let visibility = if flags & PRIVATE != 0 {
                "private "
            } else if flags & PROTECTED != 0 {
                "protected "
            } else {
                ""
            };
            let context = self.classes.member_access_context(from, owner);
            format!("class {caller} tried to access {visibility}{member}{context}")
        };
        Err(
            LinkageFailure::with_message(Builtin::IllegalAccessError, format_args!("{message}"))
                .into(),
        )
    }

    fn protected_receiver(
        &self,
        from: u32,
        symbolic: u32,
        owner: u32,
        flags: u16,
        name: &str,
    ) -> Result<u32> {
        if flags & PROTECTED != 0 && !self.same_package(from, owner) {
            // The verifier requires a receiver compatible with both the symbolic
            // reference and the accessing subclass.
            if self.classes.is_subclass(symbolic, from) {
                Ok(symbolic)
            } else {
                ensure!(
                    self.classes.is_subclass(from, symbolic),
                    "incompatible protected receiver for {name}"
                );
                Ok(from)
            }
        } else {
            Ok(symbolic)
        }
    }

    fn same_package(&self, left: u32, right: u32) -> bool {
        let (left, right) = (self.classes.name(left), self.classes.name(right));
        package(left) == package(right) && self.classes.same_defining_loader(left, right)
    }

    pub fn same_runtime_package(&self, left: u32, right: u32) -> bool {
        self.same_package(left, right)
            && self.caller_loader_scope(left) == self.caller_loader_scope(right)
    }

    pub(super) fn allocated_receivers(&self) -> Vec<Vec<u32>> {
        let mut receivers = vec![Vec::new(); self.classes.count() as usize];
        // Allocated classes are ordered by layout id. Keep that order when
        // selecting targets, including when an interface is inherited twice.
        for &class in &self.allocated {
            for receiver in self.classes.ancestors(class) {
                if receiver == class || !self.classes.is_interface(receiver) {
                    receivers[receiver as usize].push(class);
                }
            }
            for &receiver in self.classes.superinterfaces(class) {
                if receiver != class && self.classes.is_interface(receiver) {
                    receivers[receiver as usize].push(class);
                }
            }
        }
        receivers
    }

    fn expand_virtual_calls(&mut self, deferred: &HashMap<u32, anyhow::Error>) -> Result<()> {
        let calls: Vec<_> = self
            .queue
            .iter()
            .enumerate()
            .filter(|(index, _)| !deferred.contains_key(&(*index as u32)))
            .filter_map(|(_, task)| match task {
                Task::Virtual(call) => Some(call.clone()),
                _ => None,
            })
            .collect();
        let mut allocated_receivers = Vec::new();
        let mut indexed_allocations = None;
        let mut array_candidates = HashMap::new();
        let mut candidate_state = None;
        for call in calls {
            // New dispatch targets can allocate exceptions while expanding these calls.
            let allocations = self.allocated.len();
            let interface = self.classes.is_interface(call.receiver);
            let array_receiver = call.receiver == OBJECT
                || self
                    .classes
                    .builtin(call.receiver)
                    .is_some_and(Builtin::is_marker);
            let assignable = if array_receiver || self.classes.component(call.receiver).is_some() {
                // Array covariance and the reference-array layout require the
                // complete array universe as well as explicitly allocated classes.
                let state = (
                    allocations,
                    self.classes.count(),
                    self.dynamic_arrays.map(|arrays| arrays.heap),
                );
                if candidate_state != Some(state) {
                    array_candidates.clear();
                    candidate_state = Some(state);
                }
                array_candidates
                    .entry(call.receiver)
                    .or_insert_with(|| {
                        let arrays = array_receiver.then_some(()).into_iter().flat_map(|_| {
                            self.classes
                                .java_types()
                                .filter(|&class| self.classes.component(class).is_some())
                                .chain(self.dynamic_arrays.map(|arrays| arrays.heap))
                        });
                        self.allocated
                            .iter()
                            .copied()
                            .chain(arrays)
                            .filter(|&class| self.classes.is_assignable(class, call.receiver))
                            .collect::<Vec<_>>()
                    })
                    .as_slice()
            } else {
                if indexed_allocations != Some(allocations) {
                    allocated_receivers = self.allocated_receivers();
                    indexed_allocations = Some(allocations);
                }
                allocated_receivers
                    .get(call.receiver as usize)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
            };
            let implementations = self.implementations.get(&call);
            let candidates: Vec<_> = assignable
                .iter()
                .copied()
                .filter(|class| implementations.is_none_or(|targets| !targets.contains_key(class)))
                .collect();
            let owner = self.classes.load(&call.method.class)?;
            let overridable = self.find_method(owner, &call.method, true)?.access & PRIVATE == 0;
            for class in candidates {
                if self.local_archive_dispatch(call.receiver, class)
                    && self.classes.shared_mirrors()
                    && self.classes.archive_key(class).is_some()
                {
                    self.request(Task::ArchiveClassId(class));
                }
                if overridable && owner != OBJECT && self.interception.contexts.contains_key(&class)
                {
                    let body = self.request(Task::InvocationContext(class, call.method.clone()));
                    self.implementations
                        .entry(call.clone())
                        .or_default()
                        .insert(class, DispatchTarget::Method(body));
                    continue;
                }
                if overridable
                    && let Some((owner, method)) =
                        self.proxies
                            .method(class, &call.method.name, &call.method.descriptor, self)
                {
                    let target = DispatchTarget::Method(
                        self.request(Task::ProxyInvoke(class, owner, method)),
                    );
                    self.implementations
                        .entry(call.clone())
                        .or_default()
                        .insert(class, target);
                    continue;
                }
                if overridable
                    && let Some(method) = self
                        .annotation_instances
                        .proxy(class)
                        .and_then(|proxy| proxy.method(&call.method))
                {
                    let target =
                        DispatchTarget::Method(self.request(Task::AnnotationInvoke(class, method)));
                    self.implementations
                        .entry(call.clone())
                        .or_default()
                        .insert(class, target);
                    continue;
                }
                if overridable
                    && let Some(index) = self
                        .lambdas
                        .get(&class)
                        .and_then(|lambda| lambda.method(&call.method))
                {
                    let target =
                        DispatchTarget::Method(self.request(Task::LambdaInvoke(class, index)));
                    self.implementations
                        .entry(call.clone())
                        .or_default()
                        .insert(class, target);
                    continue;
                }
                if overridable
                    && owner != OBJECT
                    && let Some(&(factory, produced)) = self.client_factories.get(&class)
                {
                    if let Some((client, method)) =
                        self.decorated_client_target(class, factory, &call)?
                    {
                        let invoke =
                            self.request(Task::ClientInvoke(client, method, call.method.clone()));
                        self.implementations
                            .entry(call.clone())
                            .or_default()
                            .insert(class, DispatchTarget::Method(invoke));
                        continue;
                    }
                    let target = if produced {
                        // The actual product can implement the declared interface
                        // or override methods of the declared return class.
                        DispatchTarget::Method(self.request(Task::Virtual(call.clone())))
                    } else {
                        let parent = self.classes.parent(class).expect("client proxy parent");
                        self.virtual_target_from(
                            parent,
                            owner,
                            interface,
                            &call.method,
                            call.origin,
                        )?
                    };
                    if let DispatchTarget::Method(method) = target {
                        let method = self.intercept_method(class, method, &call.method);
                        let invoke =
                            self.request(Task::ClientInvoke(factory, method, call.method.clone()));
                        self.implementations
                            .entry(call.clone())
                            .or_default()
                            .insert(class, DispatchTarget::Method(invoke));
                        continue;
                    }
                }
                if overridable && let Some(target) = self.direct_decorator_target(class, &call.method) {
                    self.implementations.entry(call.clone()).or_default()
                        .insert(class, DispatchTarget::Method(target));
                    continue;
                }
                let mut target =
                    self.virtual_target_from(class, owner, interface, &call.method, call.origin)?;
                if overridable && let DispatchTarget::Method(method) = target {
                    target =
                        DispatchTarget::Method(self.intercept_method(class, method, &call.method));
                }
                self.implementations
                    .entry(call.clone())
                    .or_default()
                    .insert(class, target);
            }
        }
        Ok(())
    }

    fn virtual_target(
        &mut self,
        class: u32,
        owner: u32,
        interface: bool,
        reference: &MethodRef,
    ) -> Result<DispatchTarget> {
        self.virtual_target_from(class, owner, interface, reference, VirtualOrigin::Bytecode)
    }

    fn virtual_target_from(
        &mut self,
        class: u32,
        owner: u32,
        interface: bool,
        reference: &MethodRef,
        origin: VirtualOrigin,
    ) -> Result<DispatchTarget> {
        let release = self.classes.target_release();
        let accessor = origin == VirtualOrigin::Accessor;
        let failure = match self.select_virtual(class, owner, reference)? {
            Ok(method)
                if interface
                    && method.access & PUBLIC == 0
                    && (method.access & PRIVATE == 0 || release == 8) =>
            {
                if release >= 21 {
                    let helper = self.request(Task::ResolvedAccessError);
                    if accessor {
                        return Ok(DispatchTarget::ThrowingMethod(helper));
                    }
                }
                let message = method_display(
                    release,
                    &self.classes.binary_name(class),
                    &reference.name,
                    &self.classes.original_descriptor(&reference.descriptor),
                )?;
                return Ok(DispatchTarget::Exception(
                    self.exception(Builtin::IllegalAccessError),
                    Some(concat::word(&message, self)),
                ));
            }
            Ok(method) if method.access & ABSTRACT != 0 => None,
            Ok(method) => {
                return Ok(DispatchTarget::Method(
                    self.request(Task::Method(method.method)),
                ));
            }
            Err(error) => Some(error),
        };
        if matches!(failure, None | Some(Builtin::AbstractMethodError))
            && let Some(method) = self.decorator_target(class, reference)?
        {
            return Ok(DispatchTarget::Method(method));
        }
        // These HotSpot releases report a missing itable entry even when
        // invokevirtual would run the VM-generated throwing method.
        let missing = interface && matches!(release, 11 | 17 | 21);
        let error = if missing {
            Builtin::AbstractMethodError
        } else {
            failure.unwrap_or(Builtin::AbstractMethodError)
        };
        let exception = self.exception(error);
        if self.classes.file(class).is_none() {
            return Ok(DispatchTarget::Exception(exception, None));
        }
        let name = &reference.name;
        let descriptor = self.classes.original_descriptor(&reference.descriptor);
        let receiver = self.classes.binary_name(class);
        let candidates = if failure.is_some() {
            self.inherited_interface_methods(class, reference, false)
        } else {
            Vec::new()
        };
        let stub = candidates.iter().any(|m| m.access & ABSTRACT == 0);
        let message = if error == Builtin::IncompatibleClassChangeError {
            // Visit superclass interfaces first and preserve declaration order.
            let mut defaults: HashSet<_> = self
                .maximal_defaults(&candidates)
                .map(|m| m.owner)
                .collect();
            let mut pending: Vec<_> = self.classes.ancestors(class).collect();
            let mut seen = HashSet::new();
            let mut names = Vec::new();
            while let Some(id) = pending.pop() {
                if seen.insert(id) {
                    if defaults.remove(&id) {
                        names.push(format!("{}.{name}", self.classes.name(id)));
                    }
                    pending.extend(self.classes.interfaces(id).iter().rev().copied());
                }
            }
            format!("Conflicting default methods: {}", names.join(" "))
        } else if stub && !missing {
            format!(
                "Method {}.{name}{descriptor} is abstract",
                self.classes.name(class)
            )
        } else if accessor && interface {
            // Method-handle invocation has no invokeinterface constant-pool
            // site from which to derive a detailed missing-implementation error.
            return Ok(DispatchTarget::Exception(exception, None));
        } else if release == 8 {
            format!("{receiver}.{name}{descriptor}")
        } else {
            let resolved = self.find_method(owner, reference, true)?;
            let modifier = if resolved.access & ABSTRACT != 0 {
                "abstract "
            } else {
                ""
            };
            let kind = if self.classes.is_interface(owner) {
                "interface"
            } else {
                "abstract class"
            };
            let signature = method_signature_text(name, &descriptor)?;
            let declaring = self.classes.binary_name(owner);
            let detail = format!("'{modifier}{signature}' of {kind} {declaring}.");
            if accessor {
                format!("Missing implementation of resolved method {detail}")
            } else {
                format!(
                    "Receiver class {receiver} does not define or inherit an implementation of the resolved method {detail}"
                )
            }
        };
        let message = concat::word(&message, self);
        Ok(if stub {
            // A separate Wasm frame preserves the receiver's source file
            // without attributing a bytecode line to a VM-generated method.
            // Older itables resolve the reference but fail before entering the stub.
            DispatchTarget::ThrowingMethod(self.request(Task::ThrowingDefault {
                class: (!missing).then_some(class),
                name: name.clone(),
                exception,
                message,
            }))
        } else {
            DispatchTarget::Exception(exception, Some(message))
        })
    }

    fn select_virtual(
        &self,
        class: u32,
        base: u32,
        method: &MethodRef,
    ) -> Result<std::result::Result<MethodSlot, Builtin>> {
        let resolved = self.find_method(base, method, true)?;
        if resolved.access & PRIVATE != 0 {
            return Ok(Ok(resolved));
        }
        let interface = self.classes.is_interface(base);
        let path: Vec<_> = self
            .classes
            .ancestors(class)
            .take_while(|&owner| owner != base)
            .collect();
        let mut overrides = vec![resolved];
        // Java 8 considers a private instance method during interface lookup
        // and checks its visibility before falling back to a default.
        let legacy_lookup = interface && self.classes.target_release() == 8;
        for owner in path.into_iter().rev() {
            if let Some(candidate) = self.declared_method(owner, method)
                && candidate.access & STATIC == 0
                && (legacy_lookup || candidate.access & PRIVATE == 0)
            {
                let mut can_override = false;
                for previous in &overrides {
                    if previous.access & PRIVATE != 0 {
                        continue;
                    }
                    if previous.access & (PUBLIC | PROTECTED) == 0
                        && !self.same_package(previous.owner, owner)
                    {
                        continue;
                    }
                    ensure!(
                        previous.access & FINAL == 0,
                        "{} overrides a final method",
                        candidate.method.class
                    );
                    can_override = true;
                }
                if can_override {
                    overrides.push(candidate);
                }
            }
        }
        if interface && overrides.len() == 1 {
            let candidates = self.inherited_interface_methods(class, method, false);
            Ok(self.default_method(&candidates).cloned())
        } else {
            Ok(Ok(overrides.pop().unwrap()))
        }
    }

    fn initialization(&mut self, class: u32) -> Result<Definition> {
        self.check_class_verification(class);
        if self.verification_failures.contains_key(&class) {
            return Ok(Definition::Initializer {
                class,
                packages: Vec::new(),
                state: None,
                prerequisites: Vec::new(),
                has_constants: false,
                body: None,
                failure: None,
            });
        }
        if self.classes.target_release() >= 9
            && self.classes.builtin(class)
                == Some(Builtin::Collections(
                    collections::Class::PropertyResourceBundle,
                ))
        {
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: None,
                },
                Body::new(
                    [],
                    vec![
                        W::Call(self.import(Import::InitializePropertyBundle)),
                        W::End,
                    ],
                ),
            ));
        }
        if self.classes.builtin(class) == Some(Builtin::System) {
            return Ok(Definition::System(
                self.classes.load_builtin(Builtin::PrintStream),
                self.import(Import::ConfigureConsole),
            ));
        }
        if let Some(builtin) = self.classes.builtin(class)
            && let Some(names) = object_constants(builtin, self.classes.target_release())
        {
            let initialized = self.object_constant(builtin, names[0]).index;
            let mut code = vec![
                W::GlobalGet(initialized),
                W::RefIsNull,
                W::If(BlockType::Empty),
            ];
            for (ordinal, &name) in names.iter().enumerate().rev() {
                if builtin == super::desktop::color::CLASS
                    && super::desktop::color::constant_name(name) != Some(name)
                {
                    continue;
                }
                let field = self.object_constant(builtin, name).index;
                if let Builtin::Desktop(kind) = builtin
                    && super::desktop::attributes::constants(kind).is_some()
                {
                    if super::desktop::attributes::media_name(name) != name
                        && kind == super::desktop::Class::PageMediaType
                    {
                        continue;
                    }
                    super::desktop::attributes::initialize(kind, name, ordinal, self, &mut code);
                } else if builtin == super::desktop::alpha::CLASS {
                    code.extend([W::I32Const(ordinal as i32 + 1), W::F32Const(1f32.into()), W::StructNew(self.builtin_instance(builtin))]);
                } else if builtin == Builtin::Desktop(super::desktop::Class::ComponentOrientation) {
                    let bits = match name {
                        "RIGHT_TO_LEFT" => 2,
                        "LEFT_TO_RIGHT" => 6,
                        _ => 7,
                    };
                    code.extend([W::I32Const(bits), W::StructNew(self.builtin_instance(builtin))]);
                } else if builtin.name() == "jakarta/ws/rs/core/MediaType" {
                    super::rest::initialize_media_type(name, class, self, &mut code)?;
                } else if builtin == Builtin::Process(super::process::Class::Redirect) {
                    super::process::constant(name, self, &mut code);
                } else if builtin == Builtin::Language(super::language::Class::UnicodeBlock) {
                    code.extend([
                        W::Call(super::concat::word(name, self)),
                        W::StructNew(self.builtin_instance(builtin)),
                    ]);
                } else if builtin == super::filesystem::path::descriptor::KIND {
                    super::filesystem::path::descriptor::standard(name, self, &mut code);
                } else if builtin == resource::serialization::DESCRIPTOR {
                    let array = self.classes.load(resource::serialization::FIELD_ARRAY)?;
                    code.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
                } else if builtin == resource::serialization::CONSTANTS {
                    resource::serialization::permission_constant(class, name, self, &mut code)?;
                } else if let Builtin::ClassFileApi(kind) = builtin
                    && let Some(implementation) = kind.transform_impl()
                {
                    code.push(W::StructNewDefault(self.builtin_instance(implementation)));
                } else if builtin == super::class_file::constants::OWNER {
                    super::class_file::constants::emit(name, self, &mut code)?;
                } else if let Builtin::CdiLiteral(k) = builtin {
                    super::cdiliteral::emit_constant(k, name, self, &mut code)?;
                } else if let Builtin::PrintDoc(k) = builtin {
                    super::printdoc::emit_constant(k, name, self, &mut code)?;
                } else if let Builtin::PrintAttr(k) = builtin {
                    super::printattr::emit_constant(k, name, self, &mut code)?;
                } else if builtin == Builtin::Unsupported(super::unsupported::Class::Unsafe) {
                    code.push(W::StructNewDefault(self.builtin_instance(builtin)));
                } else if builtin == Builtin::Unsupported(super::unsupported::Class::Handler) {
                    let handler = self.builtin_instance(Builtin::Unsupported(
                        super::unsupported::Class::NativeHandler,
                    ));
                    code.push(W::StructNewDefault(handler));
                } else if let Builtin::Midi(k) = builtin {
                    super::midi::emit_constant(k, name, self, &mut code)?;
                } else if let Builtin::Sampled(k) = builtin {
                    super::sampled::emit_constant(k, name, self, &mut code)?;
                } else if let Builtin::Accessibility(kind) = builtin {
                    super::accessibility::emit_constant(kind, name, self, &mut code)?;
                } else if let Builtin::ImageSpi(kind) = builtin {
                    let stream = self.classes.load_builtin(Builtin::ImageStream(
                        if kind == super::imagespi::Class::ImageReaderSpi {
                            super::imagestream::Class::ImageInputStream
                        } else {
                            super::imagestream::Class::ImageOutputStream
                        },
                    ));
                    code.extend([
                        W::Call(self.class_mirror(stream).1),
                        W::ArrayNewFixed {
                            array_type_index: self.classes.load("[Ljava/lang/Class;")?,
                            array_size: 1,
                        },
                    ]);
                } else if matches!(
                    builtin,
                    Builtin::BeanContext(super::beancontext::Class::Context)
                        | Builtin::Servlet(super::servlet::Class::TagData)
                ) {
                    code.push(W::StructNewDefault(self.builtin_instance(Builtin::Object)));
                } else if builtin == super::filesystem::path::watch::STANDARD {
                    super::filesystem::path::watch::constant(name, ordinal, self, &mut code);
                } else if builtin == Builtin::Collections(collections::Class::BundleControl) {
                    collections::resource_bundle::control::format_list(name, self, &mut code)?;
                } else if builtin == Builtin::Language(super::language::Class::FormatProcessor) {
                    let locale = Builtin::Collections(collections::Class::Locale);
                    let root = self.object_constant(locale, "ROOT");
                    let locale_class = self.classes.load_builtin(locale);
                    code.extend([
                        W::Call(self.initialize(locale_class)),
                        W::GlobalGet(root.index),
                        W::StructNew(class),
                    ]);
                } else if builtin == Builtin::Language(super::language::Class::Template) {
                    code.extend([
                        W::I32Const(i32::from(name == "RAW")),
                        W::RefNull(NULL_REF),
                        W::StructNew(self.builtin_instance(Builtin::Language(
                            super::language::Class::TemplateProcessorImpl,
                        ))),
                    ]);
                } else if builtin == concurrent::thread_pool::FORK_POOL {
                    code.push(W::StructNewDefault(
                        self.builtin_instance(concurrent::thread_pool::DEFAULT_FORK_FACTORY),
                    ));
                } else if builtin == Builtin::Collections(collections::Class::ImmutableCollections)
                {
                    collections::empty::emit_empty_list(name, self, &mut code)?;
                } else if let Builtin::Collections(class) = builtin
                    && let Some((_, implementation)) =
                        collections::empty::constant_types(class, name)
                {
                    let implementation =
                        self.builtin_instance(Builtin::Collections(implementation));
                    code.push(W::StructNewDefault(implementation));
                } else if builtin == super::language::comparator::order::REVERSE_NATURAL {
                    code.push(W::StructNewDefault(self.builtin_instance(builtin)));
                } else if builtin == Builtin::String {
                    let comparator =
                        self.builtin_instance(super::language::comparator::order::CASE_INSENSITIVE);
                    code.push(W::StructNewDefault(comparator));
                } else if builtin == Builtin::ZipReader(super::zip_reader::Class::AttributeName) {
                    super::zip_reader::manifest::attributes::emit_constant(
                        class, ordinal, self, &mut code,
                    );
                } else if builtin == Builtin::Wrapper(Primitive::Boolean) {
                    code.extend([
                        W::I32Const(i32::from(name == "TRUE")),
                        W::Call(self.wrapper_factory(Primitive::Boolean)),
                    ]);
                } else if matches!(
                    builtin,
                    Builtin::LocalDate(
                        super::local_date::Class::MinguoChronology
                            | super::local_date::Class::HijrahChronology
                            | super::local_date::Class::JapaneseChronology
                            | super::local_date::Class::ThaiBuddhistChronology
                    )
                ) {
                    code.push(W::StructNewDefault(self.builtin_instance(builtin)));
                } else if builtin == Builtin::LocalDate(super::local_date::Class::JapaneseEra) {
                    code.extend([
                        W::I32Const(ordinal as i32 - 1),
                        W::Call(super::concat::word(
                            super::local_date::JAPANESE_NAMES[ordinal],
                            self,
                        )),
                        W::StructNew(self.builtin_instance(builtin)),
                    ]);
                } else if builtin == Builtin::LocalDate(super::local_date::Class::Date) {
                    self.builtin_instance(builtin);
                    super::local_date::emit_constant(class, name, &mut code);
                } else if builtin == Builtin::LocalTime {
                    super::local_time::emit_constant(class, name, &mut code);
                } else if builtin == Builtin::Sasl(super::sasl::Class::AuthStatus) {
                    super::sasl::authentication::emit_status(name, self, &mut code);
                } else if builtin == Builtin::Login(super::login::Class::Flag) {
                    super::login::emit_constant(name, self, &mut code);
                } else if builtin == Builtin::Jgss(super::jgss::Class::Name) {
                    super::jgss::emit_constant(name, self, &mut code)?;
                } else if matches!(
                    builtin,
                    Builtin::Datatype(super::datatype::Class::Constants)
                        | Builtin::Xpath(super::xpath::Class::Constants)
                ) {
                    super::xml_constants::emit(builtin, name, self, &mut code);
                } else if builtin == Builtin::Foreign(super::foreign::Class::Segment) {
                    code.extend([
                        W::I64Const(0),
                        W::Call(super::instant::static_call(
                            class,
                            builtin,
                            "ofAddress",
                            "(J)Ljava/lang/foreign/MemorySegment;",
                            self,
                        )?),
                    ]);
                } else if builtin == Builtin::Foreign(super::foreign::Class::Value) {
                    super::foreign::layouts::constant(name, self, &mut code);
                } else if builtin == Builtin::Desktop(super::desktop::Class::Dialog) {
                    let value = self.object_constant(
                        Builtin::Desktop(super::desktop::Class::ModalityType),
                        "APPLICATION_MODAL",
                    );
                    code.extend([W::Call(self.initialize(value.owner)), W::GlobalGet(value.index)]);
                } else if builtin == super::desktop::color::CLASS {
                    super::desktop::color::constant(name, class, &mut code);
                } else if builtin == super::desktop::color::SYSTEM {
                    super::desktop::color::system_constant(ordinal, class, &mut code);
                } else if matches!(
                    builtin,
                    super::desktop::jpeg::QUANT | super::desktop::jpeg::HUFF
                ) {
                    super::desktop::jpeg::constant(builtin, ordinal, self, &mut code)?;
                } else if builtin == super::desktop::font::HINTS {
                    super::desktop::font::hints::constant(ordinal, self, &mut code);
                } else if builtin == Builtin::LocalDateTime {
                    super::local_date_time::emit_constant(class, name, self, &mut code);
                } else if builtin == Builtin::WeekFields {
                    super::chrono::week_fields::constant(class, name, self, &mut code)?;
                } else if builtin == Builtin::JulianFields {
                    let value = self.object_constant(Builtin::JulianField, name);
                    code.extend([
                        W::Call(self.initialize(value.owner)),
                        W::GlobalGet(value.index),
                    ]);
                } else if builtin == Builtin::JulianField {
                    super::chrono::julian::constant(class, ordinal, self, &mut code);
                } else if builtin == Builtin::IsoField {
                    super::chrono::iso_field::constant(class, ordinal, self, &mut code);
                } else if builtin == Builtin::IsoFields
                    && super::chrono::iso_field::CONSTANTS.contains(&name)
                {
                    let value = self.object_constant(Builtin::IsoField, name);
                    code.extend([
                        W::Call(self.initialize(value.owner)),
                        W::GlobalGet(value.index),
                    ]);
                } else if builtin == Builtin::ClassFileApi(super::class_file::Class::TypePathComponent) {
                    let kind = Builtin::Opcodes(super::opcodes::Class::TypePathKind);
                    let ty = self.builtin_instance(kind);
                    let path = self.builtin_instance(Builtin::ClassFileApi(super::class_file::Class::ParsedTypePathComponent));
                    code.extend([W::Call(self.initialize(ty)), W::GlobalGet(self.object_constant(kind, name).index), W::I32Const(0), W::StructNew(path)]);
                } else if builtin == Builtin::IsoFields {
                    super::chrono::week_unit::unit(name == "QUARTER_YEARS", self, &mut code);
                } else if builtin == Builtin::IsoDateUnit {
                    super::chrono::week_unit::constant(class, ordinal, self, &mut code);
                } else if matches!(builtin, Builtin::ChronoField | Builtin::ChronoUnit) {
                    super::chrono::emit_constant(builtin, ordinal, self, &mut code);
                } else if builtin == Builtin::Collections(collections::Class::Locale) {
                    collections::locale::emit_constant(class, name, self, &mut code);
                } else if builtin == Builtin::LoggingLevel {
                    super::logging::constant(class, ordinal, self, &mut code);
                } else if builtin == super::logging::jul::logger::LOGGER {
                    super::logging::jul::logger::global_constant(class, self, &mut code)?;
                } else if builtin == super::security_domain::Class::Policy.builtin() {
                    super::security_domain::policy::empty_value(self, &mut code);
                } else if builtin == Builtin::Instant {
                    super::instant::constant(name, class, &mut code);
                } else if matches!(
                    builtin,
                    Builtin::Period | Builtin::Http(super::http::Class::Duration)
                ) {
                    code.push(W::StructNewDefault(self.builtin_instance(builtin)));
                } else if builtin == Builtin::Nio(super::nio::Class::CoderResult) {
                    super::nio::coder_result::constant(name, self, &mut code);
                } else if super::filesystem::path::channel::socket::option::constant_type(builtin)
                    .is_some()
                {
                    super::filesystem::path::channel::socket::option::emit_constant(
                        builtin, ordinal, name, self, &mut code,
                    );
                } else if let Builtin::ZonedDateTime(kind) = builtin
                    && kind.parent() != Builtin::Enum
                {
                    self.builtin_instance(builtin);
                    super::zoned_date_time::emit_constant(kind, class, name, self, &mut code)?;
                } else if builtin == Builtin::Http(super::http::Class::CookiePolicy) {
                    super::http::cookie_manager::constant(ordinal as i32, self, &mut code);
                } else if let Builtin::Http(
                    proxy @ (super::http::Class::Proxy | super::http::Class::ClientBuilder),
                ) = builtin
                {
                    super::http::proxy::constant(proxy, class, self, &mut code)?;
                } else if builtin == super::language::management::jmx::OPEN_TYPE {
                    super::language::management::jmx::openmbean::allowed_constant(
                        class, name, self, &mut code,
                    )?;
                } else if builtin == super::language::management::jmx::SIMPLE_TYPE {
                    super::language::management::jmx::openmbean::constant(name, self, &mut code)?;
                } else if builtin == super::language::management::NAME {
                    super::language::management::object_name::known("*:*", self, &mut code)?;
                } else if builtin == super::language::management::jmx::delegate::DELEGATE {
                    super::language::management::jmx::delegate::constant(class, self, &mut code)?;
                } else if builtin == super::language::management::jmx::IMMUTABLE_DESCRIPTOR {
                    for ty in ["[Ljava/lang/String;", "[Ljava/lang/Object;"] {
                        code.push(W::ArrayNewFixed {
                            array_type_index: self.classes.load(ty)?,
                            array_size: 0,
                        });
                    }
                    code.push(W::I32Const(0));
                    code.push(W::StructNew(self.builtin_instance(builtin)));
                } else if builtin == Builtin::Text(super::text::Class::DateField) {
                    let field = self.builtin_instance(builtin);
                    let label = name
                        .replace('_', " ")
                        .to_ascii_lowercase()
                        .replace("hour0", "hour")
                        .replace("hour1", "hour 1")
                        .replace("day0", "day")
                        .replace("day1", "day 1");
                    code.extend([
                        W::Call(super::concat::word(&label, self)),
                        W::I32Const(
                            crate::wasm::archive_runtime::message_format::CALENDAR_FIELDS
                                [ordinal as usize],
                        ),
                        W::StructNew(field),
                    ]);
                } else if builtin == Builtin::Text(super::text::Class::NumberField) {
                    let field = self.builtin_instance(builtin);
                    let label = if name == "PERMILLE" {
                        "per mille".to_owned()
                    } else {
                        name.replace('_', " ").to_ascii_lowercase()
                    };
                    code.extend([
                        W::Call(super::concat::word(&label, self)),
                        // Zero is reserved for user-defined attributes.
                        W::I32Const(ordinal as i32 + 1),
                        W::StructNew(field),
                    ]);
                } else if builtin == Builtin::Desktop(super::desktop::Class::DragSource) {
                    super::desktop::widgets::drag::cursor(class, name, self, &mut code)?;
                } else if builtin == Builtin::Desktop(super::desktop::Class::InputSubset) {
                    code.extend([W::Call(super::concat::word(name, self)), W::StructNew(self.builtin_instance(builtin))]);
                } else if builtin == Builtin::Desktop(super::desktop::Class::InputMethodHighlight) {
                    code.extend([
                        W::I32Const(i32::from(name.starts_with("SELECTED_"))),
                        W::I32Const(i32::from(name.contains("_CONVERTED_"))),
                        W::I32Const(0), W::RefNull(NULL_REF), W::StructNew(self.builtin_instance(builtin)),
                    ]);
                } else if builtin == Builtin::Desktop(super::desktop::Class::DataFlavor) {
                    super::desktop::widgets::transfer::constant(name, self, &mut code);
                } else if builtin == Builtin::Desktop(super::desktop::Class::TextLayout) {
                    let policy = self.builtin_instance(Builtin::Desktop(super::desktop::Class::CaretPolicy));
                    code.push(W::StructNewDefault(policy));
                } else if builtin == Builtin::Desktop(super::desktop::Class::Image) {
                    code.push(W::StructNewDefault(self.builtin_instance(Builtin::Object)));
                } else if builtin == Builtin::Desktop(super::desktop::Class::TransformAttribute) {
                    code.push(W::StructNewDefault(self.builtin_instance(builtin)));
                } else if builtin == Builtin::Text(super::text::Class::TextAttribute) {
                    super::text::text_attribute::initialize(name, self, &mut code);
                } else if builtin == Builtin::Text(super::text::Class::CharacterAttribute) {
                    let field = self.builtin_instance(builtin);
                    code.extend([
                        W::Call(super::concat::word(&name.to_ascii_lowercase(), self)),
                        W::StructNew(field),
                    ]);
                } else if builtin == Builtin::Text(super::text::Class::MessageField) {
                    let field = self.builtin_instance(builtin);
                    code.extend([
                        W::Call(super::concat::word("message argument field", self)),
                        W::StructNew(field),
                    ]);
                } else if builtin == Builtin::Document(super::documents::Class::Value) {
                    super::documents::emit_json_constant(name, self, &mut code);
                } else if builtin == Builtin::Document(super::documents::Class::StandardCharsets) {
                    let (class, instructions) =
                        super::documents::streams::charset_constant(name, self);
                    code.extend(instructions);
                    code.push(W::StructNew(class));
                } else if builtin == Builtin::Crypto(super::crypto::Class::Float16) {
                    code.extend([W::I32Const(super::crypto::float16::constant(name)), W::StructNew(class)]);
                } else if builtin == Builtin::Crypto(super::crypto::Class::MathContext) {
                    super::crypto::math_context::constant(class, name, self, &mut code);
                } else if let Builtin::Crypto(
                    kind @ (super::crypto::Class::BigInteger | super::crypto::Class::BigDecimal),
                ) = builtin
                {
                    let value = match name {
                        "ONE" => 1,
                        "TWO" => 2,
                        "TEN" => 10,
                        _ => 0,
                    };
                    code.extend([
                        W::I64Const(value),
                        W::Call(
                            self.import(crate::wasm::archive_runtime::Import::BigIntegerFromLong),
                        ),
                    ]);
                    if kind == super::crypto::Class::BigDecimal {
                        code.push(W::I32Const(0));
                    }
                    code.push(W::StructNew(class));
                } else if builtin == Builtin::Crypto(super::crypto::Class::RsaKeyGenParameterSpec) {
                    let integer = self.builtin_instance(Builtin::Crypto(super::crypto::Class::BigInteger));
                    code.extend([W::I64Const(if name=="F0" {3} else {65537}),W::Call(self.import(crate::wasm::archive_runtime::Import::BigIntegerFromLong)),W::StructNew(integer)]);
                } else if builtin == Builtin::Crypto(super::crypto::Class::EcPoint) {
                    code.push(W::StructNewDefault(class));
                } else if matches!(builtin, Builtin::Crypto(super::crypto::Class::XmlSelectorPurpose | super::crypto::Class::XmlXPathFilter)) {
                    let text = name.to_ascii_lowercase().encode_utf16().collect::<Vec<_>>();
                    let literal = self.string_literal(&text).1;
                    code.extend([W::Call(literal), W::StructNew(class)]);
                } else if let Builtin::Crypto(
                    kind @ (super::crypto::Class::PssParameterSpec
                    | super::crypto::Class::OaepSpec
                    | super::crypto::Class::PSpecified
                    | super::crypto::Class::MgfParameterSpec
                    | super::crypto::Class::NamedParameterSpec),
                ) = builtin
                {
                    super::crypto::emit_signature_constant(kind, name, self, &mut code);
                } else {
                    let name = self
                        .string_literal(&name.encode_utf16().collect::<Vec<_>>())
                        .1;
                    code.extend([W::Call(name), W::I32Const(ordinal as i32)]);
                    if builtin == super::class_file::handles::KIND {
                        let (reference, interface) = super::class_file::handles::KINDS[ordinal];
                        code.extend([W::I32Const(reference), W::I32Const(i32::from(interface))]);
                    } else if builtin == Builtin::Concurrent(super::concurrent::Class::TimeUnit) {
                        code.push(W::I64Const(super::concurrent::time_unit::SCALES[ordinal]));
                    } else if builtin == Builtin::Compiler(super::compiler::Class::JavaFileKind) {
                        code.push(W::Call(super::concat::word(
                            super::compiler::file_extension(ordinal),
                            self,
                        )));
                    }
                    code.push(W::StructNew(class));
                }
                code.push(W::GlobalSet(field));
            }
            code.extend([W::End, W::End]);
            return Ok(Definition::Method(
                Signature {
                    params: Vec::new(),
                    result: None,
                },
                Body::new(
                    (matches!(
                        builtin,
                        Builtin::LoggingLevel
                            | super::logging::jul::logger::LOGGER
                            | resource::serialization::CONSTANTS
                    ) || builtin == super::zoned_date_time::Class::ZoneId.builtin()
                        && self.classes.target_release() == 8)
                        .then_some(PAYLOAD),
                    code,
                ),
            ));
        }
        // Lazy provider holders need the same initialization lock, reentrance
        // and erroneous-class behavior as an archive-defined static initializer.
        let provider = self.classes.builtin(class).and_then(
            super::filesystem::path::channel::socket::provider::holder_kind,
        );
        let file = self.classes.file(class);
        // Built-in Canvas, Panel and other descendants normally have no
        // classfile. Keep their superclass initialization edge to Component.
        let component = matches!(self.classes.builtin(class), Some(Builtin::Desktop(_)))
            && self.classes.loaded("java/awt/Component")
                .is_some_and(|base| self.classes.is_subclass(class, base));
        if !component && provider.is_none() && file.is_none() && self.classes.defining_class(class) == class {
            return Ok(Definition::Initializer {
                class,
                packages: Vec::new(),
                state: None,
                prerequisites: Vec::new(),
                has_constants: false,
                body: None,
                failure: None,
            });
        }
        if self.agent_classes.is_some() && file.is_some() {
            self.class_mirror(class);
        }
        let mut prerequisites = if self.classes.is_interface(class) {
            Vec::new()
        } else {
            let parent = self
                .classes
                .parent(class)
                .filter(|&parent| parent != OBJECT);
            parent
                .into_iter()
                .chain(self.default_interfaces(class))
                .map(|base| self.initialize(base))
                .collect::<Vec<_>>()
        };
        if self.classes.is_linked_proxy(class) && self.classes.target_release() <= 17 {
            let classes = proxy::legacy_initializer_types(class, self)?;
            prerequisites.extend(classes.into_iter().map(|base| self.initialize(base)));
        }
        let initializer = file.as_ref().and_then(|file| {
            // Legacy classfiles may declare other methods called <clinit>.
            // Only a static no-argument void method runs during initialization.
            file.methods.iter().find(|method| {
                method.name == CLASS_INITIALIZER
                    && method.descriptor == "()V"
                    && method.access & STATIC != 0
            })
        });
        let body = if self.classes.builtin(class) == Some(Builtin::Desktop(super::desktop::Class::Component)) {
            Some(self.request(Task::InitializeAwtComponent))
        } else if let Some(asynchronous) = provider {
            Some(self.request(Task::InitializeNioProvider(asynchronous)))
        } else if let Some(method) = initializer {
            let name = self.classes.name(class);
            Some(self.request(Task::Method(MethodRef {
                class: name.into(),
                name: method.name.clone(),
                descriptor: method.descriptor.clone(),
            })))
        } else {
            None
        };
        let has_constants = file.as_ref().is_some_and(|file| {
            file.fields
                .iter()
                .any(|field| field.access & STATIC != 0 && field.constant.is_some())
        });
        if self.classes.archive_key(class).is_some()
            || has_constants && self.classes.defined_identity(class).is_some()
        {
            let file = file.as_ref().expect("runtime-defined class constants");
            for (position, field) in file.fields.iter().enumerate() {
                if field.access & STATIC != 0
                    && (field.constant.is_some() || self.classes.archive_key(class).is_some())
                {
                    let reference = FieldRef {
                        class: file.name.clone(),
                        name: field.name.clone(),
                        descriptor: field.descriptor.clone(),
                    };
                    self.field_storage(class, file, position, &reference)?;
                }
            }
        }
        let state = (!prerequisites.is_empty() || body.is_some() || has_constants)
            .then(|| self.class_global(class, "initialization", Value::Int));
        let failure = (!prerequisites.is_empty() || body.is_some()).then(|| {
            let saved_error = (self.classes.target_release() >= 17).then(|| {
                let throwable = self.classes.load_builtin(Builtin::Throwable);
                let global =
                    self.class_global(class, "initialization-error", Value::Ref(throwable));
                self.request(Task::SaveInitializationError);
                global
            });
            let message = format!(
                "Could not initialize class {}",
                self.classes.binary_name(class)
            );
            InitializationFailure {
                saved_error,
                error: self.classes.load_builtin(Builtin::Error),
                wrapper: self.exception(Builtin::ExceptionInInitializerError),
                erroneous: self.exception(Builtin::NoClassDefFoundError),
                message: concat::word(&message, self),
            }
        });
        Ok(Definition::Initializer {
            class,
            packages: self.hierarchy_packages(class),
            has_constants,
            state,
            prerequisites,
            body,
            failure,
        })
    }

    fn default_interfaces(&self, class: u32) -> Vec<u32> {
        let mut pending: Vec<_> = self
            .classes
            .interfaces(class)
            .iter()
            .rev()
            .map(|&interface| (interface, false))
            .collect();
        let mut seen = HashSet::new();
        let mut order = Vec::new();
        while let Some((interface, children_visited)) = pending.pop() {
            if children_visited {
                if self.classes.file(interface).is_some_and(|file| {
                    file.methods
                        .iter()
                        .any(|method| method.access & (ABSTRACT | STATIC) == 0)
                }) {
                    order.push(interface);
                }
            } else if seen.insert(interface) {
                pending.push((interface, true));
                pending.extend(
                    self.classes
                        .interfaces(interface)
                        .iter()
                        .rev()
                        .map(|&parent| (parent, false)),
                );
            }
        }
        order
    }

    pub(super) fn proxy_initializer(&mut self, class: u32) -> Option<u32> {
        (self.classes.target_release() <= 17 || !self.default_interfaces(class).is_empty())
            .then(|| self.initialize(class))
    }

    // Once linkage has settled, propagate two facts from leaves to dependents.
    // An initializer that only registers package names needs no Java error
    // state or monitor. Dropping calls also requires the whole chain to be empty.
    fn simplify_initializers(&self, definitions: &mut [Definition]) -> (Vec<bool>, Vec<usize>) {
        let mut registrations = Vec::new();
        let mut empty = vec![false; definitions.len()];
        let mut ready = Vec::new();
        let mut dependents = HashMap::<u32, Vec<usize>>::new();
        let mut pending = vec![0; definitions.len()];
        for (index, definition) in definitions.iter().enumerate() {
            let Definition::Initializer {
                class,
                ref packages,
                body: None,
                has_constants: false,
                ref prerequisites,
                state,
                ..
            } = *definition
            else {
                continue;
            };
            if !packages.is_empty()
                || (self.indices.contains_key(&Task::ShouldInitializeMirror) && self.classes.file(class).is_some())
                || (self.agent_classes.is_some() && self.classes.file(class).is_some())
                || self.verification_failures.contains_key(&class)
                || !self.classes.hierarchy_checks(class).is_empty()
                || self.classes.defined_identity(class).is_some()
                || self.deferred_archive_verification.contains(&class)
                || matches!(self.package_registrations.get(&class), Some(Some(_)))
                || !self.initialize_literals(class).is_empty()
                // Other Wasm images can observe a shared initialization state.
                || state.is_some_and(|slot| self.archive_globals.contains_key(&slot))
            {
                continue;
            }
            empty[index] = self.package_name_registration(class).is_none();
            pending[index] = prerequisites.len();
            if prerequisites.is_empty() {
                ready.push(index);
            }
            for &base in prerequisites {
                dependents.entry(base).or_default().push(index);
            }
        }
        // A cycle or an opaque prerequisite never reaches zero.
        while let Some(index) = ready.pop() {
            let Definition::Initializer { state, failure, .. } = &mut definitions[index] else {
                unreachable!()
            };
            // A completed registration-only chain is guarded by monotonic
            // per-package flags. Its first invocation still calls the host.
            if !empty[index] {
                registrations.push(index);
            }
            *state = None;
            *failure = None;
            if let Some(users) = dependents.get(&(index as u32)) {
                for &user in users {
                    empty[user] &= empty[index];
                    pending[user] -= 1;
                    if pending[user] == 0 {
                        ready.push(user);
                    }
                }
            }
        }
        for (index, count) in pending.into_iter().enumerate() {
            empty[index] &= count == 0;
        }
        (empty, registrations)
    }

    fn initializer(
        &self,
        class: u32,
        state: Option<u32>,
        prerequisites: Vec<u32>,
        body: Option<u32>,
        failure: Option<InitializationFailure>,
    ) -> Result<Body> {
        const INITIALIZING: i32 = 1;
        const ERRONEOUS: i32 = 3;

        let mut code = Vec::new();
        if let Some(state) = state {
            let monitor =
                if failure.is_some() && self.thread_scheduling && self.command_status.is_some() {
                    use super::monitor::Operation::{Enter, Exit};
                    let key = i32::try_from(class).context("class initialization monitor index")?;
                    // Java objects use struct and array references. An i31 key keeps
                    // this monitor independent of the Java-visible Class object.
                    let call = |operation| {
                        [
                            W::I32Const(key),
                            W::RefI31,
                            W::Call(self.indices[&Task::Monitor(operation)]),
                        ]
                    };
                    Some((call(Enter), call(Exit)))
                } else {
                    None
                };
            if let Some((enter, exit)) = &monitor {
                code.extend([
                    W::GlobalGet(state),
                    W::I32Const(INITIALIZED),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::GlobalGet(state),
                    W::I32Const(INITIALIZING),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                // A recursive request acquires the monitor reentrantly.
                // Other threads resume here only after initialization finishes.
                code.extend(enter.iter().chain(exit).cloned());
                code.push(W::End);
            }
            if let Some(failure) = failure {
                code.extend([
                    W::GlobalGet(state),
                    W::I32Const(ERRONEOUS),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::new_throwable(
                    failure.erroneous,
                    failure
                        .saved_error
                        .map_or(W::RefNull(NULL_REF), W::GlobalGet),
                    W::Call(failure.message),
                    failure.saved_error.is_some(),
                ));
                code.extend([W::Throw(TAG), W::End]);
            }
            code.extend([W::GlobalGet(state), W::I32Eqz, W::If(BlockType::Empty)]);
            if let Some((enter, _)) = &monitor {
                code.extend(enter.iter().cloned());
            }
            code.extend([W::I32Const(INITIALIZING), W::GlobalSet(state)]);
            let file = self.classes.file(class);
            for (file, field) in file
                .iter()
                .flat_map(|file| file.fields.iter().map(move |field| (file, field)))
            {
                let (Some(constant), Some(index)) = (
                    field.constant,
                    self.fields.get(&FieldRef {
                        class: file.name.clone(),
                        name: field.name.clone(),
                        descriptor: field.descriptor.clone(),
                    }),
                ) else {
                    continue;
                };
                let (actual, constant) = match file.literal(constant)? {
                    Literal::Number(number) => Value::literal(number),
                    Literal::String(units) => {
                        let kind = self.globals[*index as usize];
                        ensure!(
                            field.descriptor == "Ljava/lang/String;",
                            "string constant requires a String field"
                        );
                        let function = self.literal_indices[units.as_slice()];
                        (kind, W::Call(function))
                    }
                    Literal::Class(_) => bail!("class literal cannot be stored in ConstantValue"),
                };
                ensure!(
                    actual == self.globals[*index as usize],
                    "invalid ConstantValue on {}.{}",
                    file.name,
                    field.name
                );
                code.push(constant);
                code.extend(narrow(&field.descriptor));
                code.push(W::GlobalSet(*index));
            }
            if failure.is_some() {
                exceptions::open_catch(&mut code);
            }
            if let Some(state) = self.compute {
                code.extend([W::GlobalGet(state.initializing), W::I32Const(1), W::I32Add, W::GlobalSet(state.initializing)]);
            }
            code.extend(prerequisites.into_iter().chain(body).map(W::Call));
            if let Some(state) = self.compute {
                code.extend([W::GlobalGet(state.initializing), W::I32Const(1), W::I32Sub, W::GlobalSet(state.initializing)]);
            }
            code.extend([W::I32Const(INITIALIZED), W::GlobalSet(state)]);
            if let Some((_, exit)) = &monitor {
                code.extend(exit.iter().cloned());
            }
            if let Some(failure) = failure {
                code.push(W::Return);
                exceptions::close_catch(&mut code);
                code.push(W::LocalSet(0));
                if let Some(state) = self.compute {
                    code.extend([W::GlobalGet(state.initializing), W::I32Const(1), W::I32Sub, W::GlobalSet(state.initializing)]);
                }
                if let Some(saved_error) = failure.saved_error {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(self.indices[&Task::SaveInitializationError]),
                        W::GlobalSet(saved_error),
                    ]);
                }
                code.extend([W::I32Const(ERRONEOUS), W::GlobalSet(state)]);
                if let Some((_, exit)) = monitor {
                    code.extend(exit);
                }
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(failure.error)),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Throw(TAG),
                    W::End,
                ]);
                code.extend(exceptions::new_throwable(
                    failure.wrapper,
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    true,
                ));
                code.push(W::Throw(TAG));
            }
            code.push(W::End);
        } else {
            // Preserve registration order and logical edges. The emitter
            // removes only direct calls whose targets are completely empty.
            code.extend(prerequisites.into_iter().map(W::Call));
        }
        code.push(W::End);
        let locals = failure.into_iter().map(|_| PAYLOAD);
        Ok(Body::new(locals, code))
    }

    fn virtual_cases(
        &self,
        call: &VirtualCall,
        summaries: &simple_methods::Summaries,
    ) -> std::vec::IntoIter<(u32, DispatchTarget)> {
        // Class indices are assigned parent-first, so a subtype case must
        // be tried before a match for any of its supertypes.
        let mut cases: Vec<_> = self
            .implementations
            .get(call)
            .into_iter()
            .flat_map(move |targets| {
                targets.iter().rev().filter_map(move |(&class, &target)| {
                    let target = summaries.canonical(target);
                    let inherited = self.classes.component(class).is_none()
                        && self
                            .classes
                            .ancestors(class)
                            .skip(1)
                            .find_map(|ancestor| targets.get(&ancestor))
                            .map(|&parent| summaries.canonical(parent))
                            == Some(target);
                    (!inherited).then_some((class, target))
                })
            })
            .collect();
        // Final leaf builtins have no subclasses and cannot shadow any subtype.
        // Testing common final types first avoids scanning dozens of unrelated
        // classes in Object.hashCode / Object.equals / Comparable.compareTo.
        cases.sort_by_key(|&(class, _)| match self.classes.builtin(class) {
            Some(Builtin::String) => 0u8,
            Some(Builtin::Wrapper(_)) => 1,
            Some(Builtin::StringBuilder | Builtin::StringBuffer) => 2,
            _ => 3,
        });
        cases.into_iter()
    }

    fn virtual_body(
        &self,
        signature: &Signature,
        call: &VirtualCall,
        resolved: Option<u32>,
        null_pointer: u32,
        incompatible: Option<u32>,
        open: Option<DefinedDispatch>,
        builtin: Option<BuiltinDispatch>,
        synthetic: Option<SyntheticDispatch>,
        summaries: &simple_methods::Summaries,
    ) -> Body {
        let mut code = Vec::new();
        let actual = signature.params.len() as u32;
        for instruction in [W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]
            .into_iter()
            .chain(exceptions::throw_new(null_pointer))
            .chain([W::End])
        {
            code.push(instruction);
        }
        // Only a closed set of implementations can prove a common result.
        // Interface receivers still require a membership check (JVMS 6.5).
        if open.is_none()
            && builtin.is_none()
            && synthetic.is_none()
            && let Some(summary) = summaries.common(self.virtual_cases(call, summaries))
        {
            if let Some(error) = incompatible {
                code.push(W::Block(BlockType::Empty));
                for (class, _) in self.virtual_cases(call, summaries) {
                    code.extend([
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(class)),
                        W::BrIf(0),
                    ]);
                }
                code.extend(exceptions::throw_new(error));
                code.push(W::End);
            }
            summary.emit(&mut code);
            code.push(W::End);
            return Body::new([], code);
        }
        if let Some(dispatch) = synthetic {
            code.extend([
                W::GlobalGet(dispatch.transfers),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(dispatch.probe),
            ]);
            // A Java thread publishes its Runnable even when it runs locally.
            // A host round trip would prevent suspension across the Rust frame
            // if another worker blocks on a monitor held by this continuation.
            if self.classes.builtin(call.receiver) == Some(Builtin::Sam(super::sam::RUNNABLE))
                && call.method.name == "run" && call.method.descriptor == "()V"
            {
                // Zero and LOCAL_RUNNABLE both use the local type cases.
                code.extend([W::I32Const(1), W::I32Eq]);
            }
            code.extend([
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(dispatch.receiver_mirror),
                W::RefCastNonNull(HeapType::Concrete(dispatch.mirror_type)),
                W::Call(dispatch.assignable),
                W::I32Const(1),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            code.extend((0..signature.params.len() as u32).map(W::LocalGet));
            code.extend([
                W::Call(dispatch.fallback),
                W::Return,
                W::End,
                W::End,
                W::End,
            ]);
        }
        let emit_case = |code: &mut Vec<W<'static>>, class, target| {
            code.push(W::LocalGet(0));
            code.push(W::RefTestNonNull(HeapType::Concrete(class)));
            code.push(W::If(BlockType::Empty));
            if let Some(global) = resolved
                && !matches!(target, DispatchTarget::Exception(..))
            {
                code.extend([W::I32Const(1), W::GlobalSet(global)]);
            }
            match target {
                DispatchTarget::Method(index) => {
                    if let Some(summary) = summaries.get(target) {
                        summary.emit(code);
                    } else {
                        code.extend((0..signature.params.len() as u32).map(W::LocalGet));
                        code.push(W::Call(index));
                    }
                    code.push(W::Return);
                }
                DispatchTarget::ThrowingMethod(_) => target.emit(code),
                DispatchTarget::Exception(class, message) => {
                    // After successful resolution HotSpot's itable throws a
                    // bare access error for non-public implementations.
                    if let Some(global) = resolved
                        && self.classes.builtin(class) == Some(Builtin::IllegalAccessError)
                    {
                        code.extend([W::GlobalGet(global), W::If(BlockType::Empty)]);
                        if let Some(&helper) = self.indices.get(&Task::ResolvedAccessError) {
                            code.extend([W::Call(helper), W::Unreachable]);
                        } else {
                            code.extend(exceptions::throw_new(class));
                        }
                        code.push(W::End);
                    }
                    emit_dispatch_exception(class, message, code)
                }
            }
            code.push(W::End);
        };
        // String and boxed primitive layouts are shared by all images.
        // Their final types make the local implementation unambiguous.
        // HTTP response objects are registered for transfer even if they stay
        // in the submitting image. A final local type cannot be overridden.
        // Keep its callbacks in this image, where the nested subscription and
        // application subscriber are both known to the virtual dispatcher.
        // An archive stream carries its own immutable payload key, including
        // when passed from a different image. Its final type lets read() avoid
        // a host receiver lookup on every byte.
        use super::language::management::{
            Class::{Jmx, Telemetry}, jmx::Class as JmxClass, telemetry::Class as Otel,
        };
        // Archive classes have nominal Wasm types with a per-class marker.
        // A concrete final receiver from this archive cannot have a dynamic
        // override. Keep transferred synthetic callbacks and loader-defined
        // classes on their existing paths.
        let archive_final = |class| {
            open.is_some() && self.classes.archive_key(class).is_some()
                && self.classes.defined_identity(class).is_none()
                && self.classes.access(class) & FINAL != 0
                && self.classes.system_loader().is_none()
                && self.agent_classes.is_none()
        };
        use super::streams::Class as StreamClass;
        use super::filesystem::path::channel::{Kind as ChannelKind, socket::Kind as SocketKind};
        let local_final = |class| {
            builtin.is_some()
                && matches!(
                    self.classes.builtin(class),
                    Some(
                        // A worker that can suspend indefinitely must stay on
                        // its scheduler. A nested host callback would keep the
                        // scheduler alive even after the last user thread exits.
                        Builtin::Concurrent(
                            concurrent::Class::TimerWorker
                                // The privileged factory wraps a worker or
                                // user Runnable and sets the current thread's
                                // context loader before invoking it.
                                | concurrent::Class::LoaderRunnable
                                | concurrent::Class::Pool(
                                    concurrent::thread_pool::Kind::Worker
                                        | concurrent::thread_pool::Kind::PerTaskRunner
                                        | concurrent::thread_pool::Kind::ScheduledTask
                                )
                        )
                            // The default Authentication factory is published in a shared
                            // global. Keep its final adapters with the WAR's ServletContext,
                            // deployment cleanup and application callback implementations.
                            | Builtin::Sasl(
                                super::sasl::Class::AuthFactoryImpl
                                    | super::sasl::Class::AuthRegistration
                                    | super::sasl::Class::ModuleProvider
                                    | super::sasl::Class::ModuleConfig
                                    | super::sasl::Class::ModuleContext
                                    | super::sasl::Class::SenderPolicy
                            )
                            | Builtin::Reference(super::references::Class::CleanerState)
                            | Builtin::String
                            | Builtin::StringBuilder
                            | Builtin::StringBuffer
                            // Execute stages in the image that linked the
                            // terminal operation and its mapper. Portable
                            // final types have the same nominal layout across
                            // images. User implementations still dispatch.
                            | Builtin::Streams(
                                StreamClass::Pipeline | StreamClass::IntPipeline
                                | StreamClass::LongPipeline | StreamClass::DoublePipeline
                                | StreamClass::SpliteratorCursor
                                | StreamClass::ReferenceSplit | StreamClass::ReferenceConcatSplit
                                | StreamClass::IntSplit | StreamClass::IntConcatSplit
                                | StreamClass::LongSplit | StreamClass::LongConcatSplit
                                | StreamClass::DoubleSplit | StreamClass::DoubleConcatSplit
                            )
                            // Pattern and Matcher are final. The concrete
                            // layout check also guards their program/state.
                            | Builtin::Text(super::text::Class::RegexPattern | super::text::Class::RegexMatcher)
                            | Builtin::Wrapper(_)
                            | Builtin::Http(_)
                            | Builtin::ClassFileApi(
                                super::class_file::Class::ClassSymbol
                                    | super::class_file::Class::MethodSymbol
                            )
                            | Builtin::Language(
                                super::language::Class::MethodType
                                    | super::language::Class::MethodHandlesLookup
                                    // Thread.start publishes its Runnable. A telemetry wrapper
                                    // still needs the archive's lambda targets and Context storage.
                                    | super::language::Class::Management(Telemetry(
                                        Otel::ContextImpl | Otel::ScopeImpl
                                        | Otel::WrappedRunnable | Otel::WrappedCallable
                                        | Otel::WrappedExecutor | Otel::WrappedSupplier
                                        | Otel::WrappedFunction | Otel::WrappedBiFunction
                                        | Otel::WrappedConsumer | Otel::WrappedBiConsumer
                                        | Otel::FixedService | Otel::CurrentService
                                        | Otel::FixedScheduled | Otel::CurrentScheduled
                                    ))
                                    // QueryEval publishes the server through an inheritable
                                    // thread local. The archive owns the MBean contracts;
                                    // a standalone dispatch image cannot rediscover them.
                                    | super::language::Class::Management(Jmx(
                                        JmxClass::ServerImpl | JmxClass::StandardAdapter
                                        | JmxClass::RelationalExp | JmxClass::PredicateExp
                                        | JmxClass::ScalarExp | JmxClass::TruthExp
                                        | JmxClass::ArithmeticExp
                                    ))
                            )
                            // Workers must invoke the application's completion handlers
                            // on the channel group's scheduler.
                            | Builtin::NioPath(super::filesystem::path::Class::Channel(
                                ChannelKind::Socket(
                                    SocketKind::AsyncSocketTask | SocketKind::NativeAsyncGroup
                                    | SocketKind::NativeAsyncServer | SocketKind::NativeAsyncSocket
                                )
                            ))
                            | Builtin::ArchiveInputStream
                    )
                )
                && self.classes.access(class) & FINAL != 0
        };
        // The JDK's private list iterators share hasNext/next, including
        // ListItr. Their Wasm types are private to the builtin implementation.
        let list_step = |class| {
            builtin.is_some() && matches!(call.method.name.as_str(), "hasNext" | "next")
                && matches!(self.classes.builtin(class), Some(Builtin::Collections(
                    collections::Class::ArrayListIterator | collections::Class::ArrayListListIterator)))
        };
        let early = |class| archive_final(class) || list_step(class);
        if open.is_some() || builtin.is_some() {
            let cases = self.virtual_cases(call, summaries).filter(|&(class, _)| early(class));
            let selected = open.is_some() && resolved.is_none()
                && matches!(signature.result, Some(Value::Int | Value::Long))
                && cases.clone().all(|(class, _)| archive_final(class))
                && summaries.select(&cases.clone().take(5).collect::<Vec<_>>(), actual, &mut code).is_some();
            if !selected {
                for (class, target) in cases {
                    emit_case(&mut code, class, target);
                }
            }
        }
        if let Some(open) = open {
            let receiver = HeapType::Abstract {
                shared: false,
                ty: wasm_encoder::AbstractHeapType::Struct,
            };
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(receiver),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::RefCastNonNull(receiver),
                match open.declaration {
                    DispatchDeclaration::Defined(id) => W::I32Const(id),
                    DispatchDeclaration::Archive(resolve) => W::Call(resolve),
                },
                W::Call(open.receiver),
                W::LocalTee(actual),
                W::If(BlockType::Empty),
                W::Block(BlockType::Empty),
            ]);
            self.skip_local_virtual_receiver(call, actual, 0, &mut code);
            code.extend((0..signature.params.len() as u32).map(W::LocalGet));
            code.extend([W::Call(open.fallback), W::Return, W::End, W::End, W::End]);
        }
        if builtin.is_some() {
            for (class, target) in self
                .virtual_cases(call, summaries)
                .filter(|&(class, _)| local_final(class))
            {
                emit_case(&mut code, class, target);
            }
        }
        if let Some(builtin) = builtin {
            // Skip host receiver lookups altogether until at least one
            // transferred or dynamically-defined receiver has been registered.
            code.extend([W::GlobalGet(builtin.registered), W::If(BlockType::Empty)]);
            // A subtype allocated in another image may override a local case.
            // Check its registered class before testing superclass layouts.
            if builtin.open {
                code.push(W::Block(BlockType::Empty));
            }
            code.extend([W::LocalGet(0), W::Call(builtin.assignable)]);
            if builtin.open {
                code.extend([
                    W::LocalTee(actual),
                    W::I32Eqz,
                    W::BrIf(0),
                    W::LocalGet(actual),
                    W::I32Const(dynamic_class::BUILTIN_RECEIVER_ID),
                    W::I32Eq,
                ]);
            }
            code.push(W::If(BlockType::Empty));
            // A concrete argument may have crossed an image boundary.
            // Test its exact mirror before using a local target, so subclasses
            // defined by another loader still reach their overrides.
            let archive = self.classes.archive_linkage_enabled();
            if (archive
                || self.classes.shared_builtin_state()
                || !self.callback_receivers.is_empty())
                && let Some(&read) = self
                    .indices
                    .get(&Task::Import(Import::ReadTransferredObjectClass))
                && let Some(mirror) = self.classes.loaded(Builtin::Class.name())
                && let Some(targets) = self.implementations.get(call)
            {
                let throwable = (call.method.name == "getMessage"
                    && call.method.descriptor == "()Ljava/lang/String;")
                    .then(|| self.classes.loaded(Builtin::Throwable.name()))
                    .flatten();
                for (&class, &target) in targets {
                    // Publishing a standard stream also registers each wrapped
                    // delegate. Exact class matches keep byte buffers and
                    // filters local without bypassing a foreign override.
                    use resource::serialization::Class as Serial;
                    let shared_target = self.classes.shared_builtin_state()
                        && matches!(
                            self.classes.builtin(class),
                            Some(
                                // A ThreadLocal may store itself as a recursion guard
                                // (Charset.lookup). Publishing the value also publishes
                                // the receiver of subsequent get/set/remove calls.
                                Builtin::ThreadLocal(super::threads::local::Class::ThreadLocal)
                                    // Keep the cursor consumer in the same image as
                                    // the source. IteratorSpliterator may have a
                                    // subclass, so require the exact mirror here.
                                    | Builtin::Collections(
                                        collections::Class::ArraySpliterator
                                            | collections::Class::IteratorSpliterator
                                    )
                                    // A pool publishes its worker and task. Keep completion
                                    // and notification on the waiting scheduler for an exact
                                    // FutureTask, preserving application overrides.
                                    | Builtin::Concurrent(concurrent::Class::FutureTask)
                                    // SyncFactory publishes its logger. Keep level changes
                                    // on an exact Logger in the local logging registry.
                                    | super::logging::jul::logger::LOGGER
                                    // Reflectively created XML providers pass a WebRowSet
                                    // and its metadata through the same reader/writer calls.
                                    // Reuse their linked implementations for exact matches.
                                    | Builtin::RowBase(
                                        super::rowbase::Class::XmlReader
                                            | super::rowbase::Class::XmlWriter
                                    )
                                    | Builtin::RowSet(super::rowset::Class::Web)
                                    | Builtin::RowMeta(super::rowmeta::Class::Metadata)
                                    // RuntimeDelegate and the builders it returns are
                                    // published through shared state. Keep their methods
                                    // in the image that linked the nested factory calls.
                                    | Builtin::Rest(_)
                                    | Builtin::PrintStream
                                    // A reflected RMI call publishes its connection. The
                                    // connection still owns the application server and its
                                    // callbacks (including the protected clientClosed hook).
                                    | Builtin::Language(super::language::Class::Management(
                                        super::language::management::Class::Jmx(
                                            super::language::management::jmx::Class::Wire(_)
                                                | super::language::management::jmx::Class::AttributeExp
                                                | super::language::management::jmx::Class::StringExp
                                        )
                                    ))
                                    // A shared filter can call a local predicate or
                                    // another filter that still belongs to this image.
                                    | Builtin::Serialization(
                                        Serial::FilterFactory
                                            | Serial::PatternFilter
                                            | Serial::PredicateFilter
                                            | Serial::StrictFilter
                                            | Serial::MergeFilter
                                            | Serial::FilterValues
                                            | Serial::ComponentInfo
                                    )
                                    | Builtin::FilterOutputStream
                                    | Builtin::BufferedOutputStream
                                    | Builtin::Document(super::documents::Class::ByteArrayOutput)
                                    | Builtin::FilterInputStream
                                    | Builtin::BufferedInputStream
                                    | Builtin::ByteArrayInputStream
                            )
                        );
                    // A plain Thread delegates run() to its captured Runnable.
                    // Dispatch it here so the task sees this archive's classes.
                    // The exact mirror check below excludes Thread subclasses.
                    let thread_run = self.classes.builtin(class) == Some(Builtin::Thread)
                        && call.method.name == "run"
                        && call.method.descriptor == "()V";
                    let archive_target = archive
                        && (thread_run
                            || self.loader_receiver(class)
                            || throwable.is_some_and(|base| self.classes.is_subclass(class, base))
                            || matches!(
                                self.classes.builtin(class),
                                Some(
                                    Builtin::UrlLoaderResources
                                        // The shared default file system publishes its provider
                                        // and paths. Keep exact matches with local visitors,
                                        // filters and open options during directory traversal.
                                        | Builtin::File
                                        | Builtin::NioPath(
                                            super::filesystem::path::Class::UnixPath
                                                | super::filesystem::path::Class::WasiFileSystem
                                                | super::filesystem::path::Class::WasiProvider
                                        )
                                        // Passing a proxy through reflection publishes its
                                        // handler and reference. Keep the exact local RMI
                                        // types with their export table and method adapters.
                                        | Builtin::Language(super::language::Class::Management(
                                            super::language::management::Class::Rmi(
                                                super::language::management::rmi::Class::Invocation
                                                | super::language::management::rmi::Class::LocalRef
                                                | super::language::management::rmi::Class::NetworkRef
                                            )
                                        ))
                                        // Reified types participate in sets such as CDI
                                        // Bean.getTypes(). Use the matching local mirror for
                                        // hashCode, equals and generic type accessors.
                                        | Builtin::Generic(_)
                                        | Builtin::Http(
                                            super::http::Class::CookieManager
                                                | super::http::Class::RequestImpl
                                                | super::http::Class::ResponseImpl
                                                | super::http::Class::ResponseInfoImpl
                                        )
                                        | Builtin::Url
                                        | Builtin::ArchiveJarUrlConnection
                                        | Builtin::ArchiveUrlConnection
                                        // Cached JarFiles and the objects reached through them
                                        // have portable mirrors. Use their already linked methods
                                        // when the exact mirror and concrete Wasm type both match.
                                        | Builtin::ZipReader(
                                            super::zip_reader::Class::JarFile
                                                | super::zip_reader::Class::JarEntry
                                                | super::zip_reader::Class::Entry
                                                | super::zip_reader::Class::FileInput
                                                | super::zip_reader::Class::FileEntries
                                                | super::zip_reader::Class::JarEntries
                                                | super::zip_reader::Class::VersionedEntries
                                                | super::zip_reader::Class::Manifest
                                                | super::zip_reader::Class::Attributes
                                                | super::zip_reader::Class::AttributeName
                                        )
                                        | Builtin::Collections(
                                            collections::Class::CompoundEnumeration
                                                | collections::Class::ArrayEnumeration
                                                | collections::Class::LinkedHashMap
                                                // A shared CDI discovery set delegates to a local
                                                // comparator and must retain the application callbacks.
                                                | collections::Class::UnmodifiableSet
                                                | collections::Class::UnmodifiableMap
                                                | collections::Class::ImmutableList
                                        )
                                )
                            ));
                    if self.classes.builtin(class).is_none()
                        || (!archive_target
                            && !shared_target
                            && !self.callback_receivers.contains(&class))
                    {
                        continue;
                    }
                    code.extend([
                        W::LocalGet(0),
                        W::Call(read),
                        W::RefCastNonNull(HeapType::Concrete(mirror)),
                        W::StructGet {
                            struct_type_index: mirror,
                            field_index: reflection::CLASS_ID,
                        },
                        // Body emission translates CLASS_ID to the local index.
                        W::I32Const(class as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    emit_case(&mut code, class, summaries.canonical(target));
                    code.push(W::End);
                }
            }
            if builtin.open {
                // The two foreign receiver kinds share the call signature.
                // Local overrides still bypass the host call entirely.
                code.push(W::Else);
                self.skip_local_virtual_receiver(call, actual, 1, &mut code);
                code.push(W::End);
            }
            code.extend((0..signature.params.len() as u32).map(W::LocalGet));
            code.extend([W::Call(builtin.fallback), W::Return, W::End, W::End]);
        }
        for (class, target) in self
            .virtual_cases(call, summaries)
            .filter(|&(class, _)| !local_final(class) && !early(class))
        {
            emit_case(&mut code, class, target);
        }
        if let Some(class) = incompatible {
            for instruction in exceptions::throw_new(class) {
                code.push(instruction);
            }
        } else {
            code.push(W::Unreachable);
        }
        code.push(W::End);
        let needs_actual = open.is_some() || builtin.is_some_and(|call| call.open);
        Body::new(needs_actual.then_some(ValType::I32), code)
    }

    // Check the concrete class. Even a call through Closeable can reach
    // super.findResource(), which needs this deployment's resource table.
    fn loader_receiver(&self, class: u32) -> bool {
        self.classes
            .ancestors(class)
            .any(|ancestor| self.classes.builtin(ancestor) == Some(Builtin::ClassLoader))
    }

    fn provider_receiver(&self, receiver: u32) -> bool {
        match self.classes.builtin(receiver) {
            Some(Builtin::Text(ty)) => {
                ty == super::text::Class::LocaleServiceProvider
                    || super::text::spi::PROVIDERS.contains(&ty)
            }
            Some(Builtin::Collections(super::collections::Class::BundleControlProvider)) => true,
            _ => false,
        }
    }

    // Expose only targets already linked for a local provider call. A class
    // defined later may use a different method, which stays demand-compiled.
    fn provider_callbacks(&self, definitions: &[Definition]) -> BTreeMap<String, u32> {
        let mut exports = BTreeMap::new();
        for (call, targets) in &self.implementations {
            if !self.provider_receiver(call.receiver) {
                continue;
            }
            let Some(&index) = self.indices.get(&Task::Virtual(call.clone())) else {
                continue;
            };
            let Definition::Virtual(_, _, _, _, _, Some(dispatch), _) = &definitions[index as usize]
            else {
                continue;
            };
            let Definition::VirtualImport(_, _, key) = &definitions[dispatch.fallback as usize]
            else {
                continue;
            };
            for (&class, &target) in targets {
                if let DispatchTarget::Method(method) = target
                    && matches!(self.queue.get(method as usize), Some(Task::Method(_)))
                    && let Some(identity) = self.classes.archive_key(class)
                {
                    let name = dynamic_class::provider_callback_export(&identity, key);
                    exports.insert(name, method);
                }
            }
        }
        exports
    }

    // Publishing these objects makes their identity visible to other images.
    // Prefer the local override when the class identity matches. This keeps
    // stream buffers, application content handlers, cookie maps and queued
    // Runnable objects in the same WasmGC type universe as their consumers.
    // A published CDI provider can construct additional archive-local classes
    // in its callbacks, including non-public builders and container views.
    fn local_archive_dispatch(&self, receiver: u32, class: u32) -> bool {
        self.loader_receiver(class)
            // A shared locale provider can refer to static fields of its
            // enclosing application class. Keep the callback in its defining
            // image when the registered receiver has the exact local class ID.
            || self.provider_receiver(receiver)
            // DriverManager publishes both callbacks in its shared registry.
            // When the defining archive calls back into its own driver, keep
            // its application methods and proxies in that image. The class ID
            // check still routes drivers from other loaders to their owner.
            || matches!(self.classes.name(receiver), "java/sql/Driver" | "java/sql/DriverAction")
            // Shared JAAS and RowSet configuration can return application
            // modules and providers. Invoke local overrides in their defining
            // archive only when the registered class ID matches.
            || matches!(
                self.classes.name(receiver),
                "javax/security/auth/login/Configuration"
                    | "javax/security/auth/login/ConfigurationSpi"
                    | "javax/naming/Context"
                    | "javax/sql/rowset/spi/SyncProvider"
                    | "java/util/logging/Logger"
            )
            // A published NIO provider can return channels defined in its own
            // archive. Keep callbacks local when the defining class ID agrees.
            || matches!(
                self.classes.name(receiver),
                "java/nio/channels/spi/SelectorProvider"
                    | "java/nio/channels/spi/AsynchronousChannelProvider"
                    | "java/nio/file/spi/FileSystemProvider"
                    | "java/nio/file/spi/FileTypeDetector"
            )
            || matches!(
                self.classes.builtin(receiver),
                Some(
                    Builtin::CdiSpi(_)
                        | Builtin::Cdi(_)
                        | Builtin::Jaxb(_)
                        | Builtin::BeanValidation(_)
                        // A REST provider may return application-defined builders.
                        // Match the defining archive before calling its overrides.
                        | Builtin::Rest(_)
                        // The default JSP factory is shared. Its overrides may
                        // instantiate private engine info and page classes from
                        // their defining archive, just like CDI providers.
                        | Builtin::Servlet(
                            super::servlet::Class::JspFactory
                                | super::servlet::Class::JspEngineInfo
                                | super::servlet::Class::JspApplicationContext
                                | super::servlet::Class::JspContext
                                | super::servlet::Class::PageContext
                        )
                        // An application factory can return archive-defined registration
                        // objects and retain listeners implemented by local lambdas.
                        | Builtin::Sasl(super::sasl::Class::AuthConfigFactory
                            | super::sasl::Class::RegistrationContext
                            | super::sasl::Class::RegistrationListener
                            | super::sasl::Class::AuthConfigProvider
                            | super::sasl::Class::AuthConfig
                            | super::sasl::Class::ServerAuthConfig
                            | super::sasl::Class::ServerAuthContext
                            | super::sasl::Class::ServerAuthModule
                            | super::sasl::Class::ServerAuth
                            | super::sasl::Class::MessageInfo
                            | super::sasl::Class::CallbackHandler)
                        | Builtin::FileNameMap
                        | Builtin::ContentHandlerFactory
                        | Builtin::ContentHandler
                        | Builtin::InputStream
                        | Builtin::OutputStream
                        // The scheduler publishes threads and their tasks. A local
                        // shutdown hook can capture an application object whose
                        // class is only linked in the original archive.
                        | Builtin::Thread
                        | Builtin::Sam(super::sam::RUNNABLE)
                        | Builtin::Sam(super::sam::EXECUTOR)
                        | Builtin::Sam(super::sam::BINARY_OPERATOR)
                        | Builtin::Serialization(resource::serialization::Class::Filter)
                        | Builtin::PrintStream
                        | Builtin::Http(super::http::Class::CookieHandler)
                )
            )
    }

    fn skip_local_virtual_receiver(
        &self,
        call: &VirtualCall,
        actual: u32,
        depth: u32,
        code: &mut Vec<W<'static>>,
    ) {
        for &class in self
            .implementations
            .get(call)
            .into_iter()
            .flat_map(|targets| targets.keys())
        {
            let id = self
                .classes
                .defined_identity(class)
                .map(|identity| W::I32Const(identity.id));
            let id = id.or_else(|| {
                self.local_archive_dispatch(call.receiver, class)
                    .then(|| self.indices.get(&Task::ArchiveClassId(class)).copied())
                    .flatten()
                    .map(W::Call)
            });
            if let Some(id) = id {
                code.extend([W::LocalGet(actual), id, W::I32Eq, W::BrIf(depth)]);
            }
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct BuiltinDispatch {
    registered: u32,
    assignable: u32,
    fallback: u32,
    open: bool,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct SyntheticDispatch {
    transfers: u32,
    probe: u32,
    receiver_mirror: u32,
    mirror_type: u32,
    assignable: u32,
    fallback: u32,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct DefinedDispatch {
    declaration: DispatchDeclaration,
    receiver: u32,
    fallback: u32,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum DispatchDeclaration {
    Defined(i32),
    Archive(u32),
}

#[derive(Clone, Copy)]
struct InitializationFailure {
    saved_error: Option<u32>,
    error: u32,
    wrapper: u32,
    erroneous: u32,
    message: u32,
}

#[derive(Clone, Copy)]
struct VerificationFailure {
    exception: u32,
    message: u32,
    cause: Option<u32>,
}

fn missing_catch_class(error: &anyhow::Error) -> Option<&str> {
    let failure = error.downcast_ref::<LinkageFailure>()?;
    if failure.class == Builtin::NoClassDefFoundError {
        failure.message.as_deref()
    } else {
        None
    }
}

impl VerificationFailure {
    fn throw(self) -> impl Iterator<Item = W<'static>> {
        exceptions::new_throwable(
            self.exception,
            self.cause.map_or(W::RefNull(NULL_REF), W::Call),
            W::Call(self.message),
            self.cause.is_some(),
        )
        .into_iter()
        .chain([W::Throw(TAG)])
    }

    fn body(self) -> Body {
        Body::new([], self.throw().chain([W::End]).collect())
    }
}

enum Definition {
    BundleConstructor(Signature, Body),
    SingleThreadedScan,
    ScratchAvailable,
    ClearBundleEntries(Option<bundles::Scope>),
    SpecialAdapter,
    Method(Signature, Body),
    AgentMirror {
        local: Vec<W<'static>>,
        signature: Signature,
        raw: u32,
        name: u32,
        parent: u8,
        loader: u32,
        loaded: u32,
        record: u32,
    },
    RegisterFinalizable(super::finalization::Registration),
    LiteralHash(u32),
    StringLiteral {
        chars: u32,
        string: u32,
        global: u32,
        slot: Option<(u32, u8)>,
        data: TextData,
    },
    Services(services::Helper),
    ServiceAccess(u32),
    EnumCompare(Signature, Vec<W<'static>>, u32, u32, u32),
    EnumLookup(Signature, enums::Query),
    ServletStart,
    ServletDispatch,
    ServletStop,
    ReleaseDependents,
    ReleaseRequestBean,
    CdiAnnotationRoles(Vec<W<'static>>),
    ContextAccess,
    DestroyClient,
    CdiTypedReferences,
    CdiAnnotatedTypes,
    InjectionPoints,
    EventPoints,
    EventTypes,
    EventLiterals,
    InstanceWildcards(u32),
    CdiMatchingTypes,
    InstanceLiterals,
    InstanceClasses,
    ServletAllow(servlet::methods::Allow),
    StackCapture(stack_trace::Capture, u32),
    MonitorAcquisitionDepth,
    LinkedClassCount,
    CopyConstantFailure {
        missing: Vec<W<'static>>,
        throwable: u32,
        string: u32,
        function: u32,
    },
    ObjectClass(Signature, Vec<W<'static>>),
    ObjectClone {
        signature: Signature,
        code: Vec<W<'static>>,
        cloneable: u32,
        array_clone: u32,
        failure: Vec<W<'static>>,
    },
    ResolveClass(Signature, u32, u32, u32, u32, u32),
    Start {
        main: u32,
        status: u32,
        exit: u32,
    },
    GuestExit {
        globals: shutdown::Globals,
        current: u32,
        host_exit: u32,
    },
    BeginShutdown,
    MonitorContention(u32),
    MapReservation(collections::map::ReservationBody),
    ArrayClass(resource::lookup::ArrayClass),
    ShallowSize,
    InitializeMirror(Signature),
    ShouldInitializeMirror(Signature),
    HandleConstruct,
    DirectHandleDispatch,
    SerializationLookup(resource::serialization::Lookup),
    SerializationHook(
        resource::serialization::hooks::Kind,
        resource::serialization::hooks::Dispatch,
    ),
    ObjectGraphAllocate(object_graph::allocation::Dispatch),
    ObjectGraphApply(object_graph::fields::apply::Dispatch),
    ObjectGraphLinkedClasses(object_graph::array_values::LinkedClasses),
    ObjectGraphRecordDispatch(object_graph::record::Dispatch),
    ObjectInputCallbackDispatch(object_graph::callback::Dispatch),
    ObjectOutputDispatch(output_graph::Dispatch),
    ObjectOutputDefaultDispatch(output_graph::callback::Dispatch),
    ObjectOutputDescriptorDispatch(output_graph::class_values::Descriptors),
    ClassAssignable,
    SealedSubtypeAllowed(Signature, Vec<W<'static>>, u32),
    MemberClassNames(Signature, u32),
    AnnotationMetadata(Signature),
    RepeatableAnnotations(Signature),
    DeclarationAnnotations(Signature, annotation_declarations::Source),
    ClassPackage(Signature),
    Package {
        class: u32,
        global: u32,
        loader: u8,
        fields: Vec<W<'static>>,
        preparation: Vec<W<'static>>,
        validation: Vec<W<'static>>,
    },
    GenericQuery(Signature, generic::Query),
    GenericDefault(Signature, reflection::metadata::Erased),
    EnclosingExecutable(reflection::enclosing::Linked),
    DefinedEnclosingExecutable(reflection::enclosing::Runtime),
    Reflection(Signature, Operation, Vec<W<'static>>),
    VerifyReflectClass,
    Proxy(Signature, proxy::Method, proxy::Layout, Vec<W<'static>>),
    ReflectInvoke(Signature, u32, Call, [u32; 2], u32),
    ReflectionClassIndex(Signature, u32, u32),
    FieldUpdaterAccess(Signature, u32),
    ReflectRoute(Signature, Call),
    ReflectOverride(Signature, u32, reflection::Override, u32, u32, u32),
    ReflectAdapter(reflection::Adapter),
    Import(Import),
    VirtualImport(Signature, &'static str, String),
    System(u32, u32),
    Initializer {
        class: u32,
        packages: Vec<u32>,
        has_constants: bool,
        state: Option<u32>,
        prerequisites: Vec<u32>,
        body: Option<u32>,
        failure: Option<InitializationFailure>,
    },
    Virtual(
        Signature,
        VirtualCall,
        u32,
        Option<u32>,
        Option<DefinedDispatch>,
        Option<BuiltinDispatch>,
        Option<SyntheticDispatch>,
    ),
    Array(ArrayHelper, Option<u32>),
    ArrayCopy(ArrayCopy),
}

impl Definition {
    fn is_import(&self) -> bool {
        matches!(self, Self::Import(_) | Self::VirtualImport(..))
    }
}

/// Compiles an archive's public static entry and its reachable bytecode.
/// A JAR still needs a nonempty Main-Class when selecting a method explicitly.
/// The entry uses a JVM descriptor, for example `demo.Math.sum(I)J`.
pub fn compile_binary_archive<R: Read + Seek>(
    input: R,
    target: JavaVersion,
    preview: bool,
    entry: &str,
) -> Result<Vec<u8>> {
    compile_binary_archive_with_namespace(input, target, preview, entry, true)
}

pub fn compile_binary_archive_with_namespace<R: Read + Seek>(
    input: R,
    target: JavaVersion,
    preview: bool,
    entry: &str,
    remap: bool,
) -> Result<Vec<u8>> {
    compile_binary_entry(
        BinaryArchive::open(input, target, false)?,
        target,
        preview,
        entry,
        remap,
    )
}

pub fn compile_binary_entry<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
    entry: &str,
    remap: bool,
) -> Result<Vec<u8>> {
    if matches!(archive.kind(), Kind::Jar | Kind::SpringBootJar) {
        archive.require_jar_main()?;
    }
    let (export, descriptor) = entry
        .split_once('(')
        .context("expected an entry with a JVM descriptor, such as demo.Math.sum(I)J")?;
    let (class, name) = export
        .rsplit_once('.')
        .context("expected an entry with a class and method name")?;
    ensure!(
        !class.is_empty() && !name.is_empty() && !name.starts_with('<'),
        "invalid bytecode entry point"
    );
    ensure!(
        archive.contains_classes(),
        "archive contains no compiled Java classes"
    );
    let mut linker = Linker::application(archive, target, preview);
    linker.classes.remap_servlet_namespace(remap);
    let reference = MethodRef {
        class: linker
            .classes
            .canonical_archive_name(class.replace('.', "/")),
        name: name.into(),
        descriptor: format!("({descriptor}"),
    };
    let class = linker.classes.load(&reference.class)?;
    let entry = linker.find_method(class, &reference, false)?;
    ensure!(
        linker.classes.access(class) & PUBLIC != 0
            && entry.access & (PUBLIC | STATIC) == (PUBLIC | STATIC),
        "entry must be a public static method on a public class"
    );
    let entry_type = linker.signature(&reference.descriptor)?;
    ensure!(
        !entry_type
            .params
            .iter()
            .chain(entry_type.result.iter())
            .any(|value| value.is_reference()),
        "CLI entry points require primitive parameters and result"
    );
    let root = linker.request(Task::Method(entry.method));
    emit_archive(linker, &[(export, root)], &[])
}

pub(in crate::wasm) fn compile_defined_class<'a, R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
    remap: bool,
    name: &str,
    id: Option<i32>,
    bind_instance: bool,
    shared_providers: u8,
    mut methods: impl Iterator<Item = dynamic_class::Method<'a>>,
    hierarchy: &[crate::wasm::dynamic_class::LinkedClass<'_>],
    names: &dynamic_class::LinkedNames,
    requests: Option<std::rc::Rc<dynamic_class::ResolutionRequests>>,
    builtin_abi: dynamic_class::BuiltinAbi,
    entry: dynamic_class::CompileEntry<'_>,
) -> Result<Vec<u8>> {
    let mut linker = Linker::new(archive, target, preview);
    linker.classes.set_builtin_abi(builtin_abi);
    linker.shared_type_layout = true;
    linker.archive_shared_providers = shared_providers;
    linker.allocated.extend(linker.classes.shared_receivers());
    linker.classes.remap_servlet_namespace(remap);
    linker.classes.define_runtime_types(hierarchy, names);
    // A static-only image has no linked hierarchy or instance binding, but
    // its Java frames still belong to the registered class definition.
    if hierarchy.is_empty() {
        linker.classes.trace_root = id;
    }
    let id = id.filter(|_| bind_instance);
    linker.classes.track_linkage_requests(requests);
    // A throwable can escape to the defining loader even when none of the
    // methods in this image reads its stack trace.
    if !matches!(entry, dynamic_class::CompileEntry::Metadata(_)) {
        linker.enable_stack_traces()?;
    }
    if let dynamic_class::CompileEntry::Proxy(proxy)
        | dynamic_class::CompileEntry::CheckedProxy(proxy) = entry
    {
        let checked = matches!(entry, dynamic_class::CompileEntry::CheckedProxy(_));
        return emit_runtime_proxy(linker, proxy, hierarchy, names, checked);
    }
    let class = linker.classes.load(name)?;
    if let dynamic_class::CompileEntry::BuiltinReflection(method) = entry {
        linker.enable_runtime_class_definition()?;
        let entry = linker.request(Task::BuiltinReflectiveEntry(
            Some(class),
            method.reference(),
        ));
        return emit_archive(
            linker,
            &[(dynamic_class::BUILTIN_DISPATCH_ENTRY, entry)],
            &[],
        );
    }
    if let dynamic_class::CompileEntry::ProxyDefault(method) = entry {
        linker.enable_runtime_class_definition()?;
        return emit_proxy_default(linker, class, method);
    }
    if let dynamic_class::CompileEntry::Invocation(call) = entry {
        linker.enable_runtime_class_definition()?;
        let linked_name = |id| {
            hierarchy
                .iter()
                .find(|entry| entry.identity.id == id)
                .map(|entry| names.class(entry))
                .context("missing invocation class in resolved hierarchy")
        };
        let target = MethodRef {
            class: linked_name(call.symbolic)?.into(),
            name: call.name.into(),
            descriptor: call.descriptor.into(),
        };
        let actual = call
            .actual
            .map(|id| linker.classes.load(linked_name(id)?))
            .transpose()?;
        let entry = linker.request(Task::InvocationEntry {
            caller: class,
            actual,
            synthetic: call.synthetic,
            kind: call.kind,
            interface: call.interface,
            target,
        });
        return emit_archive(linker, &[(dynamic_class::INVOCATION_ENTRY, entry)], &[]);
    }
    if let dynamic_class::CompileEntry::StaticField(position) = entry {
        let id = id.context("missing static field declaring class identity")?;
        ensure!(
            linker.classes.file(class).is_some_and(|file| file
                .fields
                .get(position)
                .is_some_and(|field| field.access & STATIC != 0)),
            "missing static field layout"
        );
        linker.enable_runtime_class_definition()?;
        let read = dynamic_class::field_export(id, position, false);
        let write = dynamic_class::field_export(id, position, true);
        let exports = [
            (dynamic_class::INITIALIZER, linker.initialize(class)),
            (
                read.as_str(),
                linker.request(Task::DefinedFieldStorage(class, position, false)),
            ),
            (
                write.as_str(),
                linker.request(Task::DefinedFieldStorage(class, position, true)),
            ),
        ];
        return emit_archive(linker, &exports, &[]);
    }
    if let dynamic_class::CompileEntry::Metadata(metadata) = entry {
        use archive_runtime::method_metadata::{Owner, Query as ReflectionQuery};
        use dynamic_class::{ClassMetadata, ReflectionMetadata};
        linker.enable_runtime_class_definition()?;
        linker.enable_reflection()?;
        linker.reflection_requester = Some(name.into());
        linker
            .classes
            .set_linkage_requester(linker.reflection_requester.clone());
        let mut reflection = std::mem::take(&mut linker.reflection);
        let exports: Vec<_> = match metadata {
            ReflectionMetadata::Class(metadata) => {
                linker.class_mirror(class);
                vec![(
                    ClassMetadata::EXPORT.into(),
                    linker.request(Task::DefinedClassReflection(class, metadata)),
                )]
            }
            ReflectionMetadata::ClassAnnotations => {
                linker.class_mirror(class);
                ReflectionQuery::DECLARED_ANNOTATIONS
                    .into_iter()
                    .map(|query| {
                        (
                            dynamic_class::class_annotation_export(query),
                            linker.request(Task::DefinedDeclarationAnnotation(class, false, query)),
                        )
                    })
                    .collect()
            }
            ReflectionMetadata::RecordComponentAnnotations => {
                linker.class_mirror(class);
                [
                    ReflectionQuery::DeclaredAnnotations,
                    ReflectionQuery::Annotations,
                    ReflectionQuery::DeclaredAnnotation,
                    ReflectionQuery::Annotation,
                    ReflectionQuery::DeclaredAnnotationsByType,
                    ReflectionQuery::AnnotationsByType,
                    ReflectionQuery::AnnotationPresent,
                ]
                .into_iter()
                .map(|query| {
                    (
                        dynamic_class::component_annotation_export(query),
                        linker.request(Task::DefinedDeclarationAnnotation(class, true, query)),
                    )
                })
                .collect()
            }
            ReflectionMetadata::Field { position, metadata } => {
                let member = reflection.force_field(class, position, &mut linker)?;
                metadata
                    .queries()
                    .map(|query| {
                        (
                            dynamic_class::reflection_export(Owner::Field, query),
                            linker.request(Task::DefinedFieldReflection(member, query)),
                        )
                    })
                    .collect()
            }
            ReflectionMetadata::Executable { position, metadata } => {
                let method = methods
                    .nth(position)
                    .context("missing runtime-defined executable")?;
                let (kind, member) = reflection.force_executable(class, method, &mut linker)?;
                let global = linker.global(Value::Ref(OBJECT));
                linker.reflection_executable = Some((member, global));
                let executable = if kind == MemberKind::Constructor {
                    Owner::Constructor
                } else {
                    Owner::Method
                };
                metadata
                    .queries(executable)
                    .map(|(owner, query)| {
                        (
                            dynamic_class::reflection_export(owner, query),
                            linker.request(Task::DefinedExecutableReflection(
                                kind, member, global, owner, query,
                            )),
                        )
                    })
                    .collect()
            }
        };
        linker.reflection = reflection;
        let exports: Vec<_> = exports
            .iter()
            .map(|(name, entry)| (name.as_str(), *entry))
            .collect();
        return emit_archive(linker, &exports, &[]);
    }
    if let Some(id) = id {
        linker.defined_object = Some((class, id));
        linker.read_defined_object_class = Some(linker.import(Import::ReadDefinedObjectClass));
        if linker.classes.access(class) & ABSTRACT == 0 {
            linker.classes.allocate(class)?;
            linker.allocated.insert(class);
        }
    }
    if let dynamic_class::CompileEntry::Virtual(call) = entry {
        linker.enable_runtime_class_definition()?;
        let entry = linker.request(Task::DispatchEntry(
            class,
            DispatchEntryKind::Builtin(call.interface),
            MethodRef {
                class: call.owner.clone(),
                name: call.name.clone(),
                descriptor: call.descriptor.clone(),
            },
        ));
        return emit_archive(
            linker,
            &[(dynamic_class::BUILTIN_DISPATCH_ENTRY, entry)],
            &[],
        );
    }
    let mut exports = vec![
        (
            crate::wasm::dynamic_class::INITIALIZER.into(),
            linker.initialize(class),
        ),
        (
            crate::wasm::dynamic_class::THROWABLE_NAME.into(),
            linker.object_class_function(),
        ),
    ];
    if let Some(id) = id
        && linker.classes.access(class) & (ABSTRACT | INTERFACE) == 0
    {
        exports.push((
            dynamic_class::OBJECT_ALLOCATOR.into(),
            linker.request(Task::AllocateDefinedObject(class, id)),
        ));
    }
    if hierarchy.is_empty() {
        if let Some(file) = linker.classes.file(class) {
            for (position, field) in file.fields.iter().enumerate() {
                if field.access & STATIC != 0 || id.is_some() {
                    for write in [false, true] {
                        exports.push((
                            dynamic_class::field_export(0, position, write),
                            linker.request(Task::DefinedFieldStorage(class, position, write)),
                        ));
                    }
                }
            }
        }
        for method in methods.filter(|method| method.access & ABSTRACT == 0) {
            let reference = MethodRef {
                class: name.into(),
                name: method.name.into(),
                descriptor: method.descriptor.into(),
            };
            let task = if method.is_constructor() {
                if id.is_none() || linker.classes.access(class) & ABSTRACT != 0 {
                    continue;
                }
                exports.push((
                    dynamic_class::constructor_export(method.descriptor),
                    linker.request(Task::Method(reference.clone())),
                ));
                Task::ConstructDefinedObject(reference)
            } else {
                Task::Method(reference)
            };
            exports.push((
                format!("{}{}", method.name, method.descriptor),
                linker.request(task),
            ));
        }
    } else {
        linker.enable_runtime_class_definition()?;
        for entry in hierarchy.iter().filter(|entry| entry.dispatch) {
            let owner = linker.classes.load(names.class(entry))?;
            if linker.classes.access(owner) & ABSTRACT == 0 && !linker.classes.is_interface(owner) {
                linker.classes.allocate(owner)?;
                linker.allocated.insert(owner);
            }
            let file = linker
                .classes
                .file(owner)
                .context("missing runtime-defined class")?;
            for (position, field) in file.fields.iter().enumerate() {
                if owner == class || field.access & STATIC == 0 {
                    for write in [false, true] {
                        exports.push((
                            dynamic_class::field_export(entry.identity.id, position, write),
                            linker.request(Task::DefinedFieldStorage(owner, position, write)),
                        ));
                    }
                }
            }
            for method in &file.methods {
                let constructor = method.name == CONSTRUCTOR;
                let static_method = method.access & STATIC != 0;
                if method.name == CLASS_INITIALIZER
                    || owner != class && (constructor || static_method)
                    || constructor && linker.classes.access(class) & ABSTRACT != 0
                {
                    continue;
                }
                let reference = MethodRef {
                    class: file.name.clone(),
                    name: method.name.clone(),
                    descriptor: method.descriptor.clone(),
                };
                let function = if constructor {
                    let descriptor = linker.classes.original_descriptor(&method.descriptor);
                    exports.push((
                        dynamic_class::constructor_export(&descriptor),
                        linker.request(Task::Method(reference.clone())),
                    ));
                    linker.request(Task::ConstructDefinedObject(reference))
                } else if static_method || method.access & PRIVATE != 0 {
                    linker.request(Task::Method(reference))
                } else {
                    if entry.identity.archive.is_none() && method.access & ABSTRACT == 0 {
                        let descriptor = linker.classes.original_descriptor(&method.descriptor);
                        exports.push((
                            dynamic_class::special_export(
                                entry.identity.id,
                                &method.name,
                                &descriptor,
                            ),
                            linker.request(Task::Method(reference.clone())),
                        ));
                    }
                    // The runtime can reuse public virtual exports (including
                    // inherited methods) for calls through platform types.
                    if method.access & PUBLIC != 0 {
                        let signature = linker.signature(&reference.descriptor)?;
                        linker.retain_callback_receivers(&signature);
                    }
                    linker
                        .virtual_call(owner, &reference, linker.classes.is_interface(owner))?
                        .0
                };
                let descriptor = linker.classes.original_descriptor(&method.descriptor);
                let export = if let Some(key) = entry.identity.archive {
                    crate::wasm::dynamic_class::archive_method_export(
                        &key,
                        &method.name,
                        &descriptor,
                    )
                } else {
                    crate::wasm::dynamic_class::method_export(
                        entry.identity.id,
                        &method.name,
                        &descriptor,
                    )
                };
                exports.push((export, function));
            }
        }
    }
    // Only emit defaults for interface calls imported by a linked image.
    // Calls discovered later can still use the on-demand dispatch compiler.
    if let dynamic_class::CompileEntry::ClassCallbacks(callbacks) = entry
        && linker.classes.access(class) & (ABSTRACT | INTERFACE) == 0
    {
        for (key, call) in callbacks {
            let Some(base) = linker.classes.loaded(&call.owner) else {
                continue;
            };
            if !call.interface
                || linker.classes.builtin(base).is_none()
                || !linker.classes.is_interface(base)
                || !linker.classes.is_assignable(class, base)
            {
                continue;
            }
            let method = MethodRef {
                class: call.owner.clone(),
                name: call.name.clone(),
                descriptor: call.descriptor.clone(),
            };
            let Ok(Ok(selected)) = linker.select_virtual(class, base, &method) else {
                continue;
            };
            if !linker.classes.is_interface(selected.owner)
                || selected.access & (PUBLIC | PRIVATE | ABSTRACT | STATIC) != PUBLIC
            {
                continue;
            }
            let function = linker.request(Task::DispatchEntry(
                class,
                DispatchEntryKind::Builtin(true),
                method,
            ));
            exports.push((dynamic_class::callback_export(key), function));
        }
    }
    let exports: Vec<_> = exports
        .iter()
        .map(|(name, index)| (name.as_str(), *index))
        .collect();
    emit_archive(linker, &exports, &[])
}

/// Compiles the application selected by the archive's manifest as a core Wasm command.
pub fn compile_binary_command<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
) -> Result<Vec<u8>> {
    compile_binary_command_with_namespace(archive, target, preview, true)
}

pub fn compile_binary_command_with_namespace<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
    remap: bool,
) -> Result<Vec<u8>> {
    // The Boot start class may live entirely on the parent's class path.
    let boot = matches!(archive.kind(), Kind::SpringBootJar | Kind::SpringBootWar);
    ensure!(
        boot || archive.contains_classes(),
        "archive contains no compiled Java classes"
    );
    let class = match archive.kind() {
        Kind::Jar => {
            let manifest = archive.require_jar_main()?;
            archive
                .named_modules()
                .get(&0)
                .and_then(|root| root.file.main_class.as_deref())
                .unwrap_or(manifest)
        }
        Kind::SpringBootJar | Kind::SpringBootWar => {
            if archive.kind() == Kind::SpringBootJar {
                archive.require_jar_main()?;
            }
            archive
                .launch_class()
                .context("Spring Boot archive has no Start-Class or loader.main")?
        }
        Kind::War => archive.main_class().context("archive has no Main-Class")?,
    };
    // Boot calls Class.forName with the configured name verbatim. Invalid
    // names fail in the VM before delegation to the application loader.
    let invalid_boot_name = (boot
        && archive_runtime::class_name_parts(&class.encode_utf16().collect::<Vec<_>>()).is_none())
        .then(|| {
            if class.contains('/') {
                class.to_owned()
            } else {
                class.replace('.', "/")
            }
        });
    let class = class.replace('.', "/");
    let agent_name = archive.launcher_agent().map(str::to_owned);
    let native_error = archive.native_access_manifest()
        .filter(|&value| value != "ALL-UNNAMED")
        .map(|value| format!("Error: illegal value \"{value}\" for Enable-Native-Access manifest attribute. Only ALL-UNNAMED is allowed\n"));
    let command_metadata = if let Some(root) = archive.named_modules().get(&0) {
        let mut metadata = archive_runtime::MODULE_COMMAND_PREFIX.to_vec();
        serde_json::to_writer(&mut metadata, &(&root.name, class.replace('/', ".")))?;
        metadata
    } else {
        archive.command_metadata().to_vec()
    };
    let mut linker = Linker::deployment(archive, target, preview, remap);
    linker.configure_deployment()?;
    let class = linker.classes.canonical_archive_name(class);
    let agent = launcher_agent::resolve(agent_name.as_deref(), &mut linker)?;
    let (main, agent) = match agent {
        launcher_agent::Resolution::Failure(error) => {
            let diagnostic = Launch::Diagnostic(concat::word(&error, &mut linker));
            (linker.request(Task::Main(diagnostic)), None)
        }
        launcher_agent::Resolution::Ready(agent) => {
            let launch = if let Some(error) = native_error {
                Launch::Diagnostic(concat::word(&error, &mut linker))
            } else if let Some(name) = invalid_boot_name {
                Launch::InvalidBootName(concat::word(&name, &mut linker))
            } else {
                let custom = if boot {
                    linker.classes.boot_class_loader().is_some()
                } else {
                    linker.classes.system_loader().is_some()
                        && linker.classes.archive_modules().is_empty()
                };
                let deferred = custom.then(|| class.replace('/', "."));
                let launch = command_launch(&mut linker, class, boot, target, preview)?;
                // A loader can define the entry point from a resource even
                // when there is no usable main class in the linked archive.
                match (launch, deferred) {
                    (Launch::Run(_), _) | (_, None) => launch,
                    (_, Some(name)) => Launch::Dynamic {
                        name: concat::word(&name, &mut linker),
                        boot,
                    },
                }
            };
            (linker.request(Task::Main(launch)), agent)
        }
    };
    let main = if agent.is_some() || linker.classes.system_loader().is_some() {
        linker.request(Task::LauncherSetup(agent, main))
    } else {
        main
    };
    let root = linker.request(Task::Start(main));
    emit_archive(
        linker,
        &[("_start", root)],
        &[(archive_runtime::COMMAND_SECTION, &command_metadata)],
    )
}

fn command_launch<R: Read + Seek>(
    linker: &mut Linker<R>,
    class: String,
    boot: bool,
    target: JavaVersion,
    preview: bool,
) -> Result<Launch> {
    use command::Failure;
    let initial = match linker.classes.load(&class) {
        Ok(initial) => initial,
        Err(error) => {
            // Defer class loading and definition failures to launch.
            // Preserve diagnostics for malformed files and unavailable runtime APIs.
            let Some((missing, definitions)) = error
                .downcast_ref::<LinkageFailure>()
                .filter(|failure| {
                    failure.class == Builtin::NoClassDefFoundError
                        || failure.definitions.direct.is_some()
                })
                .and_then(|failure| Some((failure.message.as_deref()?, failure.definitions)))
            else {
                return Err(error);
            };
            // Keep the compiler diagnostic for an unsupported entry class.
            // Incompatible dependencies fail when Java resolves them.
            if definitions.direct == Some(exceptions::DefinitionError::Version)
                && definitions.application + definitions.system == 1
            {
                return Err(error);
            }
            if !boot {
                if let Some(kind) = definitions.direct
                    && kind != exceptions::DefinitionError::WrongName
                {
                    return Ok(
                        Failure::Definition(kind, missing, definitions).launch(&class, linker)
                    );
                }
                return Ok(Failure::Load(missing).launch(&class, linker));
            }
            return Ok(Launch::Unresolved {
                binary_name: concat::word(&missing.replace('/', "."), linker),
                dependency: (definitions.direct.is_some() || missing != class)
                    .then(|| concat::word(missing, linker)),
                signature_loader: None,
                definitions,
            });
        }
    };
    ensure!(
        linker.classes.archive_modules().is_empty()
            || linker.classes.archive_module(initial) == Some(0),
        "main class {class} is outside the root module"
    );
    let no_args = boot && command::boot::supports_no_args(&mut linker.classes);
    let preview21 = target == JavaVersion::Java21 && preview;
    let entry = if boot {
        // Boot calls getDeclaredMethod before invoking the entry point. This
        // resolves even private declarations, but does not visit ancestors.
        if let Some(file) = linker.classes.file(initial) {
            for method in &file.methods {
                if !method.name.starts_with('<')
                    && let Some(failure) =
                        super::signature_resolution::signature_failure(&mut linker.classes, method)?
                {
                    let missing = failure.detail;
                    let definitions = failure.definitions;
                    let name = super::signature_resolution::missing_binary_name(&missing);
                    return Ok(Launch::Unresolved {
                        binary_name: concat::word(&name, linker),
                        dependency: Some(concat::word(&missing, linker)),
                        signature_loader: Some(linker.caller_loader_scope(initial)),
                        definitions,
                    });
                }
            }
        }
        linker.boot_main(initial, no_args)
    } else {
        match command::lookup_main(&mut linker.classes, initial, preview21)? {
            command::MainLookup::Unresolved(missing, depth) => {
                return Ok(Failure::Signature(&missing, depth).launch(&class, linker));
            }
            _ if preview21 => linker.preview_main_21(initial),
            command::MainLookup::Absent => None,
            command::MainLookup::Found {
                owner,
                descriptor,
                access,
            } => Some(MethodSlot {
                owner,
                access,
                method: MethodRef {
                    class: linker.classes.name(owner).into(),
                    name: "main".into(),
                    descriptor,
                },
            }),
        }
    };
    let launch = match entry {
        None if boot => Launch::Missing {
            class: initial,
            args: !no_args,
        },
        Some(entry) if boot && entry.access & STATIC == 0 => Launch::Instance {
            initialize: linker.initialize(initial),
            args: entry.method.descriptor.starts_with("([Ljava/lang/String;)"),
        },
        None => return Ok(Failure::Missing.launch(&class, linker)),
        Some(entry)
            if target != JavaVersion::Java25 && !preview21 && entry.access & STATIC == 0 =>
        {
            return Ok(Failure::NotStatic.launch(&entry.method.class, linker));
        }
        Some(entry) if !boot && !entry.method.descriptor.ends_with(")V") => {
            Failure::ReturnType.launch(&entry.method.class, linker)
        }
        Some(entry) => {
            let receiver = if entry.access & STATIC == 0 {
                use command::InstanceError;
                let abstract_class = linker.classes.access(initial) & ABSTRACT != 0;
                if abstract_class && !preview21 {
                    return Ok(Failure::Instance(InstanceError::Abstract)
                        .launch(&entry.method.class, linker));
                }
                if !preview21 && linker.classes.file(initial).is_some_and(|file| {
                    matches!(file.nesting, crate::java::classfile::ClassNesting::Member { .. })
                        && file.reflected_class_modifiers() & STATIC == 0
                }) {
                    return Ok(Failure::Instance(InstanceError::Inner)
                        .launch(&entry.method.class, linker));
                }
                let constructor = MethodRef {
                    class: class.clone(),
                    name: CONSTRUCTOR.into(),
                    descriptor: "()V".into(),
                };
                let Ok(constructor) = linker.find_method(initial, &constructor, true) else {
                    return Ok(Failure::Instance(InstanceError::Constructor)
                        .launch(&entry.method.class, linker));
                };
                if constructor.access & PRIVATE != 0
                    || command::missing_constructor_type(&mut linker.classes, initial)?
                {
                    return Ok(Failure::Instance(InstanceError::Constructor)
                        .launch(&entry.method.class, linker));
                }
                if abstract_class {
                    return Ok(Launch::AbstractInstance {
                        initialize: linker.initialize(initial),
                        name: concat::word(&class.replace('/', "."), linker),
                    });
                }
                linker.classes.allocate(initial)?;
                linker.allocated.insert(initial);
                Some((initial, linker.request(Task::Method(constructor.method))))
            } else {
                None
            };
            // The launcher validates a reflected declaration, then resolves
            // the selected signature on the class being launched. A private
            // superclass method can precede an interface default here.
            let main = if !boot && target == JavaVersion::Java25 && receiver.is_some() {
                let resolved = linker.find_method(initial, &entry.method, false)?;
                // An interface update can introduce conflicting defaults or
                // reabstract main. Run the constructor before the throwing call.
                linker.virtual_target(initial, resolved.owner, false, &resolved.method)?
            } else {
                DispatchTarget::Method(linker.request(Task::Method(entry.method.clone())))
            };
            Launch::Run(command::Entry {
                initial,
                boot,
                args: entry.method.descriptor.starts_with("([Ljava/lang/String;)"),
                discard_result: !entry.method.descriptor.ends_with(")V"),
                main,
                initialize: linker.initialize(initial),
                receiver,
            })
        }
    };
    Ok(launch)
}

/// Compiles archive servlets and their deployment metadata for the embedded runtime.
pub fn compile_binary_servlet<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
    servlet: &str,
    remap: bool,
) -> Result<Vec<u8>> {
    compile_binary_web_archive(archive, target, preview, Some(servlet), remap)
}

/// Compiles a web deployment whose registrations come from its archive.
pub fn compile_binary_web_archive<R: Read + Seek>(
    archive: BinaryArchive<R>,
    target: JavaVersion,
    preview: bool,
    servlet: Option<&str>,
    remap: bool,
) -> Result<Vec<u8>> {
    use archive_runtime::{
        SERVLET_ASYNC_DISPATCH, SERVLET_ASYNC_ERROR, SERVLET_ASYNC_ERROR_CAUSE,
        SERVLET_ASYNC_FINISH, SERVLET_ASYNC_NOTIFY, SERVLET_ASYNC_READ, SERVLET_ASYNC_RUN,
        SERVLET_ASYNC_WRITE, SERVLET_HANDLE, SERVLET_SECTION, SERVLET_START, SERVLET_STOP,
        SERVLET_UPGRADE_DESTROY, SERVLET_UPGRADE_INIT,
    };
    use deployment::Phase;
    if matches!(archive.kind(), Kind::Jar | Kind::SpringBootJar) {
        archive.require_jar_main()?;
    }
    ensure!(
        archive.contains_classes()
            || !archive
                .units()
                .iter()
                .flat_map(|unit| &unit.entries)
                .any(|entry| entry.name.ends_with(".java")),
        "archive contains no compiled Java classes"
    );
    let (archive, discovery, pending) = discovery::run(archive, target, preview, remap)?;
    let mut linker = Linker::deployment(archive, target, preview, remap);
    let mut registrations = linker.classes.servlet_registrations(servlet)?;
    let asynchronous = registrations.may_dispatch_async();
    linker.configure_deployment()?;
    discovery::apply_metadata(
        &mut linker,
        discovery.metadata,
        discovery.enhanced,
        discovery.parameters,
    )?;
    for name in discovery.names {
        let name = linker
            .classes
            .canonical_archive_name(name.replace('.', "/"));
        let class = linker
            .classes
            .load(&name)
            .with_context(|| format!("CDI discovery added missing class {name}"))?;
        linker.bean_discovery.include(class);
    }
    deployment::collect_security(&mut registrations, &mut linker)?;
    let web_data = std::mem::take(&mut registrations.web);
    let (web, key) = web_data.encode_packed(&mut linker.resources)?;
    linker.web_payload = Some(key);
    linker
        .classes
        .bean_descriptors(|unit, bytes| linker.bean_discovery.descriptor(unit, bytes))?;
    let validation = pending.register(&mut linker)?;
    let candidates = compute::candidates(&registrations);
    let (plan, mappings) = deployment::Plan::new(registrations, &mut linker)?;
    linker.interleavable_requests = candidates.as_ref().is_some_and(|names| {
        names.iter().all(|name| {
            linker.classes.loaded(name)
                .and_then(|id| linker.classes.file(id))
                .is_some_and(|file| compute::interleavable(&file))
        })
    });
    if std::env::var_os("UNJW_TRACE_OPTIMIZATIONS").is_some() {
        let reason = match (&candidates, linker.interleavable_requests) {
            (None, _) => "deployment",
            (_, false) => "handler",
            (_, true) => "eligible",
        };
        eprintln!("unjw optimize servlet-slots reason={reason}");
    }
    // The closed-class check finishes after linking all reachable methods.
    if candidates.is_some() && !crate::wasm::split::enabled() {
        linker.servlet_phase(Phase::Direct);
    }
    linker.request_classes = candidates;
    linker.servlet = Some(plan);
    let mut exports = [
        (SERVLET_START, Phase::Start),
        (SERVLET_HANDLE, Phase::Handle),
        (SERVLET_STOP, Phase::Stop),
        (SERVLET_ASYNC_READ, Phase::AsyncRead),
        (SERVLET_ASYNC_WRITE, Phase::AsyncWrite),
        (SERVLET_UPGRADE_INIT, Phase::UpgradeInit),
        (SERVLET_UPGRADE_DESTROY, Phase::UpgradeDestroy),
    ]
    .map(|(name, phase)| (name, linker.servlet_phase(phase)))
    .to_vec();
    if asynchronous {
        for (name, phase) in [
            (SERVLET_ASYNC_RUN, Phase::AsyncRun),
            (SERVLET_ASYNC_DISPATCH, Phase::AsyncDispatch),
            (SERVLET_ASYNC_FINISH, Phase::AsyncFinish),
            (SERVLET_ASYNC_NOTIFY, Phase::AsyncNotify),
            (SERVLET_ASYNC_ERROR, Phase::AsyncError),
        ] {
            exports.push((name, linker.servlet_phase(phase)));
        }
        if linker.has_servlet_error_pages() {
            exports.push((
                SERVLET_ASYNC_ERROR_CAUSE,
                linker.servlet_phase(Phase::AsyncErrorCause),
            ));
        }
    }
    exports.push((
        archive_runtime::SERVLET_RELEASE_REQUEST_BEAN,
        linker.request(Task::ReleaseRequestBean),
    ));
    let bytes = emit_archive(
        linker,
        &exports,
        &[
            (SERVLET_SECTION, &mappings),
            (archive_runtime::web::SECTION, &web),
        ],
    )?;
    if let Some(validation) = validation {
        validation.run().context("executing CDI @Validation")?;
    }
    Ok(bytes)
}

#[derive(Default)]
struct LinkDependencies {
    direct: Vec<u32>,
    virtual_dispatch: Vec<(u32, u32)>,
    allocations: Vec<u32>,
}

fn required_linkage(
    entry_points: &[(&str, u32)],
    functions: &[LinkDependencies],
    mut deferred: HashMap<u32, anyhow::Error>,
) -> Result<()> {
    let mut pending: Vec<_> = entry_points.iter().map(|&(_, root)| root).collect();
    let mut seen = HashSet::new();
    // A virtual target reached only through objects created by an optional
    // initializer must not make that initializer required at link time.
    let allocated_in_guest: HashSet<_> = functions
        .iter()
        .flat_map(|function| function.allocations.iter().copied())
        .collect();
    let mut allocated = HashSet::new();
    let mut waiting: HashMap<u32, Vec<u32>> = HashMap::new();
    while let Some(function) = pending.pop() {
        if !seen.insert(function) {
            continue;
        }
        if let Some(error) = deferred.remove(&function) {
            return Err(error);
        }
        let dependencies = &functions[function as usize];
        pending.extend(dependencies.direct.iter().copied());
        for &class in &dependencies.allocations {
            if allocated.insert(class)
                && let Some(targets) = waiting.remove(&class)
            {
                pending.extend(targets);
            }
        }
        for &(class, target) in &dependencies.virtual_dispatch {
            if allocated.contains(&class) || !allocated_in_guest.contains(&class) {
                pending.push(target);
            } else {
                waiting.entry(class).or_default().push(target);
            }
        }
    }
    Ok(())
}

fn defer_code<R: Read + Seek>(
    signature: Signature,
    failure: anyhow::Error,
    default: Builtin,
    deferred: &mut HashMap<u32, anyhow::Error>,
    index: u32,
    linker: &mut Linker<R>,
) -> Definition {
    let (exception, message) =
        failure
            .downcast_ref::<LinkageFailure>()
            .map_or((default, failure.to_string()), |error| {
                (
                    error.class,
                    error.message.clone().unwrap_or_else(|| failure.to_string()),
                )
            });
    let text = concat::word(&message, linker);
    let mut code = Vec::new();
    exceptions::throw_new_with_message(linker.exception(exception), W::Call(text), &mut code);
    code.push(W::End);
    deferred.insert(index, failure);
    Definition::Method(signature, Body::new([], code))
}

fn emit_archive<R: Read + Seek>(
    linker: Linker<R>,
    entry_points: &[(&str, u32)],
    sections: &[(&str, &[u8])],
) -> Result<Vec<u8>> {
    Ok(emit_with_archive(linker, entry_points, sections)?.0)
}

// Discovery borrows the same deployment index and ZIP reader as the final link.
fn emit_with_archive<R: Read + Seek>(
    mut linker: Linker<R>,
    entry_points: &[(&str, u32)],
    sections: &[(&str, &[u8])],
) -> Result<(Vec<u8>, BinaryArchive<R>)> {
    use deployment::Phase;
    let proxy_index = linker
        .classes
        .shared_builtin_state()
        .then(|| linker.import(Import::ReadLocalProxyIndex));
    linker.configure_arena();
    let object_classifier = if linker.cross_image_classes() {
        linker.import(Import::ReadTransferredObjectClass);
        linker.import(Import::TransferredObjectAssignable);
        linker.import(Import::RegisteredClassAssignable);
        linker.dynamic_arrays()?;
        Some(linker.object_class_function())
    } else {
        None
    };
    let mut definitions = Vec::new();
    let mut failed_bootstraps = HashSet::new();
    // Keep separate dispatch batches even when wide and narrow literals alternate.
    let mut literal_slots = [batches::LiteralSlots::default(), batches::LiteralSlots::default()];
    let mut pending_image_methods = Vec::new();
    let mut pending_jsp = BTreeMap::new();
    let mut pending_agent_methods = Vec::new();
    let mut pending_agent_mirrors = Vec::new();
    let mut deferred = HashMap::new();
    let mut loader_callbacks = Vec::new();
    let mut annotated_types = deployment::injection::AnnotatedTypes::default();
    let mut handle_metadata = handle_metadata::Metadata::default();
    let mut emitted_handle_features = None;
    let track_requests = linker.classes.tracks_linkage_requests();
    #[cfg(test)]
    let mut discovery = size_profile::Discovery::start();
    loop {
        #[cfg(test)]
        if let Some(trace) = &mut discovery {
            trace.observe(&linker, None);
        }
        while let Some(task) = linker.queue.get(definitions.len()).cloned() {
            if let Task::Mirror(class) | Task::Initialize(class) = task
                && let Some(register) = linker.package_name_registration(class)
            {
                linker.request(register);
            }
            if let Task::Mirror(class) | Task::Initialize(class) = task {
                for (owner, target) in linker.classes.hierarchy_checks(class).to_vec() {
                    linker.request(Task::ModuleLinkage(owner, 0, target, Some(owner)));
                }
            }
            if track_requests {
                let requester = match &task {
                    Task::Method(method)
                    | Task::ArrayMethod(method, _)
                    | Task::InternalMethod(method, _)
                    | Task::LiteralProxyClass(method)
                    | Task::MonitorBody(method) => Some(method.class.clone()),
                    Task::Initialize(class) | Task::DefinedClassReflection(class, _) => {
                        Some(linker.classes.name(*class).to_owned())
                    }
                    _ => None,
                };
                linker.classes.set_linkage_requester(requester);
            }
            let mut definition = match task {
                Task::ResolveLinkageClass => {
                    let (signature, body) = resource::defined::resolve_linkage_class(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::VerifyHandlerType => {
                    let (signature, body) = resource::defined::verify_handler_type(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LoadVerificationClass => {
                    let (signature, body) =
                        resource::defined::load_verification_class(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ThrowVerifyError => {
                    let (signature, body) = resource::defined::throw_verify_error(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ScratchAvailable => Definition::ScratchAvailable,
                Task::SingleThreadedScan => Definition::SingleThreadedScan,
                Task::ArenaGrow => {
                    let cap_global = linker.arena_cap_global();
                    let oom = linker.exception(Builtin::OutOfMemoryError);
                    let (signature, body) = lower::arena::emit_grow(cap_global, oom);
                    Definition::Method(signature, body)
                }
                Task::TreeFold(build, fold) => {
                    let (signature, body) = lower::tree_fold::synthesize(&linker, build, fold, definitions.len() as u32)
                        .context("invalidated recursive fold plan")?;
                    Definition::Method(signature, body)
                }
                Task::ArenaAlloc(class) => {
                    let ptr_global = linker.arena_ptr_global();
                    let cap_global = linker.arena_cap_global();
                    let grow_fn = linker.request(Task::ArenaGrow);
                    let layout = linker
                        .arena_class(class)
                        .expect("arena class layout missing")
                        .clone();
                    let (signature, body) =
                        lower::arena::emit_alloc(&layout, ptr_global, cap_global, grow_fn);
                    Definition::Method(signature, body)
                }
                Task::CheckedLongRemainder => {
                    let error = linker.exception(Builtin::ArithmeticException);
                    let (signature, body) = remainder::checked_long(error);
                    Definition::Method(signature, body)
                }
                Task::FloatingRemainder(kind) => {
                    let (signature, body) = remainder::emit(kind);
                    Definition::Method(signature, body)
                }
                Task::DatePatternPreset(id, with_locale) => {
                    let (class, body) =
                        super::zoned_date_time::preset(id, with_locale, &mut linker);
                    let mut params = vec![Value::Ref(linker.runtime_string())];
                    if with_locale {
                        params.push(Value::Ref(linker.classes.load("java/util/Locale")?));
                    }
                    Definition::Method(
                        Signature {
                            params,
                            result: Some(Value::Ref(class)),
                        },
                        body,
                    )
                }
                Task::DecimalOverflow { .. } => {
                    let message = concat::word("Overflow", &mut linker);
                    let mut code = Vec::new();
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::ArithmeticException),
                        W::Call(message),
                        &mut code,
                    );
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: None,
                        },
                        Body::new([], code),
                    )
                }
                Task::ThrowNegativeArraySize => {
                    let (signature, body) = super::arrays::negative_size_error(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::NewImplicitNpe => {
                    let class = linker.exception(Builtin::NullPointerException);
                    let signature = Signature {
                        params: vec![Value::Ref(linker.runtime_string())],
                        result: Some(Value::Ref(class)),
                    };
                    let mut code = Vec::from(exceptions::implicit_npe(class, W::LocalGet(0)));
                    code.push(W::End);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::Initialize(class) => linker.initialization(class)?,
                Task::InitializeAwtComponent => Definition::Method(
                    Signature { params: vec![], result: None },
                    super::desktop::widgets::repaint::initialize(&mut linker)?,
                ),
                Task::InitializeNioProvider(asynchronous) => Definition::Method(
                    Signature { params: vec![], result: None },
                    super::filesystem::path::channel::socket::provider::initialize(asynchronous, &mut linker)?,
                ),
                Task::FormatLocale => {
                    let class =
                        linker.builtin_instance(Builtin::Collections(collections::Class::Locale));
                    let slot = linker.format_locale_slot();
                    let mut code = Vec::new();
                    collections::locale::emit_default(class, slot, 2, &mut linker, &mut code)?;
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(Value::Ref(class)),
                        },
                        Body::new([PAYLOAD], code),
                    )
                }
                Task::CharBuffer(operation) => {
                    let (signature, body) = operation.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::FillInputBuffer => {
                    let (signature, body) = resource::buffered::fill(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::HandleConstruct => Definition::HandleConstruct,
                Task::DirectHandleDispatch => Definition::DirectHandleDispatch,
                Task::DirectHandleKind | Task::DirectHandleMember => {
                    let kind = matches!(task, Task::DirectHandleKind);
                    linker.classes.load(if kind { "[B" } else { "[I" })?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Int],
                            result: Some(if kind { Value::Int } else { Value::Ref(OBJECT) }),
                        },
                        Body::new([], vec![W::Unreachable, W::End]),
                    )
                }
                Task::CdiTypedReferences => Definition::CdiTypedReferences,
                Task::CdiAnnotatedTypes => Definition::CdiAnnotatedTypes,
                Task::OverrideInjection => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 3],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    deployment::injection::override_injection(&mut linker)?,
                ),
                Task::InjectionPoints => Definition::InjectionPoints,
                Task::EventPoints => Definition::EventPoints,
                Task::EventTypes => Definition::EventTypes,
                Task::EventLiterals => Definition::EventLiterals,
                Task::InstanceWildcards => {
                    Definition::InstanceWildcards(super::documents::virtual_call(
                        Builtin::Object,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        &mut linker,
                    )?)
                }
                Task::CdiMatchingTypes => Definition::CdiMatchingTypes,
                Task::InstanceLiterals => Definition::InstanceLiterals,
                Task::InstanceClasses => Definition::InstanceClasses,
                Task::CdiLookup | Task::SelectedPoint => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    deployment::injection::lookup::body(
                        matches!(task, Task::SelectedPoint),
                        &mut linker,
                    )?,
                ),
                Task::MergeCdiQualifiers => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    deployment::injection::kinds::merge_qualifiers(&mut linker)?,
                ),
                Task::ValidateCdiQualifiers => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: None,
                    },
                    deployment::injection::kinds::validate_qualifiers(&mut linker)?,
                ),
                Task::CdiAnnotationRoles => Definition::CdiAnnotationRoles(
                    deployment::injection::kinds::platform(&mut linker)?,
                ),
                Task::ContextAccess => Definition::ContextAccess,
                Task::DestroyClient => Definition::DestroyClient,
                Task::ReleaseRequestBean => Definition::ReleaseRequestBean,
                Task::BeanSession => {
                    let context = linker.servlet.as_ref().unwrap().context_global();
                    let (signature, body) = servlet::bean_session(context, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ExtensionClient(class, identifier, archive, proxy) => {
                    use super::cdi::{
                        manager::contexts,
                        spi::{Class::BeanManager, call},
                    };
                    // Only the declaration is stable. Consult the active context
                    // on every invocation, even after a successful lookup.
                    let slot = linker.global(Value::Ref(OBJECT));
                    let mut code = vec![W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)];
                    code.extend(deployment::injection::manager_reference(
                        archive,
                        &mut linker,
                    ));
                    code.extend([
                        W::Call(identifier),
                        call(BeanManager, "getPassivationCapableBean", &mut linker)?,
                        W::GlobalSet(slot),
                        W::End,
                        W::GlobalGet(slot),
                    ]);
                    contexts::extension_destroy(proxy, &code, &mut linker)?;
                    code.push(W::LocalSet(0));
                    contexts::proxy_target(&mut linker, &mut code)?;
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(OBJECT); 2],
                            result: Some(Value::Ref(class)),
                        },
                        Body::new([PAYLOAD], code),
                    )
                }
                Task::ClientProxy(class, global) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2],
                        result: Some(Value::Ref(class)),
                    },
                    Body::new(
                        [],
                        vec![
                            W::GlobalGet(global),
                            W::RefIsNull,
                            W::If(BlockType::Empty),
                            W::StructNewDefault(class),
                            W::GlobalSet(global),
                            W::End,
                            W::GlobalGet(global),
                            W::End,
                        ],
                    ),
                ),
                Task::AroundInvoke(class, method, reference) => {
                    invocation::around(class, method, &reference, &mut linker)?
                }
                Task::LifecycleInvoke(ctx) => invocation::wrapper(ctx, &mut linker)?,
                Task::InvocationContext(class, reference) => {
                    invocation::invoke(class, &reference, &mut linker)?
                }
                Task::DirectDecorator(class, start, reference) => {
                    invocation::direct::dispatch(class, start, &reference, &mut linker)?
                }
                Task::DecoratorSelf(owner, virtual_call, reference) => {
                    invocation::direct::self_call(owner, virtual_call, &reference, &mut linker)?
                }
                Task::DecoratorInvoke(class, method, reference) => {
                    let mut signature = linker.signature(&reference.descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let mut code = vec![];
                    super::documents::field(
                        class,
                        linker.classes.field_index(class, 0),
                        0,
                        &mut code,
                    );
                    code.extend((1..signature.params.len() as u32).map(W::LocalGet));
                    code.extend([W::Call(method), W::End]);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::ClientInvoke(factory, method, reference) => {
                    let mut signature = linker.signature(&reference.descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let mut code =
                        vec![W::RefNull(NULL_REF), W::RefNull(NULL_REF), W::Call(factory)];
                    code.extend((1..signature.params.len() as u32).map(W::LocalGet));
                    code.extend([W::Call(method), W::End]);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::ReleaseDependents => Definition::ReleaseDependents,
                // Resolve lazy edges after the enclosing eager graph has linked.
                // A -> Provider<B> -> A is valid even though A -> B -> A is not.
                Task::ProviderTarget(bean) => {
                    let class = bean.class;
                    let factory = deployment::injection::build(bean, &mut linker)?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(OBJECT); 2],
                            result: Some(Value::Ref(class)),
                        },
                        Body::new(
                            [],
                            vec![W::LocalGet(0), W::LocalGet(1), W::Call(factory), W::End],
                        ),
                    )
                }
                Task::UnboxInjection(primitive) => {
                    let class = linker.builtin_instance(Builtin::Wrapper(primitive));
                    let (signature, body) = deployment::injection::unbox(primitive, class);
                    Definition::Method(signature, body)
                }
                Task::Dispose(holder, method) => {
                    let body = deployment::injection::dispose(holder, &method, &mut linker)
                        .with_context(|| {
                            format!("linking disposer {}.{}", method.class, method.name)
                        })?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(OBJECT)],
                            result: None,
                        },
                        body,
                    )
                }
                Task::SyntheticDispose(index) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: None,
                    },
                    linker.injection_bodies[index]
                        .take()
                        .context("missing CDI synthetic disposer")?,
                ),
                Task::QualifierPredicate(index) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: Some(Value::Int),
                    },
                    linker.injection_bodies[index]
                        .take()
                        .context("missing CDI qualifier matcher")?,
                ),
                Task::Discovery(index) => Definition::Method(
                    Signature {
                        params: vec![],
                        result: None,
                    },
                    linker.injection_bodies[index]
                        .take()
                        .context("missing CDI discovery driver")?,
                ),
                Task::TransientInjection(index) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 3],
                        result: None,
                    },
                    linker.injection_bodies[index]
                        .take()
                        .context("missing transient injection")?,
                ),
                Task::BeanFactory(bean) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2],
                        result: Some(Value::Ref(bean.class)),
                    },
                    linker
                        .bean_factories
                        .remove(&bean)
                        .context("missing bean factory")?,
                ),
                Task::DirectHandleAdapter(index) => {
                    let body = linker.handle_adapters[index]
                        .body
                        .take()
                        .context("missing direct handle adapter")?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(OBJECT)],
                            result: Some(Value::Ref(OBJECT)),
                        },
                        body,
                    )
                }
                Task::HandleBind(find) => {
                    use super::language::method_handle::binding;
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    let mut signature = linker.signature(binding::BIND)?;
                    signature.params.insert(0, Value::Ref(lookup));
                    let mut code = Vec::new();
                    let locals = binding::lookup(find, &mut linker, &mut code)?;
                    code.push(W::End);
                    Definition::Method(signature, Body::new(locals, code))
                }
                Task::SpecialAdapter => {
                    linker.classes.load("[I")?;
                    Definition::SpecialAdapter
                }
                Task::HandleFindSpecial => {
                    use super::language::method_handle::special;
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    let mut signature = linker.signature(special::FIND)?;
                    signature.params.insert(0, Value::Ref(lookup));
                    Definition::Method(signature, special::lookup(lookup, &mut linker)?)
                }
                Task::HandleFindConstructor(search) => {
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    let mut signature = linker
                        .signature(super::language::method_handle::member::FIND_CONSTRUCTOR)?;
                    signature.params.insert(0, Value::Ref(lookup));
                    let mut code = Vec::new();
                    let locals = super::language::method_handle::member::constructor(
                        lookup,
                        Some(search),
                        &mut linker,
                        &mut code,
                    )?;
                    code.push(W::End);
                    Definition::Method(signature, Body::new(locals, code))
                }
                Task::HandleFind(is_static, search) => {
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    let mut signature =
                        linker.signature(super::language::method_handle::member::FIND)?;
                    signature.params.insert(0, Value::Ref(lookup));
                    let mut code = Vec::new();
                    let locals = super::language::method_handle::member::find(
                        lookup,
                        is_static,
                        Some(search),
                        &mut linker,
                        &mut code,
                    )?;
                    code.push(W::End);
                    Definition::Method(signature, Body::new(locals, code))
                }
                Task::ExplicitHandleConversion => {
                    let (signature, body) =
                        super::language::method_handle::explicit::convert(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::HandleConversion => {
                    let (signature, body) =
                        super::language::method_handle::varargs::check(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::HandleDispatch => {
                    emitted_handle_features = Some(linker.handle_features);
                    let (signature, body) = super::language::method_handle::dispatch(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::HandleInvoke(site, reference) => {
                    let (signature, body) =
                        super::language::method_handle::invoke(site, &reference, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LazyVariableAccess(_, write, target) => {
                    let call = if write {
                        Call::Set(None)
                    } else {
                        Call::Get(None)
                    };
                    let signature = call.signature(true, &mut linker)?;
                    let mut code: Vec<_> = (0..signature.params.len() as u32)
                        .map(W::LocalGet)
                        .collect();
                    code.extend([W::Call(target), W::End]);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::VarHandleAccess(reference) => {
                    let (signature, body) =
                        super::language::var_handle::access(&reference, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::FieldHandleFind(access, static_field, search) => {
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    let class = linker.classes.load_builtin(Builtin::Class);
                    let string = linker.runtime_string();
                    let result = linker.classes.load_builtin(
                        if access == super::language::var_handle::fields::Access::Variable {
                            super::language::var_handle::HANDLE
                        } else {
                            super::language::method_handle::HANDLE
                        },
                    );
                    let mut code = Vec::new();
                    let locals = super::language::var_handle::fields::create(
                        access,
                        static_field,
                        lookup,
                        search,
                        &mut linker,
                        &mut code,
                    )?;
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: vec![
                                Value::Ref(lookup),
                                Value::Ref(class),
                                Value::Ref(string),
                                Value::Ref(class),
                            ],
                            result: Some(Value::Ref(result)),
                        },
                        Body::new(locals, code),
                    )
                }
                Task::HandleFieldSearch(enumerator) => {
                    let recurse = linker.request(Task::HandleFieldSearch(enumerator));
                    let (signature, body) = super::language::var_handle::fields::search(
                        recurse,
                        enumerator,
                        &mut linker,
                    )?;
                    Definition::Method(signature, body)
                }
                Task::NestHost => {
                    let (signature, body) = resource::class_type::nest::host(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Nestmates => {
                    let (signature, body) = resource::class_type::nest::same(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::ResolvedAccessError => {
                    let mut code = Vec::new();
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::IllegalAccessError),
                    ));
                    code.push(W::End);
                    Definition::Method(command::signature(), Body::new([], code))
                }
                Task::ThrowingDefault {
                    class,
                    name,
                    exception,
                    message,
                } => {
                    let mut code = Vec::new();
                    emit_dispatch_exception(exception, Some(message), &mut code);
                    code.push(W::End);
                    let mut body = Body::new([], code);
                    body.trace = class.map(|class| archive_runtime::stack_trace::Frame {
                        class: linker.classes.binary_name(class),
                        method: name,
                        sites: Vec::new(),
                        descriptor: String::new(),
                        file: linker
                            .classes
                            .file(class)
                            .and_then(|file| file.source_file.clone()),
                        hidden_at_capture: false,
                        app_loader: linker.classes.trace_app_loader(linker.classes.name(class)),
                        definition: linker.classes.trace_definition(linker.classes.name(class)),
                        entry: 0,
                        lines: Vec::new(),
                    });
                    Definition::Method(command::signature(), body)
                }
                Task::Virtual(call) => {
                    let mut signature = linker.signature(&call.method.descriptor)?;
                    signature.params.insert(0, Value::Ref(call.receiver));
                    let declaration = linker
                        .classes
                        .load(&call.method.class)
                        .and_then(|owner| linker.find_method(owner, &call.method, true));
                    match declaration {
                        Ok(declaration)
                            if declaration.owner == OBJECT
                                && call.method.name == "getClass"
                                && call.method.descriptor == "()Ljava/lang/Class;" =>
                        {
                            Definition::Method(
                                signature,
                                Body::new(
                                    [],
                                    vec![
                                        W::LocalGet(0),
                                        W::Call(linker.object_class_function()),
                                        W::End,
                                    ],
                                ),
                            )
                        }
                        // wait and notify are final. The caller's monitor table and
                        // scheduler own the lock even after a receiver has been
                        // published to another Wasm image (e.g. a timer worker).
                        Ok(declaration)
                            if declaration.owner == OBJECT
                                && scheduler::ObjectMonitor::find(
                                    &call.method.name, &call.method.descriptor,
                                ).is_some() =>
                        {
                            let target = linker.request(Task::Method(declaration.method));
                            let mut body: Vec<_> = (0..signature.params.len() as u32)
                                .map(W::LocalGet)
                                .collect();
                            body.extend([W::Call(target), W::End]);
                            Definition::Method(signature, Body::new([], body))
                        }
                        Ok(declaration) => {
                            let incompatible = linker
                                .classes
                                .is_interface(call.receiver)
                                .then(|| linker.exception(Builtin::IncompatibleClassChangeError));
                            let overridable = declaration.access & (FINAL | PRIVATE) == 0
                                && linker.classes.access(call.receiver) & FINAL == 0;
                            let builtin_owner = linker.classes.builtin(declaration.owner).is_some();
                            let interface = linker.classes.is_interface(call.receiver);
                            let open = if overridable {
                                let symbolic_owner =
                                    if builtin_owner && linker.classes.shared_mirrors() {
                                        call.receiver
                                    } else {
                                        declaration.owner
                                    };
                                let identity = linker.classes.defined_identity(symbolic_owner);
                                let archive = linker.classes.archive_key(symbolic_owner);
                                let owner = if let Some(identity) = identity {
                                    Some((
                                        DispatchDeclaration::Defined(identity.id),
                                        identity.archive.map_or_else(
                                            || identity.id.to_string(),
                                            |key| dynamic_class::binding_member(&key),
                                        ),
                                    ))
                                } else {
                                    archive.map(|key| {
                                        (
                                            DispatchDeclaration::Archive(
                                                linker
                                                    .request(Task::ArchiveClassId(symbolic_owner)),
                                            ),
                                            dynamic_class::binding_member(&key),
                                        )
                                    })
                                };
                                owner.map(|(origin, key)| {
                                    let fallback = if builtin_owner {
                                        Task::BuiltinVirtualImport(
                                            interface,
                                            call.method.clone(),
                                            dynamic_class::APPLICATION_BUILTIN_DISPATCH_MODULE,
                                        )
                                    } else {
                                        Task::DefinedVirtualImport(key, declaration.method)
                                    };
                                    DefinedDispatch {
                                        declaration: origin,
                                        receiver: linker.import(Import::DefinedVirtualReceiver),
                                        fallback: linker.request(fallback),
                                    }
                                })
                            } else {
                                None
                            };
                            let builtin = if linker.classes.portable_builtins()
                                && linker.classes.builtin(call.receiver).is_some()
                            {
                                let receiver = linker.classes.binary_name(call.receiver);
                                // A foreign application subclass can inherit a final
                                // method even when this image never allocates its base.
                                // Dispatch on the receiver's image in that case too.
                                let open = linker.classes.shared_mirrors()
                                    && declaration.access & PRIVATE == 0
                                    && linker.classes.access(call.receiver) & FINAL == 0;
                                let module = if open {
                                    dynamic_class::VIRTUAL_DISPATCH_MODULE
                                } else {
                                    dynamic_class::BUILTIN_DISPATCH_MODULE
                                };
                                Some(BuiltinDispatch {
                                    registered: linker.registered_receivers(),
                                    assignable: linker
                                        .request(Task::BuiltinReceiver(receiver, open)),
                                    fallback: linker.request(Task::BuiltinVirtualImport(
                                        interface,
                                        call.method.clone(),
                                        module,
                                    )),
                                    open,
                                })
                            } else {
                                None
                            };
                            let proxy_override = declaration.owner == OBJECT
                                && (call.receiver == OBJECT
                                    || linker.classes.builtin(call.receiver)
                                        == Some(Builtin::Proxy))
                                && proxy::is_object_method(&call.method);
                            let synthetic = if overridable
                                && (interface || proxy_override)
                                && linker.classes.shared_builtin_state()
                            {
                                let (kind, receiver_mirror) = linker.class_mirror(call.receiver);
                                let Value::Ref(mirror_type) = kind else {
                                    unreachable!("Class reference");
                                };
                                Some(SyntheticDispatch {
                                    transfers: linker.synthetic_transfers(),
                                    probe: linker.request(Task::SyntheticVirtualImport(
                                        call.method.clone(),
                                        false,
                                    )),
                                    receiver_mirror,
                                    mirror_type,
                                    assignable: linker.import(Import::TransferredObjectAssignable),
                                    fallback: linker.request(Task::SyntheticVirtualImport(
                                        call.method.clone(),
                                        true,
                                    )),
                                })
                            } else {
                                None
                            };
                            Definition::Virtual(
                                signature,
                                call,
                                linker.exception(Builtin::NullPointerException),
                                incompatible,
                                open,
                                builtin,
                                synthetic,
                            )
                        }
                        Err(error) if linker.defer_optional_linkage() => defer_code(
                            signature,
                            error,
                            Builtin::NoSuchMethodError,
                            &mut deferred,
                            definitions.len() as u32,
                            &mut linker,
                        ),
                        Err(error) => return Err(error),
                    }
                }
                Task::ValidateOpenType => Definition::Method(
                    linker.signature("(Ljava/lang/reflect/Type;)V")?,
                    super::language::management::jmx::openmbean::handler::validate_type(
                        &mut linker,
                    )?,
                ),
                Task::ManagementData(mapping) => Definition::Method(
                    linker.signature("(Ljava/lang/Object;)Ljava/lang/Object;")?,
                    mapping.emit(&mut linker)?,
                ),
                Task::FromOpenValue => Definition::Method(
                    linker.signature(
                        "(Ljava/lang/Object;Ljava/lang/reflect/Type;)Ljava/lang/Object;",
                    )?,
                    super::language::management::jmx::openmbean::handler::convert(&mut linker)?,
                ),
                Task::DeepArrayText => Definition::Method(
                    linker
                        .signature("([Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/String;")?,
                    super::arrays::deep_text(&mut linker)?,
                ),
                Task::EnumView(method) => linker.compile_enum_view(&method)?,
                Task::EnumSnapshot => linker.enum_snapshot(),
                Task::Array(ArrayHelper::MultiByClass) => Definition::Method(
                    ArrayHelper::MultiByClass.signature(),
                    super::arrays::reflect::allocate_dimensions(&mut linker)?,
                ),
                Task::Array(operation) => {
                    let exception = match operation {
                        ArrayHelper::Test(_)
                        | ArrayHelper::StoreFits
                        | ArrayHelper::NewByClass
                        | ArrayHelper::Multi { .. } => None,
                        ArrayHelper::Store => Some(linker.exception(Builtin::ArrayStoreException)),
                        ArrayHelper::Clone | ArrayHelper::NewLike => {
                            Some(linker.exception(Builtin::NullPointerException))
                        }
                        ArrayHelper::MultiByClass => unreachable!("handled above"),
                    };
                    Definition::Array(operation, exception)
                }
                Task::ArrayCopyMessage => Definition::Method(
                    linker.signature(
                        "(Ljava/lang/Object;ILjava/lang/Object;III)Ljava/lang/String;",
                    )?,
                    ArrayCopy::message_body(&mut linker)?,
                ),
                Task::ArrayCopy => Definition::ArrayCopy(ArrayCopy {
                    message: (linker.classes.target_release() >= 11)
                        .then(|| linker.request(Task::ArrayCopyMessage)),
                    null_pointer: linker.exception(Builtin::NullPointerException),
                    bounds: linker.exception(Builtin::ArrayIndexOutOfBoundsException),
                    incompatible: linker.exception(Builtin::ArrayStoreException),
                    store_check: linker.array_helper(ArrayHelper::StoreFits),
                }),
                Task::SignalHost(op) => {
                    let (name, descriptor) = op.binding();
                    Definition::VirtualImport(
                        linker.signature(descriptor)?,
                        crate::wasm::signals::MODULE,
                        name.into(),
                    )
                }
                Task::SignalPoll => Definition::Method(
                    linker.signature("()V")?,
                    super::unsupported::poll_signals(&mut linker)?,
                ),
                Task::Import(import) => {
                    if import == Import::BeginDefinedClass
                        && linker.classes.archive_linkage_enabled()
                    {
                        let loader = linker.classes.load_builtin(Builtin::ClassLoader);
                        use dynamic_class::ResourceReceiver;
                        for op in dynamic_class::LOADER_CALLBACKS {
                            let owner = match op.receiver {
                                ResourceReceiver::Loader => Builtin::ClassLoader,
                                ResourceReceiver::Enumeration => {
                                    Builtin::Collections(collections::Class::Enumeration)
                                }
                                ResourceReceiver::Url => Builtin::Url,
                                ResourceReceiver::Connection => Builtin::UrlConnection,
                            };
                            let method = MethodRef {
                                class: owner.name().into(),
                                name: op.name.into(),
                                descriptor: op.descriptor.into(),
                            };
                            let interface = op.receiver == ResourceReceiver::Enumeration;
                            let callback = linker.virtual_call(loader, &method, interface)?.0;
                            loader_callbacks.push((op.export, callback));
                        }
                    }
                    Definition::Import(import)
                }
                Task::DefinedVirtualImport(owner, method) => {
                    let mut signature = linker.signature(&method.descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let descriptor = linker.classes.original_descriptor(&method.descriptor);
                    let name = format!("{owner}/{}{descriptor}", method.name);
                    Definition::VirtualImport(signature, dynamic_class::DISPATCH_MODULE, name)
                }
                Task::ResolvedConstructorImport(descriptor) => {
                    let mut signature = linker.signature(&descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    signature
                        .params
                        .push(Value::Ref(linker.builtin_instance(Builtin::Class)));
                    signature.params.push(Value::Int);
                    signature.result = Some(Value::Int);
                    Definition::VirtualImport(
                        signature,
                        dynamic_class::CONSTRUCTOR_MODULE,
                        descriptor,
                    )
                }
                Task::BuiltinStaticField(reference) => {
                    let owner = linker.classes.load(&reference.class)?;
                    let slot = linker.constant_field(owner, &reference, true)?;
                    let initialize = linker.initialize(slot.owner);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(slot.kind),
                        },
                        Body::new(
                            [],
                            vec![W::Call(initialize), W::GlobalGet(slot.index), W::End],
                        ),
                    )
                }
                Task::SymbolicField(operation, descriptor) => {
                    let kind = field_type(&descriptor, |_| Ok(OBJECT))?;
                    let mirror = linker.builtin_instance(Builtin::Class);
                    let chars = linker.classes.load("[C")?;
                    let mut params = Vec::new();
                    if !operation.is_static() {
                        params.push(Value::Ref(OBJECT));
                    }
                    if operation.write() {
                        params.push(kind);
                    }
                    params.extend([
                        Value::Ref(mirror),
                        Value::Ref(mirror),
                        Value::Int,
                        Value::Int,
                        Value::Ref(chars),
                    ]);
                    Definition::VirtualImport(
                        Signature {
                            params,
                            result: (!operation.write()).then_some(kind),
                        },
                        dynamic_class::FIELD_MODULE,
                        format!("{}/{descriptor}", operation.name()),
                    )
                }
                Task::SymbolicInvocation(kind, descriptor) => {
                    let mut signature = Signature::parse(&descriptor, |_| Ok(OBJECT))?;
                    if !kind.is_static() {
                        signature.params.insert(0, Value::Ref(OBJECT));
                    }
                    let mirror = linker.builtin_instance(Builtin::Class);
                    signature
                        .params
                        .extend([Value::Ref(mirror), Value::Ref(mirror), Value::Int]);
                    Definition::VirtualImport(
                        signature,
                        dynamic_class::INVOCATION_MODULE,
                        format!("{}/{descriptor}", kind.name()),
                    )
                }
                Task::InvocationEntry {
                    caller,
                    actual,
                    synthetic,
                    kind,
                    interface,
                    target,
                } => {
                    linker
                        .classes
                        .set_linkage_requester(Some(linker.classes.name(caller).to_owned()));
                    let mut signature = Signature::parse(&target.descriptor, |_| Ok(OBJECT))?;
                    if !kind.is_static() {
                        signature.params.insert(0, Value::Ref(OBJECT));
                    }
                    let mut code = Vec::new();
                    match linker
                        .invocation_target(caller, actual, synthetic, &target, kind, interface)
                    {
                        Ok((dispatch, constraint)) => {
                            if let Some(check) = constraint {
                                code.push(W::Call(check));
                            }
                            match dispatch {
                                DispatchTarget::Method(function) => {
                                    code.extend(
                                        (0..signature.params.len() as u32).map(W::LocalGet),
                                    );
                                    code.push(W::Call(function));
                                }
                                failure => failure.emit(&mut code),
                            }
                        }
                        Err(mut error) => {
                            linker.invocation_error_message(&target, kind, interface, &mut error);
                            lower::linkage_throw(
                                &mut linker,
                                error,
                                0,
                                signature.result,
                                &mut code,
                            )?
                        }
                    }
                    code.push(W::End);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::ThrowFieldLinkage => {
                    use dynamic_class::FieldError;
                    let chars = linker.classes.load("[C")?;
                    let string = linker.runtime_string();
                    let mut code = vec![
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        W::RefCastNonNull(HeapType::Concrete(chars)),
                        W::StructNew(string),
                        W::LocalSet(1),
                        W::End,
                    ];
                    for (error, class) in [
                        (FieldError::Missing, Builtin::NoSuchFieldError),
                        (FieldError::Inaccessible, Builtin::IllegalAccessError),
                        (FieldError::LoaderConstraint, Builtin::LinkageError),
                        (FieldError::WrongKind, Builtin::IncompatibleClassChangeError),
                        (FieldError::NullReceiver, Builtin::NullPointerException),
                    ] {
                        code.extend([
                            W::LocalGet(0),
                            W::I32Const(error as i32),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                        ]);
                        exceptions::throw_new_with_message(
                            linker.exception(class),
                            W::LocalGet(1),
                            &mut code,
                        );
                        code.push(W::End);
                    }
                    code.extend([W::Unreachable, W::End]);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Int, Value::Ref(chars)],
                            result: None,
                        },
                        Body::new([], code),
                    )
                }
                Task::BuiltinReceiver(name, open) => Definition::VirtualImport(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: Some(Value::Int),
                    },
                    if open {
                        dynamic_class::VIRTUAL_RECEIVER_MODULE
                    } else {
                        dynamic_class::BUILTIN_RECEIVER_MODULE
                    },
                    name,
                ),
                Task::BuiltinVirtualImport(interface, method, module) => {
                    let mut signature = linker.signature(&method.descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let descriptor = linker.classes.original_descriptor(&method.descriptor);
                    let name = format!(
                        "{}/{}/{}.{}{descriptor}",
                        linker.classes.target_release(),
                        u8::from(interface),
                        method.class,
                        method.name,
                    );
                    Definition::VirtualImport(signature, module, name)
                }
                Task::SyntheticVirtualImport(method, invoke) => {
                    let (module, mut signature) = if invoke {
                        (
                            dynamic_class::SYNTHETIC_INVOKE_MODULE,
                            linker.signature(&method.descriptor)?,
                        )
                    } else {
                        (
                            dynamic_class::SYNTHETIC_PROBE_MODULE,
                            Signature {
                                params: Vec::new(),
                                result: Some(Value::Int),
                            },
                        )
                    };
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let descriptor = linker.classes.original_descriptor(&method.descriptor);
                    Definition::VirtualImport(
                        signature,
                        module,
                        format!("{}{descriptor}", method.name),
                    )
                }
                Task::SyntheticInvocationEntry(symbolic, method) => {
                    let mut signature = Signature::parse(&method.descriptor, |_| Ok(OBJECT))?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let probe = linker.request(Task::SyntheticVirtualImport(method.clone(), false));
                    let invoke = linker.request(Task::SyntheticVirtualImport(method, true));
                    let mut code = vec![W::LocalGet(0)];
                    linker.type_test(symbolic, &mut code);
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::IncompatibleClassChangeError),
                    ));
                    code.extend([
                        W::End,
                        W::LocalGet(0),
                        W::Call(probe),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::AbstractMethodError),
                    ));
                    code.push(W::End);
                    code.extend((0..signature.params.len() as u32).map(W::LocalGet));
                    code.extend([W::Call(invoke), W::End]);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::DispatchEntry(class, kind, method) => {
                    let interface = match kind {
                        DispatchEntryKind::Builtin(interface) => interface,
                        DispatchEntryKind::LambdaInherited => true,
                    };
                    let owner = linker.classes.load(&method.class)?;
                    let mut signature = linker.signature(&method.descriptor)?;
                    if matches!(kind, DispatchEntryKind::Builtin(_)) {
                        linker.retain_callback_receivers(&signature);
                    }
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let mut code = match linker.virtual_target(class, owner, interface, &method)? {
                        DispatchTarget::Method(target) => {
                            let mut code: Vec<_> = (0..signature.params.len() as u32)
                                .map(W::LocalGet)
                                .collect();
                            code.push(W::Call(target));
                            code
                        }
                        failure => {
                            let mut code = Vec::new();
                            failure.emit(&mut code);
                            code
                        }
                    };
                    code.push(W::End);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::ArchiveClassId(class) => {
                    let global = linker.global(Value::Int);
                    let (mirror, read_mirror) = linker.class_mirror(class);
                    let Value::Ref(mirror) = mirror else {
                        unreachable!()
                    };
                    let read = linker.import(Import::ReadArchiveClassId);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(Value::Int),
                        },
                        Body::new(
                            [],
                            vec![
                                W::GlobalGet(global),
                                W::I32Eqz,
                                W::If(BlockType::Empty),
                                W::Call(read_mirror),
                                W::RefCastNonNull(HeapType::Concrete(mirror)),
                                W::Call(read),
                                W::GlobalSet(global),
                                W::End,
                                W::GlobalGet(global),
                                W::End,
                            ],
                        ),
                    )
                }
                Task::MemberConstraint(from, owner, descriptor) => {
                    let state = linker.global(Value::Int);
                    let text = concat::word(&descriptor, &mut linker);
                    let string = linker.runtime_string();
                    let chars = linker.classes.load("[C")?;
                    let impose = linker.import(Import::ImposeLoadingConstraint);
                    let mut code = vec![
                        W::GlobalGet(state),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(from),
                        W::I32Const(owner),
                        W::Call(text),
                        W::RefCastNonNull(HeapType::Concrete(string)),
                        W::StructGet {
                            struct_type_index: string,
                            field_index: 0,
                        },
                        W::RefCastNonNull(HeapType::Concrete(chars)),
                        W::Call(impose),
                        W::I32Const(1),
                        W::I32Add,
                        W::GlobalSet(state),
                        W::End,
                        W::GlobalGet(state),
                        W::I32Const(2),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ];
                    let detail = concat::word(
                        &format!("loader constraint violation: {descriptor}"),
                        &mut linker,
                    );
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::LinkageError),
                        W::Call(detail),
                        &mut code,
                    );
                    code.extend([W::End, W::End]);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: None,
                        },
                        Body::new([], code),
                    )
                }
                Task::ConstrainedCall {
                    target,
                    descriptor,
                    receiver,
                    check,
                } => {
                    let mut signature = linker.signature(&descriptor)?;
                    if let Some(receiver) = receiver {
                        signature.params.insert(0, Value::Ref(receiver));
                    }
                    let mut code = vec![W::Call(check)];
                    code.extend((0..signature.params.len() as u32).map(W::LocalGet));
                    code.extend([W::Call(target), W::End]);
                    Definition::Method(signature, Body::new([], code))
                }
                Task::RegisterFinalizable => Definition::RegisterFinalizable(
                    super::finalization::Registration::prepare(&mut linker),
                ),
                Task::FutureRefresh => {
                    let (signature, body) = concurrent::refresh(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::FutureSupport(support) => {
                    let (signature, body) = support.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::HttpUpload(support) => {
                    let (signature, body) = support.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DomNode => {
                    let (signature, body) = super::documents::dom::node_wrapper(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LauncherSetup(agent, main) => {
                    let status = linker.command_status();
                    Definition::Method(
                        command::signature(),
                        command::Agent::setup(agent, main, status, &mut linker)?,
                    )
                }
                Task::Start(main) => Definition::Start {
                    main,
                    status: linker.command_status(),
                    exit: linker.import(Import::Exit),
                },
                Task::BootPhase(launch, phase) => {
                    let (signature, body) = phase.emit(launch, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BrowserPaintable => Definition::Method(
                    Signature { params: vec![Value::Ref(OBJECT)], result: Some(Value::Int) },
                    Body::new([], vec![W::Unreachable, W::End]),
                ),
                Task::BrowserLoop => {
                    let display = linker.browser.context("missing browser display")?;
                    let signature = Signature { params: vec![Value::Ref(OBJECT), Value::Int], result: None };
                    Definition::Method(signature, display.event_loop(&mut linker)?)
                }
                Task::Main(launch) => {
                    let status = linker.command_status();
                    Definition::Method(
                        command::signature(),
                        command::emit(launch, status, &mut linker)?,
                    )
                }
                Task::MainWithScopes(main) => {
                    // The launcher handles uncaught exceptions inside main. Unwind
                    // on its continuation while child threads can still run.
                    let code = vec![
                        W::Call(main),
                        W::RefNull(NULL_REF),
                        W::Call(linker.drain_task_scopes()),
                        W::Drop,
                        W::End,
                    ];
                    Definition::Method(command::signature(), Body::new([], code))
                }
                Task::ScheduleMain(main) => {
                    let main = if linker.classes.target_release() >= 21 {
                        linker.request(Task::MainWithScopes(main))
                    } else {
                        main
                    };
                    let mut code = vec![W::Call(linker.request(Task::MainThread)), W::LocalSet(0)];
                    scheduler::spawn(0, main, &mut linker, &mut code);
                    code.extend([
                        W::Call(linker.thread_op(scheduler::Operation::Drive)),
                        W::End,
                    ]);
                    Definition::Method(command::signature(), Body::new([PAYLOAD], code))
                }

                Task::Compute(phase) => compute::emit(phase, &mut linker),
                Task::Servlet(Phase::Start) => Definition::ServletStart,
                // The dynamic servlet factory is discovered while linking startup code.
                Task::Servlet(Phase::Dispatch) => Definition::ServletDispatch,
                Task::Servlet(Phase::Stop) => Definition::ServletStop,
                Task::Servlet(Phase::SessionExpire) => {
                    let (signature, body) = servlet::session_expiry(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::Servlet(Phase::SessionConsume) => {
                    let (signature, body) = servlet::session_consume(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Servlet(Phase::SessionBinding { bound }) => {
                    let (signature, body) = servlet::session_binding(bound, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Servlet(phase) => {
                    let (signature, body) = linker.servlet.as_ref().unwrap().emit(phase);
                    Definition::Method(signature, body)
                }
                Task::ServletTrailerSupplier => {
                    let (signature, body) = servlet::response_trailers::supplier(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ServletAllow => {
                    Definition::ServletAllow(servlet::methods::Allow::new(&mut linker))
                }
                Task::DfaMatch(slow) => {
                    let string = linker.runtime_string();
                    let pattern = linker
                        .classes
                        .load_builtin(Builtin::Text(super::text::Class::RegexPattern));
                    let mut code = Vec::new();
                    super::documents::nonnull(0, &mut linker, &mut code);
                    code.push(W::Call(linker.initialize(pattern)));
                    super::documents::nonnull(1, &mut linker, &mut code);
                    code.extend(standard::string_storage(0, string));
                    code.extend(standard::string_storage(1, string));
                    code.extend([
                        W::I32Const(i32::from(linker.classes.target_release())),
                        W::Call(linker.import(Import::RegexDfaMatch)),
                        W::LocalTee(2),
                        W::I32Const(0),
                        W::I32LtS,
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::Call(slow),
                        W::Else,
                        W::LocalGet(2),
                        W::End,
                        W::End,
                    ]);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(string); 2],
                            result: Some(Value::Int),
                        },
                        Body::new([ValType::I32], code),
                    )
                }
                Task::CompactMatch(plan) => {
                    let string = linker.runtime_string();
                    let pattern = linker
                        .classes
                        .load_builtin(Builtin::Text(super::text::Class::RegexPattern));
                    let mut code = Vec::new();
                    super::documents::nonnull(0, &mut linker, &mut code);
                    code.push(W::Call(linker.initialize(pattern)));
                    super::documents::nonnull(1, &mut linker, &mut code);
                    code.extend(standard::string_storage(0, string));
                    code.extend(plan.map(W::I64Const));
                    code.extend([W::Call(linker.import(Import::RegexCompactMatch)), W::End]);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(string); 2],
                            result: Some(Value::Int),
                        },
                        Body::new([], code),
                    )
                }
                Task::KnownStringDecoding { range } => {
                    let (signature, body) =
                        super::documents::streams::known_string_decoding(range, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::KnownStringEncoding(kind) => {
                    let (signature, body) =
                        super::documents::streams::known_string_encoding(kind, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LiteralHash(id) => Definition::LiteralHash(id),
                Task::LiteralHashSet(set, slow) => linker.literal_hash_set(set, slow, &definitions),
                Task::Literal(literal) => {
                    let latin = literal.iter().all(|&unit| unit <= 255);
                    let chars = linker.classes.load(if latin { "[B" } else { "[C" })?;
                    let string = linker.classes.load_builtin(Builtin::String);
                    let data = linker.data.append_text(&literal, latin)?;
                    let (global, slot) = literal_slots[usize::from(latin)]
                        .allocate(&mut linker, string, data.segment);
                    Definition::StringLiteral {
                        chars,
                        string,
                        global,
                        slot,
                        data,
                    }
                }
                Task::BuiltinClassStream => {
                    let mirror = linker.builtin_instance(Builtin::Class);
                    let string = linker.runtime_string();
                    let result = linker
                        .classes
                        .load_builtin(resource::Lookup::Stream.result());
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(mirror), Value::Ref(string)],
                            result: Some(Value::Ref(result)),
                        },
                        resource::loader::builtin_class_stream(mirror, &mut linker)?,
                    )
                }
                Task::ResourceSearch => {
                    let table = linker.resource_table()?;
                    Definition::Method(
                        table.signature(Value::Int),
                        table.search_body(linker.exception(Builtin::NullPointerException)),
                    )
                }
                Task::ResourceUrlByAddress => {
                    let (signature, body) = linker.resource_table()?.url_by_address(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::NativeUrlConstructor => {
                    let (signature, body) = resource::UrlMethod::native_constructor(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::UrlHandlerLookup => {
                    let (signature, body) = resource::UrlMethod::factory_lookup(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ModuleLinkage(owner, index, target, hierarchy) => {
                    let (signature, body) = linker.module_linkage(owner, index, target, hierarchy)?;
                    Definition::Method(signature, body)
                }
                Task::ModuleUpdate(op, caller) => Definition::Method(
                    super::language::module::signature(op, &mut linker),
                    super::language::module::update(op, Some(caller), &mut linker, Vec::new())?,
                ),
                Task::ModuleResourceEntry => {
                    let search = linker.request(Task::ResourceSearch);
                    let (signature, body) = linker.resource_table()?.module_entry(search);
                    Definition::Method(signature, body)
                }
                Task::ModuleResourceAllowed => {
                    let (signature, body) = linker
                        .resource_table()?
                        .module_resource_allowed(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::ScopedResource(access, caller) => Definition::Method(
                    access.signature(&mut linker),
                    access.emit(Some(caller), &mut linker, Vec::new())?,
                ),
                Task::ModuleResourceNames => {
                    let (signature, body) = linker.resource_table()?.module_names(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Resources(lookup) => {
                    let table = linker.resource_table()?;
                    let result = linker.classes.load_builtin(lookup.result());
                    Definition::Method(
                        table.signature(Value::Ref(result)),
                        resource::agent_path::lookup(lookup, &mut linker)?,
                    )
                }
                Task::IndexedResources(lookup) => {
                    let search = linker.request(Task::ResourceSearch);
                    let table = linker.resource_table()?;
                    let result = linker.classes.load_builtin(lookup.result());
                    Definition::Method(
                        table.signature(Value::Ref(result)),
                        table.lookup(lookup, search, &mut linker)?,
                    )
                }
                Task::Mirror(class) => linker.mirror_definition(class)?,
                Task::AgentMirror(class) => {
                    let (kind, raw) = linker.class_mirror(class);
                    let scope = linker.caller_loader_scope(class);
                    let name = linker.classes.binary_name(class);
                    pending_agent_mirrors.push((definitions.len(), class));
                    Definition::AgentMirror {
                        local: vec![],
                        signature: Signature {
                            params: vec![],
                            result: Some(kind),
                        },
                        raw,
                        name: concat::word(&name, &mut linker),
                        parent: if scope == resource::APPLICATION {
                            resource::SYSTEM
                        } else {
                            0
                        },
                        loader: linker.loader(scope),
                        loaded: linker.find_loaded_class(),
                        record: linker.record_class_initiation(),
                    }
                }
                Task::ProxyOriginMirror(class) => {
                    let (kind, initialize) = linker.class_mirror(class);
                    let origin = linker.proxy_origin_global(class, kind);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(kind),
                        },
                        Body::new(
                            [],
                            vec![W::Call(initialize), W::Drop, W::GlobalGet(origin), W::End],
                        ),
                    )
                }
                Task::SerializationLookup => Definition::SerializationLookup(
                    resource::serialization::Lookup::new(&mut linker)?,
                ),
                Task::SerializationFactory(target) => {
                    let (signature, body) = resource::serialization::factory(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::NormalizeSerialPersistentFields => {
                    let (signature, body) =
                        resource::serialization::persistent::normalize(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::SerializationHook(kind) => Definition::SerializationHook(
                    kind,
                    resource::serialization::hooks::Dispatch::new(&mut linker, kind),
                ),
                Task::SerializationHookTarget(kind, target) => {
                    let function = if kind == resource::serialization::hooks::Kind::WriteReplace
                        && let Some(index) = linker
                            .lambdas
                            .get(&target)
                            .and_then(lambda::Lambda::replacement)
                    {
                        linker.request(Task::LambdaInvoke(target, index))
                    } else {
                        let method = kind
                            .method(target, &linker)
                            .expect("linked serialization hook");
                        linker.request(Task::Method(method))
                    };
                    Definition::Method(
                        resource::serialization::hooks::signature(),
                        Body::new([], vec![W::LocalGet(0), W::Call(function), W::End]),
                    )
                }
                Task::ObjectGraph(object_graph::Helper::Allocate) => {
                    let allocate = linker.request(Task::AllocateStreamProxy);
                    Definition::ObjectGraphAllocate(object_graph::allocation::Dispatch::new(
                        &mut linker,
                        allocate,
                    )?)
                }
                Task::ObjectGraph(object_graph::Helper::Apply) => Definition::ObjectGraphApply(
                    object_graph::fields::apply::Dispatch::new(&mut linker),
                ),
                Task::ObjectGraph(object_graph::Helper::LinkedClass) => {
                    Definition::ObjectGraphLinkedClasses(
                        object_graph::array_values::LinkedClasses::new(&mut linker),
                    )
                }
                Task::ObjectGraph(object_graph::Helper::ConstructRecord) => {
                    Definition::ObjectGraphRecordDispatch(object_graph::record::Dispatch::new(
                        &mut linker,
                    ))
                }
                Task::ObjectGraph(object_graph::Helper::ReadCallback) => {
                    Definition::ObjectInputCallbackDispatch(object_graph::callback::Dispatch::new(
                        &mut linker,
                    ))
                }
                Task::InitializeSerialFilters => Definition::Method(
                    Signature { params: vec![], result: None },
                    resource::serialization::initialize_filters(&mut linker)?,
                ),
                Task::ObjectGraph(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::AllocateStreamProxy => {
                    linker.proxies.needed = true;
                    let method = proxy::Method::Allocate;
                    let layout = proxy::Layout::new(&mut linker, method)?;
                    let signature = Signature {
                        params: vec![Value::Ref(OBJECT); 3],
                        result: Some(Value::Ref(OBJECT)),
                    };
                    Definition::Proxy(signature, method, layout, Vec::new())
                }
                Task::ProxyStreamDescriptor => {
                    let (signature, body) = resource::serialization::proxy_descriptor(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectGraphFactory(target, _) => {
                    let (signature, body) = object_graph::allocation::factory(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectGraphField(target, _) => {
                    let (signature, body) =
                        object_graph::fields::apply::factory(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectGraphRecord(target) => {
                    let (signature, body) = object_graph::record::factory(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectInputCallback(target) => {
                    let stream = linker.classes.load_builtin(Builtin::ObjectInputStream);
                    let function = linker
                        .serialization_callback(
                            resource::serialization::hooks::Callback::Read,
                            target,
                        )
                        .expect("linked readObject callback");
                    let signature = Signature {
                        params: vec![Value::Ref(target), Value::Ref(stream)],
                        result: None,
                    };
                    Definition::Method(
                        signature,
                        Body::new(
                            [],
                            vec![W::LocalGet(0), W::LocalGet(1), W::Call(function), W::End],
                        ),
                    )
                }
                Task::ObjectOutputGraph(output_graph::Helper::Object) => {
                    Definition::ObjectOutputDispatch(output_graph::Dispatch::new(&mut linker)?)
                }
                Task::ObjectOutputGraph(output_graph::Helper::Descriptor) => {
                    Definition::ObjectOutputDescriptorDispatch(
                        output_graph::class_values::Descriptors::new(&mut linker),
                    )
                }
                Task::ObjectOutputGraph(output_graph::Helper::DefaultFields) => {
                    Definition::ObjectOutputDefaultDispatch(output_graph::callback::Dispatch::new(
                        &mut linker,
                    ))
                }
                Task::ObjectOutputGraph(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectOutputFactory(target) => {
                    let (signature, body) = output_graph::factory(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectOutputDescriptor(target) => {
                    let (signature, body) = output_graph::descriptor(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectOutputFields(target) => {
                    let (signature, body) = output_graph::fields(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ObjectOutputDefaultFields(target) => {
                    let (signature, body) = output_graph::default_fields(target, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ClassPackage => Definition::ClassPackage(Signature {
                    params: vec![Value::Ref(linker.classes.load_builtin(Builtin::Class))],
                    result: Some(Value::Ref(linker.builtin_instance(Builtin::Language(
                        super::language::Class::Package,
                    )))),
                }),
                Task::Package(key, origin, predefine) => {
                    linker.package_definition(key, origin, predefine)
                }
                Task::LoaderPackageMap => {
                    let (signature, body) = resource::packages::map(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::AgentManifestPackage => {
                    let (signature, body) = resource::packages::agent_manifest(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RegisterLoaderPackage => {
                    let (signature, body) = resource::packages::register(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RegisterPackageName(name, scope, unnamed) => {
                    let name = concat::word(&name, &mut linker);
                    let string = linker.runtime_string();
                    let registered = linker.global(Value::Int);
                    let loader = if scope == 0 {
                        W::RefNull(NULL_REF)
                    } else {
                        W::Call(linker.loader(scope))
                    };
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: None,
                        },
                        Body::new(
                            [],
                            vec![
                                W::GlobalGet(registered),
                                W::I32Eqz,
                                W::If(BlockType::Empty),
                                loader,
                                W::Call(name),
                                W::RefCastNonNull(HeapType::Concrete(string)),
                                W::I32Const(i32::from(unnamed)),
                                W::Call(linker.import(Import::RegisterLoaderPackageName)),
                                W::I32Const(1),
                                W::GlobalSet(registered),
                                W::End,
                                W::End,
                            ],
                        ),
                    )
                }
                Task::DefinedClassPackage => {
                    let (signature, body) = resource::packages::of_defined_class(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::CallerPackageQuery(query, scope) => {
                    let (signature, body) = query.for_caller(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BootstrapPackageQuery(query) => {
                    let (signature, body) = query.bootstrap(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ProtectionDomain(scope, location, signers) => {
                    let signers =
                        signers.map(|chains| linker.request(Task::ArchiveCodeSigners(chains)));
                    let fields = super::security_domain::domain_fields(
                        scope,
                        location.as_deref(),
                        signers,
                        &mut linker,
                    );
                    linker.singleton(
                        super::security_domain::Class::ProtectionDomain.builtin(),
                        fields,
                    )
                }
                Task::ArchiveCodeSigners(chains) => {
                    let (signature, body) =
                        super::security_domain::archive_code_signers(&chains, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::PrimitiveMirror(primitive) => {
                    let name: Vec<_> = primitive.name().encode_utf16().collect();
                    let name = linker.string_literal(&name).1;
                    let module = linker.module_for_mirror(0, Some(NamedModule::BASE));
                    let domain = linker.request(Task::ProtectionDomain(0, None, None));
                    let package_name = concat::word("java.lang", &mut linker);
                    let mirror = linker.builtin_instance(Builtin::Class);
                    let kind = Value::Ref(mirror);
                    let global = linker.global(kind);
                    let body = resource::registered_singleton(
                        mirror,
                        global,
                        [
                            W::I32Const(0),
                            W::RefNull(NULL_REF),
                            W::Call(name),
                            W::I32Const(primitive.mirror_id()),
                        ]
                        .into_iter()
                        .chain(module)
                        .chain([
                            W::I32Const(0),
                            W::I32Const(0),
                            W::Call(domain),
                            W::RefNull(NULL_REF),
                            W::RefNull(NULL_REF),
                            W::I32Const(0),
                            W::RefNull(NULL_REF),
                            W::RefNull(NULL_REF),
                            W::Call(name),
                            W::Call(package_name),
                            W::RefNull(NULL_REF),
                            W::RefNull(NULL_REF),
                            W::I32Const(i32::from(resource::class_type::PRIMITIVE_MODIFIERS)),
                            W::RefNull(NULL_REF),
                        ]),
                        [
                            W::GlobalGet(global),
                            W::RefCastNonNull(HeapType::Concrete(mirror)),
                            W::Call(linker.import(Import::InternPrimitiveClass)),
                            W::GlobalSet(global),
                        ],
                    );
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(kind),
                        },
                        body,
                    )
                }
                Task::SharedArrayMirrorId => {
                    let mirror = linker.builtin_instance(Builtin::Class);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(mirror)],
                            result: Some(Value::Int),
                        },
                        shared_mirrors::array_id(mirror),
                    )
                }
                Task::LocalMirrorIndex => {
                    unreachable!("shared mirror indices are finalized after linkage")
                }
                Task::StandardStreamDelegate => {
                    let (signature, body) = standard::stream_delegate(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::Loader(scope) => {
                    let (parent, name) = match scope {
                        resource::APPLICATION => (
                            W::Call(linker.loader(resource::SYSTEM)),
                            W::RefNull(NULL_REF),
                        ),
                        resource::SYSTEM => (
                            W::Call(linker.loader(resource::PLATFORM)),
                            W::Call(concat::word("app", &mut linker)),
                        ),
                        resource::PLATFORM => (
                            W::RefNull(NULL_REF),
                            W::Call(concat::word("platform", &mut linker)),
                        ),
                        _ => unreachable!("archive class-loader scope"),
                    };
                    let loader = linker.loader_type(scope);
                    let class = linker.builtin_instance(loader);
                    let kind = Value::Ref(class);
                    let global = match scope {
                        resource::SYSTEM => {
                            linker.builtin_global(dynamic_class::SYSTEM_LOADER_GLOBAL, kind)
                        }
                        resource::PLATFORM => {
                            linker.builtin_global(dynamic_class::PLATFORM_LOADER_GLOBAL, kind)
                        }
                        _ => linker.global(kind),
                    };
                    let mut fields = vec![
                        W::I32Const(i32::from(scope)),
                        W::RefNull(NULL_REF),
                        parent,
                        name.clone(),
                        W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
                        W::I32Const(1),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF), // child module registry
                        name, // diagnostic name of the built-in loader
                        #[cfg(feature = "native-access")]
                        W::I32Const(0), // lazy JNI namespace
                    ];
                    if loader == Builtin::BootClassLoader {
                        fields.push(W::RefNull(NULL_REF));
                        let paths = linker.classes.boot_paths()?;
                        for path in &paths {
                            let address =
                                crate::wasm::archive_runtime::web::nested_resource_address(
                                    path, "",
                                );
                            resource::location_url(&address, &mut linker, &mut fields);
                        }
                        fields.push(W::ArrayNewFixed {
                            array_type_index: linker.classes.load("[Ljava/net/URL;")?,
                            array_size: paths.len() as u32,
                        });
                        // The Boot singleton bypasses URLClassLoader constructors.
                        // The packaged singleton has no exploded root archive.
                        fields.extend(resource::url_loader::FIELDS[1..].iter().map(|field| {
                            match field {
                                ValType::I32 => W::I32Const(0),
                                ValType::Ref(ty) => W::RefNull(ty.heap_type),
                                _ => unreachable!("unexpected URLClassLoader field"),
                            }
                        }));
                        // Only modern packaged loaders inherit a per-loader
                        // connection cache before the exploded archive field.
                        if linker.classes.parent(class).and_then(|id| linker.classes.builtin(id))
                            == Some(Builtin::BootJarUrlClassLoader)
                        {
                            fields.push(W::RefNull(NULL_REF));
                        }
                        fields.push(W::RefNull(NULL_REF));
                    }
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(kind),
                        },
                        resource::singleton(class, global, fields),
                    )
                }
                #[cfg(feature = "native-access")]
                Task::CheckNativeAccess => Definition::Method(
                    Signature { params: vec![Value::Ref(OBJECT); 2], result: None },
                    super::native_access::check_caller(&mut linker)?,
                ),
                #[cfg(feature = "native-access")]
                Task::NativeLoaderId => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: Some(Value::Int),
                    },
                    super::native_access::loader_id(&mut linker)?,
                ),
                #[cfg(feature = "native-access")]
                Task::NativeLoaderLookup => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    super::foreign::downcall::caller_lookup(&mut linker)?,
                ),
                #[cfg(feature = "native-access")]
                Task::NativeLoad(system, named) => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2 + usize::from(!system)],
                        result: None,
                    },
                    super::language::native_library::load_from(system, named, &mut linker)?,
                ),
                Task::LoaderRegisterParallel(caller) => Definition::Method(
                    Signature {
                        params: Vec::new(),
                        result: Some(Value::Int),
                    },
                    resource::parallel::register(caller, &mut linker),
                ),
                Task::LoaderRecordInitiation => Definition::Method(
                    Signature {
                        params: vec![Value::Ref(OBJECT); 3],
                        result: None,
                    },
                    resource::record_class_initiation(&mut linker)?,
                ),
                Task::NamedModule(module) => {
                    let loader = if module.loader == 0 {
                        W::RefNull(NULL_REF)
                    } else {
                        W::Call(linker.loader(module.loader))
                    };
                    linker.module_definition(module.name, loader)
                }
                Task::ArchiveModule(unit) => {
                    let name = linker.classes.archive_modules()[&unit].name.clone();
                    let loader = linker.loader(linker.application_loader());
                    linker.module_definition(&name, W::Call(loader))
                }
                Task::ModuleGraph(view, boot) => linker.singleton(
                    Builtin::Language(view.class()),
                    [
                        W::I32Const(i32::from(boot)),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                        W::RefNull(NULL_REF),
                    ],
                ),
                Task::ModuleGraphLookup(view) => {
                    let (signature, body) = super::language::layer::lookup(view, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ResolvedModule(module) => {
                    use super::language::layer::View;
                    let name = concat::word(&module, &mut linker);
                    let configuration = linker.module_graph(View::Configuration, true);
                    let id = linker.classes.module_id(&module);
                    linker.singleton(
                        Builtin::Language(super::language::Class::ResolvedModule),
                        [
                            W::Call(name),
                            W::Call(configuration),
                            W::I32Const(id),
                            W::RefNull(NULL_REF),
                            W::RefNull(NULL_REF),
                        ],
                    )
                }
                Task::ModuleMetadataLookup(kind) => {
                    let (signature, body) =
                        super::language::module_metadata::lookup(kind, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ModuleDescriptorWithPackages(name) => {
                    let (signature, body) =
                        super::language::module_metadata::descriptor_with_packages(
                            &name,
                            &mut linker,
                        )?;
                    Definition::Method(signature, body)
                }
                Task::ModuleMetadata(kind, name) => {
                    let fields = kind.fields(&name, &mut linker)?;
                    linker.singleton(kind.implementation(), fields)
                }
                Task::ServiceLoad(caller, choice) => {
                    let (signature, body) = services::caller_load(caller, choice, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::JdbcDriverManager(scope, operation) => {
                    let (signature, body) = operation.caller_body(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ServiceAccess(caller) => Definition::ServiceAccess(caller),
                Task::MainThread => {
                    let loader = linker.loader(linker.application_loader());
                    let name = concat::word("main", &mut linker);
                    let group = linker.main_thread_group();
                    linker.shared_singleton(
                        "java/lang/Thread/main",
                        Builtin::Thread,
                        threads::main_fields(loader, name, group),
                    )
                }
                Task::ThreadGroupRoot(system) => {
                    let name = concat::word(if system { "system" } else { "main" }, &mut linker);
                    let parent = if system {
                        W::RefNull(NULL_REF)
                    } else {
                        W::Call(linker.request(Task::ThreadGroupRoot(true)))
                    };
                    linker.shared_singleton(
                        if system { "java/lang/ThreadGroup/system" } else { "java/lang/ThreadGroup/main" },
                        Builtin::ThreadGroup,
                        threads::group::root_fields(name, parent),
                    )
                }
                Task::VirtualThreadGroup => {
                    let name = concat::word("VirtualThreads", &mut linker);
                    let parent = W::Call(linker.system_thread_group());
                    linker.shared_singleton(
                        "java/lang/ThreadGroup/virtual",
                        Builtin::ThreadGroup,
                        threads::group::root_fields(name, parent),
                    )
                }
                Task::CurrentThread => {
                    let globals = linker.thread_globals();
                    let main = linker.request(Task::MainThread);
                    let class = linker.builtin_instance(Builtin::Thread);
                    let signature = Signature {
                        params: vec![],
                        result: Some(Value::Ref(class)),
                    };
                    Definition::Method(
                        signature,
                        Body::new(
                            [PAYLOAD],
                            vec![
                                W::GlobalGet(globals.current),
                                W::LocalTee(0),
                                W::RefIsNull,
                                W::If(BlockType::Result(PAYLOAD)),
                                W::Call(main),
                                W::Else,
                                W::LocalGet(0),
                                W::End,
                                W::End,
                            ],
                        ),
                    )
                }
                Task::RuntimeInstance => linker.shared_singleton(
                    "java/lang/Runtime/currentRuntime",
                    shutdown::RUNTIME,
                    [],
                ),
                Task::GuestExit => Definition::GuestExit {
                    globals: linker.shutdown_globals(),
                    current: linker.thread_globals().current,
                    host_exit: linker.import(Import::Exit),
                },
                Task::RuntimeVersion => {
                    let release = linker.classes.target_release();
                    let display = linker
                        .string_literal(&release.to_string().encode_utf16().collect::<Vec<_>>())
                        .1;
                    let numbers = linker.classes.load("[I")?;
                    linker.shared_singleton(
                        "java/lang/Runtime/version",
                        Builtin::Language(super::language::Class::RuntimeVersion),
                        [
                            W::Call(display),
                            W::I32Const(i32::from(release)),
                            W::I32Const(0),
                            W::I32Const(0),
                            W::I32Const(0),
                            // One component, no pre-release, build or optional text.
                            W::I32Const(1),
                            W::I32Const(-1),
                            W::I32Const(-1),
                            W::I32Const(-1),
                            W::I32Const(-1),
                            W::ArrayNewFixed {
                                array_type_index: numbers,
                                array_size: 9,
                            },
                        ],
                    )
                }
                Task::ForName(scope) => {
                    let (signature, body) = resource::lookup::for_name(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ReflectForName(caller) => {
                    let mirror = linker.class_mirror(caller).1;
                    let loader = super::documents::virtual_call(
                        Builtin::Class,
                        "getClassLoader",
                        "()Ljava/lang/ClassLoader;",
                        &mut linker,
                    )?;
                    let target = linker.for_name_lookup();
                    let string = linker.runtime_string();
                    let class = linker.builtin_instance(Builtin::Class);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(string)],
                            result: Some(Value::Ref(class)),
                        },
                        Body::new(
                            [],
                            vec![
                                W::LocalGet(0),
                                W::I32Const(1),
                                W::Call(mirror),
                                W::Call(loader),
                                W::Call(target),
                                W::End,
                            ],
                        ),
                    )
                }
                Task::LookupInitialization(step) => {
                    let (signature, body) = step.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LoaderStep(step) => {
                    let (signature, body) = step.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ForNameLookup => {
                    let signature = linker.signature(resource::lookup::LOADER_DESCRIPTOR)?;
                    let body = resource::lookup::Method::Loader.emit(&mut linker, Vec::new())?;
                    Definition::Method(signature, body)
                }
                Task::ForNameWithoutInitialization { .. } => {
                    let signature = linker.signature(resource::lookup::LOADER_DESCRIPTOR)?;
                    Definition::Method(
                        signature,
                        resource::lookup::without_initialization(&mut linker)?,
                    )
                }
                Task::ForNameLiteral(scope, class) => {
                    let initialize = linker.initialize(class);
                    linker.mirror_initializers.insert(class, initialize);
                    let (signature, body) =
                        resource::lookup::for_name_literal(scope, class, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ForNameAbsent(scope) if linker.classes.has_launcher_agent() => {
                    // An agent can make an absent literal resolvable before main.
                    let (signature, body) = resource::lookup::for_name(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ForNameAbsent(scope) => {
                    let (signature, body) = resource::lookup::for_name_absent(scope, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ForNameSet {
                    scope,
                    classes,
                    has_absent,
                } => {
                    let targets: Vec<_> = classes
                        .into_iter()
                        .map(|class| {
                            let name =
                                concat::word(&linker.classes.binary_name(class), &mut linker);
                            let target = linker.request(Task::ForNameLiteral(scope, class));
                            (name, target)
                        })
                        .collect();
                    // An absent archive entry may already have been defined at run time.
                    let absent = has_absent.then(|| linker.request(Task::ForNameAbsent(scope)));
                    let (signature, body) =
                        resource::lookup::for_name_set(targets, absent, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ShallowSize => Definition::ShallowSize,
                Task::ArrayClass => {
                    Definition::ArrayClass(resource::lookup::ArrayClass::new(&mut linker))
                }
                Task::ShouldInitializeMirror => {
                    let class = linker.classes.load_builtin(Builtin::Class);
                    Definition::ShouldInitializeMirror(Signature {
                        params: vec![Value::Ref(class)],
                        result: Some(Value::Int),
                    })
                }
                Task::InitializeMirror => {
                    let class = linker.classes.load_builtin(Builtin::Class);
                    Definition::InitializeMirror(Signature {
                        params: vec![Value::Ref(class)],
                        result: None,
                    })
                }
                Task::AgentClassLookup => {
                    let (signature, body) = resource::agent_path::class_lookup(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ResolveClass => {
                    for scope in resource::delegation::archive_scopes(&linker) {
                        linker.loader_step(resource::delegation::Step::NotFound(scope));
                    }
                    let string = linker.runtime_string();
                    let class = linker.builtin_instance(Builtin::Class);
                    let equals = linker.string_equals();
                    let hash = super::documents::virtual_call(
                        Builtin::String,
                        "hashCode",
                        "()I",
                        &mut linker,
                    )?;
                    Definition::ResolveClass(
                        Signature {
                            params: vec![Value::Ref(string), Value::Int],
                            result: Some(Value::Ref(class)),
                        },
                        equals,
                        hash,
                        linker.exception(Builtin::NullPointerException),
                        linker.exception(Builtin::ClassNotFoundException),
                        linker.exception(Builtin::NoClassDefFoundError),
                    )
                }
                Task::ArchiveClassMissingDependency(missing, depth, scope) => {
                    let class = linker.builtin_instance(Builtin::Class);
                    let binary = concat::word(&missing.replace('/', "."), &mut linker);
                    let detail = concat::word(&missing, &mut linker);
                    let mut code = Vec::new();
                    command::boot::throw_missing(
                        &mut linker,
                        &mut code,
                        binary,
                        Some(detail),
                        scope,
                        depth,
                    );
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(Value::Ref(class)),
                        },
                        Body::new([], code),
                    )
                }
                Task::CastDetail => {
                    let (signature, body) = resource::class_type::cast_detail::emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ClassAssignable => {
                    linker.classes.load("[I")?;
                    Definition::ClassAssignable
                }
                Task::DefinedClassAssignable => {
                    let (signature, body) =
                        resource::class_type::defined_assignability(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RawClassInterfaces => {
                    let (signature, body) = resource::class_type::interfaces(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::MessageTemporal => {
                    let (signature, body) = super::zoned_date_time::message_temporal(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::SealedSubtypeAllowed => {
                    let (signature, code, equals) = resource::sealed::subtype_check(&mut linker)?;
                    Definition::SealedSubtypeAllowed(signature, code, equals)
                }
                Task::MemberClassNames => {
                    let refs = linker.classes.load("[Ljava/lang/Object;")?;
                    for (id, names) in
                        resource::class_type::member_classes::builtin_names(&mut linker.classes)
                    {
                        let literals = names
                            .into_iter()
                            .map(|name| concat::word(name, &mut linker))
                            .collect();
                        linker.member_class_names.insert(id, literals);
                    }
                    Definition::MemberClassNames(
                        Signature {
                            params: vec![Value::Int],
                            result: Some(Value::Ref(refs)),
                        },
                        refs,
                    )
                }
                Task::CheckMemberClassAccess => {
                    let (signature, body) =
                        resource::class_type::member_classes::check_access(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::CacheMemberClassError => {
                    let (signature, body) =
                        resource::class_type::member_classes::cache_error(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::ConstructResolutionThrowable(name, has_message) => {
                    let (signature, body) =
                        resource::linkage_errors::construct(&name, has_message, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedPermittedSubclasses => {
                    let (signature, body) =
                        resource::sealed::defined_permitted_subclasses(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::AnnotationMetadata => {
                    let class = linker.classes.load_builtin(Builtin::Class);
                    Definition::AnnotationMetadata(super::annotation::presence::signature(class))
                }
                Task::DynamicAnnotationMetadata => {
                    let (signature, body) = super::annotation::presence::dynamic(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ClassNewInstance(caller, lookup) => {
                    let class = linker.builtin_instance(Builtin::Class);
                    let construct = linker.invoke_no_arg_constructor(caller)?;
                    let body =
                        resource::class_type::new_instance(class, lookup, construct, &mut linker)?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(class)],
                            result: Some(Value::Ref(OBJECT)),
                        },
                        body,
                    )
                }
                Task::MethodType(signature) => {
                    let (signature, body) = signature.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::MethodHandlesLookup(caller) => {
                    let mut code = Vec::new();
                    super::language::lookup::original(caller, &mut linker, &mut code);
                    code.push(W::End);
                    let lookup = linker
                        .classes
                        .load_builtin(super::language::lookup::BUILTIN);
                    Definition::Method(
                        Signature {
                            params: Vec::new(),
                            result: Some(Value::Ref(lookup)),
                        },
                        Body::new([], code),
                    )
                }
                Task::InternMethodType => {
                    let (signature, body) =
                        super::language::method_type::factory::intern(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::CreateMethodType => {
                    let (signature, body) =
                        super::language::method_type::factory::create(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RenderMethodType(descriptor) => {
                    let (signature, body) =
                        super::language::method_type::render::emit(descriptor, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::MethodHandleLiteral(owner, index) => {
                    let (signature, body) =
                        super::language::method_handle::direct::literal(owner, index, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DynamicConstant(owner, index) => {
                    let (signature, body) =
                        super::constant_dynamic::compile(owner, index, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::CopyConstantFailure => Definition::CopyConstantFailure {
                    missing: super::constant_dynamic::missing_failure(&mut linker)?,
                    throwable: linker.classes.load_builtin(Builtin::Throwable),
                    string: linker.runtime_string(),
                    function: definitions.len() as u32,
                },
                Task::BootstrapSite(owner, index, _, _) => {
                    let (signature, body, always_throws) =
                        super::constant_dynamic::bootstrap_site(owner, index, &mut linker)?;
                    if always_throws {
                        failed_bootstraps.insert(definitions.len() as u32);
                    }
                    Definition::Method(signature, body)
                }
                Task::Dynamic(owner, index, resolve, _) => {
                    let file = linker
                        .classes
                        .file(owner)
                        .context("missing invokedynamic caller")?;
                    let site = file.dynamic_call(index)?;
                    let compiled = if concat::is_bootstrap(&site, linker.classes.target_release()) {
                        concat::compile(&file, &site, resolve, &mut linker)
                    } else if let Some(resolve) = resolve {
                        // BootstrapSite precedes its invocation in the work queue.
                        // Keep its per-instruction error cache, but don't link a
                        // MethodHandle.invokeExact dispatch that cannot execute.
                        if failed_bootstraps.contains(&resolve) {
                            Ok((
                                linker.signature(&site.descriptor)?,
                                Body::new([], vec![W::Call(resolve), W::Unreachable, W::End]),
                            ))
                        } else {
                            super::constant_dynamic::invoke_site(owner, &site, resolve, &mut linker)
                        }
                    } else if lambda::is_bootstrap(&site) {
                        lambda::compile(owner, &file, &site, &mut linker)
                    } else if record::is_bootstrap(&site, linker.classes.target_release()) {
                        record::compile(owner, &file, &site, &mut linker)
                    } else if super::language::template::is_bootstrap(&site) {
                        super::language::template::compile(owner, &file, &site, &mut linker)
                    } else {
                        super::switch::compile(owner, &file, &site, &mut linker)
                    };
                    match compiled {
                        Ok((signature, body)) => Definition::Method(signature, body),
                        Err(error) if linker.defer_optional_linkage() => defer_code(
                            Signature::parse(&site.descriptor, |_| Ok(OBJECT))?,
                            error,
                            Builtin::BootstrapMethodError,
                            &mut deferred,
                            definitions.len() as u32,
                            &mut linker,
                        ),
                        Err(error) => return Err(error),
                    }
                }
                Task::LambdaInvoke(class, index) => {
                    let lambda = linker.lambdas[&class].clone();
                    let (signature, body) = lambda.emit(class, index, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::AnnotationInvoke(class, method) => {
                    let proxy = linker.annotation_instances.proxy(class).unwrap().clone();
                    let (signature, body) = proxy.emit(method, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ProxyInvoke(class, owner, method) => {
                    match proxy::forward(class, owner, method.clone(), &mut linker) {
                        Ok((signature, body)) => Definition::Method(signature, body),
                        Err(error) if linker.classes.shared_builtin_state() => {
                            let mut signature =
                                Signature::parse(&method.descriptor, |_| Ok(OBJECT))?;
                            signature.params.insert(0, Value::Ref(class));
                            defer_code(
                                signature,
                                error,
                                Builtin::NoClassDefFoundError,
                                &mut deferred,
                                definitions.len() as u32,
                                &mut linker,
                            )
                        }
                        Err(error) => return Err(error),
                    }
                }
                Task::InvokeProxyDefault(caller) => {
                    let signature = linker.signature(proxy::defaults::DESCRIPTOR)?;
                    let inherited = linker.request(Task::InheritedProxyDefault);
                    let body =
                        proxy::defaults::invoke(Some(caller), inherited, &mut linker, Vec::new())?;
                    Definition::Method(signature, body)
                }
                Task::InheritedProxyDefault => {
                    let (signature, body) = proxy::defaults::inherited(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ProxyDefaultEntry(owner, reference) => {
                    let target = linker.request(Task::Method(reference.clone()));
                    let declaring = linker.classes.name(owner).to_owned();
                    linker.classes.set_linkage_requester(Some(declaring));
                    let (signature, body) = proxy::defaults::adapter(
                        owner,
                        &reference.descriptor,
                        target,
                        &mut linker,
                    )?;
                    Definition::Method(signature, body)
                }
                Task::ProxyMethodObject(_, id) => {
                    let member = linker.reflection.members[id as usize].clone();
                    let adapter = linker
                        .classes
                        .shared_builtin_state()
                        .then(|| linker.proxy_executable_adapter(id, Call::Invoke));
                    let (signature, body) =
                        reflection::proxy_methods::cached(id, &member, adapter, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ProxyExecutableAdapter(id, call) => Definition::Method(
                    call.signature(false, &mut linker)?,
                    Body::new(
                        [],
                        vec![
                            W::LocalGet(0),
                            W::LocalGet(1),
                            W::Call(linker.reflect_adapter(id, call)),
                            W::End,
                        ],
                    ),
                ),
                Task::ProxyDeclaredExecutables(class, kind) => {
                    let mut registry = std::mem::take(&mut linker.reflection);
                    let ids = registry.proxy_executables(class, kind, &mut linker)?;
                    linker.reflection = registry;
                    let (signature, body) =
                        reflection::proxy_methods::declarations(kind, &ids, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LambdaWriteReplace(class) => {
                    let (signature, body) = super::language::lambda_metafactory::write_replace(class, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::ProxyClassLookup(class) => Definition::Method(
                    linker.signature(proxy::LOOKUP_DESCRIPTOR)?,
                    proxy::class_lookup(class, &mut linker)?,
                ),
                Task::ProxyConstructor(class) => {
                    let handler = linker.classes.load_builtin(proxy::HANDLER);
                    let signature = Signature {
                        params: vec![Value::Ref(class), Value::Ref(handler)],
                        result: None,
                    };
                    Definition::Method(
                        signature,
                        proxy::constructor(class, &mut linker, Vec::new()),
                    )
                }
                Task::RuntimeProxyVisible => {
                    let (signature, body) = proxy::visible(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::RuntimeProxyModule => {
                    let (signature, body) = proxy::unnamed_module(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RuntimeProxyInvalid => {
                    let (signature, body) = proxy::invalid(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::RuntimeProxyCreate => {
                    let mut code = Vec::new();
                    let mut locals = Vec::new();
                    match linker
                        .runtime_proxy
                        .context("missing runtime proxy definition")?
                    {
                        RuntimeProxyState::Ready {
                            class,
                            loader,
                            module,
                        } => {
                            let mirror = linker.class_mirror(class).1;
                            let origin = linker
                                .proxy_origin_mirror(class)
                                .context("missing runtime proxy origin")?;
                            let initialize = linker.proxy_initializer(class);
                            code.extend([
                                W::LocalGet(0),
                                W::GlobalSet(loader),
                                W::LocalGet(1),
                                W::GlobalSet(module),
                                W::Call(mirror),
                                W::LocalSet(4),
                                W::LocalGet(3),
                                W::If(BlockType::Result(PAYLOAD)),
                            ]);
                            code.extend(initialize.map(W::Call));
                            code.extend([
                                W::LocalGet(2),
                                W::Call(origin),
                                W::StructNew(class),
                                W::Else,
                                W::LocalGet(4),
                                W::End,
                            ]);
                            locals.push(PAYLOAD);
                        }
                        RuntimeProxyState::Missing(missing) => {
                            locals.push(PAYLOAD);
                            missing.emit(4, &mut code);
                        }
                        RuntimeProxyState::Incompatible(message) => {
                            exceptions::throw_new_with_message(
                                linker.exception(Builtin::IllegalArgumentException),
                                W::Call(message),
                                &mut code,
                            );
                        }
                    }
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(OBJECT); 3]
                                .into_iter()
                                .chain([Value::Int])
                                .collect(),
                            result: Some(Value::Ref(OBJECT)),
                        },
                        Body::new(locals, code),
                    )
                }
                Task::RuntimeProxyTypes(types) => {
                    let array = linker.classes.load("[Ljava/lang/Class;")?;
                    let mut code: Vec<_> = types
                        .iter()
                        .map(|&class| W::Call(linker.class_mirror(class).1))
                        .collect();
                    code.extend([
                        W::ArrayNewFixed {
                            array_type_index: array,
                            array_size: types.len() as u32,
                        },
                        W::End,
                    ]);
                    Definition::Method(
                        Signature {
                            params: vec![],
                            result: Some(Value::Ref(array)),
                        },
                        Body::new([], code),
                    )
                }
                Task::EmptyAnnotations => {
                    let array = linker.classes.load("[Ljava/lang/annotation/Annotation;")?;
                    let global = linker.global(Value::Ref(array));
                    Definition::Method(
                        Signature {
                            params: vec![],
                            result: Some(Value::Ref(array)),
                        },
                        Body::new(
                            [],
                            vec![
                                W::GlobalGet(global),
                                W::RefIsNull,
                                W::If(BlockType::Empty),
                                W::ArrayNewFixed {
                                    array_type_index: array,
                                    array_size: 0,
                                },
                                W::GlobalSet(global),
                                W::End,
                                W::GlobalGet(global),
                                W::End,
                            ],
                        ),
                    )
                }
                Task::RepeatableAnnotations => {
                    let mirror = linker.builtin_instance(Builtin::Class);
                    let row = linker.classes.load("[Ljava/lang/annotation/Annotation;")?;
                    Definition::RepeatableAnnotations(Signature {
                        params: vec![Value::Ref(mirror), Value::Ref(OBJECT)],
                        result: Some(Value::Ref(row)),
                    })
                }
                Task::DeclarationAnnotations(source) => {
                    let row = linker.classes.load("[Ljava/lang/annotation/Annotation;")?;
                    if linker.declaration_annotations.is_none() {
                        linker.declaration_annotations =
                            Some(annotation_declarations::Declarations::new(row, &mut linker));
                    }
                    linker
                        .declaration_annotations
                        .as_mut()
                        .unwrap()
                        .enable(source);
                    if source == annotation_declarations::Source::InheritedClass {
                        linker.declaration_annotations(annotation_declarations::Source::Class);
                    }
                    if source == annotation_declarations::Source::Class
                        && linker.classes.archive_linkage_enabled()
                    {
                        linker.request(Task::ArchiveClassAnnotations);
                    }
                    Definition::DeclarationAnnotations(
                        Signature {
                            params: vec![
                                Value::Int;
                                if source == annotation_declarations::Source::RecordComponent {
                                    2
                                } else {
                                    1
                                }
                            ],
                            result: Some(Value::Ref(
                                if source == annotation_declarations::Source::DefaultValue {
                                    OBJECT
                                } else {
                                    row
                                },
                            )),
                        },
                        source,
                    )
                }
                Task::QueryAnnotation(query) => {
                    let (signature, body) = query.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::GenericTypeFactory(kind) => {
                    let (signature, body) = generic::type_factory(kind, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::GenericQuery(query) => {
                    let result = query.result(&mut linker)?;
                    let mut plan = std::mem::take(&mut linker.generic_queries);
                    plan.enable(query, result, &mut linker)?;
                    linker.generic_queries = plan;
                    Definition::GenericQuery(
                        Signature {
                            params: vec![Value::Int; if query.indexed() { 2 } else { 1 }],
                            result: Some(result),
                        },
                        query,
                    )
                }
                Task::GenericQueryPage(..)
                | Task::GenericDefault(..)
                | Task::DirectHandlePage(_)
                | Task::AnnotatedTypePage(_)
                | Task::ParameterPage(_)
                | Task::ParameterAnnotationPage(_)
                | Task::ReflectRoutePage(..)
                | Task::ResolveClassPage(_)
                | Task::SerializationLookupPage(_) => {
                    unreachable!("reflection pages are added after reachability")
                }
                Task::EnclosingExecutable(kind) => {
                    linker.enable_reflection()?;
                    linker.generic_queries.enable_enclosure();
                    Definition::EnclosingExecutable(reflection::enclosing::Linked::new(
                        kind,
                        &mut linker,
                    )?)
                }
                Task::DefinedEnclosingExecutable(kind) => {
                    linker.reflection.query(kind, None, None);
                    Definition::DefinedEnclosingExecutable(reflection::enclosing::Runtime::new(
                        kind,
                        &mut linker,
                    )?)
                }
                Task::LinkedFinalMethods => Definition::Method(
                    Signature {
                        params: Vec::new(),
                        result: Some(Value::Ref(linker.classes.load("[B")?)),
                    },
                    Body::new([], vec![W::Unreachable, W::End]),
                ),
                Task::StackPrint(sink) => {
                    let (signature, body) = stack_trace::emit_print(sink, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::StackCapture(capture) => Definition::StackCapture(
                    capture,
                    linker.classes.load_builtin(Builtin::Throwable),
                ),
                Task::DrainTaskScopes => {
                    let (signature, body) = super::concurrent::structured::drain(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::SaveInitializationError => {
                    let (signature, body) = exceptions::initialization_error(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BitSetHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ListHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::TreeSetHelper(helper, map) => {
                    let (signature, body) = helper.emit(map, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DequeHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::StreamHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::MapReservation(op) => Definition::MapReservation(
                    collections::map::ReservationBody::prepare(op, &mut linker),
                ),
                Task::MapHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                // EnumMap compares the null marker by reference, including when
                // the writer and reader are in different Wasm instances.
                Task::EnumMapNull => linker.shared_singleton(
                    "java/util/EnumMap/NULL",
                    Builtin::Object,
                    [],
                ),
                Task::ClearBundleEntries(scope) => Definition::ClearBundleEntries(scope),
                Task::BundleRequest(scope, request) => {
                    let (signature, body) = request.emit(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::JmxReconnect => {
                    let (signature, body) = super::language::management::jmx::wire::reconnect(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BundleConstructor => {
                    let (signature, body) = bundles::bundle_constructor(false, &mut linker)?;
                    Definition::BundleConstructor(signature, body)
                }
                Task::BundleCandidate(scope) => {
                    let (signature, body) = bundles::candidate(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BundlePath(scope) => {
                    let (signature, body) = bundles::path(scope, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::UnlinkFork => {
                    let (signature, body) =
                        concurrent::thread_pool::fork_queue::unlink(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::SharedPropertiesLoad(target) => {
                    let class = linker
                        .classes
                        .load_builtin(Builtin::Collections(collections::Class::Properties));
                    let signature = Signature {
                        params: vec![Value::Ref(class)],
                        result: None,
                    };
                    let body = super::monitor::wrap(
                        &signature,
                        target,
                        vec![W::LocalGet(0)],
                        false,
                        &mut linker,
                    );
                    Definition::Method(signature, body)
                }
                Task::PreparedLoad(data) => {
                    let (signature, body) = collections::map::prepared_load(data, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::PropertyLookup(data) => {
                    let (signature, body) = lower::fixed_properties::lookup(data, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::PackedBundle => {
                    let (signature, body) = bundles::packed(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::BundleFactory(source) => {
                    let (signature, body) = bundles::factory(source, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ExportProviders(index) => {
                    let (signature, body) = services::shared::export(index, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::SharedProviders(index) => {
                    let (signature, body) = services::shared::instances(index, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Services(helper) => {
                    if linker.service_catalogue.is_none() {
                        linker.service_catalogue = Some(services::Catalogue::read(&mut linker)?);
                    }
                    Definition::Services(helper)
                }
                Task::SparseSwitch(array) => {
                    let (signature, body) = sparse_switch::helper(array);
                    Definition::Method(signature, body)
                }
                Task::ConcatStrings(count) => {
                    let (signature, body) = concat::strings(count, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::IntegralChars => {
                    let chars = linker.classes.load("[C")?;
                    Definition::Method(
                        Signature {
                            params: vec![Value::Long],
                            result: Some(Value::Ref(chars)),
                        },
                        concat::integral_chars(chars),
                    )
                }
                Task::LookupDefinedConstructor(public) => {
                    let (signature, body) =
                        reflection::defined::lookup_constructor(public, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::EnumerateDefinedMembers(kind, public) => {
                    let (signature, body) =
                        reflection::defined::enumerate(kind, public, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedFieldStorage(owner, position, write) => {
                    linker.defined_field_storage(owner, position, write)?
                }
                Task::DefinedClassReflection(class, query) => {
                    let (signature, body) =
                        reflection::defined::metadata::class_entry(class, query, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedRecordAccessor => {
                    let (signature, body) = reflection::defined::record_accessor(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedDeclarationAnnotation(class, component, query) => {
                    let (signature, body) =
                        annotation_declarations::Method::defined_annotation_entry(
                            class,
                            component,
                            query,
                            &mut linker,
                        )?;
                    Definition::Method(signature, body)
                }
                Task::ArchiveClassAnnotations => {
                    let (signature, body) =
                        annotation_declarations::archive_class_annotations(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::InheritableAnnotation => {
                    let (signature, body) =
                        annotation_declarations::inheritable_annotation(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedFieldReflection(member, query) => {
                    let (signature, body) =
                        reflection::defined::fields::reflection_entry(member, query, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::DefinedExecutableReflection(kind, member, declaration, owner, query) => {
                    let (signature, body) = reflection::defined::metadata::executable_entry(
                        kind,
                        member,
                        declaration,
                        owner,
                        query,
                        &mut linker,
                    );
                    Definition::Method(signature, body)
                }
                Task::EnumerateDefinedFields(public) => {
                    let (signature, body) =
                        reflection::defined::fields::declared(public, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::QueryDefinedFields(search, public) => {
                    let (signature, body) =
                        reflection::defined::fields::query(search, public, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DeclaredPublicFields => {
                    let owner = linker.builtin_instance(Builtin::Class);
                    let array = linker.classes.load("[Ljava/lang/reflect/Field;")?;
                    Definition::Reflection(
                        Signature {
                            params: vec![Value::Ref(owner)],
                            result: Some(Value::Ref(array)),
                        },
                        Operation::DeclaredPublicFields,
                        Vec::new(),
                    )
                }
                task @ (Task::AccessDefinedField(caller, call)
                | Task::AccessLinkedBuiltinField(caller, call)) => {
                    let builtin = matches!(task, Task::AccessLinkedBuiltinField(..));
                    let (signature, body) =
                        reflection::defined::fields::access(caller, call, builtin, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::CheckDefinedMemberAccess => {
                    let (signature, body) = reflection::defined::access::check(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::OverrideDefinedMemberAccess => {
                    let (signature, body) =
                        reflection::defined::access::override_member(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::SpecialDeclaration => {
                    let (signature, body) =
                        reflection::defined::methods::special_declaration(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::QuerySpecialMethod | Task::QueryLauncherMethod => {
                    use reflection::defined::methods::{Search, query};
                    let mode = if matches!(task, Task::QuerySpecialMethod) {
                        Search::Special
                    } else {
                        Search::Launcher
                    };
                    let (signature, body) = query(true, false, mode, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::QueryDefinedMethods(search, public) => {
                    use reflection::defined::methods::{Search, query};
                    let (signature, body) = query(search, public, Search::Reflection, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::DefinedMethodMetadata => {
                    let (signature, body) =
                        reflection::defined::methods::metadata(&mut linker, false)?;
                    Definition::Method(signature, body)
                }
                Task::LinkedMethodDetails => {
                    let (signature, body) =
                        reflection::defined::methods::metadata(&mut linker, true)?;
                    Definition::Method(signature, body)
                }
                Task::LinkedReflectionMetadata(owner) => {
                    let (signature, body) = reflection::linked_methods::read(owner, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LocalReflectionMetadata(owner, query) => {
                    use archive_runtime::method_metadata::{Owner, Query};
                    if query == Query::Equals
                        && matches!(owner, Owner::Method | Owner::Constructor | Owner::Field)
                    {
                        let (signature, body) =
                            reflection::linked_methods::equals(owner, &mut linker)?;
                        Definition::Method(signature, body)
                    } else if owner == Owner::Constructor && query == Query::Name {
                        let (signature, body) =
                            reflection::linked_methods::constructor_name(&mut linker)?;
                        Definition::Method(signature, body)
                    } else {
                        let (name, descriptor) = query.signature();
                        compile_method(
                            &mut linker,
                            &MethodRef {
                                class: owner.class().into(),
                                name: name.into(),
                                descriptor: descriptor.into(),
                            },
                            false,
                            MethodMode::Ordinary,
                        )?
                    }
                }
                Task::LinkedMethodOrigin => {
                    let (signature, body) = reflection::linked_methods::origin(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::LinkedMemberFactory(owner) => {
                    let (signature, body) = reflection::linked_methods::factory(owner, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::LinkedFieldStorage => {
                    let (signature, body) = reflection::linked_methods::field_storage(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::RegisterLinkedParameter => {
                    let (signature, body) =
                        reflection::linked_methods::parameter_registration(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::DeclaredPublicMethods => {
                    let owner = linker.builtin_instance(Builtin::Class);
                    let array = linker.classes.load("[Ljava/lang/reflect/Method;")?;
                    let signature = Signature {
                        params: vec![Value::Ref(owner)],
                        result: Some(Value::Ref(array)),
                    };
                    Definition::Reflection(signature, Operation::DeclaredPublicMethods, Vec::new())
                }
                Task::ReflectMissingExecutable => {
                    let (signature, body) =
                        reflection::method_text::missing_executable(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ReadDefinedParameters => {
                    let (signature, body) = reflection::defined::parameters(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::UnsafeAllocatePage(owners) => Definition::Method(
                    Signature {
                        params: vec![Value::Int],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    super::unsupported::allocate::page(&mut linker, &owners),
                ),
                Task::AllocateDefinedObject(class, id) => {
                    let register = linker.import(Import::RegisterDefinedObjectClass);
                    let local = Value::Ref(class);
                    Definition::Method(
                        Signature {
                            params: vec![],
                            result: Some(local),
                        },
                        Body::new(
                            [PAYLOAD],
                            vec![
                                W::StructNewDefault(class),
                                W::LocalTee(0),
                                W::RefCastNonNull(HeapType::Concrete(class)),
                                W::I32Const(id),
                                W::Call(register),
                                W::LocalGet(0),
                                W::End,
                            ],
                        ),
                    )
                }
                Task::AllocateResolvedObject => {
                    let mirror = linker.builtin_instance(Builtin::Class);
                    let mut code = Vec::new();
                    super::documents::field(mirror, dynamic_class::MIRROR_FLAGS, 0, &mut code);
                    code.extend([
                        W::I32Const(i32::from(ABSTRACT | INTERFACE)),
                        W::I32And,
                        W::If(BlockType::Empty),
                    ]);
                    super::documents::field(mirror, dynamic_class::MIRROR_NAME, 0, &mut code);
                    code.push(W::LocalSet(1));
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::InstantiationError),
                        W::LocalGet(1),
                        &mut code,
                    );
                    code.extend([
                        W::End,
                        W::LocalGet(0),
                        W::RefCastNonNull(HeapType::Concrete(mirror)),
                        W::Call(linker.import(Import::AllocateResolvedObject)),
                        W::End,
                    ]);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Ref(mirror)],
                            result: Some(Value::Ref(OBJECT)),
                        },
                        Body::new([PAYLOAD], code),
                    )
                }
                Task::AllocateLinkedArray(class) => {
                    let array = linker.dynamic_arrays()?;
                    let (_, mirror) = linker.class_mirror(class);
                    let mut code = vec![W::Call(mirror), W::LocalSet(1)];
                    array.allocate(1, 0, 2, &mut code);
                    code.extend([W::LocalGet(2), W::End]);
                    Definition::Method(
                        Signature {
                            params: vec![Value::Int],
                            result: Some(Value::Ref(class)),
                        },
                        Body::new([PAYLOAD, PAYLOAD], code),
                    )
                }
                Task::ConstructDefinedObject(method) => {
                    let class = linker.classes.load(&method.class)?;
                    let mut signature = linker.signature(&method.descriptor)?;
                    signature.result = Some(Value::Ref(class));
                    let object = signature.params.len() as u32;
                    let mut code = vec![linker.new_object(class), W::LocalTee(object)];
                    code.extend((0..object).map(W::LocalGet));
                    code.extend([
                        W::Call(linker.request(Task::Method(method))),
                        W::LocalGet(object),
                        W::End,
                    ]);
                    Definition::Method(signature, Body::new([PAYLOAD], code))
                }
                Task::ResolvedConstructor(owner, index, method) => {
                    let mut signature = linker.signature(&method.descriptor)?;
                    signature.params.insert(0, Value::Ref(OBJECT));
                    let status = signature.params.len() as u32;
                    let mut code: Vec<_> = (0..status).map(W::LocalGet).collect();
                    let (_, mirror) = linker.class_mirror(owner);
                    let descriptor = linker
                        .classes
                        .original_descriptor(&method.descriptor)
                        .into_owned();
                    let (parameters, _) = dynamic_class::method_signature(&descriptor)
                        .context("invalid constructor descriptor")?;
                    let parameters = parameters
                        .into_iter()
                        .map(dynamic_class::descriptor_type_name)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let target = method.class.replace('/', ".");
                    let caller = linker.classes.binary_name(owner);
                    let member = format!("void {target}.{CONSTRUCTOR}({parameters})");
                    let (missing, inaccessible) = if linker.classes.target_release() < 9 {
                        let symbol = format!("{target}.{CONSTRUCTOR}{descriptor}");
                        (
                            symbol.clone(),
                            format!("tried to access method {symbol} from class {caller}"),
                        )
                    } else {
                        (
                            format!("'{member}'"),
                            format!("{caller} cannot access '{member}'"),
                        )
                    };
                    let dispatch = linker.request(Task::ResolvedConstructorImport(descriptor));
                    linker.check_defined_member_access();
                    code.extend([
                        W::Call(mirror),
                        W::I32Const(i32::from(index)),
                        W::Call(dispatch),
                        W::LocalSet(status),
                    ]);
                    for (failure, class, detail) in [
                        (
                            dynamic_class::MISSING_CONSTRUCTOR,
                            Builtin::NoSuchMethodError,
                            missing,
                        ),
                        (
                            dynamic_class::INACCESSIBLE_CONSTRUCTOR,
                            Builtin::IllegalAccessError,
                            inaccessible,
                        ),
                        (
                            dynamic_class::CONSTRUCTOR_LOADER_CONSTRAINT,
                            Builtin::LinkageError,
                            format!("loader constraint violation resolving '{member}'"),
                        ),
                    ] {
                        code.extend([
                            W::LocalGet(status),
                            W::I32Const(failure),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                        ]);
                        let message = concat::word(&detail, &mut linker);
                        exceptions::throw_new_with_message(
                            linker.exception(class),
                            W::Call(message),
                            &mut code,
                        );
                        code.push(W::End);
                    }
                    code.push(W::End);
                    Definition::Method(signature, Body::new([ValType::I32], code))
                }
                Task::DeploymentSource(name, synchronized) => {
                    let signature = linker.signature("()Ljavax/sql/DataSource;")?;
                    let body = if synchronized {
                        let target = linker.request(Task::DeploymentSource(name.clone(), false));
                        let class = linker.classes.load("javax/sql/DataSource")?;
                        let lock = vec![W::Call(linker.class_mirror(class).1)];
                        super::monitor::wrap(&signature, target, lock, false, &mut linker)
                    } else {
                        super::servlet::deployment::injection::resource::source(&name, &mut linker)?
                    };
                    Definition::Method(signature, body)
                }
                Task::FindBeanMethod => Definition::Method(
                    linker.signature("([Ljava/lang/reflect/Method;Ljava/lang/String;I[Ljava/lang/Class;)Ljava/lang/reflect/Method;")?,
                    super::beans::find_in_methods(&mut linker)?,
                ),
                Task::ScopedReflectLookup(requested) => {
                    compile_method(&mut linker, &requested, false, MethodMode::ScopedLookup)?
                }
                Task::VerifyReflectClass => Definition::VerifyReflectClass,
                Task::CheckClassPreparation => Definition::Method(
                    Signature {
                        params: vec![Value::Int],
                        result: None,
                    },
                    resource::defined::check_preparation(&mut linker)?,
                ),
                Task::InvokeDefinedSpecial => {
                    let (signature, body) =
                        reflection::defined::invoke(MemberKind::Method, true, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::InvokeDefinedMember(kind) => {
                    let (signature, body) = reflection::defined::invoke(kind, false, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ReflectionClassIndex => {
                    let mirror = linker.builtin_instance(Builtin::Class);
                    Definition::ReflectionClassIndex(
                        Signature {
                            params: vec![Value::Ref(mirror)],
                            result: Some(Value::Int),
                        },
                        mirror,
                        linker.import(Import::ReadArchiveClassId),
                    )
                }
                Task::CheckReflectiveExecutableAccess(kind) => {
                    let (signature, body) =
                        reflection::defined::access::check_executable(kind, &mut linker);
                    Definition::Method(signature, body)
                }
                Task::CanAccessMember(kind) => {
                    let (signature, body) =
                        reflection::defined::access::can_access_member(kind, &mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::InitializeDefinedClass => {
                    let (signature, body) = reflection::defined::initialize(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ReadClassDataElement => {
                    let (signature, body) = super::language::lookup::read_element(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::UnboxDefinedArgument => {
                    let (signature, body) = reflection::defined::unbox(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::ReflectInvoke(caller, Call::CanAccess) => {
                    let caller = linker.class_mirror(linker.classes.defining_class(caller)).1;
                    let checks =
                        MemberKind::ALL.map(|kind| linker.request(Task::CanAccessMember(kind)));
                    let null = linker.exception(Builtin::NullPointerException);
                    Definition::Method(
                        Call::CanAccess.signature(true, &mut linker)?,
                        reflection::can_access(
                            linker.reflection.layout.expect("reflection layout"),
                            caller,
                            checks,
                            null,
                        ),
                    )
                }
                Task::ReflectInvoke(caller, call) => {
                    if call == Call::Invoke && linker.classes.target_release() >= 21 {
                        linker.reflect_helper(reflection::InvokeHelper::NullReceiver {
                            accessible: false,
                        });
                    }
                    if let Some(kind @ (MemberKind::Method | MemberKind::Constructor)) = call.kind()
                    {
                        linker.class_mirror(linker.classes.defining_class(caller));
                        linker.request(Task::CheckReflectiveExecutableAccess(kind));
                    }
                    if matches!(call, Call::Invoke | Call::Construct)
                        && linker.classes.shared_builtin_state()
                    {
                        linker.import(Import::CallProxyMethod);
                        linker.linked_method_origin();
                        linker.import(if call == Call::Construct {
                            Import::ResolveConstructorInvocation
                        } else {
                            Import::ResolveMethodInvocation
                        });
                        linker.import(Import::InvokeLinkedBuiltinMethod);
                        linker.request(Task::InvokeDefinedMember(call.kind().unwrap()));
                        linker.request(Task::UnboxDefinedArgument);
                        linker.exception(Builtin::UnsupportedOperationException);
                    }
                    if call.kind() == Some(MemberKind::Field)
                        && linker.classes.shared_builtin_state()
                    {
                        linker.linked_method_origin();
                        linker.import(Import::ResolveFieldStorage);
                        linker.request(Task::AccessDefinedField(caller, call));
                        linker.request(Task::AccessLinkedBuiltinField(caller, call));
                        linker.exception(Builtin::UnsupportedOperationException);
                    }
                    if !linker.reflection_permissions.contains_key(&caller) {
                        let bytes = linker.classes.load("[B")?;
                        let global = linker.global(Value::Ref(bytes));
                        linker.reflection_permissions.insert(caller, global);
                    }
                    Definition::ReflectInvoke(
                        call.signature(true, &mut linker)?,
                        caller,
                        call,
                        [
                            linker.exception(Builtin::NullPointerException),
                            linker.exception(Builtin::IllegalAccessException),
                        ],
                        linker.request(Task::ReflectRoute(call)),
                    )
                }
                Task::FieldUpdaterAccess(caller) => {
                    if !linker.reflection_permissions.contains_key(&caller) {
                        let bytes = linker.classes.load("[B")?;
                        let global = linker.global(Value::Ref(bytes));
                        linker.reflection_permissions.insert(caller, global);
                    }
                    let field = linker.classes.load_builtin(Builtin::Field);
                    Definition::FieldUpdaterAccess(
                        Signature {
                            params: vec![Value::Ref(field)],
                            result: Some(Value::Int),
                        },
                        caller,
                    )
                }
                Task::FieldUpdaterFactory(kind, caller, lookup, policy) => {
                    let class = linker.classes.load_builtin(Builtin::Class);
                    let string = linker.runtime_string();
                    let updater = linker.classes.load_builtin(kind.base());
                    let mut code = Vec::new();
                    let locals = concurrent::field_updater::factory(
                        kind,
                        caller,
                        lookup,
                        policy,
                        &mut linker,
                        &mut code,
                    )?;
                    code.push(W::End);
                    Definition::Method(
                        Signature {
                            params: if kind.primitive().is_some() {
                                vec![Value::Ref(class), Value::Ref(string)]
                            } else {
                                vec![Value::Ref(class), Value::Ref(class), Value::Ref(string)]
                            },
                            result: Some(Value::Ref(updater)),
                        },
                        Body::new(locals, code),
                    )
                }
                Task::ReflectRoute(call) => {
                    let mut signature = call.signature(true, &mut linker)?;
                    signature.params[0] = Value::Int;
                    Definition::ReflectRoute(signature, call)
                }
                Task::ReflectOverride(caller, reflection::Override::Bulk) => {
                    let check = linker.request(Task::ReflectOverride(caller, reflection::Override::CheckOnly));
                    let (signature, body) = reflection::bulk::emit(&mut linker, check)?;
                    Definition::Method(signature, body)
                }
                Task::ReflectOverride(caller, mode) => {
                    let trying = mode == reflection::Override::Try;
                    if linker.classes.target_release() >= 9 && linker.classes.shared_builtin_state()
                    {
                        linker.class_mirror(linker.classes.defining_class(caller));
                        for kind in [
                            MemberKind::Field,
                            MemberKind::Method,
                            MemberKind::Constructor,
                        ] {
                            linker.request(Task::OverrideReflectiveMember(kind));
                        }
                    }
                    let mut params = vec![Value::Ref(OBJECT)];
                    if !trying {
                        params.push(Value::Int);
                    }
                    let signature = Signature {
                        params,
                        result: trying.then_some(Value::Int),
                    };
                    let inaccessible = if linker.classes.target_release() >= 9 {
                        Builtin::InaccessibleObjectException
                    } else {
                        Builtin::SecurityException
                    };
                    Definition::ReflectOverride(
                        signature,
                        caller,
                        mode,
                        linker.exception(Builtin::NullPointerException),
                        linker.exception(inaccessible),
                        concat::word("Unable to make member accessible", &mut linker),
                    )
                }
                Task::OverrideReflectiveMember(kind) => {
                    let check = linker.request(Task::OverrideDefinedMemberAccess);
                    let (signature, body) = reflection::defined::access::override_reflective_member(
                        kind,
                        &mut linker,
                        check,
                    );
                    Definition::Method(signature, body)
                }
                Task::NestHostFailure(failure) => linker.emit_nest_host_failure(failure),
                Task::MissingClassCause {
                    legacy_symbol,
                    missing,
                } => linker.emit_missing_class_cause(legacy_symbol.is_some(), &missing),
                Task::ReflectHelper(helper) => {
                    let (signature, body) = helper.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::ReflectAdapter(id, call) => {
                    let member = linker.reflection.members[id as usize].clone();
                    Definition::ReflectAdapter(reflection::Adapter::new(
                        &member,
                        call,
                        None,
                        &mut linker,
                    )?)
                }
                Task::ReflectCallerAdapter(id, caller) => {
                    let member = linker.reflection.members[id as usize].clone();
                    Definition::ReflectAdapter(reflection::Adapter::new(
                        &member,
                        Call::Invoke,
                        Some(caller),
                        &mut linker,
                    )?)
                }
                Task::BuiltinReflectiveEntry(caller, reference) => {
                    let owner = linker.classes.load(&reference.class)?;
                    ensure!(
                        linker.classes.builtin(owner).is_some(),
                        "invalid built-in Method owner"
                    );
                    let declaration = linker
                        .declared_method(owner, &reference)
                        .context("missing reflected built-in method")?;
                    let call = if reference.name == "<init>" {
                        Call::Construct
                    } else {
                        Call::Invoke
                    };
                    let member = Member::new(
                        call.kind().unwrap(),
                        owner,
                        declaration.access,
                        reference,
                        &mut linker,
                    )?;
                    let adapter = reflection::Adapter::new(&member, call, caller, &mut linker)?;
                    Definition::Method(adapter.signature, adapter.body)
                }
                Task::MonitorContention => Definition::MonitorContention(
                    linker.exception(Builtin::IllegalMonitorStateException),
                ),
                Task::LockQueue(operation) => {
                    let (signature, body) = operation.emit(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::Thread(scheduler::Operation::BeginShutdown) => Definition::BeginShutdown,
                Task::Thread(operation) => {
                    let (signature, body) = operation.emit(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::Monitor(operation) => {
                    let (signature, body) = operation.emit(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::MonitorAcquisitionDepth => Definition::MonitorAcquisitionDepth,
                Task::ManagementThreadSnapshot => {
                    let (signature, body) =
                        super::language::management::thread_info::snapshot(&mut linker)?;
                    Definition::Method(signature, body)
                }
                Task::LinkedClassCount => Definition::LinkedClassCount,
                Task::ThreadContention(action) => {
                    let (signature, body) = action.emit(&mut linker);
                    Definition::Method(signature, body)
                }
                Task::Reference(helper) => {
                    let (signature, body) = helper.emit(&mut linker);
                    Definition::Method(signature, body)
                }
                task @ (Task::Method(_)
                | Task::ArrayMethod(..)
                | Task::InternalMethod(..)
                | Task::LiteralProxyClass(_)
                | Task::MonitorBody(_)) => {
                    let mode = if let Task::ArrayMethod(_, proof) = task {
                        MethodMode::Array(proof)
                    } else if let Task::InternalMethod(_, reduction) = task {
                        MethodMode::Internal(reduction)
                    } else {
                        MethodMode::Ordinary
                    };
                    let (requested, wrap) = match task {
                        Task::Method(requested)
                        | Task::ArrayMethod(requested, _)
                        | Task::InternalMethod(requested, _)
                        | Task::LiteralProxyClass(requested) => (requested, true),
                        Task::MonitorBody(requested) => (requested, false),
                        _ => unreachable!(),
                    };
                    let revisit_image = match requested.class.as_str() {
                        "unjw/internal/CodecWriter" => requested.name == "encode",
                        "javax/imageio/ImageIO" => {
                            matches!(requested.name.as_str(), "read" | "write" | "getImageWriters")
                                || (!linker.image_registry_reachable()
                                    && matches!(requested.descriptor.as_str(),
                                        "()[Ljava/lang/String;"
                                        | "(Ljava/lang/String;)Ljava/util/Iterator;"
                                        | "(Ljava/lang/Object;)Ljava/util/Iterator;"))
                        }
                        _ => false,
                    };
                    if revisit_image && matches!(mode, MethodMode::Ordinary) {
                        pending_image_methods.push(definitions.len());
                    }
                    linker.pending_agent_member = false;
                    if matches!(&linker.queue[definitions.len()], Task::Method(_))
                        && jsp_getters::eligible(&linker, &requested)
                    {
                        linker.pending_jsp_getters = Some(BTreeSet::new());
                    }
                    let definition =
                        if let Some((owner, query)) = linker.linked_reflection_query(&requested) {
                            reflection::linked_methods::forward(owner, query, &mut linker)
                                .map(|(signature, body)| Definition::Method(signature, body))
                        } else {
                            compile_method(&mut linker, &requested, wrap, mode)
                        };
                    if let Some(owners) = linker.pending_jsp_getters.take()
                        && !owners.is_empty()
                        && definition.is_ok()
                    {
                        pending_jsp.insert(definitions.len(), owners);
                    }
                    if linker.pending_agent_member && definition.is_ok() {
                        pending_agent_methods.push((
                            definitions.len(),
                            requested.clone(),
                            wrap,
                            mode,
                        ));
                    }
                    match definition {
                        Ok(definition) => definition,
                        Err(error) if !linker.defer_optional_linkage() => return Err(error),
                        Err(error) => {
                            let owner = linker.classes.load(&requested.class)?;
                            let Some(method) = linker.declared_method(owner, &requested) else {
                                return Err(error);
                            };
                            let mut signature =
                                Signature::parse(&requested.descriptor, |_| Ok(OBJECT))?;
                            if method.access & STATIC == 0 {
                                signature.params.insert(0, Value::Ref(owner));
                            }
                            deferred.insert(definitions.len() as u32, error);
                            let exception =
                                linker.exception(Builtin::UnsupportedOperationException);
                            let mut code = Vec::from(exceptions::throw_new(exception));
                            code.push(W::End);
                            Definition::Method(signature, Body::new([], code))
                        }
                    }
                }
            };
            // Keep the Java signature until after lowering, including for
            // deferred linkage and verification failures that always throw.
            if let Task::InternalMethod(_, reduction) = linker.queue[definitions.len()]
                && let Definition::Method(signature, _) = &mut definition
            {
                reduction.apply(signature);
            }
            // Ordinary calls can supply a different list on every invocation.
            if matches!(
                &definition,
                Definition::Proxy(_, proxy::Method::New | proxy::Method::Class, _, _)
            ) && !matches!(linker.queue[definitions.len()], Task::LiteralProxyClass(_))
            {
                linker.proxies.dynamic_interfaces = true;
            }
            // Initializers and mirrors can receive prefixes after linking.
            if !matches!(
                linker.queue[definitions.len()],
                Task::Initialize(_) | Task::Mirror(_)
            ) {
                match &mut definition {
                    Definition::Method(_, body) => body.compact(),
                    Definition::ReflectAdapter(adapter) => adapter.body.compact(),
                    _ => {}
                }
            }
            #[cfg(test)]
            if let Some(trace) = &mut discovery {
                trace.observe(&linker, Some(definitions.len()));
            }
            definitions.push(definition);
        }
        // Only agents that can append a search path need runtime member
        // dispatch. A helper containing the append may link after its caller.
        if linker.indices.contains_key(&Task::AgentClassLookup) {
            for (index, class) in pending_agent_mirrors.drain(..) {
                if let Definition::AgentMirror {
                    local,
                    loader,
                    name,
                    ..
                } = &mut definitions[index]
                {
                    *local = launcher_agent::relink_child(class, *loader, *name, &mut linker)?;
                }
            }
            for (index, method, wrap, mode) in pending_agent_methods.drain(..) {
                definitions[index] = compile_method(&mut linker, &method, wrap, mode)?;
            }
        }
        // Registration and RenderedImage allocations can follow ImageIO methods.
        // Revisit just those methods once, before finalizing virtual calls.
        if !pending_image_methods.is_empty()
            && (linker.image_registry_reachable() || linker.custom_rendered_image())
        {
            for index in pending_image_methods.drain(..) {
                let Task::Method(method) = linker.queue[index].clone() else {
                    continue;
                };
                definitions[index] =
                    compile_method(&mut linker, &method, true, MethodMode::Ordinary)?;
            }
        }
        if linker.command_status.is_some()
            && linker.indices.contains_key(&Task::RegisterFinalizable)
            && !linker
                .indices
                .contains_key(&Task::Thread(scheduler::Operation::StartFinalizer))
            && super::finalization::needs_worker(&linker.classes)
        {
            linker.thread_op(scheduler::Operation::StartFinalizer);
        }
        if linker.thread_scheduling {
            let mains: Vec<_> = definitions
                .iter()
                .filter_map(|definition| match definition {
                    Definition::Start { main, .. } => Some(*main),
                    _ => None,
                })
                .collect();
            // A class defined after launch may be the only hook registrar.
            if !mains.is_empty()
                && linker.cross_image_classes()
                && linker.classes.shared_builtin_state()
            {
                linker.thread_op(scheduler::Operation::StartHooks);
            }
            for main in mains {
                linker.request(Task::ScheduleMain(main));
            }
            if linker.command_status.is_some()
                && definitions.iter().any(|definition| {
                    matches!(
                        definition,
                        Definition::Initializer {
                            failure: Some(_),
                            ..
                        }
                    )
                })
            {
                linker.monitor(super::monitor::Operation::Enter);
                linker.monitor(super::monitor::Operation::Exit);
            }
            if linker.indices.contains_key(&Task::MonitorContention) {
                linker.thread_op(scheduler::Operation::BlockOnMonitor);
            }
            linker.thread_op(scheduler::Operation::Tick);
            if linker.servlet.is_some()
                && linker.indices.contains_key(&Task::Thread(scheduler::Operation::Worker))
            {
                linker.request(Task::MainThread);
                linker.thread_callback_flag();
            }
        }
        let allocated = linker.allocated.len();
        // An ordinary WAR starts with the system loader (null also resolves
        // to SYSTEM). With a known first provider, discovery returns it or
        // throws before the builtin fallback. Recheck on every pass because
        // even an indirectly linked setter can hide that provider later.
        if let Some((service, ty)) = linker.el_fallback
            && (linker.changes_context_loader
                || !linker.service_catalogue.as_ref().is_some_and(|c| c.system_constructor(service)))
        {
            linker.allocated.insert(ty);
            linker.el_fallback = None;
        }
        linker.expand_virtual_calls(&deferred)?;
        linker.expand_mirrors();
        linker.expand_serialization();
        linker.expand_object_graph();
        linker.expand_object_output();
        linker.expand_packages();
        linker.expand_class_names()?;
        linker.expand_proxies()?;
        linker.expand_sealed_subtype_names();
        linker.expand_member_class_names();
        linker.expand_enum_lookup()?;
        let literals = linker.indices.contains_key(&Task::EventLiterals);
        let events = linker.indices.contains_key(&Task::EventTypes);
        let instance_literals = linker.indices.contains_key(&Task::InstanceLiterals);
        let instance_classes = linker.indices.contains_key(&Task::InstanceClasses);
        if literals || events || instance_literals || instance_classes {
            let allocated = linker.allocated.iter().copied().collect::<Vec<_>>();
            if instance_literals || instance_classes {
                let mut types = std::mem::take(&mut linker.instance_types);
                types.expand(&allocated, instance_literals, &mut linker)?;
                linker.instance_types = types;
            }
            if literals {
                let mut selections = std::mem::take(&mut linker.event_literals);
                selections.expand(&allocated, &mut linker)?;
                linker.event_literals = selections;
            }
            if events {
                let mut types = std::mem::take(&mut linker.event_types);
                types.expand(&allocated, &mut linker)?;
                linker.event_types = types;
            }
        }
        if linker.indices.contains_key(&Task::EventPoints) {
            let mut sites = std::mem::take(&mut linker.event_points);
            sites.expand(&mut linker)?;
            linker.event_points = sites;
        }
        if linker.indices.contains_key(&Task::CdiAnnotatedTypes) {
            annotated_types.expand(&mut linker)?;
        }
        if linker.indices.contains_key(&Task::InjectionPoints) {
            let mut points = std::mem::take(&mut linker.points);
            points.expand(&mut linker)?;
            linker.points = points;
        }
        if linker.indices.contains_key(&Task::CdiTypedReferences) {
            let mut references = std::mem::take(&mut linker.typed_references);
            references.expand(&mut linker)?;
            linker.typed_references = references;
        }
        let mut reflection = std::mem::take(&mut linker.reflection);
        let mut generic_queries = std::mem::take(&mut linker.generic_queries);
        if linker.reflection_requester.is_some() {
            linker
                .classes
                .set_linkage_requester(linker.reflection_requester.clone());
        }
        // Only retain mirrors for constant-pool and special handles if
        // reflection on handles is reachable. New adapters can appear when
        // expanding a special lookup or a previously unseen virtual target.
        handle_metadata.expand(&mut linker, &mut reflection)?;
        generic_queries.prepare_scopes(&mut reflection, &mut linker)?;
        let mut special_lookup = std::mem::take(&mut linker.special_lookup);
        special_lookup.expand(&mut linker, &mut reflection)?;
        linker.special_lookup = special_lookup;
        if let Some(mut annotations) = linker.declaration_annotations.take() {
            annotations.scan(&reflection.members, &mut linker);
            linker.declaration_annotations = Some(annotations);
        }
        generic_queries.scan(&reflection.members, &mut linker)?;
        if linker.reflection_requester.is_some() {
            linker.classes.set_linkage_requester(None);
        }
        linker.generic_queries = generic_queries;
        linker.reflection = reflection;
        if linker.indices.contains_key(&Task::CdiMatchingTypes) {
            let mut types = std::mem::take(&mut linker.matching_types);
            types.expand(&mut linker)?;
            linker.matching_types = types;
        }
        if linker.indices.contains_key(&Task::InstanceWildcards) {
            let mut types = std::mem::take(&mut linker.instance_types);
            types.expand_wildcards(&mut linker)?;
            linker.instance_types = types;
        }
        if let Some(mut catalogue) = linker.service_catalogue.take() {
            if linker
                .indices
                .contains_key(&Task::Services(services::Helper::Describe))
            {
                catalogue.register_types(&mut linker);
            }
            linker.service_catalogue = Some(catalogue);
        }
        // Service discovery may be the only path to URLClassLoader.loadClass.
        // Revisit the helpers when a loader becomes reachable during linking.
        if linker.indices.contains_key(&Task::Services(services::Helper::Discover))
            && let Some(base) = linker.classes.loaded(Builtin::UrlClassLoader.name())
            && linker.allocated.iter().any(|&id| linker.classes.is_subclass(id, base))
        {
            use services::Helper::{Construct, Discover, Resolve};
            for helper in [Discover, Resolve, Construct] {
                if let Some(&index) = linker.indices.get(&Task::Services(helper))
                    && let Some(slot @ Definition::Services(_)) = definitions.get_mut(index as usize)
                {
                    let (signature, body) = services::mounted::emit(helper, &mut linker)?;
                    *slot = Definition::Method(signature, body);
                }
            }
        }
        // A later reachable defineClass can enable runtime construction after
        // a bundle request was linked. Leave static images free of reflection.
        if linker.uses_runtime_modules()
            && let Some(&index) = linker.indices.get(&Task::BundleConstructor)
            && let Some(slot @ Definition::BundleConstructor(..)) = definitions.get_mut(index as usize)
        {
            let (signature, body) = bundles::bundle_constructor(true, &mut linker)?;
            *slot = Definition::Method(signature, body);
        }
        if linker.runtime_class_definition {
            if linker.indices.contains_key(&Task::ShallowSize) {
                linker.import(Import::DefinedObjectSize);
            }
            for kind in [MemberKind::Method, MemberKind::Constructor] {
                if linker
                    .indices
                    .contains_key(&Task::EnclosingExecutable(kind))
                {
                    linker.request(Task::DefinedEnclosingExecutable(kind));
                }
            }
            for definition in &definitions {
                match definition {
                    Definition::Reflection(
                        _,
                        Operation::Lookup {
                            kind: kind @ (MemberKind::Method | MemberKind::Constructor),
                            public,
                        },
                        _,
                    ) => {
                        if *kind == MemberKind::Method {
                            linker.request(Task::QueryDefinedMethods(true, *public));
                        } else {
                            linker.request(Task::LookupDefinedConstructor(*public));
                        }
                        linker.array_helper(ArrayHelper::Clone);
                    }
                    Definition::Reflection(
                        _,
                        Operation::Enumerate {
                            kind: kind @ (MemberKind::Method | MemberKind::Constructor),
                            public,
                        },
                        _,
                    ) => {
                        if *kind == MemberKind::Method && *public {
                            linker.request(Task::QueryDefinedMethods(false, true));
                        } else {
                            linker.request(Task::EnumerateDefinedMembers(*kind, *public));
                        }
                        linker.array_helper(ArrayHelper::Clone);
                    }
                    Definition::Reflection(_, Operation::DeclaredPublicMethods, _) => {
                        linker.request(Task::EnumerateDefinedMembers(MemberKind::Method, true));
                        linker.array_helper(ArrayHelper::Clone);
                    }
                    Definition::Reflection(
                        _,
                        Operation::Lookup {
                            kind: MemberKind::Field,
                            public,
                        },
                        _,
                    ) => {
                        linker.request(Task::QueryDefinedFields(true, *public));
                    }
                    Definition::Reflection(
                        _,
                        Operation::Enumerate {
                            kind: MemberKind::Field,
                            public: true,
                        },
                        _,
                    ) => {
                        linker.request(Task::QueryDefinedFields(false, true));
                    }
                    Definition::Reflection(
                        _,
                        Operation::Enumerate {
                            kind: MemberKind::Field,
                            public: false,
                        },
                        _,
                    ) => {
                        linker.request(Task::EnumerateDefinedFields(false));
                    }
                    Definition::Reflection(_, Operation::DeclaredPublicFields, _) => {
                        linker.request(Task::EnumerateDefinedFields(true));
                    }
                    Definition::Reflection(_, Operation::RecordComponents, _) => {
                        linker.import(Import::ReadDefinedClassMetadata);
                    }
                    Definition::Reflection(_, Operation::PermittedSubclasses, _) => {
                        linker.request(Task::DefinedPermittedSubclasses);
                    }
                    Definition::Reflection(_, Operation::Parameters, _) => {
                        linker.request(Task::ReadDefinedParameters);
                    }
                    Definition::ReflectInvoke(
                        _,
                        _,
                        call @ (Call::Invoke | Call::Construct),
                        _,
                        _,
                    ) => {
                        linker.request(Task::InvokeDefinedMember(call.kind().unwrap()));
                        linker.request(Task::UnboxDefinedArgument);
                    }
                    Definition::ReflectInvoke(
                        _,
                        caller,
                        call @ (Call::Get(_) | Call::Set(_)),
                        _,
                        _,
                    ) => {
                        linker.request(Task::AccessDefinedField(*caller, *call));
                    }
                    Definition::ReflectOverride(_, caller, _, _, _, _)
                        if linker.classes.target_release() >= 9 =>
                    {
                        linker.class_mirror(*caller);
                        linker.request(Task::OverrideDefinedMemberAccess);
                    }
                    Definition::InitializeMirror(_) => {
                        linker.request(Task::InitializeDefinedClass);
                    }
                    Definition::AnnotationMetadata(_) => {
                        linker.request(Task::DynamicAnnotationMetadata);
                    }
                    Definition::ClassAssignable => {
                        linker.request(Task::DefinedClassAssignable);
                    }
                    _ => {}
                }
            }
        }
        // A factory may become reachable after its invoker (including via
        // reflection). Rebuild in place so all existing calls keep their index.
        // Helpers requested by new branches participate in the same worklist.
        if let Some(features) = emitted_handle_features
            && features != linker.handle_features
        {
            let index = linker.indices[&Task::HandleDispatch] as usize;
            emitted_handle_features = Some(linker.handle_features);
            let (signature, mut body) = super::language::method_handle::dispatch(&mut linker)?;
            body.compact();
            definitions[index] = Definition::Method(signature, body);
        }
        if definitions.len() == linker.queue.len() && allocated == linker.allocated.len() {
            if !pending_jsp.is_empty()
                && jsp_getters::revisit(&mut linker, &mut definitions, &mut pending_jsp)?
            {
                continue;
            }
            break;
        }
    }

    if let Some(&driver) = linker
        .indices
        .get(&Task::Thread(scheduler::Operation::Drive))
        && (linker.thread_cpu_schedule().is_some() || linker.signal_poll().is_some())
    {
        // A reflected CPU query or signal registration may become reachable
        // after the first scheduler body.
        let (signature, mut body) = scheduler::Operation::Drive.emit(&mut linker)?;
        debug_assert_eq!(definitions.len(), linker.queue.len());
        body.compact();
        definitions[driver as usize] = Definition::Method(signature, body);
    }

    if linker.signal_poll().is_some()
        && let Some(&tick) = linker.indices.get(&Task::Thread(scheduler::Operation::Tick))
    {
        let (signature, mut body) = scheduler::Operation::Tick.emit(&mut linker)?;
        debug_assert_eq!(definitions.len(), linker.queue.len());
        body.compact();
        definitions[tick as usize] = Definition::Method(signature, body);
    }

    // Paint overrides may be reached after the display loop, e.g. in listeners.
    if let Some(&function) = linker.indices.get(&Task::BrowserPaintable)
        && let Definition::Method(_, body) = &mut definitions[function as usize]
    {
        *body = super::desktop::widgets::paintable(&mut linker);
    }
    class_names::finalize(&mut linker, &mut definitions);
    final_methods::finalize(&mut linker, &mut definitions)?;

    handle_metadata.finalize(&mut linker, &mut definitions)?;
    if let Some(&function) = linker.indices.get(&Task::DirectHandleDispatch) {
        let adapters: Vec<_> = (0..linker.handle_adapters.len())
            .map(|index| linker.indices[&Task::DirectHandleAdapter(index)])
            .collect();
        let (signature, body) = super::language::method_handle::direct::dispatch(
            &adapters,
            |index, signature, mut body| {
                let page = linker.request(Task::DirectHandlePage(index));
                debug_assert_eq!(page as usize, definitions.len());
                body.compact();
                definitions.push(Definition::Method(signature, body));
                page
            },
        );
        definitions[function as usize] = Definition::Method(signature, body);
    }

    if let Some(&function) = linker.indices.get(&Task::SerializationLookup) {
        let Definition::SerializationLookup(lookup) = definitions[function as usize] else {
            unreachable!("serialization lookup definition");
        };
        let mut factories: Vec<_> = linker
            .indices
            .iter()
            .filter_map(|(task, &function)| {
                let Task::SerializationFactory(target) = task else {
                    return None;
                };
                Some((target.dispatch_id(&linker.classes), function))
            })
            .collect();
        factories.sort_unstable_by_key(|&(id, _)| id);
        let (signature, body) = lookup.emit(&factories, |first, signature, mut body| {
            let page = linker.request(Task::SerializationLookupPage(first));
            debug_assert_eq!(page as usize, definitions.len());
            body.compact();
            definitions.push(Definition::Method(signature, body));
            page
        });
        definitions[function as usize] = Definition::Method(signature, body);
    }

    let columns = definitions
        .iter()
        .filter_map(|definition| match definition {
            Definition::SpecialAdapter => Some(reflection::metadata::Column::SpecialAdapter),
            Definition::Reflection(_, operation, _) => {
                reflection::metadata::Column::for_operation(*operation)
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut generic_queries = std::mem::take(&mut linker.generic_queries);
    let wrapper = linker.indices.get(&Task::EmptyAnnotations).copied().zip(
        linker
            .indices
            .get(&Task::GenericTypeFactory(generic::types::Class::AnnotatedImpl))
            .copied(),
    );
    let mut reflection = std::mem::take(&mut linker.reflection);
    generic_queries.share_erased(&reflection.members, &columns, wrapper, |query, reader| {
        let query_id = linker.indices[&Task::GenericQuery(query)];
        let Definition::GenericQuery(signature, _) = &definitions[query_id as usize] else {
            unreachable!("generic query definition");
        };
        let signature = signature.clone();
        let function = linker.request(Task::GenericDefault(query));
        debug_assert_eq!(function as usize, definitions.len());
        definitions.push(Definition::GenericDefault(signature, reader));
        function
    });
    generic_queries.finalize_pages(|query, first, mut body| {
        let query_id = linker.indices[&Task::GenericQuery(query)];
        let Definition::GenericQuery(signature, _) = &definitions[query_id as usize] else {
            unreachable!("generic query definition");
        };
        let signature = signature.clone();
        let page = linker.request(Task::GenericQueryPage(query, first));
        debug_assert_eq!(page as usize, definitions.len());
        body.compact();
        definitions.push(Definition::Method(signature, body));
        page
    });
    linker.generic_queries = generic_queries;

    let routes: Vec<_> = definitions
        .iter()
        .filter_map(|definition| {
            if let Definition::ReflectRoute(signature, call) = definition {
                Some((*call, signature.clone()))
            } else {
                None
            }
        })
        .collect();
    let mut reflection_routes = BTreeMap::new();
    let mut register_page = |task, signature, mut body: Body| {
        let page = linker.request(task);
        debug_assert_eq!(page as usize, definitions.len());
        body.compact();
        definitions.push(Definition::Method(signature, body));
        page
    };
    annotated_types.finalize_pages(|first, signature, body| {
        register_page(Task::AnnotatedTypePage(first), signature, body)
    });
    if let Some(parameters) = &mut reflection.parameters {
        parameters.finalize_pages(&reflection.members, &columns, |first, signature, body| {
            register_page(Task::ParameterPage(first), signature, body)
        });
    }
    if let Some(annotations) = &mut reflection.parameter_annotations {
        annotations.finalize_pages(|first, signature, body| {
            register_page(Task::ParameterAnnotationPage(first), signature, body)
        });
    }
    for (call, signature) in routes {
        let body = reflection::route(call, &reflection, |first, body| {
            register_page(Task::ReflectRoutePage(call, first), signature.clone(), body)
        });
        reflection_routes.insert(call, body);
    }
    linker.reflection = reflection;

    // Reachable session methods register host callbacks while compiling servlet bytecode.
    let mut entry_points = entry_points.to_vec();
    let isolated = !linker.thread_scheduling && !crate::wasm::split::enabled()
        && linker.request_classes.as_ref().is_some_and(|names| isolation::stateless(&linker.classes, names));
    if !linker.thread_scheduling && (isolated || linker.interleavable_requests)
        && let Some(&direct) = linker.indices.get(&Task::Servlet(Phase::Direct))
    {
        entry_points.push((archive_runtime::SERVLET_DIRECT, direct));
    }
    if isolated
        && let Some(&(_, handle)) = entry_points.iter().find(|(name, _)| *name == archive_runtime::SERVLET_HANDLE)
    {
        entry_points.push((archive_runtime::SERVLET_ISOLATED, handle));
        if std::env::var_os("UNJW_TRACE_OPTIMIZATIONS").is_some() {
            eprintln!("unjw optimize isolated-requests");
        }
    }
    if linker.compute.is_some() && !linker.thread_scheduling {
        if linker.interleavable_requests {
            entry_points.push((archive_runtime::SERVLET_SLOTS, linker.indices[&Task::Compute(compute::Phase::Drive)]));
        }
        entry_points.push((archive_runtime::SERVLET_COMPUTE, linker.indices[&Task::Compute(compute::Phase::Drive)]));
        entry_points.push((archive_runtime::SERVLET_LEAVE, linker.indices[&Task::Compute(compute::Phase::Leave)]));
    }
    entry_points.extend(loader_callbacks);
    if let Some(classifier) = object_classifier {
        entry_points.push((dynamic_class::OBJECT_CLASS, classifier));
        if linker.classes.portable_builtins() {
            entry_points.push((dynamic_class::PORTABLE_BUILTINS, classifier));
        }
        if linker.classes.shared_mirrors() {
            entry_points.push((dynamic_class::SHARED_CLASS_MIRRORS, classifier));
        }
        if linker.classes.shared_builtin_state() {
            entry_points.push((dynamic_class::SHARED_BUILTIN_STATE, classifier));
            if linker.classes.bundled_opentelemetry() {
                entry_points.push((crate::wasm::BUNDLED_OTEL_MARKER, classifier));
            }
        }
    }
    if let Some(&function) = linker.indices.get(&Task::UnboxDefinedArgument) {
        entry_points.push((dynamic_class::UNBOX_ARGUMENT, function));
    }
    if let Some(&function) = linker.indices.get(&Task::ResolveLinkageClass) {
        entry_points.push((dynamic_class::RESOLVE_LINKAGE_CLASS, function));
    }
    if linker.classes.archive_linkage_enabled()
        && let Some(&function) = linker.indices.get(&Task::ResolveClass)
    {
        entry_points.push((dynamic_class::RESOLVE_ARCHIVE_CLASS, function));
    }
    let provider_callbacks;
    if linker.runtime_class_definition && linker.application_image {
        let before = entry_points.len();
        for (i, name) in dynamic_class::SHARED_PROVIDER_EXPORTS.into_iter().enumerate() {
            if let Some(&function) = linker.indices.get(&Task::ExportProviders(i as u8)) {
                entry_points.push((name, function));
            }
        }
        if entry_points.len() != before {
            provider_callbacks = linker.provider_callbacks(&definitions);
            entry_points.extend(provider_callbacks.iter().map(|(name, &id)| (name.as_str(), id)));
        }
    }
    if let Some(&function) = linker.indices.get(&Task::ArchiveClassAnnotations) {
        entry_points.push((dynamic_class::ARCHIVE_CLASS_ANNOTATIONS, function));
    }
    if let Some(&function) = linker.indices.get(&Task::VerifyHandlerType) {
        entry_points.push((dynamic_class::VERIFY_HANDLER_TYPE, function));
    }
    if let Some(&function) = linker.indices.get(&Task::LoadVerificationClass) {
        entry_points.push((dynamic_class::LOAD_VERIFICATION_CLASS, function));
        entry_points.push((dynamic_class::LOAD_SYMBOLIC_CLASS, function));
    }
    if let Some(&function) = linker.indices.get(&Task::CheckDefinedMemberAccess) {
        entry_points.push((dynamic_class::CONSTRUCTOR_ACCESS, function));
    }
    if let Some(&function) = linker.indices.get(&Task::ThrowFieldLinkage) {
        entry_points.push((dynamic_class::THROW_FIELD_LINKAGE, function));
    }
    if let Some(&function) = linker.indices.get(&Task::ThrowVerifyError) {
        entry_points.push((dynamic_class::THROW_VERIFY_ERROR, function));
    }
    if let Some(&function) = linker.indices.get(&Task::ReadClassDataElement) {
        entry_points.push((dynamic_class::CLASS_DATA_ELEMENT, function));
    }
    if let Some(&function) = linker.indices.get(&Task::StandardStreamDelegate) {
        entry_points.push((dynamic_class::STANDARD_STREAM_DELEGATE, function));
    }
    for (phase, name) in [
        (
            Phase::SessionExpire,
            archive_runtime::SERVLET_EXPIRE_SESSION,
        ),
        (
            Phase::SessionConsume,
            archive_runtime::SERVLET_CONSUME_SESSION,
        ),
    ] {
        if let Some(&callback) = linker.indices.get(&Task::Servlet(phase)) {
            entry_points.push((name, callback));
        }
    }
    if let Some(&poll) = linker.indices.get(&Task::FutureRefresh) {
        entry_points.push((archive_runtime::FUTURE_POLL, poll));
    }
    if let Some(&function) = linker
        .indices
        .get(&Task::FutureSupport(concurrent::stages::Support::Timer))
    {
        entry_points.push((archive_runtime::FUTURE_TIMER, function));
    }
    for &(support, name) in concurrent::stages::Support::EXPORTS {
        if let Some(&function) = linker.indices.get(&Task::FutureSupport(support)) {
            entry_points.push((name, function));
        }
    }
    if let Some(&function) = linker.indices.get(&Task::FutureSupport(
        concurrent::stages::Support::WebSocketEvent,
    )) {
        entry_points.push((archive_runtime::WEB_SOCKET_EVENT, function));
    }
    for &(support, name) in super::http::upload::Support::EXPORTS {
        if let Some(&function) = linker.indices.get(&Task::HttpUpload(support)) {
            entry_points.push((name, function));
        }
    }
    // Servlet entry points run on a host stack. A wait temporarily runs the
    // shared queue and returns to that stack, without ending the deployment.
    let servlet_scheduler = if linker.servlet.is_some()
        && linker.indices.contains_key(&Task::Thread(scheduler::Operation::Worker))
    {
        let tick = linker.indices[&Task::Thread(scheduler::Operation::Tick)];
        entry_points.push((archive_runtime::SERVLET_THREAD_TICK, tick));
        Some((
            linker.indices[&Task::MainThread],
            linker.thread_globals.unwrap().current,
            linker.thread_callback_flag.unwrap(),
        ))
    } else {
        None
    };
    let future_tick = linker
        .indices
        .get(&Task::FutureSupport(concurrent::stages::Support::Tick))
        .copied();
    let close_sessions = linker
        .indices
        .get(&Task::Import(Import::ServletCloseSessions))
        .copied();
    let intern_string = linker
        .indices
        .get(&Task::Method(MethodRef {
            class: Builtin::String.name().into(),
            name: "intern".into(),
            descriptor: "()Ljava/lang/String;".into(),
        }))
        .copied();
    let mut reflection_permissions = BTreeMap::new();
    if !linker.reflection_permissions.is_empty() {
        let flags = reflection::dispatch_flags(&linker.reflection, &linker.classes);
        let array = linker
            .classes
            .loaded("[B")
            .expect("reflection permission array");
        for (&caller, &global) in &linker.reflection_permissions {
            let permissions = reflection::Permissions::prepare(
                &linker.reflection,
                &flags,
                caller,
                array,
                global,
                &mut linker.data,
            )?;
            reflection_permissions.insert(caller, permissions);
        }
    }
    let mut class_lookup_tables = HashMap::new();
    let mut enclosing_tables = HashMap::new();
    let mut assignability_table = None;
    let mut queries = Vec::new();
    for definition in &definitions {
        if let Definition::Reflection(_, operation, _) = definition
            && let Some(query) = reflection::class_lookup::Query::for_operation(*operation)
            && !queries.contains(&query)
        {
            queries.push(query);
        } else if let Definition::DefinedEnclosingExecutable(enclosing) = definition {
            let words = enclosing.pack(&linker.reflection, linker.classes.count());
            let table = reflection::class_lookup::Table::prepare(words, &mut linker)?;
            enclosing_tables.insert(enclosing.kind, table);
        } else if matches!(definition, Definition::ClassAssignable) {
            assignability_table = Some(resource::class_type::prepare_assignability(&mut linker)?);
        }
    }
    for &query in &queries {
        if !class_lookup_tables.contains_key(&query) {
            reflection::class_lookup::pack(query, &queries, &linker.reflection, &linker.classes)
                .prepare(&mut linker, &mut class_lookup_tables)?;
        }
    }
    let local_mirror_index = if linker.classes.shared_mirrors() {
        let mirror = linker
            .classes
            .loaded(Builtin::Class.name())
            .expect("Class mirror layout");
        let lookup = linker.request(Task::LocalMirrorIndex);
        definitions.push(Definition::Method(
            Signature {
                params: vec![Value::Int],
                result: Some(Value::Int),
            },
            shared_mirrors::local_index(&mut linker, proxy_index)?,
        ));
        Some((mirror, lookup))
    } else {
        None
    };
    let string_layout = if let Some(string) = linker.classes.loaded(Builtin::String.name()) {
        Some((string, linker.classes.load("[B")?, linker.classes.load("[C")?))
    } else {
        None
    };
    let identity_layout = linker.identity_counter.is_some()
        || linker.runtime_class_definition
        || linker.shared_type_layout
        || linker.classes.has_defined_types()
        || linker.classes.portable_builtins();
    let mut types = TypeSection::new();
    linker.classes.emit(&mut types, identity_layout)?;
    let thread_types = (linker.thread_scheduling || linker.compute.is_some()).then_some(linker.classes.count());
    if let Some(base) = thread_types {
        scheduler::emit_types(&mut types, base);
    }
    let extra_types = if thread_types.is_some() {
        scheduler::TYPE_COUNT
    } else {
        0
    };
    let thread_tick = linker
        .indices
        .get(&Task::Thread(scheduler::Operation::Tick))
        .copied();
    let mut function_references = BTreeSet::new();
    let mut imports = ImportSection::new();
    // Keep accessor implementations in their originating split modules.
    let summaries = if !linker.discovery_image && crate::wasm::split::enabled() {
        simple_methods::Summaries::collect(&[], &[])
    } else {
        simple_methods::Summaries::collect(&linker.queue, &definitions)
    };
    // Only mixed dispatch tables need mutable state. Ordinary interface
    // calls retain their existing fast path.
    let mut resolved_interfaces = HashMap::new();
    for (index, task) in linker.queue.iter().enumerate() {
        if let Task::Virtual(call) = task
            && let Some(targets) = linker.implementations.get(call)
            && targets.values().any(|t| {
                matches!(t, DispatchTarget::Exception(id, Some(_))
                if linker.classes.builtin(*id) == Some(Builtin::IllegalAccessError))
            })
            && targets
                .values()
                .any(|t| !matches!(t, DispatchTarget::Exception(..)))
        {
            resolved_interfaces.insert(index, linker.globals.len() as u32);
            linker.globals.push(Value::Int);
        }
    }
    // Unsafe can observe even a trivial class initializer. Retain these
    // guards only in images that actually query initialization state.
    let mut initialization_states = BTreeMap::new();
    if linker.indices.contains_key(&Task::ShouldInitializeMirror) {
        for definition in &mut definitions {
            if let Definition::Initializer { class, state, .. } = definition
                && linker.classes.file(*class).is_some()
            {
                let slot = state.get_or_insert_with(|| {
                    linker.class_global(*class, "initialization", Value::Int)
                });
                initialization_states.insert(*class, *slot);
            }
        }
    }
    let (targets, mut batches) =
        Batches::plan(&mut definitions, &linker, &summaries, &resolved_interfaces);
    let mut types = super::function_types::FunctionTypes::new(
        types,
        linker.classes.count() + extra_types,
    );
    let mut metadata_functions = reflection::metadata::Functions::default();
    let member_metadata = if linker.reflection.members.is_empty() {
        None
    } else {
        if columns.is_empty() {
            None
        } else {
            let packed = reflection::metadata::Packed::new(
                &columns,
                &linker.reflection.members,
                &targets,
                &mut types,
                &mut metadata_functions,
            );
            Some(reflection::metadata::Table::prepare(packed, &mut linker)?)
        }
    };
    let mut functions = FunctionSection::new();
    let mut tags = TagSection::new();
    let mut globals = GlobalSection::new();
    let mut exports = ExportSection::new();
    let mut code = CodeSection::new();
    let transferred_type = linker
        .dynamic_arrays
        .is_some()
        .then(|| {
            linker
                .indices
                .get(&Task::Import(Import::TransferredObjectAssignable))
                .copied()
        })
        .flatten()
        .map(|test| (test, linker.registered_receivers()));
    // Only after reachability analysis do we know whether another image can
    // assign hashes to these objects. Keep standalone counters local.
    if let Some(counter) = linker.identity_counter
        && linker.classes.shared_builtin_state()
        && (linker.cross_image_classes() || linker.shared_type_layout)
    {
        linker.imported_globals.insert(
            counter,
            (dynamic_class::BUILTIN_STATE_MODULE, "java/lang/Object/identityHashCounter".into()),
        );
    }
    let mut imported_globals = Vec::new();
    let mut global_indices = Vec::with_capacity(linker.globals.len());
    for (index, kind) in linker.globals.iter().enumerate() {
        let ty = kind.wasm();
        if let Some(&(module, ref name)) = linker.imported_globals.get(&(index as u32)) {
            global_indices.push(imported_globals.len() as u32);
            imported_globals.push((
                module,
                name,
                GlobalType {
                    val_type: ty,
                    mutable: true,
                    shared: false,
                },
            ));
            continue;
        }
        global_indices.push(linker.imported_globals.len() as u32 + globals.len());
        // Each instance owns its templates. Keep them private even in
        // images that import other globals from a shared class loader.
        if let Value::Ref(array) = *kind
            && linker.array_templates.get(&array) == Some(&(index as u32))
        {
            globals.global(
                GlobalType {
                    val_type: ValType::Ref(RefType {
                        nullable: false,
                        heap_type: HeapType::Concrete(array),
                    }),
                    mutable: false,
                    shared: false,
                },
                &ConstExpr::extended([W::ArrayNewFixed {
                    array_type_index: array,
                    array_size: 0,
                }]),
            );
            continue;
        }
        let tracks_synchronizers = linker.synchronizer_tracking == Some(index as u32);
        let value = match ty {
            ValType::I32 if tracks_synchronizers => ConstExpr::i32_const(i32::from(
                linker.indices.contains_key(&Task::ManagementThreadSnapshot),
            )),
            ValType::I32 if linker.arena_ptr_global == Some(index as u32) => {
                ConstExpr::i32_const(lower::arena::INITIAL_PTR)
            }
            ValType::I32 if linker.arena_cap_global == Some(index as u32) => {
                ConstExpr::i32_const(lower::arena::INITIAL_CAP)
            }
            ValType::I32 => ConstExpr::i32_const(0),
            ValType::I64 => ConstExpr::i64_const(0),
            ValType::F32 => ConstExpr::f32_const(0.0.into()),
            ValType::F64 => ConstExpr::f64_const(0.0.into()),
            ValType::Ref(reference) => ConstExpr::ref_null(reference.heap_type),
            ValType::V128 => unreachable!("unsupported global type"),
        };
        globals.global(
            GlobalType {
                val_type: ty,
                mutable: !tracks_synchronizers,
                shared: false,
            },
            &value,
        );
    }
    let trace_on_throw = linker
        .trace_layout
        .map(|_| linker.indices[&Task::StackCapture(stack_trace::Capture::Ensure)]);
    let imported_references = std::mem::take(&mut linker.imported_references);
    let thread_tick_guard = linker.thread_globals.map(|globals| globals.tick_active);
    // Instrument direct archive imports only in diagnostic images. Count
    // inside Wasm so observation never introduces another host transition.
    let host_counters = std::env::var_os("UNJW_TRACE_HOST_CALLS").map(|_| {
        let mut counters = vec![None; targets.len()];
        for (i, definition) in definitions.iter().enumerate() {
            let Definition::Import(import) = definition else { continue };
            let global = imported_globals.len() as u32 + globals.len();
            globals.global(
                GlobalType { val_type: ValType::I64, mutable: true, shared: false },
                &ConstExpr::i64_const(0),
            );
            let name = format!("{}{i}/{}", archive_runtime::HOST_CALL_COUNTER, import.name());
            exports.export(&name, ExportKind::Global, global);
            counters[i] = Some(global);
        }
        counters
    });
    let emission = Emission {
        targets: &targets,
        host_counters: host_counters.as_deref(),
        globals: (!imported_globals.is_empty()).then_some(global_indices.as_slice()),
        imported_references: &imported_references,
        ticks: [
            future_tick.map(|tick| (tick, None)),
            thread_tick.map(|tick| (tick, thread_tick_guard)),
        ],
        thread_types,
        runnable_call: linker.classes.loaded(concurrent::Class::AsyncRun.name())
            .map(|_| types.intern([ValType::Ref(RefType::EQREF)], [])),
        supplier_call: linker.classes.loaded(concurrent::Class::AsyncSupply.name())
            .map(|_| types.intern([ValType::Ref(RefType::EQREF)], [ValType::Ref(RefType::EQREF)])),
        local_mirror_index,
        trace_on_throw,
        trace_on_suspend: linker
            .indices
            .get(&Task::Thread(scheduler::Operation::TraceSnapshot))
            .copied(),
    };
    let mut reflection_parameter_sources = [None; 2];
    let mut trace_frames = archive_runtime::stack_trace::Frames::new();
    let mut platform_frames = archive_runtime::stack_trace::PlatformFrames::new();
    let mut initialization = archive_runtime::stack_trace::InitializationFrames::default();
    let mut chains = BTreeMap::new();
    let mut handle_chains = BTreeMap::new();
    let mut invocation_chains = BTreeMap::new();
    let mut dependencies = (!deferred.is_empty()).then(Vec::new);
    #[cfg(test)]
    let mut profile_calls = size_profile::call_graph(linker.queue.len());
    let helpers = batches.function_count();
    let mut identity = super::identity::Layout::new(
        identity_layout, helpers + 2 * u32::from(string_layout.is_some()),
    );
    identity.strings = string_layout.map(|(string, bytes, chars)| super::compact_strings::Storage {
        string, bytes, chars, pack: helpers,
    });
    let array_mirror = |class| linker.indices[&Task::Mirror(class)];
    let array_allocator = |class| {
        linker
            .indices
            .get(&Task::AllocateLinkedArray(class))
            .copied()
    };
    let runtime_arrays = linker.dynamic_arrays.map(|layout| RuntimeArrayTypes {
        layout,
        mirror: &array_mirror,
        allocator: &array_allocator,
        transferred_type,
    });
    let type_tests = TypeTests::new(
        &linker.classes,
        linker
            .queue
            .iter()
            .enumerate()
            .filter_map(|(index, task)| match task {
                Task::Array(ArrayHelper::Test(expected)) => Some((*expected, index as u32)),
                _ => None,
            }),
    );
    for (index, definition) in definitions.into_iter().enumerate() {
        let optional = if let Definition::ReflectAdapter(adapter) = &definition {
            [adapter.target, adapter.initializer]
        } else {
            [None; 2]
        };
        let dynamic_initializer = matches!(&definition, Definition::InitializeMirror(_));
        let mut known = LinkDependencies::default();
        if dependencies.is_some() {
            let operation = match &definition {
                Definition::Reflection(_, operation, _) => Some(*operation),
                Definition::GenericDefault(_, reader) => Some(reader.operation()),
                _ => None,
            };
            if let Some(operation) = operation {
                linker.reflection.metadata_dependencies(operation, &mut known.direct);
            }
        }
        if dependencies.is_some()
            && linker.indices.contains_key(&Task::InitializeMirror)
            && let Definition::Virtual(_, call, ..) = &definition
            && let Some(targets) = linker.implementations.get(call)
        {
            for (&class, target) in targets {
                if let DispatchTarget::Method(target) = *target {
                    known.virtual_dispatch.push((class, target));
                }
            }
        }
        let (signature, mut body) = match definition {
            Definition::Import(import) => {
                let (params, result) = import.signature();
                let type_index = types.intern(params.iter().copied(), result.iter().copied());
                imports.import(
                    archive_runtime::MODULE,
                    &import.name_for_release(linker.classes.target_release()),
                    EntityType::Function(type_index),
                );
                if let Some(dependencies) = &mut dependencies {
                    dependencies.push(known);
                }
                continue;
            }
            Definition::VirtualImport(signature, module, name) => {
                let type_index = types.signature(&signature);
                imports.import(module, &name, EntityType::Function(type_index));
                if let Some(dependencies) = &mut dependencies {
                    dependencies.push(known);
                }
                continue;
            }
            Definition::System(stream, configure) => (
                Signature {
                    params: Vec::new(),
                    result: None,
                },
                standard::system(
                    stream,
                    configure,
                    linker.classes.target_release(),
                    linker.streams,
                    linker.streams_initialized,
                    linker.standard_input,
                ),
            ),
            Definition::Method(signature, body) => (signature, body),
            Definition::AgentMirror {
                local,
                signature,
                raw,
                name,
                parent,
                loader,
                loaded,
                record,
            } => {
                // Appends can become reachable after the class literal was lowered.
                let body = if let Some(&search) = linker.indices.get(&Task::AgentClassLookup) {
                    let mut code = vec![
                        W::Block(BlockType::Empty),
                        W::Call(loader),
                        W::Call(name),
                        W::Call(loaded),
                        W::BrOnNull(0),
                        W::Return,
                        W::End,
                        W::Block(BlockType::Empty),
                        W::Call(name),
                        W::I32Const(parent.into()),
                        W::Call(search),
                        W::BrOnNull(0),
                        W::LocalSet(0),
                        W::Call(loader),
                        W::Call(name),
                        W::LocalGet(0),
                        W::Call(record),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                    ];
                    code.extend(local);
                    code.extend([W::Call(raw), W::End]);
                    Body::new([PAYLOAD], code)
                } else {
                    Body::new([], vec![W::Call(raw), W::End])
                };
                (signature, body)
            }
            // Scratch buffers can survive a loop back edge only if the
            // scheduler cannot transfer control to another Java method.
            // The optimized region itself has no calls or suspension points.
            Definition::ScratchAvailable => {
                let code = if future_tick.is_some() {
                    vec![W::I32Const(0), W::End]
                } else if let Some(active) = thread_tick_guard {
                    vec![W::GlobalGet(active), W::I32Eqz, W::End]
                } else {
                    vec![W::I32Const(i32::from(thread_tick.is_none())), W::End]
                };
                (Signature { params: vec![], result: Some(Value::Int) }, Body::new([], code))
            }
            Definition::SingleThreadedScan => (
                Signature {
                    params: vec![],
                    result: Some(Value::Int),
                },
                Body::new(
                    [],
                    vec![W::I32Const(i32::from(!linker.thread_scheduling)), W::End],
                ),
            ),
            Definition::LiteralHash(id) => {
                let Task::Literal(units) = &linker.queue[id as usize] else {
                    unreachable!("literal hash requires a string constant")
                };
                literal_hash::direct(id, units, intern_string.is_some())
            }
            Definition::StringLiteral {
                chars,
                string,
                global,
                slot: Some((storage, arm)),
                data,
            } => {
                // Reachability is tracked per logical ldc even when the entire
                // group shares a single physical allocation / intern path.
                if let Some(dependencies) = &mut dependencies {
                    known.direct.extend(intern_string);
                    known.allocations.push(string);
                    dependencies.push(known);
                }
                #[cfg(test)]
                {
                    if let Some(calls) = &mut profile_calls {
                        calls[index].extend(intern_string);
                    }
                    if arm == 0 {
                        size_profile::batch(targets[index].index, &linker.queue[index]);
                    }
                }
                debug_assert_eq!(targets[index].arm, Some(arm));
                batches.push_literal(targets[index], data, || {
                    batches::LiteralPool::new(storage, global, chars, string, intern_string)
                });
                continue;
            }
            Definition::StringLiteral {
                chars,
                string,
                global,
                slot: None,
                data,
            } => (
                Signature {
                    params: vec![Value::Int],
                    result: Some(Value::Ref(string)),
                },
                standard::literal(chars, string, global, data, intern_string),
            ),
            Definition::Services(helper) => linker
                .service_catalogue
                .as_ref()
                .expect("service catalogue")
                .emit(helper),
            Definition::ServiceAccess(caller) => services::access(caller, &linker.classes),
            Definition::EnumCompare(signature, code, class, null, incompatible) => (
                signature,
                enums::compare(&linker.classes, code, class, null, incompatible),
            ),
            Definition::EnumLookup(signature, query) => (
                signature,
                linker
                    .enum_lookup
                    .as_ref()
                    .expect("enum lookup registered")
                    .emit(query, &linker),
            ),
            Definition::CopyConstantFailure {
                missing,
                throwable,
                string,
                function,
            } => super::constant_dynamic::copy_failure(
                &linker.classes,
                throwable,
                string,
                function,
                &missing,
            ),
            Definition::StackCapture(capture, throwable) => {
                capture.emit(throwable, linker.trace_layout)
            }
            Definition::MonitorAcquisitionDepth => {
                let mut code = Vec::new();
                if let Some(trace) = linker.trace_layout.filter(|_| linker.monitor_snapshots) {
                    trace.capture(&mut code);
                    code.extend([
                        W::RefCastNonNull(HeapType::Concrete(trace.array)),
                        W::ArrayLen,
                    ]);
                } else {
                    code.push(W::I32Const(-1));
                }
                code.push(W::End);
                (
                    Signature {
                        params: vec![],
                        result: Some(Value::Int),
                    },
                    Body::new([], code),
                )
            }
            Definition::ServletStart => {
                let (signature, mut body) = linker.servlet.as_ref().unwrap().emit(Phase::Start);
                if let Some((global, getter)) = linker.servlet_default_locale {
                    body.prepend([W::Call(getter), W::GlobalSet(global)]);
                }
                if let Some((main, current, callback)) = servlet_scheduler {
                    body.prepend([
                        W::Call(main),
                        W::GlobalSet(current),
                        W::I32Const(1),
                        W::GlobalSet(callback),
                    ]);
                }
                (signature, body)
            }
            Definition::ServletDispatch => linker.servlet.as_ref().unwrap().emit(Phase::Dispatch),
            Definition::CdiTypedReferences => linker.typed_references.body(),
            Definition::CdiAnnotatedTypes => annotated_types.body(),
            Definition::InjectionPoints => linker.points.body(),
            Definition::EventPoints => linker.event_points.body(),
            Definition::EventTypes => linker.event_types.body(),
            Definition::EventLiterals => linker.event_literals.body(),
            Definition::InstanceWildcards(equals) => linker.instance_types.wildcard_body(equals),
            Definition::CdiMatchingTypes => linker.matching_types.body(),
            Definition::InstanceLiterals => linker.instance_types.literal_body(),
            Definition::InstanceClasses => linker.instance_types.raw_body(),
            Definition::CdiAnnotationRoles(code) => {
                deployment::injection::kinds::body(&linker, code)?
            }
            Definition::ContextAccess => {
                // Assemble after discovery so descriptors linked before their
                // factories still address the same contextual storage.
                let mut code = std::mem::take(&mut linker.context_operations);
                code.extend([W::RefNull(NULL_REF), W::End]);
                (
                    Signature {
                        params: vec![Value::Int; 2],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    Body::new([PAYLOAD; 3], code),
                )
            }
            Definition::DestroyClient => {
                let mut code = vec![
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ];
                code.append(&mut linker.client_destruction);
                code.push(W::End);
                (
                    Signature {
                        params: vec![Value::Ref(OBJECT)],
                        result: None,
                    },
                    Body::new([PAYLOAD; 3], code),
                )
            }
            Definition::ReleaseRequestBean => deployment::injection::release_request(
                &linker.contextual_callbacks,
                linker.dependents.as_ref(),
            ),
            Definition::ReleaseDependents => linker.dependents.as_ref().unwrap().body(),
            Definition::ServletStop => linker.servlet.as_ref().unwrap().stop(
                close_sessions,
                &linker.servlet_singletons,
                linker.dependents.as_ref().map(|d| d.release),
            ),
            Definition::ServletAllow(allow) => allow.emit(&linker.classes),
            Definition::Start { main, status, exit } => {
                let entry = linker
                    .indices
                    .get(&Task::ScheduleMain(main))
                    .copied()
                    .unwrap_or(main);
                let mut code = vec![W::I32Const(0), W::GlobalSet(status), W::Call(entry)];
                #[cfg(feature = "swing")]
                let locals = if let Some(events) = linker.headless_events {
                    events.finish(0, &mut code);
                    vec![PAYLOAD]
                } else {
                    vec![]
                };
                #[cfg(not(feature = "swing"))]
                let locals = [];
                if let Some(&delete) = linker.indices.get(&Task::Import(Import::DeleteFilesOnExit))
                {
                    code.push(W::Call(delete));
                }
                code.extend([
                    W::GlobalGet(status),
                    W::If(BlockType::Empty),
                    W::GlobalGet(status),
                    W::Call(exit),
                    W::Unreachable,
                    W::End,
                    W::End,
                ]);
                (command::signature(), Body::new(locals, code))
            }
            Definition::BeginShutdown => {
                let mut code = Vec::new();
                if let Some(start) = linker
                    .indices
                    .get(&Task::Thread(scheduler::Operation::StartHooks))
                {
                    code.push(W::Call(*start));
                }
                code.push(W::End);
                (command::signature(), Body::new([], code))
            }
            Definition::GuestExit {
                globals,
                current,
                host_exit,
            } => {
                let drive = linker
                    .indices
                    .get(&Task::Thread(scheduler::Operation::Drive))
                    .copied();
                let delete = linker
                    .indices
                    .get(&Task::Import(Import::DeleteFilesOnExit))
                    .copied();
                shutdown::exit(globals, current, host_exit, drive, delete)
            }
            Definition::BundleConstructor(signature, body) => (signature, body),
            Definition::ClearBundleEntries(caller) => (
                Signature {
                    params: Vec::new(),
                    result: None,
                },
                linker.clear_bundle_body(caller),
            ),
            Definition::LinkedClassCount => (
                Signature {
                    params: Vec::new(),
                    result: Some(Value::Long),
                },
                Body::new(
                    [],
                    vec![W::I64Const(linker.classes.linked_class_count()), W::End],
                ),
            ),
            Definition::MapReservation(reservation) => reservation.emit(
                linker.thread_globals.map(|globals| globals.current).zip(thread_tick),
            ),
            Definition::MonitorContention(error) => {
                let signature = Signature {
                    params: vec![Value::Ref(OBJECT)],
                    result: None,
                };
                let mut code = if let Some(target) = linker
                    .indices
                    .get(&Task::Thread(scheduler::Operation::BlockOnMonitor))
                {
                    vec![W::LocalGet(0), W::Call(*target)]
                } else {
                    Vec::from(exceptions::throw_new(error))
                };
                code.push(W::End);
                (signature, Body::new([], code))
            }
            Definition::RegisterFinalizable(registration) => (
                Signature {
                    params: vec![Value::Ref(OBJECT)],
                    result: None,
                },
                registration.emit(
                    &linker.classes,
                    linker
                        .indices
                        .get(&Task::Thread(scheduler::Operation::StartFinalizer))
                        .copied(),
                ),
            ),
            Definition::ObjectClass(signature, code) => (signature, linker.object_class_body(code)),
            Definition::ObjectClone {
                signature,
                code,
                cloneable,
                array_clone,
                failure,
            } => (
                signature,
                linker
                    .classes
                    .clone_body(cloneable, array_clone, code, failure),
            ),
            Definition::ShallowSize => super::language::instrumentation::size::emit(
                &linker.classes,
                linker.allocated.iter().rev().copied(),
                linker
                    .indices
                    .get(&Task::Import(Import::DefinedObjectSize))
                    .copied(),
            ),
            Definition::ArrayClass(layout) => {
                let signature = layout.signature();
                (signature, layout.emit(linker.array_mirrors()))
            }
            Definition::SpecialAdapter => (
                Signature { params: vec![Value::Int], result: Some(Value::Int) },
                member_metadata.as_ref().map_or_else(
                    || Body::new([], vec![W::I32Const(0), W::End]),
                    reflection::metadata::Table::special_adapter,
                ),
            ),
            Definition::DirectHandleDispatch => {
                unreachable!("method handle dispatch finalized after reachability")
            }
            Definition::HandleConstruct => {
                // Resolve after reachability has settled. Merely invoking a
                // method handle must not root every reflective constructor.
                let code = match linker
                    .indices
                    .get(&Task::ReflectInvoke(OBJECT, Call::Construct))
                {
                    Some(&target) => vec![W::LocalGet(0), W::LocalGet(1), W::Call(target), W::End],
                    None => vec![W::Unreachable, W::End],
                };
                (
                    Signature {
                        params: vec![Value::Ref(OBJECT); 2],
                        result: Some(Value::Ref(OBJECT)),
                    },
                    Body::new([], code),
                )
            }
            Definition::ShouldInitializeMirror(signature) => {
                let mirror = linker
                    .classes
                    .loaded(Builtin::Class.name())
                    .expect("class mirror");
                let mut code = Vec::new();
                super::documents::field(mirror, reflection::CLASS_ID, 0, &mut code);
                code.push(W::LocalSet(1));
                for &class in linker.class_names.keys() {
                    if linker.classes.file(class).is_none() {
                        continue;
                    }
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(class as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    if let Some(&slot) = initialization_states.get(&class) {
                        code.extend([W::GlobalGet(slot), W::I32Const(INITIALIZED), W::I32Ne]);
                    } else {
                        // A class literal alone does not schedule an initializer.
                        code.push(W::I32Const(1));
                    }
                    code.extend([W::Return, W::End]);
                }
                code.extend([W::I32Const(0), W::End]);
                (signature, Body::new([ValType::I32], code))
            }
            Definition::InitializeMirror(signature) => (signature, linker.initialize_mirror_body()),
            Definition::SerializationLookup(_) => unreachable!("finalized serialization lookup"),
            Definition::ObjectGraphAllocate(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectGraphFactory(target, name) => Some((target, name, function)),
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _, _)| target);
                dispatch.emit(&targets)
            }
            Definition::ObjectGraphApply(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectGraphField(target, name) => Some((target, name, function)),
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _, _)| target);
                dispatch.emit(&targets)
            }
            Definition::ObjectGraphLinkedClasses(components) => {
                let targets: Vec<_> = linker
                    .object_graph_linked_classes()
                    .filter_map(|class| {
                        let name: Vec<_> =
                            linker.classes.binary_name(class).encode_utf16().collect();
                        let literal = *linker.literal_indices.get(name.as_slice())?;
                        let mirror = *linker.indices.get(&Task::Mirror(class))?;
                        Some((literal, mirror))
                    })
                    .collect();
                components.emit(&targets)
            }
            Definition::SerializationHook(kind, dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::SerializationHookTarget(operation, target) if operation == kind => {
                            Some((target, function))
                        }
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _)| target);
                dispatch.emit(&targets, &linker.serialized_clients)
            }
            Definition::ObjectGraphRecordDispatch(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectGraphRecord(target) => Some((target, function)),
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(id, _)| id);
                dispatch.emit(&targets)
            }
            Definition::ObjectOutputDispatch(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectOutputFactory(target) => {
                            let class = resource::serialization::Target::Linked(target);
                            Some((class.dispatch_id(&linker.classes), function))
                        }
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _)| target);
                dispatch.emit(&targets)
            }
            Definition::ObjectInputCallbackDispatch(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectInputCallback(target) => Some((target, function)),
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _)| target);
                dispatch.emit(&targets)
            }
            Definition::ObjectOutputDefaultDispatch(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectOutputDefaultFields(target) => Some((target, function)),
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(target, _)| target);
                dispatch.emit(&targets)
            }
            Definition::ObjectOutputDescriptorDispatch(dispatch) => {
                let mut targets: Vec<_> = linker
                    .indices
                    .iter()
                    .filter_map(|(task, &function)| match *task {
                        Task::ObjectOutputDescriptor(target) => {
                            Some((target.dispatch_id(&linker.classes), function))
                        }
                        _ => None,
                    })
                    .collect();
                targets.sort_unstable_by_key(|&(id, _)| id);
                dispatch.emit(&targets)
            }
            Definition::ResolveClass(..) => unreachable!("finalized class name lookup"),
            Definition::ClassAssignable => resource::class_type::assignability(
                &linker.classes,
                linker.indices.get(&Task::DefinedClassAssignable).copied(),
                linker
                    .indices
                    .get(&Task::Import(Import::RegisteredClassAssignable))
                    .copied(),
                assignability_table.expect("linked class relation table"),
            ),
            Definition::SealedSubtypeAllowed(signature, code, equals) => (
                signature,
                resource::sealed::subtype_table(code, &linker.sealed_subtype_names, equals),
            ),
            Definition::MemberClassNames(signature, refs) => (
                signature,
                resource::class_type::member_classes::names_table(refs, &linker.member_class_names),
            ),
            Definition::AnnotationMetadata(signature) => (
                signature,
                super::annotation::presence::metadata(
                    &linker.classes,
                    linker
                        .indices
                        .get(&Task::DynamicAnnotationMetadata)
                        .copied(),
                ),
            ),
            Definition::RepeatableAnnotations(signature) => (
                signature,
                linker
                    .annotation_instances
                    .unwrap_repeatable(&linker.classes),
            ),
            Definition::DeclarationAnnotations(signature, source) => (
                signature,
                linker.declaration_annotations.as_ref().unwrap().emit(
                    source,
                    &linker.classes,
                    linker
                        .indices
                        .get(&Task::DeclarationAnnotations(
                            annotation_declarations::Source::Class,
                        ))
                        .copied(),
                ),
            ),
            Definition::GenericDefault(signature, reader) => {
                let metadata = member_metadata.as_ref().expect("linked member metadata");
                (signature, reader.emit(metadata, linker.reflection.members.len()))
            }
            Definition::GenericQuery(signature, query) => {
                (signature, linker.generic_queries.emit(query))
            }
            Definition::Proxy(signature, method, layout, code) => {
                (signature, layout.emit(method, &linker.proxies, code))
            }
            Definition::EnclosingExecutable(query) => (
                query.signature(),
                query.emit(
                    &linker.classes,
                    &linker.generic_queries,
                    linker
                        .indices
                        .get(&Task::DefinedEnclosingExecutable(query.kind))
                        .copied(),
                ),
            ),
            Definition::DefinedEnclosingExecutable(query) => {
                let table = enclosing_tables[&query.kind];
                (query.signature(), query.emit(table))
            }
            Definition::ClassPackage(signature) => {
                let mut code = Vec::new();
                let mirror = linker.classes.loaded(Builtin::Class.name()).unwrap();
                if linker.classes.shared_builtin_state()
                    && linker.classes.target_release() >= 9
                    && let Some(&defined) = linker.indices.get(&Task::DefinedClassPackage)
                {
                    super::documents::field(mirror, dynamic_class::MIRROR_KIND, 0, &mut code);
                    code.extend([
                        W::I32Const(dynamic_class::PROXY_CLASS_KIND),
                        W::I32And,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(defined),
                        W::Return,
                        W::End,
                    ]);
                }
                super::documents::field(mirror, reflection::CLASS_ID, 0, &mut code);
                code.push(W::LocalSet(1));
                for (&class, &package) in &linker.class_packages {
                    if let Some(package) = package {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(class as i32),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                            W::Call(package),
                            W::Return,
                            W::End,
                        ]);
                    }
                }
                if let Some(&defined) = linker.indices.get(&Task::DefinedClassPackage) {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(crate::wasm::dynamic_class::CLASS_ID_BASE),
                        W::I32GeS,
                        W::LocalGet(1),
                        W::I32Const(i32::MAX),
                        W::I32Ne,
                        W::I32And,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(defined),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([W::RefNull(NULL_REF), W::End]);
                (signature, Body::new([ValType::I32], code))
            }
            Definition::Package {
                class,
                global,
                loader,
                fields,
                preparation: mut code,
                validation,
            } => {
                let register = linker.indices.get(&Task::RegisterLoaderPackage).copied();
                if let Some(register) = register {
                    code.extend([W::GlobalGet(global), W::RefIsNull, W::If(BlockType::Empty)]);
                    code.push(if loader == 0 {
                        W::RefNull(NULL_REF)
                    } else {
                        W::Call(linker.indices[&Task::Loader(loader)])
                    });
                    code.extend(fields);
                    code.extend([
                        W::StructNew(class),
                        W::Call(register),
                        W::GlobalSet(global),
                        W::End,
                    ]);
                    // The loader map can already contain a package introduced
                    // by an agent before any archive class in it was loaded.
                    code.extend(validation);
                    code.extend([W::GlobalGet(global), W::End]);
                } else {
                    code.extend(validation);
                    code.extend(resource::singleton(class, global, fields).into_instructions());
                }
                (
                    Signature {
                        params: Vec::new(),
                        result: Some(Value::Ref(class)),
                    },
                    Body::new([], code),
                )
            }
            Definition::VerifyReflectClass => {
                let mut code = Vec::new();
                if let Some(&prepare) = linker.indices.get(&Task::CheckClassPreparation) {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(dynamic_class::CLASS_ID_BASE),
                        W::I32GeS,
                        W::LocalGet(0),
                        W::I32Const(i32::MAX),
                        W::I32Ne,
                        W::I32And,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(prepare),
                        W::End,
                    ]);
                }
                for &class in &linker.deferred_archive_verification {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(class as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::Call(linker.indices[&Task::ArchiveClassId(class)]),
                        W::Call(linker.indices[&Task::CheckClassPreparation]),
                        W::Return,
                        W::End,
                    ]);
                }
                let failures: BTreeMap<_, _> = linker.verification_failures.iter().collect();
                for (&class, &failure) in failures {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(class as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(failure.throw());
                    code.push(W::End);
                }
                code.push(W::End);
                (
                    Signature {
                        params: vec![Value::Int],
                        result: None,
                    },
                    Body::new([], code),
                )
            }
            Definition::Reflection(signature, operation, mut code) => {
                let parameter_query = match operation {
                    Operation::Parameters => Some(0),
                    Operation::ParameterAnnotations => Some(1),
                    _ => None,
                };
                let source = parameter_query.map(|slot| {
                    // Methods and constructors use the same Executable metadata.
                    *reflection_parameter_sources[slot].get_or_insert(index as u32)
                });
                let body = if let Some(target) = source.filter(|&target| target != index as u32) {
                    code.extend([W::LocalGet(0), W::Call(target), W::End]);
                    Body::new([], code)
                } else {
                    linker.reflection.emit(
                        operation,
                        &linker.classes,
                        code,
                        match operation {
                            Operation::Lookup {
                                kind: MemberKind::Constructor,
                                public,
                            } => linker
                                .indices
                                .get(&Task::LookupDefinedConstructor(public))
                                .copied(),
                            Operation::Lookup {
                                kind: MemberKind::Method,
                                public,
                            } => linker
                                .indices
                                .get(&Task::QueryDefinedMethods(true, public))
                                .copied(),
                            Operation::Enumerate {
                                kind: MemberKind::Method,
                                public: true,
                            } => linker
                                .indices
                                .get(&Task::QueryDefinedMethods(false, true))
                                .copied(),
                            Operation::Enumerate {
                                kind: kind @ (MemberKind::Constructor | MemberKind::Method),
                                public,
                            } => linker
                                .indices
                                .get(&Task::EnumerateDefinedMembers(kind, public))
                                .copied(),
                            Operation::DeclaredPublicMethods => linker
                                .indices
                                .get(&Task::EnumerateDefinedMembers(MemberKind::Method, true))
                                .copied(),
                            Operation::Lookup {
                                kind: MemberKind::Field,
                                public,
                            } => linker
                                .indices
                                .get(&Task::QueryDefinedFields(true, public))
                                .copied(),
                            Operation::Enumerate {
                                kind: MemberKind::Field,
                                public: true,
                            } => linker
                                .indices
                                .get(&Task::QueryDefinedFields(false, true))
                                .copied(),
                            Operation::Enumerate {
                                kind: MemberKind::Field,
                                public: false,
                            } => linker
                                .indices
                                .get(&Task::EnumerateDefinedFields(false))
                                .copied(),
                            Operation::DeclaredPublicFields => linker
                                .indices
                                .get(&Task::EnumerateDefinedFields(true))
                                .copied(),
                            Operation::Parameters => {
                                linker.indices.get(&Task::ReadDefinedParameters).copied()
                            }
                            Operation::PermittedSubclasses => linker
                                .indices
                                .get(&Task::DefinedPermittedSubclasses)
                                .copied(),
                            Operation::RecordComponents => linker
                                .indices
                                .get(&Task::Import(Import::ReadDefinedClassMetadata))
                                .copied(),
                            _ => None,
                        },
                        (linker.runtime_class_definition || linker.classes.shared_builtin_state())
                            .then(|| {
                                linker
                                    .indices
                                    .get(&Task::Array(ArrayHelper::Clone))
                                    .copied()
                            })
                            .flatten(),
                        reflection::class_lookup::Query::for_operation(operation)
                            .and_then(|query| class_lookup_tables.get(&query))
                            .copied(),
                        member_metadata.as_ref(),
                        (linker.runtime_class_definition
                            || !linker.verification_failures.is_empty())
                        .then(|| linker.indices.get(&Task::VerifyReflectClass).copied())
                        .flatten(),
                        linker.indices.get(&Task::ReflectMissingExecutable).copied(),
                    )
                };
                (signature, body)
            }
            Definition::ReflectionClassIndex(signature, mirror, read) => (
                signature,
                shared_mirrors::archive_index(&linker.classes, mirror, read),
            ),
            Definition::ReflectInvoke(signature, caller, call, exceptions, route) => {
                (
                    signature,
                    reflection::dispatcher(
                        call,
                        linker.classes.target_release(),
                        caller,
                        &linker.reflection,
                        &reflection_permissions[&caller],
                        route,
                        exceptions,
                        linker
                            .indices
                            .get(&Task::ReflectHelper(
                                reflection::InvokeHelper::NullReceiver { accessible: false },
                            ))
                            .copied(),
                        match call.kind() {
                            Some(MemberKind::Field) | None => linker
                                .indices
                                .get(&Task::AccessDefinedField(caller, call))
                                .map(|&function| reflection::DefinedMemberCall {
                                    function,
                                    access: None,
                                }),
                            Some(kind) => linker.indices.get(&Task::InvokeDefinedMember(kind)).map(
                                |&function| reflection::DefinedMemberCall {
                                    function,
                                    access: Some((
                                        linker.indices
                                            [&Task::Mirror(linker.classes.defining_class(caller))],
                                        linker.indices
                                            [&Task::CheckReflectiveExecutableAccess(kind)],
                                    )),
                                },
                            ),
                        },
                        (matches!(call, Call::Invoke | Call::Construct)
                            && linker.classes.shared_builtin_state())
                        .then(|| {
                            let kind = call.kind().unwrap();
                            let resolve = if call == Call::Construct {
                                Import::ResolveConstructorInvocation
                            } else {
                                Import::ResolveMethodInvocation
                            };
                            reflection::CrossImageInvocation {
                                caller: linker.indices
                                    [&Task::Mirror(linker.classes.defining_class(caller))],
                                check: linker.indices[&Task::CheckReflectiveExecutableAccess(kind)],
                                origin: linker.indices[&Task::LinkedMethodOrigin],
                                resolve: linker.indices[&Task::Import(resolve)],
                                builtin: linker.indices
                                    [&Task::Import(Import::InvokeLinkedBuiltinMethod)],
                                release: linker.classes.target_release(),
                                invoke: linker.indices[&Task::InvokeDefinedMember(kind)],
                                unsupported: linker
                                    .classes
                                    .loaded(Builtin::UnsupportedOperationException.name())
                                    .expect("linked unsupported exception"),
                            }
                        }),
                        (call.kind() == Some(MemberKind::Field)
                            && linker.classes.shared_builtin_state())
                        .then(|| reflection::CrossImageField {
                            origin: linker.indices[&Task::LinkedMethodOrigin],
                            resolve: linker.indices[&Task::Import(Import::ResolveFieldStorage)],
                            builtin: linker.indices[&Task::AccessLinkedBuiltinField(caller, call)],
                            unsupported: linker
                                .classes
                                .loaded(Builtin::UnsupportedOperationException.name())
                                .expect("linked unsupported exception"),
                        }),
                        call.kind()
                            .filter(|_| {
                                matches!(call, Call::Invoke | Call::Construct)
                                    && linker.classes.shared_builtin_state()
                            })
                            .map(|kind| reflection::ProxyInvocation {
                                caller: linker.indices
                                    [&Task::Mirror(linker.classes.defining_class(caller))],
                                check: linker.indices[&Task::CheckReflectiveExecutableAccess(kind)],
                                function: linker.indices[&Task::Import(Import::CallProxyMethod)],
                            }),
                    ),
                )
            }
            Definition::FieldUpdaterAccess(signature, caller) => (
                signature,
                reflection::updater_policy(&linker.reflection, &reflection_permissions[&caller]),
            ),
            Definition::ReflectRoute(signature, call) => (
                signature,
                reflection_routes
                    .remove(&call)
                    .expect("linked reflection route"),
            ),
            Definition::ReflectOverride(signature, caller, mode, null, inaccessible, message) => {
                let defined_field = linker
                    .indices
                    .get(&Task::OverrideDefinedMemberAccess)
                    .map(|&check| (linker.indices[&Task::Mirror(caller)], check));
                let linked_members = (linker.classes.target_release() >= 9
                    && linker.classes.shared_builtin_state())
                .then(|| {
                    (
                        linker.indices[&Task::Mirror(linker.classes.defining_class(caller))],
                        [
                            MemberKind::Field,
                            MemberKind::Method,
                            MemberKind::Constructor,
                        ]
                        .map(|kind| linker.indices[&Task::OverrideReflectiveMember(kind)]),
                    )
                });
                (
                    signature,
                    linker.reflection.set_accessible(
                        &linker.classes,
                        caller,
                        mode,
                        null,
                        inaccessible,
                        message,
                        defined_field,
                        linked_members,
                    ),
                )
            }
            Definition::ReflectAdapter(adapter) => (adapter.signature, adapter.body),
            Definition::Initializer {
                class,
                packages,
                state,
                prerequisites,
                body,
                failure,
                ..
            } => {
                // A dependency needed by verification is resolved before the
                // class starts initialization, without marking it erroneous.
                let body = if let Some(&failure) = linker.verification_failures.get(&class) {
                    failure.body()
                } else {
                    let mut body =
                        linker.initializer(class, state, prerequisites, body, failure)?;
                    if linker.agent_classes.is_some() && linker.classes.file(class).is_some() {
                        if linker.indices.contains_key(&Task::AgentClassLookup)
                            && let Some(loads) = linker.agent_verification_loads.get(&class)
                        {
                            body.prepend(loads.iter().flat_map(|&read| [W::Call(read), W::Drop]));
                        }
                        body.prepend([W::Call(linker.indices[&Task::Mirror(class)]), W::Drop]);
                    }
                    if !packages.is_empty() {
                        body.prepend(packages.into_iter().flat_map(|f| [W::Call(f), W::Drop]));
                    }
                    if let Some(identity) = linker.classes.defined_identity(class) {
                        body.prepend([
                            W::I32Const(identity.id),
                            W::Call(linker.indices[&Task::CheckClassPreparation]),
                        ]);
                    } else if linker.deferred_archive_verification.contains(&class) {
                        body.prepend([
                            W::Call(linker.indices[&Task::ArchiveClassId(class)]),
                            W::Call(linker.indices[&Task::CheckClassPreparation]),
                        ]);
                    }
                    body
                };
                (
                    Signature {
                        params: Vec::new(),
                        result: None,
                    },
                    body,
                )
            }
            Definition::Virtual(
                signature,
                call,
                null_pointer,
                incompatible,
                open,
                builtin,
                synthetic,
            ) => {
                let body = linker.virtual_body(
                    &signature,
                    &call,
                    resolved_interfaces.get(&index).copied(),
                    null_pointer,
                    incompatible,
                    open,
                    builtin,
                    synthetic,
                    &summaries,
                );
                (signature, body)
            }
            Definition::Array(operation, exception) => (
                operation.signature(),
                operation.emit(&linker.classes, exception, runtime_arrays, &type_tests)?,
            ),
            Definition::ArrayCopy(copy) => (
                ArrayCopy::signature(),
                copy.emit(&linker.classes, runtime_arrays, &type_tests),
            ),
        };
        if let Task::Initialize(class) = linker.queue[index] {
            // Static field reachability is complete here. Only initialize
            // literal fields whose storage the linker actually allocated.
            body.prepend(linker.initialize_literals(class));
        }
        if let Task::Mirror(class) | Task::Initialize(class) = linker.queue[index]
            && let Some(Some(package)) = linker.package_registrations.get(&class)
        {
            body.prepend([W::Call(*package), W::Drop]);
        }
        if let Task::Mirror(class) | Task::Initialize(class) = linker.queue[index]
            && let Some(register) = linker.package_name_registration(class)
        {
            body.prepend([W::Call(linker.indices[&register])]);
        }
        if let Task::Mirror(class) | Task::Initialize(class) = linker.queue[index] {
            body.prepend(linker.classes.hierarchy_checks(class).iter().map(|&(owner, target)| {
                W::Call(linker.indices[&Task::ModuleLinkage(owner, 0, target, Some(owner))])
            }));
        }
        debug_assert!(
            !targets[index].empty_initializer
                || body.linkage_instructions().all(|op| match *op {
                    W::End => true,
                    W::Call(target) => targets[target as usize].empty_initializer,
                    _ => false,
                })
        );
        #[cfg(test)]
        if let Some(calls) = &mut profile_calls {
            calls[index].extend(body.linkage_instructions().filter_map(|op| match op {
                W::Call(target) => Some(*target),
                _ => None,
            }));
        }
        for instruction in body.linkage_instructions() {
            if let W::I64Const(key) = *instruction {
                linker.resources.reference_index(key);
            }
            if let W::RefFunc(function) = *instruction {
                function_references.insert(targets[function as usize].direct());
            }
            if dependencies.is_some() {
                match *instruction {
                    // Register synthetic methods for calls that may arrive from
                    // another image, without making those bodies required here.
                    W::RefFunc(target)
                        if matches!(
                            linker.queue[target as usize],
                            Task::DispatchEntry(_, DispatchEntryKind::LambdaInherited, _)
                                | Task::LambdaInvoke(..)
                                | Task::ProxyInvoke(..),
                        ) => {}
                    W::Call(target) | W::RefFunc(target)
                        if !dynamic_initializer
                            && !optional.contains(&Some(target))
                            && !known
                                .virtual_dispatch
                                .iter()
                                .any(|&(_, candidate)| candidate == target) =>
                    {
                        known.direct.push(target)
                    }
                    W::StructNew(class) | W::StructNewDefault(class) => {
                        known.allocations.push(class)
                    }
                    _ => {}
                }
            }
        }
        if let Some(dependencies) = &mut dependencies {
            dependencies.push(known);
        }
        // Logical edges remain attached to the original call even when its
        // physical dispatcher is shared with another signature-equivalent call.
        if !batches.emits(index) {
            continue;
        }
        let target = targets[index];
        if target.arm.is_some() {
            #[cfg(test)]
            if target.arm == Some(0) {
                size_profile::batch(target.index, &linker.queue[index]);
            }
            batches.push(target, signature, body);
            continue;
        }
        functions.function(types.signature(&signature));
        let method_emission = if matches!(
            linker.queue[index],
            Task::SharedArrayMirrorId | Task::Array(ArrayHelper::NewByClass)
        ) {
            Emission {
                local_mirror_index: None,
                ..emission
            }
        } else {
            emission
        };
        let (body, frame) = body.emit(method_emission, &mut identity);
        if let Some(mut frame) = frame {
            if linker.classes.loaded("java/lang/StackWalker").is_none() {
                for (_, marker) in &mut frame.lines {
                    if *marker < -2 {
                        *marker = frame.sites[(-3 - *marker) as usize].0;
                    }
                }
                frame.lines.dedup_by_key(|x| x.1);
                frame.sites = Vec::new();
                frame.descriptor.clear();
            }
            trace_frames.insert(target.direct(), frame);
        } else if trace_on_throw.is_some() {
            if let Task::LazyVariableAccess(ref path, ..) = linker.queue[index] {
                let slot = initialization.chains.len();
                initialization.chains.push(path.frames());
                initialization.accessors.insert(target.direct(), slot);
            }
            let access = match linker.queue[index] {
                Task::ReflectHelper(reflection::InvokeHelper::TargetException) => {
                    initialization.target_exception = Some(target.direct());
                    None
                }
                Task::ReflectHelper(helper) => {
                    if let Some(frames) = helper.failure_frames(linker.classes.target_release()) {
                        let slot = initialization.chains.len();
                        initialization.chains.push(frames);
                        initialization.failures.insert(target.direct(), slot);
                    }
                    None
                }
                Task::Initialize(_) => {
                    initialization.initializers.insert(target.direct());
                    None
                }
                Task::Method(ref method)
                    if method.class == "unjw/internal/RmiLocalRef"
                        && method.name == "dispatchSkeleton" =>
                {
                    initialization.remote_calls.insert(target.direct());
                    None
                }
                Task::ReflectInvoke(caller, Call::Invoke)
                    if linker.classes.builtin(caller)
                        == Some(super::language::management::rmi::builtin(
                            super::language::management::rmi::Class::LocalRef,
                        )) =>
                {
                    initialization.remote_calls.insert(target.direct());
                    None
                }
                Task::ReflectInvoke(caller, call)
                    if call != Call::CanAccess && linker.classes.builtin(caller).is_none() =>
                {
                    Some((call, false))
                }
                Task::ClassNewInstance(..) => Some((Call::Construct, true)),
                _ => None,
            };
            if let Some((call, class_new)) = access {
                let slot = *chains.entry((call, class_new)).or_insert_with(|| {
                    let slot = initialization.chains.len();
                    initialization.chains.push(
                        call.initialization_frames(linker.classes.target_release(), class_new),
                    );
                    slot
                });
                // Shared adapters also serve method handles. Attach reflection
                // frames to the application entry points only.
                if matches!(call, Call::Invoke | Call::Construct) {
                    let slots = invocation_chains
                        .entry((call, class_new))
                        .or_insert_with(|| {
                            let mut chain = |wrapping| {
                                let slot = initialization.chains.len();
                                initialization.chains.push(call.invocation_frames(
                                    linker.classes.target_release(),
                                    class_new,
                                    wrapping,
                                ));
                                slot
                            };
                            (chain(false), chain(true))
                        });
                    initialization.invocations.insert(target.direct(), *slots);
                }
                let callers = if class_new {
                    &mut initialization.class_new
                } else {
                    &mut initialization.accessors
                };
                callers.insert(target.direct(), slot);
            }
            // Constant-pool handles call their adapters directly. Lookup handles
            // reuse reflection functions, so qualify those by the calling dispatcher.
            let handle = match linker.queue[index] {
                Task::DirectHandleAdapter(id) => match linker.handle_adapters[id].reference_kind {
                    2 | 4 => Some((MemberKind::Field, None)),
                    6 => Some((MemberKind::Method, None)),
                    8 => Some((MemberKind::Constructor, None)),
                    _ => None,
                },
                Task::ReflectInvoke(OBJECT, call) => call.kind().and_then(|kind| {
                    let dispatch = if kind == MemberKind::Constructor {
                        Task::HandleConstruct
                    } else {
                        Task::HandleDispatch
                    };
                    linker
                        .indices
                        .get(&dispatch)
                        .map(|&id| (kind, Some(targets[id as usize].direct())))
                }),
                _ => None,
            };
            if let Some((kind, dispatcher)) = handle {
                let slot = *handle_chains.entry(kind).or_insert_with(|| {
                    let slot = initialization.chains.len();
                    initialization.chains.push(
                        super::language::method_handle::initialization::frames(
                            kind,
                            linker.classes.target_release(),
                        ),
                    );
                    slot
                });
                if let Some(dispatcher) = dispatcher {
                    initialization
                        .handles
                        .insert(target.direct(), (dispatcher, slot));
                } else {
                    initialization.accessors.insert(target.direct(), slot);
                }
            }
            let explicit = match &linker.queue[index] {
                Task::ForName(_)
                | Task::ForNameLiteral(..)
                | Task::ForNameAbsent(_)
                | Task::ReflectForName(_) => Some(false),
                Task::ForNameWithoutInitialization { public_call: true } => Some(true),
                Task::Method(method) if resource::lookup::is_caller_for_name(method) => Some(false),
                Task::Method(method)
                    if method.class == Builtin::Class.name()
                        && method.name == "forName"
                        && method.descriptor == resource::lookup::LOADER_DESCRIPTOR =>
                {
                    Some(true)
                }
                _ => None,
            };
            let release = linker.classes.target_release();
            let frames = if let Some(explicit) = explicit {
                resource::lookup::lookup_frames(release, explicit)
            } else {
                match &linker.queue[index] {
                    Task::ProxyInvoke(class, _, method) => {
                        // Generated forwarding methods have no classfile line table.
                        let name = linker.classes.name(*class).replace('/', ".");
                        let module = name
                            .starts_with("jdk.proxy1.$Proxy")
                            .then(|| "jdk.proxy1".into());
                        vec![archive_runtime::stack_trace::PlatformFrame {
                            loader: (release >= 9
                                && !linker.classes.separate_application_loader()
                                && linker.servlet.is_none())
                            .then(|| "app".into()),
                            class: name,
                            method: method.name.clone(),
                            file: None,
                            module,
                            version: None,
                            line: -1,
                        }]
                    }
                    Task::ReflectHelper(helper) => helper.conversion_frames(release),
                    Task::ResolvedAccessError => vec![resource::lookup::platform_frame(
                        release,
                        "jdk.internal.misc.Unsafe",
                        "throwIllegalAccessError",
                        Some("Unsafe.java".into()),
                        if release == 21 { 3463 } else { 3479 },
                    )],
                    Task::BootPhase(launch, phase) => phase.frames(*launch, &mut linker.classes),
                    Task::LookupInitialization(step) => step.frames(release),
                    Task::DecimalOverflow { boundary } => {
                        // The 19-digit range check is a separate Java helper.
                        let line = match release {
                            8 => 3132,
                            11 => 3574,
                            21 => 3650,
                            25 => 3616,
                            _ => -1,
                        };
                        let frame = |class, name, delta| {
                            resource::lookup::platform_frame(
                                release,
                                class,
                                name,
                                (line != -1).then(|| "BigDecimal.java".to_owned()),
                                if line == -1 { -1 } else { line + delta },
                            )
                        };
                        let mut frames = Vec::new();
                        if *boundary {
                            frames.push(frame("java.math.BigDecimal$LongOverflow", "check", 20));
                        }
                        frames.push(frame(
                            "java.math.BigDecimal",
                            "longValueExact",
                            if *boundary { 5 } else { 0 },
                        ));
                        frames
                    }
                    Task::ArchiveClassMissingDependency(_, depth, scope) => {
                        let mut frames =
                            command::boot::definition_frames(&mut linker.classes, *depth, *scope);
                        // The caller supplies the public ClassLoader.loadClass frame.
                        frames.pop();
                        frames
                    }
                    Task::LoaderStep(step) => {
                        use resource::delegation::Step;
                        let mut frames = Vec::new();
                        if matches!(
                            step,
                            Step::NotFound(resource::APPLICATION)
                                | Step::Absent(resource::APPLICATION)
                        ) && linker.classes.separate_application_loader()
                        {
                            frames = command::boot::loader_frames(&mut linker.classes)
                                .unwrap_or_default();
                        }
                        frames.extend(step.frames(release));
                        frames
                    }
                    Task::Method(method)
                        if method.class == Builtin::Thread.name()
                            && matches!(method.name.as_str(), "dumpStack" | "getStackTrace") =>
                    {
                        let line = match (release, method.name.as_str()) {
                            (25, "dumpStack") => 2018,
                            (25, _) => 2193,
                            (21, "dumpStack") => 2209,
                            (21, _) => 2450,
                            _ => -1,
                        };
                        vec![resource::lookup::platform_frame(
                            release,
                            "java.lang.Thread",
                            &method.name,
                            (line > 0).then(|| "Thread.java".into()),
                            line,
                        )]
                    }
                    Task::Method(method) => resource::delegation::method_frame(method, release)
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                }
            };
            if !frames.is_empty() {
                platform_frames.insert(target.direct(), frames);
            }
        }
        #[cfg(test)]
        size_profile::record(
            &linker.queue[index],
            body.byte_len(),
            trace_frames.contains_key(&target.direct()),
        );
        code.function(&body);
    }
    #[cfg(test)]
    if let Some(calls) = profile_calls {
        size_profile::lookup_paths(
            &entry_points,
            &linker.queue,
            &linker.reflection.members,
            &calls,
            discovery,
        );
    }
    if let Some(dependencies) = dependencies {
        required_linkage(&entry_points, &dependencies, deferred)?;
    }
    batches.emit(
        emission,
        &mut identity,
        &mut types,
        &mut functions,
        &mut code,
    );
    identity.emit(
        &linker.classes,
        &mut types,
        &mut functions,
        &mut code,
    );
    if let Some((_, bytes, chars)) = string_layout {
        for (name, index) in [(archive_runtime::STRING_BYTES, bytes), (archive_runtime::STRING_CHARS, chars)] {
            let heap_type = HeapType::Concrete(index);
            let global = imported_globals.len() as u32 + globals.len();
            globals.global(
                GlobalType {
                    val_type: ValType::Ref(RefType { nullable: true, heap_type }),
                    mutable: false,
                    shared: false,
                },
                &ConstExpr::ref_null(heap_type),
            );
            exports.export(name, ExportKind::Global, global);
        }
    }
    for (export, root) in entry_points {
        exports.export(export, ExportKind::Func, targets[root as usize].direct());
    }
    for (&index, name) in &linker.archive_globals {
        exports.export(name, ExportKind::Global, global_indices[index as usize]);
    }
    if let Some(index) = linker.proxy_namespace {
        exports.export(
            dynamic_class::PROXY_NAMESPACE,
            ExportKind::Global,
            global_indices[index as usize],
        );
    }
    // Tags and globals added below do not shift function indices in diagnostics.
    let imported_functions = imports.len();
    if linker.uses_exceptions {
        let index = types.intern([PAYLOAD], []);
        let tag = TagType {
            kind: TagKind::Exception,
            func_type_idx: index,
        };
        if linker.classes.has_defined_types() || linker.classes.portable_builtins() {
            use crate::wasm::dynamic_class::{EXCEPTION_TAG, STATE_MODULE};
            imports.import(STATE_MODULE, EXCEPTION_TAG, EntityType::Tag(tag));
        } else {
            tags.tag(tag);
        }
    }
    if let Some(base) = thread_types {
        let pause = TagType {
            kind: TagKind::Exception,
            func_type_idx: base,
        };
        // A continuation started in a dynamically linked image may be
        // resumed by the archive's scheduler. Tag identity must match.
        if linker.classes.shared_builtin_state() {
            debug_assert!(linker.uses_exceptions);
            imports.import(
                dynamic_class::STATE_MODULE,
                dynamic_class::THREAD_PAUSE_TAG,
                EntityType::Tag(pause),
            );
        } else {
            tags.tag(pause);
        }
    }
    let mut module = Module::new();
    if let Some(data) = linker
        .regex_candidates
        .encode(linker.classes.target_release())
    {
        module.section(&CustomSection {
            name: archive_runtime::regex::dfa::SECTION.into(),
            data: data.into(),
        });
    }
    // The provider is fixed at conversion, even when no API call survives
    // reachability analysis. Never embed an export destination in the image.
    if linker.classes.bundled_opentelemetry() {
        module.section(&CustomSection {
            name: crate::wasm::BUNDLED_OTEL_MARKER.into(),
            data: std::borrow::Cow::Borrowed(&[]),
        });
    }
    if linker.classes.stripped_assertions {
        module.section(&CustomSection {
            name: archive_runtime::STRIPPED_ASSERTIONS_SECTION.into(),
            data: std::borrow::Cow::Borrowed(&[]),
        });
    }
    for &(name, data) in sections {
        module.section(&CustomSection {
            name: name.into(),
            data: data.into(),
        });
    }
    if linker
        .indices
        .contains_key(&Task::Import(Import::RegisterArchiveClass))
    {
        linker.classes.pack_linkage(&mut linker.resources)?;
    }
    // Reflection can ask the host to check access to a built-in member
    // even when no code in the deployment defines new classes at runtime.
    // Dynamically compiled images use the application's original grants.
    if linker.owns_module_graph {
        use archive_runtime::module_access::{GRAPH_SECTION, Graph, ServiceUses};
        let needs = |import| {
            linker.runtime_class_definition || linker.indices.contains_key(&Task::Import(import))
        };
        // Publishing an archive receiver (e.g. an InheritableThreadLocal)
        // can link its override in a separate image even without defineClass.
        // Its symbolic references need the original exports and read edges.
        let callbacks = needs(Import::RegisterArchiveClass) && needs(Import::PublishSharedObject);
        let packages = callbacks
            || needs(Import::CheckModulePackageAccess)
            || needs(Import::CheckProxyModulePackage)
            || needs(Import::UpdateModule);
        let bindings = needs(Import::JavaCompilerResolveServices);
        let reads = callbacks || bindings || needs(Import::ReadProxyModule);
        let uses = bindings || needs(Import::ModuleCanUse)
            || needs(Import::ModuleUsesClass)
            || needs(Import::UpdateModule);
        if packages || reads || uses {
            let mut graph = Graph::default();
            if packages {
                graph.packages = linker.classes.module_access_catalogue();
            }
            if reads {
                graph.reads = linker.classes.module_readability();
            }
            if bindings {
                for module in linker.classes.archive_modules().values() {
                    graph.service_parents.insert(module.name.clone(), module.into());
                }
            }
            if uses {
                for name in linker.classes.boot_module_names() {
                    let descriptor = linker
                        .classes
                        .module_descriptor(name)
                        .expect("resolved module");
                    if descriptor.automatic || !descriptor.uses.is_empty() {
                        graph.uses.insert(
                            name.to_owned(),
                            ServiceUses {
                                automatic: descriptor.automatic,
                                services: descriptor
                                    .uses
                                    .iter()
                                    .map(|service| service.replace('/', "."))
                                    .collect(),
                            },
                        );
                    }
                }
            }
            module.section(&CustomSection {
                name: GRAPH_SECTION.into(),
                data: graph.encode()?.into(),
            });
        }
        if linker.runtime_class_definition && linker.classes.target_release() >= 21 {
            let grants = archive_runtime::module_access::Targets {
                all: false,
                unnamed: linker.classes.module_native_access(None),
                named: linker
                    .classes
                    .boot_module_names()
                    .filter(|&name| linker.classes.module_native_access(Some(name)))
                    .map(str::to_owned)
                    .collect(),
            };
            use archive_runtime::module_access::{NativeMode, NativePolicy};
            #[cfg(not(feature = "native-access"))]
            let mode = NativeMode::default();
            #[cfg(feature = "native-access")]
            let mode = match linker.classes.illegal_native_access() {
                "deny" => NativeMode::Deny,
                "allow" => NativeMode::Allow,
                _ => NativeMode::Warn,
            };
            module.section(&CustomSection {
                name: archive_runtime::module_access::NATIVE_SECTION.into(),
                data: serde_json::to_vec(&NativePolicy { grants, mode })?.into(),
            });
        }
    }
    if linker.runtime_class_definition && linker.resource_table.is_some() {
        linker.classes.pack_bindings(&mut linker.resources)?;
    }
    if let Some(data) = linker.resources.finish()? {
        module.section(&CustomSection {
            name: archive_runtime::resources::SECTION.into(),
            data: data.into(),
        });
    }
    if trace_on_throw.is_some() {
        let app_loader = linker.classes.target_release() >= 9
            && !linker.classes.separate_application_loader()
            && linker.servlet.is_none();
        let modules = linker.classes.archive_modules();
        if !modules.is_empty() {
            let traced = archive_runtime::stack_trace::traced_packages(&trace_frames);
            for descriptor in modules.values() {
                for package in &descriptor.packages {
                    if traced.contains(package.as_str()) {
                        initialization.packages.insert(
                            package.clone(),
                            (descriptor.name.clone(), descriptor.file.version.clone()),
                        );
                    }
                }
            }
        }
        let metadata = archive_runtime::stack_trace::encode(
            &trace_frames,
            app_loader.then_some("app"),
            &platform_frames,
            &initialization,
        )?;
        module.section(&CustomSection {
            name: archive_runtime::stack_trace::SECTION.into(),
            data: metadata.into(),
        });
    }
    if thread_types.is_some() {
        module.section(&CustomSection {
            name: crate::wasm::THREAD_SCHEDULER_MARKER.into(),
            data: (&[][..]).into(),
        });
    }
    module.section(&types.section);
    for (module, name, global) in imported_globals {
        imports.import(module, name, EntityType::Global(global));
    }
    if !imports.is_empty() {
        module.section(&imports);
    }
    module.section(&functions);
    let metadata_targets = metadata_functions.order();
    if !metadata_targets.is_empty() {
        let len = metadata_targets.len() as u64;
        let mut tables = TableSection::new();
        tables.table(TableType {
            element_type: RefType::FUNCREF,
            table64: false,
            minimum: len,
            maximum: Some(len),
            shared: false,
        });
        module.section(&tables);
    }
    if linker.uses_scratch_memory || linker.uses_arena_memory {
        let mut memories = MemorySection::new();
        if linker.uses_scratch_memory {
            memories.memory(MemoryType {
                minimum: 1,
                maximum: Some(lower::MAX_STAGE_PAGES),
                memory64: false,
                shared: false,
                page_size_log2: None,
            });
            exports.export("unjw.scratch", ExportKind::Memory, 0);
        } else {
            memories.memory(MemoryType {
                minimum: 0,
                maximum: Some(0),
                memory64: false,
                shared: false,
                page_size_log2: None,
            });
        }
        if linker.uses_arena_memory {
            memories.memory(MemoryType {
                minimum: 1,
                maximum: Some(lower::arena::MAX_ARENA_PAGES),
                memory64: false,
                shared: false,
                page_size_log2: None,
            });
        }
        module.section(&memories);
    }
    if !tags.is_empty() {
        module.section(&tags);
    }
    if !globals.is_empty() {
        module.section(&globals);
    }
    module.section(&exports);
    if !function_references.is_empty() || !metadata_targets.is_empty() {
        let mut elements = ElementSection::new();
        if !metadata_targets.is_empty() {
            elements.active(
                None,
                &ConstExpr::i32_const(0),
                Elements::Functions(metadata_targets.into()),
            );
        }
        if !function_references.is_empty() {
            elements.declared(Elements::Functions(
                function_references.into_iter().collect::<Vec<_>>().into(),
            ));
        }
        module.section(&elements);
    }
    let data = linker.data.finish();
    if !data.is_empty() {
        module.section(&DataCountSection { count: data.len() });
    }
    module.section(&code);
    if !data.is_empty() {
        module.section(&data);
    }
    let bytes = module.finish();
    let mut features = wasmparser::WasmFeatures::default();
    if thread_types.is_some() {
        features.insert(wasmparser::WasmFeatures::STACK_SWITCHING);
    }
    validation::module(
        &bytes,
        features,
        imported_functions,
        &targets,
        &linker.queue,
        &linker.classes,
    )?;
    if !linker.discovery_image && crate::wasm::split::enabled() {
        for (task, target) in linker.queue.iter().zip(&targets) {
            let class = match task {
                Task::Method(m) | Task::LiteralProxyClass(m) | Task::MonitorBody(m) => {
                    linker.classes.loaded(&m.class)
                }
                Task::Initialize(c) | Task::Mirror(c) => Some(*c),
                _ => None,
            };
            crate::wasm::split::function(
                target.index,
                class.and_then(|id| linker.classes.archive_unit(id)),
                matches!(task, Task::Literal(_)),
            );
        }
    }
    Ok((bytes, linker.classes.into_archive()))
}

#[derive(Clone, Copy)]
enum MethodMode {
    Ordinary,
    ScopedLookup,
    Array(lower::ArrayProof),
    Internal(lower::Reduction),
}

fn compile_method<R: Read + Seek>(
    linker: &mut Linker<R>,
    requested: &MethodRef,
    wrap: bool,
    mode: MethodMode,
) -> Result<Definition> {
    let context = || {
        format!(
            "{}{} in {}",
            requested.name, requested.descriptor, requested.class
        )
    };
    let class = linker.classes.load(&requested.class)?;
    if linker.classes.builtin(class).is_some() {
        let method = linker
            .classes
            .builtin_method(class, &requested.name, &requested.descriptor)
            .with_context(context)?;
        let mut signature = linker.signature(&requested.descriptor)?;
        let mut code = Vec::new();
        let access = method.access(linker.classes.target_release());
        if access & STATIC == 0 {
            signature.params.insert(0, Value::Ref(class));
            if requested.name != CONSTRUCTOR {
                code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NullPointerException),
                ));
                code.push(W::End);
            }
        }
        let backing = match &method {
            BuiltinMethod::Print(print) if print.locking() && linker.classes.target_release() == 21 => {
                Some(super::print_stream::PRINT_LOCK)
            }
            BuiltinMethod::Collections(method) => method.backing_monitor(),
            BuiltinMethod::Concurrent(method) => method.backing_monitor(),
            BuiltinMethod::FilteredOutput(method) => {
                method.backing_monitor(linker.classes.target_release())
            }
            _ => None,
        };
        if wrap
            && let BuiltinMethod::Concurrent(method) = &method
            && let Some(lock) = method.queue_guard()
        {
            let target = linker.request(Task::MonitorBody(requested.clone()));
            let body = lock.wrap(class, &signature, target, linker)?;
            return Ok(Definition::Method(signature, body));
        }
        // The pre-holder implementation uses a private lock. A failed
        // lookup releases the monitor and leaves the provider unset for retry.
        if wrap && linker.classes.target_release() < 17
            && requested.class == "java/nio/channels/spi/SelectorProvider"
            && requested.name == "provider"
        {
            let lock = linker.builtin_global("java/nio/channels/spi/SelectorProvider/lock", Value::Ref(OBJECT));
            let object = linker.builtin_instance(Builtin::Object);
            let acquire = vec![
                W::GlobalGet(lock), W::RefIsNull, W::If(BlockType::Empty),
                W::StructNewDefault(object), W::GlobalSet(lock), W::End, W::GlobalGet(lock),
            ];
            let target = linker.request(Task::MonitorBody(requested.clone()));
            let body = super::monitor::wrap(&signature, target, acquire, false, linker);
            return Ok(Definition::Method(signature, body));
        }
        let loader_name = match &method {
            BuiltinMethod::Loader(resource::LoaderMethod::LoadClassWithResolve | resource::LoaderMethod::LayerLoad) => Some(1),
            BuiltinMethod::Loader(resource::LoaderMethod::LoadModuleClass) => Some(2),
            _ => None,
        };
        if wrap && let Some(name) = loader_name {
            let target = linker.request(Task::MonitorBody(requested.clone()));
            let lock = resource::parallel::monitor(class, name, linker)?;
            let body = super::monitor::wrap(&signature, target, lock, false, linker);
            return Ok(Definition::Method(signature, body));
        }
        if wrap
            && (access & SYNCHRONIZED != 0
                || backing.is_some()
                || matches!(&method, BuiltinMethod::Loader(resource::LoaderMethod::UrlLoader(
                    resource::url_loader::Method::BootConnect
                    | resource::url_loader::Method::BootClose
                    | resource::url_loader::Method::ClearBootCache
                )))
                || matches!(&method, BuiltinMethod::Collections(method) if method.locks_receiver())
                || matches!(&method, BuiltinMethod::Print(method) if method.locking()))
        {
            let body = synchronized(linker, requested, class, &signature, access, backing, false);
            return Ok(Definition::Method(signature, body));
        }
        match method {
            BuiltinMethod::Abstract => code.push(W::Unreachable),
            BuiltinMethod::RequireNonNull => {
                code.push(W::LocalGet(0));
                exceptions::check_nonnull(
                    &mut code,
                    0,
                    linker.exception(Builtin::NullPointerException),
                );
            }
            BuiltinMethod::Constructor
            | BuiltinMethod::ProtectedConstructor
            | BuiltinMethod::ObjectFinalize
            | BuiltinMethod::EnumFinalize => {}
            BuiltinMethod::EnumClone => code.extend(exceptions::throw_new(
                linker.exception(Builtin::CloneNotSupportedException),
            )),
            BuiltinMethod::SystemArrayCopy => {
                code.extend((0..5).map(W::LocalGet));
                code.push(W::Call(linker.request(Task::ArrayCopy)));
            }
            BuiltinMethod::EnumConstructor => {
                for field in 0..2 {
                    code.extend([
                        W::LocalGet(0),
                        W::RefCastNonNull(HeapType::Concrete(class)),
                        W::LocalGet(field + 1),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: field,
                        },
                    ]);
                }
            }
            BuiltinMethod::EnumName | BuiltinMethod::EnumToString | BuiltinMethod::EnumOrdinal => {
                let field = u32::from(matches!(method, BuiltinMethod::EnumOrdinal));
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: field,
                    },
                ]);
                if field == 0 {
                    code.push(W::RefCastNullable(HeapType::Concrete(
                        linker.runtime_string(),
                    )));
                }
            }
            BuiltinMethod::EnumCompare(_) => {
                let null = linker.exception(Builtin::NullPointerException);
                let incompatible = linker.exception(Builtin::ClassCastException);
                return Ok(Definition::EnumCompare(
                    signature,
                    code,
                    class,
                    null,
                    incompatible,
                ));
            }
            BuiltinMethod::EnumValueOf
            | BuiltinMethod::EnumConstants
            | BuiltinMethod::EnumClass => {
                let lookup = enums::Lookup::new(linker);
                let lookup = linker.enum_lookup.get_or_insert(lookup);
                let query = match method {
                    BuiltinMethod::EnumClass => {
                        lookup.declaring.get_or_insert_default();
                        enums::Query::DeclaringClass
                    }
                    BuiltinMethod::EnumConstants => enums::Query::Constants,
                    _ => enums::Query::ValueOf,
                };
                lookup.inspect_constants |= !matches!(query, enums::Query::DeclaringClass);
                return Ok(Definition::EnumLookup(signature, query));
            }
            BuiltinMethod::Language(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Throwable(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::Equals | BuiltinMethod::EnumEquals => {
                code.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq]);
            }
            BuiltinMethod::ObjectHash | BuiltinMethod::EnumHash | BuiltinMethod::IdentityHash => {
                let counter = if let Some(counter) = linker.identity_counter {
                    counter
                } else {
                    let counter = linker.global(Value::Int);
                    linker.identity_counter = Some(counter);
                    counter
                };
                return Ok(Definition::Method(
                    signature,
                    super::identity::hash(counter, linker.import(Import::ArrayIdentityHash), code),
                ));
            }
            BuiltinMethod::ObjectClass => {
                linker.object_class = true;
                return Ok(Definition::ObjectClass(signature, code));
            }
            BuiltinMethod::ObjectClone => {
                let class = super::documents::virtual_call(
                    Builtin::Object,
                    "getClass",
                    "()Ljava/lang/Class;",
                    linker,
                )?;
                let name = super::documents::virtual_call(
                    Builtin::Class,
                    "getName",
                    "()Ljava/lang/String;",
                    linker,
                )?;
                let mut failure = vec![
                    W::LocalGet(0),
                    W::Call(class),
                    W::Call(name),
                    W::LocalSet(1),
                ];
                failure.extend(exceptions::new_throwable(
                    linker.exception(Builtin::CloneNotSupportedException),
                    W::RefNull(NULL_REF),
                    W::LocalGet(1),
                    true,
                ));
                failure.push(W::Throw(TAG));
                return Ok(Definition::ObjectClone {
                    signature,
                    code,
                    cloneable: linker.classes.load_builtin(Builtin::Cloneable),
                    array_clone: linker.array_helper(ArrayHelper::Clone),
                    failure,
                });
            }
            BuiltinMethod::ObjectToString => {
                let hash =
                    super::documents::virtual_call(Builtin::Object, "hashCode", "()I", linker)?;
                super::identity::text(class, hash, linker, &mut code)?;
            }
            BuiltinMethod::ReflectArray(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::Boxing(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::MethodText {
                generic,
                constructor,
            } => {
                return Ok(Definition::Method(
                    signature,
                    reflection::method_text::emit(generic, constructor, linker, code)?,
                ));
            }
            BuiltinMethod::MethodDefault => {
                return Ok(Definition::Method(
                    signature,
                    reflection::method_text::default_body(linker, code)?,
                ));
            }
            BuiltinMethod::FieldText(generic) => {
                return Ok(Definition::Method(
                    signature,
                    reflection::method_text::emit_field(generic, linker, code)?,
                ));
            }
            BuiltinMethod::Reflection(operation) => {
                if let Operation::Generic(query) = operation {
                    query.emit(class, linker, &mut code)?;
                    code.push(W::End);
                    return Ok(Definition::Method(signature, Body::new([], code)));
                }
                if let Operation::Declaration(method, source) = operation {
                    let locals = method.emit(source, class, linker, &mut code)?;
                    code.push(W::End);
                    return Ok(Definition::Method(signature, Body::new(locals, code)));
                }
                if let Operation::Parameter(method) = operation {
                    let locals = method.emit(class, linker, &mut code)?;
                    code.push(W::End);
                    return Ok(Definition::Method(signature, Body::new(locals, code)));
                }
                if matches!(operation, Operation::MemberAccessFlags(None)) {
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::UnsupportedOperationException),
                    ));
                    code.push(W::End);
                    return Ok(Definition::Method(signature, Body::new([], code)));
                }
                if matches!(operation, Operation::MemberAccessFlags(Some(_)))
                    && linker.reflection.member_flags.is_none()
                {
                    linker.reflection.member_flags = Some(reflection::member::Flags::new(linker)?);
                }
                ensure!(
                    !matches!(operation, Operation::Call(_)),
                    "reflection invocation needs a linked caller"
                );
                linker.enable_reflection()?;
                if reflection::class_lookup::Query::for_operation(operation).is_some()
                    || reflection::metadata::Column::for_operation(operation).is_some()
                {
                    linker.classes.load("[I")?;
                }
                if linker.classes.shared_builtin_state()
                    && reflection::metadata::Column::for_operation(operation).is_some()
                {
                    linker.array_helper(ArrayHelper::Clone);
                }
                if reflection::class_lookup::Query::for_operation(operation).is_some() {
                    linker.classes.load("[C")?;
                }
                if !matches!(mode, MethodMode::ScopedLookup)
                    && let Operation::Lookup { kind, .. } | Operation::Enumerate { kind, .. } =
                        operation
                {
                    linker.reflection.query(kind, None, None);
                }
                if matches!(operation, Operation::PermittedSubclasses) {
                    linker.reflection.enable_permitted_subclasses();
                }
                if matches!(operation, Operation::RecordComponent(3)) {
                    linker.exception(Builtin::NoSuchMethodError);
                }
                if matches!(operation, Operation::RecordComponents) {
                    let records = reflection::Records::new(linker)?;
                    linker.reflection.enable_records(records);
                }
                if matches!(operation, Operation::Parameters)
                    && linker.reflection.parameters.is_none()
                {
                    linker.reflection.parameters =
                        Some(reflection::parameters::Parameters::new(linker)?);
                }
                if matches!(operation, Operation::ParameterAnnotations)
                    && linker.reflection.parameter_annotations.is_none()
                {
                    linker.reflection.parameter_annotations =
                        Some(reflection::parameter_annotations::ParameterAnnotations::new(linker)?);
                }
                if matches!(
                    operation,
                    Operation::Lookup { .. }
                        | Operation::Enumerate { .. }
                        | Operation::DeclaredPublicMethods
                ) {
                    linker.request(Task::VerifyReflectClass);
                }
                if matches!(
                    operation,
                    Operation::Lookup {
                        kind: MemberKind::Constructor | MemberKind::Method,
                        ..
                    }
                ) {
                    linker.reflect_missing_executable();
                }
                return Ok(Definition::Reflection(signature, operation, code));
            }
            BuiltinMethod::ObjectMonitor(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::Thread(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ThreadGroup(method) => {
                let locals = method.emit(class, linker, &mut code)?;
                code.push(W::End);
                return Ok(Definition::Method(signature, Body::new(locals, code)));
            }
            BuiltinMethod::ThreadBuilder(method) => {
                let locals = method.emit(class, linker, &mut code)?;
                code.push(W::End);
                return Ok(Definition::Method(signature, Body::new(locals, code)));
            }
            BuiltinMethod::Proxy(method) => {
                if method == proxy::Method::Constructor {
                    return Ok(Definition::Method(
                        signature,
                        proxy::constructor(class, linker, code),
                    ));
                }
                if matches!(method, proxy::Method::New | proxy::Method::Class) {
                    linker.proxies.needed = true;
                }
                let layout = proxy::Layout::new(linker, method)?;
                return Ok(Definition::Proxy(signature, method, layout, code));
            }
            BuiltinMethod::InvokeProxyDefault => {
                let inherited = linker.request(Task::InheritedProxyDefault);
                let body = proxy::defaults::invoke(None, inherited, linker, code)?;
                return Ok(Definition::Method(signature, body));
            }
            BuiltinMethod::ThreadLocal(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Loader(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Url(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::FormUrl(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::Stream(builtin, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(builtin, class, linker, code)?,
                ));
            }
            BuiltinMethod::FilterInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::FilteredOutput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::DataInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::DataOutput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ObjectInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ObjectOutput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Serialization(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Process(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ObjectBlockInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ObjectBlockOutput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::SequenceInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::PushbackInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::OutputStream(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Nio(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(owner, linker, code)?,
                ));
            }
            BuiltinMethod::BufferedInput(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::StandardIo(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::DecodedInputRead => {
                let locals = resource::decoded_input::read(class, linker, &mut code)?;
                code.push(W::End);
                return Ok(Definition::Method(signature, Body::new(locals, code)));
            }
            BuiltinMethod::SetStandardOutput(error) => {
                let field = linker.system_stream_slot(class, usize::from(error));
                linker.publish_standard_stream(&mut code);
                code.extend([
                    W::Call(linker.initialize(class)),
                    W::LocalGet(0),
                    W::GlobalSet(field.index),
                ]);
            }
            BuiltinMethod::SetStandardInput => {
                linker.publish_standard_stream(&mut code);
                linker.standard_input()?.replace(&mut code);
            }
            BuiltinMethod::File(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::NioPath(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::CommandLine(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::IoException(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::LoggingLevel(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Logging(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::SystemLogging(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Reference(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::SecurityDomain(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Text(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::StackTraceElement(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::String(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::FormatErrorField { field, .. } => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: field,
                    },
                    W::End,
                ]);
                return Ok(Definition::Method(signature, Body::new([], code)));
            }
            BuiltinMethod::StringBuilder(method) | BuiltinMethod::StringBuffer(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::StringJoiner(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Calendar(_, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::LegacyTimeZone(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ClassFileApi(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Date(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::LocalDate(kind, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(kind, class, linker, code)?,
                ));
            }
            BuiltinMethod::LocalTime(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::LocalDateTime(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Chrono(kind, method) => {
                return Ok(Definition::Method(
                    signature,
                    super::chrono::emit(kind, method, linker)?,
                ));
            }
            BuiltinMethod::LocalChrono(kind, method) => {
                return Ok(Definition::Method(
                    signature,
                    super::chrono::local::emit(kind, method, linker)?,
                ));
            }
            BuiltinMethod::TemporalAdjuster(kind, method) => {
                return Ok(Definition::Method(
                    signature,
                    super::chrono::adjusters::emit(kind, method, linker)?,
                ));
            }
            BuiltinMethod::WeekFields(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::IsoField(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::JulianField(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ComputedWeekField(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::IsoDateUnit(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ZonedDateTime(kind, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(kind, class, linker, code)?,
                ));
            }
            BuiltinMethod::Instant(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Period(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::TemporalDefault(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::DateTimeParse(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Http(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Concurrent(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Collections(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Streams(method) => {
                return Ok(Definition::Method(signature, method.emit(linker, code)?));
            }
            BuiltinMethod::Base64(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, owner, linker, code)?,
                ));
            }
            BuiltinMethod::Naming(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(owner, class, linker, code)?,
                ));
            }
            BuiltinMethod::Unsupported(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Prefs(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Beans(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Sql(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            method if method.is_standard_package() => {
                return Ok(Definition::Method(
                    signature,
                    method.standard_emit(class, linker, code).unwrap()?,
                ));
            }
            BuiltinMethod::Rest(method) => {
                return Ok(Definition::Method(signature, method.emit(class, linker, code)?));
            }
            BuiltinMethod::WebSocket(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::WebSocketServer(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Jaxb(method) => {
                return Ok(Definition::Method(signature, method.emit(class, requested, linker, code)?));
            }
            BuiltinMethod::BeanValidation(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Foreign(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Desktop(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::ZipReader(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Compiler(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(owner, linker, code)?,
                ));
            }
            BuiltinMethod::Annotation(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(owner, linker, code)?,
                ));
            }
            BuiltinMethod::Generic(owner, method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(owner, class, linker, code)?,
                ));
            }
            BuiltinMethod::FunctionIdentity => {
                return Ok(Definition::Method(
                    signature,
                    lambda::identity(class, linker),
                ));
            }
            BuiltinMethod::FunctionChain(compose) => {
                return Ok(Definition::Method(
                    signature,
                    streams::function_chain(compose, linker, code),
                ));
            }
            BuiltinMethod::Services(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Servlet(method) => {
                let body = method.emit(class, requested, &signature, linker, code)?;
                return Ok(Definition::Method(signature, body));
            }
            BuiltinMethod::Crypto(owner, method) => {
                let body = method.emit(class, owner, linker, code)?;
                return Ok(Definition::Method(signature, body));
            }
            BuiltinMethod::Document(owner, method) => {
                let body = method.emit(class, owner, linker, code)?;
                return Ok(Definition::Method(signature, body));
            }
            BuiltinMethod::Writer(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, &requested.descriptor, linker, code)?,
                ));
            }
            BuiltinMethod::Formatter(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Print(method) => {
                return Ok(Definition::Method(
                    signature,
                    method.emit(class, linker, code)?,
                ));
            }
            BuiltinMethod::Clock(monotonic) => code.extend([
                W::I32Const(i32::from(monotonic)),
                W::Call(linker.import(Import::SystemTime)),
            ]),
            BuiltinMethod::Exit => {
                code.extend([W::LocalGet(0), W::Call(linker.guest_exit()), W::Unreachable])
            }
            _ => unreachable!("handled by standard_emit"),
        }
        code.push(W::End);
        return Ok(Definition::Method(signature, Body::new([], code)));
    }
    let file = linker
        .classes
        .file(class)
        .context("method requires the Java standard library runtime")?;
    let method = file
        .methods
        .iter()
        .find(|method| method.name == requested.name && method.descriptor == requested.descriptor)
        .with_context(|| format!("missing method {}", context()))?;
    let mut signature = linker.signature(&method.descriptor).with_context(context)?;
    let constructor = requested.name == CONSTRUCTOR;
    if method.access & STATIC == 0 {
        ensure!(
            signature
                .params
                .iter()
                .map(|param| param.slots())
                .sum::<usize>()
                < 255,
            "too many JVM method parameter slots for an instance method"
        );
        let receiver = if constructor {
            Value::Uninitialized {
                class,
                allocation: None,
            }
        } else {
            Value::Ref(class)
        };
        signature.params.insert(0, receiver);
    }
    ensure!(
        !constructor || method.access & STATIC == 0 && signature.result.is_none(),
        "invalid constructor"
    );
    linker.check_class_verification(class);
    if let Some(&failure) = linker.verification_failures.get(&class) {
        return Ok(Definition::Method(signature, failure.body()));
    }
    let is_static = method.access & STATIC != 0;
    let is_synchronized = method.access & SYNCHRONIZED != 0;
    // A static synchronized method initializes its declaring class before
    // acquiring the visible Class monitor. Its inner body is entered locked.
    let initializer =
        (is_static && requested.name != CLASS_INITIALIZER && (wrap || !is_synchronized))
            .then(|| linker.initialize(class));
    if wrap && is_synchronized {
        let mut body = synchronized(
            linker,
            requested,
            class,
            &signature,
            method.access,
            None,
            true,
        );
        body.prepend(initializer.map(W::Call));
        return Ok(Definition::Method(signature, body));
    }
    if method.access & NATIVE != 0 {
        #[cfg(feature = "swing")]
        if file.swing_binding() {
            return Ok(Definition::Method(signature, swing::bind(linker, class, requested)?));
        }
        #[cfg(feature = "remote-rmi")]
        if file.rmi_binding() {
            return Ok(Definition::Method(signature, remote_rmi::bind(linker, class, requested)?));
        }
        if linker.servlet.as_ref().is_some_and(|plan| plan.session_store_removal().is_some())
            && let Some(body) = deployment::session_store::native(requested, class, linker)?
        {
            return Ok(Definition::Method(signature, body));
        }
        if is_static && file.name == "unjw/management/RemoteJmxServer"
            && requested.name == "request" && requested.descriptor == "(JI[B[B)J"
        {
            #[cfg(not(feature = "remote-rmi"))]
            bail!("RemoteJmxServer requires a build with --features remote-rmi");
            #[cfg(feature = "remote-rmi")]
            {
                let bytes = linker.classes.load("[B")?;
                let mut code = Vec::from_iter(initializer.map(W::Call));
                code.extend([
                    W::LocalGet(0), W::LocalGet(1),
                    W::LocalGet(2), super::documents::cast(bytes),
                    W::LocalGet(3), super::documents::cast(bytes),
                    W::Call(linker.import(Import::RemoteRmi)), W::End,
                ]);
                return Ok(Definition::Method(signature, Body::new([], code)));
            }
        }
        let body = unresolved_native(linker, requested, &file, method.access, initializer)?;
        return Ok(Definition::Method(signature, body));
    }
    let code = method
        .code
        .as_ref()
        .with_context(|| format!("{} has no bytecode", context()))?;
    let body = match lower::compile(
        &file,
        class,
        code,
        &signature,
        requested,
        linker,
        if let MethodMode::Array(proof) = mode {
            lower::MethodEntry::Array(initializer, proof)
        } else if let MethodMode::Internal(reduction) = mode {
            lower::MethodEntry::Internal(initializer, reduction)
        } else if is_static {
            lower::MethodEntry::Static(initializer)
        } else {
            lower::MethodEntry::Instance
        },
    ) {
        Ok(body) => body,
        Err(error) => {
            let Some(failure) = error.downcast_ref::<lower::MissingVerificationClass>() else {
                return Err(error).with_context(context);
            };
            linker.verification_failure(class, &failure.0).body()
        }
    };
    Ok(Definition::Method(signature, body))
}

fn unresolved_native<R: Read + Seek>(
    linker: &mut Linker<R>,
    method: &MethodRef,
    file: &crate::java::classfile::ClassFile,
    access: u16,
    initializer: Option<u32>,
) -> Result<Body> {
    let class = file.name.replace('/', ".");
    let name = &method.name;
    let text = method_display(
        linker.classes.target_release(),
        &class,
        name,
        &method.descriptor,
    )?;
    let mut code = Vec::new();
    code.extend(initializer.map(W::Call));
    if access & STATIC == 0 {
        super::documents::nonnull(0, linker, &mut code);
    }
    let entry = code.len();
    #[cfg(feature = "native-access")]
    let locals = super::native_access::jni(linker, method, &file.name, access, &mut code)?;
    #[cfg(not(feature = "native-access"))]
    let locals = [];
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsatisfiedLinkError),
        W::Call(concat::word(&text, linker)),
        &mut code,
    );
    code.push(W::End);
    let mut body = Body::new(locals, code);
    body.trace = Some(archive_runtime::stack_trace::Frame {
        class,
        method: name.clone(),
        sites: Vec::new(),
        descriptor: method.descriptor.clone(),
        file: file.source_file.clone(),
        hidden_at_capture: false,
        app_loader: linker.classes.trace_app_loader(&file.name),
        definition: linker.classes.trace_definition(&file.name),
        entry,
        lines: vec![(entry, -2)],
    });
    Ok(body)
}

fn method_display(release: u16, class: &str, name: &str, descriptor: &str) -> Result<String> {
    if release == 8 {
        return Ok(format!("{class}.{name}{descriptor}"));
    }
    let signature = method_signature_text(&format!("{class}.{name}"), descriptor)?;
    Ok(format!("'{signature}'"))
}

pub(super) fn method_signature_text(name: &str, descriptor: &str) -> Result<String> {
    let (mut params, mut result) = descriptor
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(')'))
        .context("invalid method descriptor")?;
    let mut types = Vec::new();
    while !params.is_empty() {
        types.push(native_type_name(&mut params)?);
    }
    let result = native_type_name(&mut result)?;
    Ok(format!("{result} {name}({})", types.join(", ")))
}

pub(super) fn native_type_name(remaining: &mut &str) -> Result<String> {
    if let Some(rest) = remaining.strip_prefix('V') {
        *remaining = rest;
        return Ok("void".into());
    }
    let descriptor = *remaining;
    super::read_value(remaining, &mut |_| Ok(OBJECT))?;
    let descriptor = &descriptor[..descriptor.len() - remaining.len()];
    let component = descriptor.trim_start_matches('[');
    let dimensions = descriptor.len() - component.len();
    let mut name = if let Some(reference) = component.strip_prefix('L') {
        reference.trim_end_matches(';').replace('/', ".")
    } else {
        Primitive::of(component.as_bytes()[0])
            .context("invalid native method type")?
            .name()
            .to_owned()
    };
    for _ in 0..dimensions {
        name.push_str("[]");
    }
    Ok(name)
}

fn synchronized<R: Read + Seek>(
    linker: &mut Linker<R>,
    method: &MethodRef,
    class: u32,
    signature: &Signature,
    access: u16,
    backing: Option<u32>,
    tracked: bool,
) -> Body {
    let lock = if let Some(field) = backing {
        let mut code = vec![W::LocalGet(0)];
        exceptions::check_nonnull(
            &mut code,
            0,
            linker.exception(Builtin::NullPointerException),
        );
        code.extend([
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::StructGet {
                struct_type_index: class,
                field_index: field,
            },
        ]);
        code
    } else if access & STATIC == 0 {
        vec![W::LocalGet(0)]
    } else {
        vec![W::Call(linker.class_mirror(class).1)]
    };
    let target = linker.request(Task::MonitorBody(method.clone()));
    super::monitor::wrap(signature, target, lock, tracked, linker)
}

fn check_static_final_field(class: &str, name: &str, is_static: bool, write: bool) -> Result<()> {
    ensure!(
        is_static,
        LinkageFailure::new(
            Builtin::IncompatibleClassChangeError,
            format_args!("{class}.{name} is a static field")
        )
    );
    ensure!(
        !write,
        LinkageFailure::new(
            Builtin::IllegalAccessError,
            format_args!("{class}.{name} is a final field")
        )
    );
    Ok(())
}

pub(super) fn narrow(descriptor: &str) -> impl Iterator<Item = W<'static>> {
    let instructions: &[_] = match descriptor {
        "Z" => &[W::I32Const(1), W::I32And],
        "B" => &[W::I32Extend8S],
        "C" => &[W::I32Const(0xffff), W::I32And],
        "S" => &[W::I32Extend16S],
        _ => &[],
    };
    instructions.iter().cloned()
}

pub(super) const NULL_REF: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Eq,
};
