//! Direct calls to ExecutableValidator inspect the supplied values. Never
//! invoke the reflected member. Reuse the bean validator's local layout,
//! constraint predicates, container extractors and group processing.
use super::*;

const MEMBER: u32 = 0;
const PARAMETERS: u32 = 1;
const RETURN: u32 = 2;
const CTOR: u32 = 3;
const FRAME: u32 = 6;
const CONTEXT: u32 = 3;
const VALUE_SLOT: u32 = 4;
const PARAMETER_TAG: i32 = 7;
const CROSS_TAG: i32 = 6;
const RETURN_TAG: i32 = 5;

pub(in crate::wasm::bytecode::bean_validation) fn entry<R: Read + Seek>(
    ctor: bool,
    result: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let member = if ctor { 1 } else { 2 };
    let value = member + 1;
    let groups = value + 1;
    for i in 1..=groups {
        if i != value || !result || ctor {
            nonnull_with(i, ILLEGAL, l, c);
        }
    }
    let reflected = if ctor {
        Builtin::ReflectConstructor
    } else {
        Builtin::Method
    };
    let owner = virtual_call(reflected, "getDeclaringClass", CLASS, l)?;
    if !ctor || result {
        c.extend([
            W::LocalGet(member),
            W::Call(owner),
            W::LocalGet(if ctor { value } else { 1 }),
            W::Call(virtual_call(
                Builtin::Class,
                "isInstance",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            W::I32Eqz,
            W::If(EMPTY),
        ]);
        throw(ILLEGAL, l, c);
        c.push(W::End);
    }
    c.push(W::LocalGet(0));
    if ctor {
        c.extend([W::RefNull(NULL_REF), W::LocalGet(member), W::Call(owner)]);
    } else {
        c.extend([
            W::LocalGet(1),
            W::LocalGet(1),
            W::Call(virtual_call(Builtin::Object, "getClass", CLASS, l)?),
        ]);
    }
    c.extend([
        W::LocalGet(member),
        if result {
            W::RefNull(NULL_REF)
        } else {
            W::LocalGet(value)
        },
        if result {
            W::LocalGet(value)
        } else {
            W::RefNull(NULL_REF)
        },
        W::I32Const(i32::from(ctor)),
        W::StructNew(l.builtin_instance(B(Invocation))),
        W::LocalGet(member),
        W::Call(virtual_call(
            reflected,
            "getParameterTypes",
            "()[Ljava/lang/Class;",
            l,
        )?),
        W::LocalGet(groups),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    let engine = l.builtin_instance(B(Engine));
    c.push(W::Call(virtual_call_from(
        engine,
        B(Engine),
        "unjwInvoke",
        INVOKE_SCAN,
        l,
    )?));
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn check<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    start(l, c)?;
    let (mut registry, methods, sequences) = super::plan(l)?;
    registry.check_declarations(ROOT_TYPE, l, c)?;
    registry.executable = true;
    registry.messages = messages::Messages::read(l)?;
    registry.track_visits =
        sequences.has_sequences() || methods.iter().any(|m| m.defaults.is_some());
    sequences.emit(true, l, c)?;
    c.extend([W::LocalGet(5), W::LocalSet(sequence_default::REQUESTED)]);
    let invocation = l.builtin_instance(B(Invocation));
    let types = l.classes.load("[Ljava/lang/Class;")?;
    let values = l.classes.load("[Ljava/lang/Object;")?;
    let frame = l.builtin_instance(B(Frame));
    let mut depth = 0;
    for method in methods {
        let owner = l.classes.load(&method.owner)?;
        let name = concat::word(&method.name, l);
        c.push(W::Block(EMPTY));
        field(invocation, CTOR, CONTEXT, c);
        if method.ctor {
            c.push(W::I32Eqz);
        }
        c.push(W::BrIf(0));
        if !method.ctor {
            field(invocation, MEMBER, CONTEXT, c);
            c.extend([
                W::Call(virtual_call(Builtin::Method, "getName", STRING, l)?),
                W::Call(name),
                W::Call(l.string_equals()),
                W::I32Eqz,
                W::BrIf(0),
            ]);
        }
        c.extend([W::Call(l.class_mirror(owner).1), W::LocalGet(ROOT_TYPE)]);
        if method.ctor {
            c.push(W::RefEq);
        } else {
            c.push(W::Call(virtual_call(
                Builtin::Class,
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                l,
            )?));
        }
        c.extend([
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(VALUE_SLOT),
            cast(types),
            W::ArrayLen,
            W::I32Const(method.params.len() as i32),
            W::I32Ne,
            W::BrIf(0),
        ]);
        method.match_parameters(VALUE_SLOT, types, l, c)?;
        method.skip_inactive(B(Engine), l, c)?;
        method.skip_overrides(l, c, |c| c.push(W::LocalGet(ROOT_TYPE)))?;

        // Preserve the declared signature for Path.MethodNode and ConstructorNode.
        custom::metadata::collection(J(C::ArrayList), TEMP, l, c)?;
        for part in &method.params {
            c.extend([
                W::LocalGet(TEMP),
                W::Call(mirror(&part.ty, l)?),
                W::Call(virtual_call(J(C::List), "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        }
        // A cross-parameter validator may retarget a violation by index.
        let names =
            method.cross.constrained() || (registry.custom_names && !method.params.is_empty());
        if names {
            if registry.custom_names {
                field(l.builtin_instance(B(Engine)), 4, 0, c);
                c.extend([W::RefIsNull, W::If(EMPTY)]);
            }
            custom::metadata::collection(J(C::ArrayList), CURRENT, l, c)?;
            for part in &method.params {
                c.extend([
                    W::LocalGet(CURRENT),
                    W::Call(concat::word(&part.name, l)),
                    W::Call(virtual_call(J(C::List), "add", "(Ljava/lang/Object;)Z", l)?),
                    W::Drop,
                ]);
            }
            if registry.custom_names {
                c.push(W::Else);
                field(l.builtin_instance(B(Engine)), 4, 0, c);
                field(invocation, MEMBER, CONTEXT, c);
                method.provider_names(l, c)?;
                c.extend([W::LocalSet(CURRENT), W::End]);
            }
        }
        c.extend([
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::Call(name),
            W::Call(name),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            if names {
                W::LocalGet(CURRENT)
            } else {
                W::RefNull(NULL_REF)
            },
            W::LocalGet(TEMP),
            W::Call(static_call(
                owner,
                J(C::Collections),
                "unmodifiableList",
                "(Ljava/util/List;)Ljava/util/List;",
                l,
            )?),
            W::I32Const(if method.ctor { 4 } else { 3 }),
            W::I32Const(0),
            W::StructNew(l.builtin_instance(B(BeanPath))),
            W::LocalGet(ROOT),
            W::LocalGet(ROOT_TYPE),
            W::LocalGet(RESULT),
            W::LocalGet(CONTEXT),
            W::I32Const(0),
            W::StructNew(frame),
            W::LocalSet(FRAME),
            W::RefNull(NULL_REF),
            W::LocalSet(CONTEXT),
        ]);
        if let Some(steps) = &method.defaults {
            if steps.is_empty() {
                throw(B(GroupException), l, c);
                c.push(W::End);
                continue;
            }
            sequence_default::begin(steps, l, c)?;
        }
        let default_sequence = method.defaults.is_some();
        context_field(frame, invocation, PARAMETERS, c);
        c.extend([W::RefIsNull, W::If(EMPTY)]);
        context_field(frame, invocation, RETURN, c);
        validate(
            &registry,
            owner,
            frame,
            method.result,
            "<return value>",
            RETURN_TAG,
            default_sequence,
            &mut depth,
            l,
            c,
        )?;
        c.push(W::Else);
        context_field(frame, invocation, PARAMETERS, c);
        c.extend([
            cast(values),
            W::ArrayLen,
            W::I32Const(method.params.len() as i32),
            W::I32Ne,
            W::If(EMPTY),
        ]);
        throw(ILLEGAL, l, c);
        c.push(W::End);
        context_field(frame, invocation, PARAMETERS, c);
        registry.cross = true;
        validate(
            &registry,
            owner,
            frame,
            method.cross,
            "<cross-parameter>",
            CROSS_TAG,
            default_sequence,
            &mut depth,
            l,
            c,
        )?;
        registry.cross = false;
        for (n, part) in method.params.into_iter().enumerate() {
            context_field(frame, invocation, PARAMETERS, c);
            c.extend([cast(values), W::I32Const(n as i32), W::ArrayGet(values)]);
            let name = part.name.clone();
            validate(
                &registry,
                owner,
                frame,
                part,
                &name,
                PARAMETER_TAG + n as i32,
                default_sequence,
                &mut depth,
                l,
                c,
            )?;
        }
        c.push(W::End);
        if let Some(steps) = method.defaults {
            sequence_default::end(steps.len(), c);
        }
        c.extend([W::LocalGet(RESULT), W::Return, W::End]);
    }
    c.push(W::LocalGet(RESULT));
    registry.extractors.dispatch(true, l, c);
    Ok(locals(depth))
}

fn context_field(frame: u32, invocation: u32, slot: u32, c: &mut Code) {
    field(frame, 6, FRAME, c);
    c.extend([
        cast(invocation),
        W::StructGet {
            struct_type_index: invocation,
            field_index: slot,
        },
    ]);
}

#[allow(clippy::too_many_arguments)]
fn validate<R: Read + Seek>(
    registry: &custom::Registry,
    owner: u32,
    frame: u32,
    part: Part,
    name: &str,
    tag: i32,
    default_sequence: bool,
    depth: &mut usize,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(W::LocalSet(VALUE_SLOT));
    if tag >= PARAMETER_TAG {
        // Reflection accepts a narrower boxed primitive. The validator
        // still receives the original object, without numeric conversion.
        c.extend([
            W::LocalGet(VALUE_SLOT),
            W::RefIsNull,
            W::I32Eqz,
            W::If(EMPTY),
        ]);
        if let Some(target) = Primitive::of(part.ty.as_bytes()[0]) {
            c.push(W::I32Const(0));
            for p in Primitive::VALUES
                .into_iter()
                .filter(|p| p.widens_to(target))
            {
                let ty = l.classes.load_builtin(Builtin::Wrapper(p));
                c.push(W::LocalGet(VALUE_SLOT));
                l.type_test(ty, c);
                c.push(W::I32Or);
            }
        } else {
            let ty = l.classes.load(
                part.ty
                    .strip_prefix('L')
                    .and_then(|s| s.strip_suffix(';'))
                    .unwrap_or(&part.ty),
            )?;
            c.push(W::LocalGet(VALUE_SLOT));
            l.type_test(ty, c);
        }
        c.extend([W::I32Eqz, W::If(EMPTY)]);
        throw(ILLEGAL, l, c);
        c.extend([W::End, W::End]);
    }
    if !part.constrained() {
        return Ok(());
    }
    c.extend([
        W::LocalGet(FRAME),
        cast(frame),
        W::I32Const(tag),
        W::StructSet {
            struct_type_index: frame,
            field_index: 7,
        },
    ]);
    for case in part.cases {
        case.active(B(Engine), l, c)?;
        c.push(W::If(EMPTY));
        let member = Member {
            selection: 1,
            name: name.to_owned(),
            ty: part.ty.clone(),
            arguments: part.arguments.clone(),
            source: Source::Supplied,
            constraints: case.rules,
            targets: case.targets,
        };
        let key = if registry.custom_names && tag >= PARAMETER_TAG {
            PathName::Parameter(tag - PARAMETER_TAG)
        } else {
            PathName::Literal(concat::word(name, l))
        };
        validate_member(owner, &member, key, default_sequence, registry, depth, l, c)?;
        c.push(W::End);
    }
    if part.rules.is_empty() && part.targets.is_empty() {
        return Ok(());
    }
    let member = Member {
        selection: 1,
        name: name.to_owned(),
        ty: part.ty,
        arguments: part.arguments,
        source: Source::Supplied,
        constraints: part.rules,
        targets: part.targets,
    };
    let key = if registry.custom_names && tag >= PARAMETER_TAG {
        PathName::Parameter(tag - PARAMETER_TAG)
    } else {
        PathName::Literal(concat::word(name, l))
    };
    validate_member(owner, &member, key, default_sequence, registry, depth, l, c)
}
