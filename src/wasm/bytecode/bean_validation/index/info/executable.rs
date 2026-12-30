//! Executable metadata is linked separately so ordinary bean queries never
//! have to materialize every method's parameter and return type mirrors.
use super::*;
pub(in crate::wasm::bytecode::bean_validation) mod validation;
use crate::java::classfile::{TypeAnnotationTarget as Target, signatures};

#[derive(Clone, Copy)]
pub enum Query {
    Method,
    Constructor,
    Methods,
    Constructors,
    Field(u32),
}

#[derive(Clone, PartialEq)]
struct Part {
    cases: Vec<selection::Case>,
    ty: String,
    arguments: Vec<String>,
    name: String,
    rules: Vec<Rule>,
    targets: Vec<container::TargetRules>,
}
impl Part {
    fn constrained(&self) -> bool {
        !self.rules.is_empty() || !self.targets.is_empty() || !self.cases.is_empty()
    }
}
mod selection;

#[derive(Clone, PartialEq)]
pub(in crate::wasm::bytecode::bean_validation) struct Executable {
    mapped: Option<bool>,
    xml_choice: i32,
    owner: String,
    access: u16,
    aliases: Vec<Vec<String>>,
    overrides: Vec<u32>,
    name: String,
    ctor: bool,
    getter: bool,
    params: Vec<Part>,
    result: Part,
    cross: Part,
    defaults: Option<Vec<String>>,
}

impl Executable {
    fn xml_slot(
        &self,
        catalog: &crate::wasm::validation_xml::MappingCatalog,
    ) -> Option<(i32, bool)> {
        if self.getter
            && let Some(getters) = catalog.getters.get(&self.owner)
            && let Some(key) = property(&self.name, &format!("(){}", self.result.ty))
            && let Some(slot) = getters.get(&key)
        {
            return Some(*slot);
        }
        let methods = catalog.methods.get(&self.owner)?;
        let mut key = String::from(if self.ctor { "<init>" } else { &self.name });
        key.push('(');
        for parameter in &self.params {
            key.push_str(&parameter.ty);
        }
        key.push(')');
        methods.get(&key).copied()
    }

    // A missing entry restores annotations only when the bean permits them.
    // The same choice applies to executable descriptors and invocation checks.
    fn skip_inactive<R: Read + Seek>(
        &self,
        source: Builtin,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let parts = self.params.iter().chain([&self.cross, &self.result]);
        if parts.clone().any(|part| !part.cases.is_empty()) {
            selection::active(parts, source, l, c)?;
            c.extend([W::I32Eqz, W::BrIf(0)]);
        }
        let Some(mapped) = self.mapped else {
            return Ok(());
        };
        let catalog = mappings::catalog(l)?;
        executable_active(
            &self.owner,
            self.xml_slot(&catalog),
            if mapped { self.xml_choice } else { 0 },
            source,
            l,
            c,
        )?;
        c.extend([W::I32Eqz, W::BrIf(0)]);
        Ok(())
    }
}

pub(in crate::wasm::bytecode::bean_validation) fn plan<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<(custom::Registry, Vec<Executable>, sequence::Sequences)> {
    build_plan(l, false)
}

fn build_plan<R: Read + Seek>(
    l: &mut Linker<R>,
    describe: bool,
) -> Result<(custom::Registry, Vec<Executable>, sequence::Sequences)> {
    let (mut registry, sequences, candidates, mut hierarchy) = scan_classes(l)?;
    // Validators are selected using the type at the constraint declaration.
    // Only descriptor queries should see a covariant return specialization.
    if !describe {
        hierarchy
            .bridges
            .retain(bridges::Bridge::changes_parameters);
    }
    let mappings = mappings::configured(&mut registry, l)?;
    let methods = collect(
        l,
        &mut registry,
        &sequences,
        &candidates,
        &hierarchy,
        true,
        &mappings,
    )?;
    registry.finish_catalog();
    Ok((registry, methods, sequences))
}

pub(in crate::wasm::bytecode::bean_validation) use inheritance::Hierarchy;

pub(in crate::wasm::bytecode::bean_validation) fn collect<R: Read + Seek>(
    l: &mut Linker<R>,
    registry: &mut custom::Registry,
    sequences: &sequence::Sequences,
    candidates: &[String],
    hierarchy: &Hierarchy,
    metadata: bool,
    mappings: &std::collections::BTreeMap<String, mappings::Bound>,
) -> Result<Vec<Executable>> {
    let shared = !registry.has_overrides()
        && mappings.values().all(|b| {
            !b.ignore
                && !b.ignore_class
                && b.sequence.is_none()
                && b.getters.is_empty()
                && b.methods.is_empty()
        });
    let mut selection = if metadata && !shared {
        selection::Plan::new(hierarchy, l)?
    } else {
        selection::Plan::default()
    };
    let mut plain = collect_variant(
        &mut selection,
        l,
        registry,
        sequences,
        candidates,
        hierarchy,
        metadata,
        &Default::default(),
    )?;
    if shared {
        hierarchy.check(&plain, &[], l, registry)?;
        if metadata {
            hierarchy.join_returns(&mut plain, sequences, mappings, l)?;
            inheritance::merge(&mut plain, l)?;
        }
        return Ok(plain);
    }
    // Resolve each hierarchy separately. Otherwise one factory could inherit
    // constraints or declaration errors from a factory ignoring the XML.
    let mut owners = candidates.to_vec();
    owners.extend(mappings.keys().cloned());
    owners.sort_unstable();
    owners.dedup();
    registry.mapped.set(true);
    let mut configured = collect_variant(
        &mut selection,
        l,
        registry,
        sequences,
        &owners,
        hierarchy,
        metadata,
        mappings,
    )?;
    registry.mapped.set(false);
    hierarchy.check(&plain, &configured, l, registry)?;
    if metadata {
        // Check independent choices against the original declarations before
        // replacing them with the merged plan used by the validator.
        for methods in [&mut plain, &mut configured] {
            methods.retain(|m| !selection.applies(m));
        }
        hierarchy.join_returns(&mut plain, sequences, &Default::default(), l)?;
        inheritance::merge(&mut plain, l)?;
        hierarchy.join_returns(&mut configured, sequences, mappings, l)?;
        inheritance::merge(&mut configured, l)?;
        let inherited = selection.finish(hierarchy, sequences, l)?;
        // Keep identical methods shared, even in deployments with many libraries.
        let mut by_key = std::collections::HashMap::new();
        for (i, m) in plain.iter().enumerate() {
            by_key
                .entry((&m.owner, &m.name, m.ctor))
                .or_insert_with(Vec::new)
                .push(i);
        }
        let mut shared = vec![false; plain.len()];
        let catalog = mappings::catalog(l)?;
        configured.retain(|method| {
            // An identical declaration can still disappear when an XML bean
            // suppresses annotations and this member is left out.
            if method.xml_slot(&catalog).is_some() {
                return true;
            }
            if let Some(indices) = by_key.get(&(&method.owner, &method.name, method.ctor))
                && let Some(&i) = indices.iter().find(|&&i| plain[i] == *method)
            {
                shared[i] = true;
                return false;
            }
            true
        });
        for (method, same) in plain.iter_mut().zip(shared) {
            if !same {
                method.mapped = Some(false);
            }
        }
        for method in &mut configured {
            method.mapped = Some(true);
        }
        plain.extend(configured);
        plain.extend(inherited);
    }
    Ok(plain)
}

fn collect_variant<R: Read + Seek>(
    selection: &mut selection::Plan,
    l: &mut Linker<R>,
    registry: &mut custom::Registry,
    sequences: &sequence::Sequences,
    candidates: &[String],
    hierarchy: &Hierarchy,
    metadata: bool,
    mappings: &std::collections::BTreeMap<String, mappings::Bound>,
) -> Result<Vec<Executable>> {
    let mut methods = Vec::new();
    for owner in candidates {
        let Some(file) = l.classes.bean_file(owner) else {
            continue;
        };
        if file.access & crate::java::classfile::ANNOTATION != 0 {
            continue;
        }
        let scope = container::Scope::new(&file, l);
        for m in &file.methods {
            if m.access & (STATIC | SYNTHETIC) != 0 {
                continue;
            }
            let ctor = m.name == "<init>";
            let bean = mappings.get(owner);
            let getter = property(&m.name, &m.descriptor);
            let methods_xml = bean.and_then(|b| {
                let args = m.descriptor.split_once(')')?.0;
                b.methods.get(&format!("{}{args})", m.name))
            });
            let getters_xml = bean.and_then(|b| b.getters.get(getter.as_ref()?));
            // A getter and an executable cannot both map the same signature.
            // Resolve each alternative in isolation, including parameter annotations.
            let count = methods_xml.map_or_else(|| getters_xml.map_or(1, Vec::len), Vec::len);
            let generic = std::cell::OnceCell::new();
            let signature_of = || {
                generic
                    .get_or_init(|| m.signature.as_deref().and_then(signatures::method))
                    .as_ref()
            };
            let mut type_targets = None;
            for index in 0..count {
                let xml_choice = (index + 1) as i32;
                let method = methods_xml.map(|choices| &choices[index]);
                let site = getters_xml
                    .map(|choices| &choices[index])
                    .or_else(|| method?.result.as_ref());
                let ignored = method.map_or_else(|| bean.is_some_and(|b| b.ignore), |m| m.ignore);
                let ignore_result = site.map_or(ignored, |s| s.ignore);
                let cross_site = method.and_then(|m| m.cross.as_ref());
                let ignore_cross = cross_site.map_or(ignored, |s| s.ignore);
                let rules = if ignore_result && ignore_cross {
                    vec![]
                } else {
                    flatten(
                        registry,
                        file.runtime_member_annotations(&m.name, &m.descriptor, false)?,
                    )
                };
                let mut parameters = file
                    .runtime_parameter_annotations(&m.name, &m.descriptor)?
                    .unwrap_or_default();
                let visible = m.visible_type_annotations.as_deref();
                if method.is_none()
                    && site.is_none()
                    && (ignored || (rules.is_empty() && parameters.is_empty() && visible.is_none()))
                {
                    continue;
                }
                let Some(signature) = signatures::method(&m.descriptor) else {
                    continue;
                };
                let arity = signature.formals.len();
                let names = file
                    .method_parameters(&m.name, &m.descriptor, arity)
                    .ok()
                    .flatten();
                let offset = arity.saturating_sub(parameters.len());
                let mut targets = |registry: &custom::Registry,
                                   target,
                                   skip: bool|
                 -> Result<Vec<container::TargetRules>> {
                    if skip || visible.is_none() {
                        return Ok(Vec::new());
                    }
                    let cached = if let Some(cached) = type_targets.as_mut() {
                        cached
                    } else {
                        let (Some(bytes), Some(sig)) = (visible, signature_of()) else {
                            return Ok(Vec::new());
                        };
                        type_targets.insert(container::MethodTargets::read(
                            registry, &scope, bytes, sig,
                        )?)
                    };
                    Ok(cached.take(target, index + 1 == count))
                };
                let mut params = Vec::new();
                for (n, ty) in signature.formals.iter().enumerate() {
                    let name = names
                        .as_ref()
                        .and_then(|v| v[n].name.as_deref())
                        .map(String::from_utf16_lossy)
                        .unwrap_or_else(|| format!("arg{n}"));
                    let annotations = n
                        .checked_sub(offset)
                        .and_then(|i| parameters.get_mut(i))
                        .map(std::mem::take)
                        .unwrap_or_default();
                    let declared = method.map(|m| &m.parameters[n]);
                    let skip = declared.map_or(ignored, |s| s.ignore);
                    let mut constraints = if skip {
                        vec![]
                    } else {
                        flatten(registry, annotations)
                    };
                    if let Some(extra) = declared {
                        constraints.extend(extra.constraints(registry));
                    }
                    let mut param = Part {
                        cases: Vec::new(),
                        arguments: Vec::new(),
                        ty: container::descriptor(ty),
                        name,
                        rules: constraints,
                        targets: targets(registry, Target::Parameter(n as u8), skip)?,
                    };
                    if let Some(extra) = declared {
                        extra.merge_targets(registry, &mut param.targets);
                    }
                    params.push(param);
                }
                let mut cross = Part {
                    cases: Vec::new(),
                    arguments: Vec::new(),
                    ty: "[Ljava/lang/Object;".into(),
                    name: String::new(),
                    rules: Vec::new(),
                    targets: Vec::new(),
                };
                let mut direct = Vec::new();
                // Resolve the member slot only for a declaration error.
                let invalid = |registry: &mut custom::Registry, definition, l: &mut Linker<R>| {
                    let catalog = mappings::catalog(l)?;
                    let member = getter
                        .as_ref()
                        .and_then(|key| catalog.getters.get(owner)?.get(key))
                        .or_else(|| {
                            let entries = catalog.methods.get(owner)?;
                            let args = m.descriptor.split_once(')')?.0;
                            entries.get(&format!("{}{args})", m.name))
                        });
                    registry.invalid_executable(
                        owner,
                        owner,
                        member.copied(),
                        xml_choice,
                        definition,
                        l,
                    )
                };
                let mut conditional = Vec::new();
                for a in rules {
                    use custom::ValidationTarget;
                    match registry.validation_target(
                        &a,
                        arity,
                        ctor || !m.descriptor.ends_with(")V"),
                        l,
                    )? {
                        ValidationTarget::Invalid => invalid(registry, None, l)?,
                        ValidationTarget::Parameters if !ignore_cross => cross.rules.push(a),
                        ValidationTarget::Result if !ignore_result => direct.push(a),
                        ValidationTarget::ByDefinition { slot, choices } => {
                            conditional.push((a, slot, choices));
                        }
                        _ => {}
                    }
                }
                if let Some(extra) = site {
                    direct.extend(extra.constraints(registry));
                }
                if let Some(extra) = cross_site {
                    cross.rules.extend(extra.constraints(registry));
                }
                let mut result = Part {
                    cases: Vec::new(),
                    arguments: Vec::new(),
                    ty: if ctor {
                        format!("L{owner};")
                    } else {
                        container::descriptor(&signature.result)
                    },
                    name: String::new(),
                    rules: direct,
                    targets: targets(registry, Target::Return, ignore_result)?,
                };
                if let Some(extra) = site {
                    extra.merge_targets(registry, &mut result.targets);
                }
                for (rule, slot, choices) in conditional {
                    for (i, target) in choices.into_iter().enumerate() {
                        match target {
                            None => invalid(registry, Some((slot, i as u8)), l)?,
                            Some(true) if !ignore_cross => cross.add_target(&rule, slot, i as u8),
                            Some(false) if !ignore_result => {
                                result.add_target(&rule, slot, i as u8)
                            }
                            _ => {}
                        }
                    }
                }
                if !result.constrained()
                    && !cross.constrained()
                    && !params.iter().any(Part::constrained)
                {
                    continue;
                }
                if let Some(sig) = signature_of() {
                    // Generic constructor signatures may omit synthetic leading arguments.
                    let offset = params.len().saturating_sub(sig.formals.len());
                    for (part, ty) in params[offset..].iter_mut().zip(&sig.formals) {
                        part.arguments = container::arguments(ty, &scope, &sig.parameters);
                    }
                    result.arguments = container::arguments(&sig.result, &scope, &sig.parameters);
                }
                if params
                    .iter()
                    .chain([&result])
                    .any(|part| sequences.invalid_conversions(&part.rules, &part.targets))
                {
                    invalid(registry, None, l)?;
                }
                if !metadata && ctor {
                    continue;
                }
                if file.access & INTERFACE != 0 {
                    let interface = std::rc::Rc::from(owner.as_str());
                    for part in params.iter_mut().chain([&mut result, &mut cross]) {
                        bind_interface(&interface, &mut part.rules, &mut part.targets);
                        for case in &mut part.cases {
                            bind_interface(&interface, &mut case.rules, &mut case.targets);
                        }
                    }
                }
                if metadata {
                    for part in params.iter().chain([&result, &cross]) {
                        registry.register_member(&part.ty, &part.rules, &part.targets);
                        for case in &part.cases {
                            registry.register_member(&part.ty, &case.rules, &case.targets);
                        }
                    }
                }
                methods.push(Executable {
                    mapped: None,
                    xml_choice,
                    owner: owner.clone(),
                    access: m.access,
                    aliases: Vec::new(),
                    overrides: Vec::new(),
                    name: if ctor {
                        file.simple_name.clone()
                    } else {
                        m.name.clone()
                    },
                    ctor,
                    getter: getter.is_some(),
                    params,
                    result,
                    cross,
                    defaults: sequences.mapped_defaults(owner, bean),
                });
            }
        }
    }
    if metadata {
        selection.record(&methods, registry.mapped.get(), l)?;
    }
    hierarchy.specialize(&mut methods, sequences, metadata);
    Ok(methods)
}

mod bridges;
mod cdi;
pub(in crate::wasm::bytecode) use cdi::MethodChecks;
mod inheritance;

// Locals through RULE are shared with info::attach.
const OUT: u32 = 15;
const LIST: u32 = 16;
const FLAGS: u32 = 17;
const POS: u32 = 18;
const NAMES: u32 = 19;

pub(super) fn choice_local(registry: &custom::Registry) -> u32 {
    NAMES + u32::from(registry.custom_names)
}

pub(super) fn mirror<R: Read + Seek>(ty: &str, l: &mut Linker<R>) -> Result<u32> {
    if let Some(p) = Primitive::of(ty.as_bytes()[0]) {
        return Ok(l.primitive_mirror(p).1);
    }
    let ty = l.classes.load(
        ty.strip_prefix('L')
            .and_then(|s| s.strip_suffix(';'))
            .unwrap_or(ty),
    )?;
    Ok(l.class_mirror(ty).1)
}

fn requested_methods<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let array = l
        .classes
        .load("[Ljakarta/validation/metadata/MethodType;")?;
    let kind = Builtin::by_name("jakarta/validation/metadata/MethodType").unwrap();
    let getter = l.object_constant(kind, "GETTER");
    c.push(W::Call(l.initialize(getter.owner)));
    // Process the mandatory argument first and then the varargs.
    c.extend([
        W::Loop(EMPTY),
        W::LocalGet(FLAGS),
        W::I32Const(1),
        W::I32Const(2),
        W::LocalGet(POS),
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(2),
        cast(array),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Sub,
        W::ArrayGet(array),
        W::End,
        W::GlobalGet(getter.index),
        W::RefEq,
        W::Select,
        W::I32Or,
        W::LocalSet(FLAGS),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(POS),
        W::LocalGet(2),
        cast(array),
        W::ArrayLen,
        W::I32LeU,
        W::BrIf(0),
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn emit<R: Read + Seek>(
    query: Query,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if let Query::Field(slot) = query {
        field(class, slot, 0, c);
        return Ok(Vec::new());
    }
    let ctor = matches!(query, Query::Constructor | Query::Constructors);
    let all = matches!(query, Query::Methods | Query::Constructors);
    let args = if ctor { 1 } else { 2 };
    let argc = if ctor && all { 1 } else { args + 1 };
    for slot in 1..argc {
        nonnull_with(slot, ILLEGAL, l, c);
    }
    if all {
        collection(J(C::LinkedHashSet), OUT, l, c)?;
    }
    if matches!(query, Query::Methods) {
        requested_methods(l, c)?;
    }
    let (mut registry, methods, _) = build_plan(l, !ctor)?;
    registry.executable = true;
    let lookup = static_call(
        class,
        B(DescriptorImpl),
        "unjwExecutableDescriptor",
        LOOKUP,
        l,
    )?;
    let types = l.classes.load("[Ljava/lang/Class;")?;
    for method in methods.iter().filter(|m| m.ctor == ctor) {
        let owner = l.classes.load(&method.owner)?;
        c.extend([W::Block(EMPTY), W::Call(l.class_mirror(owner).1)]);
        field(class, 0, 0, c);
        if ctor {
            c.push(W::RefEq);
        } else {
            c.push(W::Call(virtual_call(
                Builtin::Class,
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                l,
            )?));
        }
        c.extend([W::I32Eqz, W::BrIf(0)]);
        method.skip_inactive(B(BeanInfoImpl), l, c)?;
        method.skip_overrides(l, c, |c| field(class, 0, 0, c))?;
        if matches!(query, Query::Methods) {
            c.extend([
                W::LocalGet(FLAGS),
                W::I32Const(if method.getter { 1 } else { 2 }),
                W::I32And,
                W::I32Eqz,
                W::BrIf(0),
            ]);
        }
        let name = concat::word(&method.name, l);
        if !all {
            if !ctor {
                c.extend([
                    W::LocalGet(1),
                    W::Call(name),
                    W::Call(l.string_equals()),
                    W::I32Eqz,
                    W::BrIf(0),
                ]);
            }
            c.extend([
                W::LocalGet(args),
                cast(types),
                W::ArrayLen,
                W::I32Const(method.params.len() as i32),
                W::I32Ne,
                W::BrIf(0),
            ]);
            method.match_parameters(args, types, l, c)?;
        }
        if registry.custom_names && !method.params.is_empty() {
            // Bean descriptors retain the originating validator's provider.
            field(class, 5, 0, c);
            c.extend([
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
            ]);
            field(class, 5, 0, c);
            c.push(W::Call(l.class_mirror(owner).1));
            if !ctor {
                c.push(W::Call(name));
            }
            for part in &method.params {
                c.push(W::Call(mirror(&part.ty, l)?));
            }
            c.push(W::ArrayNewFixed {
                array_type_index: types,
                array_size: method.params.len() as u32,
            });
            let (op, desc) = if ctor {
                (
                    "getDeclaredConstructor",
                    "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
                )
            } else {
                (
                    "getDeclaredMethod",
                    "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                )
            };
            c.push(W::Call(virtual_call(Builtin::Class, op, desc, l)?));
            method.provider_names(l, c)?;
            c.extend([W::End, W::LocalSet(NAMES)]);
        }
        collection(J(C::ArrayList), LIST, l, c)?;
        for (n, p) in method.params.iter().enumerate() {
            c.push(W::LocalGet(LIST));
            method.part(&registry, lookup, owner, p, ParameterInfoImpl, n, l, c)?;
            c.extend([
                W::Call(virtual_call(J(C::List), "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        }
        if all {
            c.push(W::LocalGet(OUT));
        }
        c.extend([
            W::Call(mirror(&method.result.ty, l)?),
            W::Call(static_call(
                class,
                J(C::Collections),
                "emptySet",
                "()Ljava/util/Set;",
                l,
            )?),
            W::Call(name),
            W::LocalGet(LIST),
            W::Call(static_call(
                class,
                J(C::Collections),
                "unmodifiableList",
                "(Ljava/util/List;)Ljava/util/List;",
                l,
            )?),
        ]);
        method.part(
            &registry,
            lookup,
            owner,
            &method.cross,
            CrossInfoImpl,
            0,
            l,
            c,
        )?;
        method.part(
            &registry,
            lookup,
            owner,
            &method.result,
            ReturnInfoImpl,
            0,
            l,
            c,
        )?;
        selection::active(
            method.params.iter().chain([&method.cross]),
            B(BeanInfoImpl),
            l,
            c,
        )?;
        selection::active(std::iter::once(&method.result), B(BeanInfoImpl), l, c)?;
        c.extend([
            W::RefNull(NULL_REF),
            W::StructNew(l.builtin_instance(B(if ctor {
                ConstructorInfoImpl
            } else {
                MethodInfoImpl
            }))),
        ]);
        if all {
            c.extend([
                W::Call(virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        } else {
            c.push(W::Return);
        }
        c.push(W::End);
    }
    if all {
        c.extend([
            W::LocalGet(OUT),
            W::Call(static_call(
                class,
                J(C::Collections),
                "unmodifiableSet",
                "(Ljava/util/Set;)Ljava/util/Set;",
                l,
            )?),
        ]);
    } else {
        c.push(W::RefNull(NULL_REF));
    }
    let mut locals = vec![PAYLOAD; (FLAGS - argc) as usize];
    locals.extend([ValType::I32, ValType::I32]);
    if registry.custom_names {
        locals.push(PAYLOAD);
    }
    if registry.has_alternatives() {
        locals.push(ValType::I32);
    }
    Ok(locals)
}

impl Executable {
    fn provider_names<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let sig = if self.ctor {
            "(Ljava/lang/reflect/Constructor;)Ljava/util/List;"
        } else {
            "(Ljava/lang/reflect/Method;)Ljava/util/List;"
        };
        c.push(W::Call(virtual_call(
            B(NameProvider),
            "getParameterNames",
            sig,
            l,
        )?));
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn part<R: Read + Seek>(
        &self,
        registry: &custom::Registry,
        lookup: u32,
        owner: u32,
        part: &Part,
        kind: Class,
        n: usize,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let ty = l.builtin_instance(B(kind));
        for slot in [DIRECT, CONVERSIONS, CHILDREN] {
            collection(J(C::LinkedHashSet), slot, l, c)?;
        }
        collection(J(C::LinkedHashMap), ARGS, l, c)?;
        c.extend([W::Call(mirror(&part.ty, l)?), W::LocalGet(DIRECT)]);
        let name = concat::word(&part.name, l);
        if registry.custom_names && kind == ParameterInfoImpl {
            c.extend([
                W::LocalGet(NAMES),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::Call(name),
                W::Else,
                W::LocalGet(NAMES),
                W::I32Const(n as i32),
                W::Call(virtual_call(J(C::List), "get", "(I)Ljava/lang/Object;", l)?),
                W::End,
            ]);
        } else {
            c.push(W::Call(name));
        }
        c.extend([
            W::I32Const(0),
            W::LocalGet(CONVERSIONS),
            W::LocalGet(CHILDREN),
            W::LocalGet(ARGS),
            W::RefNull(NULL_REF),
            W::I32Const(n as i32),
            W::StructNew(ty),
            W::LocalSet(ITEM),
        ]);
        let declaration = if kind == ParameterInfoImpl {
            "PARAMETER"
        } else if self.ctor {
            "CONSTRUCTOR"
        } else {
            "METHOD"
        };
        attach(
            registry,
            lookup,
            owner,
            ty,
            declaration,
            self.defaults.as_deref(),
            &part.rules,
            &part.targets,
            l,
            c,
        )?;
        for case in &part.cases {
            case.active(B(BeanInfoImpl), l, c)?;
            c.push(W::If(EMPTY));
            attach(
                registry,
                lookup,
                owner,
                ty,
                declaration,
                self.defaults.as_deref(),
                &case.rules,
                &case.targets,
                l,
                c,
            )?;
            c.push(W::End);
        }
        c.push(W::LocalGet(ITEM));
        Ok(())
    }
}
