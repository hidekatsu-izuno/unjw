//! Consume caller-owned mappings only after choosing the built-in provider.
use super::*;
use crate::wasm::{archive_runtime::Import, bytecode::resource};

pub(in crate::wasm::bytecode::bean_validation) const DESC: &str =
    "(Ljava/util/Set;Lunjw/internal/ValidatorFactory;)V";

// Static arguments: stream set, factory. Locals: iterator, byte arrays,
// stream, index/status, exception, linked XML, pending read exception.
pub(super) fn emit<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let bytes = l.classes.load("[B")?;
    let read = virtual_call(Builtin::InputStream, "readAllBytes", "()[B", l)?;
    let reset = virtual_call(Builtin::InputStream, "reset", "()V", l)?;
    let factory = l.builtin_instance(B(BuiltinFactory));
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(J(C::Set), "isEmpty", "()Z", l)?),
        W::If(EMPTY),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(J(C::Set), "size", "()I", l)?),
        W::ArrayNewDefault(array),
        W::LocalSet(3),
        W::LocalGet(0),
        W::Call(virtual_call(
            J(C::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        W::LocalSet(2),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(2),
        W::Call(virtual_call(J(C::Iterator), "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(2),
        W::Call(virtual_call(J(C::Iterator), "next", OBJECT, l)?),
        W::LocalTee(4),
        W::I32Const(i32::MAX),
        W::Call(virtual_call(Builtin::InputStream, "mark", "(I)V", l)?),
        W::Block(EMPTY),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(3),
        cast(array),
        W::LocalGet(5),
        W::LocalGet(4),
        W::Call(read),
        W::ArraySet(array),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalSet(8),
        W::LocalGet(4),
        W::Call(reset),
        W::LocalGet(8),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(4),
        W::Call(reset),
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(5),
        W::Br(0),
        W::End,
        W::End,
    ]);
    // Compare against the actual packaged resources. Do not embed a second
    // copy in the generated code. Never enable a plan that failed to link.
    let catalog = index::mappings::catalog(l)?;
    if let Some(spec) = l.classes.validation_xml()?
        && (!spec.mappings.is_empty() || !catalog.positions.is_empty())
        && index::mappings::definition_error(&spec, l).is_none()
        && index::mappings::resolve(&spec, l).is_some()
    {
        let paths = spec.mappings.iter().chain(&catalog.additional.mappings);
        let count = spec.mappings.len() + catalog.additional.mappings.len();
        // Seed the factory mask in bulk. Emitting a struct.get per member
        // would grow the code and operand stack with the XML document.
        let defaults: Vec<u8> = catalog
            .positions
            .values()
            .map(|&(_, active)| active)
            .chain(catalog.member_defaults.iter().copied())
            .chain(std::iter::repeat_n(true, spec.definitions.len()))
            .chain(std::iter::repeat_n(
                false,
                catalog.bound_bytes + catalog.rule_bytes,
            ))
            .map(u8::from)
            .collect();
        let size = defaults.len() as i32;
        if defaults.iter().all(|&value| value == 1) {
            field(factory, 9, 1, c);
            c.extend([W::I32Const(size), W::ArrayNew(bytes)]);
        } else if defaults.iter().all(|&value| value == 0) {
            c.extend([W::I32Const(size), W::ArrayNewDefault(bytes)]);
        } else {
            field(factory, 9, 1, c);
            c.extend([
                W::If(BlockType::Result(PAYLOAD)),
                W::I32Const(0),
                W::I32Const(size),
                W::ArrayNewData {
                    array_type_index: bytes,
                    array_data_index: l.passive_data(defaults),
                },
                W::Else,
                W::I32Const(size),
                W::ArrayNewDefault(bytes),
                W::End,
            ]);
        }
        c.extend([
            W::LocalSet(9),
            W::I32Const((count + catalog.literals.len()) as i32),
            W::ArrayNewDefault(array),
            W::LocalSet(7),
        ]);
        for (i, path) in paths.enumerate() {
            c.extend([
                W::LocalGet(7),
                cast(array),
                W::I32Const(i as i32),
                W::Call(concat::word(path.trim_start_matches('/'), l)),
                W::RefNull(NULL_REF),
                W::I32Const(i32::from(resource::SYSTEM)),
                W::I32Const(0),
                W::Call(l.indexed_resources(resource::Lookup::Stream)),
                W::LocalTee(4),
                W::Call(read),
                W::ArraySet(array),
                W::LocalGet(4),
                W::Call(virtual_call(Builtin::InputStream, "close", "()V", l)?),
            ]);
        }
        for (i, xml) in catalog.literals.iter().enumerate() {
            c.extend([
                W::LocalGet(7),
                cast(array),
                W::I32Const((count + i) as i32),
                W::Call(concat::word(xml, l)),
                W::Call(concat::word("UTF-8", l)),
                W::Call(virtual_call(
                    Builtin::String,
                    "getBytes",
                    "(Ljava/lang/String;)[B",
                    l,
                )?),
                W::ArraySet(array),
            ]);
        }
    }
    c.extend([
        W::LocalGet(3),
        cast(array),
        W::LocalGet(7),
        W::RefCastNullable(wasm_encoder::HeapType::Concrete(array)),
        W::LocalGet(9),
        W::RefCastNullable(wasm_encoder::HeapType::Concrete(bytes)),
    ]);
    field(factory, 9, 1, c);
    c.extend([
        // Bit 1 distinguishes modules that reserve slots for Min and Max.
        W::I32Const(2),
        W::I32Or,
        W::Call(l.import(Import::ValidationMappings)),
        W::LocalTee(5),
        W::I32Const(1),
        W::I32Eq,
        W::If(EMPTY),
        W::LocalGet(1),
        cast(factory),
        W::I32Const(1),
        set(factory, 9),
        W::LocalGet(1),
        cast(factory),
        W::LocalGet(9),
    ]);
    if index::uses_descriptor_context(l)? {
        c.extend([
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 3,
            },
        ]);
    }
    c.extend([set(factory, 11), W::End]);
    for (code, message) in [
        (
            -1,
            "Invalid or duplicate constraint declaration in Configuration.addMapping()",
        ),
        (
            -2,
            "Configuration.addMapping() declarations differ from the available compiled constraints or duplicate active XML",
        ),
    ] {
        c.extend([W::LocalGet(5), W::I32Const(code), W::I32Eq, W::If(EMPTY)]);
        let text = concat::word(message, l);
        exceptions::throw_new_with_message(l.exception(ERROR), W::Call(text), c);
        c.push(W::End);
    }
    c.push(W::Return);
    wrap(
        "Cannot read Configuration.addMapping() stream",
        false,
        Builtin::IOException,
        l,
        c,
    );
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}
