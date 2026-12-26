//! JavaBeans executable statements and lazy, explicitly bindable expressions.
mod el;
use super::*;
use crate::java::classfile::{SYNTHETIC, VARARGS};
use crate::wasm::bytecode::{
    boxing::Primitive, concat::word, documents::nonnull, exceptions, link::NULL_REF,
};
use wasm_encoder::BlockType;

const OWNER: Builtin = Builtin::Beans(Statement);
const OBJECTS: &str = "[Ljava/lang/Object;";
const ARGS: &str = "()[Ljava/lang/Object;";
const INIT: &str = "(Ljava/lang/Object;Ljava/lang/String;[Ljava/lang/Object;)V";
const BOUND_INIT: &str =
    "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/String;[Ljava/lang/Object;)V";
const DESCRIBE: &str = "(Ljava/lang/Object;)Ljava/lang/String;";
const VALUE: u32 = 3;
const BOUND: u32 = 4;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init(bool),
    Field(u32),
    Execute(bool),
    Value,
    Bind,
    Invoke,
    Describe,
    Text(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Statement | Expression, "<init>", INIT) => Self::Init(false),
        (Expression, "<init>", BOUND_INIT) => Self::Init(true),
        (Statement, "getTarget", GET_OBJECT) => Self::Field(0),
        (Statement, "getMethodName", GET_STRING) => Self::Field(1),
        (Statement, "getArguments", ARGS) => Self::Field(2),
        (Statement, "execute", "()V") => Self::Execute(false),
        (Expression, "execute", "()V") => Self::Execute(true),
        (Expression, "getValue", GET_OBJECT) => Self::Value,
        (Expression, "setValue", SET_OBJECT) => Self::Bind,
        (Statement, "invoke", GET_OBJECT) => Self::Invoke,
        (Statement, "instanceName", DESCRIBE) => Self::Describe,
        (Statement, "toString", GET_STRING) => Self::Text(false),
        (Expression, "toString", GET_STRING) => Self::Text(true),
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let base = l.classes.load_builtin(OWNER);
        match self {
            Self::Init(bound) => {
                let target = 1 + u32::from(bound);
                c.extend(set(base, 0, W::LocalGet(target)));
                c.extend(set(base, 1, W::LocalGet(target + 1)));
                c.extend([
                    W::LocalGet(0),
                    cast(base),
                    W::LocalGet(target + 2),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::ArrayNewFixed {
                        array_type_index: l.classes.load(OBJECTS)?,
                        array_size: 0,
                    },
                    W::Else,
                    W::LocalGet(target + 2),
                    W::Call(l.object_clone()),
                    W::End,
                    W::StructSet {
                        struct_type_index: base,
                        field_index: 2,
                    },
                ]);
                if bound {
                    c.extend(set(class, VALUE, W::LocalGet(1)));
                    c.extend(set(class, BOUND, W::I32Const(1)));
                }
            }
            Self::Field(index) => {
                c.extend(get(base, index, 0));
                if index == 2 {
                    c.push(W::Call(l.object_clone()));
                }
            }
            Self::Bind => {
                c.extend(set(class, VALUE, W::LocalGet(1)));
                c.extend(set(class, BOUND, W::I32Const(1)));
            }
            Self::Execute(expression) => {
                if expression {
                    c.push(W::LocalGet(0));
                }
                c.extend([
                    W::LocalGet(0),
                    W::Call(
                        l.special_call(base, &reference(OWNER, "invoke", GET_OBJECT), false)?
                            .0,
                    ),
                ]);
                c.push(if expression {
                    W::Call(virtual_call(
                        Builtin::Beans(Expression),
                        "setValue",
                        SET_OBJECT,
                        l,
                    )?)
                } else {
                    W::Drop
                });
            }
            Self::Value => {
                c.extend(get(class, BOUND, 0));
                c.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::Call(
                        l.special_call(base, &reference(OWNER, "invoke", GET_OBJECT), false)?
                            .0,
                    ),
                    W::Call(virtual_call(
                        Builtin::Beans(Expression),
                        "setValue",
                        SET_OBJECT,
                        l,
                    )?),
                    W::End,
                ]);
                c.extend(get(class, VALUE, 0));
            }
            Self::Invoke => return invoke(base, l, c),
            Self::Describe => {
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Call(word("null", l)),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(l.runtime_string())),
                    W::If(BlockType::Empty),
                    W::Call(word("\"", l)),
                    W::LocalGet(1),
                    W::Call(word("\"", l)),
                    W::Call(l.concatenate_strings(3)),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Object, "getClass", GET_CLASS, l)?),
                    // NameGenerator keeps nested binary names and uses an
                    // "Array" suffix for each dimension, including primitives.
                    W::LocalSet(1),
                    W::Call(word("", l)),
                    W::LocalSet(2),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Class, "isArray", "()Z", l)?),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getComponentType",
                        GET_CLASS,
                        l,
                    )?),
                    W::LocalSet(1),
                    W::LocalGet(2),
                    W::Call(word("Array", l)),
                    W::Call(l.concatenate_strings(2)),
                    W::LocalSet(2),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Class, "getName", GET_STRING, l)?),
                    W::LocalTee(1),
                    W::LocalGet(1),
                    W::I32Const(i32::from(b'.')),
                    W::Call(virtual_call(Builtin::String, "lastIndexOf", "(I)I", l)?),
                    W::I32Const(1),
                    W::I32Add,
                    W::Call(virtual_call(
                        Builtin::String,
                        "substring",
                        "(I)Ljava/lang/String;",
                        l,
                    )?),
                    W::LocalGet(2),
                    W::Call(l.concatenate_strings(2)),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Text(expression) => {
                let describe = l
                    .special_call(base, &reference(OWNER, "instanceName", DESCRIBE), false)?
                    .0;
                if expression {
                    c.extend(get(class, BOUND, 0));
                    c.extend([W::If(BlockType::Result(PAYLOAD)), W::LocalGet(0)]);
                    c.extend(get(class, VALUE, 0));
                    c.extend([
                        W::Call(describe),
                        W::Else,
                        W::Call(word("<unbound>", l)),
                        W::End,
                        W::Call(word("=", l)),
                        W::LocalGet(0),
                        W::Call(
                            l.special_call(base, &reference(OWNER, "toString", GET_STRING), false)?
                                .0,
                        ),
                        W::Call(l.concatenate_strings(3)),
                    ]);
                } else {
                    let array = l.classes.load(OBJECTS)?;
                    c.extend([
                        W::LocalGet(0),
                        W::LocalGet(0),
                        W::Call(virtual_call(OWNER, "getTarget", GET_OBJECT, l)?),
                        W::Call(describe),
                        W::Call(word(".", l)),
                        W::LocalGet(0),
                        W::Call(virtual_call(OWNER, "getMethodName", GET_STRING, l)?),
                        W::Call(call(
                            base,
                            Builtin::String,
                            "valueOf",
                            "(Ljava/lang/Object;)Ljava/lang/String;",
                            l,
                        )?),
                        W::Call(word("(", l)),
                        W::Call(l.concatenate_strings(4)),
                        W::LocalSet(1),
                        W::LocalGet(0),
                        W::Call(virtual_call(OWNER, "getArguments", ARGS, l)?),
                        W::LocalSet(2),
                        W::Block(BlockType::Empty),
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::BrIf(0),
                        W::Loop(BlockType::Empty),
                        W::LocalGet(3),
                        W::LocalGet(2),
                        cast(array),
                        W::ArrayLen,
                        W::I32GeU,
                        W::BrIf(1),
                        W::LocalGet(1),
                        W::LocalGet(3),
                        W::If(BlockType::Result(PAYLOAD)),
                        W::Call(word(", ", l)),
                        W::Else,
                        W::Call(word("", l)),
                        W::End,
                        W::LocalGet(0),
                        W::LocalGet(2),
                        cast(array),
                        W::LocalGet(3),
                        W::ArrayGet(array),
                        W::Call(describe),
                        W::Call(l.concatenate_strings(3)),
                        W::LocalSet(1),
                        W::LocalGet(3),
                        W::I32Const(1),
                        W::I32Add,
                        W::LocalSet(3),
                        W::Br(0),
                        W::End,
                        W::End,
                        W::LocalGet(1),
                        W::Call(word(");", l)),
                        W::Call(l.concatenate_strings(2)),
                    ]);
                    return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
                }
            }
        }
        Ok(vec![])
    }
}

const TARGET: u32 = 1;
const NAME: u32 = 2;
const ARGUMENTS: u32 = 3;
const TYPE: u32 = 4;
const MEMBERS: u32 = 5;
const MEMBER: u32 = 6;
const TYPES: u32 = 7;
const FORMAL: u32 = 8;
const ACTUAL: u32 = 9;
const BEST: u32 = 10;
const COUNT: u32 = 11;
const INDEX: u32 = 12;
const ARG: u32 = 13;
const USE_NEW: u32 = 14;
const USE_OLD: u32 = 15;
const AMBIGUOUS: u32 = 16;
const BEST_TYPES: u32 = 17;
const EXPAND: u32 = 18;
const HAS_VARARGS: u32 = 19;
const BEST_EXPANDED: u32 = 20;
const PREFIX_LEN: u32 = 21;
const RANK: u32 = PREFIX_LEN + 1;
const BEST_RANK: u32 = RANK + 1;

fn resolver_locals(first: u32) -> Vec<ValType> {
    let mut locals = vec![PAYLOAD; (COUNT - first) as usize];
    locals.extend([ValType::I32; (BEST_TYPES - COUNT) as usize]);
    locals.push(PAYLOAD);
    locals.extend([ValType::I32; (BEST_RANK - EXPAND + 1) as usize]);
    locals
}

fn invoke<R: Read + Seek>(
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = l.classes.load(OBJECTS)?;
    let class = l.classes.load_builtin(Builtin::Class);
    for (getter, desc, local) in [
        ("getTarget", GET_OBJECT, TARGET),
        ("getMethodName", GET_STRING, NAME),
        ("getArguments", ARGS, ARGUMENTS),
    ] {
        c.extend([
            W::LocalGet(0),
            W::Call(virtual_call(OWNER, getter, desc, l)?),
            W::LocalSet(local),
        ]);
    }
    for (local, msg) in [
        (TARGET, "target should not be null"),
        (NAME, "methodName should not be null"),
    ] {
        c.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::NullPointerException),
            W::Call(word(msg, l)),
            c,
        );
        c.push(W::End);
    }
    c.extend([
        W::LocalGet(ARGUMENTS),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 0,
        },
        W::LocalSet(ARGUMENTS),
        W::End,
        W::LocalGet(ARGUMENTS),
        cast(array),
        W::ArrayLen,
        W::LocalSet(COUNT),
        W::LocalGet(TARGET),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(TARGET),
        W::LocalSet(TYPE),
    ]);
    let equals = virtual_call(Builtin::String, "equals", EQUALS, l)?;
    c.extend([
        W::LocalGet(TARGET),
        W::Call(l.class_mirror(class).1),
        W::RefEq,
        W::LocalGet(NAME),
        W::Call(word("forName", l)),
        W::Call(equals),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    resolve_class(base, array, equals, l, c)?;
    c.extend([
        W::End,
        // Keep the original name in the Statement, but search static factories
        // and Class methods under newInstance if no constructor matches.
        W::LocalGet(NAME),
        W::Call(word("new", l)),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::Call(word("newInstance", l)),
        W::LocalSet(NAME),
        W::End,
        W::LocalGet(NAME),
        W::Call(word("newInstance", l)),
        W::Call(equals),
        W::If(BlockType::Empty),
    ]);
    // JavaBeans treats an array constructor's arguments as the initial
    // elements, including for primitive arrays. Array.set performs unboxing.
    let character = l.classes.load_builtin(Builtin::Wrapper(Primitive::Char));
    c.extend([
        W::LocalGet(TYPE),
        W::Call(virtual_call(Builtin::Class, "isArray", "()Z", l)?),
        W::If(BlockType::Empty),
        W::LocalGet(TYPE),
        W::Call(virtual_call(
            Builtin::Class,
            "getComponentType",
            GET_CLASS,
            l,
        )?),
        W::LocalGet(COUNT),
        W::Call(call(
            base,
            Builtin::ReflectArray,
            "newInstance",
            "(Ljava/lang/Class;I)Ljava/lang/Object;",
            l,
        )?),
        W::LocalSet(BEST),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(BEST),
        W::LocalGet(INDEX),
        W::LocalGet(ARGUMENTS),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::Call(call(
            base,
            Builtin::ReflectArray,
            "set",
            "(Ljava/lang/Object;ILjava/lang/Object;)V",
            l,
        )?),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(BEST),
        W::Return,
        W::End,
        W::LocalGet(TYPE),
        W::Call(l.class_mirror(character).1),
        W::RefEq,
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Eq,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(ARGUMENTS),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalTee(ACTUAL),
        W::RefTestNonNull(HeapType::Concrete(l.runtime_string())),
        W::If(BlockType::Empty),
        W::LocalGet(ACTUAL),
        W::I32Const(0),
        W::Call(virtual_call(Builtin::String, "charAt", "(I)C", l)?),
        W::Call(l.wrapper_factory(Primitive::Char)),
        W::Return,
        W::End,
        W::End,
    ]);
    c.extend([W::LocalGet(COUNT), W::If(BlockType::Empty)]);
    select(true, l, c)?;
    c.extend([W::End, W::End]);
    select(false, l, c)?;
    // A zero-argument static factory wins over Class.newInstance().
    c.extend([
        W::LocalGet(COUNT),
        W::I32Eqz,
        W::LocalGet(NAME),
        W::Call(word("newInstance", l)),
        W::Call(equals),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(TARGET),
        W::Call(virtual_call(Builtin::Class, "newInstance", GET_OBJECT, l)?),
        W::Return,
        W::End,
        W::End,
    ]);
    c.extend([
        W::LocalGet(TARGET),
        W::Call(virtual_call(Builtin::Object, "getClass", GET_CLASS, l)?),
        W::LocalTee(TYPE),
        W::Call(virtual_call(Builtin::Class, "isArray", "()Z", l)?),
        W::If(BlockType::Empty),
    ]);
    for (name, desc, count) in [
        ("get", "(Ljava/lang/Object;I)Ljava/lang/Object;", 1),
        ("set", "(Ljava/lang/Object;ILjava/lang/Object;)V", 2),
    ] {
        c.extend([
            W::LocalGet(NAME),
            W::Call(word(name, l)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::LocalGet(COUNT),
            W::I32Const(count),
            W::I32LtU,
            W::If(BlockType::Empty),
        ]);
        c.extend(exceptions::throw_new(
            l.exception(Builtin::ArrayIndexOutOfBoundsException),
        ));
        c.extend([
            W::End,
            W::LocalGet(ARGUMENTS),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::LocalSet(ACTUAL),
        ]);
        nonnull(ACTUAL, l, c);
        let integer = Builtin::Wrapper(Primitive::Int);
        c.extend([
            W::LocalGet(ACTUAL),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(integer))),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        c.extend(exceptions::throw_new(
            l.exception(Builtin::ClassCastException),
        ));
        c.extend([
            W::End,
            W::LocalGet(TARGET),
            W::LocalGet(ACTUAL),
            W::Call(virtual_call(integer, "intValue", "()I", l)?),
        ]);
        if count == 2 {
            c.extend([
                W::LocalGet(ARGUMENTS),
                cast(array),
                W::I32Const(1),
                W::ArrayGet(array),
            ]);
        }
        c.push(W::Call(call(base, Builtin::ReflectArray, name, desc, l)?));
        if count == 2 {
            c.push(W::RefNull(NULL_REF));
        }
        c.extend([W::Return, W::End]);
    }
    c.push(W::End);
    select(false, l, c)?;
    exceptions::throw_new_with_detail(
        l.exception(Builtin::NoSuchMethodException),
        [
            W::LocalGet(0),
            W::Call(virtual_call(OWNER, "toString", GET_STRING, l)?),
        ],
        c,
    );
    Ok(resolver_locals(TARGET))
}

// Statement treats Class.forName(String) as a JavaBeans class lookup.
// Consult the context loader without triggering static initialization.
fn resolve_class<R: Read + Seek>(
    base: u32,
    array: u32,
    equals: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalGet(COUNT), W::I32Eqz, W::If(BlockType::Empty)]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::ArrayIndexOutOfBoundsException),
    ));
    c.extend([
        W::End,
        W::LocalGet(ARGUMENTS),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalTee(ACTUAL),
        W::RefTestNullable(HeapType::Concrete(l.runtime_string())),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::ClassCastException),
    ));
    c.extend([
        W::End,
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    nonnull(ACTUAL, l, c);
    for ty in Primitive::VALUES.into_iter().chain([Primitive::Void]) {
        c.extend([
            W::LocalGet(ACTUAL),
            W::Call(word(ty.name(), l)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::Call(l.primitive_mirror(ty).1),
            W::Return,
            W::End,
        ]);
    }
    context_or_system_loader(base, MEMBER, l, c)?;
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(ACTUAL),
        W::I32Const(0),
        W::LocalGet(MEMBER),
        W::Call(call(
            base,
            Builtin::Class,
            "forName",
            "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;",
            l,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(MEMBER),
        W::RefTestNonNull(HeapType::Concrete(
            l.exception(Builtin::ClassNotFoundException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(MEMBER),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(ACTUAL),
        W::Call(call(
            base,
            Builtin::Class,
            "forName",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            l,
        )?),
        W::Return,
        W::End,
    ]);
    Ok(())
}

// Resolve public overloads using runtime argument classes. A boxed value
// matches a primitive of its own kind. As in AbstractFinder, null arguments
// are ignored for both applicability and specificity.
fn resolve<R: Read + Seek>(
    ctor: bool,
    el: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (member, getter, descriptor, array_type) = if ctor {
        (
            Builtin::ReflectConstructor,
            "getConstructors",
            "()[Ljava/lang/reflect/Constructor;",
            "[Ljava/lang/reflect/Constructor;",
        )
    } else {
        (
            Builtin::Method,
            "getMethods",
            "()[Ljava/lang/reflect/Method;",
            "[Ljava/lang/reflect/Method;",
        )
    };
    let members = l.classes.load(array_type)?;
    let args = l.classes.load(OBJECTS)?;
    let types = l.classes.load("[Ljava/lang/Class;")?;
    c.extend([
        W::LocalGet(TYPE),
        W::Call(virtual_call(Builtin::Class, getter, descriptor, l)?),
        W::LocalSet(MEMBERS),
        W::I32Const(0),
        W::LocalSet(EXPAND),
        W::I32Const(0),
        W::LocalSet(HAS_VARARGS),
        W::I32Const(0),
        W::LocalSet(AMBIGUOUS),
        W::RefNull(NULL_REF),
        W::LocalSet(BEST),
        // First match declared signatures, including explicit arrays. Only
        // repeat the search if this name has variable-arity candidates.
        W::Loop(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(MEMBERS),
        cast(members),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(MEMBERS),
        cast(members),
        W::LocalGet(INDEX),
        W::ArrayGet(members),
        W::LocalSet(MEMBER),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
    ]);
    if !ctor {
        c.extend([
            W::LocalGet(MEMBER),
            W::Call(virtual_call(member, "getName", GET_STRING, l)?),
            W::LocalGet(NAME),
            W::Call(virtual_call(Builtin::String, "equals", EQUALS, l)?),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(TYPE),
            W::LocalGet(TARGET),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(MEMBER),
            W::Call(virtual_call(member, "getModifiers", "()I", l)?),
            W::I32Const(STATIC as i32),
            W::I32And,
            W::I32Eqz,
            W::BrIf(1),
            W::End,
        ]);
    }
    let modifiers = virtual_call(member, "getModifiers", "()I", l)?;
    c.extend([W::I32Const(0), W::LocalSet(RANK)]);
    c.extend([
        W::LocalGet(MEMBER),
        W::Call(modifiers),
        W::I32Const(VARARGS as i32),
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::LocalSet(HAS_VARARGS),
    ]);
    if el {
        c.extend([W::I32Const(el::VARIADIC), W::LocalSet(RANK)]);
    }
    c.extend([W::Else, W::LocalGet(EXPAND), W::BrIf(1), W::End]);
    c.extend([
        W::LocalGet(MEMBER),
        W::Call(virtual_call(
            member,
            "getParameterTypes",
            "()[Ljava/lang/Class;",
            l,
        )?),
        W::LocalSet(TYPES),
        W::LocalGet(EXPAND),
        W::If(BlockType::Empty),
        // Expand only the parameter types for overload selection. JavaBeans
        // passes the original arguments unchanged to reflection.
        W::LocalGet(TYPES),
        cast(types),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(PREFIX_LEN),
        W::LocalGet(COUNT),
        W::I32GtU,
        W::BrIf(1),
        W::LocalGet(TYPES),
        cast(types),
        W::LocalGet(PREFIX_LEN),
        W::ArrayGet(types),
        W::Call(virtual_call(
            Builtin::Class,
            "getComponentType",
            GET_CLASS,
            l,
        )?),
        W::LocalTee(FORMAL),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(FORMAL),
        W::LocalGet(COUNT),
        W::ArrayNew(types),
        W::LocalTee(ACTUAL),
        cast(types),
        W::I32Const(0),
        W::LocalGet(TYPES),
        cast(types),
        W::I32Const(0),
        W::LocalGet(PREFIX_LEN),
        W::ArrayCopy {
            array_type_index_dst: types,
            array_type_index_src: types,
        },
        W::LocalGet(ACTUAL),
        W::LocalSet(TYPES),
        W::Else,
        W::LocalGet(TYPES),
        cast(types),
        W::ArrayLen,
        W::LocalGet(COUNT),
        W::I32Ne,
        W::BrIf(1),
        W::End,
        W::I32Const(0),
        W::LocalSet(ARG),
        W::I32Const(1),
        W::LocalSet(USE_NEW),
        W::I32Const(1),
        W::LocalSet(USE_OLD),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ARG),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ARGUMENTS),
        cast(args),
        W::LocalGet(ARG),
        W::ArrayGet(args),
        W::LocalSet(ACTUAL),
    ]);
    if !el {
        c.extend([
            W::LocalGet(ACTUAL),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    c.extend([
        W::LocalGet(TYPES),
        cast(types),
        W::LocalGet(ARG),
        W::ArrayGet(types),
        W::LocalSet(FORMAL),
    ]);
    if el {
        el::exact(l, c)?;
    }
    c.extend([
        W::LocalGet(FORMAL),
        W::Call(virtual_call(Builtin::Class, "isPrimitive", "()Z", l)?),
        W::If(BlockType::Empty),
    ]);
    if !el {
        // Remember that this candidate requires unboxing before the
        // primitive parameter is replaced by its wrapper for comparison.
        c.extend([W::I32Const(1), W::LocalSet(RANK)]);
    }
    for primitive in Primitive::VALUES {
        let wrapper = l.classes.load_builtin(Builtin::Wrapper(primitive));
        c.extend([
            W::LocalGet(FORMAL),
            W::Call(l.primitive_mirror(primitive).1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::Call(l.class_mirror(wrapper).1),
            W::LocalSet(FORMAL),
            W::End,
        ]);
    }
    let assignable = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        l,
    )?;
    c.extend([
        // getParameterTypes returns a private copy. Keep its normalized
        // parameters for comparisons with later candidates.
        W::LocalGet(TYPES),
        cast(types),
        W::LocalGet(ARG),
        W::LocalGet(FORMAL),
        W::ArraySet(types),
        W::End,
        W::LocalGet(FORMAL),
        W::LocalGet(ACTUAL),
        W::Call(virtual_call(Builtin::Class, "isInstance", EQUALS, l)?),
    ]);
    if el {
        // During the unexpanded pass the final argument must already
        // match the array. Only try coercion against its component later.
        c.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
            W::LocalGet(RANK),
            W::I32Const(el::VARIADIC),
            W::I32Eq,
            W::LocalGet(EXPAND),
            W::I32Eqz,
            W::I32And,
            W::LocalGet(ARG),
            W::I32Const(1),
            W::I32Add,
            W::LocalGet(COUNT),
            W::I32Eq,
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Result(ValType::I32)),
        ]);
        el::applicable(l, c)?;
        c.extend([W::Else, W::I32Const(0), W::End, W::End]);
    }
    c.extend([
        W::I32Eqz,
        W::BrIf(if el { 2 } else { 3 }),
        W::LocalGet(BEST),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(BEST_TYPES),
        cast(types),
        W::LocalGet(ARG),
        W::ArrayGet(types),
        W::LocalSet(ACTUAL),
    ]);
    // A more specific signature must be assignable at every position.
    for (flag, parent, child) in [(USE_NEW, ACTUAL, FORMAL), (USE_OLD, FORMAL, ACTUAL)] {
        c.extend([
            W::LocalGet(flag),
            W::LocalGet(parent),
            W::LocalGet(child),
            W::Call(assignable),
        ]);
        if el {
            el::numeric(parent, child, args, assignable, l, c);
        }
        c.extend([W::I32And, W::LocalSet(flag)]);
    }
    if !el {
        c.push(W::End);
    }
    c.extend([
        W::End,
        W::LocalGet(ARG),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(ARG),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(BEST),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if el {
        // Compare specificity only within the winning applicability phase.
        c.extend([
            W::LocalGet(RANK),
            W::LocalGet(BEST_RANK),
            W::I32GtU,
            W::BrIf(1),
            W::LocalGet(RANK),
            W::LocalGet(BEST_RANK),
            W::I32LtU,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::LocalSet(USE_NEW),
            W::I32Const(0),
            W::LocalSet(USE_OLD),
            W::End,
        ]);
    }
    c.extend([
        W::LocalGet(USE_NEW),
        W::LocalGet(USE_OLD),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    // Prefer a real declaration over its synthetic bridge.
    for (flag, candidate) in [(USE_NEW, MEMBER), (USE_OLD, BEST)] {
        c.extend([
            W::LocalGet(candidate),
            W::Call(modifiers),
            W::I32Const(SYNTHETIC as i32),
            W::I32And,
            W::I32Eqz,
            W::LocalSet(flag),
        ]);
    }
    if !el {
        // Only break a tie between equivalent non-bridge signatures
        // in the same arity phase. Leave unrelated overloads ambiguous.
        c.extend([
            W::LocalGet(USE_NEW),
            W::LocalGet(USE_OLD),
            W::I32And,
            W::LocalGet(EXPAND),
            W::LocalGet(BEST_EXPANDED),
            W::I32Eq,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(RANK),
            W::LocalGet(BEST_RANK),
            W::I32LeU,
            W::LocalSet(USE_NEW),
            W::LocalGet(BEST_RANK),
            W::LocalGet(RANK),
            W::I32LeU,
            W::LocalSet(USE_OLD),
            W::End,
        ]);
    }
    c.extend([
        W::End,
        W::LocalGet(USE_NEW),
        W::LocalGet(USE_OLD),
        W::I32Eq,
        W::If(BlockType::Empty),
        // A tie with an expanded signature preserves a fixed-arity winner.
        W::LocalGet(EXPAND),
        W::LocalGet(BEST_EXPANDED),
        W::I32Ne,
        W::BrIf(2),
        W::I32Const(1),
        W::LocalSet(AMBIGUOUS),
        W::Br(2),
        W::End,
        W::LocalGet(USE_OLD),
        W::BrIf(1),
        W::End,
    ]);
    c.extend([W::LocalGet(RANK), W::LocalSet(BEST_RANK)]);
    c.extend([
        W::I32Const(0),
        W::LocalSet(AMBIGUOUS),
        W::LocalGet(EXPAND),
        W::LocalSet(BEST_EXPANDED),
        W::LocalGet(TYPES),
        W::LocalSet(BEST_TYPES),
        W::LocalGet(MEMBER),
        W::LocalSet(BEST),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(EXPAND),
        W::I32Eqz,
        W::LocalGet(HAS_VARARGS),
        W::I32And,
        W::LocalTee(EXPAND),
        W::BrIf(0),
        W::End,
        W::LocalGet(AMBIGUOUS),
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(BEST),
        W::End,
    ]);
    Ok(())
}

// Internal EL helper parameters are (constructor, class, name, arguments).
// TARGET == TYPE restricts method selection to public static members.
pub(in crate::wasm::bytecode) fn find_static_member<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([
        W::LocalGet(TARGET),
        W::LocalSet(TYPE),
        W::LocalGet(ARGUMENTS),
        cast(l.classes.load(OBJECTS)?),
        W::ArrayLen,
        W::LocalSet(COUNT),
        W::LocalGet(0),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    resolve(true, true, l, c)?;
    c.push(W::Else);
    resolve(false, true, l, c)?;
    c.push(W::End);
    Ok(resolver_locals(TYPE))
}

// EventHandler uses the same overload rules, with target, name and arguments
// already occupying the corresponding Statement scratch locals.
pub(in crate::wasm::bytecode) fn find_action<R: Read + Seek>(
    el: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([
        W::LocalGet(TARGET),
        W::Call(virtual_call(Builtin::Object, "getClass", GET_CLASS, l)?),
        W::LocalSet(TYPE),
        W::LocalGet(ARGUMENTS),
        cast(l.classes.load(OBJECTS)?),
        W::ArrayLen,
        W::LocalSet(COUNT),
    ]);
    resolve(false, el, l, c)?;
    Ok(resolver_locals(TYPE))
}

fn select<R: Read + Seek>(ctor: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let member = if ctor {
        Builtin::ReflectConstructor
    } else {
        Builtin::Method
    };
    resolve(ctor, false, l, c)?;
    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    exceptions::open_catch(c);
    c.push(W::LocalGet(BEST));
    let (name, desc) = if ctor {
        ("newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;")
    } else {
        c.push(W::LocalGet(TARGET));
        (
            "invoke",
            "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        )
    };
    c.extend([
        W::LocalGet(ARGUMENTS),
        W::Call(virtual_call(member, name, desc, l)?),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(MEMBER),
        W::RefTestNonNull(HeapType::Concrete(
            l.exception(Builtin::InvocationTargetException),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(MEMBER),
        W::Call(virtual_call(
            Builtin::InvocationTargetException,
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        W::LocalTee(ACTUAL),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::Exception))),
        W::If(BlockType::Empty),
        W::LocalGet(ACTUAL),
        W::Throw(exceptions::TAG),
        W::End,
        W::End,
        W::LocalGet(MEMBER),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}
