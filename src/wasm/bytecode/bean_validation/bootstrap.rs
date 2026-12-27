//! Jakarta Validation bootstrap. The caller's resolver and the fallback
//! resolver remain distinct even when both return the same provider.
use super::*;
use crate::wasm::bytecode::exceptions;

mod mapping_streams;
pub(super) use mapping_streams::add_xml;
const CONFIG_RESOLVER: u32 = 10;
pub(super) const ACTIVE_FACTORY: u32 = 11;
const XML_STREAMS: u32 = 12;

const CREATE: &str = "(Ljakarta/validation/spi/BootstrapState;)Ljakarta/validation/Configuration;";
const RESOLVER: &str = "()Ljakarta/validation/ValidationProviderResolver;";
const PROVIDERS: &str = "()Ljava/util/List;";
const LIST: Builtin = J(C::List);
const STATE: u32 = 1;
const RES: u32 = 2;
const CANDIDATES: u32 = 3;
const SELECTED: u32 = 4;
const REQUESTED: u32 = 5;
const FAILURE: u32 = 6;

fn set(ty: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: ty,
        field_index: index,
    }
}

pub(super) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match method {
        Method::ByProvider => {
            let specific = l.builtin_instance(B(SpecificBootstrapImpl));
            c.extend([W::RefNull(NULL_REF), W::LocalGet(0), W::StructNew(specific)]);
        }
        Method::Resolver => c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(1),
            set(class, 0),
            W::LocalGet(0),
        ]),
        Method::CurrentResolver => field(class, 0, 0, c),
        Method::DefaultResolver => {
            field(class, 1, 0, c);
            c.extend([
                W::RefIsNull,
                W::If(EMPTY),
                W::LocalGet(0),
                cast(class),
                W::StructNewDefault(l.builtin_instance(B(DefaultResolver))),
                set(class, 1),
                W::End,
            ]);
            field(class, 1, 0, c);
        }
        Method::Configure => return configure(class, l, c),
        Method::ProviderFactory => return build(class, l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}

// Catch only the exceptions covered by the bootstrap contract. In
// particular a provider's linkage error must propagate unchanged.
fn wrap<R: Read + Seek>(
    message: &str,
    preserve: bool,
    ty: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    exceptions::close_catch(c);
    c.push(W::LocalSet(FAILURE));
    for test in [ty, ERROR] {
        if test == ERROR && !preserve {
            break;
        }
        c.push(W::LocalGet(FAILURE));
        let id = l.classes.load_builtin(test);
        l.type_test(id, c);
        if test == ty {
            c.push(W::I32Eqz);
        }
        c.extend([
            W::If(EMPTY),
            W::LocalGet(FAILURE),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(FAILURE),
        W::Call(concat::word(message, l)),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
}

fn configure<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let specific = l.classes.builtin(class) == Some(B(SpecificBootstrapImpl));
    let generic = l.builtin_instance(B(GenericBootstrapImpl));
    let create = virtual_call_from(
        class,
        B(Provider),
        if specific {
            "createSpecializedConfiguration"
        } else {
            "createGenericConfiguration"
        },
        CREATE,
        l,
    )?;
    let list = virtual_call_from(
        class,
        B(ProviderResolver),
        "getValidationProviders",
        PROVIDERS,
        l,
    )?;
    field(class, 0, 0, c);
    c.push(W::LocalSet(RES));
    if specific {
        field(class, 1, 0, c);
        c.extend([W::LocalTee(REQUESTED), W::RefIsNull, W::If(EMPTY)]);
        exceptions::throw_new_with_message(
            l.exception(ERROR),
            W::Call(concat::word(
                "builder is mandatory. Use Validation.byDefaultProvider() to use the generic provider discovery mechanism",
                l,
            )),
            c,
        );
        c.extend([
            W::End,
            W::LocalGet(RES),
            W::RefNull(NULL_REF),
            W::StructNew(generic),
            W::LocalSet(STATE),
            W::LocalGet(RES),
            W::RefIsNull,
            W::If(EMPTY),
        ]);
        // The built-in provider is also discoverable through the default
        // resolver. It has no classfile constructor for Class.newInstance().
        let builtin = l.builtin_instance(B(BuiltinProvider));
        c.extend([
            W::LocalGet(REQUESTED),
            W::Call(l.class_mirror(builtin).1),
            W::RefEq,
            W::If(EMPTY),
            W::StructNewDefault(builtin),
            W::LocalSet(SELECTED),
            W::Else,
            W::Block(EMPTY),
        ]);
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(REQUESTED),
            W::Call(virtual_call_from(
                class,
                Builtin::Class,
                "newInstance",
                OBJECT,
                l,
            )?),
            W::LocalSet(SELECTED),
            W::Br(2),
        ]);
        wrap(
            "Unable to instantiate provider.",
            false,
            Builtin::ReflectiveOperationException,
            l,
            c,
        );
        c.extend([
            W::End,
            W::End,
            W::LocalGet(SELECTED),
            W::LocalGet(STATE),
            W::Call(create),
            W::Return,
            W::End,
        ]);
    } else {
        c.extend([
            W::LocalGet(0),
            W::LocalSet(STATE),
            W::LocalGet(RES),
            W::RefIsNull,
            W::If(EMPTY),
            W::LocalGet(0),
            W::Call(virtual_call(
                B(BootstrapState),
                "getDefaultValidationProviderResolver",
                RESOLVER,
                l,
            )?),
            W::LocalSet(RES),
            W::End,
        ]);
    }
    c.push(W::Block(EMPTY));
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(RES),
        W::Call(list),
        W::LocalSet(CANDIDATES),
        W::Br(2),
    ]);
    wrap(
        "Unable to get available provider resolvers.",
        !specific,
        Builtin::RuntimeException,
        l,
        c,
    );
    c.push(W::End);
    if specific {
        c.extend([
            W::LocalGet(CANDIDATES),
            W::Call(virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", l)?),
            W::LocalSet(CANDIDATES),
            W::Block(EMPTY),
            W::Loop(EMPTY),
            W::LocalGet(CANDIDATES),
            W::Call(virtual_call(J(C::Iterator), "hasNext", "()Z", l)?),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(REQUESTED),
            W::LocalGet(CANDIDATES),
            W::Call(virtual_call(J(C::Iterator), "next", OBJECT, l)?),
            W::LocalTee(SELECTED),
            W::Call(virtual_call(
                Builtin::Class,
                "isInstance",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(SELECTED),
            W::LocalGet(STATE),
            W::Call(create),
            W::Return,
            W::End,
            W::End,
        ]);
        exceptions::throw_new_with_detail(
            l.exception(ERROR),
            [
                W::Call(concat::word("Unable to find provider: ", l)),
                W::LocalGet(REQUESTED),
                W::Call(virtual_call(Builtin::Class, "toString", STRING, l)?),
                W::Call(l.concatenate_strings(2)),
            ],
            c,
        );
    } else {
        c.extend([
            W::LocalGet(CANDIDATES),
            W::Call(virtual_call(LIST, "isEmpty", "()Z", l)?),
            W::If(EMPTY),
        ]);
        exceptions::throw_new_with_message(
            l.exception(B(NoProvider)),
            W::Call(concat::word(
                "Unable to create a Configuration, because no Jakarta Validation provider could be found. Add a provider like Hibernate Validator (RI) to your classpath.",
                l,
            )),
            c,
        );
        c.push(W::End);
        // GenericBootstrap queries twice. A custom resolver can observe this.
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(RES),
            W::Call(list),
            W::I32Const(0),
            W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
            W::LocalGet(STATE),
            W::Call(create),
            W::Return,
        ]);
        wrap(
            "Unable to instantiate Configuration.",
            false,
            Builtin::RuntimeException,
            l,
            c,
        );
    }
    Ok(vec![PAYLOAD; 6])
}

// Only the built-in provider is restricted. A resolver may select a
// different provider on every build, so never reject streams at registration.
fn reject_streams<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        W::Call(virtual_call(J(C::Set), "isEmpty", "()Z", l)?),
        W::I32Eqz,
        W::If(EMPTY),
    ]);
    let detail = concat::word(
        "Configuration.addMapping() requires an external Jakarta Validation provider",
        l,
    );
    exceptions::throw_new_with_message(l.exception(ERROR), W::Call(detail), c);
    c.push(W::End);
    Ok(())
}

fn check_builtin<R: Read + Seek>(
    config: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    // ConfigurationState.getMappingStreams also contains the supported
    // validation.xml resources. Inspect only the programmatic set here.
    field(config, config_state::MAPPINGS, slot, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(EMPTY)]);
    field(config, config_state::MAPPINGS, slot, c);
    reject_streams(l, c)?;
    c.push(W::End);
    Ok(())
}

fn build<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull_with(1, ILLEGAL, l, c);
    let build = virtual_call_from(class, B(Configuration), "buildValidatorFactory", FACTORY, l)?;
    let config = l.builtin_instance(B(ConfigurationImpl));
    c.push(W::LocalGet(1));
    l.type_test(config, c);
    c.push(W::If(EMPTY));
    // A forwarding provider can delegate back to the built-in provider.
    // Reuse the snapshot prepared for this call instead of re-entering it.
    field(config, ACTIVE_FACTORY, 1, c);
    c.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
    ]);
    check_builtin(config, 1, l, c)?;
    c.extend([
        W::LocalGet(2),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::Call(build),
        W::Return,
        W::End,
    ]);
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            B(ConfigurationState),
            "getMappingStreams",
            "()Ljava/util/Set;",
            l,
        )?),
    ]);
    reject_streams(l, c)?;
    // A third-party ConfigurationState can supply the same provider overrides
    // as the fluent API. Copy them into a fresh configuration before snapshot.
    extractor::context::create(ConfigurationImpl, l, c)?;
    c.extend([
        W::LocalSet(2),
        W::LocalGet(1),
        W::Call(virtual_call(
            B(ConfigurationState),
            "isIgnoreXmlConfiguration",
            "()Z",
            l,
        )?),
        W::If(EMPTY),
        W::LocalGet(2),
        W::Call(virtual_call(
            B(Configuration),
            "ignoreXmlConfiguration",
            "()Ljakarta/validation/Configuration;",
            l,
        )?),
        W::Drop,
        W::End,
    ]);
    for (name, slot) in [
        ("MessageInterpolator", 6),
        ("ClockProvider", 2),
        ("ConstraintValidatorFactory", 4),
        ("ParameterNameProvider", 3),
        ("TraversableResolver", 9),
    ] {
        c.extend([
            W::LocalGet(2),
            cast(config),
            W::LocalGet(1),
            W::Call(virtual_call(
                B(ConfigurationState),
                &format!("get{name}"),
                &format!("()Ljakarta/validation/{name};"),
                l,
            )?),
            set(config, slot),
        ]);
    }
    c.extend([W::LocalGet(1),W::Call(virtual_call(B(ConfigurationState),"getValueExtractors","()Ljava/util/Set;",l)?),
        W::Call(virtual_call(J(C::Set),"iterator","()Ljava/util/Iterator;",l)?),W::LocalSet(3),
        W::Block(EMPTY),W::Loop(EMPTY),W::LocalGet(3),W::Call(virtual_call(J(C::Iterator),"hasNext","()Z",l)?),W::I32Eqz,W::BrIf(1),
        W::LocalGet(2),W::LocalGet(3),W::Call(virtual_call(J(C::Iterator),"next",OBJECT,l)?),
        W::Call(virtual_call(B(Configuration),"addValueExtractor","(Ljakarta/validation/valueextraction/ValueExtractor;)Ljakarta/validation/Configuration;",l)?),W::Drop,W::Br(0),W::End,W::End,
        W::LocalGet(2),W::Call(build)]);
    Ok(vec![PAYLOAD; 2])
}

// A generic configuration belongs to the caller's resolver. A specialized
// configuration remains bound to the provider which created it.
pub(super) fn capture_resolver<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let config = l.builtin_instance(B(ConfigurationImpl));
    c.extend([
        W::LocalSet(2),
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(2),
        cast(config),
        W::LocalGet(1),
        W::Call(virtual_call(
            B(BootstrapState),
            "getValidationProviderResolver",
            RESOLVER,
            l,
        )?),
        set(config, CONFIG_RESOLVER),
    ]);
    if l.classes
        .validation_xml()?
        .is_some_and(|s| s.services[0].is_some())
    {
        // Only generic configurations consult XML for the provider. Keep the
        // original default resolver (and its instances) when none was supplied.
        field(config, CONFIG_RESOLVER, 2, c);
        c.extend([
            W::RefIsNull,
            W::If(EMPTY),
            W::LocalGet(2),
            cast(config),
            W::LocalGet(1),
            W::Call(virtual_call(
                B(BootstrapState),
                "getDefaultValidationProviderResolver",
                RESOLVER,
                l,
            )?),
            set(config, CONFIG_RESOLVER),
            W::End,
        ]);
    }
    c.extend([W::End, W::LocalGet(2)]);
    Ok(())
}

// The class named in XML is fixed at link time. The candidate instances
// and their order belong to the resolver and may change between builds.
fn select_xml<R: Read + Seek>(binary: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let name = binary.replace('.', "/");
    let provider = l.classes.load_builtin(B(Provider));
    let target = if name == B(BuiltinProvider).name() {
        Some(l.builtin_instance(B(BuiltinProvider)))
    } else if l.classes.bean_file(&name).is_some() {
        let id = l.classes.load(&name)?;
        l.classes.is_assignable(id, provider).then_some(id)
    } else {
        None
    };
    c.push(W::Block(BlockType::Result(PAYLOAD)));
    if let Some(target) = target {
        c.extend([
            W::LocalGet(2),
            W::Call(virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", l)?),
            W::LocalSet(3),
            W::Block(EMPTY),
            W::Loop(EMPTY),
            W::LocalGet(3),
            W::Call(virtual_call(J(C::Iterator), "hasNext", "()Z", l)?),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(3),
            W::Call(virtual_call(J(C::Iterator), "next", OBJECT, l)?),
            W::LocalTee(4),
        ]);
        l.type_test(target, c);
        c.extend([
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(4),
            W::Br(2),
            W::End,
            W::End,
        ]);
    }
    let message = concat::word(&format!("Unable to find validation provider: {binary}"), l);
    exceptions::throw_new_with_message(l.exception(ERROR), W::Call(message), c);
    c.push(W::End);
    Ok(())
}

// Continue after the services in validation.xml have been initialized.
// Reuse snapshot's locals 1..4 (references) and 5 (index).
pub(super) fn finish<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let settings = l.classes.validation_xml()?;
    let paths = settings.as_ref().map_or(0, |s| s.mappings.len());
    let requested = settings.as_ref().and_then(|s| s.services[0].as_deref());
    let delegated = requested.is_some()
        || l.classes.classpath_class_names().into_iter().any(|name| {
            l.classes
                .bean_file(&name)
                .is_some_and(|file| file.interfaces.iter().any(|i| i == B(Provider).name()))
        });
    c.push(W::LocalSet(1));
    if paths != 0 {
        let factory = l.builtin_instance(B(BuiltinFactory));
        let array = l.classes.load("[Ljava/lang/Object;")?;
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(1),
            cast(factory),
            W::StructGet {
                struct_type_index: factory,
                field_index: 9,
            },
            W::If(BlockType::Result(PAYLOAD)),
            W::I32Const(paths as i32),
            W::ArrayNewDefault(array),
            W::Else,
            W::RefNull(NULL_REF),
            W::End,
            set(class, XML_STREAMS),
        ]);
    }
    if !delegated {
        check_builtin(class, 0, l, c)?;
        c.push(W::LocalGet(1));
        return Ok(());
    }
    c.push(W::Block(EMPTY));
    field(class, CONFIG_RESOLVER, 0, c);
    c.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(2),
        W::Call(virtual_call(
            B(ProviderResolver),
            "getValidationProviders",
            PROVIDERS,
            l,
        )?),
        W::LocalTee(2),
        W::Call(virtual_call(LIST, "isEmpty", "()Z", l)?),
        W::If(EMPTY),
    ]);
    throw(ERROR, l, c);
    c.push(W::End);
    if let Some(binary) = requested {
        config_state::emit(class, 0, l, c)?;
        c.extend([W::I32Eqz, W::If(BlockType::Result(PAYLOAD))]);
        select_xml(binary, l, c)?;
        c.push(W::Else);
    }
    c.extend([
        W::LocalGet(2),
        W::I32Const(0),
        W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
    ]);
    if requested.is_some() {
        c.push(W::End);
    }
    c.push(W::LocalTee(2));
    let builtin = l.builtin_instance(B(BuiltinProvider));
    l.type_test(builtin, c);
    c.extend([
        W::BrIf(0),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        set(class, ACTIVE_FACTORY),
        W::RefNull(NULL_REF),
        W::LocalSet(4),
        W::Block(EMPTY),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(2),
        W::LocalGet(0),
        W::Call(virtual_call(
            B(Provider),
            "buildValidatorFactory",
            "(Ljakarta/validation/spi/ConfigurationState;)Ljakarta/validation/ValidatorFactory;",
            l,
        )?),
        W::LocalSet(1),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalSet(4),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::RefNull(NULL_REF),
        set(class, ACTIVE_FACTORY),
    ]);
    if paths != 0 {
        mapping_streams::close(class, l, c)?;
    }
    c.extend([
        W::LocalGet(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(4),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    check_builtin(class, 0, l, c)?;
    c.push(W::LocalGet(1));
    Ok(())
}
