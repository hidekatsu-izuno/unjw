//! CDI programmatic lookup. Views retain every match for further selection.
//! Only the leading group at the highest priority is visible to get and iteration.
pub(in crate::wasm::bytecode) mod annotated;
pub(in crate::wasm::bytecode) mod bindings;
mod bean_config;
pub(super) mod configuration;
mod context;
pub(super) mod control;
pub(super) mod conversation;
mod handles;
pub(super) mod manager;
pub(super) mod points;
mod registration;
mod se;
pub(super) mod spi;
mod synthesis;
use super::{
    Body,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC};
use Builtin::Cdi as B;
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
const I: ValType = ValType::I32;
const GET: &str = "()Ljava/lang/Object;";
const PROVIDER: &str = "jakarta/inject/Provider";
const ITER: &str = "()Ljava/util/Iterator;";
const E: BlockType = BlockType::Empty;
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    SeContainer,
    SeContainerInitializer,
    ScopeContext,
    ResolvedObserver,
    PhaseEvent(spi::Class),
    FactoryBinding,
    CreatedBean,
    MemberFactory,
    MemberProducer,
    ProducerConfig,
    BeanConfig,
    PointConfig,
    ConfiguredProducer,
    TargetFactory,
    TargetView,
    Attributes,
    CdiManager,
    Creation,
    SpiInvocation,
    InvocationContext,
    Conversation,
    ConversationProxy,
    ScannedClasses,
    Messages,
    MetaAnnotations,
    SyntheticComponents,
    SyntheticBeanBuilder,
    SyntheticObserverBuilder,
    SyntheticEventContext,
    SyntheticEventMetadata,
    Parameters,
    ClassConfig,
    FieldConfig,
    MethodConfig,
    ParameterConfig,
    BuildInterceptorInfo,
    BuildAnnotationInfo,
    BuildObserverInfo,
    BuildClassType,
    BuildParameterizedType,
    BuildBeanInfo,
    BuildScopeInfo,
    BuildParameterInfo,
    BuildFieldInfo,
    BuildMethodInfo,
    BuildClassInfo,
    RequestContextController,
    Controller,
    Context,
    AlterableContext,
    Contextual,
    CreationalContext,
    Handle,
    LazyHandle,
    HandleView,
    HandleCursor,
    InterceptorDescriptor,
    DecoratorDescriptor,
    BeanDescriptor,
    BeanMetadata,
    SerializedBean,
    SerializedManager,
    Point,
    TypeSite,
    FieldSite,
    ParameterSite,
    MethodSite,
    ConstructorSite,
    Instance,
    Current,
    View,
    Cursor,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        SeContainer,
        SeContainerInitializer,
        ScopeContext,
        ResolvedObserver,
        FactoryBinding,
        PhaseEvent(spi::Class::BeforeBeanDiscovery),
        PhaseEvent(spi::Class::ProcessAnnotatedType),
        PhaseEvent(spi::Class::ProcessSyntheticAnnotatedType),
        PhaseEvent(spi::Class::AfterTypeDiscovery),
        PhaseEvent(spi::Class::ProcessBeanAttributes),
        PhaseEvent(spi::Class::ProcessInjectionTarget),
        PhaseEvent(spi::Class::ProcessProducer),
        PhaseEvent(spi::Class::ProcessInjectionPoint),
        PhaseEvent(spi::Class::ProcessManagedBean),
        PhaseEvent(spi::Class::ProcessProducerField),
        PhaseEvent(spi::Class::ProcessProducerMethod),
        PhaseEvent(spi::Class::AfterBeanDiscovery),
        PhaseEvent(spi::Class::AfterDeploymentValidation),
        PhaseEvent(spi::Class::BeforeShutdown),
        CreatedBean,
        MemberFactory,
        MemberProducer,
        ProducerConfig,
        BeanConfig,
        PointConfig,
        ConfiguredProducer,
        TargetFactory,
        TargetView,
        Attributes,
        CdiManager,
        Creation,
        SpiInvocation,
        InvocationContext,
        Conversation,
        ConversationProxy,
        ScannedClasses,
        Messages,
        MetaAnnotations,
        SyntheticComponents,
        SyntheticBeanBuilder,
        SyntheticObserverBuilder,
        SyntheticEventContext,
        SyntheticEventMetadata,
        Parameters,
        ClassConfig,
        FieldConfig,
        MethodConfig,
        ParameterConfig,
        BuildInterceptorInfo,
        BuildAnnotationInfo,
        BuildObserverInfo,
        BuildClassType,
        BuildParameterizedType,
        BuildBeanInfo,
        BuildScopeInfo,
        BuildParameterInfo,
        BuildFieldInfo,
        BuildMethodInfo,
        BuildClassInfo,
        RequestContextController,
        Controller,
        Context,
        AlterableContext,
        Contextual,
        CreationalContext,
        Instance,
        Current,
        View,
        Cursor,
        Handle,
        LazyHandle,
        HandleView,
        HandleCursor,
        InterceptorDescriptor,
        DecoratorDescriptor,
        BeanDescriptor,
        BeanMetadata,
        SerializedBean,
        SerializedManager,
        Point,
        TypeSite,
        FieldSite,
        ParameterSite,
        MethodSite,
        ConstructorSite,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            ScopeContext => "unjw/internal/CdiScopeContext",
            ResolvedObserver => "unjw/internal/CdiObserverMethod",
            FactoryBinding => "unjw/internal/CdiFactoryBinding",
            PhaseEvent(phase) => match phase {
                spi::Class::ProcessAnnotatedType => "unjw/internal/CdiProcessAnnotatedType",
                spi::Class::ProcessSyntheticAnnotatedType => "unjw/internal/CdiProcessSyntheticAnnotatedType",
                spi::Class::BeforeBeanDiscovery => "unjw/internal/CdiBeforeBeanDiscovery",
                spi::Class::ProcessBeanAttributes => "unjw/internal/CdiProcessBeanAttributes",
                spi::Class::ProcessInjectionTarget => "unjw/internal/CdiProcessInjectionTarget",
                spi::Class::ProcessProducer => "unjw/internal/CdiProcessProducer",
                spi::Class::ProcessInjectionPoint => "unjw/internal/CdiProcessInjectionPoint",
                spi::Class::ProcessManagedBean => "unjw/internal/CdiProcessManagedBean",
                spi::Class::ProcessProducerField => "unjw/internal/CdiProcessProducerField",
                spi::Class::ProcessProducerMethod => "unjw/internal/CdiProcessProducerMethod",
                spi::Class::AfterTypeDiscovery => "unjw/internal/CdiAfterTypeDiscovery",
                spi::Class::AfterBeanDiscovery => "unjw/internal/CdiAfterBeanDiscovery",
                spi::Class::AfterDeploymentValidation => {
                    "unjw/internal/CdiAfterDeploymentValidation"
                }
                spi::Class::BeforeShutdown => "unjw/internal/CdiBeforeShutdown",
                _ => unreachable!(),
            },
            CreatedBean => "unjw/internal/CdiCreatedBean",
            MemberFactory => "unjw/internal/CdiMemberFactory",
            MemberProducer => "unjw/internal/CdiMemberProducer",
            ProducerConfig => "unjw/internal/CdiProducerConfig",
            BeanConfig => "unjw/internal/CdiBeanConfig",
            PointConfig => "unjw/internal/CdiPointConfig",
            ConfiguredProducer => "unjw/internal/CdiConfiguredProducer",
            TargetFactory => "unjw/internal/CdiTargetFactory",
            TargetView => "unjw/internal/CdiTarget",
            Attributes => "unjw/internal/CdiBeanAttributes",
            CdiManager => "unjw/internal/CdiManager",
            Creation => "unjw/internal/CdiCreation",
            SeContainer => "jakarta/enterprise/inject/se/SeContainer",
            SeContainerInitializer => "jakarta/enterprise/inject/se/SeContainerInitializer",
            SpiInvocation => "unjw/internal/CdiSpiInvocation",
            InvocationContext => "jakarta/interceptor/InvocationContext",
            Conversation => "jakarta/enterprise/context/Conversation",
            MetaAnnotations => "unjw/internal/CdiMetaAnnotations",
            SyntheticComponents => "unjw/internal/CdiSyntheticComponents",
            SyntheticBeanBuilder => "unjw/internal/CdiSyntheticBeanBuilder",
            SyntheticObserverBuilder => "unjw/internal/CdiSyntheticObserverBuilder",
            SyntheticEventContext => "unjw/internal/CdiSyntheticEventContext",
            SyntheticEventMetadata => "unjw/internal/CdiSyntheticEventMetadata",
            Parameters => "unjw/internal/CdiParameters",
            ClassConfig => "unjw/internal/CdiClassConfig",
            FieldConfig => "unjw/internal/CdiFieldConfig",
            MethodConfig => "unjw/internal/CdiMethodConfig",
            ParameterConfig => "unjw/internal/CdiParameterConfig",
            BuildInterceptorInfo => "unjw/internal/CdiBuildInterceptorInfo",
            BuildAnnotationInfo => "unjw/internal/CdiBuildAnnotationInfo",
            BuildObserverInfo => "unjw/internal/CdiBuildObserverInfo",
            BuildClassType => "unjw/internal/CdiBuildClassType",
            BuildParameterizedType => "unjw/internal/CdiBuildParameterizedType",
            BuildBeanInfo => "unjw/internal/CdiBuildBeanInfo",
            BuildScopeInfo => "unjw/internal/CdiBuildScopeInfo",
            BuildParameterInfo => "unjw/internal/CdiBuildParameterInfo",
            BuildFieldInfo => "unjw/internal/CdiBuildFieldInfo",
            BuildMethodInfo => "unjw/internal/CdiBuildMethodInfo",
            BuildClassInfo => "unjw/internal/CdiBuildClassInfo",
            Messages => "unjw/internal/CdiMessages",
            ScannedClasses => "unjw/internal/CdiScannedClasses",
            ConversationProxy => "unjw/internal/CdiConversation",
            RequestContextController => {
                "jakarta/enterprise/context/control/RequestContextController"
            }
            Controller => "unjw/internal/CdiRequestContextController",
            Context | AlterableContext | Contextual | CreationalContext => context::name(self),
            Handle => "jakarta/enterprise/inject/Instance$Handle",
            LazyHandle => "unjw/internal/CdiHandle",
            HandleView => "unjw/internal/CdiHandles",
            HandleCursor => "unjw/internal/CdiHandleIterator",
            Point => "unjw/internal/CdiPoint",
            TypeSite => "unjw/internal/CdiTypeSite",
            FieldSite => "unjw/internal/CdiFieldSite",
            ParameterSite => "unjw/internal/CdiParameterSite",
            MethodSite => "unjw/internal/CdiMethodSite",
            ConstructorSite => "unjw/internal/CdiConstructorSite",
            InterceptorDescriptor => "unjw/internal/CdiInterceptor",
            DecoratorDescriptor => "unjw/internal/CdiDecorator",
            BeanDescriptor => "unjw/internal/CdiBean",
            BeanMetadata => "unjw/internal/CdiBeanMetadata",
            SerializedBean => "unjw/cdi/SerializedBean",
            SerializedManager => "unjw/cdi/SerializedManager",
            Instance => "jakarta/enterprise/inject/Instance",
            Current => "unjw/internal/CdiCurrent",
            View => "unjw/internal/CdiInstance",
            Cursor => "unjw/internal/CdiIterator",
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        if self == SeContainerInitializer {
            return PUBLIC | ABSTRACT;
        }
        if self == SeContainer {
            return PUBLIC | ABSTRACT | INTERFACE;
        }
        if matches!(
            self,
            InvocationContext
                | Conversation
                | RequestContextController
                | Context
                | AlterableContext
                | Contextual
                | CreationalContext
                | Instance
                | Handle
        ) {
            PUBLIC | INTERFACE | ABSTRACT
        } else {
            FINAL
        }
    }
    pub(super) fn parent(self) -> Builtin {
        if self == Current {
            return Builtin::CdiSpi(spi::Class::CDI);
        }
        Builtin::Object
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        match self {
            ScopeContext => vec![B(AlterableContext)],
            ResolvedObserver => vec![Builtin::CdiSpi(spi::Class::ObserverMethod)],
            FactoryBinding => vec![],
            PhaseEvent(phase) => vec![Builtin::CdiSpi(phase)],
            CreatedBean => vec![Builtin::CdiSpi(spi::Class::Bean)],
            MemberFactory => vec![Builtin::CdiSpi(spi::Class::ProducerFactory)],
            MemberProducer | ConfiguredProducer => vec![Builtin::CdiSpi(spi::Class::Producer)],
            ProducerConfig => vec![Builtin::CdiSpi(spi::Class::ProducerConfigurator)],
            BeanConfig => vec![Builtin::CdiSpi(spi::Class::BeanConfigurator)],
            PointConfig => vec![Builtin::CdiSpi(spi::Class::InjectionPointConfigurator)],
            TargetFactory => vec![Builtin::CdiSpi(spi::Class::InjectionTargetFactory)],
            TargetView => vec![Builtin::CdiSpi(spi::Class::InjectionTarget)],
            Attributes => vec![Builtin::CdiSpi(spi::Class::BeanAttributes)],
            CdiManager => vec![
                Builtin::CdiSpi(spi::Class::BeanManager),
                Builtin::Serializable,
            ],
            Creation => vec![B(CreationalContext)],
            SeContainerInitializer => vec![],
            SeContainer => vec![B(Instance), Builtin::AutoCloseable],
            SpiInvocation => vec![B(InvocationContext)],
            InvocationContext | Conversation | RequestContextController => vec![],
            MetaAnnotations => vec![Builtin::CdiSpi(spi::Class::BceMetaAnnotations)],
            SyntheticComponents => vec![Builtin::CdiSpi(spi::Class::BceSyntheticComponents)],
            SyntheticBeanBuilder => vec![Builtin::CdiSpi(spi::Class::BceSyntheticBeanBuilder)],
            SyntheticObserverBuilder => {
                vec![Builtin::CdiSpi(spi::Class::BceSyntheticObserverBuilder)]
            }
            SyntheticEventContext => vec![Builtin::CdiSpi(spi::Class::EventContext)],
            SyntheticEventMetadata => vec![Builtin::CdiSpi(spi::Class::EventMetadata)],
            Parameters => vec![Builtin::CdiSpi(spi::Class::BceParameters)],
            ClassConfig => vec![Builtin::CdiSpi(spi::Class::BceClassConfig)],
            FieldConfig => vec![Builtin::CdiSpi(spi::Class::BceFieldConfig)],
            MethodConfig => vec![Builtin::CdiSpi(spi::Class::BceMethodConfig)],
            ParameterConfig => vec![Builtin::CdiSpi(spi::Class::BceParameterConfig)],
            BuildInterceptorInfo => vec![Builtin::CdiSpi(spi::Class::BceInterceptorInfo)],
            BuildAnnotationInfo => vec![Builtin::CdiSpi(spi::Class::ModelAnnotationInfo)],
            BuildObserverInfo => vec![Builtin::CdiSpi(spi::Class::BceObserverInfo)],
            BuildClassType => vec![Builtin::CdiSpi(spi::Class::ModelClassType)],
            BuildParameterizedType => vec![Builtin::CdiSpi(spi::Class::ModelParameterizedType)],
            BuildBeanInfo => vec![Builtin::CdiSpi(spi::Class::BceBeanInfo)],
            BuildScopeInfo => vec![Builtin::CdiSpi(spi::Class::BceScopeInfo)],
            BuildParameterInfo => vec![Builtin::CdiSpi(spi::Class::ModelParameterInfo)],
            BuildFieldInfo => vec![Builtin::CdiSpi(spi::Class::ModelFieldInfo)],
            BuildMethodInfo => vec![Builtin::CdiSpi(spi::Class::ModelMethodInfo)],
            BuildClassInfo => vec![Builtin::CdiSpi(spi::Class::ModelClassInfo)],
            Messages => vec![Builtin::CdiSpi(spi::Class::BceMessages)],
            ScannedClasses => vec![
                Builtin::by_name("jakarta/enterprise/inject/build/compatible/spi/ScannedClasses")
                    .unwrap(),
            ],
            ConversationProxy => vec![
                B(Conversation),
                Builtin::by_name("java/io/Serializable").unwrap(),
            ],
            Controller => vec![B(RequestContextController)],
            Context | AlterableContext | Contextual | CreationalContext => {
                context::interfaces(self)
            }
            Instance => vec![
                Builtin::by_name("java/lang/Iterable").unwrap(),
                Builtin::by_name(PROVIDER).unwrap(),
            ],
            Handle => vec![Builtin::AutoCloseable],
            LazyHandle => vec![B(Handle)],
            HandleView => vec![Builtin::by_name("java/lang/Iterable").unwrap()],
            HandleCursor => vec![Builtin::by_name("java/util/Iterator").unwrap()],
            Point => {
                vec![Builtin::by_name("jakarta/enterprise/inject/spi/InjectionPoint").unwrap()]
            }
            TypeSite => {
                vec![Builtin::by_name("jakarta/enterprise/inject/spi/AnnotatedType").unwrap()]
            }
            FieldSite => {
                vec![Builtin::by_name("jakarta/enterprise/inject/spi/AnnotatedField").unwrap()]
            }
            ParameterSite => {
                vec![Builtin::by_name("jakarta/enterprise/inject/spi/AnnotatedParameter").unwrap()]
            }
            MethodSite => {
                vec![Builtin::by_name("jakarta/enterprise/inject/spi/AnnotatedMethod").unwrap()]
            }
            ConstructorSite => vec![
                Builtin::by_name("jakarta/enterprise/inject/spi/AnnotatedConstructor").unwrap(),
            ],
            InterceptorDescriptor => vec![
                Builtin::CdiSpi(spi::Class::Interceptor),
                Builtin::CdiSpi(spi::Class::PassivationCapable),
            ],
            DecoratorDescriptor => vec![
                Builtin::CdiSpi(spi::Class::Decorator),
                Builtin::CdiSpi(spi::Class::PassivationCapable),
            ],
            BeanMetadata => vec![Builtin::CdiSpi(spi::Class::Bean), Builtin::Serializable],
            SerializedBean | SerializedManager => vec![Builtin::Serializable],
            BeanDescriptor => vec![
                Builtin::CdiSpi(spi::Class::PassivationCapable),
                Builtin::by_name("jakarta/enterprise/inject/spi/Bean").unwrap(),
                Builtin::by_name(PROVIDER).unwrap(),
            ],
            Current => vec![],
            View => vec![B(Instance)],
            Cursor => vec![Builtin::by_name("java/util/Iterator").unwrap()],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            ResolvedObserver => &[
                I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I,
            ],
            BeanMetadata => &[PAYLOAD, I],
            SerializedBean => &[I, PAYLOAD],
            SerializedManager => &[I],
            // Dependent queue, incomplete instance and owning Contextual.
            Creation => &[PAYLOAD; 4],
            ScopeContext => &[PAYLOAD],
            SpiInvocation => &[PAYLOAD, PAYLOAD, PAYLOAD, I, I],
            PhaseEvent(
                spi::Class::ProcessManagedBean
                | spi::Class::ProcessProducerField
                | spi::Class::ProcessProducerMethod,
            ) => &[PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD],
            PhaseEvent(spi::Class::ProcessBeanAttributes | spi::Class::ProcessInjectionTarget) => {
                &[PAYLOAD, I, PAYLOAD, PAYLOAD]
            }
            PhaseEvent(spi::Class::ProcessProducer) => &[PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD, I],
            ProducerConfig | ConfiguredProducer => &[PAYLOAD; 4],
            PhaseEvent(spi::Class::ProcessInjectionPoint) => &[PAYLOAD, I, PAYLOAD, PAYLOAD, I],
            PhaseEvent(spi::Class::AfterBeanDiscovery) => &[PAYLOAD, I, PAYLOAD],
            BeanConfig => &[PAYLOAD, PAYLOAD, I, I, PAYLOAD],
            PointConfig => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I],
            PhaseEvent(spi::Class::ProcessSyntheticAnnotatedType) => &[PAYLOAD, I, PAYLOAD],
            PhaseEvent(_) => &[PAYLOAD, I],
            FactoryBinding => &[PAYLOAD],
            CreatedBean => &[PAYLOAD, PAYLOAD, PAYLOAD, I],
            MemberFactory => &[PAYLOAD, PAYLOAD, PAYLOAD, I],
            MemberProducer => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I],
            TargetFactory => &[PAYLOAD, PAYLOAD],
            TargetView => &[PAYLOAD; 5],
            Attributes => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I],
            CdiManager => &[I, PAYLOAD],
            SeContainer | SeContainerInitializer => &[],
            InvocationContext
            | Conversation
            | ConversationProxy
            | ScannedClasses
            | Messages
            | MetaAnnotations
            | RequestContextController
            | Controller
            | Context
            | AlterableContext
            | Contextual
            | CreationalContext
            | Instance
            | Handle => &[],
            ClassConfig
            | FieldConfig
            | MethodConfig
            | BuildFieldInfo
            | BuildMethodInfo
            | BuildClassInfo
            | ParameterConfig
            | BuildAnnotationInfo
            | BuildInterceptorInfo
            | BuildObserverInfo
            | BuildClassType
            | BuildParameterizedType
            | BuildBeanInfo
            | BuildScopeInfo
            | BuildParameterInfo => &[I],
            SyntheticComponents => &[PAYLOAD],
            SyntheticBeanBuilder | SyntheticObserverBuilder => &[I],
            SyntheticEventContext => &[PAYLOAD; 2],
            SyntheticEventMetadata => &[PAYLOAD, PAYLOAD, I],
            Parameters => &[PAYLOAD],
            Point => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD],
            TypeSite => &[PAYLOAD; 7],
            ParameterSite => &[PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD],
            FieldSite | MethodSite | ConstructorSite => {
                &[PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]
            }
            // Internal descriptors share the Bean accessors, including the
            // injection point cache and provider queue, in their first 15 slots.
            DecoratorDescriptor | InterceptorDescriptor | BeanDescriptor => {
                const FIELDS: &[ValType] = &[
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    I,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    I,
                    PAYLOAD,
                    I,
                    ValType::I64,
                    I,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                ];
                match self {
                    // Bean fields 17 and 18 hold the extension manager and optional client.
                    InterceptorDescriptor => &FIELDS[..17],
                    DecoratorDescriptor => &FIELDS[..18],
                    _ => FIELDS,
                }
            }
            LazyHandle => &[PAYLOAD, PAYLOAD, I, PAYLOAD],
            HandleView => &[PAYLOAD, I, PAYLOAD],
            // Slot 6 retains the typed view before an implicit @Default.
            Current => &[PAYLOAD, PAYLOAD],
            View => &[PAYLOAD, I, I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            HandleCursor | Cursor => &[PAYLOAD, I, I, PAYLOAD],
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, &'static str, &'static str);
impl Method {
    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        let api: &[(&str, &str)] = match class {
            ScopeContext => manager::contexts::API,
            ResolvedObserver | FactoryBinding | BeanConfig | PointConfig => &[],
            CreatedBean => context::signatures(Contextual),
            PhaseEvent(_) | MemberFactory | MemberProducer | ProducerConfig
            | ConfiguredProducer | TargetFactory | Attributes => &[],
            TargetView => &[
                (
                    "produce",
                    "(Ljakarta/enterprise/context/spi/CreationalContext;)Ljava/lang/Object;",
                ),
                ("dispose", "(Ljava/lang/Object;)V"),
                ("getInjectionPoints", "()Ljava/util/Set;"),
            ],
            CdiManager => &[
                (
                    "getExtension",
                    "(Ljava/lang/Class;)Ljakarta/enterprise/inject/spi/Extension;",
                ),
                (
                    "createBean",
                    "(Ljakarta/enterprise/inject/spi/BeanAttributes;Ljava/lang/Class;Ljakarta/enterprise/inject/spi/InjectionTargetFactory;)Ljakarta/enterprise/inject/spi/Bean;",
                ),
                (
                    "createBean",
                    "(Ljakarta/enterprise/inject/spi/BeanAttributes;Ljava/lang/Class;Ljakarta/enterprise/inject/spi/ProducerFactory;)Ljakarta/enterprise/inject/spi/Bean;",
                ),
                (
                    "getProducerFactory",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedField;Ljakarta/enterprise/inject/spi/Bean;)Ljakarta/enterprise/inject/spi/ProducerFactory;",
                ),
                (
                    "getProducerFactory",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedMethod;Ljakarta/enterprise/inject/spi/Bean;)Ljakarta/enterprise/inject/spi/ProducerFactory;",
                ),
                (
                    "getInjectionTargetFactory",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedType;)Ljakarta/enterprise/inject/spi/InjectionTargetFactory;",
                ),
                (
                    "createBeanAttributes",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedType;)Ljakarta/enterprise/inject/spi/BeanAttributes;",
                ),
                (
                    "createBeanAttributes",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedMember;)Ljakarta/enterprise/inject/spi/BeanAttributes;",
                ),
                (
                    "resolveInterceptors",
                    "(Ljakarta/enterprise/inject/spi/InterceptionType;[Ljava/lang/annotation/Annotation;)Ljava/util/List;",
                ),
                (
                    "resolveDecorators",
                    "(Ljava/util/Set;[Ljava/lang/annotation/Annotation;)Ljava/util/List;",
                ),
                (
                    "matchesDelegate",
                    "(Ljava/util/Set;Ljava/util/Set;Ljava/lang/reflect/Type;Ljava/util/Set;)Z",
                ),
                (
                    "getPassivationCapableBean",
                    "(Ljava/lang/String;)Ljakarta/enterprise/inject/spi/Bean;",
                ),
                (
                    "validate",
                    "(Ljakarta/enterprise/inject/spi/InjectionPoint;)V",
                ),
                (
                    "createInjectionPoint",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedField;)Ljakarta/enterprise/inject/spi/InjectionPoint;",
                ),
                (
                    "createInjectionPoint",
                    "(Ljakarta/enterprise/inject/spi/AnnotatedParameter;)Ljakarta/enterprise/inject/spi/InjectionPoint;",
                ),
                (
                    "getInjectableReference",
                    "(Ljakarta/enterprise/inject/spi/InjectionPoint;Ljakarta/enterprise/context/spi/CreationalContext;)Ljava/lang/Object;",
                ),
                (
                    "createAnnotatedType",
                    "(Ljava/lang/Class;)Ljakarta/enterprise/inject/spi/AnnotatedType;",
                ),
                (
                    "getStereotypeDefinition",
                    "(Ljava/lang/Class;)Ljava/util/Set;",
                ),
                (
                    "getInterceptorBindingDefinition",
                    "(Ljava/lang/Class;)Ljava/util/Set;",
                ),
                ("isPassivatingScope", "(Ljava/lang/Class;)Z"),
                (
                    "areQualifiersEquivalent",
                    "(Ljava/lang/annotation/Annotation;Ljava/lang/annotation/Annotation;)Z",
                ),
                (
                    "areInterceptorBindingsEquivalent",
                    "(Ljava/lang/annotation/Annotation;Ljava/lang/annotation/Annotation;)Z",
                ),
                (
                    "getQualifierHashCode",
                    "(Ljava/lang/annotation/Annotation;)I",
                ),
                (
                    "getInterceptorBindingHashCode",
                    "(Ljava/lang/annotation/Annotation;)I",
                ),
            ],
            Creation => context::signatures(CreationalContext),
            SeContainer | SeContainerInitializer => se::signatures(class),
            SpiInvocation | InvocationContext => &[
                ("getTarget", GET),
                ("getTimer", GET),
                ("getMethod", "()Ljava/lang/reflect/Method;"),
                ("getConstructor", "()Ljava/lang/reflect/Constructor;"),
                ("getParameters", "()[Ljava/lang/Object;"),
                ("setParameters", "([Ljava/lang/Object;)V"),
                ("getContextData", "()Ljava/util/Map;"),
                ("proceed", GET),
                ("getInterceptorBindings", "()Ljava/util/Set;"),
                (
                    "getInterceptorBinding",
                    "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
                ),
                (
                    "getInterceptorBindings",
                    "(Ljava/lang/Class;)Ljava/util/Set;",
                ),
            ],
            Conversation | ConversationProxy => conversation::METHODS,
            SyntheticComponents
            | SyntheticBeanBuilder
            | SyntheticObserverBuilder
            | SyntheticEventContext
            | SyntheticEventMetadata
            | Parameters
            | Messages
            | MetaAnnotations
            | ClassConfig
            | FieldConfig
            | MethodConfig
            | BuildFieldInfo
            | BuildMethodInfo
            | BuildClassInfo
            | ParameterConfig
            | BuildAnnotationInfo
            | BuildInterceptorInfo
            | BuildObserverInfo
            | BuildClassType
            | BuildParameterizedType
            | BuildBeanInfo
            | BuildScopeInfo
            | BuildParameterInfo => &[],
            ScannedClasses => &[("add", "(Ljava/lang/String;)V")],
            RequestContextController | Controller => &[("activate", "()Z"), ("deactivate", "()V")],
            Context | AlterableContext | Contextual | CreationalContext => {
                context::signatures(class)
            }
            Instance | View | Current => &[
                (
                    "select",
                    "([Ljava/lang/annotation/Annotation;)Ljakarta/enterprise/inject/Instance;",
                ),
                (
                    "select",
                    "(Ljakarta/enterprise/util/TypeLiteral;[Ljava/lang/annotation/Annotation;)Ljakarta/enterprise/inject/Instance;",
                ),
                ("isResolvable", "()Z"),
                ("destroy", "(Ljava/lang/Object;)V"),
                ("getHandle", "()Ljakarta/enterprise/inject/Instance$Handle;"),
                ("handles", "()Ljava/lang/Iterable;"),
                ("stream", "()Ljava/util/stream/Stream;"),
                ("handlesStream", "()Ljava/util/stream/Stream;"),
                ("isAmbiguous", "()Z"),
                ("isUnsatisfied", "()Z"),
                (
                    "select",
                    "(Ljava/lang/Class;[Ljava/lang/annotation/Annotation;)Ljakarta/enterprise/inject/Instance;",
                ),
            ],
            Handle | LazyHandle => &[
                ("get", GET),
                ("getBean", "()Ljakarta/enterprise/inject/spi/Bean;"),
                ("destroy", "()V"),
                ("close", "()V"),
            ],
            Point | TypeSite | FieldSite | ParameterSite | MethodSite | ConstructorSite => {
                points::api(class)
            }
            BeanMetadata => &handles::BEAN_API[2..],
            SerializedBean | SerializedManager => &[("readResolve", GET)],
            InterceptorDescriptor | DecoratorDescriptor | BeanDescriptor => handles::BEAN_API,
            HandleView => &[("iterator", ITER)],
            HandleCursor | Cursor => &[("hasNext", "()Z"), ("next", GET)],
        };
        api.iter()
            .copied()
            .chain([("getBeanManager", "()Ljakarta/enterprise/inject/spi/BeanManager;")]
                .into_iter().filter(move |_| class == Current))
            .chain([("unjwActiveBeans", GET)].into_iter().filter(move |_| class == View))
            .chain(
                [("writeReplace", GET)]
                    .into_iter()
                    .filter(move |_| matches!(class, BeanMetadata | CdiManager)),
            )
            .chain(
                [("equals", "(Ljava/lang/Object;)Z"), ("hashCode", "()I")]
                    .into_iter()
                    .filter(move |_| matches!(class, BeanMetadata | BeanDescriptor)),
            )
            .chain(
                [("get", GET), ("iterator", ITER)]
                    .into_iter()
                    .filter(move |_| matches!(class, View | Current)),
            )
            .chain(
                match class {
                    InterceptorDescriptor => Some(spi::Class::Interceptor),
                    DecoratorDescriptor => Some(spi::Class::Decorator),
                    ResolvedObserver => Some(spi::Class::ObserverMethod),
                    MemberFactory => Some(spi::Class::ProducerFactory),
                    MemberProducer | ConfiguredProducer => Some(spi::Class::Producer),
                    ProducerConfig => Some(spi::Class::ProducerConfigurator),
                    BeanConfig => Some(spi::Class::BeanConfigurator),
                    PointConfig => Some(spi::Class::InjectionPointConfigurator),
                    TargetFactory => Some(spi::Class::InjectionTargetFactory),
                    TargetView => Some(spi::Class::InjectionTarget),
                    PhaseEvent(phase) => Some(phase),
                    Attributes | CreatedBean => Some(spi::Class::BeanAttributes),
                    CdiManager => Some(spi::Class::BeanContainer),
                    Messages => Some(spi::Class::BceMessages),
                    MetaAnnotations => Some(spi::Class::BceMetaAnnotations),
                    SyntheticComponents => Some(spi::Class::BceSyntheticComponents),
                    SyntheticBeanBuilder => Some(spi::Class::BceSyntheticBeanBuilder),
                    SyntheticObserverBuilder => Some(spi::Class::BceSyntheticObserverBuilder),
                    SyntheticEventContext => Some(spi::Class::EventContext),
                    SyntheticEventMetadata => Some(spi::Class::EventMetadata),
                    Parameters => Some(spi::Class::BceParameters),
                    ClassConfig => Some(spi::Class::BceClassConfig),
                    FieldConfig => Some(spi::Class::BceFieldConfig),
                    MethodConfig => Some(spi::Class::BceMethodConfig),
                    ParameterConfig => Some(spi::Class::BceParameterConfig),
                    BuildInterceptorInfo => Some(spi::Class::BceBeanInfo),
                    BuildAnnotationInfo => Some(spi::Class::ModelAnnotationInfo),
                    BuildObserverInfo => Some(spi::Class::BceObserverInfo),
                    BuildClassType => Some(spi::Class::ModelClassType),
                    BuildParameterizedType => Some(spi::Class::ModelParameterizedType),
                    BuildBeanInfo => Some(spi::Class::BceBeanInfo),
                    BuildScopeInfo => Some(spi::Class::BceScopeInfo),
                    BuildParameterInfo => Some(spi::Class::ModelParameterInfo),
                    BuildFieldInfo => Some(spi::Class::ModelFieldInfo),
                    BuildMethodInfo => Some(spi::Class::ModelMethodInfo),
                    BuildClassInfo => Some(spi::Class::ModelClassInfo),
                    _ => None,
                }
                .into_iter()
                .flat_map(spi::Method::signatures)
                .filter(move |&(name, desc)| match class {
                    CdiManager => {
                        manager::is_role_query(name)
                            || matches!(
                                name,
                                "createInstance"
                                    | "resolveObserverMethods"
                                    | "isMatchingBean"
                                    | "isMatchingEvent"
                                    | "getContext"
                                    | "getContexts"
                                    | "createCreationalContext"
                                    | "getReference"
                                    | "getBeans"
                                    | "resolve"
                                    | "getEvent"
                            )
                    }
                    TargetFactory => name != "configure",
                    MetaAnnotations => name != "addContext",
                    BuildAnnotationInfo => name == "declaration",
                    BuildObserverInfo => name != "qualifiers",
                    BuildClassType => name == "declaration",
                    BuildParameterizedType => name == "genericClass",
                    BuildBeanInfo | BuildInterceptorInfo => matches!(
                        name,
                        "scope"
                            | "name"
                            | "declaringClass"
                            | "isClassBean"
                            | "isProducerMethod"
                            | "isProducerField"
                            | "isSynthetic"
                            | "producerMethod"
                            | "producerField"
                            | "isAlternative"
                            | "priority"
                            | "isInterceptor"
                    ),
                    BuildParameterInfo => matches!(name, "name" | "declaringMethod"),
                    BuildFieldInfo | BuildMethodInfo if name == "declaringClass" => true,
                    BuildMethodInfo | MethodConfig if name == "parameters" => true,
                    BuildClassInfo | BuildFieldInfo | BuildMethodInfo => matches!(
                        name,
                        "name"
                            | "isConstructor"
                            | "isStatic"
                            | "isAbstract"
                            | "isFinal"
                            | "modifiers"
                            | "isInterface"
                            | "isEnum"
                            | "isAnnotation"
                    ),
                    ClassConfig | FieldConfig | MethodConfig | ParameterConfig => {
                        name == "info"
                            || name == "addAnnotation" && desc.starts_with("(Ljava/lang/Class;)")
                    }
                    _ => true,
                }),
            )
            .chain(
                spi::Method::signatures(spi::Class::ProcessBean).filter(move |_| {
                    matches!(
                        class,
                        PhaseEvent(
                            spi::Class::ProcessManagedBean
                                | spi::Class::ProcessProducerField
                                | spi::Class::ProcessProducerMethod
                        )
                    )
                }),
            )
            .chain(spi::Method::signatures(spi::Class::ProcessAnnotatedType).filter(move |_| {
                class == PhaseEvent(spi::Class::ProcessSyntheticAnnotatedType)
            }))
            .chain(spi::Method::signatures(spi::Class::Bean).filter(move |_| class == CreatedBean))
            .chain(
                spi::Method::signatures(spi::Class::BceInterceptorInfo).filter(
                    move |&(name, _)| class == BuildInterceptorInfo && name != "isInterceptor",
                ),
            )
            .chain(points::ANNOTATED.iter().copied().filter(move |_| {
                matches!(
                    class,
                    TypeSite | FieldSite | ParameterSite | ConstructorSite | MethodSite
                )
            }))
    }
    pub(super) fn find(class: Class, n: &str, d: &str) -> Option<Self> {
        Self::signatures(class)
            .find(|&(a, b)| (n, d) == (a, b))
            .map(|(a, b)| Self(class, a, b))
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        if matches!(self.0, SeContainer | SeContainerInitializer) {
            return se::access(self.1);
        }
        if self.0 == InvocationContext
            && matches!(self.1, "getInterceptorBinding" | "getInterceptorBindings")
        {
            return PUBLIC;
        }
        if matches!(
            (self.0, self.1),
            (View, "unjwActiveBeans")
                | (BeanMetadata | CdiManager, "writeReplace")
                | (SerializedBean | SerializedManager, "readResolve")
        ) {
            return crate::java::classfile::PRIVATE;
        }
        let mut flags = PUBLIC;
        if matches!(
            self.0,
            InvocationContext
                | Conversation
                | RequestContextController
                | Context
                | AlterableContext
                | Contextual
                | CreationalContext
                | Handle
        ) || (self.0 == Instance
            && !matches!(self.1, "isResolvable" | "stream" | "handlesStream"))
        {
            flags |= ABSTRACT
        }
        if self.1 == "select" {
            flags |= 0x80
        }
        flags
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let Self(owner, n, descriptor) = self;
        if matches!(owner, SeContainer | SeContainerInitializer) {
            return se::emit(n, class, l, code);
        }
        if matches!(
            owner,
            SyntheticComponents
                | SyntheticBeanBuilder
                | SyntheticObserverBuilder
                | SyntheticEventContext
                | SyntheticEventMetadata
                | Parameters
        ) {
            return synthesis::emit(self, class, l, code);
        }
        if owner == InvocationContext && self.access() & ABSTRACT == 0 {
            return bindings::emit(class, n, descriptor, l, code);
        }
        let c = &mut code;
        let mut locals = vec![];
        let array = l.classes.load("[Ljava/lang/Object;")?;
        match (owner, n) {
            (Current, "getBeanManager") => field(class, 0, 0, c),
            (Current, _) => {
                field(class, 1, 0, c);
                // All Instance arguments are single-slot references.
                let argc = match n {
                    "select" if descriptor.starts_with("([") => 1,
                    "select" => 2,
                    "destroy" => 1,
                    _ => 0,
                };
                for index in 1..=argc {
                    c.push(W::LocalGet(index));
                }
                c.push(W::Call(virtual_call(B(Instance), n, descriptor, l)?));
            }
            (BeanConfig, _) => bean_config::verify(n, descriptor, class, l, c)?,
            (PointConfig, _) => configuration::point::emit(n, descriptor, class, l, c)?,
            (ProducerConfig | ConfiguredProducer, _) => configuration::emit(n, class, l, c)?,
            (PhaseEvent(_), _) => {
                // Container lifecycle methods are only legal during notification.
                field(class, 1, 0, c);
                c.push(W::If(E));
                throw(Builtin::IllegalStateException, l, c);
                c.push(W::End);
                if owner == PhaseEvent(spi::Class::AfterBeanDiscovery)
                    && n == "addBean" && descriptor.starts_with("()")
                {
                    bean_config::begin(class, l, c);
                } else if n == "addAnnotatedType"
                    && descriptor.starts_with("(Ljakarta/enterprise/inject/spi/AnnotatedType;")
                {
                    locals = annotated::register(array, l, c)?;
                } else if owner == PhaseEvent(spi::Class::AfterBeanDiscovery) && n == "getAnnotatedType" {
                    locals = annotated::lookup(array, l, c)?;
                } else if owner == PhaseEvent(spi::Class::AfterBeanDiscovery) && n == "getAnnotatedTypes" {
                    locals = annotated::list(owner, class, array, l, c)?;
                } else if n == "getSource" && owner == PhaseEvent(spi::Class::ProcessSyntheticAnnotatedType) {
                    field(class, 2, 0, c);
                } else if n == "getAnnotatedType" && matches!(owner, PhaseEvent(
                    spi::Class::ProcessAnnotatedType | spi::Class::ProcessSyntheticAnnotatedType
                )) {
                    field(class, 0, 0, c);
                } else if matches!(
                    n,
                    "getAnnotated"
                        | "getInjectionPoint"
                        | "getAnnotatedType"
                        | "getAnnotatedMember"
                        | "getAnnotatedBeanClass"
                        | "getAnnotatedProducerField"
                        | "getAnnotatedProducerMethod"
                ) {
                    field(class, 2, 0, c);
                } else if matches!(n, "getBean" | "getBeanAttributes") {
                    field(class, 3, 0, c);
                } else if matches!(n, "getProducer" | "getInjectionTarget") {
                    configuration::current(class, l, c);
                } else if matches!(n, "setInjectionPoint" | "configureInjectionPoint") {
                    locals = configuration::point::event(n, class, l, c)?;
                } else if n == "setInjectionTarget" {
                    configuration::replace(class, l, c);
                } else if matches!(n, "setProducer" | "configureProducer") {
                    configuration::event(n, class, l, c)?;
                } else if n == "getAnnotatedDisposedParameter" {
                    field(class, 4, 0, c);
                } else if n == "addScope" {
                    super::servlet::deployment::injection::kinds::add_scope(l, c)?;
                } else if n == "addContext" {
                    locals = manager::contexts::register(class, l, c)?;
                } else if matches!(n, "addDeploymentProblem" | "addDefinitionError") {
                    nonnull(1, l, c);
                    field(class, 0, 0, c);
                    c.extend([
                        W::RefIsNull,
                        W::If(E),
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(1),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: 0,
                        },
                        W::End,
                    ]);
                } else {
                    throw(Builtin::UnsupportedOperationException, l, c);
                }
            }
            (Instance, "isResolvable") => {
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(B(Instance), "isUnsatisfied", "()Z", l)?),
                    W::If(E),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::Call(virtual_call(B(Instance), "isAmbiguous", "()Z", l)?),
                    W::I32Eqz,
                ]);
            }
            (View | Instance, "stream" | "handlesStream") => handles::stream(n, class, l, c)?,
            (MethodConfig | BuildMethodInfo, "parameters")
            | (BuildInterceptorInfo, "interceptorBindings") => {
                use crate::wasm::archive_runtime::Import;
                let bindings = owner == BuildInterceptorInfo;
                let parameter = match owner {
                    MethodConfig => ParameterConfig,
                    BuildInterceptorInfo => BuildAnnotationInfo,
                    _ => BuildParameterInfo,
                };
                let layout = l.builtin_instance(B(parameter));
                locals.extend([PAYLOAD, I, I]);
                field(class, 0, 0, c);
                c.extend([
                    W::I32Const(if bindings { 23 } else { 3 }),
                    W::Call(l.import(Import::CdiTargetInfo)),
                    W::LocalTee(2),
                    W::ArrayNewDefault(array),
                    W::LocalSet(1),
                    W::Block(E),
                    W::Loop(E),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(1),
                    cast(array),
                    W::LocalGet(3),
                ]);
                field(class, 0, 0, c);
                c.push(W::LocalGet(3));
                if bindings {
                    c.extend([
                        W::I32Const(24),
                        W::I32Add,
                        W::Call(l.import(Import::CdiTargetInfo)),
                    ]);
                } else {
                    c.push(W::Call(l.import(Import::CdiParameter)));
                }
                c.extend([
                    W::StructNew(layout),
                    W::ArraySet(array),
                    W::LocalGet(3),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(3),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(1),
                    W::Call(super::instant::static_call(
                        class,
                        Builtin::by_name("java/util/List").unwrap(),
                        "of",
                        "([Ljava/lang/Object;)Ljava/util/List;",
                        l,
                    )?),
                ]);
            }
            (BuildFieldInfo | BuildMethodInfo, "declaringClass") => {
                field(class, 0, 0, c);
                c.extend([
                    W::I32Const(5),
                    W::Call(l.import(crate::wasm::archive_runtime::Import::CdiTargetInfo)),
                    W::StructNew(l.builtin_instance(B(BuildClassInfo))),
                ]);
            }
            (BuildParameterInfo, "declaringMethod") => {
                field(class, 0, 0, c);
                c.extend([
                    W::I32Const(4),
                    W::Call(l.import(crate::wasm::archive_runtime::Import::CdiTargetInfo)),
                    W::StructNew(l.builtin_instance(B(BuildMethodInfo))),
                ]);
            }
            (ClassConfig | FieldConfig | MethodConfig | ParameterConfig, "info") => {
                let info = match owner {
                    ClassConfig => BuildClassInfo,
                    FieldConfig => BuildFieldInfo,
                    ParameterConfig => BuildParameterInfo,
                    _ => BuildMethodInfo,
                };
                field(class, 0, 0, c);
                c.push(W::StructNew(l.builtin_instance(B(info))));
            }
            (
                BuildAnnotationInfo | BuildObserverInfo | BuildClassType | BuildParameterizedType,
                _,
            ) => {
                registration::emit(owner, n, class, l, c)?;
            }
            (BuildScopeInfo | BuildBeanInfo | BuildInterceptorInfo, _)
                if n != "name" || owner == BuildScopeInfo =>
            {
                registration::emit(owner, n, class, l, c)?;
            }
            (
                BuildClassInfo | BuildFieldInfo | BuildMethodInfo | BuildParameterInfo
                | BuildBeanInfo | BuildInterceptorInfo,
                operation,
            ) => {
                use crate::wasm::archive_runtime::Import;
                field(class, 0, 0, c);
                let query = match operation {
                    "name" => 0,
                    "isConstructor" => 2,
                    _ => 1,
                };
                c.extend([W::I32Const(query), W::Call(l.import(Import::CdiTargetInfo))]);
                if operation == "name" {
                    let chars = l.classes.load("[C")?;
                    if matches!(owner, BuildBeanInfo | BuildInterceptorInfo) {
                        locals.push(I);
                        c.extend([
                            W::LocalTee(2),
                            W::I32Const(-1),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                            W::RefNull(super::link::NULL_REF),
                            W::Return,
                            W::End,
                            W::LocalGet(2),
                        ]);
                    }
                    locals.insert(0, PAYLOAD);
                    c.extend([W::ArrayNewDefault(chars), W::LocalSet(1)]);
                    field(class, 0, 0, c);
                    c.extend([
                        W::LocalGet(1),
                        cast(chars),
                        W::Call(l.import(Import::CdiTargetName)),
                        W::LocalGet(1),
                        W::StructNew(l.runtime_string()),
                    ]);
                } else if !matches!(operation, "modifiers" | "isConstructor") {
                    use crate::java::classfile::{ANNOTATION, ENUM, STATIC};
                    let flag = match operation {
                        "isStatic" => STATIC,
                        "isFinal" => FINAL,
                        "isAbstract" => ABSTRACT,
                        "isEnum" => ENUM,
                        "isInterface" => INTERFACE,
                        "isAnnotation" => ANNOTATION,
                        _ => unreachable!(),
                    };
                    c.extend([W::I32Const(flag.into()), W::I32And, W::I32Eqz, W::I32Eqz]);
                }
            }
            (
                MetaAnnotations | ClassConfig | FieldConfig | MethodConfig | ParameterConfig,
                operation,
            ) => {
                use crate::wasm::archive_runtime::Import;
                nonnull(1, l, c);
                if owner != MetaAnnotations {
                    field(class, 0, 0, c);
                } else {
                    c.push(W::I32Const(match operation {
                        "addQualifier" => 0,
                        "addStereotype" => 1,
                        "addInterceptorBinding" => 2,
                        _ => unreachable!(),
                    }));
                }
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getName",
                        "()Ljava/lang/String;",
                        l,
                    )?),
                ]);
                let chars = l.classes.load("[C")?;
                c.extend(super::standard::backing(l.runtime_string(), chars));
                if owner != MetaAnnotations {
                    c.extend([W::Call(l.import(Import::CdiMetaAdd)), W::LocalGet(0)]);
                } else {
                    c.extend([
                        W::Call(l.import(Import::CdiMetaRegister)),
                        W::StructNew(l.builtin_instance(B(ClassConfig))),
                    ]);
                }
            }
            (Messages, level) => {
                nonnull(1, l, c);
                c.push(W::I32Const(match level {
                    "info" => 0,
                    "warn" => 1,
                    "error" => 2,
                    _ => unreachable!(),
                }));
                c.push(W::LocalGet(1));
                if descriptor == "(Ljava/lang/Exception;)V" {
                    locals.push(PAYLOAD);
                    c.extend([
                        W::Call(virtual_call(
                            Builtin::Throwable,
                            "getMessage",
                            "()Ljava/lang/String;",
                            l,
                        )?),
                        W::LocalTee(2),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                        W::Call(super::concat::word("java.lang.Exception", l)),
                        W::Else,
                        W::LocalGet(2),
                        W::End,
                    ]);
                }
                let chars = l.classes.load("[C")?;
                c.extend(super::standard::backing(l.runtime_string(), chars));
                c.push(W::Call(
                    l.import(crate::wasm::archive_runtime::Import::CdiMessage),
                ));
            }
            (ScannedClasses, "add") => {
                nonnull(1, l, c);
                let chars = l.classes.load("[C")?;
                c.extend(super::standard::text(1, l.runtime_string(), chars));
                c.push(W::Call(
                    l.import(crate::wasm::archive_runtime::Import::CdiScannedAdd),
                ));
            }
            (ConversationProxy, _) => return conversation::emit(n, descriptor, l, code),
            (Controller, _) => return control::emit(n, l, code),
            (
                InvocationContext
                | Conversation
                | RequestContextController
                | Context
                | AlterableContext
                | Contextual
                | CreationalContext
                | Instance
                | Handle,
                _,
            ) => c.push(W::Unreachable),
            (Point | TypeSite | FieldSite | ParameterSite | MethodSite | ConstructorSite, _) => {
                locals = points::emit(owner, n, descriptor, class, l, c)?;
            }
            (CdiManager, "writeReplace") => {
                // The second field holds a cached lookup view shared across
                // callers. Only the archive selection belongs in the stream.
                field(class, 0, 0, c);
                c.push(W::StructNew(l.builtin_instance(B(SerializedManager))));
            }
            (SerializedManager, "readResolve") => handles::read_manager(class, l, c),
            (
                ScopeContext | CdiManager | Creation | ResolvedObserver | SpiInvocation
                | Attributes | TargetFactory | TargetView | MemberFactory | MemberProducer
                | CreatedBean,
                _,
            ) => {
                locals = manager::emit(owner, n, descriptor, class, l, c)?;
            }
            (BeanMetadata, "writeReplace") => {
                handles::write_metadata(class, l, c);
                locals.push(PAYLOAD);
            }
            (SerializedBean, "readResolve") => {
                handles::read_metadata(class, l, c)?;
                locals.push(PAYLOAD);
            }
            (BeanMetadata, _) | (BeanDescriptor, "equals" | "hashCode") => {
                handles::metadata(owner, n, descriptor, class, l, c)?;
            }
            (DecoratorDescriptor, "getDelegateType") => field(class, 15, 0, c),
            (DecoratorDescriptor, "getDelegateQualifiers") => field(class, 16, 0, c),
            (DecoratorDescriptor, "getDecoratedTypes") => field(class, 17, 0, c),
            (DecoratorDescriptor, "get" | "create") => throw(Builtin::CreationException, l, c),
            (InterceptorDescriptor, "getInterceptorBindings" | "intercepts" | "intercept") => {
                locals = manager::emit(owner, n, descriptor, class, l, c)?;
            }
            (DecoratorDescriptor | InterceptorDescriptor, _) => {
                locals = handles::emit(BeanDescriptor, n, class, array, l, c)?;
            }
            (BeanDescriptor | LazyHandle, _) | (View, "destroy" | "handles") => {
                locals = handles::emit(owner, n, class, array, l, c)?;
            }
            (View, "unjwActiveBeans") => {
                let bean = l.builtin_instance(B(BeanDescriptor));
                locals = bean_config::compact(class, array, bean, c);
            }
            (View, "isUnsatisfied" | "isAmbiguous" | "isResolvable") => {
                field(class, 1, 0, c);
                match n {
                    "isUnsatisfied" => c.push(W::I32Eqz),
                    "isAmbiguous" => c.extend([W::I32Const(1), W::I32GtU]),
                    _ => c.extend([W::I32Const(1), W::I32Eq]),
                }
            }
            (View | HandleView, "iterator") => {
                field(class, 0, 0, c);
                field(class, 1, 0, c);
                c.push(W::I32Const(0));
                if owner == View {
                    c.push(W::LocalGet(0));
                } else {
                    field(class, 2, 0, c);
                }
                c.extend([W::StructNew(l.builtin_instance(B(if owner == View {
                    Cursor
                } else {
                    HandleCursor
                })))]);
            }
            (Cursor | HandleCursor, "hasNext") => {
                field(class, 2, 0, c);
                field(class, 1, 0, c);
                c.push(W::I32LtU);
            }
            (View, "get" | "getHandle") | (Cursor | HandleCursor, "next") => {
                if owner == View {
                    field(class, 1, 0, c);
                    c.extend([W::I32Eqz, W::If(E)]);
                    throw(Builtin::UnsatisfiedResolutionException, l, c);
                    c.push(W::End);
                    field(class, 1, 0, c);
                    c.extend([W::I32Const(1), W::I32GtU, W::If(E)]);
                    throw(Builtin::AmbiguousResolutionException, l, c);
                    c.push(W::End);
                    field(class, 0, 0, c);
                    c.extend([cast(array), W::I32Const(0)]);
                } else {
                    field(class, 2, 0, c);
                    field(class, 1, 0, c);
                    c.extend([W::I32GeU, W::If(E)]);
                    throw(Builtin::NoSuchElementException, l, c);
                    c.push(W::End);
                    field(class, 0, 0, c);
                    c.push(cast(array));
                    field(class, 2, 0, c);
                    c.extend([W::LocalGet(0), cast(class)]);
                    field(class, 2, 0, c);
                    c.extend([
                        W::I32Const(1),
                        W::I32Add,
                        W::StructSet {
                            struct_type_index: class,
                            field_index: 2,
                        },
                    ]);
                }
                c.extend([
                    W::ArrayGet(array),
                    cast(array),
                    W::I32Const(0),
                    W::ArrayGet(array),
                ]);
                let handle = n == "getHandle" || owner == HandleCursor;
                if handle {
                    c.extend([W::RefNull(super::link::NULL_REF), W::I32Const(0)]);
                }
                if owner == View {
                    c.push(W::LocalGet(0));
                } else {
                    field(class, 3, 0, c);
                }
                if handle {
                    c.push(W::StructNew(l.builtin_instance(B(LazyHandle))));
                } else {
                    c.push(W::Call(l.cdi_lookup()));
                }
            }
            (View, "select") => {
                nonnull(1, l, c);
                let extras = l.classes.load("[Ljava/lang/annotation/Annotation;")?;
                // A subsequent explicit selection replaces an implicit
                // @Default, but keeps the type restriction of its parent.
                field(class, 6, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(3),
                    W::LocalSet(0),
                    W::End,
                ]);
                let qualifier_only = descriptor.starts_with("([");
                let literal = descriptor.starts_with("(Ljakarta/enterprise/util/");
                // Keep the reflected selection type separate from the literal
                // subclass mirror used by the candidate matcher.
                if qualifier_only {
                    field(class, 4, 0, c);
                } else {
                    c.push(W::LocalGet(1));
                    if literal {
                        c.push(W::Call(virtual_call(
                            Builtin::CdiLiteral(super::cdiliteral::Class::TypeLiteral),
                            "getType",
                            "()Ljava/lang/reflect/Type;",
                            l,
                        )?));
                    }
                }
                c.push(W::LocalSet(11));
                if qualifier_only {
                    locals.push(PAYLOAD);
                    c.extend([W::LocalGet(1), W::LocalSet(2)]);
                } else {
                    nonnull(2, l, c);
                    if literal {
                        c.extend([
                            W::LocalGet(1),
                            W::Call(virtual_call(
                                Builtin::Object,
                                "getClass",
                                "()Ljava/lang/Class;",
                                l,
                            )?),
                            W::LocalSet(1),
                        ]);
                    }
                }
                // Qualifier history belongs to the selection even when it
                // contains no beans. A child must never change its parent.
                c.push(W::LocalGet(2));
                field(class, 3, 0, c);
                c.extend([W::Call(l.merge_cdi_qualifiers()), W::LocalSet(10)]);
                // Locals 8 and 9 hold the first matching group and its size.
                locals.extend([PAYLOAD, I, I, PAYLOAD, I, I, I, PAYLOAD, PAYLOAD]);
                field(class, 2, 0, c);
                c.extend([
                    W::ArrayNewDefault(array),
                    W::LocalSet(3),
                    W::Block(E),
                    W::Loop(E),
                    W::LocalGet(4),
                ]);
                field(class, 2, 0, c);
                c.extend([W::I32GeU, W::BrIf(1)]);
                field(class, 0, 0, c);
                c.extend([
                    cast(array),
                    W::LocalGet(4),
                    W::ArrayGet(array),
                    W::LocalSet(6),
                ]);
                if qualifier_only {
                    c.push(W::I32Const(1));
                } else {
                    if !literal {
                        c.extend([
                            W::LocalGet(1),
                            W::LocalGet(6),
                            cast(array),
                            W::I32Const(1),
                            W::ArrayGet(array),
                            W::Call(virtual_call(
                                Builtin::Class,
                                "isAssignableFrom",
                                "(Ljava/lang/Class;)Z",
                                l,
                            )?),
                        ]);
                    }
                    let bean = l.builtin_instance(B(BeanDescriptor));
                    c.extend([
                        W::LocalGet(1),
                        W::LocalGet(6),
                        cast(array),
                        W::I32Const(0),
                        W::ArrayGet(array),
                        cast(bean),
                        W::StructGet {
                            struct_type_index: bean,
                            field_index: 11,
                        },
                        W::Call(l.instance_type_check(literal)),
                    ]);
                    if !literal {
                        c.push(W::I32And);
                    }
                }
                c.extend([
                    W::If(E),
                    W::I32Const(0),
                    W::LocalSet(7),
                    W::Block(E),
                    W::Loop(E),
                    W::LocalGet(7),
                    W::LocalGet(2),
                    cast(extras),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(6),
                    cast(array),
                    W::I32Const(2),
                    W::ArrayGet(array),
                    W::LocalGet(2),
                    cast(extras),
                    W::LocalGet(7),
                    W::ArrayGet(extras),
                    W::Call(virtual_call(
                        Builtin::by_name("java/util/function/Predicate").unwrap(),
                        "test",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::I32Eqz,
                    W::BrIf(2),
                    W::LocalGet(7),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(7),
                    W::Br(0),
                    W::End,
                    W::End,
                    // A stable filter preserves the rank ordering. The first
                    // match establishes the winning group of the new view.
                    W::LocalGet(6),
                    cast(array),
                    W::I32Const(3),
                    W::ArrayGet(array),
                    W::RefCastNonNull(wasm_encoder::HeapType::I31),
                    W::I31GetU,
                    W::LocalSet(7),
                    W::LocalGet(5),
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(7),
                    W::LocalSet(8),
                    W::End,
                    W::LocalGet(9),
                    W::LocalGet(7),
                    W::LocalGet(8),
                    W::I32Eq,
                    // Group zero selects every alternative, excluding ordinary beans.
                    W::LocalGet(8),
                    W::I32Eqz,
                    W::LocalGet(7),
                    W::I32Const(0x3fff_ffff),
                    W::I32Ne,
                    W::I32And,
                    W::I32Or,
                    W::I32Add,
                    W::LocalSet(9),
                    W::LocalGet(3),
                    cast(array),
                    W::LocalGet(5),
                    W::LocalGet(6),
                    W::ArraySet(array),
                    W::LocalGet(5),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(5),
                    W::End,
                    W::LocalGet(4),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(4),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(3),
                    W::LocalGet(9),
                    W::LocalGet(5),
                    W::LocalGet(10),
                    W::LocalGet(11),
                ]);
                field(class, 5, 0, c);
                c.extend([W::RefNull(super::link::NULL_REF), W::StructNew(class)]);
                // An injected Instance carries its injection point qualifiers
                // (including explicit @Any). Only programmatic lookup starts
                // with an empty history. Apply @Default to that result without
                // excluding qualified beans from a later select(@Any).
                c.extend([
                    W::LocalSet(3),
                    W::LocalGet(10),
                    cast(extras),
                    W::ArrayLen,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(3),
                ]);
                super::cdiliteral::emit_constant(
                    super::cdiliteral::Class::DefaultLiteral,
                    "INSTANCE",
                    l,
                    c,
                )?;
                c.extend([
                    W::ArrayNewFixed {
                        array_type_index: extras,
                        array_size: 1,
                    },
                    W::Call(virtual_call(
                        B(Instance),
                        "select",
                        "([Ljava/lang/annotation/Annotation;)Ljakarta/enterprise/inject/Instance;",
                        l,
                    )?),
                    W::LocalTee(6),
                    cast(class),
                    W::LocalGet(3),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: 6,
                    },
                    W::LocalGet(6),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                ]);
            }
            _ => unreachable!(),
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}
