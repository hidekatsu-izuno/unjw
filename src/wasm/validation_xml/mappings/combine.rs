//! Share one set of selectable constraints across structurally compatible
//! declarations of a member. Both the linker and the runtime use this order.
use super::*;

type Identity<'a> = (&'a str, &'a str, bool, Vec<(&'a str, Option<&'a [Input]>)>);

impl Rule {
    pub(super) fn fixed(&self) -> bool {
        matches!(
            self.name.as_str(),
            "jakarta/validation/Valid" | "jakarta/validation/groups/ConvertGroup"
        )
    }

    // Variable attributes are supplied by the factory. All other attributes,
    // including messages, groups and payload, identify distinct declarations.
    fn identity(&self, kinds: BoundKinds) -> Identity<'_> {
        let builtin = self.keys(kinds).filter(|_| self.bounds(kinds).is_some());
        let custom = kinds.scalars.and_then(|schema| {
            schema
                .get(&self.name)
                .filter(|fields| fields.accepts(self, schema))
        });
        (
            &self.name,
            &self.package,
            builtin.is_some() || custom.is_some(),
            self.attributes
                .iter()
                .filter(|(name, _)| !builtin.is_some_and(|keys| keys.contains(&name.as_str())))
                .map(|(name, value)| {
                    // An omitted custom attribute keeps its Java default. Its
                    // presence, but not its dynamic value, identifies the rule.
                    let dynamic = custom.is_some_and(|fields| fields.members.contains_key(name));
                    (name.as_str(), (!dynamic).then_some(value.as_slice()))
                })
                .collect(),
        )
    }
}

// Consume each linked occurrence at most once, preserving input order for
// repetitions. No permutations are generated, even for a large constraint list.
pub(super) fn align<'a>(
    linked: &[Rule],
    input: &'a [Rule],
    kinds: BoundKinds,
) -> Option<Vec<Option<&'a Rule>>> {
    let mut slots = BTreeMap::new();
    for (i, rule) in linked.iter().enumerate().rev() {
        slots
            .entry(rule.identity(kinds))
            .or_insert_with(Vec::new)
            .push(i);
    }
    let mut aligned = vec![None; linked.len()];
    for rule in input {
        let i = slots.get_mut(&rule.identity(kinds))?.pop()?;
        aligned[i] = Some(rule);
    }
    Some(aligned)
}

trait Combine {
    fn compatible_shape(&self, other: &Self, cross: bool) -> bool;
    fn include(&mut self, other: &Self, kinds: BoundKinds);
}

impl Combine for Site {
    fn compatible_shape(&self, other: &Self, cross: bool) -> bool {
        self.ignore == other.ignore
            && self.rules.is_empty() == other.rules.is_empty()
            && self
                .rules
                .iter()
                .filter(|r| r.fixed())
                .eq(other.rules.iter().filter(|r| r.fixed()))
            && self.containers.len() == other.containers.len()
            && self
                .containers
                .iter()
                .zip(&other.containers)
                .all(|((key, a), (other_key, b))| key == other_key && a.compatible_shape(b, cross))
    }

    fn include(&mut self, other: &Self, kinds: BoundKinds) {
        // Reserve the largest multiplicity in any one document, not the sum.
        let mut counts = BTreeMap::new();
        for r in &self.rules {
            *counts.entry(r.identity(kinds)).or_insert(0usize) += 1;
        }
        let mut extra = vec![];
        for r in &other.rules {
            if let Some(count) = counts.get_mut(&r.identity(kinds))
                && *count > 0
            {
                *count -= 1;
            } else {
                extra.push(r.clone());
            }
        }
        self.rules.extend(extra);
        for (a, b) in self.containers.values_mut().zip(other.containers.values()) {
            a.include(b, kinds);
        }
    }
}

impl Combine for Executable {
    fn compatible_shape(&self, other: &Self, cross: bool) -> bool {
        self.ignore == other.ignore
            && match (&self.cross, &other.cross) {
                (Some(a), Some(b)) if cross => a.compatible_shape(b, cross),
                (a, b) => a == b,
            }
            && self.parameters.len() == other.parameters.len()
            && self
                .parameters
                .iter()
                .zip(&other.parameters)
                .all(|(a, b)| a.compatible_shape(b, cross))
            && match (&self.result, &other.result) {
                (Some(a), Some(b)) => a.compatible_shape(b, cross),
                (None, None) => true,
                _ => false,
            }
    }
    fn include(&mut self, other: &Self, kinds: BoundKinds) {
        for (a, b) in self.parameters.iter_mut().zip(&other.parameters) {
            a.include(b, kinds);
        }
        if kinds.extended_sites
            && let (Some(a), Some(b)) = (&mut self.cross, &other.cross)
        {
            a.include(b, kinds);
        }
        if let (Some(a), Some(b)) = (&mut self.result, &other.result) {
            a.include(b, kinds);
        }
    }
}

fn compact<T: Combine>(
    primary: &mut BTreeMap<String, T>,
    alternatives: &mut BTreeMap<String, Vec<T>>,
    kinds: BoundKinds,
    defaults: bool,
) {
    for (key, variants) in alternatives {
        let first = primary.get_mut(key).unwrap();
        for mut candidate in std::mem::take(variants) {
            if !defaults && first.compatible_shape(&candidate, kinds.extended_sites) {
                first.include(&candidate, kinds);
            } else if let Some(existing) = variants
                .iter_mut()
                .find(|v| v.compatible_shape(&candidate, kinds.extended_sites))
            {
                existing.include(&candidate, kinds);
            } else {
                // Keep the primary declaration unchanged for factories that
                // use validation.xml and never register a mapping.
                if defaults && first.compatible_shape(&candidate, kinds.extended_sites) {
                    candidate.include(first, kinds);
                }
                variants.push(candidate);
            }
        }
    }
}

impl Mapping {
    pub(in crate::wasm) fn compatible_candidate(&self, other: &Self) -> bool {
        self.ignore == other.ignore
            && self.sequence == other.sequence
            && match (&self.class, &other.class) {
                // Class sites contain ordinary constraints only. The group
                // sequence and annotation policy must remain identical.
                (Some(a), Some(b)) => a.ignore == b.ignore,
                (Some(site), None) | (None, Some(site)) => site.ignore == self.ignore,
                (None, None) => true,
            }
    }

    pub(super) fn include_class(&mut self, other: Option<&Site>) {
        if self.class.is_none() && other.is_some() {
            self.class = other.cloned();
            self.class_primary = Some(0);
            return;
        }
        if let (Some(site), Some(other)) = (&mut self.class, other)
            && site != other
        {
            // Definitions are not final yet. Match only exact attributes
            // here and keep the primary rules as a prefix for default XML.
            self.class_primary.get_or_insert(site.rules.len());
            site.include(other, BoundKinds::default());
        }
    }

    pub(in crate::wasm) fn combine(&mut self, kinds: BoundKinds, defaults: bool) {
        compact(&mut self.fields, &mut self.alternatives, kinds, defaults);
        compact(
            &mut self.getters,
            &mut self.getter_alternatives,
            kinds,
            defaults,
        );
        compact(
            &mut self.methods,
            &mut self.method_alternatives,
            kinds,
            defaults,
        );
    }
}

impl MappingSet {
    pub fn combine_candidates(&mut self, defaults: bool) {
        self.combine_candidates_for(BoundKinds::for_module(&self.definitions, 2), defaults);
    }

    pub(super) fn combine_candidates_for(&mut self, kinds: BoundKinds, defaults: bool) {
        for bean in self.beans.values_mut() {
            bean.combine(kinds, defaults);
        }
    }
}
