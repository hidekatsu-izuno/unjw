//! Use javac's forwarding target to distinguish specializations from unrelated
//! overloads. Never run bridge code or infer a target from the method name alone.
use super::*;
use crate::java::classfile::{ClassFile, Method, PRIVATE};

pub(super) struct Bridge {
    owner: String,
    name: String,
    access: u16,
    inherited: bool,
    erased: Vec<String>,
    actual: Vec<String>,
    result: String,
    getter: Option<String>,
}

impl Bridge {
    pub(super) fn changes_parameters(&self) -> bool {
        self.erased != self.actual
    }

    pub(super) fn read<R: Read + Seek>(
        file: &std::rc::Rc<ClassFile>,
        method: &Method,
        l: &mut Linker<R>,
    ) -> Option<Self> {
        let (declaration, index) = file.resolve_bridge(method, |name| {
            if name == file.name {
                Some(file.clone())
            } else {
                l.classes.bean_file(name)
            }
        })?;
        let concrete = &declaration.methods[index];
        if method.descriptor == concrete.descriptor {
            return None;
        }
        let source = signatures::method(&method.descriptor)?;
        let target = signatures::method(&concrete.descriptor)?;
        if source.formals.len() != target.formals.len() {
            return None;
        }
        let args = |sig: &signatures::MethodSignature| {
            sig.formals.iter().map(container::descriptor).collect()
        };
        Some(Self {
            owner: file.name.clone(),
            name: concrete.name.clone(),
            access: concrete.access,
            inherited: declaration.name != file.name,
            erased: args(&source),
            actual: args(&target),
            result: container::descriptor(&target.result),
            getter: property(&concrete.name, &concrete.descriptor)
                .map(|_| method.descriptor.clone()),
        })
    }
}

type GetterTypes<'a> = std::collections::HashMap<MethodRef, Vec<(usize, &'a str, &'a str)>>;

impl Hierarchy {
    // Key by the erased getter descriptor as well as its name. A field
    // sharing the same property name must not pick up an override.
    pub(in super::super) fn getter_types(&self, beans: &[Bean]) -> GetterTypes<'_> {
        if !self.bridges.iter().any(|b| b.getter.is_some()) {
            return GetterTypes::default();
        }
        let mut declared = std::collections::HashMap::new();
        for member in beans.iter().flat_map(|bean| &bean.properties) {
            if let Source::Getter(method, false) = &member.source
                && (!member.constraints.is_empty() || !member.targets.is_empty())
            {
                declared
                    .entry((method.name.as_str(), method.descriptor.as_str()))
                    .or_insert_with(std::collections::HashMap::new)
                    .insert(method.class.as_str(), method);
            }
        }
        let mut types = GetterTypes::default();
        for b in &self.bridges {
            let Some(erased) = &b.getter else { continue };
            let Some(owners) = declared.get(&(b.name.as_str(), erased.as_str())) else {
                continue;
            };
            let ancestors = Self::closure(&self.parents, &b.owner);
            for &owner in &ancestors {
                if owner != b.owner
                    && let Some(&method) = owners.get(owner)
                {
                    types.entry(method.clone()).or_default().push((
                        ancestors.len(),
                        &b.owner,
                        &b.result,
                    ));
                }
            }
        }
        // Every strict subtype has more ancestors. Test it first and
        // keep the emitted Wasm block depth constant across siblings.
        for entries in types.values_mut() {
            entries.sort_unstable_by_key(|&(depth, name, _)| (std::cmp::Reverse(depth), name));
        }
        types
    }

    pub(super) fn specialize(
        &self,
        methods: &mut Vec<Executable>,
        sequences: &sequence::Sequences,
        metadata: bool,
    ) {
        let mut by_name = std::collections::HashMap::new();
        for (i, m) in methods.iter().enumerate() {
            if !m.ctor && m.access & PRIVATE == 0 {
                by_name
                    .entry(m.name.clone())
                    .or_insert_with(Vec::new)
                    .push(i);
            }
        }
        for b in &self.bridges {
            if !metadata && !b.changes_parameters() {
                continue;
            }
            let Some(indices) = by_name.get_mut(&b.name) else {
                continue;
            };
            let child = indices.iter().copied().find(|&i| {
                methods[i].owner == b.owner && methods[i].params.iter().map(|p| &p.ty).eq(&b.actual)
            });
            let index = if let Some(i) = child {
                i
            } else {
                // An unannotated implementation still inherits constraints.
                let ancestors = Self::closure(&self.parents, &b.owner);
                let Some(parent) = indices.iter().map(|&i| &methods[i]).find(|m| {
                    m.owner != b.owner
                        && ancestors.contains(m.owner.as_str())
                        && inheritance::accessible(m.access, &m.owner, &b.owner)
                        && (m.params.iter().map(|p| &p.ty).eq(&b.erased)
                            || (b.inherited && m.params.iter().map(|p| &p.ty).eq(&b.actual)))
                }) else {
                    continue;
                };
                let empty = |ty: String, name: String| Part {
                    cases: vec![],
                    ty,
                    arguments: Vec::new(),
                    name,
                    rules: vec![],
                    targets: vec![],
                };
                let params = parent
                    .params
                    .iter()
                    .zip(&b.actual)
                    .map(|(p, t)| empty(t.clone(), p.name.clone()))
                    .collect();
                let i = methods.len();
                methods.push(Executable {
                    mapped: None,
                    xml_choice: 1,
                    owner: b.owner.clone(),
                    name: b.name.clone(),
                    access: b.access,
                    ctor: false,
                    getter: b.getter.is_some(),
                    overrides: vec![],
                    aliases: vec![],
                    params,
                    result: empty(b.result.clone(), String::new()),
                    cross: empty("[Ljava/lang/Object;".into(), String::new()),
                    defaults: sequences.defaults(&b.owner),
                });
                indices.push(i);
                i
            };
            if b.changes_parameters() && !methods[index].aliases.contains(&b.erased) {
                methods[index].aliases.push(b.erased.clone());
            }
        }
    }
}

impl Executable {
    pub(super) fn signatures(&self) -> impl Iterator<Item = Vec<&String>> {
        std::iter::once(self.params.iter().map(|p| &p.ty).collect())
            .chain(self.aliases.iter().map(|a| a.iter().collect()))
    }

    // Compare whole signatures so an erased and concrete parameter cannot
    // accidentally combine into a third, nonexistent overload.
    pub(super) fn match_parameters<R: Read + Seek>(
        &self,
        args: u32,
        types: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        if self.params.is_empty() {
            return Ok(());
        }
        for (i, signature) in self.signatures().enumerate() {
            for (n, ty) in signature.iter().enumerate() {
                c.extend([
                    W::LocalGet(args),
                    cast(types),
                    W::I32Const(n as i32),
                    W::ArrayGet(types),
                    W::Call(mirror(ty, l)?),
                    W::RefEq,
                ]);
                if self.aliases.is_empty() {
                    c.extend([W::I32Eqz, W::BrIf(0)]);
                } else if n != 0 {
                    c.push(W::I32And);
                }
            }
            if i != 0 {
                c.push(W::I32Or);
            }
        }
        if !self.aliases.is_empty() {
            c.extend([W::I32Eqz, W::BrIf(0)]);
        }
        Ok(())
    }
}
