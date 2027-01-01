//! JAXP XPath bridge. Compiled expressions are immutable fastxml syntax trees.
mod bindings;
mod jstl;
mod results;
use super::{
    Body,
    boxing::Primitive,
    concat,
    documents::{Class as D, cast, field, nonnull, throw, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
    standard, xml_constants,
};
use crate::{
    java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC, STATIC},
    wasm::archive_runtime::Import,
};
use Class::*;
use anyhow::Result;
pub(super) use results::NAMES;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};
const EXT: ValType = ValType::Ref(wasm_encoder::RefType::EXTERNREF);
use crate::wasm::bytecode::NIL;
const I: ValType = ValType::I32;
const MODEL: &str = "http://java.sun.com/jaxp/xpath/dom";
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    ResultType,
    Evaluation,
    EvaluationImpl,
    Nodes,
    NodesImpl,
    Cursor,
    Constants,
    Factory,
    FactoryImpl,
    Path,
    PathImpl,
    Expression,
    Compiled,
    Error,
    ExpressionError,
    FactoryError,
    FunctionError,
    JstlPath,
    JstlNodes,
    VariableResolver,
    FunctionResolver,
    Function,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        ResultType,
        Evaluation,
        EvaluationImpl,
        Nodes,
        NodesImpl,
        Cursor,
        Constants,
        Factory,
        FactoryImpl,
        Path,
        PathImpl,
        Expression,
        Compiled,
        Error,
        ExpressionError,
        FactoryError,
        FunctionError,
        JstlPath,
        JstlNodes,
        VariableResolver,
        FunctionResolver,
        Function,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            ResultType => "javax/xml/xpath/XPathEvaluationResult$XPathResultType",
            Evaluation => "javax/xml/xpath/XPathEvaluationResult",
            EvaluationImpl => "unjw/internal/XPathEvaluationResult",
            Nodes => "javax/xml/xpath/XPathNodes",
            NodesImpl => "unjw/internal/XPathNodes",
            Cursor => "unjw/internal/XPathIterator",
            Constants => "javax/xml/xpath/XPathConstants",
            Factory => "javax/xml/xpath/XPathFactory",
            FactoryImpl => "unjw/internal/XPathFactory",
            Path => "javax/xml/xpath/XPath",
            PathImpl => "unjw/internal/XPath",
            Expression => "javax/xml/xpath/XPathExpression",
            Compiled => "unjw/internal/XPathExpression",
            Error => "javax/xml/xpath/XPathException",
            ExpressionError => "javax/xml/xpath/XPathExpressionException",
            FactoryError => "javax/xml/xpath/XPathFactoryConfigurationException",
            FunctionError => "javax/xml/xpath/XPathFunctionException",
            JstlPath => "unjw/internal/JstlPath",
            JstlNodes => "unjw/internal/JstlNodes",
            VariableResolver => "javax/xml/xpath/XPathVariableResolver",
            FunctionResolver => "javax/xml/xpath/XPathFunctionResolver",
            Function => "javax/xml/xpath/XPathFunction",
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            ResultType => PUBLIC | FINAL | crate::java::classfile::ENUM,
            JstlPath | JstlNodes => PUBLIC | FINAL,
            Factory => PUBLIC | ABSTRACT,
            Nodes | Evaluation | Path | Expression | VariableResolver | FunctionResolver
            | Function => PUBLIC | ABSTRACT | INTERFACE,
            Cursor | EvaluationImpl | NodesImpl | Compiled | PathImpl | FactoryImpl => FINAL,
            _ => PUBLIC,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            ResultType => Builtin::Enum,
            JstlNodes => Builtin::Collections(super::collections::Class::AbstractList),
            FactoryImpl => Builtin::Xpath(Factory),
            Error => Builtin::Exception,
            ExpressionError | FactoryError => Builtin::Xpath(Error),
            FunctionError => Builtin::Xpath(ExpressionError),
            _ => Builtin::Object,
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            FactoryImpl => &[PAYLOAD, PAYLOAD, I, I, I, I],
            PathImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, I],
            Compiled => &[EXT, PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD],
            EvaluationImpl => &[PAYLOAD; 2],
            Cursor => &[PAYLOAD, I],
            NodesImpl | JstlPath | JstlNodes => &[PAYLOAD],
            _ => &[],
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            JstlPath => &[Builtin::Xpath(VariableResolver)],
            JstlNodes => &[Builtin::Document(D::NodeList)],
            PathImpl => &[Builtin::Xpath(Path)],
            Compiled => &[Builtin::Xpath(Expression)],
            Nodes => &[Builtin::Collections(super::collections::Class::Iterable)],
            NodesImpl => &[Builtin::Xpath(Nodes)],
            Cursor => &[Builtin::Collections(super::collections::Class::Iterator)],
            EvaluationImpl => &[Builtin::Xpath(Evaluation)],
            _ => &[],
        }
    }
    pub(super) fn since(self) -> u16 {
        if matches!(
            self,
            ResultType | Nodes | Evaluation | NodesImpl | EvaluationImpl | Cursor
        ) {
            9
        } else {
            8
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, &'static str, &'static str);
impl Method {
    pub(super) fn signatures(owner: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        let entries: &'static [(&str, &str)] = match owner {
            JstlPath => &[
                ("<init>", "(Ljava/util/Map;)V"),
                (
                    "resolveVariable",
                    "(Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
                ),
                (
                    "select",
                    "(Ljava/lang/String;Ljava/lang/Object;I)Ljava/lang/Object;",
                ),
            ],
            JstlNodes => &[
                ("size", "()I"),
                ("getLength", "()I"),
                ("item", "(I)Lorg/w3c/dom/Node;"),
                ("get", "(I)Ljava/lang/Object;"),
            ],
            Evaluation | EvaluationImpl => &[
                (
                    "type",
                    "()Ljavax/xml/xpath/XPathEvaluationResult$XPathResultType;",
                ),
                ("value", "()Ljava/lang/Object;"),
            ],
            ResultType => &[
                (
                    "values",
                    "()[Ljavax/xml/xpath/XPathEvaluationResult$XPathResultType;",
                ),
                (
                    "valueOf",
                    "(Ljava/lang/String;)Ljavax/xml/xpath/XPathEvaluationResult$XPathResultType;",
                ),
                (
                    "getQNameType",
                    "(Ljava/lang/Class;)Ljavax/xml/namespace/QName;",
                ),
            ],
            Nodes | NodesImpl => &[
                ("size", "()I"),
                ("get", "(I)Lorg/w3c/dom/Node;"),
                ("iterator", "()Ljava/util/Iterator;"),
            ],
            Cursor => &[("hasNext", "()Z"), ("next", "()Ljava/lang/Object;")],
            Factory | FactoryImpl => &[
                ("<init>", "()V"),
                (
                    "newInstance",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/xpath/XPathFactory;",
                ),
                ("getProperty", "(Ljava/lang/String;)Ljava/lang/String;"),
                ("setProperty", "(Ljava/lang/String;Ljava/lang/String;)V"),
                ("newDefaultInstance", "()Ljavax/xml/xpath/XPathFactory;"),
                ("newInstance", "()Ljavax/xml/xpath/XPathFactory;"),
                (
                    "newInstance",
                    "(Ljava/lang/String;)Ljavax/xml/xpath/XPathFactory;",
                ),
                ("isObjectModelSupported", "(Ljava/lang/String;)Z"),
                ("setFeature", "(Ljava/lang/String;Z)V"),
                ("getFeature", "(Ljava/lang/String;)Z"),
                (
                    "setXPathVariableResolver",
                    "(Ljavax/xml/xpath/XPathVariableResolver;)V",
                ),
                (
                    "setXPathFunctionResolver",
                    "(Ljavax/xml/xpath/XPathFunctionResolver;)V",
                ),
                ("newXPath", "()Ljavax/xml/xpath/XPath;"),
            ],
            Path | PathImpl => &[
                (
                    "evaluateExpression",
                    "(Ljava/lang/String;Ljava/lang/Object;)Ljavax/xml/xpath/XPathEvaluationResult;",
                ),
                (
                    "evaluateExpression",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                ),
                (
                    "evaluateExpression",
                    "(Ljava/lang/String;Lorg/xml/sax/InputSource;)Ljavax/xml/xpath/XPathEvaluationResult;",
                ),
                (
                    "evaluateExpression",
                    "(Ljava/lang/String;Lorg/xml/sax/InputSource;Ljava/lang/Class;)Ljava/lang/Object;",
                ),
                ("reset", "()V"),
                (
                    "setXPathVariableResolver",
                    "(Ljavax/xml/xpath/XPathVariableResolver;)V",
                ),
                (
                    "getXPathVariableResolver",
                    "()Ljavax/xml/xpath/XPathVariableResolver;",
                ),
                (
                    "setXPathFunctionResolver",
                    "(Ljavax/xml/xpath/XPathFunctionResolver;)V",
                ),
                (
                    "getXPathFunctionResolver",
                    "()Ljavax/xml/xpath/XPathFunctionResolver;",
                ),
                (
                    "setNamespaceContext",
                    "(Ljavax/xml/namespace/NamespaceContext;)V",
                ),
                (
                    "getNamespaceContext",
                    "()Ljavax/xml/namespace/NamespaceContext;",
                ),
                (
                    "compile",
                    "(Ljava/lang/String;)Ljavax/xml/xpath/XPathExpression;",
                ),
                (
                    "evaluate",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
                ),
                (
                    "evaluate",
                    "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/String;",
                ),
                (
                    "evaluate",
                    "(Ljava/lang/String;Lorg/xml/sax/InputSource;Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
                ),
                (
                    "evaluate",
                    "(Ljava/lang/String;Lorg/xml/sax/InputSource;)Ljava/lang/String;",
                ),
            ],
            Expression | Compiled => &[
                (
                    "evaluateExpression",
                    "(Ljava/lang/Object;)Ljavax/xml/xpath/XPathEvaluationResult;",
                ),
                (
                    "evaluateExpression",
                    "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                ),
                (
                    "evaluateExpression",
                    "(Lorg/xml/sax/InputSource;)Ljavax/xml/xpath/XPathEvaluationResult;",
                ),
                (
                    "evaluateExpression",
                    "(Lorg/xml/sax/InputSource;Ljava/lang/Class;)Ljava/lang/Object;",
                ),
                (
                    "evaluate",
                    "(Ljava/lang/Object;Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
                ),
                ("evaluate", "(Ljava/lang/Object;)Ljava/lang/String;"),
                (
                    "evaluate",
                    "(Lorg/xml/sax/InputSource;Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
                ),
                ("evaluate", "(Lorg/xml/sax/InputSource;)Ljava/lang/String;"),
            ],
            VariableResolver => &[(
                "resolveVariable",
                "(Ljavax/xml/namespace/QName;)Ljava/lang/Object;",
            )],
            FunctionResolver => &[(
                "resolveFunction",
                "(Ljavax/xml/namespace/QName;I)Ljavax/xml/xpath/XPathFunction;",
            )],
            Function => &[("evaluate", "(Ljava/util/List;)Ljava/lang/Object;")],
            _ => &[],
        };
        entries.iter().copied().filter(move |(n, _)| {
            owner != FactoryImpl || (*n != "<init>" && (!n.starts_with("new") || *n == "newXPath"))
        })
    }
    pub(super) fn find(owner: Class, n: &str, d: &str) -> Option<Self> {
        if owner == Compiled && n == "resolveBinding" && d == bindings::DESC {
            return Some(Self(owner, "resolveBinding", bindings::DESC));
        }
        Self::signatures(owner)
            .find(|&(a, b)| (n, d) == (a, b))
            .map(|(a, b)| Self(owner, a, b))
    }
    pub(super) fn since(self) -> u16 {
        if matches!(self.1, "getProperty" | "setProperty") {
            return 18;
        }
        if matches!(self.1, "newDefaultInstance" | "evaluateExpression") {
            9
        } else {
            self.0.since()
        }
    }
    pub(super) fn access(self) -> u16 {
        if self.1 == "resolveBinding" {
            return PUBLIC | STATIC | crate::java::classfile::SYNTHETIC;
        }
        if self.0 == JstlPath {
            return PUBLIC;
        }
        if self.1 == "<init>" {
            return crate::java::classfile::PROTECTED;
        }
        PUBLIC
            | if self.0 == ResultType || matches!(self.1, "newInstance" | "newDefaultInstance") {
                STATIC
            } else if matches!(self.1, "evaluateExpression" | "getProperty" | "setProperty") {
                0
            } else if self.0.access() & ABSTRACT != 0 {
                ABSTRACT
            } else {
                0
            }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let c = &mut code;
        let Self(owner, name, desc) = self;
        let mut locals = vec![];
        if self.access() & ABSTRACT != 0
            || (name == "evaluateExpression" && matches!(owner, Path | Expression))
        {
            c.push(W::Unreachable)
        } else {
            match name {
                "select" => locals = evaluate(owner, class, desc, false, l, c)?,
                _ if matches!(owner, JstlPath | JstlNodes) => jstl::emit(name, class, l, c)?,
                "resolveBinding" => locals = bindings::callback(class, l, c)?,
                "<init>" => {}
                "getProperty" | "setProperty" => {
                    if owner == Factory {
                        throw(Builtin::UnsupportedOperationException, l, c)
                    } else {
                        property(name == "setProperty", class, l, c)?
                    }
                }
                "newInstance" | "newDefaultInstance" => {
                    if desc.starts_with("(L") {
                        check_uri(0, l, c);
                        equals(0, MODEL, l, c);
                        c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                        throw(Builtin::Xpath(FactoryError), l, c);
                        c.push(W::End)
                    }
                    if desc.contains("ClassLoader;") {
                        c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                        throw(Builtin::Xpath(FactoryError), l, c);
                        c.push(W::End);
                        equals(1, "unjw.internal.XPathFactory", l, c);
                        equals(
                            1,
                            "com.sun.org.apache.xpath.internal.jaxp.XPathFactoryImpl",
                            l,
                            c,
                        );
                        c.extend([W::I32Or, W::I32Eqz, W::If(BlockType::Empty)]);
                        throw(Builtin::Xpath(FactoryError), l, c);
                        c.push(W::End);
                    }
                    c.extend([
                        NIL,
                        NIL,
                        W::I32Const(0),
                        W::I32Const(100),
                        W::I32Const(10),
                        W::I32Const(10000),
                        W::StructNew(l.builtin_instance(Builtin::Xpath(FactoryImpl))),
                    ]);
                }
                "isObjectModelSupported" => {
                    check_uri(1, l, c);
                    equals(1, MODEL, l, c)
                }
                "newXPath" => {
                    for i in [0, 1] {
                        field(class, i, 0, c)
                    }
                    c.push(NIL);
                    for i in [0, 1] {
                        field(class, i, 0, c)
                    }
                    for i in [3, 4, 2] {
                        field(class, i, 0, c)
                    }
                    c.push(W::StructNew(l.builtin_instance(Builtin::Xpath(PathImpl))))
                }
                "reset" => {
                    for i in 0..3 {
                        c.extend([W::LocalGet(0), cast(class)]);
                        if i == 2 {
                            c.push(NIL)
                        } else {
                            field(class, i + 3, 0, c)
                        }
                        c.push(set(class, i))
                    }
                }
                "getFeature" | "setFeature" => {
                    nonnull(1, l, c);
                    equals(
                        1,
                        "http://javax.xml.XMLConstants/feature/secure-processing",
                        l,
                        c,
                    );
                    c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    throw(Builtin::Xpath(FactoryError), l, c);
                    c.push(W::End);
                    if name == "setFeature" {
                        c.extend([W::LocalGet(0), cast(class), W::LocalGet(2), set(class, 2)])
                    } else {
                        field(class, 2, 0, c)
                    }
                }
                "compile" => {
                    locals = vec![EXT, PAYLOAD, PAYLOAD];
                    compile(2, l, c)?;
                    for i in [0, 1, 7] {
                        field(class, i, 0, c);
                    }
                    c.extend([NIL, NIL]);
                    c.push(W::StructNew(l.builtin_instance(Builtin::Xpath(Compiled))))
                }
                "evaluate" | "evaluateExpression" => {
                    locals = evaluate(owner, class, desc, name == "evaluateExpression", l, c)?
                }
                _ if matches!(owner, ResultType | NodesImpl | Cursor | EvaluationImpl) => {
                    results::emit(owner, name, class, l, c)?
                }
                _ => {
                    let index = if name.contains("Variable") {
                        0
                    } else if name.contains("Function") {
                        1
                    } else {
                        2
                    };
                    if name.starts_with("get") {
                        field(class, index, 0, c)
                    } else {
                        nonnull(1, l, c);
                        c.extend([
                            W::LocalGet(0),
                            cast(class),
                            W::LocalGet(1),
                            set(class, index),
                        ])
                    }
                }
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}
fn set(class: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn equals<R: Read + Seek>(local: u32, s: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([
        W::Call(concat::word(s, l)),
        W::LocalGet(local),
        W::Call(l.string_equals()),
    ])
}
fn compile<R: Read + Seek>(handle: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    nonnull(1, l, c);
    c.push(W::Block(BlockType::Result(EXT)));
    c.extend(standard::text(1, l.runtime_string(), l.classes.load("[C")?));
    let path = l.classes.load_builtin(Builtin::Xpath(PathImpl));
    for i in [5, 6] {
        field(path, i, 0, c)
    }
    c.extend([W::Call(l.import(Import::XPathCompile)), W::BrOnNonNull(0)]);
    throw(Builtin::Xpath(ExpressionError), l, c);
    let (prefix, uri) = (handle + 1, handle + 2);
    let chars = l.classes.load("[C")?;
    let error = Builtin::Xpath(ExpressionError);
    c.extend([
        W::End,
        W::LocalSet(handle),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::LocalGet(uri),
        W::RefCastNullable(HeapType::Concrete(chars)),
        W::Call(l.import(Import::XPathNamespace)),
        W::LocalTee(prefix),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(path, 2, 0, c);
    c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    throw(error, l, c);
    c.push(W::End);
    field(path, 2, 0, c);
    c.extend([
        W::LocalGet(prefix),
        cast(chars),
        W::StructNew(l.runtime_string()),
        W::Call(virtual_call(
            Builtin::Document(D::XmlNamespaceContext),
            "getNamespaceURI",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(uri),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(error, l, c);
    c.push(W::End);
    c.extend(standard::text(uri, l.runtime_string(), chars));
    c.extend([
        W::LocalTee(uri),
        cast(chars),
        W::ArrayLen,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(error, l, c);
    c.extend([W::End, W::Br(0), W::End, W::End, W::LocalGet(handle)]);
    Ok(())
}
fn evaluate<R: Read + Seek>(
    owner: Class,
    class: u32,
    desc: &str,
    modern: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let context = if owner == Compiled { 1 } else { 2 };
    let explicit = desc.contains("Ljava/lang/Class;");
    let jstl = owner == JstlPath;
    let typed = jstl || modern || desc.contains("QName;");
    let mode = context + 1 + u32::from(jstl || explicit || desc.contains("QName;"));
    let original = mode + 8;
    let (list, text, number, status) = (mode + 1, mode + 2, mode + 3, mode + 4);
    let chars = l.classes.load("[C")?;
    let node = l.classes.load_builtin(Builtin::Document(D::NodeImpl));
    if desc.contains("InputSource;") {
        nonnull(context, l, c);
        c.push(W::Block(BlockType::Empty));
        exceptions::open_catch(c);
        c.extend([
            W::I32Const(1),
            // Default entity resolver, schema and error handler.
            NIL,
            NIL,
            NIL,
            W::StructNew(l.builtin_instance(Builtin::Document(D::Builder))),
            W::LocalGet(context),
            W::Call(virtual_call(
                Builtin::Document(D::Builder),
                "parse",
                "(Lorg/xml/sax/InputSource;)Lorg/w3c/dom/Document;",
                l,
            )?),
            W::LocalSet(context),
            W::Br(2),
        ]);
        exceptions::close_catch(c);
        c.push(W::LocalSet(text));
        for error in [Builtin::IOException, Builtin::Document(D::SaxError)] {
            c.push(W::LocalGet(text));
            let ty = l.classes.load_builtin(error);
            l.type_test(ty, c);
            c.push(W::If(BlockType::Empty));
            let string = virtual_call(Builtin::Throwable, "toString", "()Ljava/lang/String;", l)?;
            c.extend([W::LocalGet(text), W::Call(string), W::LocalSet(mode + 6)]);
            c.extend(exceptions::new_throwable(
                l.exception(Builtin::Xpath(ExpressionError)),
                W::LocalGet(text),
                W::LocalGet(mode + 6),
                true,
            ));
            c.extend([W::Throw(exceptions::TAG), W::End]);
        }
        c.extend([
            W::LocalGet(text), W::Throw(exceptions::TAG), W::End,
        ]);
    }
    if jstl {
        c.extend([W::LocalGet(3), W::LocalSet(mode)]);
    } else if modern {
        if explicit {
            results::mode(context + 1, Some(mode), l, c)
        } else {
            c.extend([W::I32Const(5), W::LocalSet(mode)])
        }
        c.extend([W::LocalGet(mode), W::LocalSet(original)]);
    } else if typed {
        let q = context + 1;
        nonnull(q, l, c);
        c.push(W::Block(BlockType::Empty));
        for (i, &name) in xml_constants::XPATH.iter().enumerate() {
            c.push(W::LocalGet(q));
            xml_constants::emit(Builtin::Xpath(Constants), name, l, c);
            c.extend([
                W::Call(virtual_call(
                    Builtin::Document(D::XmlQualifiedName),
                    "equals",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
                W::If(BlockType::Empty),
                W::I32Const(i as i32),
                W::LocalSet(mode),
                W::Br(1),
                W::End,
            ]);
        }
        throw(Builtin::IllegalArgumentException, l, c);
        c.push(W::End);
    }
    if owner == Compiled {
        field(class, 0, 0, c)
    } else if jstl {
        jstl::compile(l, c)?;
    } else {
        compile(status + 1, l, c)?
    }
    c.push(W::LocalSet(mode + 9));
    c.extend([
        W::LocalGet(context),
        W::RefIsNull,
        W::If(BlockType::Result(EXT)),
        W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
        W::Else,
        W::LocalGet(context),
        W::RefTestNonNull(HeapType::Concrete(node)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::ClassCastException, l, c);
    c.push(W::End);
    field(node, 0, context, c);
    c.extend([W::End, W::LocalSet(mode + 10)]);
    bindings::evaluate(owner, class, mode, context, l, c)?;
    c.extend([
        W::LocalGet(status),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::Xpath(ExpressionError), l, c);
    c.push(W::End);
    if modern || jstl {
        c.extend([
            W::LocalGet(mode),
            W::I32Const(5),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(status),
            W::I32Const(1),
            W::I32ShrU,
            W::LocalSet(mode),
            W::LocalGet(status),
            W::I32Const(1),
            W::I32And,
            W::LocalSet(status),
            W::End,
        ]);
    }
    if typed {
        for (i, p, local) in [
            (1, Primitive::Double, number),
            (2, Primitive::Boolean, status),
            (6, Primitive::Int, number),
            (7, Primitive::Long, number),
        ] {
            if i > 2 && !modern {
                continue;
            }
            c.extend([
                W::LocalGet(mode),
                W::I32Const(i),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(local),
            ]);
            if i == 6 {
                c.push(W::I32TruncSatF64S)
            } else if i == 7 {
                c.push(W::I64TruncSatF64S)
            }
            c.push(W::Call(static_call(
                class,
                Builtin::Wrapper(p),
                "valueOf",
                &p.factory_descriptor(),
                l,
            )?));
            if modern && i <= 2 {
                results::finish(context, original, xml_constants::XPATH[i as usize], l, c)
            }
            c.extend([W::Return, W::End]);
        }
        let view = Builtin::Document(D::NodeListImpl);
        c.extend([
            W::LocalGet(mode),
            W::I32Const(3),
            W::I32GeS,
            W::If(BlockType::Empty),
            W::LocalGet(list),
            W::LocalGet(context),
            W::StructNew(l.builtin_instance(view)),
        ]);
        // Store the view before branching so item() can reuse the DOM node cache.
        c.extend([
            W::LocalSet(context),
            W::LocalGet(mode),
            W::I32Const(4),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(context),
            W::I32Const(0),
            W::Call(virtual_call(
                Builtin::Document(D::NodeList),
                "item",
                "(I)Lorg/w3c/dom/Node;",
                l,
            )?),
            W::Return,
            W::End,
            W::LocalGet(context),
        ]);
        if jstl {
            // AbstractList.modCount precedes the backing DOM NodeList.
            c.extend([
                W::Drop,
                W::I32Const(0),
                W::LocalGet(context),
                W::StructNew(l.builtin_instance(Builtin::Xpath(JstlNodes))),
            ]);
        } else if modern {
            c.push(W::StructNew(l.builtin_instance(Builtin::Xpath(NodesImpl))));
            results::finish(context, original, "NODESET", l, c)
        }
        c.extend([W::Return, W::End]);
    }
    c.extend([
        W::LocalGet(text),
        cast(chars),
        W::StructNew(l.runtime_string()),
    ]);
    if modern {
        results::finish(context, original, "STRING", l, c)
    }
    Ok(vec![
        I,
        EXT,
        PAYLOAD,
        ValType::F64,
        I,
        EXT,
        PAYLOAD,
        PAYLOAD,
        I,
        EXT,
        EXT,
        EXT,
        PAYLOAD,
    ])
}

fn check_uri<R: Read + Seek>(arg: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    nonnull(arg, l, c);
    equals(arg, "", l, c);
    c.push(W::If(BlockType::Empty));
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(W::End)
}
fn property<R: Read + Seek>(
    write: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, l, c);
    if write {
        nonnull(2, l, c)
    }
    let int = Builtin::Wrapper(Primitive::Int);
    for (i, key) in [
        "jdk.xml.xpathExprOpLimit",
        "jdk.xml.xpathExprGrpLimit",
        "jdk.xml.xpathTotalOpLimit",
    ]
    .iter()
    .enumerate()
    {
        let index = i as u32 + 3;
        equals(1, key, l, c);
        c.push(W::If(BlockType::Empty));
        if write {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(2),
                W::Call(static_call(
                    class,
                    int,
                    "parseInt",
                    "(Ljava/lang/String;)I",
                    l,
                )?),
                set(class, index),
            ]);
        } else {
            field(class, index, 0, c);
            c.push(W::Call(static_call(
                class,
                int,
                "toString",
                "(I)Ljava/lang/String;",
                l,
            )?));
        }
        c.extend([W::Return, W::End]);
    }
    throw(Builtin::IllegalArgumentException, l, c);
    Ok(())
}
