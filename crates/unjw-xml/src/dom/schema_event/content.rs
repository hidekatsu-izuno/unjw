//! Keep one position per open element. Named types reuse fastxml's
//! compiled model, including the contributions of base types.
use super::super::super::validation::Grammar;
use super::*;
use fastxml::schema::{
    types::{ComplexType, DerivationMethod, ElementDef, Particle, TypeDef},
    xsd::content_automaton::{
        AutomatonState, ContentAutomaton, FinishError, StepResult, build_automaton,
    },
};

pub(super) struct Model {
    cursor: Cursor,
    pub(super) failed: bool,
}

enum Cursor {
    Ordered(Arc<ContentAutomaton>, AutomatonState),
    All(Arc<Particle>, Vec<bool>),
}

// xs:all members may appear in any order, at most once per member.
// An optional group can be absent, but once entered its required
// members must all appear.
fn remaining(elements: &[ElementDef], seen: &[bool]) -> Vec<String> {
    elements
        .iter()
        .zip(seen)
        .filter(|(e, used)| !**used && e.max_occurs != Some(0))
        .map(|(e, _)| e.name.clone())
        .collect()
}

impl Cursor {
    fn step(&mut self, name: &Name, grammar: &Grammar) -> StepResult {
        let q = &name.qualified;
        let local = name.local().unwrap_or(q);
        let ns = name.namespace.as_deref();
        match self {
            Self::Ordered(machine, state) => machine.step(state, q, local, ns),
            Self::All(particle, seen) => {
                let Particle::All { elements, .. } = particle.as_ref() else {
                    unreachable!()
                };
                let candidate = elements.iter().position(|e| {
                    if e.max_occurs == Some(0) {
                        return false;
                    }
                    let declared = e
                        .ref_ns
                        .as_ref()
                        .map(|n| n.namespace_uri.as_ref())
                        .or(e.namespace.as_deref())
                        .unwrap_or("");
                    if local == e.name && ns.unwrap_or("") == declared {
                        return true;
                    }
                    e.ref_ns.is_some()
                        && !e.block.substitution
                        && grammar
                            .transitive_substitution_groups
                            .get(&e.name)
                            .is_some_and(|members| members.iter().any(|m| m == local))
                });
                if let Some(i) = candidate
                    && !seen[i]
                {
                    seen[i] = true;
                    return StepResult::Matched;
                }
                StepResult::NotExpected {
                    expected: remaining(elements, seen),
                }
            }
        }
    }

    fn missing(&self) -> Option<Vec<String>> {
        match self {
            Self::Ordered(machine, state) => Some(match machine.finish(state).err()? {
                FinishError::Missing { expected } => expected,
                FinishError::TooFew { name, .. } => vec![name],
            }),
            Self::All(particle, seen) => {
                let Particle::All { min, elements } = particle.as_ref() else {
                    unreachable!()
                };
                if *min == 0 && !seen.iter().any(|used| *used) {
                    return None;
                }
                elements
                    .iter()
                    .zip(seen)
                    .any(|(e, used)| !*used && e.min_occurs != 0)
                    .then(|| remaining(elements, seen))
            }
        }
    }
}

fn expected(names: &[String]) -> String {
    names
        .iter()
        .map(|n| n.trim_matches('\''))
        .collect::<Vec<_>>()
        .join(", ")
}

// Anonymous extensions have no named automaton. Collect only the
// particles contributed by extensions, stopping at a restriction. An
// extension with no particle can inherit a complete xs:all unchanged.
fn inherited<'a>(grammar: &'a Grammar, mut ty: &'a ComplexType) -> Option<Arc<Particle>> {
    if ty.derivation != Some(DerivationMethod::Extension) {
        return ty.particle.clone();
    }
    let mut parts = Vec::new();
    for _ in 0..=grammar.types_ns.len() {
        if let Some(particle) = &ty.particle {
            parts.push(particle);
        }
        if ty.derivation != Some(DerivationMethod::Extension) {
            break;
        }
        let base = ty.base_ns.as_ref()?;
        if base.namespace_uri.as_ref() == "http://www.w3.org/2001/XMLSchema" {
            break;
        }
        let TypeDef::Complex(parent) = grammar.type_ns(&base.namespace_uri, &base.local_name)?
        else {
            return None;
        };
        ty = parent;
    }
    if parts.len() <= 1 {
        return parts.pop().cloned();
    }
    Some(Arc::new(Particle::Sequence {
        min: 1,
        max: Some(1),
        items: parts
            .into_iter()
            .rev()
            .map(|p| p.as_ref().clone())
            .collect(),
    }))
}

impl Model {
    pub(super) fn new(
        grammar: &Grammar,
        info: Option<&schema::Info>,
        ty: Option<&TypeDef>,
    ) -> Option<Self> {
        let TypeDef::Complex(complex) = ty? else {
            return None;
        };
        let machine = if let Some(machine) = info
            .and_then(|i| grammar.ns_type_children_cache.get(&i.name))
            .and_then(|children| children.automaton.clone())
        {
            machine
        } else {
            let particle = inherited(grammar, complex)?;
            if let Particle::All { elements, .. } = particle.as_ref() {
                let seen = vec![false; elements.len()];
                return Some(Self {
                    cursor: Cursor::All(particle, seen),
                    failed: false,
                });
            }
            Arc::new(build_automaton(&particle, &|head| {
                grammar
                    .transitive_substitution_groups
                    .get(head)
                    .map(|v| v.as_ref().clone())
                    .unwrap_or_default()
            })?)
        };
        Some(Self {
            cursor: Cursor::Ordered(machine, AutomatonState::default()),
            failed: false,
        })
    }

    pub(super) fn step(&mut self, name: &Name, java8: bool, grammar: &Grammar) -> Option<String> {
        if self.failed {
            return None;
        }
        let q = &name.qualified;
        let result = self.cursor.step(name, grammar);
        let error = match result {
            StepResult::Matched => return None,
            StepResult::TooMany { max } if max > 1 && !java8 => format!(
                "cvc-complex-type.2.4.f: '{q}' can occur a maximum of '{max}' times in the current sequence. This limit was exceeded. No child element is expected at this point."
            ),
            StepResult::NotExpected { expected: names } if !names.is_empty() => format!(
                "cvc-complex-type.2.4.a: Invalid content was found starting with element '{q}'. One of '{{{}}}' is expected.",
                expected(&names)
            ),
            _ => format!(
                "cvc-complex-type.2.4.d: Invalid content was found starting with element '{q}'. No child element is expected at this point."
            ),
        };
        // After the first mismatch Xerces continues validating the children
        // individually, without cascading order errors from the same parent.
        self.failed = true;
        Some(error)
    }
    pub(super) fn unordered(&self) -> bool {
        matches!(self.cursor, Cursor::All(..))
    }
    pub(super) fn finish(&self, name: &str) -> Option<String> {
        if self.failed {
            return None;
        }
        let names = self.cursor.missing()?;
        Some(format!(
            "cvc-complex-type.2.4.b: The content of element '{name}' is not complete. One of '{{{}}}' is expected.",
            expected(&names)
        ))
    }
}

// Empty and simple content fail at the enclosing end tag, after any
// nested callbacks. Mixed content without a particle fails at the first
// unexpected child instead. Keep those rules separate from order checks.
#[derive(Clone, Copy)]
pub(super) enum Content {
    Free,
    Empty,
    Simple,
    SimpleContent,
    MixedEmpty,
    MixedFailed,
    Elements,
}

impl Content {
    pub(super) fn of(info: Option<&schema::Info>, ty: Option<&TypeDef>) -> Self {
        use fastxml::schema::types::ContentModel;
        match ty {
            Some(TypeDef::Simple(_)) => Self::Simple,
            None if info.is_some_and(|i| {
                i.name.namespace_uri.as_ref() == "http://www.w3.org/2001/XMLSchema"
                    && i.name.local_name.as_ref() != "anyType"
            }) =>
            {
                Self::Simple
            }
            Some(TypeDef::Complex(c)) => match &c.content {
                ContentModel::SimpleContent { .. } => Self::SimpleContent,
                ContentModel::Empty
                    if c.base_ns.is_none() && c.wildcard.is_none() && c.particle.is_none() =>
                {
                    if c.mixed {
                        Self::MixedEmpty
                    } else {
                        Self::Empty
                    }
                }
                ContentModel::Sequence(_)
                | ContentModel::Choice(_)
                | ContentModel::All(_)
                | ContentModel::ComplexExtension { .. }
                    if !c.mixed =>
                {
                    Self::Elements
                }
                _ => Self::Free,
            },
            _ => Self::Free,
        }
    }

    pub(super) fn excludes_children(self) -> bool {
        matches!(
            self,
            Self::Simple | Self::SimpleContent | Self::Empty | Self::MixedEmpty | Self::MixedFailed
        )
    }

    pub(super) fn end_error(self, tree: &Tree, id: Id, name: &str) -> Option<String> {
        match self {
            Self::Empty if tree.nodes[id].first.is_some() => Some(format!(
                "cvc-complex-type.2.1: Element '{name}' must have no character or element information item [children], because the type's content type is empty."
            )),
            Self::Simple | Self::SimpleContent
                if tree
                    .children(id)
                    .any(|child| matches!(tree.nodes[child].kind, Kind::Element(..))) =>
            {
                Some(if matches!(self, Self::Simple) {
                    format!(
                        "cvc-type.3.1.2: Element '{name}' is a simple type, so it must have no element information item [children]."
                    )
                } else {
                    format!(
                        "cvc-complex-type.2.2: Element '{name}' must have no element [children], and the value must be valid."
                    )
                })
            }
            Self::Elements
                if tree.children(id).any(|child| {
                    matches!(&tree.nodes[child].kind, Kind::Characters(_, text)
                    if text.iter().any(|u| !matches!(*u, 9 | 10 | 13 | 32)))
                }) =>
            {
                Some(format!(
                    "cvc-complex-type.2.3: Element '{name}' cannot have character [children], because the type's content type is element-only."
                ))
            }
            _ => None,
        }
    }
}
