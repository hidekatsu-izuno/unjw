//! NamingManager and DirectoryManager state is scoped to the linked application.
use super::super::{Value, instant::static_call, naming::Class as Naming};
use super::*;
const OBJECT_FACTORY: Builtin = Builtin::Naming(Naming::ObjectFactory);
pub(super) const OBJECT_METHOD: &str = "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;)Ljava/lang/Object;";

// JNDI casts factory properties to String before splitting or resolving them.
// Reject non-string values with a catchable exception before any GC ref.cast.
pub(super) fn check_property<R: Read + Seek>(
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let string = l.classes.load_builtin(Builtin::String);
    c.push(W::LocalGet(slot));
    l.type_test(string, c);
    c.extend([W::I32Eqz, W::If(E)]);
    throw(Builtin::ClassCastException, l, c);
    c.push(W::End);
}

// Scratch locals in NamingManager.getInitialContext(Hashtable).
const LOADER: u32 = 3;
const CACHE: u32 = 4;

pub(super) fn lookup_factory<R: Read + Seek>(
    class: u32,
    provider: u32,
    instance: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::resource;
    const LOADER_TYPE: &str = "()Ljava/lang/ClassLoader;";
    c.extend([
        W::Call(l.current_thread()),
        W::Call(call(Builtin::Thread, "getContextClassLoader", LOADER_TYPE, l)?),
        W::LocalTee(LOADER),
        W::RefIsNull,
        W::If(E),
        W::Call(static_call(class, Builtin::ClassLoader, "getSystemClassLoader", LOADER_TYPE, l)?),
        W::LocalSet(LOADER),
        W::End,
    ]);
    resource::ensure_class_map_for(LOADER, resource::LOADER_CACHE, CACHE, l, c)?;
    c.extend([
        W::LocalGet(CACHE),
        W::Call(l.class_mirror(provider).1),
        W::Call(resource::class_map_call(l, "get", GET)?),
        W::LocalTee(instance),
        W::RefIsNull,
        W::If(E),
    ]);
    Ok(())
}

pub(super) fn publish_factory<R: Read + Seek>(
    provider: u32,
    instance: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // A constructor can yield to another thread. Keep the first published
    // factory and avoid retaining a failed construction.
    let put = crate::wasm::bytecode::resource::class_map_call(
        l, "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    l.publish_shared_object(instance, c);
    c.extend([
        W::LocalGet(CACHE),
        W::Call(l.class_mirror(provider).1),
        W::LocalGet(instance),
        W::Call(put),
        W::LocalTee(LOADER),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::LocalGet(LOADER),
        W::LocalSet(instance),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn global<R: Read + Seek>(initial: bool, l: &mut Linker<R>) -> u32 {
    let i = usize::from(initial);
    if let Some(slot) = l.jndi_builders[i] {
        return slot;
    }
    let owner = if initial {
        FactoryBuilder
    } else {
        ObjectBuilder
    };
    let slot = l.builtin_global(owner.name(), Value::Ref(0));
    l.jndi_builders[i] = Some(slot);
    slot
}

pub(super) fn builder<R: Read + Seek>(
    _class: u32,
    initial: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let slot = global(initial, l);
    c.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::GlobalGet(slot),
        W::LocalGet(0),
    ]);
    if initial {
        c.extend([
            W::Call(call(
                B(FactoryBuilder),
                "createInitialContextFactory",
                "(Ljava/util/Hashtable;)Ljavax/naming/spi/InitialContextFactory;",
                l,
            )?),
            W::LocalGet(0),
            W::Call(call(B(Factory), "getInitialContext", FACTORY, l)?),
        ]);
    } else {
        c.extend([
            W::LocalGet(3),
            W::Call(call(
                B(ObjectBuilder),
                "createObjectFactory",
                "(Ljava/lang/Object;Ljava/util/Hashtable;)Ljavax/naming/spi/ObjectFactory;",
                l,
            )?),
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(call(OBJECT_FACTORY, "getObjectInstance", OBJECT_METHOD, l)?),
        ]);
    }
    c.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn url_or_default<R: Read + Seek>(
    class: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // A builder owns all names, including those containing a URL scheme.
    c.extend([
        W::Block(E),
        W::GlobalGet(global(true, l)),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(0),
    ]);
    super::super::documents::nonnull(1, l, c);
    if desc.starts_with("(Ljavax/") {
        let name = Builtin::Naming(Naming::Name);
        c.extend([
            W::LocalGet(1),
            W::Call(call(name, "size", "()I", l)?),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(1),
            W::I32Const(0),
            W::Call(call(name, "get", "(I)Ljava/lang/String;", l)?),
            W::LocalSet(1),
        ]);
    }
    let index = call(Builtin::String, "indexOf", "(I)I", l)?;
    // A missing slash has index -1 and compares greater than any colon
    // position in the unsigned comparison.
    c.extend([
        W::LocalGet(1),
        W::I32Const(58),
        W::Call(index),
        W::LocalTee(2),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(0),
        W::LocalGet(1),
        W::I32Const(47),
        W::Call(index),
        W::LocalGet(2),
        W::I32LtU,
        W::BrIf(0),
        W::LocalGet(1),
        W::I32Const(0),
        W::LocalGet(2),
        W::Call(call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            l,
        )?),
    ]);
    field(class, 0, 0, c);
    c.extend([
        W::Call(static_call(
            class,
            B(Manager),
            "getURLContext",
            "(Ljava/lang/String;Ljava/util/Hashtable;)Ljavax/naming/Context;",
            l,
        )?),
    ]);
    let mut locals = vec![ValType::I32];
    if l.bean_discovery.environment.entries.is_empty() {
        c.extend([W::LocalTee(1), W::RefIsNull, W::BrIf(0), W::LocalGet(1), W::Return]);
    } else {
        locals.push(PAYLOAD);
        c.extend([W::LocalTee(3), W::RefIsNull, W::I32Eqz, W::If(E), W::LocalGet(3), W::Return, W::End]);
        environment::fallback(class, l, c)?;
    }
    c.extend([W::End, W::LocalGet(0), W::Call(default_context(l)?)]);
    Ok(locals)
}

pub(super) fn copy_environment<R: Read + Seek>(
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let table = Builtin::by_name("java/util/Hashtable").unwrap();
    let id = l.builtin_instance(table);
    let ctor = constructor(id, table.name(), l)?;
    c.extend([
        W::LocalGet(slot),
        W::RefIsNull,
        W::If(E),
        W::StructNewDefault(id),
        W::LocalTee(slot),
        W::Call(ctor),
        W::Else,
        W::LocalGet(slot),
        W::Call(call(table, "clone", "()Ljava/lang/Object;", l)?),
        W::LocalSet(slot),
        W::End,
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    owner: Class,
    name: &str,
    d: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match name {
        "<init>" => {}
        "hasInitialContextFactoryBuilder" => {
            c.extend([W::GlobalGet(global(true, l)), W::RefIsNull, W::I32Eqz])
        }
        "setObjectFactoryBuilder" | "setInitialContextFactoryBuilder" => {
            let slot = global(name.starts_with("setInitial"), l);
            c.extend([W::GlobalGet(slot), W::RefIsNull, W::I32Eqz, W::If(E)]);
            throw(Builtin::IllegalStateException, l, c);
            c.extend([W::End, W::LocalGet(0), W::GlobalSet(slot)]);
        }
        "getContinuationContext" | "getContinuationDirContext" => {
            super::super::documents::nonnull(0, l, c);
            let cpe = Builtin::Naming(Naming::CannotProceedException);
            c.extend([
                W::LocalGet(0),
                W::Call(call(
                    Builtin::Naming(Naming::NamingException),
                    "getResolvedObj",
                    "()Ljava/lang/Object;",
                    l,
                )?),
                W::LocalTee(1),
                W::RefIsNull,
                W::If(E),
                W::LocalGet(0),
                W::Throw(super::super::exceptions::TAG),
                W::End,
                W::LocalGet(1),
            ]);
            let context = l.classes.load_builtin(CTX);
            l.type_test(context, c);
            c.extend([
                W::I32Eqz,
                W::If(E),
                W::LocalGet(1),
                W::LocalGet(0),
                W::Call(call(cpe, "getAltName", "()Ljavax/naming/Name;", l)?),
                W::LocalGet(0),
                W::Call(call(cpe, "getAltNameCtx", "()Ljavax/naming/Context;", l)?),
                W::LocalGet(0),
                W::Call(call(cpe, "getEnvironment", "()Ljava/util/Hashtable;", l)?),
                W::LocalSet(1),
            ]);
            copy_environment(1, l, c)?;
            c.extend([
                W::LocalGet(1),
                W::Call(word("java.naming.spi.CannotProceedException", l)),
                W::LocalGet(0),
                W::Call(call(
                    Builtin::by_name("java/util/Hashtable").unwrap(),
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::Drop,
                W::LocalGet(1),
                W::Call(static_call(
                    class,
                    B(Manager),
                    "getObjectInstance",
                    OBJECT_METHOD,
                    l,
                )?),
                W::LocalSet(1),
                W::End,
                W::LocalGet(1),
            ]);
            let expected = l.classes.load_builtin(if owner == Manager {
                CTX
            } else {
                Builtin::JndiDir(super::super::jndidir::Class::DirContext)
            });
            l.type_test(expected, c);
            c.extend([
                W::If(E),
                W::LocalGet(1),
                W::Return,
                W::End,
                W::LocalGet(0),
                W::Throw(super::super::exceptions::TAG),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        "getURLContext" => {
            url_factory(class, 0, 2, [4, 4, 4, 1], FactoryResult::UrlContext, l, c)?;
            c.push(NIL);
            return Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
        }
        "getControlInstance" | "getObjectInstance" | "getStateToBind" => {
            let control = owner == ControlFactory;
            let object = name == "getObjectInstance";
            let (key, service, desc, args, env, base): (_, _, _, &[u32], _, _) = if control {
                (
                    "java.naming.factory.control",
                    B(ControlFactory),
                    "(Ljavax/naming/ldap/Control;)Ljavax/naming/ldap/Control;",
                    &[0],
                    2,
                    3,
                )
            } else {
                (
                    if object {
                        "java.naming.factory.object"
                    } else {
                        "java.naming.factory.state"
                    },
                    B(if object { DirFactory } else { DirState }),
                    d,
                    &[0, 1, 2, 3, 4],
                    3,
                    5,
                )
            };
            let (array, index, provider, instance) = (base, base + 1, base + 2, base + 3);
            if object {
                let slot = global(false, l);
                c.extend([
                    W::GlobalGet(slot),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::GlobalGet(slot),
                    W::LocalGet(0),
                    W::LocalGet(3),
                    W::Call(call(
                        B(ObjectBuilder),
                        "createObjectFactory",
                        "(Ljava/lang/Object;Ljava/util/Hashtable;)Ljavax/naming/spi/ObjectFactory;",
                        l,
                    )?),
                    W::LocalTee(instance),
                ]);
                let dir = l.classes.load_builtin(service);
                l.type_test(dir, c);
                c.push(W::If(E));
                for (target, signature, count) in
                    [(service, d, 5), (OBJECT_FACTORY, OBJECT_METHOD, 4)]
                {
                    c.push(W::LocalGet(instance));
                    c.extend((0..count).map(W::LocalGet));
                    c.extend([W::Call(call(target, name, signature, l)?), W::Return]);
                    if count == 5 {
                        c.push(W::End);
                    }
                }
                c.push(W::End);

                let reference = Builtin::Naming(Naming::Reference);
                let referenceable = Builtin::Naming(Naming::Referenceable);
                let ty = l.classes.load_builtin(reference);
                let indirect = l.classes.load_builtin(referenceable);
                c.push(W::LocalGet(0));
                l.type_test(ty, c);
                c.extend([
                    W::If(E),
                    W::LocalGet(0),
                    W::LocalSet(array),
                    W::Else,
                    W::LocalGet(0),
                ]);
                l.type_test(indirect, c);
                c.extend([
                    W::If(E),
                    W::LocalGet(0),
                    W::Call(call(
                        referenceable,
                        "getReference",
                        "()Ljavax/naming/Reference;",
                        l,
                    )?),
                    W::LocalSet(array),
                    W::End,
                    W::End,
                    W::LocalGet(array),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(array),
                    W::Call(call(
                        reference,
                        "getFactoryClassName",
                        "()Ljava/lang/String;",
                        l,
                    )?),
                    W::LocalTee(provider),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                ]);
                dispatch(
                    class,
                    service,
                    name,
                    desc,
                    provider,
                    instance,
                    &[array, 1, 2, 3, 4],
                    FactoryResult::Return,
                    l,
                    c,
                )?;
                c.extend([W::LocalGet(0), W::Return, W::End]);
                reference_urls(class, array, l, c)?;
                c.push(W::End);
            }
            let ty = l.classes.load("[Ljava/lang/String;")?;
            c.extend([
                W::LocalGet(env),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
                W::LocalGet(env),
                W::Call(word(key, l)),
                W::Call(call(
                    Builtin::by_name("java/util/Hashtable").unwrap(),
                    "get",
                    GET,
                    l,
                )?),
                W::LocalTee(array),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
            ]);
            check_property(array, l, c);
            c.extend([
                W::LocalGet(array),
                W::Call(word(":", l)),
                W::Call(call(
                    Builtin::String,
                    "split",
                    "(Ljava/lang/String;)[Ljava/lang/String;",
                    l,
                )?),
                W::LocalSet(array),
                W::Block(E),
                W::Loop(E),
                W::LocalGet(index),
                W::LocalGet(array),
                cast(ty),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(array),
                cast(ty),
                W::LocalGet(index),
                W::ArrayGet(ty),
                W::LocalSet(provider),
            ]);
            dispatch(
                class,
                service,
                name,
                desc,
                provider,
                instance,
                args,
                FactoryResult::FirstNonNull,
                l,
                c,
            )?;
            c.extend([
                W::LocalGet(index),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(index),
                W::Br(0),
                W::End,
                W::End,
                W::End,
                W::End,
                W::LocalGet(0),
            ]);
            if !control && !object {
                c.extend([
                    W::LocalGet(4),
                    W::StructNew(l.builtin_instance(B(DirResult))),
                ]);
            }
            let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD];
            if object {
                locals.extend(URL_LOCALS);
            }
            return Ok(locals);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}

// Local slots 9 onwards are shared by the two manager methods.
pub(super) const URL_LOCALS: [ValType; 9] = [
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
];

pub(super) fn reference_urls<R: Read + Seek>(
    class: u32,
    reference: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (index, url, colon, scheme) = (9, 10, 11, 12);
    let addr = Builtin::Naming(Naming::StringRefAddr);
    let ty = l.classes.load_builtin(addr);
    let reference_ty = Builtin::Naming(Naming::Reference);
    let find = call(Builtin::String, "indexOf", "(I)I", l)?;
    c.extend([
        W::Block(E),
        W::Loop(E),
        W::LocalGet(index),
        W::LocalGet(reference),
        W::Call(call(reference_ty, "size", "()I", l)?),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(reference),
        W::LocalGet(index),
        W::Call(call(reference_ty, "get", "(I)Ljavax/naming/RefAddr;", l)?),
        W::LocalSet(url),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::LocalGet(url),
    ]);
    l.type_test(ty, c);
    c.extend([
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(url),
        W::Call(call(
            Builtin::Naming(Naming::RefAddr),
            "getType",
            "()Ljava/lang/String;",
            l,
        )?),
        W::Call(word("URL", l)),
        W::Call(call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(url),
        W::Call(call(addr, "getContent", "()Ljava/lang/Object;", l)?),
        W::LocalTee(url),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(url),
        W::I32Const(58),
        W::Call(find),
        W::LocalTee(colon),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(0),
        // An absent slash (-1) sorts after every valid colon as an unsigned index.
        W::LocalGet(colon),
        W::LocalGet(url),
        W::I32Const(47),
        W::Call(find),
        W::I32GeU,
        W::BrIf(0),
        W::LocalGet(url),
        W::I32Const(0),
        W::LocalGet(colon),
        W::Call(call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(scheme),
    ]);
    url_factory(
        class,
        scheme,
        13,
        [url, 1, 2, 3],
        FactoryResult::UrlObject,
        l,
        c,
    )?;
    c.extend([W::Br(0), W::End, W::End]);
    Ok(())
}

fn url_factory<R: Read + Seek>(
    class: u32,
    scheme: u32,
    key: u32,
    args: [u32; 4],
    result: FactoryResult,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (env, instance, prefix_list, index) = (args[3], key + 1, key + 3, key + 4);
    // Match the standard prefix.scheme.schemeURLContextFactory naming convention.
    let table = Builtin::by_name("java/util/Hashtable").unwrap();
    c.extend([
        W::Block(E),
        W::I32Const(0),
        W::LocalSet(index),
        W::LocalGet(env),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(env),
        W::Call(word("java.naming.factory.url.pkgs", l)),
        W::Call(call(table, "get", GET, l)?),
        W::LocalTee(key),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    let concat = call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    let prefixes = l.classes.load("[Ljava/lang/String;")?;

    check_property(key, l, c);
    c.extend([
        W::LocalGet(key),
        W::Call(word(":", l)),
        W::Call(call(
            Builtin::String,
            "split",
            "(Ljava/lang/String;)[Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(prefix_list),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(index),
        W::LocalGet(prefix_list),
        cast(prefixes),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(prefix_list),
        cast(prefixes),
        W::LocalGet(index),
        W::ArrayGet(prefixes),
        W::Call(word(".", l)),
        W::Call(concat),
        W::LocalGet(scheme),
        W::Call(concat),
        W::Call(word(".", l)),
        W::Call(concat),
        W::LocalGet(scheme),
        W::Call(concat),
        W::Call(word("URLContextFactory", l)),
        W::Call(concat),
        W::LocalSet(key),
    ]);
    dispatch(
        class,
        OBJECT_FACTORY,
        "getObjectInstance",
        OBJECT_METHOD,
        key,
        instance,
        &args,
        result,
        l,
        c,
    )?;
    c.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}
