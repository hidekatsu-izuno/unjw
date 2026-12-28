//! Each configuration or validator context has its own registration slots.
//! Snapshot precedence is context, factory configuration, then services.
use super::*;
use crate::java::classfile::ClassFile;

pub(in crate::wasm::bytecode::bean_validation) fn collect(
    registry: &mut Extractors,
    file: &ClassFile,
) -> Result<()> {
    if !file.interfaces.iter().any(|i| i == providers::SERVICE) {
        return Ok(());
    }
    if let Some(provider) = providers::declaration(file)? {
        if let Some(slot) = registry
            .providers
            .iter()
            .position(|p| p.container == provider.container && p.argument == provider.argument)
        {
            registry.providers[slot].alternates.push(file.name.clone());
        } else {
            registry.providers.push(provider);
        }
    }
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn catalogue<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<Extractors> {
    let mut catalogue = Extractors::default();
    catalogue.services(l)?;
    for name in l.classes.classpath_class_names() {
        if let Some(file) = l.classes.bean_file(&name) {
            collect(&mut catalogue, &file)?;
        }
    }
    Ok(catalogue)
}

pub(in crate::wasm::bytecode::bean_validation) fn create<R: Read + Seek>(
    kind: Class,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let slots = catalogue(l)?.providers.len();
    c.extend([
        if kind == ConfigurationImpl {
            W::StructNewDefault(l.builtin_instance(B(BootstrapInfoImpl)))
        } else {
            W::LocalGet(0)
        },
        W::I32Const(slots as i32),
        W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    if kind == ConfigurationImpl {
        c.push(W::StructNewDefault(l.builtin_instance(B(DefaultServices))));
    }
    c.push(W::RefNull(NULL_REF));
    if kind == ConfigurationImpl {
        // Properties, programmatic mappings, traversal, resolver, active
        // factory, XML streams and the resolved extractor array for the SPI.
        c.extend((0..7).map(|_| W::RefNull(NULL_REF)));
    } else {
        c.push(W::RefNull(NULL_REF)); // validator context traversal override
    }
    c.push(W::StructNew(l.builtin_instance(B(kind))));
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn add<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let error = if l.classes.builtin(class) == Some(B(ConfigurationImpl)) {
        ILLEGAL
    } else {
        Builtin::NullPointerException
    };
    nonnull_with(1, error, l, c);
    let catalogue = catalogue(l)?;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    field(class, 1, 0, c);
    c.push(W::LocalSet(2));
    for (slot, p) in catalogue.providers.iter().enumerate() {
        for name in std::iter::once(&p.implementation)
            .chain(p.alternates.iter().filter(|s| **s != p.implementation))
        {
            let ty = l.classes.load(name)?;
            c.push(W::LocalGet(1));
            l.type_test(ty, c);
            c.extend([
                W::If(EMPTY),
                W::LocalGet(2),
                cast(array),
                W::I32Const(slot as i32),
                W::ArrayGet(array),
                W::LocalSet(3),
                // The reference context keeps the new registration even when
                // the duplicate check reports a declaration exception.
                W::LocalGet(2),
                cast(array),
                W::I32Const(slot as i32),
                W::LocalGet(1),
                W::ArraySet(array),
                W::LocalGet(3),
                W::RefIsNull,
                W::I32Eqz,
                W::If(EMPTY),
            ]);
            throw(B(ExtractorDeclaration), l, c);
            c.extend([W::End, W::LocalGet(0), W::Return, W::End]);
        }
    }
    throw(B(ExtractorDefinition), l, c);
    Ok(vec![PAYLOAD; 2])
}

pub(in crate::wasm::bytecode::bean_validation) fn snapshot<R: Read + Seek>(
    class: u32,
    building_factory: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let factory = l.builtin_instance(B(BuiltinFactory));
    let array = l.classes.load("[Ljava/lang/Object;")?;
    if building_factory {
        // The normal bootstrap handles service initialization and locale selection.
        c.push(W::Call(static_call(
            class,
            B(ConfigurationImpl),
            "unjwBaseFactory",
            FACTORY,
            l,
        )?));
    } else {
        field(class, 0, 0, c);
    }
    c.push(W::LocalSet(1));
    field(factory, 1, 1, c);
    c.push(W::LocalSet(2));
    field(class, 1, 0, c);
    c.extend([
        W::LocalTee(3),
        cast(array),
        W::ArrayLen,
        W::ArrayNewDefault(array),
        W::LocalSet(4),
        // Default factories store only the leading service slots. A configured
        // factory already holds a full snapshot of the same catalogue.
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(4),
        cast(array),
        W::I32Const(0),
        W::LocalGet(2),
        cast(array),
        W::I32Const(0),
        W::LocalGet(2),
        cast(array),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        },
        W::End,
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(5),
        W::LocalGet(3),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(3),
        cast(array),
        W::LocalGet(5),
        W::ArrayGet(array),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(4),
        cast(array),
        W::LocalGet(5),
        W::LocalGet(2),
        W::ArraySet(array),
        W::End,
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(5),
        W::Br(0),
        W::End,
        W::End,
    ]);
    field(factory, 0, 1, c);
    c.push(W::LocalGet(4));
    if building_factory {
        field(factory, 2, 1, c);
        field(class, 2, 0, c);
        field(class, 3, 0, c);
        field(class, 4, 0, c);
        c.push(W::RefNull(NULL_REF));
        field(class, 5, 0, c);
        field(class, 6, 0, c);
        c.push(W::I32Const(0)); // XML mappings enabled by xml::apply
        field(class, 9, 0, c);
        c.push(W::RefNull(NULL_REF)); // optional per-bean XML selection
        c.push(W::StructNew(factory));
        if l.classes.has_validation_xml() {
            c.push(W::LocalSet(1));
            xml::apply(class, factory, l, c)?;
            c.push(W::LocalGet(1));
        }
        // Publish only after XML initialization succeeds. The registration
        // array remains separate for subsequent addValueExtractor calls.
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(4),
            W::StructSet {
                struct_type_index: class,
                field_index: config_state::RESOLVED_EXTRACTORS,
            },
        ]);
    } else {
        let inherit = |slot, parent, c: &mut Code| {
            field(class, slot, 0, c);
            c.extend([
                W::LocalTee(2),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            field(factory, parent, 1, c);
            c.extend([W::Else, W::LocalGet(2), W::End]);
        };
        inherit(2, 3, c);
        field(factory, 2, 1, c);
        inherit(3, 4, c);
        inherit(4, 5, c);
        c.push(W::LocalGet(1));
        inherit(5, 8, c);
        inherit(6, 10, c);
        c.push(W::StructNew(l.builtin_instance(B(Engine))));
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
