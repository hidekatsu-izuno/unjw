//! Each violation stores one declaration index. Annotation proxies and the
//! immutable metadata collections are linked only when a descriptor is queried.
use super::*;
use anyhow::Context;

use crate::wasm::bytecode::Value;
const CONTEXT: u32 = 1;
const ANN: u32 = 2;
const GROUPS: u32 = 3;
const PAYLOADS: u32 = 4;
const VALIDATORS: u32 = 5;
const ATTRS: u32 = 6;
const CHILDREN: u32 = 7;
const CACHE: u32 = 8;
const ITEM: u32 = 9;
const MIN: u32 = 10;
const MAX: u32 = 11;
const LONG: u32 = 12;
pub(in crate::wasm::bytecode::bean_validation) const LOOKUP: &str =
    "(ILjava/lang/Object;)Ljakarta/validation/metadata/ConstraintDescriptor;";

#[derive(Default)]
pub(super) struct Catalog {
    rules: Vec<index::Rule>,
    types: Vec<Vec<String>>,
    by_type: BTreeMap<String, Vec<u32>>,
    mapped_ids: BTreeMap<u32, u32>,
    mapped_choices: Vec<usize>,
    patterns: BTreeMap<u32, i32>,
}

impl Registry {
    pub(in crate::wasm::bytecode::bean_validation) fn annotations(
        &self,
    ) -> impl Iterator<Item = (&index::Rule, &Vec<String>)> {
        self.catalog.rules.iter().zip(&self.catalog.types)
    }
    pub(in crate::wasm::bytecode::bean_validation) fn register_member(
        &mut self,
        ty: &str,
        rules: &[index::Rule],
        targets: &[container::TargetRules],
    ) {
        for rule in rules {
            self.register(rule, ty);
        }
        for target in targets {
            for rule in &target.constraints {
                self.register(rule, &target.ty);
            }
        }
    }
    pub(in crate::wasm::bytecode::bean_validation) fn register(
        &mut self,
        a: &index::Rule,
        ty: &str,
    ) {
        if !self.contains(&a.descriptor) && !a.descriptor.starts_with(index::PREFIX) {
            return;
        }
        if let Some(id) = self.lookup(a) {
            let types = &mut self.catalog.types[id as usize];
            if !types.iter().any(|t| t == ty) {
                types.push(ty.to_owned());
            }
            return;
        }
        if a.implicit.is_some() {
            self.register(&a.declared(), ty);
        }
        self.catalog.types.push(vec![ty.to_owned()]);
        let id = self.catalog.rules.len() as u32;
        if a.bound_offset.is_some()
            && matches!(
                a.descriptor.strip_prefix(index::PREFIX),
                Some("Pattern;" | "Email;")
            )
        {
            let next = self.catalog.patterns.len() as i32;
            self.catalog.patterns.insert(id, next);
        }
        self.catalog.rules.push(a.clone());
        self.catalog
            .by_type
            .entry(a.descriptor.clone())
            .or_default()
            .push(id);
        if let Some(def) = self.definitions.get(&a.descriptor)
            && let Some(children) = def.composition.children(self, a)
        {
            for child in children {
                self.register(&child, ty);
            }
        }
    }
    // The original IDs also identify validator instances and interpolator
    // contexts. Append only descriptors whose validator lists can differ.
    pub(in crate::wasm::bytecode::bean_validation) fn finish_catalog(&mut self) {
        if !self.has_overrides() {
            return;
        }
        for id in 0..self.catalog.rules.len() {
            if let Some(slot) = self.definition_slot(&self.catalog.rules[id]) {
                let catalog = &mut self.catalog;
                catalog
                    .mapped_ids
                    .insert(id as u32, catalog.rules.len() as u32);
                for choice in 0..self.variant_counts[slot] {
                    catalog.mapped_choices.push(choice);
                    catalog.rules.push(catalog.rules[id].clone());
                    catalog.types.push(catalog.types[id].clone());
                }
            }
        }
    }
    pub(in crate::wasm::bytecode::bean_validation) fn pattern_slot(
        &self,
        a: &index::Rule,
    ) -> Option<(i32, i32)> {
        let id = self.lookup(a)?;
        Some((
            *self.catalog.patterns.get(&id)?,
            self.catalog.patterns.len() as i32,
        ))
    }
    fn lookup(&self, a: &index::Rule) -> Option<u32> {
        self.catalog
            .by_type
            .get(&a.descriptor)?
            .iter()
            .copied()
            .find(|&i| {
                // The validator's declared type is not part of
                // the annotation identity. Reuse the registered descriptor.
                let rule = &self.catalog.rules[i as usize];
                rule.bound_offset == a.bound_offset
                    && rule.custom_offsets == a.custom_offsets
                    && rule.flag_offset == a.flag_offset
                    && rule.implicit == a.implicit
                    && rule.annotation == a.annotation
            })
    }
    pub(in crate::wasm::bytecode::bean_validation) fn id(&self, a: &index::Rule) -> u32 {
        let id = self.lookup(a).expect("registered constraint");
        if self.mapped.get() {
            if let Some(&base) = self.catalog.mapped_ids.get(&id) {
                let slot = self.definition_slot(a).expect("mapped definition");
                let variant = self.variant.get();
                if variant < self.variant_counts[slot] {
                    return base + variant as u32;
                }
                return base;
            }
            id
        } else {
            id
        }
    }
}

pub(in crate::wasm::bytecode::bean_validation) fn collection<R: Read + Seek>(
    class: Builtin,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (ty, init) = collections::constructor(0, class, "()V", l)?;
    c.extend([W::StructNewDefault(ty), W::LocalTee(slot), W::Call(init)]);
    Ok(())
}

fn frozen<R: Read + Seek>(slot: u32, kind: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        W::LocalGet(slot),
        W::Call(static_call(
            0,
            J(C::Collections),
            &format!("unmodifiable{kind}"),
            &format!("(Ljava/util/{kind};)Ljava/util/{kind};"),
            l,
        )?),
    ]);
    Ok(())
}

fn class_set<R: Read + Seek>(
    a: &index::Rule,
    name: &str,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let mut names = Vec::new();
    if slot == GROUPS {
        names = index::group_names(a);
    } else if let Some(A::Array(items)) = a.elements.get(name) {
        for item in items {
            if let A::Class(d) = item
                && let Some(name) = internal(d)
            {
                names.push(name);
            }
        }
    }
    for name in names {
        let ty = l.classes.load(name)?;
        c.extend([
            W::LocalGet(slot),
            W::Call(l.class_mirror(ty).1),
            W::Call(virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?),
            W::Drop,
        ]);
    }
    Ok(())
}

pub(in crate::wasm::bytecode::bean_validation) fn emit<R: Read + Seek>(
    class: u32,
    executable: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    l.builtin_instance(B(DescriptorImpl));
    let (registry, name) = if executable {
        (
            index::info::executable::plan(l)?.0,
            "unjwExecutableDescriptor",
        )
    } else {
        (index::plan(l)?.0, "unjwDescriptor")
    };
    let lookup = static_call(class, B(DescriptorImpl), name, LOOKUP, l)?;
    let put = virtual_call(
        J(C::Map),
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    let wrap = Builtin::by_name("jakarta/validation/metadata/ValidateUnwrappedValue").unwrap();
    let mapped_start = registry.catalog.rules.len() - registry.catalog.mapped_choices.len();
    // Only descriptors with multiple independently chosen definitions need
    // local storage. The two catalogs have separate ID spaces.
    let mixed = |a: &index::Rule| {
        a.bound_offset.is_some()
            || registry
                .overridden
                .get(&a.descriptor)
                .is_some_and(|slots| slots.len() > 1)
    };
    let count = registry.catalog.rules.iter().filter(|a| mixed(a)).count();
    let mut next = 0;
    let mut uses_choice = false;
    let mut extra_locals = Vec::new();
    let mut slots = [
        vec![MIN, MAX],
        vec![LONG],
        vec![ITEM, GROUPS],
        vec![],
        vec![],
    ];
    let cache_slot = if executable { 2 } else { 1 };
    let arrays = if count > 0 {
        Some((
            l.classes.load("[Ljava/lang/Object;")?,
            l.classes.load("[B")?,
        ))
    } else {
        None
    };
    for (id, a) in registry.catalog.rules.iter().enumerate() {
        registry.mapped.set(id >= mapped_start);
        registry.variant.set(if id >= mapped_start {
            registry.catalog.mapped_choices[id - mapped_start]
        } else {
            0
        });
        let cache = l.global(Value::Ref(class));
        c.extend([
            W::LocalGet(0),
            W::I32Const(id as i32),
            W::I32Eq,
            W::If(EMPTY),
        ]);
        let local = arrays.filter(|_| mixed(a));
        if let Some((array, _)) = local {
            c.extend([
                W::LocalGet(CONTEXT),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::GlobalGet(cache),
                W::Else,
                W::LocalGet(CONTEXT),
                cast(array),
                W::I32Const(cache_slot),
                W::ArrayGet(array),
                W::LocalTee(CACHE),
                W::RefIsNull,
                W::If(EMPTY),
                W::LocalGet(CONTEXT),
                cast(array),
                W::I32Const(cache_slot),
                W::I32Const(count as i32),
                W::ArrayNewDefault(array),
                W::LocalTee(CACHE),
                W::ArraySet(array),
                W::End,
                W::LocalGet(CACHE),
                cast(array),
                W::I32Const(next),
                W::ArrayGet(array),
                W::End,
                W::LocalTee(ITEM),
            ]);
        } else {
            c.push(W::GlobalGet(cache));
        }
        c.extend([W::RefIsNull, W::If(EMPTY)]);
        let name = internal(&a.descriptor).unwrap();
        let ty = l.classes.load(name)?;
        let mut custom_values = Vec::new();
        let values: &[(&str, u32)] = if let Some(fields) = &a.custom_offsets {
            // Reuse scratch locals of the same Wasm type across descriptors.
            let mut used = [0usize; 5];
            for (key, field) in fields.iter() {
                let offset = field.offset;
                let (kind, ty) = match &a.elements[key] {
                    A::Annotation(a) => {
                        xml_annotation::Literal::new(a).emit(
                            Some(offset),
                            |_, c| {
                                c.push(W::LocalGet(CONTEXT));
                                Ok(())
                            },
                            l,
                            c,
                        )?;
                        (2, PAYLOAD)
                    }
                    A::Integer(n) | A::Narrow(_, n) => {
                        c.push(W::LocalGet(CONTEXT));
                        index::integer_value(offset, *n, l, c)?;
                        (0, ValType::I32)
                    }
                    A::Boolean(b) => {
                        c.push(W::LocalGet(CONTEXT));
                        index::integer_value(offset, i32::from(*b), l, c)?;
                        (0, ValType::I32)
                    }
                    A::Float(bits) => {
                        c.push(W::LocalGet(CONTEXT));
                        index::integer_value(offset, *bits as i32, l, c)?;
                        c.push(W::F32ReinterpretI32);
                        (3, ValType::F32)
                    }
                    A::Double(bits) => {
                        index::long_value(offset, *bits as i64, l, c, |_, c| {
                            c.push(W::LocalGet(CONTEXT));
                            Ok(())
                        })?;
                        c.push(W::F64ReinterpretI64);
                        (4, ValType::F64)
                    }
                    A::Long(n) => {
                        index::long_value(offset, *n, l, c, |_, c| {
                            c.push(W::LocalGet(CONTEXT));
                            Ok(())
                        })?;
                        (1, ValType::I64)
                    }
                    A::Array(items) => {
                        xml_array::Array::new(
                            field.array.as_deref().context("missing XML array type")?,
                            items,
                        )
                        .context("invalid XML array default")?
                        .emit(
                            Some(offset),
                            |_, c| {
                                c.push(W::LocalGet(CONTEXT));
                                Ok(())
                            },
                            l,
                            c,
                        )?;
                        (2, PAYLOAD)
                    }
                    A::Class(desc) => {
                        c.push(W::LocalGet(CONTEXT));
                        index::text_value(offset, &xml_array::binary_name(desc), l, c)?;
                        xml_array::resolve_class(l, c);
                        (2, PAYLOAD)
                    }
                    A::Enum { descriptor, name } => {
                        let class = l
                            .classes
                            .load(internal(descriptor).context("invalid enum type")?)?;
                        c.push(W::Call(l.class_mirror(class).1));
                        c.push(W::LocalGet(CONTEXT));
                        index::text_value(offset, name, l, c)?;
                        c.push(W::Call(static_call(
                            0,
                            Builtin::Enum,
                            "valueOf",
                            "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
                            l,
                        )?));
                        (2, PAYLOAD)
                    }
                    A::String(s) => {
                        c.push(W::LocalGet(CONTEXT));
                        index::text_value(offset, &String::from_utf16_lossy(s), l, c)?;
                        (2, PAYLOAD)
                    }
                };
                if used[kind] == slots[kind].len() {
                    slots[kind].push(LONG + 1 + extra_locals.len() as u32);
                    extra_locals.push(ty);
                }
                let slot = slots[kind][used[kind]];
                used[kind] += 1;
                c.push(W::LocalSet(slot));
                custom_values.push((key.as_str(), slot));
            }
            &custom_values
        } else if let Some(offset) = a.bound_offset.filter(|_| {
            matches!(
                a.descriptor.as_str(),
                "Ljakarta/validation/constraints/Pattern;"
                    | "Ljakarta/validation/constraints/Email;"
            )
        }) {
            let regexp = match a.elements.get("regexp") {
                Some(A::String(value)) => String::from_utf16_lossy(value),
                _ => ".*".to_owned(),
            };
            c.push(W::LocalGet(CONTEXT));
            index::text_value(offset, &regexp, l, c)?;
            c.push(W::LocalSet(ITEM));
            rules::flag_array(
                offset,
                rules::flag_names(a),
                |_, c| {
                    c.push(W::LocalGet(CONTEXT));
                    Ok(())
                },
                l,
                c,
            )?;
            c.push(W::LocalSet(GROUPS));
            &[("regexp", ITEM), ("flags", GROUPS)]
        } else if let (Some(offset), Some(A::String(value))) =
            (a.bound_offset, a.elements.get("value"))
        {
            c.push(W::LocalGet(CONTEXT));
            index::text_value(offset, &String::from_utf16_lossy(value), l, c)?;
            c.push(W::LocalSet(ITEM));
            c.push(W::LocalGet(CONTEXT));
            let default = !matches!(a.elements.get("inclusive"), Some(A::Boolean(false)));
            index::inclusive_value(offset, default, l, c)?;
            c.push(W::LocalSet(MIN));
            &[("value", ITEM), ("inclusive", MIN)]
        } else if let (Some(offset), Some(A::Long(value))) =
            (a.bound_offset, a.elements.get("value"))
        {
            index::long_value(offset, *value, l, c, |_, c| {
                c.push(W::LocalGet(CONTEXT));
                Ok(())
            })?;
            c.push(W::LocalSet(LONG));
            &[("value", LONG)]
        } else if let Some(offset) = a.bound_offset {
            let digits = a.descriptor == "Ljakarta/validation/constraints/Digits;";
            let attrs = if digits {
                [("integer", MIN, 0, 0), ("fraction", MAX, 4, 0)]
            } else {
                [("min", MIN, 0, 0), ("max", MAX, 4, i32::MAX)]
            };
            for (key, slot, delta, default) in attrs {
                let default = match a.elements.get(key) {
                    Some(A::Integer(n)) => *n,
                    _ => default,
                };
                c.push(W::LocalGet(CONTEXT));
                index::integer_value(offset + delta, default, l, c)?;
                c.push(W::LocalSet(slot));
            }
            if digits {
                &[("integer", MIN), ("fraction", MAX)]
            } else {
                &[("min", MIN), ("max", MAX)]
            }
        } else {
            &[]
        };
        let mut instances = std::mem::take(&mut l.annotation_instances);
        let result = instances.emit_with_values(ty, a, values, l, c);
        l.annotation_instances = instances;
        result?;
        c.push(W::LocalSet(ANN));
        for slot in [GROUPS, PAYLOADS, CHILDREN] {
            collection(J(C::LinkedHashSet), slot, l, c)?;
        }
        collection(J(C::ArrayList), VALIDATORS, l, c)?;
        collection(J(C::LinkedHashMap), ATTRS, l, c)?;
        class_set(a, "groups", GROUPS, l, c)?;
        class_set(a, "payload", PAYLOADS, l, c)?;
        let def = registry.definitions.get(&a.descriptor);
        for validator in registry.validators(a).unwrap_or_default() {
            let class = l.classes.load(validator)?;
            c.extend([
                W::LocalGet(VALIDATORS),
                W::Call(l.class_mirror(class).1),
                W::Call(virtual_call(J(C::List), "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        }
        let attrs: Vec<_> = if let Some(def) = def {
            if let Some(children) = def.composition.children(&registry, a) {
                for child in children {
                    c.push(W::LocalGet(CHILDREN));
                    let default = registry.id(&child) as i32;
                    if let Some((array, bytes)) = local
                        && let Some(slot) = registry.definition_slot(&child)
                    {
                        let catalog = index::mappings::catalog(l)?;
                        let position =
                            catalog.positions.len() + catalog.member_defaults.len() + slot;
                        let plain = registry.lookup(&child).expect("registered child");
                        let mapped = registry.catalog.mapped_ids[&plain];
                        // With mixed defaults, ignored XML has an explicit
                        // empty mask. Null therefore means deployment settings.
                        let default = if catalog.definition_defaults.contains(&false) {
                            if catalog.definition_defaults[slot] {
                                mapped as i32
                            } else {
                                plain as i32
                            }
                        } else {
                            default
                        };
                        c.extend([
                            W::LocalGet(CONTEXT),
                            W::RefIsNull,
                            W::If(BlockType::Result(ValType::I32)),
                            W::I32Const(default),
                            W::Else,
                        ]);
                        let multiple = registry.variant_counts[slot] > 1;
                        if multiple {
                            c.push(W::I32Const(mapped as i32 - 1));
                        } else {
                            c.extend([W::I32Const(mapped as i32), W::I32Const(plain as i32)]);
                        }
                        c.extend([
                            W::LocalGet(CONTEXT),
                            cast(array),
                            W::I32Const(0),
                            W::ArrayGet(array),
                            cast(bytes),
                            W::I32Const(position as i32),
                            W::ArrayGetU(bytes),
                        ]);
                        if multiple {
                            // Numeric annotation arguments have already been
                            // copied into the proxy, so MIN is free here.
                            uses_choice = true;
                            c.extend([
                                W::LocalTee(MIN),
                                W::I32Add,
                                W::I32Const(plain as i32),
                                W::LocalGet(MIN),
                            ]);
                        }
                        c.extend([W::Select, W::End]);
                    } else {
                        c.push(W::I32Const(default));
                    }
                    c.extend([
                        W::LocalGet(CONTEXT),
                        W::Call(lookup),
                        W::Call(virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?),
                        W::Drop,
                    ]);
                }
            }
            def.attributes
                .iter()
                .map(|(n, d)| (n.as_str(), d.as_str()))
                .collect()
        } else if let Some(Builtin::Annotation(annotation::Class::Jakarta(kind))) =
            l.classes.builtin(ty)
        {
            kind.signatures().collect()
        } else {
            Vec::new()
        };
        for (attr, desc) in attrs {
            if !desc.starts_with("()") || attr.starts_with('<') {
                continue;
            }
            let method = MethodRef {
                class: name.into(),
                name: attr.into(),
                descriptor: desc.into(),
            };
            c.extend([
                W::LocalGet(ATTRS),
                W::Call(concat::word(attr, l)),
                W::LocalGet(ANN),
                W::Call(l.virtual_call(ty, &method, true)?.0),
            ]);
            if let Some(p) = Primitive::of(desc.as_bytes()[2]) {
                c.push(W::Call(static_call(
                    0,
                    Builtin::Wrapper(p),
                    "valueOf",
                    &p.factory_descriptor(),
                    l,
                )?));
            }
            c.extend([W::Call(put), W::Drop]);
        }
        c.extend([
            W::LocalGet(ANN),
            W::LocalGet(ATTRS),
            W::Call(concat::word("message", l)),
            W::Call(virtual_call(
                J(C::Map),
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
        ]);
        frozen(GROUPS, "Set", l, c)?;
        frozen(PAYLOADS, "Set", l, c)?;
        frozen(VALIDATORS, "List", l, c)?;
        frozen(ATTRS, "Map", l, c)?;
        frozen(CHILDREN, "Set", l, c)?;
        let mut policy = "DEFAULT";
        if let Some(A::Array(values)) = a.elements.get("payload") {
            for value in values {
                if let A::Class(d) = value {
                    match d.as_str() {
                        "Ljakarta/validation/valueextraction/Unwrapping$Unwrap;" => {
                            policy = "UNWRAP"
                        }
                        "Ljakarta/validation/valueextraction/Unwrapping$Skip;" => policy = "SKIP",
                        _ => {}
                    }
                }
            }
        }
        let slot = l.object_constant(wrap, policy);
        c.extend([
            W::Call(l.initialize(slot.owner)),
            W::GlobalGet(slot.index),
            W::I32Const(i32::from(def.is_some_and(|d| d.composition.single))),
            W::StructNew(class),
        ]);
        if let Some((array, _)) = local {
            c.extend([
                W::LocalSet(ITEM),
                W::LocalGet(CONTEXT),
                W::RefIsNull,
                W::If(EMPTY),
                W::LocalGet(ITEM),
                cast(class),
                W::GlobalSet(cache),
                W::Else,
                W::LocalGet(CACHE),
                cast(array),
                W::I32Const(next),
                W::LocalGet(ITEM),
                W::ArraySet(array),
                W::End,
                W::End,
                W::LocalGet(ITEM),
            ]);
            next += 1;
        } else {
            c.extend([W::GlobalSet(cache), W::End, W::GlobalGet(cache)]);
        }
        c.extend([W::Return, W::End]);
    }
    throw(ERROR, l, c);
    let mut locals = vec![PAYLOAD; if count == 0 { 6 } else { 8 }];
    if registry
        .catalog
        .rules
        .iter()
        .any(|a| a.bound_offset.is_some())
    {
        locals.extend([ValType::I32, ValType::I32, ValType::I64]);
        locals.extend(extra_locals);
    } else if uses_choice {
        locals.push(ValType::I32);
    }
    Ok(locals)
}
