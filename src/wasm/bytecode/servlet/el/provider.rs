//! ExpressionFactory discovery and coercion. Cache the implementation choice
//! separately from ELManager's instance: newInstance must run a constructor
//! on every call, with the properties supplied by that caller.
use super::*;
use crate::java::classfile::{ABSTRACT, MethodRef, PUBLIC};
use crate::wasm::archive_runtime::{Import, el_configuration};
use crate::wasm::bytecode::{Value, concat::word, services};
use anyhow::Context;
use std::collections::BTreeSet;

const FACTORY: Builtin = Builtin::Servlet(ElFactory);
const ERROR: Builtin = Builtin::Servlet(ElException);
const OPTIONS: &str = "(Ljava/util/Properties;)V";
const DEFAULT: &str = "unjw.internal.ExpressionFactory";

struct Cache {
    map: u32,
    key: u32,
    value: u32,
}

impl Cache {
    fn lookup<R: Read + Seek>(
        class: u32,
        name: &'static str,
        key: u32,
        value: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Self> {
        let (ty, ctor) =
            collections::constructor(class, Builtin::Collections(C::IdentityHashMap), "()V", l)?;
        let map = l.builtin_global(name, Value::Ref(ty));
        c.extend([
            W::GlobalGet(map),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(ty),
            W::LocalTee(value),
            W::Call(ctor),
            W::LocalGet(value),
            W::GlobalSet(map),
            W::End,
            W::GlobalGet(map),
        ]);
        processor::emit_context_loader(class, l, c)?;
        c.extend([
            W::LocalTee(key),
            W::Call(virtual_call(
                MAP,
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::LocalTee(value),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        Ok(Self { map, key, value })
    }

    fn store<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
        c.extend([
            W::GlobalGet(self.map),
            W::LocalGet(self.key),
            W::LocalGet(self.value),
            W::Call(virtual_call(
                MAP,
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::Drop,
        ]);
        Ok(())
    }
}

pub(super) fn manager<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let cache = Cache::lookup(class, "jakarta/el/ELManager/factories", 0, 1, l, c)?;
    c.extend([
        W::Call(static_call(
            class,
            FACTORY,
            "newInstance",
            "()Ljakarta/el/ExpressionFactory;",
            l,
        )?),
        W::LocalSet(1),
    ]);
    cache.store(l, c)?;
    c.extend([W::End, W::LocalGet(1)]);
    Ok(vec![PAYLOAD; 2])
}

fn discover<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.push(W::Block(BlockType::Empty));
    if l.classes.declares_el_provider() {
        let service = Builtin::Services(services::Class::Loader);
        let iterator = Builtin::Collections(C::Iterator);
        c.extend([
            W::Call(l.class_mirror(class).1),
            W::Call(static_call(
                class,
                service,
                "load",
                "(Ljava/lang/Class;)Ljava/util/ServiceLoader;",
                l,
            )?),
            W::Call(virtual_call(
                service,
                "iterator",
                "()Ljava/util/Iterator;",
                l,
            )?),
            W::LocalTee(3),
            W::Call(virtual_call(iterator, "hasNext", "()Z", l)?),
            W::If(BlockType::Empty),
            W::LocalGet(3),
            W::Call(virtual_call(iterator, "next", "()Ljava/lang/Object;", l)?),
            W::Call(virtual_call(
                Builtin::Object,
                "getClass",
                "()Ljava/lang/Class;",
                l,
            )?),
            W::Call(virtual_call(
                Builtin::Class,
                "getName",
                "()Ljava/lang/String;",
                l,
            )?),
            W::LocalSet(2),
            W::Br(1),
            W::End,
        ]);
    }
    let property = static_call(
        class,
        Builtin::System,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    let string = l.runtime_string();
    let chars = l.classes.load("[C")?;
    c.extend([
        W::Call(word("java.home", l)),
        W::Call(property),
        W::LocalSet(2),
    ]);
    crate::wasm::bytecode::resource::optional_chars(2, string, chars, c);
    c.extend([
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(Import::ElConfiguration)),
        W::LocalSet(3),
        W::LocalTee(4),
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::I32Const(el_configuration::MALFORMED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalArgumentException),
    ));
    c.push(W::End);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::StructNewDefault(l.exception(Builtin::IOException)),
        W::RefNull(NULL_REF),
        true,
    ));
    c.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(3),
        cast(chars),
        W::StructNew(string),
        W::End,
    ]);
    select_nonempty(l, c)?;
    c.extend([
        W::Call(word("jakarta.el.ExpressionFactory", l)),
        W::Call(property),
    ]);
    select_nonempty(l, c)?;
    c.extend([W::Call(word(DEFAULT, l)), W::LocalSet(2), W::End]);
    Ok(())
}

// Exit the discovery block as soon as a non-blank class name is available.
fn select_nonempty<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::String,
            "trim",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(2),
        W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::End,
    ]);
    Ok(())
}

fn instantiate<R: Read + Seek>(
    class: u32,
    ty: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let init = l
        .construct(
            class,
            &MethodRef {
                class: name.into(),
                name: "<init>".into(),
                descriptor: desc.into(),
            },
            ty,
            ty,
        )?
        .context("EL provider constructor")?;
    c.push(W::Call(l.initialize(ty)));
    exceptions::open_catch(c);
    c.extend([l.new_object(ty), W::LocalTee(3)]);
    if desc == OPTIONS {
        c.push(W::LocalGet(0));
    }
    c.extend([W::Call(init), W::LocalGet(3), W::Return]);
    exceptions::close_catch(c);
    c.push(W::LocalSet(3));
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(3),
        W::RefNull(NULL_REF),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(())
}

pub(super) fn create<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // 0 properties, 1 context loader, 2 binary name, 3 iterator/config/result/cause, 4 status.
    let cache = Cache::lookup(class, "jakarta/el/ExpressionFactory/providers", 1, 2, l, c)?;
    discover(class, l, c)?;
    // The selected name survives a failed load. Changing a system property
    // must not redirect a retry under the same context class loader.
    cache.store(l, c)?;
    c.push(W::End);

    // Class.forName on an arbitrary name would link every class initializer
    // in the application. Only public ExpressionFactory subtypes can succeed.
    // CDI may already have indexed the entire archive. Reading its edges
    // is safe, but populating the CDI cache here would skip bean discovery.
    let names = {
        let scanned;
        let edges = if let Some(edges) = &l.bean_subtypes {
            edges
        } else {
            scanned = l.classes.bean_subtypes(|_| {});
            &scanned
        };
        let mut pending = vec![FACTORY.name()];
        let mut names = BTreeSet::new();
        while let Some(parent) = pending.pop() {
            if let Some(children) = edges.get(parent) {
                for name in children {
                    if names.insert(name.clone()) {
                        pending.push(name.as_str());
                    }
                }
            }
        }
        names
    };
    for name in names {
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        if file.access & (PUBLIC | ABSTRACT) != PUBLIC {
            continue;
        }
        let constructor = |desc: &str| {
            file.methods
                .iter()
                .any(|m| m.name == "<init>" && m.access & PUBLIC != 0 && m.descriptor == desc)
        };
        let Ok(ty) = l.allocate(class, &name) else {
            continue;
        };
        c.extend([
            W::Call(word(&name.replace('/', "."), l)),
            W::LocalGet(2),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
        ]);
        if constructor(OPTIONS) {
            c.extend([
                W::LocalGet(0),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            instantiate(class, ty, &name, OPTIONS, l, c)?;
            c.push(W::End);
        }
        if constructor("()V") {
            instantiate(class, ty, &name, "()V", l, c)?;
        } else {
            c.extend(exceptions::new_throwable(
                l.exception(ERROR),
                W::StructNewDefault(l.exception(Builtin::NoSuchMethodException)),
                W::RefNull(NULL_REF),
                true,
            ));
            c.push(W::Throw(exceptions::TAG));
        }
        c.push(W::End);
    }
    c.extend([
        W::Call(word(DEFAULT, l)),
        W::LocalGet(2),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::StructNewDefault(l.exception(Builtin::ClassNotFoundException)),
        W::LocalGet(2),
        true,
    ));
    c.extend([W::Throw(exceptions::TAG), W::End]);
    c.push(W::StructNewDefault(l.el_fallback_type(class)));
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
