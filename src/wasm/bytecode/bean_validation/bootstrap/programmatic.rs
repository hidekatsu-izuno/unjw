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
    let scalar_schema = (!catalog.scalars.is_empty())
        .then(|| crate::wasm::validation_xml::mappings::scalars::encode(&catalog.scalars));
    let settings = l.classes.validation_xml()?;
    let preserve_defaults = settings.as_ref().is_some_and(|s| !s.mappings.is_empty());
    if let Some(spec) = settings
        && (!spec.mappings.is_empty()
            || !catalog.positions.is_empty()
            || !catalog.definition_defaults.is_empty())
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
            .chain(catalog.definition_defaults.iter().copied())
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
            W::I32Const(
                (count + catalog.literals.len() + usize::from(scalar_schema.is_some())) as i32,
            ),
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
        for (i, xml) in catalog
            .literals
            .iter()
            .chain(scalar_schema.iter())
            .enumerate()
        {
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
        // Bit 1 reserves long bounds, bit 2 combines declarations, bit 3
        // preserves primary choices for default XML mappings.
        // Bits 4 and 5 append decimal and pattern text to the mask.
        // Bit 6 stores the decimal inclusion policy in the length word.
        // Bit 7 adds ordered Pattern.Flag values to the text area.
        // Bit 8 adds bean-level and cross-parameter selection slots.
        // Bit 9 reserves a flag even for a single class constraint, so
        // that a bean can retain its members and omit the class site.
        // Bit 10 enables separate errors for missing beans and members.
        // Upper half selects the same Java charset registry as discovery.
        W::I32Const(
            (i32::from(l.classes.target_release()) << 16)
                | 2
                | 4
                | 16
                | 32
                | 64
                | 128
                | 256
                | 512
                | 1024
                | crate::wasm::validation_xml::mappings::VALIDATOR_BOUNDS
                | if scalar_schema.is_some() {
                    crate::wasm::validation_xml::mappings::CUSTOM_SCALARS
                } else {
                    0
                }
                | if preserve_defaults { 8 } else { 0 },
        ),
        W::I32Or,
        W::Call(l.import(Import::ValidationMappings)),
        W::LocalTee(5),
        W::I32Const(2),
        W::I32Eq,
        W::If(EMPTY),
        W::LocalGet(3),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        cast(bytes),
        W::LocalSet(9),
    ]);
    let check_classes = catalog.scalars.values().any(|fields| fields.uses_classes());
    if check_classes {
        // The private supplied array now has the mask in slot zero, so it
        // already satisfies the XML readers' descriptor context contract.
        c.push(W::Block(EMPTY));
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(3),
            W::LocalGet(9),
            cast(bytes),
            W::ArrayLen,
            W::I32Const(4),
            W::I32Sub,
            W::LocalTee(5),
            W::I32Const(0),
            W::Call(descriptor_call("unjwXmlInteger", XML_INTEGER, l)?),
            W::LocalSet(10),
            W::Loop(EMPTY),
            W::LocalGet(10),
            W::I32Eqz,
            W::BrIf(3),
            W::LocalGet(3),
            W::LocalGet(5),
            W::I32Const(8),
            W::I32Sub,
            W::LocalTee(5),
            W::RefNull(NULL_REF),
            W::Call(descriptor_call("unjwXmlText", XML_TEXT, l)?),
        ]);
        xml_array::resolve_class(l, c);
        c.extend([
            W::Drop,
            W::LocalGet(10),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(10),
            W::Br(0),
            W::End,
        ]);
        wrap(
            "Unknown class in Configuration.addMapping()",
            false,
            Builtin::ClassNotFoundException,
            l,
            c,
        );
        c.push(W::End);
    }
    c.extend([
        W::I32Const(1),
        W::LocalSet(5),
        W::End,
        W::LocalGet(5),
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
            W::RefNull(NULL_REF), // bean XML patterns
            W::RefNull(NULL_REF), // executable XML patterns
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 5,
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
        (
            -3,
            "Configuration.addMapping() refers to a bean outside the compiled validation mappings",
        ),
        (
            -4,
            "Configuration.addMapping() refers to a member or signature outside the compiled validation mappings",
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
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ];
    if check_classes {
        locals.push(ValType::I32);
    }
    Ok(locals)
}
