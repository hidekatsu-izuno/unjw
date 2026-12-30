//! Link application-defined constraint validators to their annotated members.
//! A constraint declaration gets a lazily initialized validator and a fresh
//! invocation context. The latter never leaks into the next validation.
use super::super::exceptions;
use super::index::{CURRENT, TEMP};
use super::*;
use crate::java::classfile::{
    ANNOTATION, AnnotationValue as A, ClassFile, MethodRef, RuntimeAnnotation, SYNTHETIC,
    signatures,
};
use std::collections::BTreeMap;
const CTX: u32 = 15;
const ITER: u32 = 16;
pub(super) const TEMPLATE: u32 = 17;
const USE: &str = "Ljakarta/validation/Constraint;";
const CHECK_VALUE: &str = "(Ljava/lang/Object;Ljakarta/validation/ConstraintValidatorContext;)Z";

mod comparison;
mod composition;
pub(super) use composition::supports_xml_overrides;
pub(super) use comparison::Condition;
pub(super) mod generics;
pub(super) mod metadata;
struct Definition {
    composition: composition::Composition,
    attributes: BTreeMap<String, String>,
    validators: Vec<String>,
    defaults: Vec<(String, A)>,
}
pub(super) enum Selection {
    Validate,
    Descriptor { source: Builtin, choice_local: u32 },
}

#[derive(Default)]
pub(super) struct Registry {
    pub(super) xml_fields: BTreeMap<String, index::XmlFields>,
    definitions: BTreeMap<String, Definition>,
    direct_slots: BTreeMap<String, usize>,
    overridden: BTreeMap<String, std::collections::BTreeSet<usize>>,
    replacements: BTreeMap<String, Vec<(bool, Vec<String>)>>,
    variant_counts: Vec<usize>,
    variant: std::cell::Cell<usize>,
    selection_depth: std::cell::Cell<u32>,
    pub(super) mapped: std::cell::Cell<bool>,
    catalog: metadata::Catalog,
    pub(super) messages: messages::Messages,
    pub(super) extractors: extractor::Extractors,
    pub(super) executable: bool,
    pub(super) track_visits: bool,
    pub(super) next_site: std::cell::Cell<i32>,
    pub(super) custom_interpolator: bool,
    pub(super) custom_names: bool,
    pub(super) custom_factory: bool,
    pub(super) cross: bool,
    // Declaration errors belonging to selectable executables must follow
    // the factory's choice, even when reported by a bean metadata query.
    invalid_members: std::collections::BTreeSet<InvalidExecutable>,
}

pub(super) type DeclarationChoice = (String, Option<(i32, bool)>, i32);

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct InvalidExecutable {
    receiver: String,
    declaration: Option<DeclarationChoice>,
    conflict: Condition,
    definition: Option<((i32, bool), u8)>,
}

#[derive(Clone, Copy)]
pub(super) struct RuleId<'a> {
    inherited: u32,
    direct: Option<(&'a str, u32)>,
}

impl RuleId<'_> {
    pub(super) fn emit<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Code,
        requested: impl FnOnce(&mut Linker<R>, &mut Code),
    ) -> Result<()> {
        c.push(W::I32Const(self.inherited as i32));
        if let Some((group, direct)) = self.direct {
            let owner = l.classes.load(group)?;
            c.push(W::I32Const(direct as i32));
            requested(l, c);
            c.extend([
                W::Call(l.class_mirror(owner).1),
                W::RefEq,
                W::I32Eqz,
                W::Select,
            ]);
        }
        Ok(())
    }
}

fn internal(desc: &str) -> Option<&str> {
    desc.strip_prefix('L')?.strip_suffix(';')
}

impl Registry {
    pub(super) fn invalid_executable<R: Read + Seek>(
        &mut self,
        receiver: &str,
        owner: &str,
        member: Option<(i32, bool)>,
        xml_choice: i32,
        definition: Option<((i32, bool), u8)>,
        l: &mut Linker<R>,
    ) -> Result<()> {
        // An unrelated XML mapping cannot affect an unlisted method unless
        // its owner suppresses all annotations. Keep only one error in that case.
        let declaration = if member.is_some()
            || index::mappings::catalog(l)?
                .annotation_suppressed
                .contains(owner)
        {
            Some((
                owner.to_owned(),
                member,
                if self.mapped.get() { xml_choice } else { 0 },
            ))
        } else {
            None
        };
        self.invalid_override(receiver, declaration, definition, Condition::Fixed(true));
        Ok(())
    }

    pub(super) fn invalid_override(
        &mut self,
        receiver: &str,
        declaration: Option<DeclarationChoice>,
        definition: Option<((i32, bool), u8)>,
        conflict: Condition,
    ) {
        if conflict == Condition::Fixed(false) {
            return;
        }
        self.invalid_members.insert(InvalidExecutable {
            receiver: receiver.to_owned(),
            declaration,
            definition,
            conflict,
        });
    }

    pub(super) fn check_declarations<R: Read + Seek>(
        &self,
        slot: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let applies = |name: &str, l: &mut Linker<R>, c: &mut Code| -> Result<()> {
            let ty = l.classes.load(name)?;
            c.extend([
                W::Call(l.class_mirror(ty).1),
                W::LocalGet(slot),
                W::Call(virtual_call(
                    Builtin::Class,
                    "isAssignableFrom",
                    "(Ljava/lang/Class;)Z",
                    l,
                )?),
            ]);
            Ok(())
        };
        for error in &self.invalid_members {
            applies(&error.receiver, l, c)?;
            if let Some((owner, member, choice)) = &error.declaration {
                index::executable_active(owner, *member, *choice, B(Engine), l, c)?;
                c.push(W::I32And);
            }
            if let Some((definition, choice)) = error.definition {
                index::factory_flag(Some(definition), B(Engine), l, c)?;
                c.extend([W::I32Const(i32::from(choice)), W::I32Eq, W::I32And]);
            }
            c.push(W::If(EMPTY));
            if error.conflict != Condition::Fixed(true) {
                error.conflict.emit(l, c)?;
                c.push(W::If(EMPTY));
            }
            throw(B(DeclarationException), l, c);
            if error.conflict != Condition::Fixed(true) {
                c.push(W::End);
            }
            c.push(W::End);
        }
        Ok(())
    }

    pub(super) fn collect(&mut self, file: &ClassFile) -> Result<()> {
        if file.access & ANNOTATION == 0 {
            return Ok(());
        }
        for a in file.runtime_annotations(|d| d == USE)? {
            let mut validators = Vec::new();
            if let Some(A::Array(types)) = a.elements.get("validatedBy") {
                for t in types {
                    if let A::Class(d) = t
                        && let Some(name) = internal(d)
                    {
                        validators.push(name.to_owned());
                    }
                }
            }
            let mut defaults = Vec::new();
            for method in &file.methods {
                if let Some(value) = file.annotation_default(method)? {
                    defaults.push((method.name.clone(), value));
                }
            }
            self.definitions.insert(
                format!("L{};", file.name),
                Definition {
                    composition: composition::Composition::read(file)?,
                    attributes: file
                        .methods
                        .iter()
                        .map(|m| (m.name.clone(), m.descriptor.clone()))
                        .collect(),
                    validators,
                    defaults,
                },
            );
        }
        Ok(())
    }
    pub(super) fn apply_definitions(
        &mut self,
        catalog: &crate::wasm::validation_xml::MappingCatalog,
    ) {
        for (position, (name, first)) in catalog.additional.definitions.iter().enumerate() {
            let key = format!("L{name};");
            let others = catalog.definition_choices.alternatives(name);
            self.variant_counts.push(1 + others.len());
            let builtin = key.starts_with(index::PREFIX);
            let original = self.definitions.get(&key).map(|d| d.validators.as_slice());
            if !builtin && original.is_none() {
                continue;
            }
            let mut changed = false;
            let mut lists = Vec::new();
            for settings in std::iter::once(first).chain(others) {
                let mut names = if settings.include {
                    original.unwrap_or_default().to_vec()
                } else {
                    Vec::new()
                };
                names.extend(settings.validators.iter().cloned());
                changed |= if builtin {
                    !settings.include || !names.is_empty()
                } else {
                    names != original.unwrap_or_default()
                };
                lists.push((builtin && settings.include, names));
            }
            if changed {
                self.replacements.insert(key.clone(), lists);
                self.overridden.entry(key).or_default().insert(position);
            }
        }
        self.direct_slots = self
            .overridden
            .iter()
            .map(|(name, slots)| (name.clone(), *slots.first().unwrap()))
            .collect();
        self.include_compositions();
    }

    pub(super) fn has_overrides(&self) -> bool {
        !self.overridden.is_empty()
    }

    // An annotation with its own replacement follows that definition.
    // A purely composed annotation uses a representative slot for its ID.
    fn definition_slot(&self, rule: &index::Rule) -> Option<usize> {
        self.direct_slots
            .get(&rule.descriptor)
            .copied()
            .or_else(|| self.overridden.get(&rule.descriptor)?.first().copied())
    }

    pub(super) fn has_alternatives(&self) -> bool {
        self.variant_counts.iter().any(|&count| count > 1)
    }

    // Read the selection once. Descriptor IDs for a rule are consecutive,
    // while validation has to dispatch to the actual validator bodies.
    pub(super) fn selected<R: Read + Seek>(
        &self,
        rule: &index::Rule,
        selection: Selection,
        l: &mut Linker<R>,
        c: &mut Code,
        emit: impl Fn(&mut Linker<R>, &mut Code) -> Result<()>,
    ) -> Result<()> {
        let Some(slot) = self.definition_slot(rule) else {
            return emit(l, c);
        };
        let catalog = index::mappings::catalog(l)?;
        let offset = catalog.positions.len() + catalog.member_defaults.len();
        let flag = Some(((offset + slot) as i32, catalog.definition_defaults[slot]));
        let count = self.variant_counts[slot];
        let saved = self.mapped.replace(true);
        let previous = self.variant.replace(0);
        let depth = self.selection_depth.replace(1);
        match selection {
            Selection::Descriptor {
                source,
                choice_local,
            } => {
                index::factory_flag(flag, source, l, c)?;
                if count > 1 {
                    c.push(W::LocalTee(choice_local));
                }
                c.push(W::If(BlockType::Result(ValType::I32)));
                emit(l, c)?;
                if count > 1 {
                    c.extend([
                        W::LocalGet(choice_local),
                        W::I32Const(1),
                        W::I32Sub,
                        W::I32Add,
                    ]);
                }
                c.push(W::Else);
            }
            Selection::Validate if count == 1 => {
                index::factory_flag(flag, B(Engine), l, c)?;
                c.push(W::If(EMPTY));
                emit(l, c)?;
                c.push(W::Else);
            }
            Selection::Validate => {
                // The outer block exits the whole selection. Each inner
                // block targets a list, followed by the unmapped fallback.
                c.extend(std::iter::repeat_n(W::Block(EMPTY), count + 2));
                index::factory_flag(flag, B(Engine), l, c)?;
                let count = count as u32;
                let labels = std::iter::once(count).chain(0..count).collect::<Vec<_>>();
                c.push(W::BrTable(labels.into(), count));
                for choice in 0..count {
                    c.push(W::End);
                    let remaining = count - choice;
                    // A suppressed failure skips the exit block as well.
                    self.selection_depth.set(remaining + 1);
                    self.variant.set(choice as usize);
                    emit(l, c)?;
                    c.push(W::Br(remaining));
                }
                c.push(W::End);
                self.selection_depth.set(1);
            }
        }
        self.mapped.set(false);
        emit(l, c)?;
        self.mapped.set(saved);
        self.variant.set(previous);
        self.selection_depth.set(depth);
        c.push(W::End);
        Ok(())
    }

    pub(super) fn descriptor_id<'a>(&self, a: &'a index::Rule) -> RuleId<'a> {
        RuleId {
            inherited: self.id(a),
            direct: a
                .implicit
                .as_deref()
                .map(|owner| (owner, self.id(&a.declared()))),
        }
    }

    fn violation_id<'a>(&self, a: &'a index::Rule) -> RuleId<'a> {
        // Executable validation always has a concrete receiver or constructor.
        if self.executable {
            RuleId {
                inherited: !self.id(a),
                direct: None,
            }
        } else {
            self.descriptor_id(a)
        }
    }

    pub(super) fn contains(&self, d: &str) -> bool {
        self.definitions.contains_key(d)
    }
    pub(super) fn has_application_validator(&self, descriptor: &str) -> bool {
        self.contains(descriptor) || self.replacements.contains_key(descriptor)
    }

    pub(super) fn complete(&self, a: &mut RuntimeAnnotation) {
        if let Some(def) = self.definitions.get(&a.descriptor) {
            for (name, value) in &def.defaults {
                if !a.elements.contains_key(name) {
                    a.elements.insert(name.clone(), value.clone());
                }
            }
        }
    }

    fn replacement(&self, a: &RuntimeAnnotation) -> Option<&(bool, Vec<String>)> {
        if !self.mapped.get() {
            return None;
        }
        self.replacements
            .get(&a.descriptor)?
            .get(self.variant.get())
    }

    fn validators(&self, a: &RuntimeAnnotation) -> Option<&[String]> {
        if let Some((_, values)) = self.replacement(a) {
            return Some(values);
        }
        self.definitions
            .get(&a.descriptor)
            .map(|d| d.validators.as_slice())
    }
    fn validator<R: Read + Seek>(
        &self,
        name: &str,
        a: &index::Rule,
        declared_type: &str,
        key: Option<PathName>,
        layers: &[container::Layer],
        suppressed: bool,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let annotation = l.classes.load(internal(&a.descriptor).unwrap())?;
        let class = l.classes.load(name)?;
        let Some(file) = l.classes.bean_file(name) else {
            throw(ERROR, l, c);
            return Ok(());
        };
        let validator = Builtin::by_name("jakarta/validation/ConstraintValidator").unwrap();
        let engine = l.builtin_instance(B(Engine));
        let cached =
            virtual_call_from(engine, B(Engine), "unjwCachedValidator", CACHE_VALIDATOR, l)?;
        let rule = self.violation_id(a);
        let declared = concat::word(declared_type, l);
        let cache_key = |c: &mut Code| {
            c.extend([
                W::LocalGet(0),
                W::I32Const(rule.inherited as i32),
                W::Call(declared),
                W::I32Const(class as i32),
            ])
        };
        cache_key(c);
        c.extend([
            W::RefNull(NULL_REF),
            W::Call(cached),
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::If(EMPTY),
        ]);
        if self.custom_factory {
            field(engine, 5, 0, c);
            c.extend([
                W::LocalTee(TEMP),
                W::RefIsNull,
                W::I32Eqz,
                W::If(EMPTY),
                W::LocalGet(TEMP),
                W::Call(l.class_mirror(class).1),
                W::Call(virtual_call(
                    instances::provider(),
                    "getInstance",
                    "(Ljava/lang/Class;)Ljakarta/validation/ConstraintValidator;",
                    l,
                )?),
                W::LocalSet(TEMP),
            ]);
            nonnull_with(TEMP, ERROR, l, c);
            c.push(W::Else);
        }
        // A custom factory may supply a validator with no public nullary constructor.
        if file
            .methods
            .iter()
            .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0)
        {
            let ty = l.allocate(class, name)?;
            let init = MethodRef {
                class: name.to_owned(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            };
            c.extend([
                W::Call(l.initialize(ty)),
                l.new_object(ty),
                W::LocalTee(TEMP),
                W::Call(
                    l.construct(class, &init, ty, ty)?
                        .expect("application validator constructor"),
                ),
            ]);
        } else {
            throw(ERROR, l, c);
        }
        if self.custom_factory {
            c.push(W::End);
        }
        c.push(W::Block(EMPTY));
        exceptions::open_catch(c);
        c.push(W::LocalGet(TEMP));
        if a.bound_offset.is_some() {
            // Resolve the proxy only on a validator cache miss. It must see
            // exactly the same XML attributes as getConstraintDescriptor().
            // The descriptor tables use unsigned IDs, even for executables.
            let lookup = if self.executable {
                "unjwExecutableDescriptor"
            } else {
                "unjwDescriptor"
            };
            let descriptor = l.builtin_instance(B(DescriptorImpl));
            c.push(W::I32Const(self.id(a) as i32));
            index::descriptor_context(B(Engine), l, c)?;
            c.extend([
                W::Call(static_call(
                    engine,
                    B(DescriptorImpl),
                    lookup,
                    metadata::LOOKUP,
                    l,
                )?),
                cast(descriptor),
                W::StructGet {
                    struct_type_index: descriptor,
                    field_index: 0,
                },
            ]);
        } else {
            let mut instances = std::mem::take(&mut l.annotation_instances);
            let result = instances.emit_instance(annotation, a, l, c);
            l.annotation_instances = instances;
            result?;
        }
        c.extend([W::Call(virtual_call(
            validator,
            "initialize",
            "(Ljava/lang/annotation/Annotation;)V",
            l,
        )?)]);
        close_callback(Some(name), l, c);
        cache_key(c);
        c.extend([
            W::LocalGet(TEMP),
            W::Call(cached),
            W::LocalSet(TEMP),
            W::End,
        ]);
        let (template, message) = if a.descriptor.starts_with(index::PREFIX) {
            rules::message(a, declared_type, &self.messages, false)
        } else if let Some(pair) = message(
            a,
            &self.messages,
            declared_type,
            l.classes.target_release(),
            false,
        ) {
            pair
        } else {
            throw(B(DefinitionException), l, c);
            return Ok(());
        };
        let context = l.builtin_instance(B(ValidatorContext));
        let default = a.template_operand(&template, l, c)?;
        c.push(W::Block(BlockType::Result(ValType::I32)));
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(TEMP),
            W::LocalGet(CURRENT),
            default.operand(),
            W::RefNull(NULL_REF),
            W::I32Const(0),
        ]);
        cascade::path(key, layers, false, l, c)?;
        field(l.builtin_instance(B(Engine)), 2, 0, c);
        c.extend([
            W::StructNew(context),
            W::LocalTee(CTX),
            W::Call(virtual_call(validator, "isValid", CHECK_VALUE, l)?),
        ]);
        close_callback(None, l, c);
        c.push(W::I32Eqz);
        if suppressed {
            c.push(W::BrIf(self.selection_depth.get()));
            return Ok(());
        }
        c.push(W::If(EMPTY));
        field(context, 2, CTX, c);
        c.push(W::If(EMPTY));
        field(context, 1, CTX, c);
        c.extend([W::RefIsNull, W::If(EMPTY)]);
        throw(ERROR, l, c);
        c.extend([W::End, W::Else]);
        index::failure(
            self.violation_id(a),
            key,
            layers,
            default,
            &message,
            self.custom_interpolator,
            l,
            c,
        )?;
        c.push(W::End);
        field(context, 1, CTX, c);
        c.extend([
            W::LocalTee(ITER),
            W::RefIsNull,
            W::I32Eqz,
            W::If(EMPTY),
            W::Loop(EMPTY),
        ]);
        let entry = l.builtin_instance(B(CustomMessage));
        field(entry, 0, ITER, c);
        c.push(W::LocalSet(TEMPLATE));
        // Keep the original template for getMessageTemplate. A validator
        // can construct a new template on each invocation.
        messages::callback::choose(
            self.custom_interpolator,
            self.violation_id(a),
            W::LocalGet(TEMPLATE),
            l,
            c,
            |l, c| {
                c.extend([W::LocalGet(0), W::LocalGet(TEMPLATE)]);
                rule.emit(l, c, |_, c| c.push(W::LocalGet(2)))?;
                c.push(W::Call(virtual_call_from(
                    engine,
                    B(Engine),
                    "unjwViolationInterpolate",
                    messages::VIOLATION_TEMPLATE,
                    l,
                )?));
                Ok(())
            },
        )?;
        c.push(W::LocalSet(TEMP));
        index::owners(c);
        field(entry, 2, ITER, c);
        index::record(
            self.violation_id(a),
            W::LocalGet(TEMPLATE),
            W::LocalGet(TEMP),
            l,
            c,
        )?;
        field(entry, 1, ITER, c);
        c.extend([
            W::LocalTee(ITER),
            W::RefIsNull,
            W::I32Eqz,
            W::BrIf(0),
            W::End,
            W::End,
            W::End,
        ]);
        Ok(())
    }
}

// Preserve the callback exception as the cause. Errors and declaration
// exceptions propagate unchanged. Only a successful initialize populates the cache.
fn close_callback<R: Read + Seek>(initializing: Option<&str>, l: &mut Linker<R>, c: &mut Code) {
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.push(W::LocalTee(TEMP));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(runtime, c);
    c.extend([W::I32Eqz, W::LocalGet(TEMP)]);
    let declaration = l.classes.load_builtin(B(DeclarationException));
    l.type_test(declaration, c);
    c.extend([
        W::I32Or,
        W::If(EMPTY),
        W::LocalGet(TEMP),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    let detail = if let Some(name) = initializing {
        format!("HV000032: Unable to initialize {}.", name.replace('/', "."))
    } else {
        "HV000028: Unexpected exception during isValid call.".to_owned()
    };
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(TEMP),
        W::Call(concat::word(&detail, l)),
        true,
    ));
    c.extend([W::Throw(exceptions::TAG), W::End]);
}

// Resolve the most specific compatible validator using the declared property
// type. The compiler-generated erased bridge must not count as a second match.
#[derive(Clone, Copy)]
enum Selected<'a> {
    Builtin(&'a str),
    Application(&'a str),
}

fn select<'a, R: Read + Seek>(
    standard: Option<&RuntimeAnnotation>,
    names: &'a [String],
    ty: &'a str,
    additional_bounds: &'a [String],
    cross: bool,
    l: &mut Linker<R>,
) -> Result<Option<Selected<'a>>> {
    let actual = if let Some(p) = Primitive::of(ty.as_bytes()[0]) {
        l.classes.load_builtin(Builtin::Wrapper(p))
    } else {
        l.classes.load(internal(ty).unwrap_or(ty))?
    };
    let mut extra = Vec::with_capacity(additional_bounds.len());
    for bound in additional_bounds {
        extra.push((
            l.classes.load(internal(bound).unwrap_or(bound))?,
            bound.as_str(),
        ));
    }
    let mut candidates = Vec::new();
    if !cross && let Some(a) = standard {
        for (class, bound) in std::iter::once((actual, ty)).chain(extra.iter().copied()) {
            for target in rules::default_targets(a, class, l)? {
                // Several interfaces may match the same built-in validator.
                if !candidates.iter().any(|(id, _)| *id == target) {
                    candidates.push((target, Selected::Builtin(bound)));
                }
            }
        }
    }
    let accepts = |expected, l: &Linker<R>| {
        l.classes.is_assignable(actual, expected)
            || extra
                .iter()
                .any(|&(class, _)| l.classes.is_assignable(class, expected))
    };
    for name in names {
        let Some(file) = l.classes.bean_file(name) else {
            continue;
        };
        let (element, parameters) = targets(&file)?;
        if !(if cross { parameters } else { element }) {
            continue;
        }
        if let Some(signature) = generics::resolve(name, l)
            && signature.annotation.is_some()
        {
            if let Some(d) = signature.value {
                let expected = l.classes.load(internal(&d).unwrap_or(&d))?;
                if accepts(expected, l) {
                    candidates.push((expected, Selected::Application(name)));
                }
            }
            // An overload of isValid is not another validator. The erased
            // interface call below dispatches to the inherited implementation.
            continue;
        }
        for m in &file.methods {
            if m.name != "isValid"
                || m.access & (STATIC | SYNTHETIC) != 0
                || !m
                    .descriptor
                    .ends_with("Ljakarta/validation/ConstraintValidatorContext;)Z")
            {
                continue;
            }
            let Some(sig) = signatures::method(&m.descriptor) else {
                continue;
            };
            let [first, _] = sig.formals.as_slice() else {
                continue;
            };
            let d = container::descriptor(first);
            let expected = l.classes.load(internal(&d).unwrap_or(&d))?;
            if accepts(expected, l) {
                candidates.push((expected, Selected::Application(name)));
            }
        }
    }
    let mut matches = candidates.iter().filter(|(candidate, _)| {
        candidates
            .iter()
            .all(|(other, _)| l.classes.is_assignable(*candidate, *other))
    });
    Ok(match (matches.next(), matches.next()) {
        (Some((_, name)), None) => Some(*name),
        _ => None,
    })
}

pub(super) fn add<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) {
    let ctx = l.builtin_instance(B(ValidatorContext));
    field(class, 2, 0, c);
    c.push(W::If(EMPTY));
    throw(Builtin::IllegalStateException, l, c);
    c.extend([
        W::End,
        W::LocalGet(0),
        cast(class),
        W::I32Const(1),
        W::StructSet {
            struct_type_index: class,
            field_index: 2,
        },
    ]);
    field(class, 0, 0, c);
    c.extend([W::LocalTee(1), cast(ctx)]);
    field(class, 1, 0, c);
    field(ctx, 1, 1, c);
    field(class, 3, 0, c);
    c.extend([
        W::StructNew(l.builtin_instance(B(CustomMessage))),
        W::StructSet {
            struct_type_index: ctx,
            field_index: 1,
        },
        W::LocalGet(1),
    ]);
}

pub(super) fn message(
    a: &index::Rule,
    bundle: &messages::Messages,
    ty: &str,
    release: u16,
    delegated: bool,
) -> Option<(String, messages::Text)> {
    let A::String(units) = a.elements.get("message")? else {
        return None;
    };
    let template = String::from_utf16_lossy(units);
    let attributes: Vec<_> = parameters(a, release).collect();
    let message = bundle.resolve(&template, |message| {
        messages::Template::compile(
            &message,
            &attributes,
            ty,
            a,
            a.bound_offset.map(|offset| (offset, delegated)),
        )
    });
    Some((template, message))
}

pub(super) fn parameters(
    a: &index::Rule,
    release: u16,
) -> impl Iterator<Item = (&str, String)> + '_ {
    a.elements.iter().filter_map(move |(name, value)| {
        if name == "message" {
            return None;
        }
        // Class and annotation values are rendered on the resolved
        // mirror. A placeholder only supplies the name for template binding.
        if a.custom_offsets
            .as_ref()
            .is_some_and(|slots| slots.contains_key(name))
            && (matches!(value, A::Class(_) | A::Annotation(_))
                || matches!(value,A::Array(v) if matches!(v.first(),Some(A::Class(_) | A::Annotation(_)))))
        {
            return Some((name.as_str(), String::new()));
        }
        Some((name.as_str(), attribute_text(value, release)?))
    })
}

// Array-valued parameters use the Java array display convention. Keep
// component formatting identical to scalar attributes, including -0.0.
fn attribute_text(value: &A, release: u16) -> Option<String> {
    Some(match value {
        A::String(s) => String::from_utf16_lossy(s),
        A::Narrow(b'C', n) => String::from_utf16_lossy(&[*n as u16]),
        A::Narrow(_, n) | A::Integer(n) => n.to_string(),
        A::Float(bits) => crate::wasm::archive_runtime::floating_text_for_release(
            i64::from(*bits),
            false,
            release,
        ),
        A::Double(bits) => {
            crate::wasm::archive_runtime::floating_text_for_release(*bits as i64, true, release)
        }
        A::Long(n) => n.to_string(),
        A::Boolean(b) => b.to_string(),
        A::Enum { name, .. } => name.clone(),
        A::Array(items) => {
            let mut text = String::from("[");
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    text.push_str(", ");
                }
                text.push_str(&attribute_text(item, release)?);
            }
            text.push(']');
            text
        }
        _ => return None,
    })
}

// A validator without @SupportedValidationTarget validates annotated elements.
fn targets(file: &ClassFile) -> Result<(bool, bool)> {
    const TARGET: &str = "Ljakarta/validation/constraintvalidation/SupportedValidationTarget;";
    for annotation in file.runtime_annotations(|d| d == TARGET)? {
        if let Some(A::Array(values)) = annotation.elements.get("value") {
            let has = |target: &str| {
                values
                    .iter()
                    .any(|v| matches!(v, A::Enum {name, ..} if name == target))
            };
            return Ok((has("ANNOTATED_ELEMENT"), has("PARAMETERS")));
        }
    }
    Ok((true, false))
}

pub(super) enum ValidationTarget {
    Invalid,
    Result,
    Parameters,
    ByDefinition {
        slot: (i32, bool),
        choices: Vec<Option<bool>>,
    },
}

impl Registry {
    pub(super) fn validation_target<R: Read + Seek>(
        &self,
        rule: &RuntimeAnnotation,
        arity: usize,
        has_result: bool,
        l: &mut Linker<R>,
    ) -> Result<ValidationTarget> {
        let explicit = match rule.elements.get("validationAppliesTo") {
            Some(A::Enum { name, .. }) if name == "PARAMETERS" => Some(true),
            Some(A::Enum { name, .. }) if name == "RETURN_VALUE" => Some(false),
            _ => None,
        };
        let mut resolve = |validators: &[String], builtin: bool| -> Result<Option<bool>> {
            let mut element = builtin || validators.is_empty();
            let mut parameters = false;
            for validator in validators {
                if let Some(file) = l.classes.bean_file(validator) {
                    let (e, p) = targets(&file)?;
                    element |= e;
                    parameters |= p;
                }
            }
            let cross = match explicit {
                Some(value) => value,
                None if element && parameters && arity > 0 && has_result => return Ok(None),
                None => parameters && (!element || !has_result),
            };
            let valid = if cross {
                parameters && arity > 0
            } else {
                element && has_result
            };
            Ok(valid.then_some(cross))
        };
        let original = if let Some(definition) = self.definitions.get(&rule.descriptor) {
            resolve(&definition.validators, false)?
        } else {
            Some(false)
        };
        if let Some(lists) = self.replacements.get(&rule.descriptor) {
            let mut choices = vec![original];
            for (builtin, validators) in lists {
                choices.push(resolve(validators, *builtin)?);
            }
            if choices.iter().any(|choice| *choice != original) {
                let position = self.direct_slots[&rule.descriptor];
                let catalog = index::mappings::catalog(l)?;
                let offset = catalog.positions.len() + catalog.member_defaults.len();
                let slot = (
                    (offset + position) as i32,
                    catalog.definition_defaults[position],
                );
                return Ok(ValidationTarget::ByDefinition { slot, choices });
            }
        }
        Ok(match original {
            Some(true) => ValidationTarget::Parameters,
            Some(false) => ValidationTarget::Result,
            None => ValidationTarget::Invalid,
        })
    }
}
