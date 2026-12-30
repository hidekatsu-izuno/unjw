//! Select declarations before applying inheritance. A method can inherit
//! contributions from any number of XML sites. Keep the original conditions
//! on each contribution instead of enumerating combinations of factories.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

#[derive(Clone, PartialEq)]
struct Gate {
    owner: Option<Rc<str>>,
    definition: Option<((i32, bool), u8)>,
    member: Option<(i32, bool)>,
    deployed: bool,
    xml_choice: i32,
}

impl Gate {
    fn emit<R: Read + Seek>(&self, source: Builtin, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if let Some(owner) = &self.owner {
            executable_active(owner, self.member, self.xml_choice, source, l, c)?;
        }
        if let Some((slot, choice)) = self.definition {
            factory_flag(Some(slot), source, l, c)?;
            c.extend([W::I32Const(i32::from(choice)), W::I32Eq]);
            if self.owner.is_some() {
                c.push(W::I32And);
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct Case {
    gates: Vec<Rc<Gate>>,
    pub(super) rules: Vec<Rule>,
    pub(super) targets: Vec<container::TargetRules>,
}

impl Case {
    // Called on declarations before inheritance and XML member guards.
    pub(super) fn target_choices(&self) -> impl Iterator<Item = ((i32, bool), u8)> + '_ {
        self.gates.iter().filter_map(|gate| gate.definition)
    }

    pub(super) fn active<R: Read + Seek>(
        &self,
        source: Builtin,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        for (i, gate) in self.gates.iter().enumerate() {
            gate.emit(source, l, c)?;
            if i != 0 {
                c.push(W::I32Or);
            }
        }
        Ok(())
    }
}

impl Part {
    pub(super) fn deployed(&self) -> bool {
        !self.rules.is_empty()
            || !self.targets.is_empty()
            || self
                .cases
                .iter()
                .any(|case| case.gates.iter().any(|gate| gate.deployed))
    }

    pub(super) fn add_case(&mut self, case: Case) {
        if let Some(existing) = self
            .cases
            .iter_mut()
            .find(|s| s.rules == case.rules && s.targets == case.targets)
        {
            for gate in case.gates {
                if !existing.gates.contains(&gate) {
                    existing.gates.push(gate);
                }
            }
        } else {
            self.cases.push(case);
        }
    }

    pub(super) fn add_target(&mut self, rule: &Rule, slot: (i32, bool), choice: u8) {
        self.add_case(Case {
            gates: vec![Rc::new(Gate {
                owner: None,
                definition: Some((slot, choice)),
                member: None,
                deployed: choice == u8::from(slot.1),
                xml_choice: 0,
            })],
            rules: vec![rule.clone()],
            targets: Vec::new(),
        });
    }

    fn guard(&mut self, gate: &Rc<Gate>) {
        // The validator target and the declaring member must both be active.
        for case in &mut self.cases {
            for existing in &mut case.gates {
                *existing = Rc::new(Gate {
                    definition: existing.definition,
                    deployed: gate.deployed && existing.deployed,
                    ..(**gate).clone()
                });
            }
        }
        // Direct constraints are independent. Keep cascades together with
        // their group conversions so selecting a site never splits the pair.
        let mut cascade = Vec::new();
        for rule in std::mem::take(&mut self.rules) {
            if matches!(rule.descriptor.as_str(), VALID | CONVERT) {
                cascade.push(rule);
            } else {
                self.add_case(Case {
                    gates: vec![gate.clone()],
                    rules: vec![rule],
                    targets: vec![],
                });
            }
        }
        if !cascade.is_empty() || !self.targets.is_empty() {
            let targets = std::mem::take(&mut self.targets);
            self.add_case(Case {
                gates: vec![gate.clone()],
                rules: cascade,
                targets,
            });
        }
    }
}

// Emit one boolean for the method or one of its two descriptor flags.
pub(super) fn active<'a, R: Read + Seek>(
    parts: impl Iterator<Item = &'a Part> + Clone,
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if parts
        .clone()
        .any(|p| !p.rules.is_empty() || !p.targets.is_empty())
    {
        c.push(W::I32Const(1));
        return Ok(());
    }
    let mut gates = Vec::new();
    for gate in parts.flat_map(|p| &p.cases).flat_map(|case| &case.gates) {
        if gates.contains(&gate) {
            continue;
        }
        gate.emit(source, l, c)?;
        if !gates.is_empty() {
            c.push(W::I32Or);
        }
        gates.push(gate);
    }
    if gates.is_empty() {
        c.push(W::I32Const(0));
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Plan {
    families: BTreeSet<String>,
    names: BTreeSet<String>,
    getters: BTreeSet<String>,
    // Keys include the declaring type and parameter descriptors so overloaded
    // setters and methods with the same name in unrelated classes stay apart.
    methods: BTreeMap<(String, String, Vec<String>), Executable>,
}

impl Plan {
    pub(super) fn new<R: Read + Seek>(hierarchy: &Hierarchy, l: &mut Linker<R>) -> Result<Self> {
        let mut plan = Self::default();
        let catalog = mappings::catalog(l)?;
        for owner in catalog
            .methods
            .keys()
            .chain(catalog.getters.keys())
            .chain(&catalog.annotation_suppressed)
        {
            if !hierarchy.children.contains_key(owner) && !hierarchy.parents.contains_key(owner) {
                continue;
            }
            // Include sibling branches sharing a parent, otherwise removing
            // the parent from the static plan also removes it from siblings.
            let mut pending = vec![owner];
            while let Some(name) = pending.pop() {
                if plan.families.insert(name.clone()) {
                    for edges in [&hierarchy.parents, &hierarchy.children] {
                        if let Some(neighbors) = edges.get(name) {
                            pending.extend(neighbors);
                        }
                    }
                }
            }
        }
        for (owner, entries) in &catalog.methods {
            if hierarchy.children.contains_key(owner) || hierarchy.parents.contains_key(owner) {
                for key in entries.keys() {
                    if let Some((name, _)) = key.split_once('(') {
                        if name != "<init>" {
                            plan.names.insert(name.to_owned());
                        }
                    }
                }
            }
        }
        for (owner, entries) in &catalog.getters {
            if hierarchy.children.contains_key(owner) || hierarchy.parents.contains_key(owner) {
                plan.getters.extend(entries.keys().cloned());
            }
        }
        Ok(plan)
    }

    pub(super) fn applies(&self, m: &Executable) -> bool {
        !m.ctor
            && m.access & PRIVATE == 0
            && self.families.contains(&m.owner)
            && (self.names.contains(&m.name)
                || (m.getter
                    && !self.getters.is_empty()
                    && property(&m.name, &format!("(){}", m.result.ty))
                        .is_some_and(|key| self.getters.contains(&key))))
    }

    pub(super) fn record<R: Read + Seek>(
        &mut self,
        methods: &[Executable],
        configured: bool,
        l: &mut Linker<R>,
    ) -> Result<()> {
        if self.families.is_empty() {
            return Ok(());
        }
        let catalog = mappings::catalog(l)?;
        if !configured {
            // A bean can suppress an annotated method without naming it in XML.
            // Discover those signatures before recording any of their parents.
            for m in methods {
                if !m.ctor
                    && m.access & PRIVATE == 0
                    && self.families.contains(&m.owner)
                    && catalog.annotation_suppressed.contains(&m.owner)
                {
                    self.names.insert(m.name.clone());
                }
            }
        }
        for m in methods {
            if !self.applies(m) {
                continue;
            }
            if configured && m.xml_slot(&catalog).is_none() {
                continue;
            }
            let mut method = m.clone();
            if let Some(&(_, default)) = catalog.positions.get(&m.owner) {
                let member = m.xml_slot(&catalog);
                let suppress = catalog.annotation_suppressed.contains(&m.owner);
                if member.is_some() || suppress {
                    let gate = Rc::new(Gate {
                        owner: Some(m.owner.as_str().into()),
                        definition: None,
                        member,
                        deployed: if configured {
                            m.xml_choice == 1 && default && member.is_some_and(|(_, active)| active)
                        } else {
                            !default || (!suppress && member.is_some_and(|(_, active)| !active))
                        },
                        xml_choice: if configured { m.xml_choice } else { 0 },
                    });
                    for part in method
                        .params
                        .iter_mut()
                        .chain([&mut method.cross, &mut method.result])
                    {
                        part.guard(&gate);
                    }
                } else if configured {
                    continue;
                }
            } else if configured {
                continue;
            }
            let key = (
                m.owner.clone(),
                m.name.clone(),
                m.params.iter().map(|p| p.ty.clone()).collect(),
            );
            match self.methods.entry(key) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(method);
                }
                std::collections::btree_map::Entry::Occupied(mut slot) => {
                    let old = slot.get_mut();
                    for (part, extra) in old.params.iter_mut().zip(method.params) {
                        for case in extra.cases {
                            part.add_case(case);
                        }
                    }
                    for case in method.cross.cases {
                        old.cross.add_case(case);
                    }
                    for case in method.result.cases {
                        old.result.add_case(case);
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn finish<R: Read + Seek>(
        self,
        hierarchy: &Hierarchy,
        sequences: &sequence::Sequences,
        l: &mut Linker<R>,
    ) -> Result<Vec<Executable>> {
        if self.methods.is_empty() {
            return Ok(Vec::new());
        }
        let mut methods: Vec<_> = self.methods.into_values().collect();
        hierarchy.specialize(&mut methods, sequences, true);
        hierarchy.join_returns(&mut methods, sequences, &Default::default(), l)?;
        inheritance::merge(&mut methods, l)?;
        // A constraint inherited unconditionally already covers an identical
        // optional declaration. A custom validator must only be invoked once.
        for method in &mut methods {
            for part in method
                .params
                .iter_mut()
                .chain([&mut method.result, &mut method.cross])
            {
                part.cases.retain(|case| {
                    !case.targets.is_empty()
                        || case.rules.iter().any(|rule| !part.rules.contains(rule))
                });
            }
        }
        Ok(methods)
    }
}
