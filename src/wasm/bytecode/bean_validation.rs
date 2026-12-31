//! Jakarta Validation. Only the built-in validator links the application
//! constraint index. Annotation-only users don't pull in the validator.
use super::{
    Body, annotation,
    boxing::Primitive,
    collections::{self, Class as C},
    concat,
    documents::{cast, field, nonnull_with, throw, virtual_call, virtual_call_from},
    exceptions::{Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC, STATIC, VARARGS};
use Builtin::{BeanValidation as B, Collections as J};
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

// XML helpers are private to the runtime package. Link them as the
// generated validator, never as class index zero (java.lang.Object).
fn descriptor_call<R: Read + Seek>(name: &str, descriptor: &str, l: &mut Linker<R>) -> Result<u32> {
    static_call(
        l.builtin_instance(B(Engine)),
        B(DescriptorImpl),
        name,
        descriptor,
        l,
    )
}

const SUBSCRIPT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

mod builder;
mod cascade;
mod container;
mod interception;
pub(super) use executable::MethodChecks;
pub(super) use interception::DESCRIPTOR as INTERCEPT_DESCRIPTOR;
mod custom;
use custom::metadata::LOOKUP as DESCRIPTOR_LOOKUP;
mod extractor;
mod finder;
use executable::validation as invocation;
use index::info::executable;
use messages::{BUNDLE, CALLBACK, CUSTOM, EXPLICIT, INTERPOLATE, VIOLATION_TEMPLATE};
use rules::EMAIL;
mod index;
mod instances;
mod messages;
mod visits;
use visits::END as END_VISIT;
pub(super) use messages::GetterIndex;
mod providers;
mod provider_list;
mod config_state;
use bootstrap::programmatic::DESC as APPLY_MAPPINGS_DESC;
mod bootstrap;
mod rules;
mod sequence;
mod sequence_default;
mod violation;
mod xml;
mod xml_equal;
mod xml_array;
mod xml_annotation;

pub(super) fn array_literal<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    descriptor_call("unjwXmlArrayLiteral", XML_ARRAY_LITERAL, l)
}

use crate::wasm::bytecode::Code;

#[derive(Clone, Copy)]
enum PathName {
    Literal(u32),
    Parameter(i32),
}

const EMPTY: BlockType = BlockType::Empty;
const DECIMAL_LIMIT: &str = "(Ljava/lang/String;)Ljava/math/BigDecimal;";
const XML_PATTERN: &str = "(Ljava/lang/Object;IIIIILjava/lang/String;I)Ljava/util/regex/Pattern;";
const XML_FLAGS: &str = "(Ljava/lang/Object;I)[Ljakarta/validation/constraints/Pattern$Flag;";
const XML_ARRAY: &str = "(Ljava/lang/Object;II)Ljava/lang/Object;";
const XML_ARRAY_LITERAL: &str = "(Ljava/lang/Object;I)Ljava/lang/String;";
const XML_TEXT: &str = "(Ljava/lang/Object;ILjava/lang/String;)Ljava/lang/String;";
const XML_EQUAL: &str = "(Ljava/lang/Object;IIZZ)Z";
const XML_INTEGER: &str = "(Ljava/lang/Object;II)I";
const STRING: &str = "()Ljava/lang/String;";
const OBJECT: &str = "()Ljava/lang/Object;";
const CLASS: &str = "()Ljava/lang/Class;";
const FACTORY: &str = "()Ljakarta/validation/ValidatorFactory;";
const VALIDATOR: &str = "()Ljakarta/validation/Validator;";
const CHECK: &str = "(Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;";
const PROPERTY: &str = "(Ljava/lang/Object;Ljava/lang/String;[Ljava/lang/Class;)Ljava/util/Set;";
const VALUE: &str =
    "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;";
const CACHE_VALIDATOR: &str = "(ILjava/lang/String;ILjava/lang/Object;)Ljava/lang/Object;";
const INVOKE_SCAN: &str = "(Ljava/lang/Object;Ljava/lang/Class;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;";
const SCAN: &str = "(Ljava/lang/Object;Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Object;[Ljava/lang/Class;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;";
const UNWRAP: &str = "(Ljava/lang/Class;)Ljava/lang/Object;";
const ERROR: Builtin = B(ValidationException);
const ILLEGAL: Builtin = Builtin::IllegalArgumentException;

macro_rules! types {
    ($($ty:ident => $name:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Eq, PartialEq)]
        pub(super) enum Class { $($ty),+ }
        impl Class {
            pub(super) const ALL:&[Self]=&[$($ty),+];
            pub(super) fn name(self)->&'static str {match self { $(Self::$ty=>$name),+ }}
        }
    };
}

types! {
    Validation => "jakarta/validation/Validation",
    Provider => "jakarta/validation/spi/ValidationProvider",
    ProviderResolver => "jakarta/validation/ValidationProviderResolver",
    BootstrapState => "jakarta/validation/spi/BootstrapState",
    ConfigurationState => "jakarta/validation/spi/ConfigurationState",
    SpecificBootstrap => "jakarta/validation/bootstrap/ProviderSpecificBootstrap",
    Traversable => "jakarta/validation/TraversableResolver",
    BuiltinProvider => "unjw/internal/ValidationProvider",
    DefaultResolver => "unjw/internal/ValidationProviderResolver",
    SpecificBootstrapImpl => "unjw/internal/SpecificBootstrap",
    DefaultTraversable => "unjw/internal/ValidationTraversable",
    GenericBootstrap => "jakarta/validation/bootstrap/GenericBootstrap",
    GenericBootstrapImpl => "unjw/internal/GenericBootstrap",
    BootstrapInfo => "jakarta/validation/BootstrapConfiguration",
    BootstrapInfoImpl => "unjw/internal/BootstrapConfiguration",
    Configuration => "jakarta/validation/Configuration",
    ConfigurationImpl => "unjw/internal/ValidationConfiguration",
    Factory => "jakarta/validation/ValidatorFactory",
    Validator => "jakarta/validation/Validator",
    Violation => "jakarta/validation/ConstraintViolation",
    Path => "jakarta/validation/Path",
    Node => "jakarta/validation/Path$Node",
    BeanNode => "jakarta/validation/Path$BeanNode",
    ElementNode => "jakarta/validation/Path$ContainerElementNode",
    Property => "jakarta/validation/Path$PropertyNode",
    Unwrapping => "jakarta/validation/valueextraction/Unwrapping",
    Skip => "jakarta/validation/valueextraction/Unwrapping$Skip",
    Unwrap => "jakarta/validation/valueextraction/Unwrapping$Unwrap",
    ExtractorDefinition => "jakarta/validation/valueextraction/ValueExtractorDefinitionException",
    ExtractorDeclaration => "jakarta/validation/valueextraction/ValueExtractorDeclarationException",
    ViolationException => "jakarta/validation/ConstraintViolationException",
    ValidationException => "jakarta/validation/ValidationException",
    DeclarationException => "jakarta/validation/ConstraintDeclarationException",
    DefinitionException => "jakarta/validation/ConstraintDefinitionException",
    GroupException => "jakarta/validation/GroupDefinitionException",
    NoProvider => "jakarta/validation/NoProviderFoundException",
    UnexpectedType => "jakarta/validation/UnexpectedTypeException",
    ExecutableInfo => "jakarta/validation/metadata/ExecutableDescriptor",
    MethodInfo => "jakarta/validation/metadata/MethodDescriptor",
    ConstructorInfo => "jakarta/validation/metadata/ConstructorDescriptor",
    ParameterInfo => "jakarta/validation/metadata/ParameterDescriptor",
    ReturnInfo => "jakarta/validation/metadata/ReturnValueDescriptor",
    CrossInfo => "jakarta/validation/metadata/CrossParameterDescriptor",
    MethodInfoImpl => "unjw/internal/MethodDescriptor",
    ConstructorInfoImpl => "unjw/internal/ConstructorDescriptor",
    ParameterInfoImpl => "unjw/internal/ParameterDescriptor",
    ReturnInfoImpl => "unjw/internal/ReturnValueDescriptor",
    CrossInfoImpl => "unjw/internal/CrossParameterDescriptor",
    ExecutableValidator => "jakarta/validation/executable/ExecutableValidator",
    Invocation => "unjw/internal/ValidationInvocation",
    MethodNode => "jakarta/validation/Path$MethodNode",
    MethodSegment => "unjw/internal/MethodNode",
    ConstructorNode => "jakarta/validation/Path$ConstructorNode",
    ConstructorSegment => "unjw/internal/ConstructorNode",
    ParameterNode => "jakarta/validation/Path$ParameterNode",
    ParameterSegment => "unjw/internal/ParameterNode",
    ReturnValueNode => "jakarta/validation/Path$ReturnValueNode",
    ReturnValueSegment => "unjw/internal/ReturnValueNode",
    CrossParameterNode => "jakarta/validation/Path$CrossParameterNode",
    CrossParameterSegment => "unjw/internal/CrossParameterNode",
    Finder => "jakarta/validation/metadata/ElementDescriptor$ConstraintFinder",
    FinderImpl => "unjw/internal/ConstraintFinder",
    RuleSite => "unjw/internal/ConstraintSite",
    ElementInfo => "jakarta/validation/metadata/ElementDescriptor",
    BeanInfo => "jakarta/validation/metadata/BeanDescriptor",
    PropertyInfo => "jakarta/validation/metadata/PropertyDescriptor",
    CascadableInfo => "jakarta/validation/metadata/CascadableDescriptor",
    TypeInfo => "jakarta/validation/metadata/ContainerElementTypeDescriptor",
    TypeInfoImpl => "unjw/internal/ContainerElementTypeDescriptor",
    ContainerInfo => "jakarta/validation/metadata/ContainerDescriptor",
    ConversionInfo => "jakarta/validation/metadata/GroupConversionDescriptor",
    BeanInfoImpl => "unjw/internal/BeanDescriptor",
    PropertyInfoImpl => "unjw/internal/PropertyDescriptor",
    ConversionInfoImpl => "unjw/internal/GroupConversionDescriptor",
    Descriptor => "jakarta/validation/metadata/ConstraintDescriptor",
    DescriptorImpl => "unjw/internal/ConstraintDescriptor",
    ValidatorContext => "unjw/internal/ConstraintValidatorContext",
    MessageBuilder => "unjw/internal/ConstraintViolationBuilder",
    CustomMessage => "unjw/internal/ConstraintMessage",
    NameProvider => "jakarta/validation/ParameterNameProvider",
    DefaultNames => "unjw/internal/ValidationParameterNames",
    DefaultValidators => "unjw/internal/ConstraintValidatorFactory",
    Interpolator => "jakarta/validation/MessageInterpolator",
    InterpolationContext => "jakarta/validation/MessageInterpolator$Context",
    DefaultInterpolator => "unjw/internal/DefaultMessageInterpolator",
    MessageContext => "unjw/internal/MessageContext",
    DefaultClock => "unjw/internal/ValidationClockProvider",
    DefaultServices => "unjw/internal/ValidationServices",
    BuiltinFactory => "unjw/internal/ValidatorFactory",
    ValidatorEntry => "unjw/internal/ValidatorEntry",
    Engine => "unjw/internal/Validator",
    Failure => "unjw/internal/ConstraintViolation",
    Frame => "unjw/internal/ValidationFrame",
    FactoryContext => "jakarta/validation/ValidatorContext",
    FactoryContextImpl => "unjw/internal/ValidatorContext",
    BeanReceiver => "unjw/internal/ValidationValueReceiver",
    ExecutableReceiver => "unjw/internal/ExecutableValueReceiver",
    ExtractorState => "unjw/internal/ValidationLayer",
    BeanPath => "unjw/internal/ValidationPath",
    BeanSegment => "unjw/internal/BeanNode",
    ElementSegment => "unjw/internal/ContainerElementNode",
    Segment => "unjw/internal/PropertyNode",
}

impl Class {
    pub(super) fn access(self) -> u16 {
        match self {
            Provider | ProviderResolver | BootstrapState | ConfigurationState | SpecificBootstrap | Traversable
            | GenericBootstrap | BootstrapInfo | Configuration | FactoryContext
            | ExecutableValidator | MethodNode | ConstructorNode | ParameterNode
            | ReturnValueNode | CrossParameterNode | ExecutableInfo | MethodInfo
            | ConstructorInfo | ParameterInfo | ReturnInfo | CrossInfo | Unwrapping | Skip
            | Unwrap | Factory | Validator | Violation | Node | Path | Property | ElementNode
            | BeanNode | Finder | ElementInfo | BeanInfo | PropertyInfo | TypeInfo
            | CascadableInfo | ContainerInfo | ConversionInfo | Interpolator
            | InterpolationContext | NameProvider | Descriptor => PUBLIC | INTERFACE | ABSTRACT,
            Invocation
            | MethodSegment
            | ConstructorSegment
            | ParameterSegment
            | ReturnValueSegment
            | CrossParameterSegment
            | MethodInfoImpl
            | ConstructorInfoImpl
            | ParameterInfoImpl
            | ReturnInfoImpl
            | CrossInfoImpl
            | FinderImpl
            | RuleSite
            | BeanInfoImpl
            | PropertyInfoImpl
            | TypeInfoImpl
            | ConversionInfoImpl
            | DescriptorImpl
            | ValidatorContext
            | MessageBuilder
            | CustomMessage
            | DefaultNames
            | DefaultValidators
            | DefaultInterpolator
            | MessageContext
            | DefaultClock
            | DefaultServices
            | BuiltinFactory
            | ValidatorEntry
            | Engine
            | Failure
            | Frame
            | BuiltinProvider | DefaultResolver | SpecificBootstrapImpl | DefaultTraversable
            | GenericBootstrapImpl
            | BootstrapInfoImpl
            | ConfigurationImpl
            | FactoryContextImpl
            | BeanReceiver
            | ExecutableReceiver
            | ExtractorState
            | BeanPath
            | Segment
            | ElementSegment
            | BeanSegment => FINAL,
            _ => PUBLIC,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            ValidationException => Builtin::RuntimeException,
            ViolationException => ERROR,
            ExtractorDefinition | ExtractorDeclaration | DeclarationException
            | DefinitionException | GroupException | NoProvider => ERROR,
            UnexpectedType => B(DeclarationException),
            _ => Builtin::Object,
        }
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        match self {
            Skip | Unwrap => vec![Builtin::Annotation(annotation::Class::Jakarta(
                annotation::jakarta::Class::ValidationPayload,
            ))],
            Factory => vec![Builtin::AutoCloseable],
            Path => vec![J(C::Iterable)],
            MethodNode | ConstructorNode | ParameterNode | ReturnValueNode | CrossParameterNode
            | Property | ElementNode | BeanNode => vec![B(Node)],
            MethodSegment => vec![B(MethodNode)],
            ConstructorSegment => vec![B(ConstructorNode)],
            ParameterSegment => vec![B(ParameterNode)],
            ReturnValueSegment => vec![B(ReturnValueNode)],
            CrossParameterSegment => vec![B(CrossParameterNode)],
            BeanSegment => vec![B(BeanNode)],
            ElementSegment => vec![B(ElementNode)],
            ValidatorContext => {
                vec![Builtin::by_name("jakarta/validation/ConstraintValidatorContext").unwrap()]
            }
            MessageBuilder => builder::interfaces(),
            DefaultNames => vec![B(NameProvider)],
            DefaultValidators => {
                vec![Builtin::by_name("jakarta/validation/ConstraintValidatorFactory").unwrap()]
            }
            DefaultInterpolator => vec![B(Interpolator)],
            MessageContext => vec![B(InterpolationContext)],
            DefaultClock => vec![Builtin::by_name("jakarta/validation/ClockProvider").unwrap()],
            BuiltinFactory => vec![B(Factory)],
            Engine => vec![B(Validator), B(ExecutableValidator)],
            BuiltinProvider => vec![B(Provider)],
            DefaultResolver => vec![B(ProviderResolver)],
            DefaultTraversable => vec![B(Traversable)],
            GenericBootstrapImpl => vec![B(GenericBootstrap), B(BootstrapState)],
            SpecificBootstrapImpl => vec![B(SpecificBootstrap)],
            BootstrapInfoImpl => vec![B(BootstrapInfo)],
            ConfigurationImpl => vec![B(Configuration), B(ConfigurationState)],
            FactoryContextImpl => vec![B(FactoryContext)],
            BeanReceiver | ExecutableReceiver => vec![extractor::interface()],
            Failure => vec![B(Violation)],
            BeanPath => vec![B(Path)],
            Segment => vec![B(Property)],
            ParameterInfo | ReturnInfo => vec![B(ElementInfo), B(CascadableInfo), B(ContainerInfo)],
            CrossInfo | ExecutableInfo => vec![B(ElementInfo)],
            MethodInfo | ConstructorInfo => vec![B(ExecutableInfo)],
            MethodInfoImpl => vec![B(MethodInfo)],
            ConstructorInfoImpl => vec![B(ConstructorInfo)],
            ParameterInfoImpl => vec![B(ParameterInfo)],
            ReturnInfoImpl => vec![B(ReturnInfo)],
            CrossInfoImpl => vec![B(CrossInfo)],
            FinderImpl => vec![B(Finder)],
            BeanInfo => vec![B(ElementInfo)],
            TypeInfoImpl => vec![B(TypeInfo)],
            PropertyInfo | TypeInfo => vec![B(ElementInfo), B(CascadableInfo), B(ContainerInfo)],
            BeanInfoImpl => vec![B(BeanInfo)],
            PropertyInfoImpl => vec![B(PropertyInfo)],
            ConversionInfoImpl => vec![B(ConversionInfo)],
            DescriptorImpl => vec![B(Descriptor)],
            _ => vec![],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            ValidatorContext => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            MessageBuilder => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            CustomMessage => &[PAYLOAD; 3],
            // Factory: bundle, extractors, locale, clock, names, validator factory, cache, defaults, interpolator, XML mappings, traversal.
            // Engine: bundle, extractors, clock, locale, names, validator factory, owner, interpolator, traversal.
            BuiltinFactory => &[
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD, // optional per-bean XML selection
            ],
            Engine => &[
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            ValidatorEntry => &[
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            DefaultInterpolator => &[PAYLOAD],
            MessageContext => &[PAYLOAD, ValType::I32, PAYLOAD],
            BootstrapInfoImpl => &[ValType::I32],
            ConfigurationImpl => &[PAYLOAD; 14],
            GenericBootstrapImpl | SpecificBootstrapImpl => &[PAYLOAD; 2],
            DefaultResolver => &[PAYLOAD],
            FactoryContextImpl => &[PAYLOAD; 7],
            DefaultServices => &[PAYLOAD; 3],
            BeanReceiver | ExecutableReceiver => extractor::FIELDS,
            ExtractorState => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ViolationException => &[PAYLOAD],
            MethodInfoImpl | ConstructorInfoImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ],
            ParameterInfoImpl | ReturnInfoImpl | CrossInfoImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            FinderImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32], // sites, kinds, groups, local
            RuleSite => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            // Class, constraints, property map, properties, sites, names, XML mappings.
            BeanInfoImpl => &[PAYLOAD; 7],
            PropertyInfoImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD, // sites
            ],
            TypeInfoImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD, // sites
            ],
            ConversionInfoImpl => &[PAYLOAD; 2],
            DescriptorImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            Failure => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ], // root, root type, value, path, template, message, leaf, rule id, invocation, descriptor context
            Frame => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            Invocation => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32], // executable, parameters, result, constructor
            MethodSegment | ConstructorSegment => &[PAYLOAD; 4],
            ParameterSegment => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ReturnValueSegment | CrossParameterSegment => &[PAYLOAD; 3],
            // Parent, name, display text, index, key, container class, argument, node kind.
            BeanPath => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ],
            Segment | ElementSegment | BeanSegment => &[PAYLOAD; 3],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract(bool),
    Bootstrap,
    BaseBootstrap,
    ReadBootstrap,
    IgnoreXml,
    Xml(xml::Query),
    ByDefault,
    ByProvider,
    Resolver,
    CurrentResolver,
    DefaultResolver,
    Providers,
    NewConfiguration(bool),
    ProviderFactory,
    ApplyMappings,
    ConfigState(u8),
    Traversable,
    Reachable,
    Configure,
    BuildFactory,
    FactoryInterpolator,
    Subscript,
    BundleIndex,
    CustomInterpolate,
    ViolationInterpolate,
    ForwardedInterpolate,
    DefaultInterpolate(bool),
    FactoryClock,
    FactoryTraversable,
    FactoryNames,
    FactoryValidators,
    CacheValidator,
    EndVisit,
    CloseFactory,
    InitViolation(bool),
    Equality(bool),
    GetDescriptor,
    LookupDescriptor(bool),
    DecimalLimit,
    XmlArray,
    XmlArrayLiteral,
    XmlFlags,
    XmlPattern,
    XmlText,
    XmlInteger,
    XmlEqual,
    Executable(executable::Query),
    Info(index::info::Query),
    Find(finder::Query),
    Disable,
    Builder,
    AddMessage,
    Step(builder::Step),
    Provider(Class),
    Names(bool),
    Instance,
    Clock,
    NewValidator,
    Noop,
    Validate(ClassQuery),
    Scan,
    ForExecutables,
    Intercept(u8),
    Invoke(bool, bool),
    CheckInvocation,
    UsingContext,
    AddExtractor,
    ContextValidator,
    SetProvider(u32),
    ContextClock,
    Receive(extractor::Mode),
    Interpolate,
    EmailAddress,
    ExecutableValue(u32),
    Get(Class, u32),
    Display,
    Iterator,
    Kind,
    AppliesTo,
    NodeField(u32),
    Position(u32),
    Unwrap,
}
#[derive(Clone, Copy)]
pub(super) enum ClassQuery {
    Bean,
    Property,
    Value,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (ElementInfo|ExecutableInfo|BeanInfoImpl|PropertyInfoImpl|TypeInfoImpl|MethodInfoImpl|ConstructorInfoImpl|ParameterInfoImpl|ReturnInfoImpl|CrossInfoImpl,"findConstraints","()Ljakarta/validation/metadata/ElementDescriptor$ConstraintFinder;")=>Self::Find(finder::Query::New),
        (Finder|FinderImpl,"declaredOn","([Ljava/lang/annotation/ElementType;)Ljakarta/validation/metadata/ElementDescriptor$ConstraintFinder;")=>Self::Find(finder::Query::Kinds),
        (Finder|FinderImpl,"unorderedAndMatchingGroups","([Ljava/lang/Class;)Ljakarta/validation/metadata/ElementDescriptor$ConstraintFinder;")=>Self::Find(finder::Query::Groups),
        (Finder|FinderImpl,"lookingAt","(Ljakarta/validation/metadata/Scope;)Ljakarta/validation/metadata/ElementDescriptor$ConstraintFinder;")=>Self::Find(finder::Query::Scope),
        (Finder|FinderImpl,"hasConstraints","()Z")=>Self::Find(finder::Query::Has),
        (Finder|FinderImpl,"getConstraintDescriptors","()Ljava/util/Set;")=>Self::Find(finder::Query::All),
        (Validator|Engine,"getConstraintsForClass","(Ljava/lang/Class;)Ljakarta/validation/metadata/BeanDescriptor;")=>Self::Info(index::info::Query::Describe),
        (ElementInfo|CrossInfo|BeanInfoImpl|PropertyInfoImpl|TypeInfoImpl|MethodInfoImpl|ConstructorInfoImpl|ParameterInfoImpl|ReturnInfoImpl|CrossInfoImpl,"getElementClass",CLASS)=>Self::Info(index::info::Query::Type),
        (ElementInfo|ExecutableInfo|BeanInfoImpl|PropertyInfoImpl|TypeInfoImpl|MethodInfoImpl|ConstructorInfoImpl|ParameterInfoImpl|ReturnInfoImpl|CrossInfoImpl,"hasConstraints","()Z")=>Self::Info(index::info::Query::Has),
        (ElementInfo|ExecutableInfo|BeanInfoImpl|PropertyInfoImpl|TypeInfoImpl|MethodInfoImpl|ConstructorInfoImpl|ParameterInfoImpl|ReturnInfoImpl|CrossInfoImpl,"getConstraintDescriptors","()Ljava/util/Set;")=>Self::Info(index::info::Query::Set(1)),
        (BeanInfo|BeanInfoImpl,"getConstraintsForMethod","(Ljava/lang/String;[Ljava/lang/Class;)Ljakarta/validation/metadata/MethodDescriptor;")=>Self::Executable(executable::Query::Method),
        (BeanInfo|BeanInfoImpl,"getConstraintsForConstructor","([Ljava/lang/Class;)Ljakarta/validation/metadata/ConstructorDescriptor;")=>Self::Executable(executable::Query::Constructor),
        (BeanInfo|BeanInfoImpl,"getConstrainedMethods","(Ljakarta/validation/metadata/MethodType;[Ljakarta/validation/metadata/MethodType;)Ljava/util/Set;")=>Self::Executable(executable::Query::Methods),
        (BeanInfo|BeanInfoImpl,"getConstrainedConstructors","()Ljava/util/Set;")=>Self::Executable(executable::Query::Constructors),
        (ParameterInfo|ParameterInfoImpl,"getName",STRING)=>Self::Get(ParameterInfoImpl,2),
        (ParameterInfo|ParameterInfoImpl,"getIndex","()I")=>Self::Get(ParameterInfoImpl,8),
        (ParameterInfoImpl|ReturnInfoImpl,"isCascaded","()Z")=>Self::Executable(executable::Query::Field(3)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"getName",STRING)=>Self::Executable(executable::Query::Field(2)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"getParameterDescriptors","()Ljava/util/List;")=>Self::Executable(executable::Query::Field(3)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"getCrossParameterDescriptor","()Ljakarta/validation/metadata/CrossParameterDescriptor;")=>Self::Executable(executable::Query::Field(4)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"getReturnValueDescriptor","()Ljakarta/validation/metadata/ReturnValueDescriptor;")=>Self::Executable(executable::Query::Field(5)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"hasConstrainedParameters","()Z")=>Self::Executable(executable::Query::Field(6)),
        (ExecutableInfo|MethodInfoImpl|ConstructorInfoImpl,"hasConstrainedReturnValue","()Z")=>Self::Executable(executable::Query::Field(7)),
        (BeanInfo|BeanInfoImpl,"isBeanConstrained","()Z")=>Self::Info(index::info::Query::Constrained),
        (BeanInfo|BeanInfoImpl,"getConstraintsForProperty","(Ljava/lang/String;)Ljakarta/validation/metadata/PropertyDescriptor;")=>Self::Info(index::info::Query::Lookup),
        (BeanInfo|BeanInfoImpl,"getConstrainedProperties","()Ljava/util/Set;")=>Self::Info(index::info::Query::Set(3)),
        (PropertyInfo|PropertyInfoImpl,"getPropertyName",STRING)=>Self::Get(PropertyInfoImpl,2),
        (ContainerInfo|PropertyInfoImpl|TypeInfoImpl|ParameterInfoImpl|ReturnInfoImpl,"getConstrainedContainerElementTypes","()Ljava/util/Set;")=>Self::Info(index::info::Query::Set(5)),
        (TypeInfo|TypeInfoImpl,"getContainerClass",CLASS)=>Self::Get(TypeInfoImpl,2),
        (TypeInfo|TypeInfoImpl,"getTypeArgumentIndex","()Ljava/lang/Integer;")=>Self::Get(TypeInfoImpl,7),
        (TypeInfoImpl,"isCascaded","()Z")=>Self::Get(TypeInfoImpl,3),
        (CascadableInfo|PropertyInfoImpl,"isCascaded","()Z")=>Self::Get(PropertyInfoImpl,3),
        (CascadableInfo|PropertyInfoImpl|TypeInfoImpl|ParameterInfoImpl|ReturnInfoImpl,"getGroupConversions","()Ljava/util/Set;")=>Self::Info(index::info::Query::Set(4)),
        (ConversionInfo|ConversionInfoImpl,"getFrom",CLASS)=>Self::Get(ConversionInfoImpl,0),
        (ConversionInfo|ConversionInfoImpl,"getTo",CLASS)=>Self::Get(ConversionInfoImpl,1),
        (Failure|BeanPath,"equals","(Ljava/lang/Object;)Z")=>Self::Equality(false),
        (Failure|BeanPath,"hashCode","()I")=>Self::Equality(true),
        (Interpolator|DefaultInterpolator,"interpolate",CALLBACK)=>Self::DefaultInterpolate(false),
        (Interpolator|DefaultInterpolator,"interpolate",EXPLICIT)=>Self::DefaultInterpolate(true),
        (DefaultInterpolator,"unjwBundle",BUNDLE)=>Self::BundleIndex,
        (Engine,"unjwViolationInterpolate",VIOLATION_TEMPLATE)=>Self::ViolationInterpolate,
        (Engine,"unjwCustomInterpolate",CUSTOM)=>Self::CustomInterpolate,
        (Engine,"unjwForwardedInterpolate",CUSTOM)=>Self::ForwardedInterpolate,
        (ConfigurationImpl,"unjwBaseFactory",FACTORY)=>Self::BaseBootstrap,
        (Configuration|ConfigurationImpl,"getBootstrapConfiguration","()Ljakarta/validation/BootstrapConfiguration;")=>Self::ReadBootstrap,
        (Configuration|ConfigurationImpl,"ignoreXmlConfiguration","()Ljakarta/validation/Configuration;")=>Self::IgnoreXml,
        (BootstrapInfo|BootstrapInfoImpl,"getDefaultProviderClassName",STRING)=>Self::Xml(xml::Query::Service(0)),
        (BootstrapInfo|BootstrapInfoImpl,"getMessageInterpolatorClassName",STRING)=>Self::Xml(xml::Query::Service(1)),
        (BootstrapInfo|BootstrapInfoImpl,"getTraversableResolverClassName",STRING)=>Self::Xml(xml::Query::Service(2)),
        (BootstrapInfo|BootstrapInfoImpl,"getConstraintValidatorFactoryClassName",STRING)=>Self::Xml(xml::Query::Service(3)),
        (BootstrapInfo|BootstrapInfoImpl,"getParameterNameProviderClassName",STRING)=>Self::Xml(xml::Query::Service(4)),
        (BootstrapInfo|BootstrapInfoImpl,"getClockProviderClassName",STRING)=>Self::Xml(xml::Query::Service(5)),
        (BootstrapInfo|BootstrapInfoImpl,"getValueExtractorClassNames","()Ljava/util/Set;")=>Self::Xml(xml::Query::Extractors),
        (BootstrapInfo|BootstrapInfoImpl,"getConstraintMappingResourcePaths","()Ljava/util/Set;")=>Self::Xml(xml::Query::Mappings),
        (BootstrapInfo|BootstrapInfoImpl,"getDefaultValidatedExecutableTypes","()Ljava/util/Set;")=>Self::Xml(xml::Query::Types),
        (BootstrapInfo|BootstrapInfoImpl,"getProperties","()Ljava/util/Map;")=>Self::Xml(xml::Query::Properties),
        (BootstrapInfo|BootstrapInfoImpl,"isExecutableValidationEnabled","()Z")=>Self::Xml(xml::Query::Enabled),
        (Configuration|ConfigurationImpl,"messageInterpolator","(Ljakarta/validation/MessageInterpolator;)Ljakarta/validation/Configuration;")=>Self::SetProvider(6),
        (FactoryContext|FactoryContextImpl,"messageInterpolator","(Ljakarta/validation/MessageInterpolator;)Ljakarta/validation/ValidatorContext;")=>Self::SetProvider(5),
        (Configuration|ConfigurationImpl,"getDefaultMessageInterpolator","()Ljakarta/validation/MessageInterpolator;")=>Self::Provider(DefaultInterpolator),
        (Factory|BuiltinFactory,"getMessageInterpolator","()Ljakarta/validation/MessageInterpolator;")=>Self::FactoryInterpolator,
        (InterpolationContext|MessageContext,"getValidatedValue","()Ljava/lang/Object;")=>Self::Get(MessageContext,0),
        (InterpolationContext|MessageContext|Violation|Failure,"getConstraintDescriptor","()Ljakarta/validation/metadata/ConstraintDescriptor;")=>Self::GetDescriptor,
        (DescriptorImpl,"unjwDecimalLimit",DECIMAL_LIMIT)=>Self::DecimalLimit,
        (DescriptorImpl,"unjwXmlArray",XML_ARRAY)=>Self::XmlArray,
        (DescriptorImpl,"unjwXmlArrayLiteral",XML_ARRAY_LITERAL)=>Self::XmlArrayLiteral,
        (DescriptorImpl,"unjwXmlFlags",XML_FLAGS)=>Self::XmlFlags,
        (DescriptorImpl,"unjwXmlPattern",XML_PATTERN)=>Self::XmlPattern,
        (DescriptorImpl,"unjwXmlText",XML_TEXT)=>Self::XmlText,
        (DescriptorImpl,"unjwXmlInteger",XML_INTEGER)=>Self::XmlInteger,
        (DescriptorImpl,"unjwXmlEqual",XML_EQUAL)=>Self::XmlEqual,
        (DescriptorImpl,"unjwDescriptor",DESCRIPTOR_LOOKUP)=>Self::LookupDescriptor(false),
        (DescriptorImpl,"unjwExecutableDescriptor",DESCRIPTOR_LOOKUP)=>Self::LookupDescriptor(true),
        (Descriptor|DescriptorImpl,"getAnnotation","()Ljava/lang/annotation/Annotation;")=>Self::Get(DescriptorImpl,0),
        (Descriptor|DescriptorImpl,"getMessageTemplate",STRING)=>Self::Get(DescriptorImpl,1),
        (Descriptor|DescriptorImpl,"getGroups","()Ljava/util/Set;")=>Self::Get(DescriptorImpl,2),
        (Descriptor|DescriptorImpl,"getPayload","()Ljava/util/Set;")=>Self::Get(DescriptorImpl,3),
        (Descriptor|DescriptorImpl,"getValidationAppliesTo","()Ljakarta/validation/ConstraintTarget;")=>Self::AppliesTo,
        (Descriptor|DescriptorImpl,"getConstraintValidatorClasses","()Ljava/util/List;")=>Self::Get(DescriptorImpl,4),
        (Descriptor|DescriptorImpl,"getAttributes","()Ljava/util/Map;")=>Self::Get(DescriptorImpl,5),
        (Descriptor|DescriptorImpl,"getComposingConstraints","()Ljava/util/Set;")=>Self::Get(DescriptorImpl,6),
        (Descriptor|DescriptorImpl,"getValueUnwrapping","()Ljakarta/validation/metadata/ValidateUnwrappedValue;")=>Self::Get(DescriptorImpl,7),
        (Descriptor|DescriptorImpl,"isReportAsSingleViolation","()Z")=>Self::Get(DescriptorImpl,8),
        (Descriptor|DescriptorImpl,"unwrap",UNWRAP)=>Self::Unwrap,
        (ViolationException,"<init>","(Ljava/util/Set;)V")=>Self::InitViolation(false),
        (ViolationException,"<init>","(Ljava/lang/String;Ljava/util/Set;)V")=>Self::InitViolation(true),
        (ViolationException,"getConstraintViolations","()Ljava/util/Set;")=>Self::Get(ViolationException,violation::SET),
        (ValidatorContext,"getDefaultConstraintMessageTemplate",STRING)=>Self::Get(ValidatorContext,0),
        (ValidatorContext,"disableDefaultConstraintViolation","()V")=>Self::Disable,
        (ValidatorContext,"buildConstraintViolationWithTemplate","(Ljava/lang/String;)Ljakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder;")=>Self::Builder,
        (MessageBuilder,"addConstraintViolation","()Ljakarta/validation/ConstraintValidatorContext;")=>Self::AddMessage,
        (FactoryContext|FactoryContextImpl,"clockProvider","(Ljakarta/validation/ClockProvider;)Ljakarta/validation/ValidatorContext;")=>Self::SetProvider(2),
        (ValidatorContext,"getClockProvider","()Ljakarta/validation/ClockProvider;")=>Self::ContextClock,
        (Factory|BuiltinFactory,"getTraversableResolver","()Ljakarta/validation/TraversableResolver;")=>Self::FactoryTraversable,
        (FactoryContext|FactoryContextImpl,"traversableResolver","(Ljakarta/validation/TraversableResolver;)Ljakarta/validation/ValidatorContext;")=>Self::SetProvider(6),
        (Factory|BuiltinFactory,"getClockProvider","()Ljakarta/validation/ClockProvider;")=>Self::FactoryClock,
        (DefaultClock,"getClock","()Ljava/time/Clock;")=>Self::Clock,
        (ValidatorContext,"unwrap",UNWRAP)=>Self::Unwrap,
        (Validation,"<init>","()V")=>Self::Noop,
        (Validation,"byProvider","(Ljava/lang/Class;)Ljakarta/validation/bootstrap/ProviderSpecificBootstrap;")=>Self::ByProvider,
        (GenericBootstrap|GenericBootstrapImpl,"providerResolver","(Ljakarta/validation/ValidationProviderResolver;)Ljakarta/validation/bootstrap/GenericBootstrap;")=>Self::Resolver,
        (SpecificBootstrap|SpecificBootstrapImpl,"providerResolver","(Ljakarta/validation/ValidationProviderResolver;)Ljakarta/validation/bootstrap/ProviderSpecificBootstrap;")=>Self::Resolver,
        (SpecificBootstrap|SpecificBootstrapImpl,"configure","()Ljakarta/validation/Configuration;")=>Self::Configure,
        (BootstrapState|GenericBootstrapImpl,"getValidationProviderResolver","()Ljakarta/validation/ValidationProviderResolver;")=>Self::CurrentResolver,
        (BootstrapState|GenericBootstrapImpl,"getDefaultValidationProviderResolver","()Ljakarta/validation/ValidationProviderResolver;")=>Self::DefaultResolver,
        (ProviderResolver|DefaultResolver,"getValidationProviders","()Ljava/util/List;")=>Self::Providers,
        (Provider|BuiltinProvider,"createSpecializedConfiguration","(Ljakarta/validation/spi/BootstrapState;)Ljakarta/validation/Configuration;")=>Self::NewConfiguration(false),
        (Provider|BuiltinProvider,"createGenericConfiguration","(Ljakarta/validation/spi/BootstrapState;)Ljakarta/validation/Configuration;")=>Self::NewConfiguration(true),
        (Provider|BuiltinProvider,"buildValidatorFactory","(Ljakarta/validation/spi/ConfigurationState;)Ljakarta/validation/ValidatorFactory;")=>Self::ProviderFactory,
        (ConfigurationImpl,"unjwApplyMappings",APPLY_MAPPINGS_DESC)=>Self::ApplyMappings,
        (Configuration|ConfigurationImpl,"addProperty","(Ljava/lang/String;Ljava/lang/String;)Ljakarta/validation/Configuration;")=>Self::ConfigState(9),
        (Configuration|ConfigurationImpl,"addMapping","(Ljava/io/InputStream;)Ljakarta/validation/Configuration;")=>Self::ConfigState(10),
        (Configuration|ConfigurationImpl,"traversableResolver","(Ljakarta/validation/TraversableResolver;)Ljakarta/validation/Configuration;")=>Self::ConfigState(11),
        (Configuration|ConfigurationImpl,"getDefaultTraversableResolver","()Ljakarta/validation/TraversableResolver;")=>Self::Traversable,
        (Traversable|DefaultTraversable,"isReachable"|"isCascadable","(Ljava/lang/Object;Ljakarta/validation/Path$Node;Ljava/lang/Class;Ljakarta/validation/Path;Ljava/lang/annotation/ElementType;)Z")=>Self::Reachable,
        (ConfigurationState|ConfigurationImpl,"isIgnoreXmlConfiguration","()Z")=>Self::ConfigState(0),
        (ConfigurationState|ConfigurationImpl,"getMessageInterpolator","()Ljakarta/validation/MessageInterpolator;")=>Self::ConfigState(1),
        (ConfigurationState|ConfigurationImpl,"getMappingStreams","()Ljava/util/Set;")=>Self::ConfigState(2),
        (ConfigurationState|ConfigurationImpl,"getValueExtractors","()Ljava/util/Set;")=>Self::ConfigState(3),
        (ConfigurationState|ConfigurationImpl,"getConstraintValidatorFactory","()Ljakarta/validation/ConstraintValidatorFactory;")=>Self::ConfigState(4),
        (ConfigurationState|ConfigurationImpl,"getTraversableResolver","()Ljakarta/validation/TraversableResolver;")=>Self::ConfigState(5),
        (ConfigurationState|ConfigurationImpl,"getParameterNameProvider","()Ljakarta/validation/ParameterNameProvider;")=>Self::ConfigState(6),
        (ConfigurationState|ConfigurationImpl,"getClockProvider","()Ljakarta/validation/ClockProvider;")=>Self::ConfigState(7),
        (ConfigurationState|ConfigurationImpl,"getProperties","()Ljava/util/Map;")=>Self::ConfigState(8),
        (Validation,"byDefaultProvider","()Ljakarta/validation/bootstrap/GenericBootstrap;")=>Self::ByDefault,
        (GenericBootstrap|GenericBootstrapImpl,"configure","()Ljakarta/validation/Configuration;")=>Self::Configure,
        (Configuration|ConfigurationImpl,"addValueExtractor","(Ljakarta/validation/valueextraction/ValueExtractor;)Ljakarta/validation/Configuration;")=>Self::AddExtractor,
        (Configuration|ConfigurationImpl,"clockProvider","(Ljakarta/validation/ClockProvider;)Ljakarta/validation/Configuration;")=>Self::SetProvider(2),
        (Configuration|ConfigurationImpl,"getDefaultClockProvider","()Ljakarta/validation/ClockProvider;")=>Self::Provider(DefaultClock),
        (Configuration|ConfigurationImpl,"getDefaultParameterNameProvider","()Ljakarta/validation/ParameterNameProvider;")=>Self::Provider(DefaultNames),
        (Configuration|ConfigurationImpl,"getDefaultConstraintValidatorFactory","()Ljakarta/validation/ConstraintValidatorFactory;")=>Self::Provider(DefaultValidators),
        (Configuration|ConfigurationImpl,"buildValidatorFactory",FACTORY)=>Self::BuildFactory,
        (Validation,"buildDefaultValidatorFactory",FACTORY)=>Self::Bootstrap,
        (Configuration|ConfigurationImpl,"parameterNameProvider","(Ljakarta/validation/ParameterNameProvider;)Ljakarta/validation/Configuration;")=>Self::SetProvider(3),
        (FactoryContext|FactoryContextImpl,"parameterNameProvider","(Ljakarta/validation/ParameterNameProvider;)Ljakarta/validation/ValidatorContext;")=>Self::SetProvider(3),
        (Factory|BuiltinFactory,"getParameterNameProvider","()Ljakarta/validation/ParameterNameProvider;")=>Self::FactoryNames,
        (NameProvider|DefaultNames,"getParameterNames","(Ljava/lang/reflect/Method;)Ljava/util/List;")=>Self::Names(false),
        (NameProvider|DefaultNames,"getParameterNames","(Ljava/lang/reflect/Constructor;)Ljava/util/List;")=>Self::Names(true),
        (Configuration|ConfigurationImpl,"constraintValidatorFactory","(Ljakarta/validation/ConstraintValidatorFactory;)Ljakarta/validation/Configuration;")=>Self::SetProvider(4),
        (FactoryContext|FactoryContextImpl,"constraintValidatorFactory","(Ljakarta/validation/ConstraintValidatorFactory;)Ljakarta/validation/ValidatorContext;")=>Self::SetProvider(4),
        (Factory|BuiltinFactory,"getConstraintValidatorFactory","()Ljakarta/validation/ConstraintValidatorFactory;")=>Self::FactoryValidators,
        (Engine,"unjwEndVisit",END_VISIT)=>Self::EndVisit,
        (Engine,"unjwCachedValidator",CACHE_VALIDATOR)=>Self::CacheValidator,
        (DefaultValidators,"getInstance","(Ljava/lang/Class;)Ljakarta/validation/ConstraintValidator;")=>Self::Instance,
        (DefaultValidators,"releaseInstance","(Ljakarta/validation/ConstraintValidator;)V")=>Self::Noop,
        (Factory|BuiltinFactory,"usingContext","()Ljakarta/validation/ValidatorContext;")=>Self::UsingContext,
        (FactoryContext|FactoryContextImpl,"getValidator",VALIDATOR)=>Self::ContextValidator,
        (FactoryContext|FactoryContextImpl,"addValueExtractor","(Ljakarta/validation/valueextraction/ValueExtractor;)Ljakarta/validation/ValidatorContext;")=>Self::AddExtractor,
        (Factory|BuiltinFactory,"getValidator",VALIDATOR)=>Self::NewValidator,
        (Factory|BuiltinFactory,"close","()V")=>Self::CloseFactory,
        (Validator|Engine,"validate",CHECK)=>Self::Validate(ClassQuery::Bean),
        (Validator|Engine,"validateProperty",PROPERTY)=>Self::Validate(ClassQuery::Property),
        (Validator|Engine,"validateValue",VALUE)=>Self::Validate(ClassQuery::Value),
        (Validator|Engine,"forExecutables","()Ljakarta/validation/executable/ExecutableValidator;")=>Self::ForExecutables,
        (ExecutableValidator|Engine,"validateParameters","(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;")=>Self::Invoke(false,false),
        (ExecutableValidator|Engine,"validateReturnValue","(Ljava/lang/Object;Ljava/lang/reflect/Method;Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;")=>Self::Invoke(false,true),
        (ExecutableValidator|Engine,"validateConstructorParameters","(Ljava/lang/reflect/Constructor;[Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;")=>Self::Invoke(true,false),
        (ExecutableValidator|Engine,"validateConstructorReturnValue","(Ljava/lang/reflect/Constructor;Ljava/lang/Object;[Ljava/lang/Class;)Ljava/util/Set;")=>Self::Invoke(true,true),
        (BeanReceiver|ExecutableReceiver,"value","(Ljava/lang/String;Ljava/lang/Object;)V")=>Self::Receive(extractor::Mode::Value),
        (BeanReceiver|ExecutableReceiver,"iterableValue","(Ljava/lang/String;Ljava/lang/Object;)V")=>Self::Receive(extractor::Mode::Iterable),
        (BeanReceiver|ExecutableReceiver,"indexedValue","(Ljava/lang/String;ILjava/lang/Object;)V")=>Self::Receive(extractor::Mode::Indexed),
        (BeanReceiver|ExecutableReceiver,"keyedValue","(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V")=>Self::Receive(extractor::Mode::Keyed),
        (Engine,"unjwBeforeConstruction",INTERCEPT_DESCRIPTOR)=>Self::Intercept(5),
        (Engine,"unjwAfterConstruction",INTERCEPT_DESCRIPTOR)=>Self::Intercept(6),
        (Engine,"unjwAroundConstruction",INTERCEPT_DESCRIPTOR)=>Self::Intercept(7),
        (Engine,"unjwInvalidOverride",INTERCEPT_DESCRIPTOR)=>Self::Intercept(0),
        (Engine,"unjwBefore",INTERCEPT_DESCRIPTOR)=>Self::Intercept(1),
        (Engine,"unjwAfter",INTERCEPT_DESCRIPTOR)=>Self::Intercept(2),
        (Engine,"unjwAround",INTERCEPT_DESCRIPTOR)=>Self::Intercept(3),
        (Engine,"unjwInvoke",INVOKE_SCAN)=>Self::CheckInvocation,
        (MethodNode|MethodSegment|ConstructorNode|ConstructorSegment,"getParameterTypes","()Ljava/util/List;")=>Self::NodeField(3),
        (ParameterNode|ParameterSegment,"getParameterIndex","()I")=>Self::NodeField(3),
        (Engine,"unjwSubscript",SUBSCRIPT)=>Self::Subscript,
        (Engine,"unjwEmail",EMAIL)=>Self::EmailAddress,
        (Engine,"unjwCheck",SCAN)=>Self::Scan,
        (Engine,"unjwInterpolate",INTERPOLATE)=>Self::Interpolate,
        (Violation|Failure,"getRootBean",OBJECT)=>Self::Get(Failure,0),
        (Violation|Failure,"getLeafBean",OBJECT)=>Self::Get(Failure,6),
        (Violation|Failure,"getRootBeanClass",CLASS)=>Self::Get(Failure,1),
        (Violation|Failure,"getInvalidValue",OBJECT)=>Self::Get(Failure,2),
        (Violation|Failure,"getPropertyPath","()Ljakarta/validation/Path;")=>Self::Get(Failure,3),
        (Violation|Failure,"getMessageTemplate",STRING)=>Self::Get(Failure,4),
        (Violation|Failure,"getMessage",STRING)=>Self::Get(Failure,5),
        (Violation|Failure,"getExecutableParameters","()[Ljava/lang/Object;")=>Self::ExecutableValue(1),
        (Violation|Failure,"getExecutableReturnValue",OBJECT)=>Self::ExecutableValue(2),
        (BeanPath,"iterator","()Ljava/util/Iterator;")=>Self::Iterator,
        (Path|BeanPath,"toString",STRING)=>Self::Display,
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"getName",STRING)=>Self::NodeField(0),
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"toString",STRING)=>Self::NodeField(1),
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"getKind","()Ljakarta/validation/ElementKind;")=>Self::Kind,
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"getKey",OBJECT)=>Self::Position(4),
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"getIndex","()Ljava/lang/Integer;")=>Self::Position(3),
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"isInIterable","()Z")=>Self::Position(0),
        (Property|Segment|ElementNode|ElementSegment|BeanNode|BeanSegment,"getContainerClass",CLASS)=>Self::Position(5),
        (Property|Segment|ElementNode|ElementSegment|BeanNode|BeanSegment,"getTypeArgumentIndex","()Ljava/lang/Integer;")=>Self::Position(6),
        (Node|Segment|ElementSegment|BeanSegment|MethodSegment|ConstructorSegment|ParameterSegment|ReturnValueSegment|CrossParameterSegment,"as","(Ljava/lang/Class;)Ljakarta/validation/Path$Node;")=>Self::Unwrap,
        (InterpolationContext|MessageContext|Factory|BuiltinFactory|Validator|Engine|Violation|Failure,"unwrap",UNWRAP)=>Self::Unwrap,
    }
    pub(super) fn find(class: Class, n: &str, d: &str) -> Option<Self> {
        if class == MessageBuilder && n != "addConstraintViolation" {
            return builder::step(n, d).map(Self::Step);
        }
        let method = Self::operation(class, n, d)?;
        Some(if class.access() & INTERFACE != 0 {
            Self::Abstract(matches!(
                method,
                Self::Validate(_)
                    | Self::Invoke(_, _)
                    | Self::Executable(
                        executable::Query::Method
                            | executable::Query::Constructor
                            | executable::Query::Methods
                    )
                    | Self::Find(finder::Query::Groups | finder::Query::Kinds)
            ))
        } else {
            method
        })
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Abstract(args) => PUBLIC | ABSTRACT | if args { VARARGS } else { 0 },
            Self::Subscript
            | Self::ApplyMappings
            | Self::BundleIndex
            | Self::ByProvider
            | Self::ByDefault
            | Self::Bootstrap
            | Self::BaseBootstrap
            | Self::DecimalLimit
            | Self::XmlArray
            | Self::XmlArrayLiteral
            | Self::XmlFlags
            | Self::XmlPattern
            | Self::XmlText
            | Self::XmlInteger
            | Self::XmlEqual
            | Self::LookupDescriptor(_)
            | Self::EmailAddress => PUBLIC | STATIC,
            Self::Validate(_)
            | Self::Invoke(_, _)
            | Self::Executable(
                executable::Query::Method
                | executable::Query::Constructor
                | executable::Query::Methods,
            )
            | Self::Find(finder::Query::Groups | finder::Query::Kinds) => PUBLIC | VARARGS,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut c: Code,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Abstract(_) => c.push(W::Unreachable),
            Self::ByDefault => c.push(W::StructNewDefault(l.builtin_instance(B(GenericBootstrapImpl)))),
            Self::Providers => locals = provider_list::emit(class, l, &mut c)?,
            Self::ConfigState(code) => locals = config_state::emit(class, code, l, &mut c)?,
            Self::NewConfiguration(generic) => {
                extractor::context::create(ConfigurationImpl, l, &mut c)?;
                if generic {
                    bootstrap::capture_resolver(l, &mut c)?;
                    locals.push(PAYLOAD);
                }
            }
            Self::Reachable => c.push(W::I32Const(1)),
            Self::Traversable => providers::default_service(class, DefaultTraversable, true, l, &mut c)?,
            Self::ByProvider | Self::Resolver | Self::CurrentResolver | Self::DefaultResolver
            | Self::Configure | Self::ProviderFactory | Self::ApplyMappings => locals = bootstrap::emit(self, class, l, &mut c)?,
            Self::BuildFactory => {
                locals = extractor::context::snapshot(class, true, l, &mut c)?;
                bootstrap::finish(class, l, &mut c)?;
            }
            Self::Bootstrap if l.classes.has_validation_xml() || l.classes.declares_service(B(Provider)) => {
                c.extend([
                    W::Call(static_call(
                        class,
                        B(Validation),
                        "byDefaultProvider",
                        "()Ljakarta/validation/bootstrap/GenericBootstrap;",
                        l,
                    )?),
                    W::Call(virtual_call_from(
                        class,
                        B(GenericBootstrap),
                        "configure",
                        "()Ljakarta/validation/Configuration;",
                        l,
                    )?),
                    W::Call(virtual_call_from(
                        class,
                        B(Configuration),
                        "buildValidatorFactory",
                        FACTORY,
                        l,
                    )?),
                ]);
            }
            Self::Bootstrap | Self::BaseBootstrap => {
                messages::Messages::bootstrap(class, l, &mut c, &mut locals)?
            }
            Self::ReadBootstrap => {
                if l.classes.validation_xml()?.is_none() {
                    throw(ERROR, l, &mut c);
                } else {
                    field(class, 0, 0, &mut c);
                }
            }
            Self::IgnoreXml => {
                let info = l.builtin_instance(B(BootstrapInfoImpl));
                field(class, 0, 0, &mut c);
                c.extend([
                    cast(info),
                    W::I32Const(1),
                    W::StructSet {
                        struct_type_index: info,
                        field_index: 0,
                    },
                    W::LocalGet(0),
                ]);
            }
            Self::Xml(query) => locals = xml::metadata(query, l, &mut c)?,
            Self::NewValidator => {
                field(l.builtin_instance(B(BuiltinFactory)), 0, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 1, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 3, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 2, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 4, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 5, 0, &mut c);
                c.push(W::LocalGet(0));
                field(l.builtin_instance(B(BuiltinFactory)), 8, 0, &mut c);
                field(l.builtin_instance(B(BuiltinFactory)), 10, 0, &mut c);
                c.push(W::StructNew(l.builtin_instance(B(Engine))));
            }
            Self::EndVisit => {
                locals.push(ValType::I32);
                visits::merge(l, &mut c)?;
            }
            Self::CacheValidator => locals = instances::access(l, &mut c)?,
            Self::CloseFactory => locals = instances::close(class, l, &mut c)?,
            Self::Noop => {}
            Self::Validate(mode) => entry(mode, l, &mut c)?,
            Self::InitViolation(explicit) => locals = violation::init(explicit, class, l, &mut c)?,
            Self::Disable => c.extend([
                W::LocalGet(0),
                cast(class),
                W::I32Const(1),
                W::StructSet {
                    struct_type_index: class,
                    field_index: 2,
                },
            ]),
            Self::Builder => {
                c.extend([W::LocalGet(0), W::LocalGet(1), W::I32Const(0)]);
                field(class, 3, 0, &mut c);
                c.push(W::StructNew(l.builtin_instance(B(MessageBuilder))));
            }
            Self::Step(step) => locals = builder::emit(step, class, l, &mut c)?,
            Self::AddMessage => {
                locals.push(PAYLOAD);
                custom::add(class, l, &mut c);
            }
            Self::SetProvider(slot) => c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                W::StructSet {
                    struct_type_index: class,
                    field_index: slot,
                },
                W::LocalGet(0),
            ]),
            Self::Subscript => {
                locals.push(ValType::I32);
                messages::subscript(class, l, &mut c)?;
            }
            Self::BundleIndex => {
                messages::Messages::bundle(None, l, &mut c, &mut locals)?;
            }
            Self::ViolationInterpolate => locals = messages::callback::violation(l, &mut c)?,
            Self::CustomInterpolate => locals = messages::callback::invoke(l, &mut c)?,
            Self::ForwardedInterpolate => locals = messages::callback::interpolate_forwarded(l, &mut c)?,
            Self::DefaultInterpolate(explicit) => {
                locals = messages::callback::delegate(explicit, l, &mut c)?
            }
            Self::FactoryInterpolator
            | Self::ContextClock
            | Self::FactoryTraversable
            | Self::FactoryClock
            | Self::FactoryNames
            | Self::FactoryValidators => {
                let (slot, default) = match self {
                    Self::FactoryInterpolator => (8, DefaultInterpolator),
                    Self::FactoryClock => (3, DefaultClock),
                    Self::FactoryTraversable => (10, DefaultTraversable),
                    Self::FactoryNames => (4, DefaultNames),
                    Self::FactoryValidators => (5, DefaultValidators),
                    _ => (4, DefaultClock),
                };
                field(class, slot, 0, &mut c);
                c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
                providers::default_service(class, default, false, l, &mut c)?;
                c.push(W::Else);
                field(class, slot, 0, &mut c);
                c.push(W::End);
            }
            Self::Provider(kind) => providers::default_service(class, kind, true, l, &mut c)?,
            Self::Names(ctor) => locals = providers::names(ctor, l, &mut c)?,
            Self::Instance => locals = providers::instance(l, &mut c)?,
            Self::Clock => c.push(W::Call(static_call(
                class,
                Builtin::by_name("java/time/Clock").unwrap(),
                "systemDefaultZone",
                "()Ljava/time/Clock;",
                l,
            )?)),
            Self::Equality(hash) => violation::equality(class, hash, l, &mut c)?,
            Self::GetDescriptor => {
                let slot = if l.classes.builtin(class) == Some(B(MessageContext)) {
                    1
                } else {
                    7
                };
                field(class, slot, 0, &mut c);
                c.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Result(PAYLOAD))]);
                field(class, slot, 0, &mut c);
                c.extend([
                    W::I32Const(-1),
                    W::I32Xor,
                ]);
                field(class, if slot == 1 { 2 } else { 9 }, 0, &mut c);
                c.extend([
                    W::Call(static_call(
                        class,
                        B(DescriptorImpl),
                        "unjwExecutableDescriptor",
                        custom::metadata::LOOKUP,
                        l,
                    )?),
                    W::Else,
                ]);
                field(class, slot, 0, &mut c);
                field(class, if slot == 1 { 2 } else { 9 }, 0, &mut c);
                c.extend([
                    W::Call(static_call(
                        class,
                        B(DescriptorImpl),
                        "unjwDescriptor",
                        custom::metadata::LOOKUP,
                        l,
                    )?),
                    W::End,
                ]);
            }
            Self::Find(query) => locals = finder::emit(query, class, l, &mut c)?,
            Self::Info(query) => locals = index::info::emit(query, class, l, &mut c)?,
            Self::DecimalLimit => locals = rules::decimal_limit(l, &mut c)?,
            Self::XmlArray => locals = xml_array::read(l, &mut c)?,
            Self::XmlArrayLiteral => locals = xml_array::render(l, &mut c)?,
            Self::XmlFlags => locals = rules::xml_flags(l, &mut c)?,
            Self::XmlPattern => locals = rules::xml_pattern(l, &mut c)?,
            Self::XmlText => locals = index::xml_text(l, &mut c)?,
            Self::XmlInteger => locals = index::xml_integer(l, &mut c)?,
            Self::XmlEqual => locals = xml_equal::xml_equal(l, &mut c)?,
            Self::LookupDescriptor(exec) => {
                locals = custom::metadata::emit(class, exec, l, &mut c)?
            }
            Self::Executable(query) => locals = executable::emit(query, class, l, &mut c)?,
            Self::ForExecutables => c.push(W::LocalGet(0)),
            Self::Intercept(0) => throw(ERROR, l, &mut c),
            Self::Intercept(mask) => locals = interception::invoke(mask, l, &mut c)?,
            Self::Invoke(ctor, result) => invocation::entry(ctor, result, l, &mut c)?,
            Self::Receive(mode) => extractor::receive(mode, class, l, &mut c)?,
            Self::UsingContext => extractor::context::create(FactoryContextImpl, l, &mut c)?,
            Self::AddExtractor => locals = extractor::context::add(class, l, &mut c)?,
            Self::ContextValidator => {
                locals = extractor::context::snapshot(class, false, l, &mut c)?
            }
            Self::CheckInvocation => locals = invocation::check(l, &mut c)?,
            Self::ExecutableValue(slot) => {
                locals.push(PAYLOAD);
                field(class, 8, 0, &mut c);
                c.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                ]);
                field(l.builtin_instance(B(Invocation)), slot, 1, &mut c);
                c.push(W::End);
            }
            Self::EmailAddress => locals = rules::email(l, &mut c)?,
            Self::Scan => locals = index::emit(l, &mut c)?,
            Self::Interpolate => messages::Messages::read(l)?.dynamic(l, &mut c)?,
            Self::Get(owner, n) => field(l.builtin_instance(B(owner)), n, 0, &mut c),
            Self::AppliesTo => {
                field(l.builtin_instance(B(DescriptorImpl)), 5, 0, &mut c);
                c.extend([
                    W::Call(concat::word("validationAppliesTo", l)),
                    W::Call(virtual_call(
                        J(C::Map),
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                ]);
            }
            Self::NodeField(n) => field(class, n, 0, &mut c),
            Self::Position(n) => {
                let path = l.builtin_instance(B(BeanPath));
                locals.push(PAYLOAD);
                // The parent stores the suffix printed after its name. Its
                // location is exposed through the following node's getters.
                field(class, 2, 0, &mut c);
                let result = if n == 0 { ValType::I32 } else { PAYLOAD };
                c.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(result)),
                    if n == 0 {
                        W::I32Const(0)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                    W::Else,
                ]);
                field(path, if n == 0 { 8 } else { n }, 1, &mut c);
                c.push(W::End);
            }
            Self::Display => cascade::display(class, l, &mut c)?,
            Self::Iterator => {
                locals = vec![PAYLOAD, PAYLOAD];
                cascade::iterator(class, l, &mut c)?;
            }
            Self::Kind => {
                let kind = Builtin::Annotation(annotation::Class::Jakarta(
                    annotation::jakarta::Class::ElementKind,
                ));
                let constant = l.object_constant(
                    kind,
                    match l.classes.builtin(class) {
                        Some(B(ElementSegment)) => "CONTAINER_ELEMENT",
                        Some(B(BeanSegment)) => "BEAN",
                        Some(B(MethodSegment)) => "METHOD",
                        Some(B(ConstructorSegment)) => "CONSTRUCTOR",
                        Some(B(ParameterSegment)) => "PARAMETER",
                        Some(B(ReturnValueSegment)) => "RETURN_VALUE",
                        Some(B(CrossParameterSegment)) => "CROSS_PARAMETER",
                        _ => "PROPERTY",
                    },
                );
                c.extend([
                    W::Call(l.initialize(constant.owner)),
                    W::GlobalGet(constant.index),
                ]);
            }
            Self::Unwrap => {
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "isInstance",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::I32Eqz,
                    W::If(EMPTY),
                ]);
                throw(
                    if matches!(
                        l.classes.builtin(class),
                        Some(B(Segment
                            | ElementSegment
                            | BeanSegment
                            | MethodSegment
                            | ConstructorSegment
                            | ParameterSegment
                            | ReturnValueSegment
                            | CrossParameterSegment))
                    ) {
                        ILLEGAL
                    } else {
                        ERROR
                    },
                    l,
                    &mut c,
                );
                c.extend([W::End, W::LocalGet(0)]);
            }
        }
        c.push(W::End);
        Ok(Body::new(locals, c))
    }
}

fn entry<R: Read + Seek>(mode: ClassQuery, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let owner = l.builtin_instance(B(Engine));
    let group = match mode {
        ClassQuery::Bean => 2,
        ClassQuery::Property => 3,
        ClassQuery::Value => 4,
    };
    nonnull_with(1, ILLEGAL, l, c);
    nonnull_with(group, ILLEGAL, l, c);
    if group != 2 {
        nonnull_with(2, ILLEGAL, l, c);
    }
    c.push(W::LocalGet(0));
    if group == 4 {
        c.extend([W::RefNull(NULL_REF), W::LocalGet(1)]);
    } else {
        c.extend([
            W::LocalGet(1),
            W::LocalGet(1),
            W::Call(virtual_call(Builtin::Object, "getClass", CLASS, l)?),
        ]);
    }
    c.push(if group == 2 {
        W::RefNull(NULL_REF)
    } else {
        W::LocalGet(2)
    });
    c.push(if group == 4 {
        W::LocalGet(3)
    } else {
        W::RefNull(NULL_REF)
    });
    c.extend([
        W::LocalGet(group),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::Call(virtual_call_from(owner, B(Engine), "unjwCheck", SCAN, l)?),
    ]);
    Ok(())
}
