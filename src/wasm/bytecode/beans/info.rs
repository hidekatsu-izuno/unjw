//! Discovery of ordinary bean properties from the guest class's public methods.

mod additional;
mod annotations;
mod event_sets;
mod explicit;
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive, collections, concat::word, documents::nonnull, link::NULL_REF,
    threads::group::BEAN_INFO_CACHE,
};
use event_sets::{EXPLICIT, EXPLICIT_GET, NAMED, NAMED_GET, SHORT, WITH_DESCRIPTORS};
use wasm_encoder::BlockType;

pub(super) fn append_method_text<R: Read + Seek>(
    builder: &crate::wasm::bytecode::builder::TextBuilder,
    stringify: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker
        .classes
        .load_builtin(Builtin::Beans(MethodDescriptor));
    let array = linker.classes.load("[Ljava/beans/ParameterDescriptor;")?;
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    feature::append_field(
        builder,
        class,
        "; method=",
        METHOD_REF,
        2,
        stringify,
        linker,
        code,
    );
    code.extend(get(class, PARAMETER_DESCRIPTORS, 0));
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // The JDK trims the last two characters even for an empty array,
    // which removes the opening "={" in that case.
    builder.append([W::Call(word("; parameterDescriptors", linker))], code);
    code.extend([
        W::I32Const(0),
        W::LocalSet(5),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(5),
        W::LocalGet(2),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
    builder.append(
        [
            W::LocalGet(5),
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(word(", ", linker)),
            W::Else,
            W::Call(word("={", linker)),
            W::End,
        ],
        code,
    );
    builder.append(
        [
            W::LocalGet(2),
            cast(array),
            W::LocalGet(5),
            W::ArrayGet(array),
            W::Call(stringify),
        ],
        code,
    );
    code.extend([
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(5),
        W::Br(0),
        W::End,
        W::End,
    ]);
    builder.append([W::Call(word("}", linker))], code);
    code.extend([W::End, W::End]);
    Ok(())
}

pub(super) fn append_event_text<R: Read + Seek>(
    builder: &crate::wasm::bytecode::builder::TextBuilder,
    stringify: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker
        .classes
        .load_builtin(Builtin::Beans(EventSetDescriptor));
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    for (label, field) in [
        ("; unicast", event_sets::UNICAST),
        ("; inDefaultEventSet", event_sets::DEFAULT),
    ] {
        code.extend(get(class, field, 0));
        code.push(W::If(BlockType::Empty));
        builder.append([W::Call(word(label, linker))], code);
        code.push(W::End);
    }
    for (label, field) in [
        ("; listenerType=", event_sets::LISTENER),
        ("; getListenerMethod=", event_sets::GET),
        ("; addListenerMethod=", event_sets::ADD),
        ("; removeListenerMethod=", event_sets::REMOVE),
    ] {
        feature::append_field(builder, class, label, field, 2, stringify, linker, code);
    }
    code.push(W::End);
}

pub(super) const BEAN_INIT: &str = "(Ljava/lang/Class;)V";
pub(super) const CUSTOM_INIT: &str = "(Ljava/lang/Class;Ljava/lang/Class;)V";
pub(super) const BEAN_CLASS: u32 = feature::FIELDS.len() as u32;
pub(super) const CUSTOMIZER: u32 = BEAN_CLASS + 1;
const METHOD_REF: u32 = feature::FIELDS.len() as u32;
const PARAMETER_DESCRIPTORS: u32 = METHOD_REF + 1;
const INTROSPECTOR: Builtin = Builtin::Beans(Introspector);
const PROPERTY: Builtin = Builtin::Beans(PropertyDescriptor);
const TREE_MAP: Builtin = Builtin::Collections(collections::Class::TreeMap);
const WEAK_MAP: Builtin = Builtin::Collections(collections::Class::WeakHashMap);
const ENTRY: Builtin = Builtin::Collections(collections::Class::MapEntry);
const SET: Builtin = Builtin::Collections(collections::Class::Set);
const LIST: Builtin = Builtin::Collections(collections::Class::ArrayList);
const ITERATOR: Builtin = Builtin::Collections(collections::Class::Iterator);
const MAP_GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const MAP_PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const PARAMETERS: &str = "()[Ljava/lang/Class;";
const ASSIGNABLE: &str = "(Ljava/lang/Class;)Z";
const METHODS: &str = "()[Ljava/lang/reflect/Method;";
const STARTS: &str = "(Ljava/lang/String;)Z";
const DESCRIPTORS: &str = "()[Ljava/beans/PropertyDescriptor;";
pub(super) const DISCOVER: &str = "(Ljava/lang/Class;)Ljava/beans/BeanInfo;";
pub(super) const DISCOVER_STOP: &str = "(Ljava/lang/Class;Ljava/lang/Class;)Ljava/beans/BeanInfo;";
pub(super) const DISCOVER_FLAGS: &str = "(Ljava/lang/Class;I)Ljava/beans/BeanInfo;";
pub(super) const DISCOVER_STOP_FLAGS: &str =
    "(Ljava/lang/Class;Ljava/lang/Class;I)Ljava/beans/BeanInfo;";

const STOP: u32 = 1;
const FLAGS: u32 = 2;
const GROUPS: u32 = 3;
const ENTRIES: u32 = 4;
const RESULT: u32 = 5;
const POSITION: u32 = 6;
const KEY: u32 = 7;
const CANDIDATES: u32 = 8;
const COUNT: u32 = 9;
const INDEX: u32 = 10;
const METHOD: u32 = 11;
const NAME: u32 = 12;
const ARITY: u32 = 13;
const READER: u32 = 14;
const READ_TYPE: u32 = 15;
const BOOLEAN_READER: u32 = 16;
const WRITER: u32 = 17;
const WRITE_TYPE: u32 = 18;
const TYPE: u32 = 19;
const DESCRIPTOR: u32 = 20;
const BOUND: u32 = 21;
const PREFIX: u32 = 22;
const SCRATCH: u32 = 23;
const THREAD_GROUP: u32 = 24;
const CACHE: u32 = 25;
const INFO: u32 = 26;
const CLASS_CURSOR: u32 = 27;
const INTERFACES: u32 = 28;
const INTERFACE_INDEX: u32 = 29;
const INHERITED: u32 = 30;
const EXPLICIT_PROPERTIES: u32 = 31;
const BASE: u32 = 32;
const DEFAULT_SOURCE: u32 = 33;
const DEFAULT_ITEMS: u32 = 34;
const INDEXED_READER: u32 = 35;
const INDEXED_WRITER: u32 = 36;
const ELEMENT_TYPE: u32 = 37;
const ADD_OWNER: u32 = 38;
const REMOVE_OWNER: u32 = 39;
const USE_ALL_BEANINFO: i32 = 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Discover { stop: bool, flags: bool },
    Flush(bool),
    BeanInit(bool),
    BeanField(u32),
    Descriptor,
    Properties,
    Abstract,
    Empty,
    DefaultIndex,
    AnnotatedIndex(bool),
    Methods,
    LoadImage,
    Events,
    Listeners(bool),
    EventInit(&'static str),
    SetFlag(u32),
    NoDescriptor,
    MethodInit(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Introspector, "getBeanInfo", DISCOVER | DISCOVER_STOP | DISCOVER_FLAGS | DISCOVER_STOP_FLAGS) => {
            Self::Discover {
                stop: matches!(descriptor, DISCOVER_STOP | DISCOVER_STOP_FLAGS),
                flags: matches!(descriptor, DISCOVER_FLAGS | DISCOVER_STOP_FLAGS),
            }
        },
        (Introspector, "flushCaches", "()V") => Self::Flush(false),
        (Introspector, "flushFromCaches", "(Ljava/lang/Class;)V") => Self::Flush(true),
        (BeanDescriptor,"<init>",BEAN_INIT | CUSTOM_INIT)=> Self::BeanInit(descriptor==CUSTOM_INIT),
        (BeanDescriptor,"getBeanClass",GET_CLASS)=>Self::BeanField(BEAN_CLASS),
        (BeanDescriptor,"getCustomizerClass",GET_CLASS)=>Self::BeanField(CUSTOMIZER),
        (SimpleBeanInfo | ParameterDescriptor,"<init>","()V")=>Self::Empty,
        (MethodDescriptor,"<init>","(Ljava/lang/reflect/Method;)V")=>Self::MethodInit(false),
        (MethodDescriptor,"<init>","(Ljava/lang/reflect/Method;[Ljava/beans/ParameterDescriptor;)V")=>Self::MethodInit(true),
        (MethodDescriptor,"getMethod",GET_METHOD)=>Self::BeanField(METHOD_REF),
        (MethodDescriptor,"getParameterDescriptors","()[Ljava/beans/ParameterDescriptor;")=>Self::BeanField(PARAMETER_DESCRIPTORS),
        (SimpleBeanInfo,"getBeanDescriptor","()Ljava/beans/BeanDescriptor;")=>Self::NoDescriptor,
        (SimpleBeanInfo,"getPropertyDescriptors","()[Ljava/beans/PropertyDescriptor;")=>Self::NoDescriptor,
        (BeanInfo,"getMethodDescriptors","()[Ljava/beans/MethodDescriptor;")=>Self::Abstract,
        (SimpleBeanInfo,"getMethodDescriptors","()[Ljava/beans/MethodDescriptor;")=>Self::NoDescriptor,
        (GenericBeanInfo,"getMethodDescriptors","()[Ljava/beans/MethodDescriptor;")=>Self::Methods,
        (GenericBeanInfo,"getEventSetDescriptors","()[Ljava/beans/EventSetDescriptor;")=>Self::Events,
        (EventSetDescriptor,"<init>",SHORT)=>Self::EventInit(SHORT),
        (EventSetDescriptor,"<init>",NAMED)=>Self::EventInit(NAMED),
        (EventSetDescriptor,"<init>",NAMED_GET)=>Self::EventInit(NAMED_GET),
        (EventSetDescriptor,"<init>",EXPLICIT)=>Self::EventInit(EXPLICIT),
        (EventSetDescriptor,"<init>",EXPLICIT_GET)=>Self::EventInit(EXPLICIT_GET),
        (EventSetDescriptor,"<init>",WITH_DESCRIPTORS)=>Self::EventInit(WITH_DESCRIPTORS),
        (EventSetDescriptor,"getListenerType",GET_CLASS)=>Self::BeanField(event_sets::LISTENER),
        (EventSetDescriptor,"getAddListenerMethod",GET_METHOD)=>Self::BeanField(event_sets::ADD),
        (EventSetDescriptor,"getRemoveListenerMethod",GET_METHOD)=>Self::BeanField(event_sets::REMOVE),
        (EventSetDescriptor,"getGetListenerMethod",GET_METHOD)=>Self::BeanField(event_sets::GET),
        (EventSetDescriptor,"getListenerMethods",METHODS)=>Self::Listeners(false),
        (EventSetDescriptor,"getListenerMethodDescriptors","()[Ljava/beans/MethodDescriptor;")=>Self::Listeners(true),
        (EventSetDescriptor,"isUnicast","()Z")=>Self::BeanField(event_sets::UNICAST),
        (EventSetDescriptor,"setUnicast","(Z)V")=>Self::SetFlag(event_sets::UNICAST),
        (EventSetDescriptor,"isInDefaultEventSet","()Z")=>Self::BeanField(event_sets::DEFAULT),
        (EventSetDescriptor,"setInDefaultEventSet","(Z)V")=>Self::SetFlag(event_sets::DEFAULT),
        (BeanInfo,"getEventSetDescriptors","()[Ljava/beans/EventSetDescriptor;")=>Self::Abstract,
        (SimpleBeanInfo,"getEventSetDescriptors","()[Ljava/beans/EventSetDescriptor;")=>Self::NoDescriptor,
        (BeanInfo,"getAdditionalBeanInfo","()[Ljava/beans/BeanInfo;")=>Self::Abstract,
        (SimpleBeanInfo,"getAdditionalBeanInfo","()[Ljava/beans/BeanInfo;")=>Self::NoDescriptor,
        (BeanInfo,"getIcon","(I)Ljava/awt/Image;")=>Self::Abstract,
        (SimpleBeanInfo,"loadImage","(Ljava/lang/String;)Ljava/awt/Image;")=>Self::LoadImage,
        (SimpleBeanInfo,"getIcon","(I)Ljava/awt/Image;")=>Self::NoDescriptor,
        (BeanInfo,"getDefaultPropertyIndex","()I")=>Self::Abstract,
        (SimpleBeanInfo,"getDefaultPropertyIndex","()I")=>Self::DefaultIndex,
        (GenericBeanInfo,"getDefaultPropertyIndex","()I")=>Self::AnnotatedIndex(false),
        (GenericBeanInfo,"getDefaultEventIndex","()I")=>Self::AnnotatedIndex(true),
        (BeanInfo,"getDefaultEventIndex","()I")=>Self::Abstract,
        (SimpleBeanInfo,"getDefaultEventIndex","()I")=>Self::DefaultIndex,
        (BeanInfo,"getBeanDescriptor","()Ljava/beans/BeanDescriptor;")=>Self::Abstract,
        (GenericBeanInfo,"getBeanDescriptor","()Ljava/beans/BeanDescriptor;")=>Self::Descriptor,
        (BeanInfo, "getPropertyDescriptors", DESCRIPTORS) => Self::Abstract,
        (GenericBeanInfo, "getPropertyDescriptors", DESCRIPTORS) => Self::Properties,
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Discover {
                stop: true,
                flags: true,
            } => discover(class, linker, code),
            Self::Discover { stop, flags } => {
                let full = call(
                    class,
                    INTROSPECTOR,
                    "getBeanInfo",
                    DISCOVER_STOP_FLAGS,
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    if stop {
                        W::LocalGet(1)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                    if flags {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(USE_ALL_BEANINFO)
                    },
                    W::Call(full),
                ]);
                Ok(Vec::new())
            }
            Self::Events => event_sets::discover_events(class, linker, code),
            Self::EventInit(desc) => event_sets::init(class, desc, linker, code),
            Self::Listeners(descriptors) => event_sets::listeners(class, descriptors, linker, code),
            Self::SetFlag(field) => {
                code.extend(set(class, field, W::LocalGet(1)));
                Ok(Vec::new())
            }
            Self::LoadImage => {
                use crate::wasm::bytecode::{desktop, exceptions};
                // Resolve relative paths against the concrete BeanInfo subclass.
                exceptions::open_catch(code);
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        GET_CLASS,
                        linker,
                    )?),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getResource",
                        "(Ljava/lang/String;)Ljava/net/URL;",
                        linker,
                    )?),
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::Call(call(
                        class,
                        Builtin::Desktop(desktop::Class::ImageIo),
                        "read",
                        "(Ljava/net/URL;)Ljava/awt/image/BufferedImage;",
                        linker,
                    )?),
                    W::Return,
                ]);
                exceptions::close_catch(code);
                code.extend([
                    W::LocalTee(2),
                    W::RefTestNonNull(HeapType::Concrete(
                        linker.classes.load_builtin(Builtin::Exception),
                    )),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::Flush(one) => flush(one, linker, code),
            Self::BeanInit(custom) => {
                nonnull(1, linker, code);
                code.extend(set(class, BEAN_CLASS, W::LocalGet(1)));
                code.extend(set(
                    class,
                    CUSTOMIZER,
                    if custom {
                        W::LocalGet(2)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                ));
                let annotation_local = if custom { 3 } else { 2 };
                let locals = annotations::bean(annotation_local, linker, code)?;
                // Strip the package from the binary name, preserving nested class names.
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Class, "getName", GET_STRING, linker)?),
                    W::LocalSet(1),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(1),
                    W::I32Const(46),
                    W::Call(virtual_call(
                        Builtin::String,
                        "lastIndexOf",
                        "(I)I",
                        linker,
                    )?),
                    W::I32Const(1),
                    W::I32Add,
                    W::Call(virtual_call(
                        Builtin::String,
                        "substring",
                        "(I)Ljava/lang/String;",
                        linker,
                    )?),
                    W::Call(virtual_call(
                        Builtin::Beans(FeatureDescriptor),
                        "setName",
                        SET_STRING,
                        linker,
                    )?),
                ]);
                Ok(locals)
            }
            Self::BeanField(slot) => {
                code.extend(get(class, slot, 0));
                Ok(Vec::new())
            }
            Self::Descriptor => {
                code.extend(get(class, 1, 0));
                Ok(Vec::new())
            }
            Self::Properties => {
                code.extend(get(class, 0, 0));
                Ok(Vec::new())
            }
            Self::Empty => Ok(Vec::new()),
            Self::NoDescriptor => {
                code.push(W::RefNull(NULL_REF));
                Ok(Vec::new())
            }
            Self::Methods => discover_methods(class, linker, code),
            Self::AnnotatedIndex(event) => {
                let name = if event {
                    "getDefaultEventIndex"
                } else {
                    "getDefaultPropertyIndex"
                };
                additional::default_index(class, event, code);
                explicit::delegate(class, name, "()I", linker, code)?;
                annotations::default_index(class, event, linker, code)
            }
            Self::DefaultIndex => {
                code.push(W::I32Const(-1));
                Ok(Vec::new())
            }
            Self::MethodInit(parameters) => {
                nonnull(1, linker, code);
                code.extend(set(class, METHOD_REF, W::LocalGet(1)));
                code.extend(set(
                    class,
                    PARAMETER_DESCRIPTORS,
                    if parameters {
                        W::LocalGet(2)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                ));
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getName",
                        GET_STRING,
                        linker,
                    )?),
                    W::Call(virtual_call(
                        Builtin::Beans(FeatureDescriptor),
                        "setName",
                        SET_STRING,
                        linker,
                    )?),
                ]);
                Ok(Vec::new())
            }
            Self::Abstract => {
                code.push(W::Unreachable);
                Ok(Vec::new())
            }
        }
    }
}

fn discover<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(0, linker, code);
    validate_stop(linker, code)?;
    // Keep the outer key as the bean class, so flushFromCaches removes
    // all variants. The inner map separates stop classes (including null)
    // and each entry has one slot per documented introspection flag.
    const BY_STOP: Builtin = Builtin::Collections(collections::Class::HashMap);
    const VARIANTS: u32 = REMOVE_OWNER + 1;
    let slots = linker.classes.load("[Ljava/lang/Object;")?;
    let get_class = virtual_call(WEAK_MAP, "get", MAP_GET, linker)?;
    let get_stop = virtual_call(BY_STOP, "get", MAP_GET, linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(FLAGS),
        W::I32Const(USE_ALL_BEANINFO),
        W::I32Sub,
        W::I32Const(3),
        W::I32GeU,
        W::BrIf(0),
    ]);
    let group = current_group(linker, code)?;
    code.push(W::LocalSet(THREAD_GROUP));
    code.extend(get(group, BEAN_INFO_CACHE, THREAD_GROUP));
    code.extend([W::LocalTee(CACHE), W::RefIsNull, W::If(BlockType::Empty)]);
    construct(WEAK_MAP, CACHE, linker, code)?;
    code.extend([
        W::LocalGet(THREAD_GROUP),
        cast(group),
        W::LocalGet(CACHE),
        cache_field(group),
        W::End,
        W::LocalGet(CACHE),
        W::LocalGet(0),
        W::Call(get_class),
        W::LocalTee(SCRATCH),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    construct(BY_STOP, SCRATCH, linker, code)?;
    code.extend([
        W::LocalGet(CACHE),
        W::LocalGet(0),
        W::LocalGet(SCRATCH),
        W::Call(virtual_call(WEAK_MAP, "put", MAP_PUT, linker)?),
        W::Drop,
        W::End,
        W::LocalGet(SCRATCH),
        W::LocalGet(STOP),
        W::Call(get_stop),
        W::LocalTee(VARIANTS),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(SCRATCH),
        W::LocalGet(STOP),
        W::I32Const(4),
        W::ArrayNewDefault(slots),
        W::LocalTee(VARIANTS),
        W::Call(virtual_call(BY_STOP, "put", MAP_PUT, linker)?),
        W::Drop,
        W::Else,
        W::LocalGet(VARIANTS),
        cast(slots),
        W::LocalGet(FLAGS),
        W::ArrayGet(slots),
        W::LocalTee(INFO),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(INFO),
        W::Return,
        W::End,
        W::End,
        W::End,
    ]);
    let candidates = explicit::candidates(linker)?;
    let generic = linker.builtin_instance(Builtin::Beans(GenericBeanInfo));
    if !candidates.is_empty() {
        explicit::inherit(class, generic, linker, code)?;
    }
    collect(class, linker, code)?;
    bound(linker, code)?;

    let array = linker.classes.load("[Ljava/beans/PropertyDescriptor;")?;
    let size = virtual_call(TREE_MAP, "size", "()I", linker)?;
    let entry_set = virtual_call(TREE_MAP, "entrySet", "()Ljava/util/Set;", linker)?;
    let iterator = virtual_call(SET, "iterator", "()Ljava/util/Iterator;", linker)?;
    let more = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", GET_OBJECT, linker)?;
    let get_key = virtual_call(ENTRY, "getKey", GET_OBJECT, linker)?;
    let get_value = virtual_call(ENTRY, "getValue", GET_OBJECT, linker)?;
    let size_of_group = virtual_call(LIST, "size", "()I", linker)?;
    code.extend([
        W::LocalGet(GROUPS),
        W::Call(size),
        W::ArrayNewDefault(array),
        W::LocalSet(RESULT),
        W::LocalGet(GROUPS),
        W::Call(entry_set),
        W::Call(iterator),
        W::LocalSet(ENTRIES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ENTRIES),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ENTRIES),
        W::Call(next),
        W::LocalTee(SCRATCH),
        W::Call(get_key),
        W::LocalSet(KEY),
        W::LocalGet(SCRATCH),
        W::Call(get_value),
        W::LocalTee(CANDIDATES),
        W::Call(size_of_group),
        W::LocalSet(COUNT),
    ]);
    reader(true, linker, code)?;
    writer(true, linker, code)?;
    code.extend([
        W::LocalGet(READER),
        W::LocalSet(INDEXED_READER),
        W::LocalGet(WRITER),
        W::LocalSet(INDEXED_WRITER),
        W::LocalGet(READ_TYPE),
        W::LocalGet(WRITE_TYPE),
        W::LocalGet(READER),
        W::RefIsNull,
        W::I32Eqz,
        W::TypedSelect(PAYLOAD),
        W::LocalSet(ELEMENT_TYPE),
    ]);
    reader(false, linker, code)?;
    writer(false, linker, code)?;
    publish(linker, code)?;
    code.extend([
        W::LocalGet(RESULT),
        cast(array),
        W::LocalGet(POSITION),
        W::LocalGet(DESCRIPTOR),
        W::ArraySet(array),
        W::LocalGet(POSITION),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(POSITION),
        W::Br(0),
        W::End,
        W::End,
    ]);
    let bean = Builtin::Beans(BeanDescriptor);
    let ty = linker.builtin_instance(bean);
    let init = linker
        .construct(class, &reference(bean, "<init>", BEAN_INIT), ty, ty)?
        .expect("BeanDescriptor constructor");
    code.extend([
        W::StructNewDefault(ty),
        W::LocalTee(DESCRIPTOR),
        W::LocalGet(0),
        W::Call(init),
    ]);
    let providers = explicit::apply(class, candidates, linker, code)?;
    code.extend([
        W::LocalGet(RESULT),
        W::LocalGet(DESCRIPTOR),
        W::LocalGet(STOP),
    ]);
    if providers {
        let events = virtual_call(
            Builtin::Beans(BeanInfo),
            "getEventSetDescriptors",
            "()[Ljava/beans/EventSetDescriptor;",
            linker,
        )?;
        let methods = virtual_call(
            Builtin::Beans(BeanInfo),
            "getMethodDescriptors",
            explicit::METHOD_DESCS,
            linker,
        )?;
        let descriptors = |getter| [
            W::LocalGet(INFO),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(INFO),
            W::Call(getter),
            W::End,
        ];
        code.extend(descriptors(events));
        code.push(W::LocalGet(INFO));
        code.extend(descriptors(methods));
    } else {
        // With no provider, apply always leaves INFO null. Emitting even
        // unreachable interface calls pulls both lazy discovery paths into
        // applications that only read properties.
        code.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
    }
    code.extend([
        W::I32Const(additional::UNMERGED),
        W::I32Const(additional::UNMERGED),
        W::StructNew(generic),
        W::LocalSet(INFO),
    ]);
    if providers {
        additional::merge(generic, linker, code)?;
    }
    // Explicit BeanInfo discovery may have changed STOP while walking
    // ancestors. Store in the original bucket, only after discovery succeeds.
    code.extend([
        W::LocalGet(VARIANTS),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(VARIANTS),
        cast(slots),
        W::LocalGet(FLAGS),
        W::LocalGet(INFO),
        W::ArraySet(slots),
        W::End,
        W::LocalGet(INFO),
    ]);
    let mut locals = discovery_locals(GROUPS);
    locals.extend([PAYLOAD; (VARIANTS - INTERFACE_INDEX) as usize]);
    Ok(locals)
}

fn discovery_locals(first: u32) -> Vec<ValType> {
    (first..=INTERFACE_INDEX)
        .map(|local| match local {
            POSITION | COUNT | INDEX | ARITY | BOOLEAN_READER | BOUND | PREFIX
            | INTERFACE_INDEX => ValType::I32,
            _ => PAYLOAD,
        })
        .collect()
}

fn flush<R: Read + Seek>(
    one: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if one {
        nonnull(0, linker, code);
        let group = current_group(linker, code)?;
        code.extend([
            cast(group),
            W::StructGet {
                struct_type_index: group,
                field_index: BEAN_INFO_CACHE,
            },
            W::LocalTee(1),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::LocalGet(0),
            W::Call(virtual_call(WEAK_MAP, "remove", MAP_GET, linker)?),
            W::Drop,
            W::End,
        ]);
        Ok(vec![PAYLOAD])
    } else {
        let group = current_group(linker, code)?;
        code.extend([cast(group), W::RefNull(NULL_REF), cache_field(group)]);
        Ok(Vec::new())
    }
}

fn current_group<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<u32> {
    code.extend([
        W::Call(linker.current_thread()),
        W::Call(virtual_call(
            Builtin::Thread,
            "getThreadGroup",
            "()Ljava/lang/ThreadGroup;",
            linker,
        )?),
    ]);
    Ok(linker.classes.load_builtin(Builtin::ThreadGroup))
}

fn cache_field(group: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: group,
        field_index: BEAN_INFO_CACHE,
    }
}

fn validate_stop<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let parent = virtual_call(Builtin::Class, "getSuperclass", GET_CLASS, linker)?;
    let name = virtual_call(Builtin::Class, "getName", GET_STRING, linker)?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(STOP),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(0),
        W::LocalSet(CLASS_CURSOR),
        W::Loop(BlockType::Empty),
        W::LocalGet(CLASS_CURSOR),
        W::Call(parent),
        W::LocalTee(CLASS_CURSOR),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(STOP),
        W::Call(name),
        W::Call(word(" not superclass of ", linker)),
        W::Call(concat),
        W::LocalGet(0),
        W::Call(name),
        W::Call(concat),
        W::LocalSet(SCRATCH),
    ]);
    throw(W::LocalGet(SCRATCH), linker, code);
    code.extend([
        W::End,
        W::LocalGet(CLASS_CURSOR),
        W::LocalGet(STOP),
        W::RefEq,
        W::I32Eqz,
        W::BrIf(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn included<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let interface = virtual_call(Builtin::Class, "isInterface", "()Z", linker)?;
    let assignable = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    let parent = virtual_call(Builtin::Class, "getSuperclass", GET_CLASS, linker)?;
    let interfaces = virtual_call(Builtin::Class, "getInterfaces", PARAMETERS, linker)?;
    let array = linker.classes.load("[Ljava/lang/Class;")?;
    code.extend([
        W::Block(BlockType::Result(ValType::I32)),
        W::LocalGet(STOP),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Br(1),
        W::End,
        W::LocalGet(SCRATCH),
        W::LocalGet(STOP),
        W::Call(assignable),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Br(1),
        W::End,
        W::LocalGet(SCRATCH),
        W::Call(interface),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalSet(CLASS_CURSOR),
        W::Loop(BlockType::Empty),
        W::LocalGet(CLASS_CURSOR),
        W::Call(interfaces),
        W::LocalSet(INTERFACES),
        W::I32Const(0),
        W::LocalSet(INTERFACE_INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INTERFACE_INDEX),
        W::LocalGet(INTERFACES),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SCRATCH),
        W::LocalGet(INTERFACES),
        cast(array),
        W::LocalGet(INTERFACE_INDEX),
        W::ArrayGet(array),
        W::Call(assignable),
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Br(5),
        W::End,
        W::LocalGet(INTERFACE_INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INTERFACE_INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(CLASS_CURSOR),
        W::Call(parent),
        W::LocalTee(CLASS_CURSOR),
        W::LocalGet(STOP),
        W::RefEq,
        W::I32Eqz,
        W::BrIf(0),
        W::End,
        W::End,
        W::I32Const(0),
        W::End,
    ]);
    Ok(())
}

fn construct<R: Read + Seek>(
    owner: Builtin,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.builtin_instance(owner);
    let constructor = linker
        .construct(OBJECT, &reference(owner, "<init>", "()V"), class, class)?
        .expect("bean introspection collection constructor");
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(local),
        W::Call(constructor),
    ]);
    Ok(())
}

fn finish<R: Read + Seek>(
    array: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = linker.classes.load(array)?;
    code.extend([
        W::LocalGet(RESULT),
        W::I32Const(0),
        W::ArrayNewDefault(ty),
        W::Call(virtual_call(
            LIST,
            "toArray",
            "([Ljava/lang/Object;)[Ljava/lang/Object;",
            linker,
        )?),
    ]);
    Ok(())
}

fn append<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(RESULT),
        W::LocalGet(local),
        W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

const METHOD_CACHE: u32 = 5;

fn begin_descriptors<R: Read + Seek>(
    class: u32,
    slot: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(get(class, slot, 0));
    code.extend([
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalSet(INFO),
    ]);
    code.extend(get(class, 2, 0));
    code.push(W::LocalSet(STOP));
    code.extend(get(class, 1, 0));
    code.extend([
        W::Call(virtual_call(
            Builtin::Beans(BeanDescriptor),
            "getBeanClass",
            GET_CLASS,
            linker,
        )?),
        W::LocalSet(0),
    ]);
    Ok(())
}

fn end_descriptors<R: Read + Seek>(
    class: u32,
    slot: u32,
    array: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([W::LocalGet(INFO), cast(class)]);
    finish(array, linker, code)?;
    code.extend([
        W::LocalTee(RESULT),
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
        W::LocalGet(RESULT),
    ]);
    Ok(discovery_locals(1))
}

fn method_descriptor<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = Builtin::Beans(MethodDescriptor);
    let ty = linker.builtin_instance(owner);
    let init = linker
        .construct(
            class,
            &reference(owner, "<init>", "(Ljava/lang/reflect/Method;)V"),
            ty,
            ty,
        )?
        .expect("MethodDescriptor constructor");
    code.extend([
        W::StructNewDefault(ty),
        W::LocalTee(DESCRIPTOR),
        W::LocalGet(METHOD),
        W::Call(init),
    ]);
    Ok(())
}

fn discover_methods<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    begin_descriptors(class, METHOD_CACHE, linker, code)?;
    construct(LIST, RESULT, linker, code)?;
    public_methods(false, linker, code)?;
    method_descriptor(class, linker, code)?;
    append(DESCRIPTOR, linker, code)?;
    end_descriptors(
        class,
        METHOD_CACHE,
        "[Ljava/beans/MethodDescriptor;",
        linker,
        code,
    )
}

// Open the public method loop for both property and method discovery.
// The caller consumes METHOD and closes the loop.
fn public_methods<R: Read + Seek>(
    properties: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let methods = linker.classes.load("[Ljava/lang/reflect/Method;")?;
    let restricted = properties;
    #[cfg(test)]
    let restricted = restricted && !crate::wasm::bytecode::link::size_profile::full_bean_lookup();
    let get_methods = if restricted {
        linker.bean_methods(crate::wasm::bytecode::reflection::BeanMethods::Properties)?
    } else {
        virtual_call(Builtin::Class, "getMethods", METHODS, linker)?
    };
    let modifier = virtual_call(Builtin::Method, "getModifiers", "()I", linker)?;
    let bridge = virtual_call(Builtin::Method, "isBridge", "()Z", linker)?;
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    let is_interface = virtual_call(Builtin::Class, "isInterface", "()Z", linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(get_methods),
        W::LocalTee(CANDIDATES),
        cast(methods),
        W::ArrayLen,
        W::LocalSet(COUNT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(CANDIDATES),
        cast(methods),
        W::LocalGet(INDEX),
        W::ArrayGet(methods),
        W::LocalSet(METHOD),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
    ]);
    if properties {
        listener_methods(linker, code)?;
        code.extend([
            W::LocalGet(METHOD),
            W::Call(modifier),
            W::I32Const(i32::from(STATIC)),
            W::I32And,
            W::BrIf(0),
        ]);
    }
    code.extend([
        W::LocalGet(METHOD),
        W::Call(bridge),
        W::BrIf(0),
        W::LocalGet(METHOD),
        W::Call(owner),
        W::LocalTee(SCRATCH),
        W::LocalGet(0),
        W::RefEq,
        W::I32Eqz,
        W::LocalGet(SCRATCH),
        W::Call(is_interface),
        W::I32And,
    ]);
    if linker.classes.target_release() >= 17 {
        // Inherited interface methods are discovered through default implementations.
        code.extend([
            W::LocalGet(METHOD),
            W::Call(modifier),
            W::I32Const(i32::from(ABSTRACT)),
            W::I32And,
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
        ]);
    }
    code.push(W::BrIf(0));
    included(linker, code)?;
    code.extend([W::I32Eqz, W::BrIf(0)]);
    Ok(())
}

fn collect<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let returns = virtual_call(Builtin::Method, "getReturnType", GET_CLASS, linker)?;
    let starts = virtual_call(Builtin::String, "startsWith", STARTS, linker)?;
    let length = virtual_call(Builtin::String, "length", "()I", linker)?;
    let substring = virtual_call(
        Builtin::String,
        "substring",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    let decapitalize = call(
        class,
        INTROSPECTOR,
        "decapitalize",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let void = linker.primitive_mirror(Primitive::Void).1;
    let boolean = linker.primitive_mirror(Primitive::Boolean).1;
    let get_group = virtual_call(TREE_MAP, "get", MAP_GET, linker)?;
    let put = virtual_call(TREE_MAP, "put", MAP_PUT, linker)?;
    let append = virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?;
    construct(TREE_MAP, GROUPS, linker, code)?;
    public_methods(true, linker, code)?;
    code.extend([
        W::LocalGet(METHOD),
        W::Call(returns),
        W::LocalSet(TYPE),
        W::Block(BlockType::Result(ValType::I32)),
    ]);
    let parameters = virtual_call(Builtin::Method, "getParameterTypes", PARAMETERS, linker)?;
    let types = linker.classes.load("[Ljava/lang/Class;")?;
    let int = linker.primitive_mirror(Primitive::Int).1;
    for (prefix, arity, return_type, equal, indexed) in [
        ("is", 0, boolean, true, false),
        ("get", 0, void, false, false),
        ("set", 1, void, true, false),
        ("get", 1, void, false, true),
        ("set", 2, void, true, true),
    ] {
        code.extend([
            W::LocalGet(ARITY),
            W::I32Const(arity),
            W::I32Eq,
            W::LocalGet(NAME),
            W::Call(word(prefix, linker)),
            W::Call(starts),
            W::I32And,
            W::LocalGet(TYPE),
            W::Call(return_type),
            W::RefEq,
        ]);
        if !equal {
            code.push(W::I32Eqz);
        }
        code.extend([W::I32And, W::If(BlockType::Empty)]);
        if indexed {
            code.extend([
                W::LocalGet(METHOD),
                W::Call(parameters),
                cast(types),
                W::I32Const(0),
                W::ArrayGet(types),
                W::Call(int),
                W::RefEq,
                W::I32Eqz,
                W::BrIf(2),
            ]);
        }
        code.extend([W::I32Const(prefix.len() as i32), W::Br(1), W::End]);
    }
    code.extend([
        W::I32Const(0),
        W::End,
        W::LocalSet(PREFIX),
        W::LocalGet(PREFIX),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(NAME),
        W::Call(length),
        W::LocalGet(PREFIX),
        W::I32LeU,
        W::BrIf(0),
        W::LocalGet(NAME),
        W::LocalGet(PREFIX),
        W::Call(substring),
        W::Call(decapitalize),
        W::LocalSet(KEY),
        W::LocalGet(GROUPS),
        W::LocalGet(KEY),
        W::Call(get_group),
        W::LocalTee(SCRATCH),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    construct(LIST, SCRATCH, linker, code)?;
    code.extend([
        W::LocalGet(GROUPS),
        W::LocalGet(KEY),
        W::LocalGet(SCRATCH),
        W::Call(put),
        W::Drop,
        W::End,
        W::LocalGet(SCRATCH),
        W::LocalGet(METHOD),
        W::Call(append),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn group_loop<R: Read + Seek>(
    arity: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let at = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?;
    let count = virtual_call(Builtin::Method, "getParameterCount", "()I", linker)?;
    code.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(CANDIDATES),
        W::LocalGet(INDEX),
        W::Call(at),
        W::LocalSet(METHOD),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::LocalGet(METHOD),
        W::Call(count),
        W::I32Const(arity),
        W::I32Ne,
        W::BrIf(0),
    ]);
    Ok(())
}

fn reader<R: Read + Seek>(
    indexed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let name = virtual_call(Builtin::Method, "getName", GET_STRING, linker)?;
    let returns = virtual_call(Builtin::Method, "getReturnType", GET_CLASS, linker)?;
    let starts = virtual_call(Builtin::String, "startsWith", STARTS, linker)?;
    let assignable = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    code.extend([
        W::RefNull(NULL_REF),
        W::LocalSet(READER),
        W::RefNull(NULL_REF),
        W::LocalSet(READ_TYPE),
        W::I32Const(0),
        W::LocalSet(BOOLEAN_READER),
    ]);
    group_loop(i32::from(indexed), linker, code)?;
    if indexed {
        // A one-argument void method is an ordinary setter.
        code.extend([
            W::LocalGet(METHOD),
            W::Call(returns),
            W::Call(linker.primitive_mirror(Primitive::Void).1),
            W::RefEq,
            W::BrIf(0),
        ]);
    }
    code.extend([
        W::LocalGet(METHOD),
        W::Call(name),
        W::Call(word("is", linker)),
        W::Call(starts),
        W::LocalSet(PREFIX),
        W::LocalGet(METHOD),
        W::Call(returns),
        W::LocalSet(TYPE),
        W::LocalGet(BOOLEAN_READER),
        W::LocalGet(PREFIX),
        W::I32GtU,
        W::BrIf(0),
        W::LocalGet(READER),
        W::RefIsNull,
        W::I32Eqz,
        W::LocalGet(BOOLEAN_READER),
        W::LocalGet(PREFIX),
        W::I32Eq,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(READ_TYPE),
        W::LocalGet(TYPE),
        W::Call(assignable),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(READ_TYPE),
        W::LocalGet(TYPE),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(READER),
        W::Call(owner),
        W::LocalGet(METHOD),
        W::Call(owner),
        W::Call(assignable),
        W::I32Eqz,
        W::BrIf(2),
        W::End,
        W::End,
        W::LocalGet(METHOD),
        W::LocalSet(READER),
        W::LocalGet(TYPE),
        W::LocalSet(READ_TYPE),
        W::LocalGet(PREFIX),
        W::LocalSet(BOOLEAN_READER),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn writer<R: Read + Seek>(
    indexed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/Class;")?;
    let parameters = virtual_call(Builtin::Method, "getParameterTypes", PARAMETERS, linker)?;
    let assignable = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    let class_name = virtual_call(Builtin::Class, "getName", GET_STRING, linker)?;
    let compare = virtual_call(
        Builtin::String,
        "compareTo",
        "(Ljava/lang/String;)I",
        linker,
    )?;
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    code.extend([
        W::RefNull(NULL_REF),
        W::LocalSet(WRITER),
        W::RefNull(NULL_REF),
        W::LocalSet(WRITE_TYPE),
    ]);
    group_loop(1 + i32::from(indexed), linker, code)?;
    if !indexed {
        code.extend([
            W::LocalGet(METHOD),
            W::Call(virtual_call(
                Builtin::Method,
                "getReturnType",
                GET_CLASS,
                linker,
            )?),
            W::Call(linker.primitive_mirror(Primitive::Void).1),
            W::RefEq,
            W::I32Eqz,
            W::BrIf(0),
        ]);
    }
    code.extend([
        W::LocalGet(METHOD),
        W::Call(parameters),
        cast(array),
        W::I32Const(i32::from(indexed)),
        W::ArrayGet(array),
        W::LocalSet(TYPE),
        W::LocalGet(READ_TYPE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(READ_TYPE),
        W::LocalGet(TYPE),
        W::Call(assignable),
        W::I32Eqz,
        W::BrIf(1),
        W::End,
        W::LocalGet(WRITER),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(WRITE_TYPE),
        W::LocalGet(TYPE),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(WRITER),
        W::Call(owner),
        W::LocalGet(METHOD),
        W::Call(owner),
        W::Call(assignable),
        W::I32Eqz,
        W::BrIf(2),
        W::Else,
        W::LocalGet(WRITE_TYPE),
        W::LocalGet(TYPE),
        W::Call(assignable),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TYPE),
        W::LocalGet(WRITE_TYPE),
        W::Call(assignable),
        W::BrIf(3),
        W::LocalGet(TYPE),
        W::Call(class_name),
        W::LocalGet(WRITE_TYPE),
        W::Call(class_name),
        W::Call(compare),
        W::I32Const(0),
        W::I32GtS,
        W::BrIf(3),
        W::End,
        W::End,
        W::End,
        W::LocalGet(METHOD),
        W::LocalSet(WRITER),
        W::LocalGet(TYPE),
        W::LocalSet(WRITE_TYPE),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

// Reuse the public methods already enumerated for property discovery.
// Before the property filters, select the two listener methods just as
// findMethod does with one exact parameter. The slots hold Methods until
// bound() replaces them with their declaring classes.
fn listener_methods<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/Class;")?;
    let listener = linker.classes.load_builtin(Builtin::Beans(PropertyChangeListener));
    let listener = linker.class_mirror(listener).1;
    let parameters = virtual_call(Builtin::Method, "getParameterTypes", PARAMETERS, linker)?;
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    let returns = virtual_call(Builtin::Method, "getReturnType", GET_CLASS, linker)?;
    let assign = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    let equal = virtual_call(Builtin::String, "equals", EQUALS, linker)?;
    code.extend([
        W::LocalGet(METHOD),
        W::Call(virtual_call(Builtin::Method, "getName", GET_STRING, linker)?),
        W::LocalSet(NAME),
        W::LocalGet(METHOD),
        W::Call(virtual_call(Builtin::Method, "getParameterCount", "()I", linker)?),
        W::LocalSet(ARITY),
        W::Block(BlockType::Empty),
        W::LocalGet(ARITY),
        W::I32Const(1),
        W::I32Ne,
        W::BrIf(0),
    ]);
    for (name, slot) in [
        ("addPropertyChangeListener", ADD_OWNER),
        ("removePropertyChangeListener", REMOVE_OWNER),
    ] {
        code.extend([
            W::LocalGet(NAME),
            W::Call(word(name, linker)),
            W::Call(equal),
            W::If(BlockType::Empty),
            W::LocalGet(METHOD),
            W::Call(parameters),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::Call(listener),
            W::RefEq,
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(slot),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(slot),
            W::Call(owner),
            W::LocalTee(SCRATCH),
            W::LocalGet(METHOD),
            W::Call(owner),
            W::LocalTee(TYPE),
            W::RefEq,
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(slot),
            W::Call(returns),
            W::LocalGet(METHOD),
            W::Call(returns),
            W::Call(assign),
            W::Else,
            W::LocalGet(SCRATCH),
            W::LocalGet(TYPE),
            W::Call(assign),
            W::End,
            W::I32Eqz,
            W::BrIf(2),
            W::End,
            W::LocalGet(METHOD),
            W::LocalSet(slot),
            W::Br(1),
            W::End,
        ]);
    }
    code.push(W::End);
    Ok(())
}

fn bound<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let flags = virtual_call(Builtin::Method, "getModifiers", "()I", linker)?;
    let result = virtual_call(Builtin::Method, "getReturnType", GET_CLASS, linker)?;
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    let void = linker.primitive_mirror(Primitive::Void).1;
    for slot in [ADD_OWNER, REMOVE_OWNER] {
        code.extend([
            W::LocalGet(slot),
            W::LocalTee(METHOD),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(0),
            W::Else,
            W::LocalGet(METHOD),
            W::Call(flags),
            W::I32Const(i32::from(STATIC)),
            W::I32And,
            W::I32Eqz,
            W::LocalGet(METHOD),
            W::Call(result),
            W::Call(void),
            W::RefEq,
            W::I32And,
            W::LocalGet(METHOD),
            W::Call(owner),
            W::LocalTee(slot),
            W::LocalSet(SCRATCH),
        ]);
        included(linker, code)?;
        code.extend([W::I32And, W::End]);
    }
    code.extend([W::I32And, W::LocalSet(BOUND)]);
    Ok(())
}

fn publish<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let class = linker.builtin_instance(PROPERTY);
    let ctor = linker
        .construct(
            OBJECT,
            &reference(PROPERTY, "<init>", property::METHOD_CTOR),
            class,
            class,
        )?
        .expect("PropertyDescriptor constructor");
    let owner = virtual_call(Builtin::Method, "getDeclaringClass", GET_CLASS, linker)?;
    // Listener registration added only by a subclass does not retroactively
    // make the superclass's own properties bound.
    let assignable = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    let interface = virtual_call(Builtin::Class, "isInterface", "()Z", linker)?;
    let mut bound = vec![
        W::Block(BlockType::Result(ValType::I32)),
        W::LocalGet(BOUND),
        W::If(BlockType::Empty),
    ];
    for accessor in [READER, WRITER, INDEXED_READER, INDEXED_WRITER] {
        bound.extend([
            W::LocalGet(accessor),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(accessor),
            W::Call(owner),
            W::LocalTee(SCRATCH),
            W::Call(interface),
            W::LocalGet(ADD_OWNER),
            W::LocalGet(SCRATCH),
            W::Call(assignable),
            W::LocalGet(REMOVE_OWNER),
            W::LocalGet(SCRATCH),
            W::Call(assignable),
            W::I32And,
            W::I32Or,
            // Applet's own accessors expose lifecycle state without firing
            // property changes. Keep inherited Component setters and user
            // overrides eligible for the usual listener-based inference.
            W::LocalGet(SCRATCH),
            W::Call(virtual_call(Builtin::Class, "getName", GET_STRING, linker)?),
            W::Call(word("java.applet.Applet", linker)),
            W::Call(virtual_call(Builtin::String, "equals", EQUALS, linker)?),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Br(3),
            W::End,
            W::End,
        ]);
    }
    bound.extend([W::End, W::I32Const(0), W::End]);
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(DESCRIPTOR),
        W::LocalGet(KEY),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::Call(ctor),
    ]);
    for (field, value) in [
        (property::READ, vec![W::LocalGet(READER)]),
        (property::WRITE, vec![W::LocalGet(WRITER)]),
        (
            property::TYPE,
            vec![
                W::LocalGet(READ_TYPE),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(WRITE_TYPE),
                W::Else,
                W::LocalGet(READ_TYPE),
                W::End,
            ],
        ),
        (property::BOUND, bound),
    ] {
        code.extend([W::LocalGet(DESCRIPTOR), cast(class)]);
        code.extend(value);
        code.push(W::StructSet {
            struct_type_index: class,
            field_index: field,
        });
    }
    code.extend([W::LocalGet(DESCRIPTOR), cast(class)]);
    declares(Builtin::Beans(PropertyVetoException), linker, code)?;
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: property::CONSTRAINED,
    });
    for accessor in [READER, WRITER] {
        property::set_transient(DESCRIPTOR, accessor, SCRATCH, linker, code)?;
    }
    let indexed = linker.builtin_instance(Builtin::Beans(IndexedPropertyDescriptor));
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(ELEMENT_TYPE),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    code.extend(get(class, property::TYPE, DESCRIPTOR));
    code.extend([
        W::LocalTee(SCRATCH),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SCRATCH),
        W::Call(virtual_call(
            Builtin::Class,
            "getComponentType",
            GET_CLASS,
            linker,
        )?),
        W::LocalGet(ELEMENT_TYPE),
        W::RefEq,
        W::I32Eqz,
        W::BrIf(1),
        W::End,
    ]);
    for field in 0..=property::CONSTRAINED {
        code.extend(get(class, field, DESCRIPTOR));
    }
    // Either the bulk writer or the selected indexed writer can veto a change.
    code.extend([
        W::LocalGet(WRITER),
        W::LocalSet(WRITE_TYPE),
        W::LocalGet(INDEXED_WRITER),
        W::LocalSet(WRITER),
    ]);
    declares(Builtin::Beans(PropertyVetoException), linker, code)?;
    code.extend([
        W::I32Or,
        W::LocalGet(INDEXED_READER),
        W::LocalGet(INDEXED_WRITER),
        W::LocalGet(ELEMENT_TYPE),
        W::StructNew(indexed),
        W::LocalSet(DESCRIPTOR),
        W::LocalGet(WRITE_TYPE),
        W::LocalSet(WRITER),
    ]);
    for accessor in [INDEXED_READER, INDEXED_WRITER] {
        property::set_transient(DESCRIPTOR, accessor, SCRATCH, linker, code)?;
    }
    code.push(W::End);
    annotations::property(linker, code)
}

fn declares<R: Read + Seek>(
    exception: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/Class;")?;
    let exception_types = virtual_call(Builtin::Method, "getExceptionTypes", PARAMETERS, linker)?;
    let exception = linker.classes.load_builtin(exception);
    let mirror = linker.class_mirror(exception).1;
    code.extend([
        W::LocalGet(WRITER),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(WRITER),
        W::Call(exception_types),
        W::LocalTee(SCRATCH),
        cast(array),
        W::ArrayLen,
        W::LocalSet(COUNT),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Result(ValType::I32)),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SCRATCH),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::Call(mirror),
        W::RefEq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Br(3),
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
        W::End,
        W::End,
    ]);
    Ok(())
}
