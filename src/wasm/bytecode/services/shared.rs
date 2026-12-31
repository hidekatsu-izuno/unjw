//! Guest-wide providers for JDK factories, shared with classes defined at runtime.
use super::*;
use crate::wasm::{archive_runtime::Import, bytecode::text};

pub(in crate::wasm::bytecode) const BUNDLE_CONTROL: u8 = text::spi::PROVIDERS.len() as u8;
const _: () = assert!(
    BUNDLE_CONTROL as usize + 1 == crate::wasm::dynamic_class::SHARED_PROVIDER_EXPORTS.len()
);

pub(in crate::wasm::bytecode) fn has_bundle_control<R: Read + Seek>(linker: &Linker<R>) -> bool {
    linker.archive_shared_providers & (1 << BUNDLE_CONTROL) != 0
        || linker.classes.declares_bundle_control_provider()
}

// Only for internal loaders which are never exposed to ServiceLoader.reload().
// Drain the iterator before publishing its list so no catalogue-local IDs or
// partially initialized providers escape to a different Wasm instance.
fn module_instances<R: Read + Seek>(
    service: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let loader = Builtin::Services(Loader);
    let class = linker.builtin_instance(loader);
    let iterator = Builtin::Collections(collections::Class::Iterator);
    if linker.classes.target_release() == 8 {
        code.push(W::Call(linker.class_mirror(service).1));
        code.push(W::Call(super::super::instant::static_call(
            class,
            loader,
            "loadInstalled",
            "(Ljava/lang/Class;)Ljava/util/ServiceLoader;",
            linker,
        )?));
    } else {
        module_loader(service, 0, linker, code);
    }
    code.extend([
        W::LocalTee(0),
        W::Call(invoke_virtual(loader, "iterator", ITERATOR, linker)?),
        W::LocalSet(1),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(invoke_virtual(iterator, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::Call(invoke_virtual(iterator, "next", ELEMENT, linker)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(get(class, CACHE, 0));
    Ok(())
}

// A factory and getAvailableLocales share the same instances for one SPI.
// Keep ServiceLoader.load() calls made by the application independent.
pub(in crate::wasm::bytecode) fn instances<R: Read + Seek>(
    index: u8,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let list = linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList));
    let result = Value::Ref(list);
    let cache = linker.global(result);
    let mut code = vec![W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)];
    let locals = if linker.archive_shared_providers & (1 << index) != 0 {
        code.extend([
            W::I32Const(i32::from(index)),
            W::Call(linker.import(Import::SharedProviders)),
        ]);
        0
    } else {
        let ty = linker.classes.load_builtin(if index == BUNDLE_CONTROL {
            Builtin::Collections(collections::Class::BundleControlProvider)
        } else {
            Builtin::Text(text::spi::PROVIDERS[index as usize])
        });
        module_instances(ty, linker, &mut code)?;
        2
    };
    code.extend([W::GlobalSet(cache), W::End, W::GlobalGet(cache), W::End]);
    Ok((
        Signature {
            params: vec![],
            result: Some(result),
        },
        Body::new(vec![PAYLOAD; locals], code),
    ))
}

// Register the concrete receivers only when another image actually requests
// them. Publishing during local discovery would force ordinary factories
// through the cross-image dispatch path even without a dynamic caller.
pub(in crate::wasm::bytecode) fn export<R: Read + Seek>(
    index: u8,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let result =
        Value::Ref(linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList)));
    let published = linker.global(result);
    let mut code = vec![
        W::GlobalGet(published),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ];
    providers(index, 0, 1, 2, linker, &mut code)?;
    linker.publish_shared_object(2, &mut code);
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::GlobalSet(published),
        W::End,
        W::GlobalGet(published),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![],
            result: Some(result),
        },
        Body::new([PAYLOAD, ValType::I32, PAYLOAD], code),
    ))
}

// Iterate the private list by index, without allocating an iterator for
// every factory call or fallback locale. Advance before the caller's br_if.
pub(in crate::wasm::bytecode) fn providers<R: Read + Seek>(
    service: u8,
    list: u32,
    position: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = Builtin::Collections(collections::Class::ArrayList);
    code.extend([
        W::Call(linker.shared_providers(service)),
        W::LocalSet(list),
        W::I32Const(0),
        W::LocalSet(position),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(position),
        W::LocalGet(list),
        W::Call(invoke_virtual(ty, "size", "()I", linker)?),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(list),
        W::LocalGet(position),
        W::Call(invoke_virtual(ty, "get", "(I)Ljava/lang/Object;", linker)?),
        W::LocalSet(current),
        W::LocalGet(position),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(position),
    ]);
    Ok(())
}
