//! Each violation stores one declaration index. Annotation proxies and the
//! immutable metadata collections are linked only when a descriptor is queried.
use super::*;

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
        let catalog = &mut self.catalog;
        for id in 0..catalog.rules.len() {
            if self.overridden.contains_key(&catalog.rules[id].descriptor) {
                catalog
                    .mapped_ids
                    .insert(id as u32, catalog.rules.len() as u32);
                catalog.rules.push(catalog.rules[id].clone());
                catalog.types.push(catalog.types[id].clone());
            }
        }
    }
    fn lookup(&self, a: &index::Rule) -> Option<u32> {
        self.catalog
            .by_type
            .get(&a.descriptor)?
            .iter()
            .copied()
            .find(|&i| self.catalog.rules[i as usize] == *a)
    }
    pub(in crate::wasm::bytecode::bean_validation) fn id(&self, a: &index::Rule) -> u32 {
        let id = self.lookup(a).expect("registered constraint");
        if self.mapped.get() {
            self.catalog.mapped_ids.get(&id).copied().unwrap_or(id)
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
    let mapped_start = registry.catalog.rules.len() - registry.catalog.mapped_ids.len();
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
        let integers: &[(&str, u32)] = if let (Some(offset), Some(A::Long(value))) =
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
        let result = instances.emit_with_integers(ty, a, integers, l, c);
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
                        c.extend([
                            W::LocalGet(CONTEXT),
                            W::RefIsNull,
                            W::If(BlockType::Result(ValType::I32)),
                            W::I32Const(default),
                            W::Else,
                            W::I32Const(mapped as i32),
                            W::I32Const(plain as i32),
                            W::LocalGet(CONTEXT),
                            cast(array),
                            W::I32Const(0),
                            W::ArrayGet(array),
                            cast(bytes),
                            W::I32Const(position as i32),
                            W::ArrayGetU(bytes),
                            W::Select,
                            W::End,
                        ]);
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
    }
    Ok(locals)
}
