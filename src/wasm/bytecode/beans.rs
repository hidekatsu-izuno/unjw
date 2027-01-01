//! JavaBeans descriptors for reflection over guest classes.

mod applet;
mod change_support;
mod editor;
mod manager;
mod events;
mod handler;
mod factory;
mod feature;
mod info;
mod lookup;
pub(super) use lookup::find_in_methods;
mod property;
mod persistence;
mod statement;
pub(super) use statement::{find_action, find_static_member};
mod xml_reader;
mod xml_writer;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{HeapType, Instruction as W, ValType};

use crate::java::classfile::{
    ABSTRACT, INTERFACE, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC, SYNCHRONIZED, TRANSIENT,
};

use super::{
    Body,
    classes::OBJECT,
    documents::virtual_call,
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};

const GET_CLASS: &str = "()Ljava/lang/Class;";
const GET_METHOD: &str = "()Ljava/lang/reflect/Method;";
const GET_STRING: &str = "()Ljava/lang/String;";
const SET_STRING: &str = "(Ljava/lang/String;)V";
const GET_OBJECT: &str = "()Ljava/lang/Object;";
const SET_OBJECT: &str = "(Ljava/lang/Object;)V";
const GET_ENUMERATION: &str = "()Ljava/util/Enumeration;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
const LOCALE: Builtin = Builtin::Collections(super::collections::Class::Locale);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    AppletInitializer,
    Applet,
    AccessibleApplet,
    AccessiblePanel,
    AccessibleAWTComponent,
    AccessibleAWTContainer,
    AccessibleAWTWindow,
    AccessibleAWTFrame,
    AccessibleAWTDialog,
    AccessibleWidget,
    AccessibleEditor,
    AccessibleButton,
    AccessibleCheck,
    AccessibleSlider,
    AccessibleList,
    AccessibleListItem,
    AccessibleChoice,
    AccessibleMenuBar,
    AccessibleMenuItem,
    AccessibleMenuCheck,
    AppletContext,
    AppletStub,
    Panel,
    Encoder,
    XMLEncoder,
    XMLDecoder,
    XmlHandler,
    XmlElement,
    PersistenceDelegate,
    DefaultPersistenceDelegate,
    DefaultExceptionListener,
    EventHandler,
    Statement,
    Expression,
    ExceptionListener,
    PropertyEditorManager,
    ScalarEditor,
    EnumEditor,
    PropertyEditor,
    PropertyEditorSupport,
    BeanDescriptor,
    FeatureDescriptor,
    PropertyDescriptor,
    IndexedPropertyDescriptor,
    IntrospectionException,
    Introspector,
    BeanInfo,
    SimpleBeanInfo,
    MethodDescriptor,
    ParameterDescriptor,
    EventSetDescriptor,
    GenericBeanInfo,
    EventListener,
    EventListenerProxy,
    EventObject,
    PropertyChangeEvent,
    IndexedPropertyChangeEvent,
    PropertyChangeListener,
    PropertyChangeListenerProxy,
    VetoableChangeListenerProxy,
    Customizer,
    Beans,
    PropertyChangeSupport,
    PropertyVetoException,
}

use Class::*;

impl Class {
    pub const ALL: &[Self] = &[
        AppletInitializer,
        Applet,
        AccessibleApplet,
        AccessiblePanel,
        AccessibleAWTComponent,
        AccessibleAWTContainer,
        AccessibleAWTWindow,
        AccessibleAWTFrame,
        AccessibleAWTDialog,
        AccessibleWidget,
        AccessibleEditor,
        AccessibleButton,
        AccessibleCheck,
        AccessibleSlider,
        AccessibleList,
        AccessibleListItem,
        AccessibleChoice,
        AccessibleMenuBar,
        AccessibleMenuItem,
        AccessibleMenuCheck,
        AppletContext,
        AppletStub,
        Panel,
        Encoder,
        XMLEncoder,
        XMLDecoder,
        XmlHandler,
        XmlElement,
        PersistenceDelegate,
        DefaultPersistenceDelegate,
        DefaultExceptionListener,
        EventHandler,
        Statement,
        Expression,
        ExceptionListener,
        PropertyEditorManager,
        ScalarEditor,
        EnumEditor,
        PropertyEditor,
        PropertyEditorSupport,
        BeanDescriptor,
        FeatureDescriptor,
        PropertyDescriptor,
        IndexedPropertyDescriptor,
        IntrospectionException,
        Introspector,
        BeanInfo,
        SimpleBeanInfo,
        MethodDescriptor,
        ParameterDescriptor,
        EventSetDescriptor,
        GenericBeanInfo,
        EventListener,
        EventListenerProxy,
        EventObject,
        PropertyChangeEvent,
        IndexedPropertyChangeEvent,
        PropertyChangeListener,
        PropertyChangeListenerProxy,
        VetoableChangeListenerProxy,
        Customizer,
        Beans,
        PropertyChangeSupport,
        PropertyVetoException,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AppletInitializer => "java/beans/AppletInitializer",
            Applet => "java/applet/Applet",
            AccessibleApplet => "java/applet/Applet$AccessibleApplet",
            AccessiblePanel => "java/awt/Panel$AccessibleAWTPanel",
            AccessibleAWTComponent => "java/awt/Component$AccessibleAWTComponent",
            AccessibleAWTContainer => "java/awt/Container$AccessibleAWTContainer",
            AccessibleAWTWindow => "java/awt/Window$AccessibleAWTWindow",
            AccessibleAWTFrame => "java/awt/Frame$AccessibleAWTFrame",
            AccessibleAWTDialog => "java/awt/Dialog$AccessibleAWTDialog",
            AccessibleWidget => "unjw/internal/AccessibleWidget",
            AccessibleEditor => "unjw/internal/AccessibleEditor",
            AccessibleButton => "unjw/internal/AccessibleButton",
            AccessibleCheck => "unjw/internal/AccessibleCheck",
            AccessibleSlider => "unjw/internal/AccessibleSlider",
            AccessibleList => "unjw/internal/AccessibleList",
            AccessibleListItem => "unjw/internal/AccessibleListItem",
            AccessibleChoice => "unjw/internal/AccessibleChoice",
            AccessibleMenuBar => "unjw/internal/AccessibleMenuBar",
            AccessibleMenuItem => "unjw/internal/AccessibleMenuItem",
            AccessibleMenuCheck => "unjw/internal/AccessibleMenuCheck",


            AppletContext => "java/applet/AppletContext",
            AppletStub => "java/applet/AppletStub",
            Panel => "java/awt/Panel",
            Encoder => "java/beans/Encoder",
            XMLEncoder => "java/beans/XMLEncoder",
            XMLDecoder => "java/beans/XMLDecoder",
            XmlHandler => "unjw/internal/BeanXmlHandler",
            XmlElement => "unjw/internal/BeanXmlElement",
            PersistenceDelegate => "java/beans/PersistenceDelegate",
            DefaultPersistenceDelegate => "java/beans/DefaultPersistenceDelegate",
            DefaultExceptionListener => "unjw/internal/BeansExceptionListener",
            EventHandler => "java/beans/EventHandler",
            Statement => "java/beans/Statement",
            Expression => "java/beans/Expression",
            ExceptionListener => "java/beans/ExceptionListener",
            PropertyEditorManager => "java/beans/PropertyEditorManager",
            ScalarEditor => "unjw/internal/ScalarEditor",
            EnumEditor => "unjw/internal/EnumEditor",
            PropertyEditor => "java/beans/PropertyEditor",
            PropertyEditorSupport => "java/beans/PropertyEditorSupport",
            BeanDescriptor => "java/beans/BeanDescriptor",
            FeatureDescriptor => "java/beans/FeatureDescriptor",
            PropertyDescriptor => "java/beans/PropertyDescriptor",
            IndexedPropertyDescriptor => "java/beans/IndexedPropertyDescriptor",
            IntrospectionException => "java/beans/IntrospectionException",
            Introspector => "java/beans/Introspector",
            SimpleBeanInfo => "java/beans/SimpleBeanInfo",
            MethodDescriptor => "java/beans/MethodDescriptor",
            ParameterDescriptor => "java/beans/ParameterDescriptor",
            EventSetDescriptor => "java/beans/EventSetDescriptor",
            BeanInfo => "java/beans/BeanInfo",
            GenericBeanInfo => "java/beans/GenericBeanInfo",
            EventListener => "java/util/EventListener",
            EventListenerProxy => "java/util/EventListenerProxy",
            EventObject => "java/util/EventObject",
            PropertyChangeEvent => "java/beans/PropertyChangeEvent",
            IndexedPropertyChangeEvent => "java/beans/IndexedPropertyChangeEvent",
            PropertyChangeListener => "java/beans/PropertyChangeListener",
            PropertyChangeListenerProxy => "java/beans/PropertyChangeListenerProxy",
            VetoableChangeListenerProxy => "java/beans/VetoableChangeListenerProxy",
            Beans => "java/beans/Beans",
            Customizer => "java/beans/Customizer",
            PropertyChangeSupport => "java/beans/PropertyChangeSupport",
            PropertyVetoException => "java/beans/PropertyVetoException",
        }
    }

    pub fn access(self) -> u16 {
        match self {
            DefaultExceptionListener | XmlHandler | XmlElement => 0,
            AccessibleAWTComponent | AccessibleAWTContainer | PersistenceDelegate => PUBLIC | ABSTRACT,
            AppletInitializer | AppletContext | AppletStub | ExceptionListener => PUBLIC | ABSTRACT | INTERFACE,
            Customizer | PropertyEditor | BeanInfo | EventListener | PropertyChangeListener => {
                PUBLIC | ABSTRACT | INTERFACE
            }
            EventListenerProxy => PUBLIC | ABSTRACT,
            GenericBeanInfo => 0,
            _ => PUBLIC,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Applet => Builtin::Beans(Panel),
            AccessibleApplet => Builtin::Beans(AccessiblePanel),
            AccessibleEditor | AccessibleButton | AccessibleCheck | AccessibleSlider | AccessibleList | AccessibleListItem | AccessibleChoice | AccessibleMenuBar => Builtin::Beans(AccessibleWidget),
            AccessibleMenuItem => Builtin::Beans(AccessibleMenuBar),
            AccessibleMenuCheck => Builtin::Beans(AccessibleMenuItem),
            AccessibleAWTContainer => Builtin::Beans(AccessibleAWTComponent),
            AccessibleAWTWindow => Builtin::Beans(AccessibleAWTContainer),
            AccessibleAWTFrame | AccessibleAWTDialog => Builtin::Beans(AccessibleAWTWindow),
            AccessibleAWTComponent | AccessiblePanel | AccessibleWidget => Builtin::Accessibility(super::accessibility::Class::AccessibleContext),
            Panel => Builtin::Desktop(super::desktop::Class::Container),
            XMLEncoder => Builtin::Beans(Encoder),
            XmlHandler => Builtin::Document(super::documents::Class::SaxDefaultHandler),
            ScalarEditor => Builtin::Beans(PropertyEditorSupport),
            DefaultPersistenceDelegate => Builtin::Beans(PersistenceDelegate),
            Expression => Builtin::Beans(Statement),
            BeanDescriptor | PropertyDescriptor | MethodDescriptor | ParameterDescriptor
            | EventSetDescriptor => Builtin::Beans(FeatureDescriptor),
            IndexedPropertyDescriptor => Builtin::Beans(PropertyDescriptor),
            GenericBeanInfo => Builtin::Beans(SimpleBeanInfo),
            PropertyChangeEvent => Builtin::Beans(EventObject),
            IndexedPropertyChangeEvent => Builtin::Beans(PropertyChangeEvent),
            PropertyChangeListenerProxy | VetoableChangeListenerProxy => Builtin::Beans(EventListenerProxy),
            IntrospectionException | PropertyVetoException => Builtin::Exception,
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            XMLDecoder | XMLEncoder => &[Builtin::AutoCloseable],
            AccessibleEditor => &[Builtin::Accessibility(super::accessibility::Class::AccessibleText)],
            AccessibleButton | AccessibleChoice => &[Builtin::Accessibility(super::accessibility::Class::AccessibleAction)],
            AccessibleCheck | AccessibleMenuItem => &[Builtin::Accessibility(super::accessibility::Class::AccessibleAction), Builtin::Accessibility(super::accessibility::Class::AccessibleValue)],
            AccessibleSlider => &[Builtin::Accessibility(super::accessibility::Class::AccessibleValue)],
            AccessibleList | AccessibleMenuBar => &[Builtin::Accessibility(super::accessibility::Class::AccessibleSelection)],
            AccessibleListItem => &[Builtin::Accessibility(super::accessibility::Class::Accessible)],

            AccessibleAWTComponent | AccessiblePanel | AccessibleWidget => &[Builtin::Accessibility(super::accessibility::Class::AccessibleComponent)],
            Applet | Panel => &[Builtin::Accessibility(super::accessibility::Class::Accessible)],
            DefaultExceptionListener => &[Builtin::Beans(ExceptionListener)],
            PropertyEditorSupport | EnumEditor => &[Builtin::Beans(PropertyEditor)],
            EventObject | PropertyChangeSupport => &[Builtin::Serializable],
            EventHandler => &[super::proxy::HANDLER],
            EventListenerProxy => &[Builtin::Beans(EventListener)],
            PropertyChangeListener => &[Builtin::Beans(EventListener)],
            PropertyChangeListenerProxy => &[Builtin::Beans(PropertyChangeListener)],
            VetoableChangeListenerProxy => &[Builtin::BeanContext(super::beancontext::Class::VetoableChangeListener)],
            SimpleBeanInfo => &[Builtin::Beans(BeanInfo)],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Applet => &[PAYLOAD, ValType::I32],
            AccessibleAWTComponent | AccessibleWidget | AccessiblePanel => &[PAYLOAD; 2],
            AccessibleListItem => &[ValType::I32],
            Encoder => &[PAYLOAD; 4],
            XMLEncoder => xml_writer::FIELDS,
            XMLDecoder => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            XmlHandler => &[PAYLOAD; 6],
            XmlElement => xml_reader::ELEMENT_FIELDS,
            DefaultPersistenceDelegate => &[PAYLOAD],
            EventHandler => &[PAYLOAD; 4],
            Statement => &[PAYLOAD; 3],
            Expression => &[PAYLOAD, ValType::I32],
            ScalarEditor => &[ValType::I32],
            PropertyEditorSupport | EnumEditor => &[PAYLOAD; 3],
            FeatureDescriptor => feature::FIELDS,
            PropertyDescriptor => property::FIELDS,
            IndexedPropertyDescriptor => &[PAYLOAD; 3],
            EventObject => &[PAYLOAD],
            PropertyChangeEvent => &[PAYLOAD; 4],
            IndexedPropertyChangeEvent => &[ValType::I32],
            MethodDescriptor | BeanDescriptor => &[PAYLOAD; 2],
            GenericBeanInfo => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                ValType::I32, // default property after merging additional BeanInfo
                ValType::I32, // default event after merging additional BeanInfo
            ],
            EventSetDescriptor => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // explicit Method[]
                PAYLOAD, // explicit MethodDescriptor[]
                ValType::I32, // supplied by constructor, including explicit null
            ],
            PropertyVetoException | EventListenerProxy | PropertyChangeListenerProxy | VetoableChangeListenerProxy => &[PAYLOAD],
            PropertyChangeSupport => &[PAYLOAD; 2],
            _ => &[],
        }
    }

    pub fn instance_fields(self) -> &'static [(u32, u16, &'static str, &'static str)] {
        match self {
            EventObject => &[(
                events::SOURCE,
                PROTECTED | TRANSIENT,
                "source",
                "Ljava/lang/Object;",
            )],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    AppletOp(applet::Method),
    Factory(factory::Method),
    Persistence(persistence::Method),
    Writer(xml_writer::Method),
    Reader(xml_reader::Method),
    Handler(handler::Method),
    StatementOp(statement::Method),
    Manager(manager::Method),
    Editor(editor::Method),
    Feature(feature::Method),
    Property(property::Method),
    Event(events::Method),
    ChangeSupport(change_support::Method),
    Introspector(lookup::Method),
    Info(info::Method),
    IntrospectionException,
    Abstract,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ExceptionListener, "exceptionThrown", "(Ljava/lang/Exception;)V") => Self::Abstract,
        (IntrospectionException, "<init>", SET_STRING) => Self::IntrospectionException,
        (Customizer, "setObject", SET_OBJECT) => Self::Abstract,
        (Customizer, "addPropertyChangeListener" | "removePropertyChangeListener", "(Ljava/beans/PropertyChangeListener;)V") => Self::Abstract,
        (PropertyChangeListener, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V") => Self::Abstract,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| applet::Method::operation(class, name, descriptor).map(Self::AppletOp))
            .or_else(|| persistence::Method::operation(class, name, descriptor).map(Self::Persistence))
            .or_else(|| xml_writer::Method::operation(class, name, descriptor).map(Self::Writer))
            .or_else(|| xml_reader::Method::operation(class, name, descriptor).map(Self::Reader))
            .or_else(|| manager::Method::operation(class, name, descriptor).map(Self::Manager))
            .or_else(|| factory::Method::operation(class, name, descriptor).map(Self::Factory))
            .or_else(|| handler::Method::operation(class, name, descriptor).map(Self::Handler))
            .or_else(|| statement::Method::operation(class, name, descriptor).map(Self::StatementOp))
            .or_else(|| {
                editor::Method::operation(class, name, descriptor).map(|method| {
                    if class == PropertyEditor {
                        Self::Abstract
                    } else {
                        Self::Editor(method)
                    }
                })
            })
            .or_else(|| feature::Method::operation(class, name, descriptor).map(Self::Feature))
            .or_else(|| property::Method::operation(class, name, descriptor).map(Self::Property))
            .or_else(|| events::Method::operation(class, name, descriptor).map(Self::Event))
            .or_else(|| {
                change_support::Method::operation(class, name, descriptor).map(Self::ChangeSupport)
            })
            .or_else(|| lookup::Method::operation(class, name, descriptor).map(Self::Introspector))
            .or_else(|| info::Method::operation(class, name, descriptor).map(Self::Info))
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(applet::Method::operation_signatures(class))
            .chain(persistence::Method::operation_signatures(class))
            .chain(xml_writer::Method::operation_signatures(class))
            .chain(xml_reader::Method::operation_signatures(class))
            .chain(factory::Method::operation_signatures(class))
            .chain(handler::Method::operation_signatures(class))
            .chain(statement::Method::operation_signatures(class))
            .chain(manager::Method::operation_signatures(class))
            .chain(editor::Method::operation_signatures(class))
            .chain(feature::Method::operation_signatures(class))
            .chain(property::Method::operation_signatures(class))
            .chain(events::Method::operation_signatures(class))
            .chain(change_support::Method::operation_signatures(class))
            .chain(lookup::Method::operation_signatures(class))
            .chain(info::Method::operation_signatures(class))
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Feature(feature::Method::Table) | Self::Property(property::Method::Type | property::Method::IndexedType) => {
                PRIVATE
            }
            Self::AppletOp(method) => method.access(),
            Self::Persistence(method) => method.access(),
            Self::Writer(method) => method.access(),
            Self::Reader(method) => method.access(),
            Self::Handler(handler::Method::Create(_)) => PUBLIC | STATIC,
            Self::Handler(handler::Method::Getters | handler::Method::Find) => PRIVATE,
            Self::StatementOp(statement::Method::Invoke | statement::Method::Describe) => PRIVATE,
            Self::Manager(method) => method.access(),
            Self::Factory(factory::Method::Init) => PUBLIC,
            Self::Factory(_) => PUBLIC | STATIC,
            Self::Editor(editor::Method::Listener(_)) => PUBLIC | SYNCHRONIZED,
            Self::Property(method) if method.synchronized() => PUBLIC | SYNCHRONIZED,
            Self::Introspector(lookup::Method::Find) => STATIC,
            Self::Introspector(lookup::Method::Decapitalize) => PUBLIC | STATIC,
            Self::Info(info::Method::Discover { .. } | info::Method::Flush(_)) => PUBLIC | STATIC,
            Self::Abstract | Self::Info(info::Method::Abstract) => PUBLIC | ABSTRACT,
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::AppletOp(method) => method.emit(class, linker, &mut code)?,
            Self::Persistence(method) => method.emit(class, linker, &mut code)?,
            Self::Writer(method) => method.emit(class, linker, &mut code)?,
            Self::Reader(method) => method.emit(class, linker, &mut code)?,
            Self::Handler(method) => method.emit(class, linker, &mut code)?,
            Self::StatementOp(method) => method.emit(class, linker, &mut code)?,
            Self::Factory(method) => method.emit(class, linker, &mut code)?,
            Self::Manager(method) => method.emit(class, linker, &mut code)?,
            Self::Editor(method) => method.emit(class, linker, &mut code)?,
            Self::Feature(method) => method.emit(class, linker, &mut code)?,
            Self::Property(method) => method.emit(class, linker, &mut code)?,
            Self::Event(method) => method.emit(class, linker, &mut code)?,
            Self::ChangeSupport(method) => method.emit(class, linker, &mut code)?,
            Self::Introspector(method) => method.emit(linker, &mut code)?,
            Self::Info(method) => method.emit(class, linker, &mut code)?,
            Self::IntrospectionException => {
                let parent = linker.classes.load_builtin(Builtin::Exception);
                let ctor = linker
                    .construct(
                        class,
                        &reference(Builtin::Exception, "<init>", SET_STRING),
                        parent,
                        class,
                    )?
                    .expect("Exception message constructor");
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(ctor)]);
                Vec::new()
            }
            Self::Abstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    if owner == AppletContext.name() && name == "setStream" { return Some(&["java/io/IOException"]); }
    if owner == Applet.name() && name == "<init>" { return Some(&["java/awt/HeadlessException"]); }
    if owner == Beans.name() && name == "instantiate" { return Some(&["java/io/IOException","java/lang/ClassNotFoundException"]); }
    if matches!((owner, name, descriptor),
        ("java/beans/Statement" | "java/beans/Expression", "execute", "()V")
        | ("java/beans/Expression", "getValue", GET_OBJECT)) {
        return Some(&["java/lang/Exception"]);
    }
    ((owner == EventSetDescriptor.name() && name == "<init>"
        && Method::find(EventSetDescriptor, name, descriptor).is_some())
        || (owner == IndexedPropertyDescriptor.name()
        && matches!(name, "<init>" | "setIndexedReadMethod" | "setIndexedWriteMethod")
        && Method::find(IndexedPropertyDescriptor, name, descriptor).is_some())
        || (owner == PropertyDescriptor.name()
        && matches!(name, "<init>" | "setReadMethod" | "setWriteMethod")
        && Method::find(PropertyDescriptor, name, descriptor).is_some())
        || (owner == Introspector.name()
            && name == "getBeanInfo"
            && Method::find(Introspector, name, descriptor).is_some()))
    .then_some(&["java/beans/IntrospectionException"])
}

pub(super) fn signature(owner: &str, name: &str, descriptor: &str) -> Option<&'static str> {
    match (owner, name, descriptor) {
        ("java/beans/EventHandler", "create", handler::CREATE3) => Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Ljava/lang/Object;Ljava/lang/String;)TT;"),
        ("java/beans/EventHandler", "create", handler::CREATE4) => Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)TT;"),
        ("java/beans/EventHandler", "create", handler::CREATE5) => Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)TT;"),
        ("java/beans/PropertyEditorManager", "findEditor", _) => Some("(Ljava/lang/Class<*>;)Ljava/beans/PropertyEditor;"),
        ("java/beans/PropertyEditorManager", "registerEditor", _) => Some("(Ljava/lang/Class<*>;Ljava/lang/Class<*>;)V"),
        ("java/beans/Encoder", "getPersistenceDelegate", _) => {
            Some("(Ljava/lang/Class<*>;)Ljava/beans/PersistenceDelegate;")
        }
        ("java/beans/Encoder", "setPersistenceDelegate", _) => {
            Some("(Ljava/lang/Class<*>;Ljava/beans/PersistenceDelegate;)V")
        }
        ("java/beans/PersistenceDelegate" | "java/beans/DefaultPersistenceDelegate", "initialize", _) => {
            Some("(Ljava/lang/Class<*>;Ljava/lang/Object;Ljava/lang/Object;Ljava/beans/Encoder;)V")
        }
        ("java/beans/BeanDescriptor", "<init>", info::BEAN_INIT) => Some("(Ljava/lang/Class<*>;)V"),
        ("java/beans/BeanDescriptor", "<init>", info::CUSTOM_INIT) => {
            Some("(Ljava/lang/Class<*>;Ljava/lang/Class<*>;)V")
        }
        ("java/beans/BeanDescriptor", "getBeanClass" | "getCustomizerClass", GET_CLASS) => {
            Some("()Ljava/lang/Class<*>;")
        }
        ("java/beans/FeatureDescriptor", "attributeNames", GET_ENUMERATION) => {
            Some("()Ljava/util/Enumeration<Ljava/lang/String;>;")
        }
        ("java/beans/Introspector", "getBeanInfo", info::DISCOVER) => {
            Some("(Ljava/lang/Class<*>;)Ljava/beans/BeanInfo;")
        }
        ("java/beans/Introspector", "getBeanInfo", info::DISCOVER_STOP) => {
            Some("(Ljava/lang/Class<*>;Ljava/lang/Class<*>;)Ljava/beans/BeanInfo;")
        }
        ("java/beans/Introspector", "getBeanInfo", info::DISCOVER_FLAGS) => {
            Some("(Ljava/lang/Class<*>;I)Ljava/beans/BeanInfo;")
        }
        ("java/beans/Introspector", "getBeanInfo", info::DISCOVER_STOP_FLAGS) => {
            Some("(Ljava/lang/Class<*>;Ljava/lang/Class<*>;I)Ljava/beans/BeanInfo;")
        }
        ("java/beans/Introspector", "flushFromCaches", "(Ljava/lang/Class;)V") => {
            Some("(Ljava/lang/Class<*>;)V")
        }
        (
            "java/beans/PropertyDescriptor",
            "getPropertyType" | "getPropertyEditorClass",
            GET_CLASS,
        ) => Some("()Ljava/lang/Class<*>;"),
        ("java/beans/PropertyDescriptor", "setPropertyEditorClass", "(Ljava/lang/Class;)V") => {
            Some("(Ljava/lang/Class<*>;)V")
        }
        ("java/beans/IndexedPropertyDescriptor", "getIndexedPropertyType", GET_CLASS) => Some("()Ljava/lang/Class<*>;"),
        ("java/beans/IndexedPropertyDescriptor", "<init>", property::INDEXED_NAMED) => {
            Some("(Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")
        }
        ("java/beans/PropertyDescriptor" | "java/beans/IndexedPropertyDescriptor", "<init>", property::DEFAULT_CTOR) => {
            Some("(Ljava/lang/String;Ljava/lang/Class<*>;)V")
        }
        ("java/beans/PropertyDescriptor", "<init>", property::NAMED_CTOR) => {
            Some("(Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/String;)V")
        }
        _ => None,
    }
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn get(class: u32, field: u32, object: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(object),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: field,
        },
    ]
}

fn set(class: u32, field: u32, value: W<'static>) -> [W<'static>; 4] {
    [
        W::LocalGet(0),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: field,
        },
    ]
}

fn reference(owner: Builtin, name: &str, descriptor: &str) -> MethodRef {
    MethodRef {
        class: owner.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    }
}

pub(super) fn accessibility_constructor<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let class = linker.classes.load_builtin(owner);
    let receiver = if linker.classes.is_subclass(caller, class) { caller } else { class };
    linker.construct(caller, &reference(owner, "<init>", descriptor), class, receiver)?
        .ok_or_else(|| anyhow::anyhow!("missing constructor for {}", owner.name()))
}

fn context_or_system_loader<R: Read + Seek>(
    base: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::Call(call(
            base,
            Builtin::Thread,
            "currentThread",
            "()Ljava/lang/Thread;",
            l,
        )?),
        W::Call(virtual_call(
            Builtin::Thread,
            "getContextClassLoader",
            "()Ljava/lang/ClassLoader;",
            l,
        )?),
        W::LocalTee(slot),
        W::RefIsNull,
        W::If(wasm_encoder::BlockType::Empty),
        W::Call(call(
            base,
            Builtin::ClassLoader,
            "getSystemClassLoader",
            "()Ljava/lang/ClassLoader;",
            l,
        )?),
        W::LocalSet(slot),
        W::End,
    ]);
    Ok(())
}

fn call<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        caller,
        &reference(owner, name, descriptor),
        owner.is_interface(),
    )
}

fn throw<R: Read + Seek>(message: W<'static>, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    super::exceptions::throw_new_with_message(
        linker.exception(Builtin::Beans(IntrospectionException)),
        message,
        code,
    );
}
