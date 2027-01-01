//! Injection targets keep the annotated view and the caller's creational
//! context separate. The caller owns both the instance and phase ordering.
pub(super) mod producer;
use super::*;
use attributes::{allocate, invoke};
use spi::{Class as S, call};
use crate::wasm::bytecode::Code;
const SITES: u32 = 3;
const SITE: u32 = 4;
const MEMBER: u32 = 5;
const PARAMS: u32 = 6;
const ARGS: u32 = 7;
const POINT: u32 = 8;
const POINTS: u32 = 9;
const CTOR: u32 = 10;
const INDEX: u32 = 11;
const POSITION: u32 = 12;
const INJECTED_CTOR: u32 = 12;

fn present<R: Read + Seek>(annotation: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let ty = l.classes.load(annotation)?;
    c.extend([
        W::LocalGet(SITE),
        W::Call(l.class_mirror(ty).1),
        call(S::Annotated, "isAnnotationPresent", l)?,
    ]);
    Ok(())
}

fn members<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let ty = l.builtin_instance(B(TypeSite));
    field(id, 1, 0, c);
    c.extend([
        W::LocalTee(SITE),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
        W::If(E),
    ]);
    field(ty, 6, SITE, c);
    c.extend([
        W::LocalSet(SITES),
        W::End,
        W::LocalGet(SITES),
        W::RefIsNull,
        W::If(E),
    ]);
    // Application-provided AnnotatedType objects have no linked schedule.
    allocate(id, "java/util/ArrayList", SITES, l, c)?;
    for query in ["getFields", "getMethods"] {
        c.extend([
            W::LocalGet(SITES),
            W::LocalGet(SITE),
            call(S::AnnotatedType, query, l)?,
            invoke("java/util/List", "addAll", "(Ljava/util/Collection;)Z", l)?,
            W::Drop,
        ]);
    }
    c.extend([
        W::LocalGet(SITES),
        invoke("java/util/List", "toArray", "()[Ljava/lang/Object;", l)?,
        W::LocalSet(SITES),
        W::End,
    ]);
    Ok(())
}

fn start(array: u32, c: &mut Code) {
    c.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(INDEX),
        W::LocalGet(SITES),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SITES),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(SITE),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
    ]);
}

fn end(c: &mut Code) {
    c.extend([W::Br(0), W::End, W::End]);
}

fn accessible<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        W::LocalGet(SITE),
        call(S::AnnotatedMember, "getJavaMember", l)?,
        W::LocalTee(MEMBER),
        W::I32Const(1),
        invoke(
            "java/lang/reflect/AccessibleObject",
            "setAccessible",
            "(Z)V",
            l,
        )?,
    ]);
    Ok(())
}

// With no context, collect metadata without creating any dependencies.
fn point<R: Read + Seek>(
    id: u32,
    parameter: bool,
    context: Option<u32>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    field(id, 0, 0, c);
    if parameter {
        c.extend([
            W::LocalGet(PARAMS),
            W::LocalGet(POSITION),
            invoke("java/util/List", "get", "(I)Ljava/lang/Object;", l)?,
        ]);
    } else {
        c.push(W::LocalGet(SITE));
    }
    let desc = if parameter {
        "(Ljakarta/enterprise/inject/spi/AnnotatedParameter;)Ljakarta/enterprise/inject/spi/InjectionPoint;"
    } else {
        "(Ljakarta/enterprise/inject/spi/AnnotatedField;)Ljakarta/enterprise/inject/spi/InjectionPoint;"
    };
    let ty = l.builtin_instance(B(Point));
    c.extend([
        W::Call(virtual_call(
            Builtin::CdiSpi(S::BeanManager),
            "createInjectionPoint",
            desc,
            l,
        )?),
        W::LocalTee(POINT),
        cast(ty),
    ]);
    field(id, 2, 0, c);
    c.push(W::StructSet {
        struct_type_index: ty,
        field_index: 0,
    });
    if let Some(ctx) = context {
        field(id, 0, 0, c);
        c.extend([
            W::LocalGet(POINT),
            W::LocalGet(ctx),
            call(S::BeanManager, "getInjectableReference", l)?,
        ]);
    } else {
        c.extend([
            W::LocalGet(POINTS),
            W::LocalGet(POINT),
            invoke("java/util/HashSet", "add", "(Ljava/lang/Object;)Z", l)?,
            W::Drop,
        ]);
    }
    Ok(())
}

fn parameters<R: Read + Seek>(
    id: u32,
    context: Option<u32>,
    array: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let size = virtual_call(
        Builtin::by_name("java/util/List").unwrap(),
        "size",
        "()I",
        l,
    )?;
    c.extend([
        W::LocalGet(SITE),
        call(S::AnnotatedCallable, "getParameters", l)?,
        W::LocalSet(PARAMS),
    ]);
    if context.is_some() {
        c.extend([
            W::LocalGet(PARAMS),
            W::Call(size),
            W::ArrayNewDefault(array),
            W::LocalSet(ARGS),
        ]);
    }
    c.extend([
        W::I32Const(0),
        W::LocalSet(POSITION),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(POSITION),
        W::LocalGet(PARAMS),
        W::Call(size),
        W::I32GeU,
        W::BrIf(1),
    ]);
    if context.is_some() {
        c.extend([W::LocalGet(ARGS), cast(array), W::LocalGet(POSITION)]);
    }
    point(id, true, context, l, c)?;
    if context.is_some() {
        c.push(W::ArraySet(array));
    }
    c.extend([
        W::LocalGet(POSITION),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(POSITION),
    ]);
    end(c);
    Ok(())
}

// Resolve the constructor once. An injection-only target is valid for
// application-created objects even when produce() cannot construct one.
fn create<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    field(id, 1, 0, c);
    c.extend([
        call(S::AnnotatedType, "getConstructors", l)?,
        invoke("java/util/Set", "toArray", "()[Ljava/lang/Object;", l)?,
        W::LocalSet(SITES),
    ]);
    start(array, c);
    present("jakarta/inject/Inject", l, c)?;
    c.extend([W::If(E), W::LocalGet(INJECTED_CTOR), W::If(E)]);
    spi::error(
        Builtin::IllegalArgumentException,
        "Multiple injectable constructors",
        l,
        c,
    );
    c.extend([
        W::End,
        W::I32Const(1),
        W::LocalSet(INJECTED_CTOR),
        W::LocalGet(SITE),
        W::LocalSet(CTOR),
        W::Else,
        W::LocalGet(INJECTED_CTOR),
        W::I32Eqz,
        W::LocalGet(SITE),
        call(S::AnnotatedCallable, "getParameters", l)?,
        invoke("java/util/List", "isEmpty", "()Z", l)?,
        W::I32And,
        W::If(E),
        W::LocalGet(SITE),
        W::LocalSet(CTOR),
        W::End,
        W::End,
    ]);
    end(c);
    c.extend([NIL, W::LocalSet(SITES)]);
    members(id, l, c)?;
    start(array, c);
    let field_type = l
        .classes
        .load("jakarta/enterprise/inject/spi/AnnotatedField")?;
    c.push(W::LocalGet(SITE));
    l.type_test(field_type, c);
    c.extend([W::I32Eqz, W::BrIf(0)]);
    present("jakarta/inject/Inject", l, c)?;
    c.extend([
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(SITE),
        call(S::AnnotatedMember, "getJavaMember", l)?,
        W::Call(virtual_call(Builtin::Field, "getModifiers", "()I", l)?),
        W::I32Const(i32::from(FINAL)),
        W::I32And,
        W::If(E),
    ]);
    spi::error(
        Builtin::IllegalArgumentException,
        "Cannot inject a final field",
        l,
        c,
    );
    c.push(W::End);
    end(c);
    field(id, 0, 0, c);
    field(id, 1, 0, c);
    c.extend([
        W::LocalGet(1),
        W::LocalGet(CTOR),
        W::LocalGet(SITES),
        W::StructNew(l.builtin_instance(B(TargetView))),
    ]);
    let mut locals = vec![PAYLOAD; (INDEX - 2) as usize];
    locals.extend([I, I]);
    Ok(locals)
}

pub(super) fn emit<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getInjectionTargetFactory" => {
            nonnull(1, l, c);
            c.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::StructNew(l.builtin_instance(B(TargetFactory))),
            ]);
            return Ok(vec![]);
        }
        "createInjectionTarget" => return create(id, l, c),
        "dispose" => return Ok(vec![]),
        _ => {}
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let collect = name == "getInjectionPoints";
    let inject = name == "inject";
    let produce = name == "produce";
    let first = if collect {
        1
    } else if inject {
        3
    } else {
        2
    };
    let mut locals = vec![PAYLOAD; (INDEX - first) as usize];
    locals.extend([I, I]);
    if collect {
        allocate(id, "java/util/HashSet", POINTS, l, c)?;
    }
    if produce || collect {
        field(id, 3, 0, c);
        c.extend([W::LocalTee(SITE), W::RefIsNull, W::If(E)]);
        if produce {
            spi::error(
                Builtin::CreationException,
                "Missing injectable constructor",
                l,
                c,
            );
            c.push(W::End);
            accessible(l, c)?;
            parameters(id, Some(1), array, l, c)?;
            c.extend([
                W::LocalGet(MEMBER),
                W::LocalGet(ARGS),
                invoke(
                    "java/lang/reflect/Constructor",
                    "newInstance",
                    "([Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
            ]);
            return Ok(locals);
        }
        c.push(W::Else);
        parameters(id, None, array, l, c)?;
        c.push(W::End);
    }
    field(id, 4, 0, c);
    c.push(W::LocalSet(SITES));
    start(array, c);
    present(
        match name {
            "postConstruct" => "jakarta/annotation/PostConstruct",
            "preDestroy" => "jakarta/annotation/PreDestroy",
            _ => "jakarta/inject/Inject",
        },
        l,
        c,
    )?;
    c.extend([W::I32Eqz, W::BrIf(0)]);
    if collect || inject {
        let field_type = l
            .classes
            .load("jakarta/enterprise/inject/spi/AnnotatedField")?;
        c.push(W::LocalGet(SITE));
        l.type_test(field_type, c);
        c.push(W::If(E));
        if inject {
            accessible(l, c)?;
            c.extend([W::LocalGet(MEMBER), W::LocalGet(1)]);
        }
        point(id, false, inject.then_some(2), l, c)?;
        if inject {
            c.push(invoke(
                "java/lang/reflect/Field",
                "set",
                "(Ljava/lang/Object;Ljava/lang/Object;)V",
                l,
            )?);
        }
        c.extend([W::Br(1), W::End]);
    }
    if collect {
        parameters(id, None, array, l, c)?;
    } else {
        accessible(l, c)?;
        if inject {
            parameters(id, Some(2), array, l, c)?;
        } else {
            c.extend([W::I32Const(0), W::ArrayNewDefault(array), W::LocalSet(ARGS)]);
        }
        c.extend([
            W::LocalGet(MEMBER),
            W::LocalGet(1),
            W::LocalGet(ARGS),
            invoke(
                "java/lang/reflect/Method",
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?,
            W::Drop,
        ]);
    }
    end(c);
    if collect {
        c.extend([
            W::LocalGet(POINTS),
            invoke("java/util/Set", "toArray", "()[Ljava/lang/Object;", l)?,
        ]);
        points::set(id, l, c)?;
    }
    Ok(locals)
}
