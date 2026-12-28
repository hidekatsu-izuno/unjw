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
}

impl Bridge {
    pub(super) fn read<R: Read + Seek>(
        file: &ClassFile,
        method: &Method,
        l: &mut Linker<R>,
    ) -> Option<Self> {
        let target = file.bridge_reference(method)?;
        let parent;
        let declaration = if target.class == file.name {
            file
        } else {
            parent = l.classes.bean_file(&target.class)?;
            parent.as_ref()
        };
        let concrete = declaration.bridge_declaration(&target)?;
        let args = |d: &str| {
            Some(
                signatures::method(d)?
                    .formals
                    .iter()
                    .map(container::descriptor)
                    .collect::<Vec<_>>(),
            )
        };
        let erased = args(&method.descriptor)?;
        let actual = args(&concrete.descriptor)?;
        if erased == actual || erased.len() != actual.len() {
            return None;
        }
        Some(Self {
            owner: file.name.clone(),
            name: concrete.name.clone(),
            access: concrete.access,
            inherited: target.class != file.name,
            erased,
            actual,
            result: container::descriptor(&signatures::method(&concrete.descriptor)?.result),
        })
    }
}

impl Hierarchy {
    pub(super) fn specialize(
        &self,
        methods: &mut Vec<Executable>,
        sequences: &sequence::Sequences,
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
                    getter: false,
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
            methods[index].aliases.push(b.erased.clone());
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
