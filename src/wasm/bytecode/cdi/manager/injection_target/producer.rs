//! Standalone ProducerFactory instances have no deployment-bound disposer.
//! The declaring bean and the producer parameters have different lifetimes.
use super::*;
use crate::wasm::bytecode::exceptions;

const RECEIVER: u32 = 2;
const RECEIVER_CONTEXT: u32 = 3;
const DECLARING: u32 = 8;
const RESULT: u32 = 9;
const FAILURE: u32 = 10;

pub(in crate::wasm::bytecode::cdi::manager) fn emit<R: Read + Seek>(
    name: &str,
    descriptor: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getProducerFactory" => {
            nonnull(1, l, c);
            c.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::LocalGet(2),
                W::I32Const(i32::from(descriptor.contains("AnnotatedField;"))),
                W::StructNew(l.builtin_instance(B(MemberFactory))),
            ]);
            return Ok(vec![]);
        }
        "createProducer" => {
            field(id, 2, 0, c);
            c.extend([W::RefIsNull, W::If(E)]);
            field(id, 1, 0, c);
            c.extend([
                call(S::AnnotatedMember, "isStatic", l)?,
                W::I32Eqz,
                W::If(E),
            ]);
            spi::error(
                Builtin::IllegalArgumentException,
                "Instance producer requires a declaring bean",
                l,
                c,
            );
            c.extend([W::End, W::End]);
            // Use the same manager, annotated site and injection point bean
            // slots as InjectionTarget. The declaring bean is independent.
            field(id, 0, 0, c);
            field(id, 1, 0, c);
            c.push(W::LocalGet(1));
            field(id, 2, 0, c);
            field(id, 3, 0, c);
            c.extend([
                W::I32Const(0),
                W::StructNew(l.builtin_instance(B(MemberProducer))),
            ]);
            return Ok(vec![]);
        }
        "dispose" => {
            // Only a ProcessProducer view carries a deployment-bound disposer.
            // The caller still owns the product's creational context.
            for (index, &callback) in l.bean_discovery.portable_disposers.iter().enumerate() {
                field(id, 5, 0, c);
                c.extend([
                    W::I32Const(index as i32 + 1),
                    W::I32Eq,
                    W::If(E),
                    W::LocalGet(1),
                    W::Call(callback),
                    W::Return,
                    W::End,
                ]);
            }
            return Ok(vec![]);
        }
        _ => {}
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let collect = name == "getInjectionPoints";
    let mut locals = vec![PAYLOAD; (INDEX - if collect { 1 } else { 2 }) as usize];
    locals.extend([I, I]);
    field(id, 1, 0, c);
    c.push(W::LocalSet(SITE));
    if collect {
        allocate(id, "java/util/HashSet", POINTS, l, c)?;
        field(id, 4, 0, c);
        c.extend([W::I32Eqz, W::If(E)]);
        parameters(id, None, array, l, c)?;
        c.extend([
            W::End,
            W::LocalGet(POINTS),
            invoke("java/util/Set", "toArray", "()[Ljava/lang/Object;", l)?,
        ]);
        points::set(id, l, c)?;
        return Ok(locals);
    }

    accessible(l, c)?;
    c.push(W::Block(E));
    exceptions::open_catch(c);
    receiver(id, l, c)?;
    field(id, 4, 0, c);
    c.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(MEMBER),
        W::LocalGet(RECEIVER),
        invoke(
            "java/lang/reflect/Field",
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        W::Else,
    ]);
    parameters(id, Some(1), array, l, c)?;
    c.extend([
        W::LocalGet(MEMBER),
        W::LocalGet(RECEIVER),
        W::LocalGet(ARGS),
        invoke(
            "java/lang/reflect/Method",
            "invoke",
            "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        W::End,
        W::LocalSet(RESULT),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalSet(FAILURE),
        W::End,
        W::LocalGet(RECEIVER_CONTEXT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::LocalGet(RECEIVER_CONTEXT),
        W::Call(virtual_call(B(CreationalContext), "release", "()V", l)?),
        W::End,
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::LocalGet(FAILURE),
    ]);
    // Method.invoke wraps user exceptions. CDI preserves unchecked failures
    // and exposes checked exceptions as the cause of CreationException.
    let wrapper = l.classes.load_builtin(Builtin::InvocationTargetException);
    l.type_test(wrapper, c);
    c.extend([
        W::If(E),
        W::LocalGet(FAILURE),
        invoke(
            "java/lang/Throwable",
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?,
        W::LocalSet(FAILURE),
    ]);
    for error in [Builtin::RuntimeException, Builtin::Error] {
        let ty = l.classes.load_builtin(error);
        c.push(W::LocalGet(FAILURE));
        l.type_test(ty, c);
        c.extend([
            W::If(E),
            W::LocalGet(FAILURE),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::CreationException),
        W::LocalGet(FAILURE),
        NIL,
        true,
    ));
    c.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(FAILURE),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(locals)
}

fn receiver<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        W::LocalGet(SITE),
        call(S::AnnotatedMember, "isStatic", l)?,
        W::I32Eqz,
        W::If(E),
    ]);
    field(id, 3, 0, c);
    c.push(W::LocalSet(DECLARING));
    field(id, 0, 0, c);
    c.extend([
        W::LocalGet(DECLARING),
        call(S::BeanContainer, "createCreationalContext", l)?,
        W::LocalSet(RECEIVER_CONTEXT),
    ]);
    let dependent = l.classes.load("jakarta/enterprise/context/Dependent")?;
    c.extend([
        W::LocalGet(DECLARING),
        call(S::BeanAttributes, "getScope", l)?,
        W::Call(l.class_mirror(dependent).1),
        W::RefEq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    // Dependent references attach to the temporary context. A normal scope
    // must provide its actual contextual instance for reflective field reads.
    field(id, 0, 0, c);
    c.extend([
        W::LocalGet(DECLARING),
        W::LocalGet(DECLARING),
        call(S::Bean, "getBeanClass", l)?,
        W::LocalGet(RECEIVER_CONTEXT),
        call(S::BeanContainer, "getReference", l)?,
        W::Else,
    ]);
    field(id, 0, 0, c);
    c.extend([W::LocalGet(DECLARING),call(S::BeanAttributes,"getScope",l)?,call(S::BeanContainer,"getContext",l)?,
        W::LocalGet(DECLARING),W::LocalGet(RECEIVER_CONTEXT),
        W::Call(virtual_call(B(Context),"get","(Ljakarta/enterprise/context/spi/Contextual;Ljakarta/enterprise/context/spi/CreationalContext;)Ljava/lang/Object;",l)?),
        W::End,W::LocalSet(RECEIVER),W::End]);
    Ok(())
}
