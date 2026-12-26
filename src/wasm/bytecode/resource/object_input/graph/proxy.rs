//! TC_PROXYCLASSDESC contains ordered interface names instead of a field table.
use super::*;
use crate::wasm::bytecode::{instant::static_call, resource::lookup};

const CLASSES: &str = "[Ljava/lang/Class;";

pub(in crate::wasm::bytecode::resource::object_input) fn resolve<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let app = linker.application_loader();
    let loader = W::Call(linker.loader(app));
    resolve_interfaces(stream, 1, 2, loader, linker, code)
}

// Both object streams and RMI resolve a complete list with one loader.
// The generated path returns the proxy class directly, or throws.
pub(in crate::wasm::bytecode) fn resolve_interfaces<R: Read + Seek>(
    stream: u32,
    names: u32,
    base: u32,
    use_loader: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let [length, index, interfaces, loader, nonpublic, interface, temporary] =
        std::array::from_fn(|i| base + i as u32);
    let classes = linker.classes.load(CLASSES)?;
    let array = linker
        .classes
        .reference_array()
        .expect("proxy interface storage");
    let loader_of = virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        linker,
    )?;
    let lookup = static_call(
        stream,
        Builtin::Class,
        "forName",
        "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;",
        linker,
    )?;
    nonnull(names, linker, code);
    code.extend([
        W::LocalGet(names),
        cast(array),
        W::ArrayLen,
        W::LocalTee(length),
        linker.new_array(classes),
        W::LocalSet(interfaces),
        use_loader,
        W::LocalSet(loader),
    ]);
    fields::loop_over(index, length, code);
    code.extend([
        W::LocalGet(names),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::I32Const(0),
        W::LocalGet(loader),
        W::Call(lookup),
        W::LocalTee(interface),
        W::Call(virtual_call(Builtin::Class, "getModifiers", "()I", linker)?),
        W::I32Const(i32::from(PUBLIC)),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(interface),
        W::Call(loader_of),
        W::LocalSet(temporary),
        W::LocalGet(nonpublic),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(nonpublic),
        W::Call(loader_of),
        W::LocalGet(temporary),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        Builtin::IllegalAccessError,
        "conflicting non-public interface class loaders",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::End,
        W::LocalGet(interface),
        W::LocalSet(nonpublic),
        W::End,
        W::LocalGet(interfaces),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(interface),
        W::ArraySet(array),
    ]);
    fields::next(index, code);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(nonpublic),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(loader),
        W::Else,
        W::LocalGet(nonpublic),
        W::Call(loader_of),
        W::End,
        W::LocalGet(interfaces),
        // Prefer the archive's registered shapes. In shared runtime mode the
        // proxy factory can also define any interface list found only on wire.
        W::Call(linker.call_with_hint(
            stream,
            &MethodRef {
                class: Builtin::Proxy.name().into(),
                name: "getProxyClass".into(),
                descriptor: "(Ljava/lang/ClassLoader;[Ljava/lang/Class;)Ljava/lang/Class;".into(),
            },
            false,
            None,
            None,
            linker.classes.shared_builtin_state(),
        )?),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(temporary),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::IllegalArgumentException),
        )),
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ClassNotFoundException),
        W::LocalGet(temporary),
        null(),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(temporary),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

// Reuse the descriptor reader's scratch locals. Return the descriptor in
// local 2 and the resolved class mirror in local 5 for the common tail.
pub(super) fn read<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (value, index, names, mirror, scratch, count) = (2, 3, 4, 5, 6, 7);
    let strings = linker.classes.load("[Ljava/lang/String;")?;
    let array = linker
        .classes
        .reference_array()
        .expect("interface names storage");
    code.extend([W::StructNewDefault(wire), W::LocalSet(value)]);
    handles::save(stream, value, None, index, names, mirror, linker, code)?;
    scalar(stream, 4, linker, code)?;
    code.extend([
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    fail(CORRUPTED, "negative proxy interface count", linker, code);
    code.extend([
        W::End,
        W::LocalGet(count),
        W::I32Const(65535),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "interface limit exceeded", linker, code);
    code.extend([
        W::End,
        W::LocalGet(count),
        linker.new_array(strings),
        W::LocalSet(names),
        W::I32Const(0),
        W::LocalSet(index),
    ]);
    fields::loop_over(index, count, code);
    utf(linker, code);
    code.push(W::LocalSet(scratch));
    lookup::remap_name(scratch, false, linker, code)?;
    code.extend([
        W::LocalGet(names),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(scratch),
        W::ArraySet(array),
    ]);
    fields::next(index, code);

    let block = linker.classes.load_builtin(BLOCK);
    field(stream, FRAMING, 0, code);
    code.push(W::LocalSet(scratch));
    block::resume(block, scratch, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(names),
        W::Call(protected(
            stream,
            "resolveProxyClass",
            RESOLVE_PROXY_CLASS,
            linker,
        )?),
        W::LocalTee(mirror),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    fail(Builtin::ClassNotFoundException, "null class", linker, code);
    code.extend([
        W::End,
        W::LocalGet(mirror),
        W::Call(static_call(
            stream,
            Builtin::Proxy,
            "isProxyClass",
            "(Ljava/lang/Class;)Z",
            linker,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_CLASS, "Not a proxy", linker, code);
    code.push(W::End);
    if linker.classes.target_release() >= 9 {
        field(stream, FILTER, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(mirror),
            W::Call(virtual_call(
                Builtin::Class,
                "getInterfaces",
                "()[Ljava/lang/Class;",
                linker,
            )?),
            W::LocalTee(names),
            cast(array),
            W::ArrayLen,
            W::LocalSet(count),
            W::I32Const(0),
            W::LocalSet(index),
        ]);
        fields::loop_over(index, count, code);
        code.extend([
            W::LocalGet(0),
            W::LocalGet(names),
            cast(array),
            W::LocalGet(index),
            W::ArrayGet(array),
            W::I32Const(-1),
            W::Call(linker.object_graph(Helper::Check)),
        ]);
        fields::next(index, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(mirror),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(scratch),
    ]);
    for field in [NAME, STREAM_NAME] {
        put(wire, field, value, [W::LocalGet(scratch)], code);
    }
    put(
        wire,
        wire_values::FLAGS,
        value,
        [W::I32Const(wire_values::SERIALIZABLE)],
        code,
    );
    put(
        wire,
        wire_values::MIRROR,
        value,
        [W::LocalGet(mirror)],
        code,
    );
    for (field, kind) in [
        (fields::NAMES, "[Ljava/lang/Object;"),
        (fields::KINDS, "[B"),
        (SIGNATURES, "[Ljava/lang/Object;"),
    ] {
        put(
            wire,
            field,
            value,
            [
                W::I32Const(0),
                W::ArrayNewDefault(linker.classes.load(kind)?),
            ],
            code,
        );
    }
    Ok(())
}
