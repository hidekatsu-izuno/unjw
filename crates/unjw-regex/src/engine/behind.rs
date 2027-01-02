//! Candidate distances for bounded lookbehind. Pattern studies the whole
//! subexpression here, separately from the minimum used by Pattern.Start.
use super::{Atom, Node, Text, previous};

#[derive(Clone, Copy)]
pub(super) struct Span {
    min: usize,
    max: usize,
}

impl Span {
    pub(super) fn of(node: &Node) -> Option<Self> {
        let empty = Self { min: 0, max: 0 };
        match node {
            Node::Atom(Atom::Rune(_) | Atom::Dot(_)) => Some(Self { min: 1, max: 1 }),
            Node::Atom(Atom::Anchor(_, _)) => Some(empty),
            Node::Group(_, body) => Self::of(body),
            Node::Sequence(parts) => parts.iter().try_fold(empty, |total, part| {
                let width = Self::of(part)?;
                Some(Self {
                    min: total.min.checked_add(width.min)?,
                    max: total.max.checked_add(width.max)?,
                })
            }),
            Node::Choice(branches) => {
                let (head, tail) = branches.split_first()?;
                tail.iter().try_fold(Self::of(head)?, |span, branch| {
                    let width = Self::of(branch)?;
                    Some(Self {
                        min: span.min.min(width.min),
                        max: span.max.max(width.max),
                    })
                })
            }
            Node::Repeat { node, min, max, .. } if *max != usize::MAX => {
                let width = Self::of(node)?;
                Some(Self {
                    min: width.min.checked_mul(*min)?,
                    max: width.max.checked_mul(*max)?,
                })
            }
            // References, nested assertions, canonical equivalence, graphemes
            // and unbounded loops retain the ordinary search.
            _ => None,
        }
    }

    pub(super) fn search<T>(
        self,
        text: Text<'_>,
        from: usize,
        end: usize,
        points: bool,
        mut attempt: impl FnMut(usize) -> Option<T>,
    ) -> Option<T> {
        if !points || matches!(text, Text::Latin1(_)) {
            let last = if points {
                end.saturating_sub(self.min)
            } else {
                end.checked_sub(self.min)?
            };
            return (from.max(end.saturating_sub(self.max))..=last)
                .rev()
                .find_map(attempt);
        }
        // BehindS counts whole code points back from the assertion, even
        // when the caller starts a region in the middle of a surrogate pair.
        let mut at = end;
        for _ in 0..self.min {
            if at == 0 {
                break;
            }
            at = previous(text, at, 0).1;
            if at < from {
                return None;
            }
        }
        for distance in self.min..=self.max {
            if let Some(result) = attempt(at) {
                return Some(result);
            }
            if at <= from || distance == self.max {
                break;
            }
            at = previous(text, at, 0).1;
            if at < from {
                break;
            }
        }
        None
    }
}
