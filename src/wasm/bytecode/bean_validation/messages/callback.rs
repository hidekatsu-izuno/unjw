//! Invoke the application before evaluating any expression in the template.
use super::*;
use crate::wasm::bytecode::exceptions;
use index::{CURRENT, EL_RIGHT};

pub(in crate::wasm::bytecode::bean_validation) fn choose<R: Read + Seek>(
    enabled: bool,
    id: custom::RuleId<'_>,
    template: W<'static>,
    l: &mut Linker<R>,
    c: &mut Code,
    standard: impl FnOnce(&mut Linker<R>, &mut Code) -> Result<()>,
) -> Result<()> {
    if !enabled {
        return standard(l, c);
    }
    let engine = l.builtin_instance(B(Engine));
    field(engine, 7, 0, c);
    c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
    standard(l, c)?;
    c.extend([W::Else, W::LocalGet(0), template, W::LocalGet(CURRENT)]);
    id.emit(l, c, |_, c| c.push(W::LocalGet(2)))?;
    c.extend([
        W::Call(virtual_call_from(
            engine,
            B(Engine),
            "unjwCustomInterpolate",
            CUSTOM,
            l,
        )?),
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn invoke<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    exceptions::open_catch(c);
    let engine = l.builtin_instance(B(Engine));
    field(engine, 7, 0, c);
    c.extend([W::LocalGet(1), W::LocalGet(2), W::LocalGet(3)]);
    index::descriptor_context(B(Engine), l, c)?;
    c.extend([
        W::StructNew(l.builtin_instance(B(MessageContext))),
        W::Call(virtual_call_from(
            engine,
            B(Interpolator),
            "interpolate",
            CALLBACK,
            l,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(4));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(runtime, c);
    c.extend([W::I32Eqz, W::LocalGet(4)]);
    let validation = l.classes.load_builtin(ERROR);
    l.type_test(validation, c);
    c.extend([
        W::I32Or,
        W::If(EMPTY),
        W::LocalGet(4),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(4),
        W::Call(concat::word(
            "HV000149: An exception occurred during message interpolation",
            l,
        )),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![PAYLOAD])
}

// XML may override a composing annotation's message independently of its
// bounds. Use the same locale, constraint id and factory as an explicit
// call to the default interpolator. The application interpolator has already
// had first choice in choose().
pub(in crate::wasm::bytecode::bean_validation) fn forwarded<R: Read + Seek>(
    id: custom::RuleId<'_>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let engine = l.builtin_instance(B(Engine));
    let default = l.builtin_instance(B(DefaultInterpolator));
    field(engine, 3, 0, c);
    c.extend([
        W::StructNew(default),
        W::LocalGet(custom::TEMPLATE),
        W::LocalGet(CURRENT),
    ]);
    id.emit(l, c, |_, c| c.push(W::LocalGet(2)))?;
    index::descriptor_context(B(Engine), l, c)?;
    c.extend([
        W::StructNew(l.builtin_instance(B(MessageContext))),
        W::Call(virtual_call_from(
            engine,
            B(DefaultInterpolator),
            "interpolate",
            CALLBACK,
            l,
        )?),
    ]);
    Ok(())
}

// Only explicit delegation links the descriptor-to-template dispatch. Reuse
// the same typed EL plans as inline validation, including locale selection.
pub(in crate::wasm::bytecode::bean_validation) fn delegate<R: Read + Seek>(
    explicit: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let class = l.builtin_instance(B(DefaultInterpolator));
    let engine = l.builtin_instance(B(Engine));
    let context = l.builtin_instance(B(MessageContext));
    if !explicit {
        c.extend([W::LocalGet(0), W::LocalGet(1), W::LocalGet(2)]);
        field(class, 0, 0, c);
        c.push(W::Call(virtual_call_from(
            class,
            B(DefaultInterpolator),
            "interpolate",
            EXPLICIT,
            l,
        )?));
        return Ok(vec![]);
    }
    // Text and formatter share the engine layout. No validator factory,
    // extractors or application services are constructed by delegation.
    c.extend([
        W::LocalGet(3),
        W::Call(static_call(
            class,
            B(DefaultInterpolator),
            "unjwBundle",
            BUNDLE,
            l,
        )?),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::LocalGet(3),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(engine),
        W::LocalSet(0),
    ]);
    c.push(W::LocalGet(2));
    l.type_test(context, c);
    c.push(W::If(EMPTY));
    field(context, 0, 2, c);
    c.push(W::LocalSet(CURRENT));
    field(context, 1, 2, c);
    c.push(W::LocalSet(4));
    let bundles = templates(class, true, l, c)?;
    c.push(W::End);
    bundles.interpolate(1, l, c)?;
    Ok(template_locals(4))
}

// Custom violations interpolate parameters but never evaluate application EL.
// Only the nested call to the default interpolator needs the full EL engine.
pub(in crate::wasm::bytecode::bean_validation) fn violation<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let class = l.builtin_instance(B(Engine));
    c.extend([W::LocalGet(2), W::LocalSet(4)]);
    templates(class, false, l, c)?;
    Ok(template_locals(3))
}

fn template_locals(first: usize) -> Vec<ValType> {
    let mut locals = vec![PAYLOAD; EL_RIGHT as usize + 1 - first];
    locals[4 - first] = ValType::I32;
    locals.extend(dynamic::LOCALS);
    locals
}

fn templates<R: Read + Seek>(
    class: u32,
    expressions: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Messages> {
    let bundles = Messages::read(l)?;
    let beans = index::plan(l)?.0;
    let methods = executable::plan(l)?.0;
    let mut attributes = BTreeMap::new();
    for (registry, method) in [(&beans, false), (&methods, true)] {
        for (pos, (a, types)) in registry.annotations().enumerate() {
            let id = if method { !(pos as i32) } else { pos as i32 };
            if !expressions && !registry.has_application_validator(&a.descriptor) {
                continue;
            }
            let params = if registry.contains(&a.descriptor) {
                custom::parameters(a, l.classes.target_release()).collect::<Vec<_>>()
            } else {
                rules::message_attributes(a)
            };
            for (key, value) in params {
                let kind = Attribute::read(a, key, &value);
                let bound = TemplateAnnotation {
                    annotation: a,
                    // Delegation supplies a MessageContext in argument 2.
                    // A validator-created violation uses its engine directly.
                    bounds: a.bound_offset.map(|offset| (offset, expressions)),
                }
                .bound(key, &value);
                attributes
                    .entry((key.to_owned(), value, kind, bound))
                    .or_insert_with(Vec::new)
                    .push(id);
            }
            if !expressions {
                continue;
            }
            c.extend([W::LocalGet(4), W::I32Const(id), W::I32Eq, W::If(EMPTY)]);
            for (n, ty) in types.iter().enumerate() {
                let plan = if registry.contains(&a.descriptor) {
                    custom::message(a, &bundles, ty, l.classes.target_release(), true)
                } else {
                    Some(rules::message(a, ty, &bundles, true))
                };
                let Some((raw, text)) = plan else { continue };
                c.extend([
                    W::LocalGet(1),
                    W::Call(concat::word(&raw, l)),
                    W::Call(l.string_equals()),
                ]);
                if n + 1 < types.len() {
                    let class = if let Some(p) = Primitive::of(ty.as_bytes()[0]) {
                        l.classes.load_builtin(Builtin::Wrapper(p))
                    } else {
                        l.classes.load(
                            ty.strip_prefix('L')
                                .and_then(|t| t.strip_suffix(';'))
                                .unwrap_or(ty),
                        )?
                    };
                    c.push(W::LocalGet(CURRENT));
                    l.type_test(class, c);
                    c.push(W::I32And);
                }
                c.push(W::If(EMPTY));
                text.emit(l, c)?;
                c.extend([W::Return, W::End]);
            }
            c.push(W::End);
        }
    }
    dynamic::check_template(l, c)?;
    bundles.interpolate(1, l, c)?;
    c.push(W::LocalSet(1));
    dynamic::emit(class, attributes, expressions, l, c)?;
    Ok(bundles)
}

mod dynamic;
