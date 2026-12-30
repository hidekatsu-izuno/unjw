//! Compile the deployment's validation.xml. Reading its metadata must never
//! run application constructors, even when a configured class is missing.
use super::super::exceptions;
use super::*;
use std::collections::BTreeSet;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Query {
    Service(usize),
    Extractors,
    Mappings,
    Enabled,
    Types,
    Properties,
}

pub(super) fn metadata<R: Read + Seek>(
    query: Query,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Some(spec) = l.classes.validation_xml()? else {
        throw(ERROR, l, c);
        return Ok(vec![]);
    };
    match query {
        Query::Service(slot) => c.push(match &spec.services[slot] {
            Some(name) => W::Call(concat::word(name, l)),
            None => W::RefNull(NULL_REF),
        }),
        Query::Enabled => c.push(W::I32Const(i32::from(spec.enabled))),
        Query::Properties => {
            custom::metadata::collection(J(C::LinkedHashMap), 1, l, c)?;
            for (name, value) in &spec.properties {
                c.extend([
                    W::LocalGet(1),
                    W::Call(concat::word(name, l)),
                    W::Call(concat::word(value, l)),
                    W::Call(virtual_call(
                        J(C::Map),
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Drop,
                ]);
            }
            c.push(W::LocalGet(1));
            return Ok(vec![PAYLOAD]);
        }
        Query::Types | Query::Mappings | Query::Extractors => {
            custom::metadata::collection(J(C::LinkedHashSet), 1, l, c)?;
            let add = virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?;
            if matches!(query, Query::Types) {
                let ty = Builtin::Annotation(annotation::Class::Jakarta(
                    annotation::jakarta::Class::ExecutableType,
                ));
                for &name in &spec.types {
                    let constant = l.object_constant(ty, name);
                    c.extend([
                        W::LocalGet(1),
                        W::Call(l.initialize(constant.owner)),
                        W::GlobalGet(constant.index),
                        W::Call(add),
                        W::Drop,
                    ]);
                }
            } else {
                let names = if matches!(query, Query::Mappings) {
                    &spec.mappings
                } else {
                    &spec.extractors
                };
                for name in names {
                    c.extend([
                        W::LocalGet(1),
                        W::Call(concat::word(&name, l)),
                        W::Call(add),
                        W::Drop,
                    ]);
                }
            }
            c.push(W::LocalGet(1));
            return Ok(vec![PAYLOAD]);
        }
    }
    Ok(vec![])
}

// Locals in Configuration.buildValidatorFactory after the registration
// snapshot: 1 is the factory, 2 is scratch and 3 is the caller's registrations.
fn instantiate<R: Read + Seek>(
    binary: &str,
    tag: usize,
    interface: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use crate::java::classfile::MethodRef;
    // Even a programmatic override does not suppress construction of
    // the XML service. Preserve the exception chain of reflective creation.
    let (number, role, detail) = match tag {
        2 => (98, "traversable resolver", "traversable resolver"),
        1 => (97, "message interpolator", "message interpolator"),
        3 => (
            95,
            "constraint factory",
            "constraint validator factory class",
        ),
        4 => (
            120,
            "parameter name provider",
            "parameter name provider class",
        ),
        5 => (201, "clock provider", "clock provider class"),
        6 => (206, "value extractor", "value extractor class"),
        _ => unreachable!(),
    };
    let wrap = |cause: Builtin, message: Option<String>, l: &mut Linker<R>, c: &mut Code| {
        let middle = if cause == Builtin::ClassNotFoundException {
            format!("HV000065: Unable to load class: {binary}.")
        } else {
            format!("HV000064: Unable to instantiate {detail}: {binary}.")
        };
        for (class, detail) in [
            (cause, message),
            (ERROR, Some(middle)),
            (
                ERROR,
                Some(format!(
                    "HV{number:06}: Unable to instantiate {role} class {binary}."
                )),
            ),
        ] {
            c.push(W::LocalSet(2));
            let message = detail.map_or(W::RefNull(NULL_REF), |s| W::Call(concat::word(&s, l)));
            c.extend(exceptions::new_throwable(
                l.exception(class),
                W::LocalGet(2),
                message,
                true,
            ));
        }
        c.push(W::Throw(exceptions::TAG));
    };
    let name = binary.replace('.', "/");
    let Some(file) = l.classes.bean_file(&name) else {
        if l.classes.runtime_class(&name).is_some() {
            throw(Builtin::ClassCastException, l, c);
        } else {
            c.push(W::RefNull(NULL_REF));
            wrap(
                Builtin::ClassNotFoundException,
                Some(binary.to_owned()),
                l,
                c,
            );
        }
        return Ok(());
    };
    let failure = if !file
        .methods
        .iter()
        .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0)
    {
        Some((
            Builtin::NoSuchMethodException,
            Some(format!("{binary}.<init>()")),
        ))
    } else if file.access & PUBLIC == 0 {
        Some((Builtin::IllegalAccessException, None))
    } else if file.access & (ABSTRACT | INTERFACE) != 0 {
        Some((Builtin::InstantiationException, None))
    } else {
        None
    };
    if let Some((kind, message)) = failure {
        c.push(W::RefNull(NULL_REF));
        wrap(kind, message, l, c);
        return Ok(());
    }
    let class = l.classes.load(&name)?;
    let expected = l.classes.load_builtin(interface);
    let ty = l.allocate(class, &name)?;
    let ctor = MethodRef {
        class: name,
        name: "<init>".to_owned(),
        descriptor: "()V".to_owned(),
    };
    let Some(init) = l.construct(class, &ctor, ty, ty)? else {
        throw(ERROR, l, c);
        return Ok(());
    };
    c.extend([W::Call(l.initialize(ty)), W::Block(EMPTY)]);
    exceptions::open_catch(c);
    c.extend([l.new_object(ty), W::LocalTee(2), W::Call(init), W::Br(2)]);
    exceptions::close_catch(c);
    wrap(Builtin::InvocationTargetException, None, l, c);
    c.push(W::End);
    if !l.classes.is_assignable(class, expected) {
        throw(Builtin::ClassCastException, l, c);
    }
    Ok(())
}

pub(super) fn apply<R: Read + Seek>(
    class: u32,
    factory: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let info = l.builtin_instance(B(BootstrapInfoImpl));
    field(class, 0, 0, c);
    c.extend([
        cast(info),
        W::StructGet {
            struct_type_index: info,
            field_index: 0,
        },
        W::I32Eqz,
        W::If(EMPTY),
    ]);
    let Some(spec) = l.classes.validation_xml()? else {
        throw(ERROR, l, c);
        c.push(W::End);
        return Ok(());
    };
    if let Some(error) = index::mappings::definition_error(&spec, l) {
        throw(error, l, c);
        c.push(W::End);
        return Ok(());
    }
    // Provider selection is deferred to bootstrap::finish so an explicit
    // provider or ignoreXmlConfiguration can take precedence.
    if index::mappings::resolve(&spec, l).is_none() {
        let detail = concat::word("Unsupported validation.xml constraint mapping", l);
        super::super::exceptions::throw_new_with_message(l.exception(ERROR), W::Call(detail), c);
        c.push(W::End);
        return Ok(());
    }
    if !spec.mappings.is_empty() {
        c.extend([
            W::LocalGet(1),
            cast(factory),
            W::I32Const(1),
            W::StructSet {
                struct_type_index: factory,
                field_index: 9,
            },
        ]);
    }
    for (tag, slot, interface) in [
        (1, 8, B(Interpolator)),
        (2, 10, B(Traversable)),
        (3, 5, instances::provider()),
        (4, 4, B(NameProvider)),
        (
            5,
            3,
            Builtin::by_name("jakarta/validation/ClockProvider").unwrap(),
        ),
    ] {
        let Some(name) = &spec.services[tag] else {
            continue;
        };
        instantiate(name, tag, interface, l, c)?;
        field(factory, slot, 1, c);
        c.extend([W::RefIsNull, W::If(EMPTY), W::LocalGet(1), cast(factory)]);
        c.push(W::LocalGet(2));
        c.extend([
            W::StructSet {
                struct_type_index: factory,
                field_index: slot,
            },
            W::End,
        ]);
    }
    if !spec.extractors.is_empty() {
        let catalogue = extractor::context::catalogue(l)?;
        let array = l.classes.load("[Ljava/lang/Object;")?;
        let mut seen = BTreeSet::new();
        for binary in &spec.extractors {
            let name = binary.replace('.', "/");
            let Some(slot) = extractor::providers::xml_slot(l, &catalogue, &name)? else {
                throw(ERROR, l, c);
                break;
            };
            if !seen.insert(slot) {
                throw(B(ExtractorDeclaration), l, c);
                break;
            }
            instantiate(
                binary,
                6,
                Builtin::by_name(extractor::providers::SERVICE).unwrap(),
                l,
                c,
            )?;
            c.extend([
                W::LocalGet(3),
                cast(array),
                W::I32Const(slot as i32),
                W::ArrayGet(array),
                W::RefIsNull,
                W::If(EMPTY),
                W::LocalGet(4),
                cast(array),
                W::I32Const(slot as i32),
            ]);
            c.push(W::LocalGet(2));
            c.extend([W::ArraySet(array), W::End]);
        }
    }
    // A composed descriptor can combine deployment and programmatic
    // definitions. Its own ID cannot identify the defaults of every child.
    // Reserve null for deployment defaults and use an explicit empty mask
    // when ignoreXmlConfiguration disables them all.
    let catalog = index::mappings::catalog(l)?;
    if catalog.definition_defaults.contains(&true) && catalog.definition_defaults.contains(&false) {
        let bytes = l.classes.load("[B")?;
        let array = l.classes.load("[Ljava/lang/Object;")?;
        let len = catalog.positions.len()
            + catalog.member_defaults.len()
            + catalog.definition_defaults.len()
            + catalog.bound_bytes
            + catalog.rule_bytes;
        c.extend([
            W::Else,
            W::LocalGet(1),
            cast(factory),
            W::I32Const(len as i32),
            W::ArrayNewDefault(bytes),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF), // bean XML patterns
            W::RefNull(NULL_REF), // executable XML patterns
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 5,
            },
            W::StructSet {
                struct_type_index: factory,
                field_index: 11,
            },
        ]);
    }
    c.push(W::End);
    Ok(())
}
