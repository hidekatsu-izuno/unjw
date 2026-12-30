//! Keep one effective declaration per constrained override. The same plan
//! feeds metadata queries and validation, including calls via a base Method.
use super::*;
use crate::java::classfile::{PRIVATE, PROTECTED, PUBLIC};
use custom::Condition;

pub(super) fn merge<R: Read + Seek>(methods: &mut [Executable], l: &mut Linker<R>) -> Result<()> {
    let mut signatures = std::collections::HashMap::new();
    let mut edges = Vec::new();
    for (i, m) in methods.iter().enumerate() {
        if m.ctor || m.access & PRIVATE != 0 {
            continue;
        }
        for params in m.signatures() {
            let signature = (&m.name, params);
            let earlier: &mut Vec<usize> = signatures.entry(signature).or_default();
            for &j in earlier.iter() {
                let n = &methods[j];
                let a = l.classes.load(&m.owner)?;
                let b = l.classes.load(&n.owner)?;
                if a == b {
                    continue;
                }
                if l.classes.is_assignable(a, b) && visible(n, m) {
                    edges.push((i, j, a));
                } else if l.classes.is_assignable(b, a) && visible(m, n) {
                    edges.push((j, i, b));
                }
            }
            earlier.push(i);
        }
    }
    edges.sort_unstable();
    edges.dedup();
    // All transitive pairs are present. Snapshot just the participating
    // declarations so a grandparent is never inherited via two paths.
    let mut sources = std::collections::HashMap::new();
    for &(_, parent, ty) in &edges {
        methods[parent].overrides.push(ty);
        sources.entry(parent).or_insert_with(|| {
            let m = &methods[parent];
            (m.params.clone(), m.cross.clone(), m.result.clone())
        });
    }
    for (child, parent, _) in edges {
        let m = &mut methods[child];
        let (params, cross, result) = &sources[&parent];
        for (p, inherited) in m.params.iter_mut().zip(params) {
            if inherited.constrained() || cross.constrained() {
                p.name.clone_from(&inherited.name);
            }
            p.inherit(inherited);
        }
        m.cross.inherit(cross);
        m.result.inherit(result);
    }
    Ok(())
}

fn visible(parent: &Executable, child: &Executable) -> bool {
    accessible(parent.access, &parent.owner, &child.owner)
}

pub(super) fn accessible(access: u16, parent: &str, child: &str) -> bool {
    use crate::wasm::bytecode::classes::package;
    access & (PUBLIC | PROTECTED) != 0 || package(parent) == package(child)
}

impl Part {
    fn inherit(&mut self, other: &Self) {
        // Method metadata uses the specialized signature, but constraints keep
        // the type of the declaration on which they were originally placed.
        // Each parent here is the pre-merge snapshot, even in diamonds.
        let specialized = self.ty != other.ty;
        let mut declared = None;
        let mut inherit_rule = |rule: &mut Rule| {
            if specialized && !matches!(rule.descriptor.as_str(), VALID | CONVERT) {
                let ty = declared.get_or_insert_with(|| {
                    std::rc::Rc::new((other.ty.clone(), other.arguments.clone()))
                });
                rule.declared_type = Some(ty.clone());
            }
        };
        for mut case in other.cases.iter().cloned() {
            for rule in &mut case.rules {
                inherit_rule(rule);
            }
            self.add_case(case);
        }
        if self.arguments.is_empty() {
            self.arguments.clone_from(&other.arguments);
        }
        for rule in &other.rules {
            // Edges already identify distinct declarations, even in diamonds.
            // A repeated constraint must invoke both validators. Only cascade
            // traversal and group conversions are shared by the two sites.
            if matches!(rule.descriptor.as_str(), VALID | CONVERT) && self.rules.contains(rule) {
                continue;
            }
            let mut inherited = rule.clone();
            inherit_rule(&mut inherited);
            self.rules.push(inherited);
        }
        for target in &other.targets {
            if let Some(existing) = self.targets.iter_mut().find(|t| {
                t.steps == target.steps
                    && t.ty == target.ty
                    && t.additional_bounds == target.additional_bounds
            }) {
                for rule in &target.constraints {
                    if !existing.constraints.contains(rule) {
                        existing.constraints.push(rule.clone());
                    }
                }
            } else {
                self.targets.push(target.clone());
            }
        }
    }
}

impl Executable {
    pub(super) fn skip_overrides<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Code,
        receiver_type: impl Fn(&mut Code),
    ) -> Result<()> {
        for &ty in &self.overrides {
            c.push(W::Call(l.class_mirror(ty).1));
            receiver_type(c);
            c.extend([
                W::Call(virtual_call(
                    Builtin::Class,
                    "isAssignableFrom",
                    "(Ljava/lang/Class;)Z",
                    l,
                )?),
                W::BrIf(0),
            ]);
        }
        Ok(())
    }
}

// Include declarations with no annotations. Adding a precondition to an
// unconstrained ancestor is just as invalid as changing an existing one.
#[derive(Default)]
pub(in crate::wasm::bytecode::bean_validation) struct Hierarchy {
    pub(super) bridges: Vec<bridges::Bridge>,
    pub(super) parents: std::collections::HashMap<String, Vec<String>>,
    pub(in crate::wasm::bytecode::bean_validation) children:
        std::collections::HashMap<String, Vec<String>>,
}

impl Hierarchy {
    pub(in crate::wasm::bytecode::bean_validation) fn record<R: Read + Seek>(
        &mut self,
        file: &std::rc::Rc<crate::java::classfile::ClassFile>,
        l: &mut Linker<R>,
    ) {
        self.bridges.extend(
            file.methods
                .iter()
                .filter_map(|m| bridges::Bridge::read(file, m, l)),
        );
        for parent in file.super_class.iter().chain(&file.interfaces) {
            if parent == "java/lang/Object" {
                continue;
            }
            self.parents
                .entry(file.name.clone())
                .or_default()
                .push(parent.clone());
            self.children
                .entry(parent.clone())
                .or_default()
                .push(file.name.clone());
        }
    }

    pub(super) fn closure<'a>(
        edges: &'a std::collections::HashMap<String, Vec<String>>,
        start: &'a str,
    ) -> std::collections::BTreeSet<&'a str> {
        let mut seen = std::collections::BTreeSet::new();
        let mut todo = vec![start];
        while let Some(name) = todo.pop() {
            if seen.insert(name)
                && let Some(next) = edges.get(name)
            {
                todo.extend(next.iter().map(String::as_str));
            }
        }
        seen
    }

    // Unrelated interfaces may contribute return constraints without an
    // annotated override. Create one empty declaration where their paths
    // first meet. The ordinary merge then handles both reflective calls and
    // metadata, leaving unrelated receivers and overloads alone.
    pub(super) fn join_returns<R: Read + Seek>(
        &self,
        methods: &mut Vec<Executable>,
        sequences: &sequence::Sequences,
        mappings: &std::collections::BTreeMap<String, mappings::Bound>,
        l: &mut Linker<R>,
    ) -> Result<()> {
        use std::collections::BTreeMap;
        let mut groups = BTreeMap::new();
        for m in methods
            .iter()
            .filter(|m| !m.ctor && m.access & PRIVATE == 0)
        {
            for signature in m.signatures() {
                groups
                    .entry((&m.name, signature))
                    .or_insert_with(Vec::new)
                    .push(m);
            }
        }
        let mut joins = Vec::new();
        for ((name, signature), group) in groups {
            if group
                .iter()
                .filter(|m| m.result.constrained())
                .take(2)
                .count()
                < 2
            {
                continue;
            }
            let mut receivers = BTreeMap::new();
            for &method in &group {
                for receiver in Self::closure(&self.children, &method.owner) {
                    if self.parents.get(receiver).is_some_and(|p| p.len() > 1)
                        && accessible(method.access, &method.owner, receiver)
                    {
                        receivers
                            .entry(receiver)
                            .or_insert_with(Vec::new)
                            .push(method);
                    }
                }
            }
            for (owner, inherited) in receivers {
                if inherited.len() < 2 || inherited.iter().any(|m| m.owner == owner) {
                    continue;
                }
                // If a single parent already sees every declaration, dispatch
                // through it. This also removes redundant diamond paths.
                if self.parents[owner].iter().any(|parent| {
                    let ancestors = Self::closure(&self.parents, parent);
                    inherited
                        .iter()
                        .all(|m| ancestors.contains(m.owner.as_str()))
                }) {
                    continue;
                }
                fn reference(ty: &str) -> Option<&str> {
                    if ty.starts_with('[') {
                        Some(ty)
                    } else {
                        ty.strip_prefix('L')?.strip_suffix(';')
                    }
                }
                let mut source = inherited[0];
                for &m in &inherited[1..] {
                    if m.result.ty != source.result.ty
                        && let (Some(child), Some(parent)) =
                            (reference(&m.result.ty), reference(&source.result.ty))
                    {
                        let child = l.classes.load(child)?;
                        let parent = l.classes.load(parent)?;
                        if l.classes.is_assignable(child, parent) {
                            source = m;
                        }
                    }
                }
                let empty = |part: &Part| Part {
                    cases: vec![],
                    ty: part.ty.clone(),
                    arguments: part.arguments.clone(),
                    name: part.name.clone(),
                    rules: Vec::new(),
                    targets: Vec::new(),
                };
                let mut params: Vec<_> = source.params.iter().map(empty).collect();
                for (p, ty) in params.iter_mut().zip(&signature) {
                    p.ty.clone_from(ty);
                }
                joins.push(Executable {
                    mapped: None,
                    xml_choice: 1,
                    owner: owner.to_owned(),
                    name: name.clone(),
                    access: PUBLIC,
                    ctor: false,
                    getter: source.getter,
                    overrides: Vec::new(),
                    aliases: Vec::new(),
                    params,
                    result: empty(&source.result),
                    cross: empty(&source.cross),
                    defaults: sequences.mapped_defaults(owner, mappings.get(owner)),
                });
            }
        }
        methods.extend(joins);
        Ok(())
    }

    pub(super) fn check<R: Read + Seek>(
        &self,
        plain: &[Executable],
        configured: &[Executable],
        l: &mut Linker<R>,
        registry: &mut custom::Registry,
    ) -> Result<()> {
        // Keep one entry per source declaration. An annotation may be
        // restored independently of an XML choice on a parent or child.
        let catalog = mappings::catalog(l)?;
        let mut declarations = std::collections::HashMap::new();
        let mut candidates = Vec::new();
        for (methods, xml) in [(plain, false), (configured, true)] {
            for m in methods {
                if m.ctor || m.access & PRIVATE != 0 {
                    continue;
                }
                let slot = m.xml_slot(&catalog);
                if xml && slot.is_none() {
                    continue;
                }
                let gate = (slot.is_some() || catalog.annotation_suppressed.contains(&m.owner))
                    .then(|| (m.owner.clone(), slot, if xml { m.xml_choice } else { 0 }));
                declarations
                    .entry((m.owner.as_str(), m.name.as_str()))
                    .or_insert_with(Vec::new)
                    .push(candidates.len());
                candidates.push((m, gate));
            }
        }
        for &(m, ref gate) in &candidates {
            let preconditions = m.cross.constrained() || m.params.iter().any(Part::constrained);
            let cascade = m.result.rules.iter().any(|r| r.descriptor == VALID);
            if !preconditions && !cascade {
                continue;
            }
            let signatures: Vec<_> = m
                .signatures()
                .map(|params| {
                    format!(
                        "({})",
                        params.into_iter().map(String::as_str).collect::<String>()
                    )
                })
                .collect();
            let ancestors = Self::closure(&self.parents, &m.owner);
            let descendants = Self::closure(&self.children, &m.owner);
            for &receiver in &descendants {
                for owner in Self::closure(&self.parents, receiver) {
                    if descendants.contains(owner) || owner.starts_with("java/") {
                        continue;
                    }
                    let base = ancestors.contains(owner);
                    // Invalid base declarations are checked once at their source.
                    // Descendants only add new conflicts through parallel interfaces.
                    if base && receiver != m.owner {
                        continue;
                    }
                    let inherited: Vec<_> = declarations
                        .get(&(owner, m.name.as_str()))
                        .into_iter()
                        .flatten()
                        .map(|&i| &candidates[i])
                        .filter(|(n, _)| {
                            base && visible(n, m)
                                && m.signatures()
                                    .any(|args| n.params.iter().map(|p| &p.ty).eq(args))
                        })
                        .collect();
                    let mut conflict =
                        |require_parent: bool,
                         definition,
                         matches: &dyn Fn(&Executable) -> Condition| {
                            // For duplicate cascades a matching parent triggers
                            // the error. For preconditions it exempts the override.
                            let matched = Condition::any(inherited.iter().map(|(n, parent)| {
                                Condition::all([
                                    parent
                                        .clone()
                                        .map_or(Condition::Fixed(true), Condition::Declaration),
                                    matches(n),
                                ])
                            }));
                            registry.invalid_override(
                                receiver,
                                gate.clone(),
                                definition,
                                if require_parent {
                                    matched
                                } else {
                                    matched.negate()
                                },
                            );
                        };
                    if cascade && base {
                        conflict(true, None, &|n| {
                            Condition::Fixed(n.result.rules.iter().any(|r| r.descriptor == VALID))
                        });
                    }
                    if !preconditions {
                        continue;
                    }
                    let Some(file) = l.classes.bean_file(owner) else {
                        continue;
                    };
                    if !file.methods.iter().any(|n| {
                        n.name == m.name
                            && signatures
                                .iter()
                                .any(|signature| n.descriptor.starts_with(signature))
                            && n.access & (STATIC | PRIVATE | SYNTHETIC) == 0
                            && accessible(n.access, owner, receiver)
                    }) {
                        continue;
                    }
                    // An override may acquire a precondition only when a
                    // factory switches a method constraint to PARAMETERS.
                    // Keep a return-only factory valid for the same class.
                    for case in &m.cross.cases {
                        for choice in case.target_choices() {
                            conflict(false, Some(choice), &|n| {
                                Condition::Fixed(n.cross.cases.iter().any(|other| {
                                    other.target_choices().any(|target| target == choice)
                                        && case.rules.iter().all(|r| {
                                            other.rules.iter().any(|s| s.annotation == r.annotation)
                                        })
                                }))
                            });
                        }
                    }
                    if m.cross.rules.is_empty()
                        && m.cross.targets.is_empty()
                        && !m.params.iter().any(Part::constrained)
                    {
                        continue;
                    }
                    conflict(false, None, &|n| {
                        Condition::all(
                            std::iter::once(n.cross.same_rules(&m.cross)).chain(
                                n.params.iter().zip(&m.params).map(|(a, b)| a.same_rules(b)),
                            ),
                        )
                    });
                }
            }
        }
        Ok(())
    }
}

impl Part {
    fn same_rules(&self, other: &Self) -> Condition {
        if self.targets.len() != other.targets.len() {
            return Condition::Fixed(false);
        }
        Condition::all(
            std::iter::once(Condition::same_rules(&self.rules, &other.rules)).chain(
                self.targets.iter().map(|target| {
                    Condition::any(
                        other
                            .targets
                            .iter()
                            .filter(|other| {
                                target.steps == other.steps
                                    && target.ty == other.ty
                                    && target.additional_bounds == other.additional_bounds
                            })
                            .map(|other| {
                                Condition::same_rules(&target.constraints, &other.constraints)
                            }),
                    )
                }),
            ),
        )
    }
}
