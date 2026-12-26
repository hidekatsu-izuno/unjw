//! Jakarta EL contracts used by applications and compiled pages.
use super::emit::get;
use crate::wasm::bytecode::{
    boxing::Primitive, documents::virtual_call, exceptions::Builtin, instant::static_call,
    link::Linker, streams,
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W};

enum Field {
    Object,
    Array,
    DeepArray,
}

// Method descriptors retain their input arrays, so hash codes cannot be cached.
pub(super) fn metadata<R: Read + Seek>(
    class: u32,
    reference: bool,
    hash: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use Field::*;
    let fields: &[(u32, Field)] = if reference {
        &[(2, Array), (0, Object), (3, DeepArray), (1, Object)]
    } else {
        &[(0, Object), (2, Array), (1, Object)]
    };
    if hash {
        code.push(W::I32Const(1));
    } else {
        let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(1),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(get_class),
            W::LocalGet(1),
            W::Call(get_class),
            W::RefEq,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    let arrays = Builtin::Streams(streams::Class::Arrays);
    for (index, field) in fields {
        let (owner, name, desc) = match (field, hash) {
            (Object, true) => (Builtin::Objects, "hashCode", "(Ljava/lang/Object;)I"),
            (Object, false) => (
                Builtin::Objects,
                "equals",
                "(Ljava/lang/Object;Ljava/lang/Object;)Z",
            ),
            (Array, true) => (arrays, "hashCode", "([Ljava/lang/Object;)I"),
            (Array, false) => (
                arrays,
                "equals",
                "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
            ),
            (DeepArray, true) => (arrays, "deepHashCode", "([Ljava/lang/Object;)I"),
            (DeepArray, false) => (
                arrays,
                "deepEquals",
                "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
            ),
        };
        let method = static_call(class, owner, name, desc, linker)?;
        if hash {
            code.extend([W::I32Const(31), W::I32Mul]);
            code.extend(get(class, *index, 0));
            code.extend([W::Call(method), W::I32Add]);
        } else {
            code.extend(get(class, *index, 0));
            code.extend(get(class, *index, 1));
            code.extend([
                W::Call(method),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
        }
    }
    if !hash {
        code.push(W::I32Const(1));
    }
    Ok(())
}

use super::{
    Class,
    emit::{cast, set},
};
use crate::wasm::bytecode::{
    collections::{self, Class as C},
    documents::nonnull,
    exceptions::{self, PAYLOAD},
    link::NULL_REF,
};
use wasm_encoder::{HeapType, ValType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Operation {
    Lambda(bool),
    ReadOnlyBean,
    Import(imports::Action),
    EventContext,
    Resolved,
    PutContext,
    GetContext,
    AddEvaluationListener,
    GetEvaluationListeners,
    NotifyBeforeEvaluation,
    NotifyAfterEvaluation,
    NotifyPropertyResolved,
    IsLambdaArgument,
    GetLambdaArgument,
    EnterLambdaScope,
    ExitLambdaScope,
    ConvertToType,
    ContextConversion,
    Coerce,
    StringArgument,
    Factory(factory::Action),
    Dynamic(dynamic::Action),
    Parse(parser::Action),
    Eval(eval::Action),
    Ops(ops::Action),
    Processor(processor::Action),
    NumericArgument(Primitive),
    SubstringIndex,
    Reference,
}

const CONTEXT: Builtin = Builtin::Servlet(Class::ElContext);
const MAP: Builtin = Builtin::Collections(C::Map);
const DEQUE: Builtin = Builtin::Collections(C::Deque);
const LIST: Builtin = Builtin::Collections(C::List);
const ITER: Builtin = Builtin::Collections(C::Iterator);

// ELContext keeps no collection objects until a method actually needs them.
fn collection<R: Read + Seek>(
    class: u32,
    field: u32,
    kind: C,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    lazy_field(class, field, Builtin::Collections(kind), l, c)
}

pub(super) fn lazy_field<R: Read + Seek>(
    class: u32,
    field: u32,
    kind: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = collections::constructor(class, kind, "()V", l)?;
    c.extend(get(class, field, 0));
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
        W::StructNewDefault(ty),
        set(class, field),
    ]);
    c.extend(get(class, field, 0));
    c.extend([W::Call(init), W::End]);
    c.extend(get(class, field, 0));
    Ok(())
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use Operation::*;
        match self {
            Factory(action) => return action.emit(class, l, c),
            Dynamic(action) => return action.emit(class, l, c),
            Parse(action) => return action.emit(class, l, c),
            Eval(action) => return action.emit(class, l, c),
            Ops(action) => return action.emit(class, l, c),
            Processor(action) => return action.emit(class, l, c),
            Coerce => return coercion::fallback(class, l, c),
            StringArgument => coercion::string_argument(l, c)?,
            NumericArgument(ty) => return coercion::numeric_argument(ty, false, class, l, c),
            SubstringIndex => return coercion::numeric_argument(Primitive::Int, true, class, l, c),
            ContextConversion => return coercion::emit(class, l, c),
            Import(action) => return action.emit(class, l, c),
            ReadOnlyBean => c.extend(exceptions::throw_new(
                l.exception(Builtin::Servlet(Class::ElPropertyNotWritableException)),
            )),
            Lambda(explicit) => return lambda::invoke(class, explicit, l, c),
            EventContext => {
                let context = l.classes.load_builtin(CONTEXT);
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        super::EVENT_OBJECT,
                        "getSource",
                        "()Ljava/lang/Object;",
                        l,
                    )?),
                    W::RefCastNullable(HeapType::Concrete(context)),
                ]);
            }
            Resolved | ConvertToType => {
                let set_resolved = virtual_call(CONTEXT, "setPropertyResolved", "(Z)V", l)?;
                if self == Resolved {
                    c.extend([
                        W::LocalGet(0),
                        W::I32Const(1),
                        W::Call(set_resolved),
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(virtual_call(
                            CONTEXT,
                            "notifyPropertyResolved",
                            "(Ljava/lang/Object;Ljava/lang/Object;)V",
                            l,
                        )?),
                    ]);
                } else {
                    c.extend([
                        W::LocalGet(1),
                        W::I32Const(0),
                        W::Call(set_resolved),
                        W::RefNull(NULL_REF),
                    ]);
                }
            }
            Reference => {
                let expression = virtual_call(
                    Builtin::Servlet(Class::ElExpression),
                    "getExpressionString",
                    "()Ljava/lang/String;",
                    l,
                )?;
                for notify in ["notifyBeforeEvaluation", "notifyAfterEvaluation"] {
                    c.extend([
                        W::LocalGet(1),
                        W::LocalGet(0),
                        W::Call(expression),
                        W::Call(virtual_call(CONTEXT, notify, "(Ljava/lang/String;)V", l)?),
                    ]);
                }
                c.push(W::RefNull(NULL_REF));
            }
            PutContext | GetContext => {
                nonnull(1, l, c);
                if self == PutContext {
                    nonnull(2, l, c);
                    collection(class, 2, C::HashMap, l, c)?;
                    c.extend([
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(virtual_call(
                            MAP,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                            l,
                        )?),
                        W::Drop,
                    ]);
                } else {
                    c.extend(get(class, 2, 0));
                    c.extend([
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        W::RefNull(NULL_REF),
                        W::Return,
                        W::End,
                    ]);
                    c.extend(get(class, 2, 0));
                    c.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(
                            MAP,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                            l,
                        )?),
                    ]);
                }
            }
            AddEvaluationListener => {
                collection(class, 3, C::ArrayList, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
                    W::Drop,
                ]);
            }
            GetEvaluationListeners => c.extend(get(class, 3, 0)),
            EnterLambdaScope => {
                collection(class, 4, C::ArrayDeque, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(DEQUE, "push", "(Ljava/lang/Object;)V", l)?),
                ]);
            }
            ExitLambdaScope => {
                c.extend(get(class, 4, 0));
                c.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
                c.extend(get(class, 4, 0));
                c.extend([
                    W::Call(virtual_call(DEQUE, "isEmpty", "()Z", l)?),
                    W::If(BlockType::Empty),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::EmptyStackException),
                ));
                c.push(W::End);
                c.extend(get(class, 4, 0));
                c.extend([
                    W::Call(virtual_call(DEQUE, "pop", "()Ljava/lang/Object;", l)?),
                    W::Drop,
                ]);
            }
            IsLambdaArgument | GetLambdaArgument => {
                let test = self == IsLambdaArgument;
                let missing = || {
                    if test {
                        W::I32Const(0)
                    } else {
                        W::RefNull(NULL_REF)
                    }
                };
                c.extend(get(class, 4, 0));
                c.extend([
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    missing(),
                    W::Return,
                    W::End,
                ]);
                c.extend(get(class, 4, 0));
                c.extend([
                    W::Call(virtual_call(
                        DEQUE,
                        "iterator",
                        "()Ljava/util/Iterator;",
                        l,
                    )?),
                    W::LocalSet(2),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(virtual_call(ITER, "hasNext", "()Z", l)?),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
                    W::LocalSet(3),
                ]);
                // The API checks key presence separately from lookup.
                // A null value does not terminate the search for a value.
                c.extend([W::LocalGet(3), W::LocalGet(1)]);
                if test {
                    c.extend([
                        W::Call(virtual_call(
                            MAP,
                            "containsKey",
                            "(Ljava/lang/Object;)Z",
                            l,
                        )?),
                        W::If(BlockType::Empty),
                        W::I32Const(1),
                    ]);
                } else {
                    c.extend([
                        W::Call(virtual_call(
                            MAP,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                            l,
                        )?),
                        W::LocalTee(4),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(4),
                    ]);
                }
                c.extend([W::Return, W::End, W::Br(1), W::End, W::End, missing()]);
                return Ok(vec![PAYLOAD; if test { 2 } else { 3 }]);
            }
            NotifyBeforeEvaluation | NotifyAfterEvaluation | NotifyPropertyResolved => {
                return self.notify(l, c);
            }
        }
        Ok(vec![])
    }

    fn notify<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let property = self == Self::NotifyPropertyResolved;
        let cursor = if property { 3 } else { 2 };
        let (name, desc) = if property {
            (
                "propertyResolved",
                "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)V",
            )
        } else {
            (
                if self == Self::NotifyBeforeEvaluation {
                    "beforeEvaluation"
                } else {
                    "afterEvaluation"
                },
                "(Ljakarta/el/ELContext;Ljava/lang/String;)V",
            )
        };
        let listeners = virtual_call(CONTEXT, "getEvaluationListeners", "()Ljava/util/List;", l)?;
        c.extend([
            W::LocalGet(0),
            W::Call(listeners),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(listeners),
            W::Call(virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", l)?),
            W::LocalSet(cursor),
            W::Loop(BlockType::Empty),
            W::LocalGet(cursor),
            W::Call(virtual_call(ITER, "hasNext", "()Z", l)?),
            W::If(BlockType::Empty),
            W::LocalGet(cursor),
            W::Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
            W::LocalGet(0),
            W::LocalGet(1),
        ]);
        if property {
            c.push(W::LocalGet(2));
        }
        c.extend([
            W::Call(virtual_call(
                Builtin::Servlet(Class::ElEvaluationListener),
                name,
                desc,
                l,
            )?),
            W::Br(1),
            W::End,
            W::End,
        ]);
        Ok(vec![PAYLOAD])
    }
}

pub(super) mod coercion;
mod dynamic;

pub(in crate::wasm::bytecode) fn arithmetic_opcode(op: char) -> i32 {
    match op {
        '+' => dynamic::NODE_ADD,
        '-' => dynamic::NODE_SUB,
        '*' => dynamic::NODE_MUL,
        '/' => dynamic::NODE_DIV,
        '%' => dynamic::NODE_MOD,
        _ => unreachable!(),
    }
}
mod eval;
mod factory;
mod imports;
mod lambda;
mod ops;
mod parser;
mod processor;
mod provider;
mod resolver;
pub(super) mod standard;
use super::{Class::*, Op};
pub(super) use resolver::Resolver;

runtime_methods! {
    [pub(super) fn] class, name, descriptor => Op;
        (ElManager, "<init>", "()V") => Op::Noop,
        (ElManager, "getExpressionFactory", "()Ljakarta/el/ExpressionFactory;") => Op::ElStandard(class),
        (ElManager, "getELContext", "()Ljakarta/el/StandardELContext;") => Op::ElStandard(class),
        (ElManager, "setELContext", "(Ljakarta/el/ELContext;)Ljakarta/el/ELContext;") => Op::ElStandard(class),
        (ElManager, "defineBean", "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;") => Op::ElStandard(class),
        (ElManager, "addBeanNameResolver", "(Ljakarta/el/BeanNameResolver;)V") => Op::ElStandard(class),
        (ElManager, "addEvaluationListener", "(Ljakarta/el/EvaluationListener;)V") => Op::ElStandard(class),
        (ElManager, "setVariable", "(Ljava/lang/String;Ljakarta/el/ValueExpression;)V") => Op::ElStandard(class),
        (ElManager, "importStatic" | "importClass" | "importPackage", "(Ljava/lang/String;)V") => Op::ElStandard(class),
        (ElManager | ElFunctions, "mapFunction", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/reflect/Method;)V") => Op::ElStandard(class),
        (ElFunctions, "resolveFunction", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/reflect/Method;") => Op::ElStandard(class),
        (ElManager | ElStandardContext, "addELResolver", "(Ljakarta/el/ELResolver;)V") => Op::ElStandard(class),
        (ElStandardContext, "<init>", "(Ljakarta/el/ExpressionFactory;)V" | "(Ljakarta/el/ELContext;)V") => Op::ElStandard(class),
        (ElStandardContext, "getContext", "(Ljava/lang/Class;)Ljava/lang/Object;") => Op::ElStandard(class),
        (ElStandardContext, "putContext", "(Ljava/lang/Class;Ljava/lang/Object;)V") => Op::ElStandard(class),
        (ElStandardContext, "getVariableMapper", "()Ljakarta/el/VariableMapper;") => Op::Field(7),
        (ElStandardContext, "getFunctionMapper", "()Ljakarta/el/FunctionMapper;") => Op::Field(8),
        (ElStandardContext, "getELResolver", "()Ljakarta/el/ELResolver;") => Op::Field(9),
        (ElLocalBeans, "isNameResolved", "(Ljava/lang/String;)Z") => Op::ElStandard(class),
        (ElLocalBeans, "getBean", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::ElStandard(class),
        (ElLocalBeans, "setBeanValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::ElStandard(class),
        (ElLocalBeans, "isReadOnly", "(Ljava/lang/String;)Z") => Op::Number(0),
        (ElLocalBeans, "canCreateBean", "(Ljava/lang/String;)Z") => Op::Number(1),
        (ElContext, "getImportHandler", "()Ljakarta/el/ImportHandler;") => Op::El(Operation::Import(imports::Action::Handler)),
        (ElImportHandler, "<init>", "()V") => Op::El(Operation::Import(imports::Action::Init)),
        (ElImportHandler, "importPackage", "(Ljava/lang/String;)V") => Op::El(Operation::Import(imports::Action::Package)),
        (ElImportHandler, "importStatic" | "importClass", "(Ljava/lang/String;)V") => Op::El(Operation::Import(imports::Action::Register(name=="importStatic"))),
        (ElImportHandler, "resolveStatic" | "resolveClass", "(Ljava/lang/String;)Ljava/lang/Class;") => Op::El(Operation::Import(imports::Action::Resolve(name=="resolveStatic"))),
        (ElClass, "<init>", "(Ljava/lang/Class;)V") => Op::StoreFields { start: 0, count: 1 },
        (ElClass, "getKlass", "()Ljava/lang/Class;") => Op::Field(0),
        (ElBeanNameResolver, "isNameResolved" | "canCreateBean", "(Ljava/lang/String;)Z") => Op::Number(0),
        (ElBeanNameResolver, "isReadOnly", "(Ljava/lang/String;)Z") => Op::Number(1),
        (ElBeanNameResolver, "getBean", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::Null,
        (ElBeanNameResolver, "setBeanValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::El(Operation::ReadOnlyBean),
        (ElTypeConverter | ElBeanNameResolver, "<init>", "()V") => Op::Noop,
        (ElTypeConverter, "getValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::Null,
        (ElTypeConverter, "getType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;") => Op::Null,
        (ElTypeConverter, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V") => Op::Noop,
        (ElTypeConverter, "isReadOnly", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z") => Op::Number(0),
        (ElTypeConverter, "getCommonPropertyType", "(Ljakarta/el/ELContext;Ljava/lang/Object;)Ljava/lang/Class;") => Op::Null,
        (ElTypeConverter, "convertToType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => Op::Abstract,
        (ElLambdaExpression, "<init>", "(Ljava/util/List;Ljakarta/el/ValueExpression;)V") => Op::StoreFields { start: 0, count: 2 },
        (ElLambdaExpression, "setELContext", "(Ljakarta/el/ELContext;)V") => Op::StoreFields { start: 2, count: 1 },
        (ElLambdaExpression, "invoke", "([Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Lambda(false)),
        (ElLambdaExpression, "invoke", "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Lambda(true)),
        (ElContextEvent, "<init>", "(Ljakarta/el/ELContext;)V") => Op::EventConstructor,
        (ElContextEvent, "getELContext", "()Ljakarta/el/ELContext;") => Op::El(Operation::EventContext),
        (ElContextListener, "contextCreated", "(Ljakarta/el/ELContextEvent;)V") => Op::Abstract,
        (ElContext, "<init>", "()V") => Op::Noop,
        (ElContext, "setPropertyResolved", "(Z)V") => Op::StoreFields { start: 0, count: 1 },
        (ElContext, "setPropertyResolved", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Op::El(Operation::Resolved),
        (ElContext, "isPropertyResolved", "()Z") => Op::Field(0),
        (ElContext, "putContext", "(Ljava/lang/Class;Ljava/lang/Object;)V") => Op::El(Operation::PutContext),
        (ElContext, "getContext", "(Ljava/lang/Class;)Ljava/lang/Object;") => Op::El(Operation::GetContext),
        (ElContext, "convertToType", "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => Op::El(Operation::ContextConversion),
        (ElContext, "getELResolver", "()Ljakarta/el/ELResolver;") => Op::Abstract,
        (ElContext, "getFunctionMapper", "()Ljakarta/el/FunctionMapper;") => Op::Abstract,
        (ElContext, "getLocale", "()Ljava/util/Locale;") => Op::Field(1),
        (ElContext, "setLocale", "(Ljava/util/Locale;)V") => Op::StoreFields { start: 1, count: 1 },
        (ElContext, "getVariableMapper", "()Ljakarta/el/VariableMapper;") => Op::Abstract,
        (ElContext, "addEvaluationListener", "(Ljakarta/el/EvaluationListener;)V") => Op::El(Operation::AddEvaluationListener),
        (ElContext, "getEvaluationListeners", "()Ljava/util/List;") => Op::El(Operation::GetEvaluationListeners),
        (ElContext, "notifyBeforeEvaluation", "(Ljava/lang/String;)V") => Op::El(Operation::NotifyBeforeEvaluation),
        (ElContext, "notifyAfterEvaluation", "(Ljava/lang/String;)V") => Op::El(Operation::NotifyAfterEvaluation),
        (ElContext, "notifyPropertyResolved", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Op::El(Operation::NotifyPropertyResolved),
        (ElContext, "isLambdaArgument", "(Ljava/lang/String;)Z") => Op::El(Operation::IsLambdaArgument),
        (ElContext, "getLambdaArgument", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::El(Operation::GetLambdaArgument),
        (ElContext, "enterLambdaScope", "(Ljava/util/Map;)V") => Op::El(Operation::EnterLambdaScope),
        (ElContext, "exitLambdaScope", "()V") => Op::El(Operation::ExitLambdaScope),
        (ElResolver | JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "<init>", "()V") => Op::Noop,
        (ElIndex, "findBeanMethod", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/reflect/Method;") => Op::ElResolverMethod(Resolver(class)),
        (ElIndex, "findStaticMember", "(ZLjava/lang/Class;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::ElResolverMethod(Resolver(class)),
        (ElIndex, "stringArgument", "(Ljava/lang/Object;)Ljava/lang/String;") => Op::El(Operation::StringArgument),
        (ElIndex, "substringIndex", "(Ljava/lang/Object;Ljava/lang/String;)I") => Op::El(Operation::SubstringIndex),
        (ElIndex, "integerArgument", "(Ljava/lang/Object;)I") => Op::El(Operation::NumericArgument(Primitive::Int)),
        (ElIndex, "byteArgument", "(Ljava/lang/Object;)B") => Op::El(Operation::NumericArgument(Primitive::Byte)),
        (ElIndex, "shortArgument", "(Ljava/lang/Object;)S") => Op::El(Operation::NumericArgument(Primitive::Short)),
        (ElIndex, "charArgument", "(Ljava/lang/Object;)C") => Op::El(Operation::NumericArgument(Primitive::Char)),
        (ElIndex, "longArgument", "(Ljava/lang/Object;)J") => Op::El(Operation::NumericArgument(Primitive::Long)),
        (ElIndex, "floatArgument", "(Ljava/lang/Object;)F") => Op::El(Operation::NumericArgument(Primitive::Float)),
        (ElIndex, "doubleArgument", "(Ljava/lang/Object;)D") => Op::El(Operation::NumericArgument(Primitive::Double)),
        (ElIndex, "coerce", "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => Op::El(Operation::Coerce),
        (ElIndex, "tryAssign", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z") => Op::ElResolverMethod(Resolver(class)),
        (ElIndex, "position", "(Ljava/lang/Object;)I") => Op::ElResolverMethod(Resolver(class)),
        (ElMapResolver | ElListResolver | ElArrayResolver | ElBeanResolver, "<init>", "(Z)V") => Op::StoreFields { start: 0, count: 1 },
        (ElBeanNameELResolver, "<init>", "(Ljakarta/el/BeanNameResolver;)V") => Op::StoreFields { start: 0, count: 1 },
        (ElCompositeResolver, "add", "(Ljakarta/el/ELResolver;)V") => Op::ElResolverMethod(Resolver(class)),
        (JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanNameELResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "getValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::ElResolverMethod(Resolver(class)),
        (ElBeanResolver | ElStaticFieldResolver | ElOptionalResolver | ElCompositeResolver, "invoke", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::ElResolverMethod(Resolver(class)),
        (JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanNameELResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "getType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;") => Op::ElResolverMethod(Resolver(class)),
        (JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanNameELResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V") => Op::ElResolverMethod(Resolver(class)),
        (JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanNameELResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "isReadOnly", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z") => Op::ElResolverMethod(Resolver(class)),
        (JspImplicitResolver | JspImportResolver | JspScopedResolver | JspNotFoundResolver | ElMapResolver | ElListResolver | ElArrayResolver | ElBundleResolver | ElBeanNameELResolver | ElBeanResolver | ElStaticFieldResolver | ElRecordResolver | ElOptionalResolver | ElCompositeResolver, "getCommonPropertyType", "(Ljakarta/el/ELContext;Ljava/lang/Object;)Ljava/lang/Class;") => Op::ElResolverMethod(Resolver(class)),
        (ElOptionalResolver | ElCompositeResolver, "convertToType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => Op::ElResolverMethod(Resolver(class)),
        (ElResolver, "getValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::Abstract,
        (ElResolver, "invoke", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::Null,
        (ElResolver, "getType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;") => Op::Abstract,
        (ElResolver, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V") => Op::Abstract,
        (ElResolver, "isReadOnly", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z") => Op::Abstract,
        (ElResolver, "getCommonPropertyType", "(Ljakarta/el/ELContext;Ljava/lang/Object;)Ljava/lang/Class;") => Op::Abstract,
        (ElResolver, "convertToType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => Op::El(Operation::ConvertToType),
        (ElEvaluationListener, "<init>", "()V") => Op::Noop,
        (ElEvaluationListener, "beforeEvaluation", "(Ljakarta/el/ELContext;Ljava/lang/String;)V") => Op::Noop,
        (ElEvaluationListener, "afterEvaluation", "(Ljakarta/el/ELContext;Ljava/lang/String;)V") => Op::Noop,
        (ElEvaluationListener, "propertyResolved", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)V") => Op::Noop,
        (ElFunctionMapper, "<init>", "()V") => Op::Noop,
        (ElFunctionMapper, "resolveFunction", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/reflect/Method;") => Op::Abstract,
        (ElFunctionMapper, "mapFunction", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/reflect/Method;)V") => Op::Noop,
        (ElVariableMapper, "<init>", "()V") => Op::Noop,
        (ElVariableMapper, "resolveVariable", "(Ljava/lang/String;)Ljakarta/el/ValueExpression;") => Op::Abstract,
        (ElVariableMapper, "setVariable", "(Ljava/lang/String;Ljakarta/el/ValueExpression;)Ljakarta/el/ValueExpression;") => Op::Abstract,
        (ElFactory | ElFactoryImpl, "<init>", "()V") => Op::Noop,
        (ElFactory, "newInstance", "()Ljakarta/el/ExpressionFactory;") => Op::El(Operation::Factory(factory::Action::Create)),
        (ElFactory, "newInstance", "(Ljava/util/Properties;)Ljakarta/el/ExpressionFactory;") => Op::El(Operation::Factory(factory::Action::Configured)),
        (ElFactory, "getInitFunctionMap", "()Ljava/util/Map;") => Op::Null,
        (ElFactory, "getStreamELResolver", "()Ljakarta/el/ELResolver;") => Op::Null,
        (ElFactory | ElFactoryImpl, "coerceToType", "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;") => if class == ElFactory { Op::Abstract } else { Op::El(Operation::Factory(factory::Action::Convert)) },
        (ElFactory | ElFactoryImpl, "createValueExpression", "(Ljava/lang/Object;Ljava/lang/Class;)Ljakarta/el/ValueExpression;") => if class == ElFactory { Op::Abstract } else { Op::El(Operation::Factory(factory::Action::Literal)) },
        (ElFactory | ElFactoryImpl, "createValueExpression", "(Ljakarta/el/ELContext;Ljava/lang/String;Ljava/lang/Class;)Ljakarta/el/ValueExpression;") => if class == ElFactory { Op::Abstract } else { Op::El(Operation::Dynamic(dynamic::Action::CreateValue)) },
        (ElFactory | ElFactoryImpl, "createMethodExpression", "(Ljakarta/el/ELContext;Ljava/lang/String;Ljava/lang/Class;[Ljava/lang/Class;)Ljakarta/el/MethodExpression;") => if class == ElFactory { Op::Abstract } else { Op::El(Operation::Dynamic(dynamic::Action::CreateMethod)) },
        (ElProcessor, "<init>", "()V") => Op::El(Operation::Processor(processor::Action::Init)),
        (ElProcessor, "getELManager", "()Ljakarta/el/ELManager;") => Op::Field(0),
        (ElProcessor, "eval", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::El(Operation::Processor(processor::Action::Eval)),
        (ElProcessor, "getValue", "(Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/Object;") => Op::El(Operation::Processor(processor::Action::GetValue)),
        (ElProcessor, "setValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::El(Operation::Processor(processor::Action::SetValue)),
        (ElProcessor, "setVariable", "(Ljava/lang/String;Ljava/lang/String;)V") => Op::El(Operation::Processor(processor::Action::SetVariable)),
        (ElProcessor, "defineBean", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::El(Operation::Processor(processor::Action::DefineBean)),
        (ElProcessor, "defineFunction", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/reflect/Method;)V") => Op::El(Operation::Processor(processor::Action::DefineFunctionMethod)),
        (ElProcessor, "defineFunction", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Op::El(Operation::Processor(processor::Action::DefineFunctionName)),
        (ElValueImpl, "getExpressionString", "()Ljava/lang/String;") => Op::Field(0),
        (ElValueImpl, "getExpectedType", "()Ljava/lang/Class;") => Op::Field(1),
        (ElValueImpl, "isLiteralText", "()Z") => Op::Field(3),
        (ElValueImpl, "getValue", "(Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Dynamic(dynamic::Action::ValueGet)),
        (ElValueImpl, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;)V") => Op::El(Operation::Dynamic(dynamic::Action::ValueSet)),
        (ElValueImpl, "isReadOnly", "(Ljakarta/el/ELContext;)Z") => Op::El(Operation::Dynamic(dynamic::Action::ValueIsReadOnly)),
        (ElValueImpl, "getType", "(Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::El(Operation::Dynamic(dynamic::Action::ValueGetType)),
        (ElValueImpl, "getValueReference", "(Ljakarta/el/ELContext;)Ljakarta/el/ValueReference;") => Op::El(Operation::Dynamic(dynamic::Action::ValueGetRef)),
        (ElValueImpl, "equals", "(Ljava/lang/Object;)Z") => Op::El(Operation::Dynamic(dynamic::Action::ValueEquals)),
        (ElValueImpl, "hashCode", "()I") => Op::El(Operation::Dynamic(dynamic::Action::ValueHash)),
        (ElMethodImpl, "getExpressionString", "()Ljava/lang/String;") => Op::Field(0),
        (ElMethodImpl, "isLiteralText", "()Z") => Op::Field(4),
        (ElMethodImpl, "isParametersProvided", "()Z") => Op::Field(5),
        (ElMethodImpl, "invoke", "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Dynamic(dynamic::Action::MethodInvoke)),
        (ElMethodImpl, "getMethodInfo", "(Ljakarta/el/ELContext;)Ljakarta/el/MethodInfo;") => Op::El(Operation::Dynamic(dynamic::Action::MethodGetInfo)),
        (ElMethodImpl, "getMethodReference", "(Ljakarta/el/ELContext;)Ljakarta/el/MethodReference;") => Op::El(Operation::Dynamic(dynamic::Action::MethodGetRef)),
        (ElMethodImpl, "equals", "(Ljava/lang/Object;)Z") => Op::El(Operation::Dynamic(dynamic::Action::MethodEquals)),
        (ElMethodImpl, "hashCode", "()I") => Op::El(Operation::Dynamic(dynamic::Action::MethodHash)),
        (ElNode, "equals", "(Ljava/lang/Object;)Z") => Op::El(Operation::Dynamic(dynamic::Action::NodeEquals)),
        (ElNode, "hashCode", "()I") => Op::El(Operation::Dynamic(dynamic::Action::NodeHash)),
        (ElParser, "skipWs", "()V") => Op::El(Operation::Parse(parser::Action::SkipWs)),
        (ElParser, "peek", "()I") => Op::El(Operation::Parse(parser::Action::Peek)),
        (ElParser, "matchKw", "(Ljava/lang/String;)Z") => Op::El(Operation::Parse(parser::Action::MatchKw)),
        (ElParser, "match2", "(II)Z") => Op::El(Operation::Parse(parser::Action::Match2)),
        (ElParser, "match1Not", "(II)Z") => Op::El(Operation::Parse(parser::Action::Match1Not)),
        (ElParser, "readIdent", "()Ljava/lang/String;") => Op::El(Operation::Parse(parser::Action::ReadIdent)),
        (ElParser, "parseTemplate", "(Z)Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseTemplate)),
        (ElParser, "parseArgs", "()Ljava/util/ArrayList;") => Op::El(Operation::Parse(parser::Action::ParseArgs)),
        (ElParser, "parseExpr", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseExpr)),
        (ElParser, "parseAssign", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseAssign)),
        (ElParser, "parseTernary", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseTernary)),
        (ElParser, "parseOr", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseOr)),
        (ElParser, "parseAnd", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseAnd)),
        (ElParser, "parseEq", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseEq)),
        (ElParser, "parseRel", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseRel)),
        (ElParser, "parseConcat", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseConcat)),
        (ElParser, "parseAdd", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseAdd)),
        (ElParser, "parseMul", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseMul)),
        (ElParser, "parseUnary", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseUnary)),
        (ElParser, "parsePostfix", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParsePostfix)),
        (ElParser, "parsePrimary", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParsePrimary)),
        (ElParser, "parseParen", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseParen)),
        (ElParser, "parseString", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseString)),
        (ElParser, "parseNumber", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseNumber)),
        (ElParser, "parseList", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseList)),
        (ElParser, "parseBrace", "()Lunjw/internal/ElNode;") => Op::El(Operation::Parse(parser::Action::ParseBrace)),
        (ElEval, "eval", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::Eval)),
        (ElEval, "evalMessage", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalMessage)),
        (ElEval, "evalComposite", "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/String;") => Op::El(Operation::Eval(eval::Action::EvalComposite)),
        (ElEval, "evalIdent", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalIdent)),
        (ElEval, "evalProperty", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalProperty)),
        (ElEval, "evalMethodCall", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalMethodCall)),
        (ElEval, "evalCall", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalCall)),
        (ElEval, "evalFunc", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalFunc)),
        (ElEval, "invokeStatic", "(Ljakarta/el/ELContext;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::InvokeStatic)),
        (ElEval, "evalArgs", "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalArgs)),
        (ElEval, "evalList", "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalList)),
        (ElEval, "evalSet", "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalSet)),
        (ElEval, "evalMap", "(Ljava/util/ArrayList;Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::EvalMap)),
        (ElEval, "setTarget", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;Ljava/lang/Object;)V") => Op::El(Operation::Eval(eval::Action::SetTarget)),
        (ElEval, "isReadOnly", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Z") => Op::El(Operation::Eval(eval::Action::IsReadOnly)),
        (ElEval, "getType", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::El(Operation::Eval(eval::Action::GetType)),
        (ElEval, "getValueRef", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljakarta/el/ValueReference;") => Op::El(Operation::Eval(eval::Action::GetValueRef)),
        (ElEval, "invokeMethod", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;Ljava/lang/Class;[Ljava/lang/Class;[Ljava/lang/Object;Z)Ljava/lang/Object;") => Op::El(Operation::Eval(eval::Action::InvokeMethod)),
        (ElEval, "getMethodInfo", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;Ljava/lang/Class;[Ljava/lang/Class;Z)Ljakarta/el/MethodInfo;") => Op::El(Operation::Eval(eval::Action::GetMethodInfo)),
        (ElEval, "getMethodRef", "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;Ljava/lang/Class;[Ljava/lang/Class;Z)Ljakarta/el/MethodReference;") => Op::El(Operation::Eval(eval::Action::GetMethodRef)),
        (ElEval, "toBool", "(Ljava/lang/Object;Ljakarta/el/ELContext;)Z") => Op::El(Operation::Ops(ops::Action::ToBool)),
        (ElEval, "isFloat", "(Ljava/lang/Object;)Z") => Op::El(Operation::Ops(ops::Action::IsFloat)),
        (ElEval, "toBigDecimal", "(Ljava/lang/Object;)Ljava/math/BigDecimal;") => Op::El(Operation::Ops(ops::Action::ToBigDecimal)),
        (ElEval, "toBigInteger", "(Ljava/lang/Object;)Ljava/math/BigInteger;") => Op::El(Operation::Ops(ops::Action::ToBigInteger)),
        (ElEval, "evalNeg", "(Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Ops(ops::Action::EvalNeg)),
        (ElEval, "evalEmpty", "(Ljava/lang/Object;)Z") => Op::El(Operation::Ops(ops::Action::EvalEmpty)),
        (ElEval, "evalArith", "(ILjava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::El(Operation::Ops(ops::Action::EvalArith)),
        (ElEval, "compareNumbers", "(Ljava/lang/Object;Ljava/lang/Object;Z)I") => Op::El(Operation::Ops(ops::Action::CompareNumbers)),
        (ElEval, "evalEq", "(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/el/ELContext;)Z") => Op::El(Operation::Ops(ops::Action::EvalEq)),
        (ElEval, "evalCompare", "(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/el/ELContext;)I") => Op::El(Operation::Ops(ops::Action::EvalCompare)),
        (ElEval, "findFunction", "(Ljava/lang/Class;Ljava/lang/String;Ljakarta/el/ELContext;)Ljava/lang/reflect/Method;") => Op::El(Operation::Processor(processor::Action::FindFunction)),
        (ElEval, "resolveType", "(Ljava/lang/String;Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::El(Operation::Processor(processor::Action::ResolveType)),
        (ElLiteral, "getExpressionString", "()Ljava/lang/String;") => Op::El(Operation::Factory(factory::Action::Text)),
        (ElLiteral, "getExpectedType", "()Ljava/lang/Class;") => Op::Field(1),
        (ElLiteral, "getValue", "(Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::El(Operation::Factory(factory::Action::Value)),
        (ElLiteral, "getType", "(Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::El(Operation::Factory(factory::Action::Type)),
        (ElLiteral, "isReadOnly", "(Ljakarta/el/ELContext;)Z") => Op::El(Operation::Factory(factory::Action::ReadOnly)),
        (ElLiteral, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;)V") => Op::El(Operation::Factory(factory::Action::Write)),
        (ElLiteral, "isLiteralText", "()Z") => Op::El(Operation::Factory(factory::Action::IsLiteral)),
        (ElLiteral, "equals", "(Ljava/lang/Object;)Z") => Op::El(Operation::Factory(factory::Action::Equal)),
        (ElLiteral, "hashCode", "()I") => Op::El(Operation::Factory(factory::Action::Hash)),
        (ElExpression, "<init>", "()V") => Op::Noop,
        (ElExpression, "getExpressionString", "()Ljava/lang/String;") => Op::Abstract,
        (ElExpression, "equals", "(Ljava/lang/Object;)Z") => Op::Abstract,
        (ElExpression, "hashCode", "()I") => Op::Abstract,
        (ElExpression, "isLiteralText", "()Z") => Op::Abstract,
        (ElMethodExpression, "<init>", "()V") => Op::Noop,
        (ElMethodExpression, "getMethodInfo", "(Ljakarta/el/ELContext;)Ljakarta/el/MethodInfo;") => Op::Abstract,
        (ElMethodExpression, "invoke", "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;") => Op::Abstract,
        (ElMethodExpression, "isParametersProvided", "()Z") => Op::Number(0),
        (ElMethodExpression, "getMethodReference", "(Ljakarta/el/ELContext;)Ljakarta/el/MethodReference;") => Op::El(Operation::Reference),
        (ElValueExpression, "<init>", "()V") => Op::Noop,
        (ElValueExpression, "getValue", "(Ljakarta/el/ELContext;)Ljava/lang/Object;") => Op::Abstract,
        (ElValueExpression, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;)V") => Op::Abstract,
        (ElValueExpression, "isReadOnly", "(Ljakarta/el/ELContext;)Z") => Op::Abstract,
        (ElValueExpression, "getType", "(Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::Abstract,
        (ElValueExpression, "getExpectedType", "()Ljava/lang/Class;") => Op::Abstract,
        (ElValueExpression, "getValueReference", "(Ljakarta/el/ELContext;)Ljakarta/el/ValueReference;") => Op::El(Operation::Reference),
        (ElValueReference, "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Op::StoreFields { start: 0, count: 2 },
        (ElValueReference | ElMethodReference, "getBase", "()Ljava/lang/Object;") => Op::Field(0),
        (ElValueReference, "getProperty", "()Ljava/lang/Object;") => Op::Field(1),
        (ElMethodInfo, "<init>", "(Ljava/lang/String;Ljava/lang/Class;[Ljava/lang/Class;)V") => Op::StoreFields { start: 0, count: 3 },
        (ElMethodInfo, "getName", "()Ljava/lang/String;") => Op::Field(0),
        (ElMethodInfo, "getReturnType", "()Ljava/lang/Class;") => Op::Field(1),
        (ElMethodInfo, "getParamTypes", "()[Ljava/lang/Class;") => Op::Field(2),
        (ElMethodReference, "<init>", "(Ljava/lang/Object;Ljakarta/el/MethodInfo;[Ljava/lang/annotation/Annotation;[Ljava/lang/Object;)V") => Op::StoreFields { start: 0, count: 4 },
        (ElMethodReference, "getMethodInfo", "()Ljakarta/el/MethodInfo;") => Op::Field(1),
        (ElMethodReference, "getAnnotations", "()[Ljava/lang/annotation/Annotation;") => Op::Field(2),
        (ElMethodReference, "getEvaluatedParameters", "()[Ljava/lang/Object;") => Op::Field(3),
        (ElMethodInfo | ElMethodReference, "equals", "(Ljava/lang/Object;)Z") => Op::ElMetadata { reference: class == ElMethodReference, hash: false },
        (ElMethodInfo | ElMethodReference, "hashCode", "()I") => Op::ElMetadata { reference: class == ElMethodReference, hash: true },
}
