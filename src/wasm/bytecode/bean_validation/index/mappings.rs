//! Resolve mapping declarations at link time. Do not link an incomplete set of
//! constraints if any document, member or annotation element is invalid.
use super::*;
mod catalog;
use crate::java::classfile::ENUM;
use crate::java::classfile::signatures::{self, Type};
use crate::wasm::validation_xml::{
    Settings,
    mappings::{Attributes, BoundKinds, BoundTarget, Input, Site},
};
pub(in crate::wasm::bytecode::bean_validation) use catalog::catalog;
use std::collections::BTreeMap;

pub(in crate::wasm::bytecode::bean_validation) struct Bound {
    pub ignore: bool,
    pub class_rules: Option<Declared>,
    pub fields: BTreeMap<String, Vec<Declared>>,
    pub getters: BTreeMap<String, Vec<Declared>>,
    pub ignore_class: bool,
    pub sequence: Option<Vec<String>>,
    pub methods: BTreeMap<String, Vec<Executable>>,
}

pub(in crate::wasm::bytecode::bean_validation) struct Declared {
    pub ignore: bool,
    pub rules: Vec<RuntimeAnnotation>,
    bounds: Vec<(Option<usize>, usize)>,
    bound_offset: Option<i32>,
    optional: Vec<(Option<usize>, usize)>,
    flag_offset: Option<i32>,
    targets: Vec<container::TargetRules<RuntimeAnnotation>>,
}
impl Declared {
    pub(super) fn constraints(&self, registry: &custom::Registry) -> Vec<Rule> {
        self.rules_for(None, &self.rules, registry)
    }

    fn rules_for(
        &self,
        target: Option<usize>,
        source: &[RuntimeAnnotation],
        registry: &custom::Registry,
    ) -> Vec<Rule> {
        let mut next = self.bounds.partition_point(|(t, _)| *t < target);
        let mut flag = self.optional.partition_point(|(t, _)| *t < target);
        flatten_with_offsets(registry, source.iter().cloned(), |i| {
            let selected = if self.optional.get(flag) == Some(&(target, i)) {
                let slot = self.flag_offset.map(|base| base + flag as i32);
                flag += 1;
                slot
            } else {
                None
            };
            let bound = (|| {
                let base = self.bound_offset?;
                if self.bounds.get(next) != Some(&(target, i)) {
                    return None;
                }
                let offset = base + 8 * next as i32;
                // All contiguous words for one annotation share its base.
                while self.bounds.get(next) == Some(&(target, i)) {
                    next += 1;
                }
                Some(offset)
            })();
            (bound, selected)
        })
    }

    pub(super) fn merge_targets(
        &self,
        custom: &custom::Registry,
        targets: &mut Vec<container::TargetRules>,
    ) {
        for (i, target) in self.targets.iter().enumerate() {
            let constraints = self.rules_for(Some(i), &target.constraints, custom);
            if let Some(existing) = targets.iter_mut().find(|t| t.steps == target.steps) {
                existing.constraints.extend(constraints);
            } else {
                targets.push(container::TargetRules {
                    steps: target.steps.clone(),
                    ty: target.ty.clone(),
                    additional_bounds: target.additional_bounds.clone(),
                    arguments: target.arguments.clone(),
                    constraints,
                });
            }
        }
    }
}

fn declared(
    kinds: BoundKinds,
    scope: &container::Scope<'_>,
    signature: Option<&signatures::MethodSignature>,
    site: &Site,
    ty: Option<&Type>,
    rules: &mut impl FnMut(&Site) -> Option<Vec<RuntimeAnnotation>>,
) -> Option<Declared> {
    let mut targets = vec![];
    let mut todo = vec![(site, ty, vec![])];
    while let Some((parent, ty, path)) = todo.pop() {
        let mut seen = std::collections::BTreeSet::new();
        for (index, child) in &parent.containers {
            let Type::Class {
                name, arguments, ..
            } = ty?
            else {
                return None;
            };
            let index = match index {
                Some(i) => *i,
                None if arguments.len() == 1 => 0,
                _ => return None,
            };
            if !seen.insert(index) {
                return None;
            }
            let inner = container::read_type(arguments.get(index as usize)?);
            let mut steps = path.clone();
            steps.push((name.clone(), index));
            if !child.rules.is_empty() {
                let parameters = signature.map_or(&[][..], |s| s.parameters.as_slice());
                let (ty, additional_bounds) = container::element_type(inner, scope, parameters);
                targets.push(container::TargetRules {
                    steps: steps.clone(),
                    ty,
                    additional_bounds,
                    arguments: container::arguments(inner, scope, parameters),
                    constraints: rules(child)?,
                });
            }
            todo.push((child, Some(inner), steps));
        }
    }
    let mut bounds = vec![];
    let mut optional = vec![];
    site.layout(kinds, |target, index, pair, flag| {
        if pair.is_some() {
            bounds.push((target, index));
        }
        if flag.is_some() {
            optional.push((target, index));
        }
    });
    Some(Declared {
        ignore: site.ignore,
        rules: rules(site)?,
        bounds,
        bound_offset: None,
        optional,
        flag_offset: None,
        targets,
    })
}
pub(in crate::wasm::bytecode::bean_validation) struct Executable {
    pub ignore: bool,
    pub parameters: Vec<Declared>,
    pub cross: Option<Declared>,
    pub result: Option<Declared>,
}

fn scalar<R: Read + Seek>(ty: &str, input: &Input, package: &str, l: &mut Linker<R>) -> Option<A> {
    let raw = match input {
        Input::Text(s) => s,
        Input::Annotation(attrs) => {
            let name = ty.strip_prefix('L')?.strip_suffix(';')?;
            return Some(A::Annotation(bind(name, attrs, package, true, l)?));
        }
    };
    let value = raw.trim();
    Some(match ty {
        "Ljava/lang/String;" => A::String(raw.encode_utf16().collect()),
        "Ljava/lang/Class;" => {
            let name = crate::wasm::validation_xml::mappings::scalars::class_name(package, value)?
                .replace('.', "/");
            let desc = if name.starts_with('[') {
                name
            } else {
                format!("L{name};")
            };
            if let Some(item) = desc.trim_start_matches('[').strip_prefix('L') {
                let item = item.strip_suffix(';')?;
                if Builtin::by_name(item).is_none() {
                    l.classes.bean_file(item)?;
                }
            }
            A::Class(desc)
        }
        "B" | "S" | "C" | "I" | "Z" => {
            use crate::wasm::validation_xml::mappings::scalars::Kind;
            let n = Kind::descriptor(ty)?.narrow(raw)?;
            match ty {
                "I" => A::Integer(n),
                "Z" => A::Boolean(n != 0),
                _ => A::Narrow(ty.as_bytes()[0], n),
            }
        }
        "J" => A::Long(value.parse().ok()?),
        "F" => A::Float(crate::java::floating::parse(value, false)? as u32),
        "D" => A::Double(crate::java::floating::parse(value, true)?),
        _ if ty.starts_with('L') && ty.ends_with(';') => {
            let name = &ty[1..ty.len() - 1];
            let valid = if let Some(Builtin::Annotation(annotation::Class::Jakarta(kind))) =
                Builtin::by_name(name)
            {
                kind.constants()?.contains(&value)
            } else {
                let file = l.classes.bean_file(name)?;
                file.access & ENUM != 0
                    && file
                        .fields
                        .iter()
                        .any(|f| f.access & ENUM != 0 && f.name == value)
            };
            if !valid {
                return None;
            }
            A::Enum {
                descriptor: ty.into(),
                name: value.into(),
            }
        }
        _ => return None,
    })
}

fn bind<R: Read + Seek>(
    name: &str,
    attributes: &Attributes,
    package: &str,
    nested: bool,
    l: &mut Linker<R>,
) -> Option<RuntimeAnnotation> {
    let descriptor = format!("L{name};");
    let mut schema = BTreeMap::new();
    if matches!(descriptor.as_str(), VALID | CONVERT) || descriptor.starts_with(PREFIX) {
        let Builtin::Annotation(annotation::Class::Jakarta(kind)) = Builtin::by_name(name)? else {
            return None;
        };
        if descriptor.starts_with(PREFIX)
            && (!kind.signatures().any(|(n, _)| n == "message") || name.contains('$'))
        {
            return None;
        }
        for (key, ty) in kind.signatures() {
            schema.insert(
                key.to_owned(),
                (ty.to_owned(), kind.default_value(key).is_none()),
            );
        }
    } else {
        let file = l.classes.bean_file(name)?;
        if file.access & crate::java::classfile::ANNOTATION == 0
            || !nested
                && file
                    .runtime_annotations(|d| d == "Ljakarta/validation/Constraint;")
                    .ok()?
                    .is_empty()
        {
            return None;
        }
        for method in &file.methods {
            if method.access & (STATIC | SYNTHETIC) != 0 {
                continue;
            }
            schema.insert(
                method.name.clone(),
                (
                    method.descriptor.clone(),
                    file.annotation_default(method).ok()?.is_none(),
                ),
            );
        }
    }
    let mut a = RuntimeAnnotation {
        descriptor,
        elements: Default::default(),
    };
    for (key, values) in attributes {
        let (method, _) = schema.remove(key)?;
        let ty = method.strip_prefix("()")?;
        let value = if let Some(inner) = ty.strip_prefix('[') {
            A::Array(
                values
                    .iter()
                    .map(|s| scalar(inner, s, package, l))
                    .collect::<Option<_>>()?,
            )
        } else if values.is_empty() && !matches!(key.as_str(), "groups" | "payload") {
            scalar(ty, &Input::Text(String::new()), package, l)?
        } else {
            let [s] = values.as_slice() else {
                return None;
            };
            scalar(ty, s, package, l)?
        };
        a.elements.insert(key.clone(), value);
    }
    if schema.values().any(|(_, required)| *required) {
        return None;
    }
    Some(a)
}

// An invalid definition fails when the configured factory is built,
// without loading or initializing the validator in an annotation-only app.
pub(in crate::wasm::bytecode::bean_validation) fn definition_error<R: Read + Seek>(
    spec: &Settings,
    l: &mut Linker<R>,
) -> Option<Builtin> {
    for (name, definition) in &spec.definitions {
        for class in &definition.validators {
            let Some(sig) = custom::generics::resolve(class, l) else {
                return Some(ERROR);
            };
            if sig.annotation.is_some_and(|a| a != format!("L{name};")) {
                return Some(B(DefinitionException));
            }
        }
    }
    None
}

pub(super) fn configured<R: Read + Seek>(
    registry: &mut custom::Registry,
    l: &mut Linker<R>,
) -> Result<BTreeMap<String, Bound>> {
    if let Some(spec) = l.classes.validation_xml()?
        && definition_error(&spec, l).is_none()
    {
        let extra = catalog(l)?;
        for (owner, fields) in &extra.scalars {
            let members = fields
                .members
                .iter()
                .map(|(key, kind)| {
                    let array = fields
                        .arrays
                        .get(key)
                        .or_else(|| fields.nested.get(key))
                        .map(|desc| std::rc::Rc::from(desc.as_str()));
                    (key.clone(), (*kind, array))
                })
                .collect();
            registry.xml_fields.insert(format!("L{owner};"), members);
        }
        let kinds = BoundKinds::new().with_scalars(&extra.scalars);
        let Some(mut bindings) = resolve_with_kinds(&spec, kinds, l) else {
            return Ok(BTreeMap::new());
        };
        if let Some(additional) = resolve_with_kinds(&extra.additional, kinds, l) {
            bindings.extend(additional);
        }
        for (name, slots) in &extra.bound_offsets {
            let Some(bean) = bindings.get_mut(name) else {
                continue;
            };
            for (target, key, offset, flag) in slots {
                let bind = |site: &mut Declared| {
                    if !site.optional.is_empty() {
                        site.flag_offset = Some(*flag);
                    }
                    if !site.bounds.is_empty() {
                        site.bound_offset = Some(*offset);
                    }
                };
                match target {
                    BoundTarget::Class => bean.class_rules.iter_mut().for_each(bind),
                    BoundTarget::Field => bean
                        .fields
                        .get_mut(key)
                        .into_iter()
                        .flatten()
                        .for_each(bind),
                    BoundTarget::Getter => bean
                        .getters
                        .get_mut(key)
                        .into_iter()
                        .flatten()
                        .for_each(bind),
                    BoundTarget::Parameter(i) => bean
                        .methods
                        .get_mut(key)
                        .into_iter()
                        .flatten()
                        .filter_map(|m| m.parameters.get_mut(*i))
                        .for_each(bind),
                    BoundTarget::Cross => bean
                        .methods
                        .get_mut(key)
                        .into_iter()
                        .flatten()
                        .filter_map(|m| m.cross.as_mut())
                        .for_each(bind),
                    BoundTarget::Result => bean
                        .methods
                        .get_mut(key)
                        .into_iter()
                        .flatten()
                        .filter_map(|m| m.result.as_mut())
                        .for_each(bind),
                }
            }
        }
        registry.apply_definitions(&extra);
        return Ok(bindings);
    }
    Ok(BTreeMap::new())
}

pub(in crate::wasm::bytecode::bean_validation) fn resolve<R: Read + Seek>(
    settings: &Settings,
    l: &mut Linker<R>,
) -> Option<BTreeMap<String, Bound>> {
    resolve_with_kinds(settings, BoundKinds::new(), l)
}

fn resolve_with_kinds<R: Read + Seek>(
    settings: &Settings,
    kinds: BoundKinds,
    l: &mut Linker<R>,
) -> Option<BTreeMap<String, Bound>> {
    for name in settings.definitions.keys() {
        if name.starts_with("jakarta/validation/constraints/") {
            let Builtin::Annotation(annotation::Class::Jakarta(kind)) = Builtin::by_name(name)?
            else {
                return None;
            };
            if name.contains('$') || !kind.signatures().any(|(n, _)| n == "message") {
                return None;
            }
        } else {
            let file = l.classes.bean_file(name)?;
            if file.access & crate::java::classfile::ANNOTATION == 0
                || file
                    .runtime_annotations(|d| d == "Ljakarta/validation/Constraint;")
                    .ok()?
                    .is_empty()
            {
                return None;
            }
        }
    }
    let mut result = BTreeMap::new();
    for (name, bean) in settings.beans.as_ref()? {
        let file = l.classes.bean_file(name)?;
        if let Some(order) = &bean.sequence {
            if file.access & INTERFACE != 0 {
                return None;
            }
            for group in order {
                if Builtin::by_name(group).is_none() {
                    l.classes.bean_file(group)?;
                }
            }
        }
        let scope = container::Scope::new(&file, l);
        let mut rules = |site: &Site| {
            site.rules
                .iter()
                .map(|rule| bind(&rule.name, &rule.attributes, &rule.package, false, l))
                .collect::<Option<Vec<_>>>()
        };
        let mut bound = Bound {
            ignore: bean.ignore,
            sequence: bean.sequence.clone(),
            ignore_class: bean.class.as_ref().map_or(bean.ignore, |site| site.ignore),
            class_rules: if let Some(site) = &bean.class {
                Some(declared(kinds, &scope, None, site, None, &mut rules)?)
            } else {
                None
            },
            fields: BTreeMap::new(),
            getters: BTreeMap::new(),
            methods: BTreeMap::new(),
        };
        for (key, site) in &bean.fields {
            let f = file
                .fields
                .iter()
                .find(|f| f.access & (STATIC | SYNTHETIC) == 0 && f.name == *key)?;
            let ty = f.signature.as_deref().and_then(signatures::field);
            let choices = std::iter::once(site)
                .chain(bean.alternatives.get(key).into_iter().flatten())
                .map(|site| declared(kinds, &scope, None, site, ty.as_ref(), &mut rules))
                .collect::<Option<Vec<_>>>()?;
            bound.fields.insert(key.clone(), choices);
        }
        for (key, site) in &bean.getters {
            let m = file.methods.iter().find(|m| {
                m.access & (STATIC | SYNTHETIC) == 0
                    && property(&m.name, &m.descriptor).as_ref() == Some(key)
            })?;
            let signature = m.signature.as_deref().and_then(signatures::method);
            let choices = std::iter::once(site)
                .chain(bean.getter_alternatives.get(key).into_iter().flatten())
                .map(|site| {
                    declared(
                        kinds,
                        &scope,
                        signature.as_ref(),
                        site,
                        signature.as_ref().map(|s| &s.result),
                        &mut rules,
                    )
                })
                .collect::<Option<Vec<_>>>()?;
            bound.getters.insert(key.clone(), choices);
        }
        for (key, method) in &bean.methods {
            let (method_name, params) = key.split_once('(')?;
            let m = file.methods.iter().find(|m| {
                m.access & (STATIC | SYNTHETIC) == 0
                    && m.name == method_name
                    && m.descriptor
                        .strip_prefix('(')
                        .is_some_and(|d| d.starts_with(params))
            })?;
            if property(&m.name, &m.descriptor).is_some_and(|p| bean.getters.contains_key(&p)) {
                return None;
            }
            let signature = m.signature.as_deref().and_then(signatures::method);
            let mut choices = Vec::new();
            for method in std::iter::once(method)
                .chain(bean.method_alternatives.get(key).into_iter().flatten())
            {
                let parameters = method
                    .parameters
                    .iter()
                    .enumerate()
                    .map(|(i, site)| {
                        declared(
                            kinds,
                            &scope,
                            signature.as_ref(),
                            site,
                            signature.as_ref().and_then(|s| s.formals.get(i)),
                            &mut rules,
                        )
                    })
                    .collect::<Option<Vec<_>>>()?;
                let cross = if let Some(site) = &method.cross {
                    Some(declared(kinds, &scope, None, site, None, &mut rules)?)
                } else {
                    None
                };
                let result = if let Some(site) = &method.result {
                    Some(declared(
                        kinds,
                        &scope,
                        signature.as_ref(),
                        site,
                        signature.as_ref().map(|s| &s.result),
                        &mut rules,
                    )?)
                } else {
                    None
                };
                choices.push(Executable {
                    ignore: method.ignore,
                    parameters,
                    cross,
                    result,
                });
            }
            bound.methods.insert(key.clone(), choices);
        }
        result.insert(name.clone(), bound);
    }
    Some(result)
}

impl Bound {
    pub(super) fn choices(&self, member: &Member) -> &[Declared] {
        match member.source {
            Source::Field(_) => self.fields.get(&member.name),
            Source::Getter(..) => self.getters.get(&member.name),
            Source::Supplied => None,
        }
        .map(Vec::as_slice)
        .unwrap_or_default()
    }

    pub(super) fn merge(&self, custom: &custom::Registry, member: &mut Member) {
        if matches!(member.source, Source::Supplied) {
            return;
        }
        let site = self.choices(member).get((member.selection - 1) as usize);
        if site.map_or(self.ignore, |s| s.ignore) {
            member.constraints.clear();
            member.targets.clear();
        }
        if let Some(site) = site {
            member.constraints.extend(site.constraints(custom));
            site.merge_targets(custom, &mut member.targets);
        }
    }
}
