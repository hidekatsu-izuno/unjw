//! JMX contracts and the archive's in-process dynamic MBean server.

mod attribute_info;
mod attribute_list;
mod client;
pub(in crate::wasm::bytecode) mod delegate;
mod descriptor;
mod errors;
pub(in crate::wasm::bytecode) mod metadata;
pub(in crate::wasm::bytecode) mod model;
pub(in crate::wasm::bytecode) mod monitor;
pub(in crate::wasm::bytecode) mod notifications;
pub(in crate::wasm::bytecode) mod openmbean;
mod operation_info;
mod query;
mod registry;
pub(in crate::wasm::bytecode) mod relation;
mod remote;
mod service_url;
mod standard;
mod timer;
mod values;
pub(in crate::wasm::bytecode) mod wire;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, FINAL, INTERFACE, PROTECTED, PUBLIC, STATIC},
    wasm::bytecode::{
        collections,
        exceptions::{Builtin, PAYLOAD},
        link::Linker,
    },
};

use super::{Class as Management, LanguageClass};

// Only the JDK's named empty arrays are shared. Nonempty metadata
// remains defensively copied and explicit broadcaster arrays stay distinct.
#[derive(Clone, Copy)]
enum EmptyArray {
    Parameters,
    Types,
    Notifications,
}

impl EmptyArray {
    fn emit<R: Read + Seek>(self, ty: u32, l: &mut Linker<R>, code: &mut Vec<W<'static>>) {
        use crate::wasm::bytecode::Value;
        let slot = self as usize;
        let global = l.jmx_empty_arrays[slot].unwrap_or_else(|| {
            let name = match self {
                Self::Parameters => "javax/management/MBeanParameterInfo/NO_PARAMS",
                Self::Types => "javax/management/MBeanNotificationInfo/NO_TYPES",
                Self::Notifications => {
                    "javax/management/NotificationBroadcasterSupport/NO_NOTIFICATION_INFO"
                }
            };
            let id = l.builtin_global(name, Value::Ref(ty));
            l.jmx_empty_arrays[slot] = Some(id);
            id
        });
        code.extend([
            W::GlobalGet(global),
            W::RefIsNull,
            W::If(wasm_encoder::BlockType::Empty),
            W::ArrayNewFixed {
                array_type_index: ty,
                array_size: 0,
            },
            W::GlobalSet(global),
            W::End,
            W::GlobalGet(global),
        ]);
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    Open(openmbean::Class),
    Monitor(monitor::Class),
    Relation(relation::Class),
    Model(model::Class),
    Wire(wire::Class),
    JmxApi,
    ClientHandler,
    QueryApi,
    QueryEval,
    ValueExp,
    StringExp,
    AttributeExp,
    QualifiedExp,
    ClassExp,
    ScalarExp,
    TruthExp,
    ArithmeticExp,
    RelationalExp,
    PredicateExp,
    LoaderRepo,
    PrivateLoader,
    DefaultRepo,
    LegacyRepo,
    RepoImpl,
    ServerFactory,
    ServerBuilder,
    ServerInput,
    ServerDelegate,
    DelegateMBean,
    PlatformAdapter,
    StandardAdapter,
    StandardBean,
    EmitterBean,
    ServerConnection,
    Server,
    ServerImpl,
    ChangeNotification,
    ChangeFilter,
    ServerNotification,
    Query,
    Dynamic,
    Registration,
    Instance,
    Record,
    Descriptor,
    DescriptorRead,
    ImmutableDescriptor,
    Feature,
    Info,
    Attribute,
    AttributeList,
    AttributeInfo,
    ConstructorInfo,
    OperationInfo,
    ParameterInfo,
    NotificationInfo,
    Notification,
    Addressable,
    Authenticator,
    ConnectionNotification,
    JmxPrincipal,
    ProviderException,
    ServerErrorException,
    TargetedNotification,
    NotificationResult,
    Connector,
    ConnectorServer,
    ConnectorServerFactory,
    ConnectorServerProvider,
    SubjectPermission,
    ConnectorFactory,
    ProviderLoader,
    ConnectorProvider,
    ConnectorServerMBean,
    ServerForwarder,
    ServiceUrl,
    Timer,
    TimerMBean,
    TimerNotification,
    TimerEntry,
    TimerAlarm,
    NotificationListener,
    NotificationFilter,
    FilterSupport,
    ServerFilter,
    ReferenceFilter,
    NotificationBroadcaster,
    NotificationEmitter,
    NotificationSupport,
    NotificationEntry,
    NotificationMatch,
    NotificationJob,
    ServerListener,
    ListenerNotFound,
    Exception,
    OperationsException,
    MalformedName,
    InstanceNotFound,
    AlreadyExists,
    NotCompliant,
    AttributeNotFound,
    InvalidAttribute,
    Introspection,
    ServiceNotFound,
    MBeanException,
    RegistrationException,
    ReflectionException,
    RuntimeBase,
    RuntimeOperationsException,
    RuntimeMBeanException,
    RuntimeErrorException,
    BadStringOperation,
    BadBinaryOperation,
    BadAttributeValue,
    InvalidApplication,
}

use Class::*;

const LISTENER_API: &[Builtin] = &[builtin(NotificationListener)];
const SERVER_PARENT: &[Builtin] = &[builtin(ServerConnection)];
const SERVER_API: &[Builtin] = &[builtin(Server)];
const EMITTER_PARENT: &[Builtin] = &[builtin(NotificationBroadcaster)];
const EMITTER_API: &[Builtin] = &[builtin(NotificationEmitter)];

pub(in crate::wasm::bytecode) const IMMUTABLE_DESCRIPTOR: Builtin = builtin(ImmutableDescriptor);
pub(super) const fn builtin(class: Class) -> Builtin {
    Builtin::Language(LanguageClass::Management(Management::Jmx(class)))
}

pub(in crate::wasm::bytecode) const OPEN_TYPE: Builtin = builtin(Open(openmbean::Class::OpenType));
pub(in crate::wasm::bytecode) const SIMPLE_TYPE: Builtin =
    builtin(Open(openmbean::Class::SimpleType));

pub(in crate::wasm::bytecode::language) fn extensions() -> impl Iterator<Item = Class> {
    [
        ServerBuilder,
        ServerInput,
        ServerDelegate,
        DelegateMBean,
        JmxApi,
        ClientHandler,
        QueryApi,
        QueryEval,
        ValueExp,
        StringExp,
        AttributeExp,
        QualifiedExp,
        ClassExp,
        ScalarExp,
        TruthExp,
        ArithmeticExp,
        RelationalExp,
        PredicateExp,
        StandardBean,
        EmitterBean,
        FilterSupport,
        ServerFilter,
        ReferenceFilter,
        ChangeNotification,
        ChangeFilter,
    ]
    .into_iter()
    .chain(openmbean::Class::ALL.iter().copied().map(Open))
    .chain(monitor::Class::ALL.iter().copied().map(Monitor))
    .chain(relation::Class::ALL.iter().copied().map(Relation))
    .chain(model::Class::ALL.iter().copied().map(Model))
    .chain(wire::Class::ALL.iter().copied().map(Wire))
}

impl Class {
    fn extra(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        let mut signatures = Vec::new();
        match self {
            QueryApi | QueryEval | ValueExp | StringExp | AttributeExp | ScalarExp | TruthExp | ArithmeticExp | RelationalExp | PredicateExp => signatures.extend(query::Method::operation_signatures(self)),
            ServerBuilder | ServerDelegate | DelegateMBean => signatures.extend(delegate::Method::operation_signatures(self)),
            JmxApi | ClientHandler => signatures.extend(client::Method::operation_signatures(self)),
            StandardBean | EmitterBean => signatures.extend(standard::Method::operation_signatures(self)),
            Open(k) => signatures.extend(openmbean::Method::signatures(k)),
            Monitor(k) => signatures.extend(monitor::Method::signatures(k)),
            Relation(k) => signatures.extend(relation::Method::signatures(k)),
            Model(k) => signatures.extend(model::Method::signatures(k)),
            Wire(k) => signatures.extend(wire::Method::signatures(k)),
            _ => {}
        }
        signatures.into_iter()
    }
    pub(super) fn name(self) -> &'static str {
        match self {
            QueryApi => "javax/management/Query",
            QueryEval => "javax/management/QueryEval",
            ValueExp => "javax/management/ValueExp",
            StringExp => "javax/management/StringValueExp",
            AttributeExp => "javax/management/AttributeValueExp",
            QualifiedExp => "javax/management/QualifiedAttributeValueExp",
            ClassExp => "javax/management/ClassAttributeValueExp",
            ScalarExp => "javax/management/NumericValueExp",
            TruthExp => "javax/management/BooleanValueExp",
            ArithmeticExp => "javax/management/BinaryOpValueExp",
            RelationalExp => "javax/management/BinaryRelQueryExp",
            PredicateExp => "unjw/internal/QueryPredicate",
            ServerBuilder => "javax/management/MBeanServerBuilder",
            ServerInput => "unjw/internal/MBeanObjectInputStream",
            ServerDelegate => "javax/management/MBeanServerDelegate",
            DelegateMBean => "javax/management/MBeanServerDelegateMBean",
            JmxApi => "javax/management/JMX",
            ClientHandler => "javax/management/MBeanServerInvocationHandler",
            Open(k) => k.name(),
            Monitor(k) => k.name(),
            Relation(k) => k.name(),
            Model(k) => k.name(),
            Wire(k) => k.name(),

            LoaderRepo => "javax/management/loading/ClassLoaderRepository",
            PrivateLoader => "javax/management/loading/PrivateClassLoader",
            DefaultRepo => "javax/management/loading/DefaultLoaderRepository",
            LegacyRepo => "javax/management/DefaultLoaderRepository",
            RepoImpl => "unjw/internal/JmxLoaderRepository",
            ServerFactory => "javax/management/MBeanServerFactory",
            StandardBean => "javax/management/StandardMBean",
            EmitterBean => "javax/management/StandardEmitterMBean",
            StandardAdapter => "unjw/internal/StandardMBeanAdapter",
            PlatformAdapter => "unjw/internal/PlatformMBean",
            ServerConnection => "javax/management/MBeanServerConnection",
            Server => "javax/management/MBeanServer",
            ServerImpl => "unjw/internal/MBeanServer",
            ChangeNotification => "javax/management/AttributeChangeNotification",
            ChangeFilter => "javax/management/AttributeChangeNotificationFilter",
            ServerNotification => "javax/management/MBeanServerNotification",
            Query => "javax/management/QueryExp",
            Dynamic => "javax/management/DynamicMBean",
            Registration => "javax/management/MBeanRegistration",
            Instance => "javax/management/ObjectInstance",
            Record => "unjw/internal/MBeanRecord",
            Descriptor => "javax/management/Descriptor",
            DescriptorRead => "javax/management/DescriptorRead",
            ImmutableDescriptor => "javax/management/ImmutableDescriptor",
            Feature => "javax/management/MBeanFeatureInfo",
            Info => "javax/management/MBeanInfo",
            Attribute => "javax/management/Attribute",
            AttributeList => "javax/management/AttributeList",
            AttributeInfo => "javax/management/MBeanAttributeInfo",
            ConstructorInfo => "javax/management/MBeanConstructorInfo",
            OperationInfo => "javax/management/MBeanOperationInfo",
            ParameterInfo => "javax/management/MBeanParameterInfo",
            NotificationInfo => "javax/management/MBeanNotificationInfo",
            Notification => "javax/management/Notification",
            Addressable => "javax/management/remote/JMXAddressable",
            Authenticator => "javax/management/remote/JMXAuthenticator",
            ConnectionNotification => "javax/management/remote/JMXConnectionNotification",
            JmxPrincipal => "javax/management/remote/JMXPrincipal",
            ProviderException => "javax/management/remote/JMXProviderException",
            ServerErrorException => "javax/management/remote/JMXServerErrorException",
            TargetedNotification => "javax/management/remote/TargetedNotification",
            NotificationResult => "javax/management/remote/NotificationResult",
            ProviderLoader => "unjw/internal/JmxProviderLoader",
            ConnectorServer => "javax/management/remote/JMXConnectorServer",
            ConnectorServerFactory => "javax/management/remote/JMXConnectorServerFactory",
            ConnectorServerProvider => "javax/management/remote/JMXConnectorServerProvider",
            SubjectPermission => "javax/management/remote/SubjectDelegationPermission",
            ConnectorFactory => "javax/management/remote/JMXConnectorFactory",
            Connector => "javax/management/remote/JMXConnector",
            ConnectorProvider => "javax/management/remote/JMXConnectorProvider",
            ConnectorServerMBean => "javax/management/remote/JMXConnectorServerMBean",
            ServerForwarder => "javax/management/remote/MBeanServerForwarder",
            ServiceUrl => "javax/management/remote/JMXServiceURL",
            Timer => "javax/management/timer/Timer",
            TimerMBean => "javax/management/timer/TimerMBean",
            TimerNotification => "javax/management/timer/TimerNotification",
            TimerEntry => "unjw/internal/JmxTimerEntry",
            TimerAlarm => "unjw/internal/JmxTimerAlarm",

            NotificationListener => "javax/management/NotificationListener",
            NotificationFilter => "javax/management/NotificationFilter",
            FilterSupport => "javax/management/NotificationFilterSupport",
            ServerFilter => "javax/management/relation/MBeanServerNotificationFilter",
            ReferenceFilter => "unjw/internal/RelationReferenceFilter",
            NotificationBroadcaster => "javax/management/NotificationBroadcaster",
            NotificationEmitter => "javax/management/NotificationEmitter",
            NotificationSupport => "javax/management/NotificationBroadcasterSupport",
            NotificationEntry => "unjw/internal/JmxNotificationEntry",
            NotificationMatch => "unjw/internal/JmxNotificationMatch",
            ServerListener => "unjw/internal/JmxServerListener",
            NotificationJob => "unjw/internal/JmxNotificationJob",
            ListenerNotFound => "javax/management/ListenerNotFoundException",
            Exception => "javax/management/JMException",
            OperationsException => "javax/management/OperationsException",
            MalformedName => "javax/management/MalformedObjectNameException",
            InstanceNotFound => "javax/management/InstanceNotFoundException",
            AlreadyExists => "javax/management/InstanceAlreadyExistsException",
            NotCompliant => "javax/management/NotCompliantMBeanException",
            AttributeNotFound => "javax/management/AttributeNotFoundException",
            InvalidAttribute => "javax/management/InvalidAttributeValueException",
            Introspection => "javax/management/IntrospectionException",
            ServiceNotFound => "javax/management/ServiceNotFoundException",
            MBeanException => "javax/management/MBeanException",
            RegistrationException => "javax/management/MBeanRegistrationException",
            ReflectionException => "javax/management/ReflectionException",
            RuntimeBase => "javax/management/JMRuntimeException",
            RuntimeOperationsException => "javax/management/RuntimeOperationsException",
            RuntimeMBeanException => "javax/management/RuntimeMBeanException",
            RuntimeErrorException => "javax/management/RuntimeErrorException",
            BadStringOperation => "javax/management/BadStringOperationException",
            BadBinaryOperation => "javax/management/BadBinaryOpValueExpException",
            BadAttributeValue => "javax/management/BadAttributeValueExpException",
            InvalidApplication => "javax/management/InvalidApplicationException",
        }
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Open(k) => k.flags(),
            Monitor(k) => k.flags(),
            Relation(k) => k.flags(),
            Model(k) => k.flags(),
            Wire(k) => k.flags(),

            SubjectPermission => PUBLIC | FINAL,
            ConnectorServer => PUBLIC | ABSTRACT,
            ConnectorServerProvider
            | Connector
            | ConnectorProvider
            | ConnectorServerMBean
            | ServerForwarder
            | Addressable
            | Authenticator
            | TimerMBean
            | LoaderRepo
            | PrivateLoader
            | DelegateMBean
            | ServerConnection
            | Server
            | ValueExp
            | Query
            | Descriptor
            | DescriptorRead
            | Dynamic
            | Registration
            | NotificationListener
            | NotificationFilter
            | NotificationBroadcaster
            | NotificationEmitter => PUBLIC | ABSTRACT | INTERFACE,
            QueryEval => PUBLIC | ABSTRACT,
            QualifiedExp | ClassExp | RelationalExp | PredicateExp | ScalarExp | TruthExp | ArithmeticExp => FINAL,
            ServerInput | ProviderLoader | TimerAlarm | TimerEntry | RepoImpl | PlatformAdapter
            | StandardAdapter | ServerImpl | ServerListener | Record | NotificationEntry
            | NotificationMatch | NotificationJob | ReferenceFilter => FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn parent(self) -> Builtin {
        match self {
            EmitterBean => builtin(StandardBean),
            Open(k) => k.parent(),
            Monitor(k) => k.parent(),
            Relation(k) => k.parent(),
            Model(k) => k.parent(),
            Wire(k) => k.parent(),

            Exception | BadStringOperation | BadBinaryOperation | BadAttributeValue
            | InvalidApplication => Builtin::Exception,
            OperationsException | MBeanException | ReflectionException => builtin(Exception),
            MalformedName | InstanceNotFound | AlreadyExists | NotCompliant | AttributeNotFound
            | InvalidAttribute | Introspection | ServiceNotFound | ListenerNotFound => {
                builtin(OperationsException)
            }
            RegistrationException => builtin(MBeanException),
            RuntimeBase => Builtin::RuntimeException,
            RuntimeOperationsException | RuntimeMBeanException | RuntimeErrorException => {
                builtin(RuntimeBase)
            }
            QualifiedExp | ClassExp => builtin(AttributeExp),
            AttributeList => Builtin::Collections(collections::Class::ArrayList),
            ServerFilter => builtin(FilterSupport),
            Timer | ConnectorServer => builtin(NotificationSupport),
            SubjectPermission => Builtin::SecurityDomain(
                crate::wasm::bytecode::security_domain::Class::BasicPermission,
            ),
            ChangeNotification
            | ServerNotification
            | TimerNotification
            | ConnectionNotification => builtin(Notification),
            ProviderException | ServerErrorException => Builtin::IOException,
            ServerInput => Builtin::ObjectInputStream,
            ProviderLoader => Builtin::ClassLoader,
            RelationalExp | PredicateExp | ScalarExp | TruthExp | ArithmeticExp => builtin(QueryEval),
            TimerAlarm => Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::TimerTask),
            Notification => Builtin::Beans(crate::wasm::bytecode::beans::Class::EventObject),
            AttributeInfo | ConstructorInfo | OperationInfo | ParameterInfo | NotificationInfo => {
                builtin(Feature)
            }
            _ => Builtin::Object,
        }
    }

    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            ServerDelegate => const { &[builtin(DelegateMBean), builtin(NotificationEmitter)] },
            ClientHandler => &[Builtin::Sam(crate::wasm::bytecode::sam::INVOCATION_HANDLER)],
            StandardBean => const { &[builtin(Dynamic), builtin(Registration)] },
            EmitterBean => const { &[builtin(NotificationEmitter)] },
            Open(k) => k.interfaces(),
            Monitor(k) => k.interfaces(),
            Relation(k) => k.interfaces(),
            Model(k) => k.interfaces(),
            Wire(k) => k.interfaces(),

            Timer => const { &[builtin(TimerMBean), builtin(Registration)] },
            ConnectorServer => {
                const {
                    &[
                        builtin(ConnectorServerMBean),
                        builtin(Registration),
                        builtin(Addressable),
                    ]
                }
            }
            Connector => &[Builtin::Closeable],
            ServerForwarder => const { &[builtin(Server)] },
            Server => SERVER_PARENT,
            RepoImpl => const { &[builtin(LoaderRepo)] },
            ServerImpl => SERVER_API,
            PlatformAdapter | StandardAdapter => const { &[builtin(Dynamic)] },
            ServerListener => LISTENER_API,
            JmxPrincipal => &[
                Builtin::Crypto(crate::wasm::bytecode::crypto::Class::Principal),
                Builtin::Serializable,
            ],
            TargetedNotification | NotificationResult | ServiceUrl | Query | NotificationFilter => {
                &[Builtin::Serializable]
            }
            NotificationListener => &[Builtin::Beans(
                crate::wasm::bytecode::beans::Class::EventListener,
            )],
            NotificationEmitter => EMITTER_PARENT,
            ChangeFilter | FilterSupport | ReferenceFilter => {
                const { &[builtin(NotificationFilter)] }
            }
            NotificationSupport => EMITTER_API,
            NotificationJob => &[Builtin::Sam(crate::wasm::bytecode::sam::RUNNABLE)],
            NotificationMatch => &[Builtin::Sam(crate::wasm::bytecode::sam::PREDICATE)],
            ConstructorInfo | OperationInfo | ParameterInfo | NotificationInfo => {
                &[Builtin::Cloneable]
            }
            Attribute | Instance | ValueExp | QueryEval => &[Builtin::Serializable],
            RelationalExp | PredicateExp => const { &[builtin(Query)] },
            AttributeExp | StringExp | ScalarExp | TruthExp | ArithmeticExp => const { &[builtin(ValueExp)] },
            Descriptor => &[Builtin::Serializable, Builtin::Cloneable],
            ImmutableDescriptor => const { &[builtin(Descriptor)] },
            Feature => const { &[Builtin::Serializable, builtin(DescriptorRead)] },
            AttributeInfo => &[Builtin::Cloneable],
            Info => {
                const {
                    &[
                        Builtin::Serializable,
                        Builtin::Cloneable,
                        builtin(DescriptorRead),
                    ]
                }
            }
            _ => &[],
        }
    }

    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Open(k) => k.fields(),
            Monitor(k) => k.fields(),
            Relation(k) => k.fields(),
            Model(k) => k.fields(),
            Wire(k) => k.fields(),

            Record => &[PAYLOAD; 4],
            ClientHandler => &[PAYLOAD, PAYLOAD, ValType::I32],
            ServerListener => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ServerDelegate => &[PAYLOAD, PAYLOAD, ValType::I64],
            ServerImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64, PAYLOAD],
            ChangeNotification => &[PAYLOAD; 4],
            ChangeFilter | ServerNotification | FilterSupport => &[PAYLOAD],
            ReferenceFilter => &[PAYLOAD; 2],
            ServerFilter => &[PAYLOAD; 2],
            ServerInput | RepoImpl => &[PAYLOAD],
            StandardBean => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            EmitterBean => &[PAYLOAD; 2],
            PlatformAdapter | StandardAdapter => &[PAYLOAD],
            Attribute | Instance => &[PAYLOAD; 2],
            AttributeList => &[ValType::I32; 2],
            BadBinaryOperation | BadAttributeValue | BadStringOperation | InvalidApplication => &[PAYLOAD],
            StringExp | ScalarExp | TruthExp => &[PAYLOAD],
            AttributeExp => &[PAYLOAD, PAYLOAD],
            RelationalExp | PredicateExp | ArithmeticExp => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            ImmutableDescriptor => &[PAYLOAD, PAYLOAD, ValType::I32],
            Feature => &[PAYLOAD; 3],
            Info => &[PAYLOAD; 7],
            AttributeInfo => attribute_info::FIELDS,
            ConstructorInfo => &[PAYLOAD],
            OperationInfo => operation_info::FIELDS,
            ParameterInfo => operation_info::PARAMETER_FIELDS,
            NotificationInfo => &[PAYLOAD],
            ServiceUrl => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Timer => timer::FIELDS,
            ConnectorServer => &[PAYLOAD; 3],
            TimerAlarm => &[PAYLOAD; 2],
            TimerEntry => timer::ENTRY_FIELDS,
            TimerNotification
            | ConnectionNotification
            | JmxPrincipal
            | ProviderException
            | ServerErrorException => &[PAYLOAD],
            TargetedNotification => &[PAYLOAD; 2],
            NotificationResult => &[ValType::I64, ValType::I64, PAYLOAD],
            Notification => notifications::VALUE_FIELDS,
            NotificationSupport => notifications::SUPPORT_FIELDS,
            NotificationEntry => notifications::ENTRY_FIELDS,
            NotificationMatch => notifications::MATCH_FIELDS,
            NotificationJob => notifications::JOB_FIELDS,
            MBeanException
            | ReflectionException
            | RuntimeOperationsException
            | RuntimeMBeanException
            | RuntimeErrorException => &[PAYLOAD],
            _ => &[],
        }
    }

    pub(in crate::wasm::bytecode) fn instance_fields(
        self,
    ) -> &'static [(u32, u16, &'static str, &'static str)] {
        match self {
            Monitor(monitor::Class::Monitor) => monitor::INSTANCE_FIELDS,
            Feature => &[
                (0, PROTECTED, "name", "Ljava/lang/String;"),
                (1, PROTECTED, "description", "Ljava/lang/String;"),
            ],
            Notification => &[(
                notifications::SERIAL_SOURCE,
                PROTECTED,
                "source",
                "Ljava/lang/Object;",
            )],
            _ => &[],
        }
    }

    pub(in crate::wasm::bytecode) fn constructors(self) -> impl Iterator<Item = &'static str> {
        errors::Method::operation_signatures(self)
            .chain(self.extra())
            .filter_map(|(n, d)| (n == "<init>").then_some(d))
            .chain(
                values::Method::operation_signatures(self)
                    .chain(descriptor::Method::operation_signatures(self))
                    .chain(notifications::Method::operation_signatures(self))
                    .chain(registry::loading_signatures(self))
                    .chain(timer::Method::operation_signatures(self))
                    .chain(remote::Method::operation_signatures(self))
                    .chain(service_url::Method::operation_signatures(self))
                    .filter_map(|(name, descriptor)| (name == "<init>").then_some(descriptor)),
            )
    }

    pub(in crate::wasm::bytecode) fn exception_constructors(
        self,
    ) -> impl Iterator<Item = &'static str> {
        errors::Method::operation_signatures(self)
            .chain(
                self.name()
                    .ends_with("Exception")
                    .then_some(self)
                    .into_iter()
                    .flat_map(Self::extra),
            )
            .filter_map(|(name, descriptor)| (name == "<init>").then_some(descriptor))
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Open(openmbean::Method),
    Monitor(monitor::Method),
    Relation(relation::Method),
    Model(model::Method),
    Wire(wire::Method),
    Abstract,
    Value(values::Method),
    Standard(standard::Method),
    Client(client::Method),
    Delegate(delegate::Method),
    Expression(query::Method),
    DescriptorOp(descriptor::Method),
    AbstractVarargs,
    Notification(notifications::Method),
    Error(errors::Method),
    Server(registry::Method),
    Factory(registry::factory::Method),
    Loading(registry::loading::Method),
    TimerOp(timer::Method),
    Remote(remote::Method),
    Url(service_url::Method),
    Platform,
}

impl Method {
    pub(super) fn find(class: Management, name: &str, descriptor: &str) -> Option<Self> {
        if class == Management::Factory {
            return (name == "getPlatformMBeanServer"
                && descriptor == "()Ljavax/management/MBeanServer;")
                .then_some(Self::Platform);
        }
        let Management::Jmx(class) = class else {
            return None;
        };
        match class {
            QueryApi | QueryEval | ValueExp | StringExp | AttributeExp | ScalarExp | TruthExp | ArithmeticExp | RelationalExp | PredicateExp => return query::Method::operation(class,name,descriptor).map(Self::Expression),
            ServerBuilder | ServerDelegate | DelegateMBean => return delegate::Method::operation(class, name, descriptor).map(Self::Delegate),
            JmxApi | ClientHandler => return client::Method::operation(class, name, descriptor).map(Self::Client),
            StandardBean | EmitterBean => {
                if let Some(op) = standard::Method::operation(class, name, descriptor) {
                    return Some(Self::Standard(op));
                }
            }
            Open(k) => return openmbean::Method::find(k, name, descriptor).map(Self::Open),
            Monitor(k) => return monitor::Method::find(k, name, descriptor).map(Self::Monitor),
            Relation(k) => return relation::Method::find(k, name, descriptor).map(Self::Relation),
            Model(k) => return model::Method::find(k, name, descriptor).map(Self::Model),
            Wire(k) => return wire::Method::find(k, name, descriptor).map(Self::Wire),
            _ => {}
        }
        registry::factory::Method::operation(class, name, descriptor)
            .map(Self::Factory)
            .or_else(|| {
                remote::Method::operation(class, name, descriptor).map(|op| {
                    if matches!(op, remote::Method::Contract) {
                        Self::Abstract
                    } else {
                        Self::Remote(op)
                    }
                })
            })
            .or_else(|| service_url::Method::operation(class, name, descriptor).map(Self::Url))
            .or_else(|| {
                timer::Method::operation(class, name, descriptor).map(|op| {
                    if class == TimerMBean {
                        Self::Abstract
                    } else {
                        Self::TimerOp(op)
                    }
                })
            })
            .or_else(|| {
                registry::loading::Method::operation(class, name, descriptor).map(|op| {
                    if class.flags() & INTERFACE != 0 {
                        Self::Abstract
                    } else {
                        Self::Loading(op)
                    }
                })
            })
            .or_else(|| {
                descriptor::Method::operation(class, name, descriptor).map(|m| {
                    if class == Descriptor && matches!(m, descriptor::Method::Values) {
                        Self::AbstractVarargs
                    } else if class.flags() & INTERFACE != 0 {
                        Self::Abstract
                    } else {
                        Self::DescriptorOp(m)
                    }
                })
            })
            .or_else(|| values::Method::operation(class, name, descriptor).map(Self::Value))
            .or_else(|| {
                notifications::Method::operation(class, name, descriptor).map(Self::Notification)
            })
            .or_else(|| errors::Method::operation(class, name, descriptor).map(Self::Error))
            .or_else(|| {
                registry::Method::operation(class, name, descriptor).map(|operation| {
                    if class.flags() & INTERFACE == 0 || matches!(operation, registry::Method::Deserialize(_)) {
                        Self::Server(operation)
                    } else {
                        Self::Abstract
                    }
                })
            })
            .or_else(|| Interface::operation(class, name, descriptor).map(|_| Self::Abstract))
    }

    pub(super) fn signatures(
        class: Management,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        let platform = (class == Management::Factory)
            .then_some(("getPlatformMBeanServer", "()Ljavax/management/MBeanServer;"));
        let class = match class {
            Management::Jmx(class) => Some(class),
            _ => None,
        };
        platform
            .into_iter()
            .chain(class.into_iter().flat_map(Class::extra))
            .chain(
                class
                    .into_iter()
                    .flat_map(remote::Method::operation_signatures),
            )
            .chain(class.into_iter().flat_map(registry::factory_signatures))
            .chain(class.into_iter().flat_map(registry::loading_signatures))
            .chain(
                class
                    .into_iter()
                    .flat_map(service_url::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(timer::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(values::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(errors::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(registry::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(notifications::Method::operation_signatures),
            )
            .chain(
                class
                    .into_iter()
                    .flat_map(descriptor::Method::operation_signatures),
            )
            .chain(class.into_iter().flat_map(Interface::operation_signatures))
    }

    pub(super) fn flags(self, release: u16) -> u16 {
        match self {
            Self::Standard(m) => return m.flags(),
            Self::Expression(m) => return m.flags(),
            Self::Open(m) => return m.flags(),
            Self::Monitor(m) => return m.flags(),
            Self::Relation(m) => return m.flags(),
            Self::Model(m) => return m.flags(),
            Self::Server(registry::Method::ResolveInputClass) => return PROTECTED,
            Self::Wire(m) => return m.flags(),
            _ => {}
        }
        if let Self::Remote(remote::Method::Server(m)) = self {
            return m.flags();
        }
        if matches!(self, Self::Remote(remote::Method::Delegate)) && release < 23 {
            return PUBLIC | ABSTRACT;
        }
        if let Self::Error(operation) = self {
            return operation.flags();
        }
        if let Self::Notification(operation) = self {
            return operation.flags();
        }
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::AbstractVarargs => ABSTRACT | crate::java::classfile::VARARGS,
                Self::Delegate(m) => m.access(),
                Self::Client(m) => m.access(),
                Self::DescriptorOp(m) => m.access(),
                Self::Platform | Self::Remote(remote::Method::Factory(..)) => STATIC,
                Self::Factory(m) => m.access(),
                Self::Loading(m) => m.access(),
                Self::TimerOp(m) => m.access(),
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Expression(m) => m.emit(class, linker, code),
            Self::Delegate(m) => m.emit(class, linker, code),
            Self::Client(m) => m.emit(class, linker, code),
            Self::Standard(m) => m.emit(class, linker, code),
            Self::Open(m) => m.emit(class, linker, code),
            Self::Monitor(m) => m.emit(class, linker, code),
            Self::Relation(m) => m.emit(class, linker, code),
            Self::Model(m) => m.emit(class, linker, code),
            Self::Wire(m) => m.emit(class, linker, code),
            Self::Platform => registry::platform(class, linker, code),
            Self::Factory(m) => m.emit(class, linker, code),
            Self::Loading(m) => m.emit(class, linker, code),
            Self::TimerOp(m) => m.emit(class, linker, code),
            Self::Remote(m) => m.emit(class, linker, code),
            Self::Url(m) => m.emit(class, linker, code),
            Self::Server(operation) => operation.emit(class, linker, code),
            Self::DescriptorOp(m) => m.emit(class, linker, code),
            Self::Value(operation) => operation.emit(class, linker, code),
            Self::Notification(operation) => operation.emit(class, linker, code),
            Self::Error(operation) => {
                operation.emit(class, linker, code)?;
                Ok(Vec::new())
            }
            Self::Abstract | Self::AbstractVarargs => {
                code.push(W::Unreachable);
                Ok(Vec::new())
            }
        }
    }
}

enum Interface {
    Method,
}

impl Interface {
    runtime_methods! {
        class, name, descriptor => Self;
        (Dynamic, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Method,
        (Dynamic, "setAttribute", "(Ljavax/management/Attribute;)V") => Self::Method,
        (Dynamic, "getAttributes", "([Ljava/lang/String;)Ljavax/management/AttributeList;") => Self::Method,
        (Dynamic, "setAttributes", "(Ljavax/management/AttributeList;)Ljavax/management/AttributeList;") => Self::Method,
        (Dynamic, "invoke", "(Ljava/lang/String;[Ljava/lang/Object;[Ljava/lang/String;)Ljava/lang/Object;") => Self::Method,
        (Dynamic, "getMBeanInfo", "()Ljavax/management/MBeanInfo;") => Self::Method,
        (Query, "apply", "(Ljavax/management/ObjectName;)Z") => Self::Method,
        (Query, "setMBeanServer", "(Ljavax/management/MBeanServer;)V") => Self::Method,
        (Registration, "preRegister", "(Ljavax/management/MBeanServer;Ljavax/management/ObjectName;)Ljavax/management/ObjectName;") => Self::Method,
        (Registration, "postRegister", "(Ljava/lang/Boolean;)V") => Self::Method,
        (Registration, "preDeregister" | "postDeregister", "()V") => Self::Method,
    }
}

pub(in crate::wasm::bytecode) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    if owner == "java/lang/management/ManagementFactory"
        && descriptor.starts_with("(Ljavax/management/MBeanServerConnection;")
        && matches!(name, "getPlatformMXBean" | "getPlatformMXBeans" | "newPlatformMXBeanProxy")
    {
        return Some(&["java/io/IOException"]);
    }
    if matches!(
        (owner, name),
        (
            "javax/management/AttributeChangeNotificationFilter",
            "enableAttribute"
        ) | ("javax/management/NotificationFilterSupport", "enableType")
            | (
                "javax/management/relation/MBeanServerNotificationFilter",
                "enableObjectName" | "disableObjectName" | "isNotificationEnabled"
            )
    ) {
        return Some(&["java/lang/IllegalArgumentException"]);
    }
    if name == "invoke" && matches!(owner,
        "javax/management/openmbean/CompositeDataInvocationHandler"
        | "javax/management/MBeanServerInvocationHandler"
    ) {
        return Some(&["java/lang/Throwable"]);
    }
    if matches!(owner, "javax/management/StandardMBean" | "javax/management/StandardEmitterMBean") {
        return standard::checked(name, descriptor);
    }
    if matches!(owner,"javax/management/MBeanServer" | "javax/management/MBeanServerConnection")
        && name != "deserialize"
    {
        return registry::checked(owner.ends_with("Connection"),name,descriptor);
    }
    if owner == "javax/management/MBeanServer" && name == "deserialize" {
        return Some(match descriptor {
            "(Ljavax/management/ObjectName;[B)Ljava/io/ObjectInputStream;" => &[
                "javax/management/InstanceNotFoundException", "javax/management/OperationsException",
            ],
            "(Ljava/lang/String;[B)Ljava/io/ObjectInputStream;" => &[
                "javax/management/OperationsException", "javax/management/ReflectionException",
            ],
            "(Ljava/lang/String;Ljavax/management/ObjectName;[B)Ljava/io/ObjectInputStream;" => &[
                "javax/management/InstanceNotFoundException", "javax/management/OperationsException",
                "javax/management/ReflectionException",
            ],
            _ => return None,
        });
    }
    if owner == "javax/management/MBeanServerDelegate" {
        return match name {
            "addNotificationListener" => Some(&["java/lang/IllegalArgumentException"]),
            "removeNotificationListener" => Some(&["javax/management/ListenerNotFoundException"]),
            _ => None,
        };
    }
    if owner.starts_with("javax/management/relation/") {
        return relation::types::checked(owner, name, descriptor);
    }
    if owner.starts_with("javax/management/remote/rmi/") {
        return wire::checked(owner, name, descriptor);
    }
    if owner.starts_with("javax/management/modelmbean/")
        || owner == "javax/management/PersistentMBean"
    {
        return model::checked(owner, name, descriptor);
    }
    match (owner, name) {
        (
            "javax/management/openmbean/OpenType"
            | "javax/management/openmbean/TabularType"
            | "javax/management/openmbean/CompositeType"
            | "javax/management/openmbean/CompositeDataSupport",
            "<init>",
        ) => Some(&["javax/management/openmbean/OpenDataException"]),
        (
            "javax/management/openmbean/OpenMBeanAttributeInfoSupport"
            | "javax/management/openmbean/OpenMBeanParameterInfoSupport",
            "<init>",
        ) if descriptor.contains("Ljava/lang/Object;") => {
            Some(&["javax/management/openmbean/OpenDataException"])
        }
        ("javax/management/openmbean/ArrayType", "<init>" | "getArrayType") => {
            Some(&["javax/management/openmbean/OpenDataException"])
        }
        ("javax/management/openmbean/SimpleType", "readResolve") => {
            Some(&["java/io/ObjectStreamException"])
        }
        ("javax/management/remote/JMXConnectorServer", "preDeregister") => {
            Some(&["java/lang/Exception"])
        }
        ("javax/management/remote/JMXConnectorServer", "toJMXConnector")
        | (
            "javax/management/remote/JMXConnectorServerFactory"
            | "javax/management/remote/JMXConnectorServerProvider",
            "newJMXConnectorServer",
        )
        | ("javax/management/remote/JMXConnectorFactory", "connect" | "newJMXConnector") => {
            Some(&["java/io/IOException"])
        }
        ("javax/management/remote/JMXConnector", "removeConnectionNotificationListener") => {
            Some(&["javax/management/ListenerNotFoundException"])
        }
        (
            "javax/management/remote/JMXConnector",
            "connect" | "close" | "getConnectionId" | "getMBeanServerConnection",
        )
        | ("javax/management/remote/JMXConnectorProvider", "newJMXConnector")
        | (
            "javax/management/remote/JMXConnectorServerMBean",
            "start" | "stop" | "toJMXConnector",
        ) => Some(&["java/io/IOException"]),
        ("javax/management/remote/JMXServiceURL", "<init>") => {
            Some(&["java/net/MalformedURLException"])
        }
        (
            "javax/management/timer/Timer" | "javax/management/timer/TimerMBean",
            "removeNotification" | "removeNotifications",
        ) => Some(&["javax/management/InstanceNotFoundException"]),
        (
            "javax/management/timer/Timer" | "javax/management/timer/TimerMBean",
            "addNotification",
        ) => Some(&["java/lang/IllegalArgumentException"]),
        ("javax/management/timer/Timer", "preRegister" | "preDeregister") => {
            Some(&["java/lang/Exception"])
        }
        (
            "javax/management/DefaultLoaderRepository"
            | "javax/management/loading/DefaultLoaderRepository"
            | "javax/management/loading/ClassLoaderRepository",
            "loadClass" | "loadClassWithout" | "loadClassBefore",
        ) => Some(&["java/lang/ClassNotFoundException"]),
        _ => notifications::checked_exceptions(owner, name, descriptor),
    }
}
