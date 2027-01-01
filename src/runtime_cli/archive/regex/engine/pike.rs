//! Ordered Thompson simulation. Each instruction is visited at most once per
//! input position. Only predicates consuming exactly one code point participate.
use super::*;
mod captures;
use captures::{Captures, Row};

enum Inst {
    Test(usize, usize),
    Split(usize, usize),
    Save(usize, usize),
    Accept,
}

pub(super) struct Machine {
    start: usize,
    ops: Vec<Inst>,
    atoms: Vec<Atom>,
}

struct Compiler {
    machine: Machine,
    // Number the predicates once even when expanding a counted repetition.
    atoms: HashMap<*const Atom, usize>,
}

impl Compiler {
    fn push(&mut self, op: Inst) -> usize {
        let i = self.machine.ops.len();
        self.machine.ops.push(op);
        i
    }

    fn emit(&mut self, node: &Node, next: usize) -> usize {
        match node {
            Node::Atom(atom) => {
                let id = *self.atoms.entry(atom).or_insert_with(|| {
                    let id = self.machine.atoms.len();
                    self.machine.atoms.push(match atom {
                        Atom::Rune(set) => Atom::Rune(set.clone()),
                        Atom::Dot(flags) => Atom::Dot(*flags),
                        Atom::Anchor(kind, flags) => Atom::Anchor(*kind, *flags),
                        _ => unreachable!(),
                    });
                    id
                });
                self.push(Inst::Test(id, next))
            }
            Node::Group(group, body) => {
                let close = self.push(Inst::Save(2 * group + 1, next));
                let first = self.emit(body, close);
                self.push(Inst::Save(2 * group, first))
            }
            Node::Sequence(nodes) => nodes
                .iter()
                .rev()
                .fold(next, |out, child| self.emit(child, out)),
            Node::Choice(nodes) => {
                let mut alternatives = nodes.iter().rev();
                let mut start = self.emit(alternatives.next().unwrap(), next);
                for child in alternatives {
                    let first = self.emit(child, next);
                    start = self.push(Inst::Split(first, start));
                }
                start
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
                ..
            } => {
                let branch = |a, b| {
                    if *greedy {
                        Inst::Split(a, b)
                    } else {
                        Inst::Split(b, a)
                    }
                };
                let mut out = next;
                let mut mandatory = *min;
                if *max == usize::MAX {
                    let head = self.push(Inst::Accept);
                    let body = self.emit(node, head);
                    self.machine.ops[head] = branch(body, next);
                    out = if mandatory == 0 {
                        head
                    } else {
                        mandatory -= 1;
                        body
                    };
                } else {
                    for _ in *min..*max {
                        let body = self.emit(node, out);
                        out = self.push(branch(body, next));
                    }
                }
                for _ in 0..mandatory {
                    out = self.emit(node, out);
                }
                out
            }
            Node::Assert(..) => unreachable!(),
        }
    }
}

struct Thread {
    pc: usize,
    start: i32,
    groups: Row,
    // End observations by failed paths preceding this thread. Lower-priority
    // paths can be discarded if an earlier alternative succeeds later.
    prior: EndState,
}

#[derive(Default)]
pub(super) struct Buffers {
    seen: Vec<usize>,
    current: Vec<Thread>,
    next: Vec<Thread>,
    captures: Captures,
}

impl Buffers {
    pub(super) fn retained(self: Box<Self>) -> Option<Box<Self>> {
        let bytes = self.seen.capacity() * size_of::<usize>()
            + (self.current.capacity() + self.next.capacity()) * size_of::<Thread>()
            + self.captures.bytes();
        (bytes <= 16 * 1024).then_some(self)
    }
}

impl EndState {
    pub(super) fn merge(&mut self, other: &Self) {
        self.hit |= other.hit;
        self.required |= other.required;
    }
}

impl Machine {
    pub(super) fn compile(node: &Node) -> Self {
        let mut compiler = Compiler {
            machine: Self {
                start: 0,
                ops: vec![Inst::Accept],
                atoms: Vec::new(),
            },
            atoms: HashMap::new(),
        };
        compiler.machine.start = compiler.emit(node, 0);
        compiler.machine
    }

    pub(super) fn literal_prefix(&self) -> Option<Box<Finder<'static>>> {
        let mut bytes = Vec::new();
        let mut pc = self.start;
        // Save only records a capture boundary. Follow its sole successor
        // for prefix selection, but never speculate across a branch.
        for _ in 0..128 {
            let (id, out) = match self.ops[pc] {
                Inst::Save(_, next) => {
                    pc = next;
                    continue;
                }
                Inst::Test(id, out) => (id, out),
                _ => break,
            };
            let Atom::Rune(set) = &self.atoms[id] else {
                break;
            };
            let Some((low, high)) = unit_range(set) else {
                break;
            };
            if low != high {
                break;
            }
            bytes.extend(low.to_ne_bytes());
            pc = out;
        }
        (!bytes.is_empty()).then(|| Box::new(Finder::new(&bytes).into_owned()))
    }

    pub(super) fn find(
        &self,
        program: &Program,
        context: Context<'_>,
        mut at: usize,
        search: bool,
        required_end: Option<usize>,
        ends: &mut EndState,
        buffers: &mut Buffers,
        previous_groups: Option<&mut Vec<i32>>,
    ) -> Option<Vec<i32>> {
        let Buffers {
            seen,
            current,
            next,
            captures,
        } = buffers;
        seen.clear();
        #[cfg(test)]
        measure::grow(measure::Buffer::Seen, seen, self.ops.len());
        seen.resize(self.ops.len(), usize::MAX);
        current.clear();
        next.clear();
        captures.reset(program.groups);
        let mut winner: Option<(i32, i32, Row)> = None;
        let mut trailing = EndState::default();
        let mut first_partial = i32::MAX;
        let mut spawn = true;
        let to = context.bounds.to;
        loop {
            if spawn
                && search
                && current.is_empty()
                && let Some(prefix) = &program.prefix
            {
                let Some(offset) = prefix.find(context.text.slice(at..to)) else {
                    ends.merge(&trailing);
                    ends.hit = true;
                    return None;
                };
                at += offset;
            }
            if spawn && search && to.saturating_sub(at) < program.minimum {
                trailing.hit = true;
                spawn = false;
            }
            if spawn {
                #[cfg(test)]
                measure::grow(measure::Buffer::Threads, current, current.len() + 1);
                current.push(Thread {
                    pc: self.start,
                    start: at as i32,
                    groups: Row::EMPTY,
                    prior: std::mem::take(&mut trailing),
                });
                spawn = search;
            }
            current.reverse();
            let mut pending = EndState::default();
            'threads: while let Some(mut t) = current.pop() {
                pending.merge(&t.prior);
                t.prior = EndState::default();
                loop {
                    if seen[t.pc] == at {
                        break;
                    }
                    seen[t.pc] = at;
                    match self.ops[t.pc] {
                        Inst::Test(id, out) => {
                            let Some(end) = context.rune(&self.atoms[id], at, &[], &mut pending)
                            else {
                                if pending.hit {
                                    first_partial = first_partial.min(t.start);
                                }
                                break;
                            };
                            t.pc = out;
                            if end != at {
                                t.prior = std::mem::take(&mut pending);
                                #[cfg(test)]
                                measure::grow(measure::Buffer::Threads, next, next.len() + 1);
                                next.push(t);
                                continue 'threads;
                            }
                        }
                        Inst::Split(first, second) => {
                            #[cfg(test)]
                            measure::grow(measure::Buffer::Threads, current, current.len() + 1);
                            current.push(Thread {
                                pc: second,
                                start: t.start,
                                groups: captures.share(&t.groups),
                                prior: EndState::default(),
                            });
                            t.pc = first;
                        }
                        Inst::Save(slot, out) => {
                            captures.save(&mut t.groups, slot, at as i32);
                            t.pc = out;
                        }
                        Inst::Accept => {
                            if required_end.is_none_or(|end| end == at) {
                                if let Some((_, _, old)) =
                                    winner.replace((t.start, at as i32, t.groups))
                                {
                                    captures.release(old);
                                }
                                spawn = false;
                                for discarded in current.drain(..) {
                                    captures.release(discarded.groups);
                                }
                                trailing = EndState::default();
                                continue 'threads;
                            }
                            break;
                        }
                    }
                }
                captures.release(t.groups);
            }
            trailing.merge(&pending);
            if at >= to || (!spawn && next.is_empty()) {
                ends.merge(&trailing);
                ends.hit |= search && winner.is_none();
                let (start, end, row) = winner?;
                ends.earlier_hit = first_partial < start;
                let mut output = previous_groups.map(std::mem::take).unwrap_or_default();
                output.clear();
                output.reserve(2 * (program.groups + 1));
                output.extend([start, end]);
                captures.append(&row, &mut output);
                return Some(output);
            }
            at += context.text.point(at, to).1;
            std::mem::swap(current, next);
        }
    }
}
