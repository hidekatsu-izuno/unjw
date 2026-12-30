//! Resolve composing annotations and forward attributes during linking.
//! Each composition edge sees its own copy of the child's annotation.
use super::*;

const SINGLE: &str = "Ljakarta/validation/ReportAsSingleViolation;";
const OVERRIDE: &str = "Ljakarta/validation/OverridesAttribute;";
const OVERRIDES: &str = "Ljakarta/validation/OverridesAttribute$List;";

struct Forward {
    source: String,
    signature: String,
    constraint: String,
    attribute: String,
    index: Option<usize>,
}

pub(super) struct Composition {
    annotations: Vec<RuntimeAnnotation>,
    pub(super) single: bool,
    forward: Vec<Forward>,
}

// A child may reuse the parent slot only if its readers understand that
// layout. Follow custom forwarding chains, including repeatable overrides.
pub(in crate::wasm::bytecode::bean_validation) fn supports_xml_overrides<R: Read + Seek>(
    file: &ClassFile,
    l: &mut Linker<R>,
) -> Option<bool> {
    let mut pending = vec![Composition::read(file).ok()?];
    let mut visited = std::collections::BTreeSet::new();
    while let Some(composition) = pending.pop() {
        for edge in composition.forward {
            if let Some(kind) = edge.constraint.strip_prefix(index::PREFIX) {
                match (kind, edge.attribute.as_str(), edge.signature.as_str()) {
                    (_, "message", "()Ljava/lang/String;")
                    | ("Min;" | "Max;", "value", "()J")
                    | ("Size;", "min" | "max", "()I")
                    | ("Digits;", "integer" | "fraction", "()I")
                    | ("DecimalMin;" | "DecimalMax;", "value", "()Ljava/lang/String;")
                    | ("DecimalMin;" | "DecimalMax;", "inclusive", "()Z")
                    | ("Pattern;" | "Email;", "regexp", "()Ljava/lang/String;")
                    | (
                        "Pattern;" | "Email;",
                        "flags",
                        "()[Ljakarta/validation/constraints/Pattern$Flag;",
                    ) => {}
                    _ => return Some(false),
                }
            } else {
                if matches!(edge.attribute.as_str(), "groups" | "payload") {
                    return Some(false);
                }
                let name = internal(&edge.constraint)?;
                if !visited.insert(name.to_owned()) {
                    continue;
                }
                let child = l.classes.bean_file(name)?;
                pending.push(Composition::read(&child).ok()?);
            }
        }
    }
    Some(true)
}

impl Registry {
    // A composed constraint exposes its children's descriptors, even if it
    // does not have a validator of its own. Include transitive parents once.
    pub(super) fn include_compositions(&mut self) {
        if !self.has_overrides() {
            return;
        }
        let mut parents = std::collections::BTreeMap::<String, Vec<String>>::new();
        for (name, def) in &self.definitions {
            for child in index::flatten(self, def.composition.annotations.clone()) {
                parents
                    .entry(child.annotation.descriptor)
                    .or_default()
                    .push(name.clone());
            }
        }
        let mut todo = self.overridden.keys().cloned().collect::<Vec<_>>();
        while let Some(child) = todo.pop() {
            let slots = self.overridden[&child].clone();
            for name in parents.get(&child).into_iter().flatten() {
                let inherited = self.overridden.entry(name.clone()).or_default();
                let before = inherited.len();
                inherited.extend(&slots);
                if inherited.len() != before {
                    todo.push(name.clone());
                }
            }
        }
    }
}

impl Composition {
    pub(super) fn read(file: &ClassFile) -> Result<Self> {
        let annotations =
            file.runtime_annotations(|d| d != USE && !d.starts_with("Ljava/lang/annotation/"))?;
        let single = annotations.iter().any(|a| a.descriptor == SINGLE);
        let mut forward = Vec::new();
        for method in &file.methods {
            let mut overrides = Vec::new();
            for mut marker in
                file.runtime_member_annotations(&method.name, &method.descriptor, false)?
            {
                match marker.descriptor.as_str() {
                    OVERRIDE => overrides.push(marker),
                    OVERRIDES => {
                        if let Some(A::Array(entries)) = marker.elements.shift_remove("value") {
                            overrides.extend(entries.into_iter().filter_map(|v| match v {
                                A::Annotation(a) => Some(a),
                                _ => None,
                            }));
                        }
                    }
                    _ => {}
                }
            }
            for marker in overrides {
                let Some(A::Class(target)) = marker.elements.get("constraint") else {
                    continue;
                };
                let attribute = match marker.elements.get("name") {
                    Some(A::String(name)) if !name.is_empty() => String::from_utf16_lossy(name),
                    _ => method.name.clone(),
                };
                let index = match marker.elements.get("constraintIndex") {
                    Some(A::Integer(n)) if *n >= 0 => Some(*n as usize),
                    _ => None,
                };
                forward.push(Forward {
                    source: method.name.clone(),
                    signature: method.descriptor.clone(),
                    constraint: target.clone(),
                    attribute,
                    index,
                });
            }
        }
        Ok(Self {
            annotations,
            single,
            forward,
        })
    }

    pub(super) fn children(
        &self,
        registry: &Registry,
        parent: &index::Rule,
    ) -> Option<Vec<index::Rule>> {
        let mut children = index::flatten(registry, self.annotations.clone());
        children.retain(|a| {
            a.descriptor.starts_with(index::PREFIX) || registry.contains(&a.descriptor)
        });
        for forward in &self.forward {
            let mut matches = children
                .iter_mut()
                .filter(|a| a.descriptor == forward.constraint);
            let child = if let Some(n) = forward.index {
                matches.nth(n)?
            } else {
                let first = matches.next()?;
                if matches.next().is_some() {
                    return None;
                }
                first
            };
            let valid = if let Some(def) = registry.definitions.get(&forward.constraint) {
                def.attributes.get(&forward.attribute) == Some(&forward.signature)
            } else {
                Builtin::by_name(internal(&forward.constraint)?)?
                    .method(&forward.attribute, &forward.signature)
                    .is_some()
            };
            if !valid {
                return None;
            }
            if let Some(slot) = parent
                .custom_offsets
                .as_ref()
                .and_then(|fields| fields.get(&forward.source))
            {
                // A numeric limit and its message may be forwarded from
                // distinct attributes. Never use the parent's first slot
                // as a fallback for a member that was not forwarded.
                child.bound_offset = parent.bound_offset;
                let offsets = child.custom_offsets.get_or_insert_with(Default::default);
                std::rc::Rc::make_mut(offsets).insert(forward.attribute.clone(), slot.clone());
            }
            child.annotation.elements.insert(
                forward.attribute.clone(),
                parent.elements.get(&forward.source)?.clone(),
            );
        }
        for child in &mut children {
            child.implicit.clone_from(&parent.implicit);
            for name in ["groups", "payload"] {
                if let Some(value) = parent.elements.get(name) {
                    child
                        .annotation
                        .elements
                        .insert(name.to_string(), value.clone());
                }
            }
        }
        Some(children)
    }
}

struct Site<'a> {
    registry: &'a Registry,
    ty: &'a str,
    additional_bounds: &'a [String],
    key: Option<PathName>,
    layers: &'a [container::Layer],
}

impl Registry {
    pub(in crate::wasm::bytecode::bean_validation) fn emit<R: Read + Seek>(
        &self,
        a: &index::Rule,
        ty: &str,
        additional_bounds: &[String],
        key: Option<PathName>,
        layers: &[container::Layer],
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        Site {
            registry: self,
            ty,
            additional_bounds,
            key,
            layers,
        }
        .emit(a, false, &mut Vec::new(), l, c)
    }
}

impl Site<'_> {
    fn report<R: Read + Seek>(
        &self,
        a: &index::Rule,
        template: &str,
        message: &messages::Text,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let template = a.template_operand(template, l, c)?;
        index::failure(
            self.registry.violation_id(a),
            self.key,
            self.layers,
            template,
            message,
            self.registry.custom_interpolator,
            l,
            c,
        )
    }

    fn validate_leaf<R: Read + Seek>(
        &self,
        a: &index::Rule,
        suppressed: bool,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let mut builtin_type = self.ty;
        let names = self.registry.validators(a);
        if names.is_some() || !self.additional_bounds.is_empty() {
            let include = names.is_none() || self.registry.replacement(a).is_some_and(|r| r.0);
            match select(
                include.then_some(&a.annotation),
                names.unwrap_or_default(),
                self.ty,
                self.additional_bounds,
                self.registry.cross,
                l,
            )? {
                Some(Selected::Application(name)) => {
                    return self.registry.validator(
                        name,
                        a,
                        self.ty,
                        self.key,
                        self.layers,
                        suppressed,
                        l,
                        c,
                    );
                }
                None => {
                    throw(B(UnexpectedType), l, c);
                    return Ok(());
                }
                Some(Selected::Builtin(bound)) => builtin_type = bound,
            }
        }
        let (template, message) = rules::emit(a, builtin_type, self.registry, l, c)?;
        c.push(W::I32Eqz);
        if suppressed {
            c.push(W::BrIf(self.registry.selection_depth.get()));
        } else {
            c.push(W::If(EMPTY));
            self.report(a, &template, &message, l, c)?;
            c.push(W::End);
        }
        Ok(())
    }

    // A suppressed failure branches directly to the enclosing single-violation
    // handler. No intermediate violation objects or temporary sets are needed.
    fn emit<R: Read + Seek>(
        &self,
        a: &index::Rule,
        suppressed: bool,
        stack: &mut Vec<String>,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let Some(def) = self.registry.definitions.get(&a.descriptor) else {
            return self
                .registry
                .selected(a, Selection::Validate, l, c, |l, c| {
                    self.validate_leaf(a, suppressed, l, c)
                });
        };
        if stack.contains(&a.descriptor) {
            throw(B(DefinitionException), l, c);
            return Ok(());
        }
        let Some(children) = def.composition.children(self.registry, a) else {
            throw(B(DefinitionException), l, c);
            return Ok(());
        };
        let single = !suppressed && !children.is_empty() && def.composition.single;
        if single {
            c.extend([W::Block(EMPTY), W::Block(EMPTY)]);
        }
        stack.push(a.descriptor.clone());
        for child in &children {
            self.emit(child, suppressed || single, stack, l, c)?;
        }
        stack.pop();
        // The single-violation branch must include the selection block
        // when returning from a replaced validator.
        if children.is_empty()
            || !def.validators.is_empty()
            || self.registry.replacements.contains_key(&a.descriptor)
        {
            self.registry
                .selected(a, Selection::Validate, l, c, |l, c| {
                    if self.registry.validators(a).is_some_and(|v| !v.is_empty())
                        || children.is_empty()
                    {
                        self.validate_leaf(a, suppressed || single, l, c)?;
                    }
                    Ok(())
                })?;
        }
        if single {
            c.extend([W::Br(1), W::End]);
            if let Some((template, message)) = message(
                a,
                &self.registry.messages,
                self.ty,
                l.classes.target_release(),
                false,
            ) {
                self.registry
                    .selected(a, Selection::Validate, l, c, |l, c| {
                        self.report(a, &template, &message, l, c)
                    })?;
            } else {
                throw(B(DefinitionException), l, c);
            }
            c.push(W::End);
        }
        Ok(())
    }
}
