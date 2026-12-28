//! A standalone context has its own resolver chain. A wrapping context
//! shares the delegate's mappers and context map, but owns its local beans.
use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::concat::word;

const STANDARD: Builtin = Builtin::Servlet(ElStandardContext);
const COMPOSITE: Builtin = Builtin::Servlet(ElCompositeResolver);
const FACTORY: Builtin = Builtin::Servlet(ElFactory);
const MANAGER: Builtin = Builtin::Servlet(ElManager);
const ADD: &str = "(Ljakarta/el/ELResolver;)V";
const VARIABLES: &str = "()Ljakarta/el/VariableMapper;";
const FUNCTIONS: &str = "()Ljakarta/el/FunctionMapper;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

// ELContext occupies the first six fields.
const WRAPPED: u32 = 6;
const VARS: u32 = 7;
const FUNCS: u32 = 8;
const CHAIN: u32 = 9;
const CUSTOM: u32 = 10;
pub(in crate::wasm::bytecode) const BEANS: u32 = 11;

fn init<R: Read + Seek>(
    class: u32,
    wrapped: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, l, c);
    if wrapped {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(1),
            set(class, WRAPPED),
        ]);
        for (slot, method, desc) in [
            (VARS, "getVariableMapper", VARIABLES),
            (FUNCS, "getFunctionMapper", FUNCTIONS),
        ] {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                W::Call(virtual_call(CONTEXT, method, desc, l)?),
                set(class, slot),
            ]);
        }
    } else {
        for (slot, mapper) in [(VARS, PageVariables), (FUNCS, ElFunctions)] {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::StructNewDefault(l.builtin_instance(Builtin::Servlet(mapper))),
                set(class, slot),
            ]);
        }
        c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                FACTORY,
                "getInitFunctionMap",
                "()Ljava/util/Map;",
                l,
            )?),
            W::LocalTee(2),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        let functions = l.classes.load_builtin(Builtin::Servlet(ElFunctions));
        c.extend(get(class, FUNCS, 0));
        let (map, ctor) = collections::constructor(
            class,
            Builtin::Collections(C::HashMap),
            "(Ljava/util/Map;)V",
            l,
        )?;
        c.extend([
            cast(functions),
            W::StructNewDefault(map),
            W::LocalTee(3),
            W::LocalGet(2),
            W::Call(ctor),
            W::LocalGet(3),
            set(functions, 0),
            W::End,
        ]);
    }
    for slot in [CHAIN, CUSTOM] {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::StructNewDefault(l.builtin_instance(COMPOSITE)),
            set(class, slot),
        ]);
    }
    let add = virtual_call(COMPOSITE, "add", ADD, l)?;
    c.extend(get(class, CHAIN, 0));
    collection(class, BEANS, C::HashMap, l, c)?;
    c.extend([
        W::StructNew(l.builtin_instance(Builtin::Servlet(ElLocalBeans))),
        W::StructNew(l.builtin_instance(Builtin::Servlet(ElBeanNameELResolver))),
        W::Call(add),
    ]);
    c.extend(get(class, CHAIN, 0));
    c.extend(get(class, CUSTOM, 0));
    c.push(W::Call(add));
    if wrapped {
        c.extend(get(class, CHAIN, 0));
        c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                CONTEXT,
                "getELResolver",
                "()Ljakarta/el/ELResolver;",
                l,
            )?),
            W::Call(add),
        ]);
    } else {
        c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                FACTORY,
                "getStreamELResolver",
                "()Ljakarta/el/ELResolver;",
                l,
            )?),
            W::LocalTee(2),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        c.extend(get(class, CHAIN, 0));
        c.extend([W::LocalGet(2), W::Call(add), W::End]);
        property_resolvers(class, 0, add, l, c)?;
    }
    Ok(())
}

// evalMessage reads its bindings directly and never resolves functions,
// imports or methods. No variable mapper, custom chain or factory is needed.
// Leave the bindings map in the caller's scratch local for population.
pub(in crate::wasm::bytecode) fn message_context<R: Read + Seek>(
    caller: u32,
    context: u32,
    bindings: u32,
    locale: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = l.builtin_instance(STANDARD);
    let (map, init) = collections::constructor(caller, Builtin::Collections(C::HashMap), "()V", l)?;
    c.extend([
        W::StructNewDefault(map),
        W::LocalTee(bindings),
        W::Call(init),
        W::StructNewDefault(class),
        W::LocalTee(context),
        cast(class),
        W::LocalGet(locale),
        set(class, 1), // ELContext.locale
        W::LocalGet(context),
        cast(class),
        W::LocalGet(bindings),
        set(class, BEANS),
        W::LocalGet(context),
        cast(class),
        W::StructNewDefault(l.builtin_instance(COMPOSITE)),
        set(class, CHAIN),
    ]);
    let add = virtual_call(COMPOSITE, "add", ADD, l)?;
    property_resolvers(class, context, add, l, c)
}

fn property_resolvers<R: Read + Seek>(
    class: u32,
    context: u32,
    add: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for ty in [
        ElStaticFieldResolver,
        ElMapResolver,
        ElBundleResolver,
        ElListResolver,
        ElArrayResolver,
        ElRecordResolver,
        ElBeanResolver,
    ] {
        c.extend(get(class, CHAIN, context));
        c.extend([
            W::StructNewDefault(l.builtin_instance(Builtin::Servlet(ty))),
            W::Call(add),
        ]);
    }
    Ok(())
}

fn manager<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if name == "getExpressionFactory" {
        return provider::manager(class, l, c);
    }
    if matches!(name, "getELContext" | "setELContext") {
        let create = name == "getELContext";
        let old = if create { 1 } else { 2 };
        c.extend(get(class, 0, 0));
        c.push(W::LocalSet(old));
        if create {
            c.extend([
                W::LocalGet(old),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(old),
                W::Return,
                W::End,
            ]);
        }
        let ctor = if create {
            "(Ljakarta/el/ExpressionFactory;)V"
        } else {
            "(Ljakarta/el/ELContext;)V"
        };
        let (context, init) = collections::constructor(class, STANDARD, ctor, l)?;
        c.extend([W::StructNewDefault(context), W::LocalTee(old + 1)]);
        c.push(if create {
            W::Call(static_call(
                class,
                MANAGER,
                "getExpressionFactory",
                "()Ljakarta/el/ExpressionFactory;",
                l,
            )?)
        } else {
            W::LocalGet(1)
        });
        c.extend([
            W::Call(init),
            W::LocalGet(0),
            cast(class),
            W::LocalGet(old + 1),
            set(class, 0),
            W::LocalGet(if create { old + 1 } else { old }),
        ]);
        return Ok(vec![PAYLOAD; 2]);
    }
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            MANAGER,
            "getELContext",
            "()Ljakarta/el/StandardELContext;",
            l,
        )?),
    ]);
    match name {
        "defineBean" => {
            let standard = l.classes.load_builtin(STANDARD);
            c.extend([
                cast(standard),
                W::StructGet {
                    struct_type_index: standard,
                    field_index: BEANS,
                },
                W::LocalSet(3),
                W::LocalGet(2),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(3),
                W::LocalGet(1),
                W::Call(virtual_call(MAP, "remove", GET, l)?),
                W::Return,
                W::End,
                W::LocalGet(3),
                W::LocalGet(1),
                W::LocalGet(2),
                W::Call(virtual_call(MAP, "put", PUT, l)?),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        "addEvaluationListener" => c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(CONTEXT, name, desc, l)?),
        ]),
        "addBeanNameResolver" | "addELResolver" => {
            c.push(W::LocalGet(1));
            if name == "addBeanNameResolver" {
                c.push(W::StructNew(
                    l.builtin_instance(Builtin::Servlet(ElBeanNameELResolver)),
                ));
            }
            c.push(W::Call(virtual_call(STANDARD, "addELResolver", ADD, l)?));
        }
        "setVariable" => c.extend([
            W::Call(virtual_call(STANDARD, "getVariableMapper", VARIABLES, l)?),
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::Servlet(ElVariableMapper),
                name,
                "(Ljava/lang/String;Ljakarta/el/ValueExpression;)Ljakarta/el/ValueExpression;",
                l,
            )?),
            W::Drop,
        ]),
        "mapFunction" => c.extend([
            W::Call(virtual_call(STANDARD, "getFunctionMapper", FUNCTIONS, l)?),
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(virtual_call(
                Builtin::Servlet(ElFunctionMapper),
                name,
                desc,
                l,
            )?),
        ]),
        "importClass" | "importStatic" | "importPackage" => c.extend([
            W::Call(virtual_call(
                CONTEXT,
                "getImportHandler",
                "()Ljakarta/el/ImportHandler;",
                l,
            )?),
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Servlet(ElImportHandler),
                name,
                desc,
                l,
            )?),
        ]),
        _ => unreachable!(),
    }
    Ok(vec![])
}

pub(in super::super) fn emit<R: Read + Seek>(
    ty: Class,
    class: u32,
    method: &MethodRef,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let name = method.name.as_str();
    let desc = method.descriptor.as_str();
    match ty {
        ElManager => return manager(class, name, desc, l, c),
        ElStandardContext if name == "<init>" => {
            init(class, desc == "(Ljakarta/el/ELContext;)V", l, c)?;
            return Ok(vec![PAYLOAD; 2]);
        }
        ElStandardContext if name == "addELResolver" => {
            c.extend(get(class, CUSTOM, 0));
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(COMPOSITE, "add", ADD, l)?),
            ]);
        }
        ElStandardContext => {
            let put = name == "putContext";
            c.extend(get(class, WRAPPED, 0));
            c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            c.extend(get(class, WRAPPED, 0));
            c.push(W::LocalGet(1));
            if put {
                c.push(W::LocalGet(2));
            }
            c.extend([
                W::Call(virtual_call(CONTEXT, name, desc, l)?),
                W::Return,
                W::End,
            ]);
            return (if put {
                Operation::PutContext
            } else {
                Operation::GetContext
            })
            .emit(class, l, c);
        }
        ElLocalBeans => {
            c.extend(get(class, 0, 0));
            c.push(W::LocalGet(1));
            match name {
                "isNameResolved" => c.push(W::Call(virtual_call(
                    MAP,
                    "containsKey",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?)),
                "getBean" => c.push(W::Call(virtual_call(MAP, "get", GET, l)?)),
                "setBeanValue" => c.extend([
                    W::LocalGet(2),
                    W::Call(virtual_call(MAP, "put", PUT, l)?),
                    W::Drop,
                ]),
                _ => unreachable!(),
            }
        }
        ElFunctions => {
            let join = virtual_call(
                Builtin::String,
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;",
                l,
            )?;
            let text = static_call(
                class,
                Builtin::String,
                "valueOf",
                "(Ljava/lang/Object;)Ljava/lang/String;",
                l,
            )?;
            let key = if name == "resolveFunction" { 3 } else { 4 };
            c.extend([
                W::LocalGet(1),
                W::Call(text),
                W::Call(word(":", l)),
                W::Call(join),
                W::LocalGet(2),
                W::Call(text),
                W::Call(join),
                W::LocalSet(key),
            ]);
            if name == "mapFunction" {
                c.extend([W::LocalGet(3), W::RefIsNull, W::If(BlockType::Empty)]);
                collection(class, 0, C::HashMap, l, c)?;
                c.extend([
                    W::LocalGet(key),
                    W::Call(virtual_call(MAP, "remove", GET, l)?),
                    W::Drop,
                    W::Return,
                    W::End,
                ]);
            }
            collection(class, 0, C::HashMap, l, c)?;
            c.push(W::LocalGet(key));
            if name == "resolveFunction" {
                c.push(W::Call(virtual_call(MAP, "get", GET, l)?));
            } else {
                c.extend([
                    W::LocalGet(3),
                    W::Call(virtual_call(MAP, "put", PUT, l)?),
                    W::Drop,
                ]);
            }
            return Ok(vec![PAYLOAD]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
