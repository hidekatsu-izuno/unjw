//! Resolve class literals, XML fragments and forwarded parameters only
//! within a basic block. A merge retains just immutable method parameters.
use super::*;

pub(super) struct Locals {
    pub(super) arity: usize,
    current: BTreeMap<u16, Binding>,
    stable: BTreeMap<u16, Binding>,
    entries: HashSet<usize>,
    block: usize,
}

impl Locals {
    pub(super) fn new(method: &Method, ops: &[(usize, Op)]) -> Option<Self> {
        let signature = Signature::parse(&method.descriptor, |_| Ok(0)).ok()?;
        let mut slot = usize::from(method.access & STATIC == 0);
        let mut current = BTreeMap::new();
        for (i, ty) in signature.params.iter().enumerate() {
            current.insert(u16::try_from(slot).ok()?, Binding::Parameter(i));
            slot += ty.slots();
        }
        let mut stable = current.clone();
        let mut entries = HashSet::new();
        for (_, op) in ops {
            entries.extend(op.targets());
            if let Op::Store(_, index) | Op::Increment(index, _) = op {
                stable.remove(index);
            }
        }
        entries.extend(method.code.as_ref()?.handlers.iter().map(|h| h.target));
        Some(Self {
            arity: current.len(),
            current,
            stable,
            entries,
            block: 0,
        })
    }

    pub(super) fn value(&self, op: &Op) -> Option<Binding> {
        match op {
            Op::Load(_, local) => {
                Some(self.current.get(local).cloned().unwrap_or(Binding::Unknown))
            }
            Op::Constant(_) | Op::Null => Some(Binding::Unknown),
            _ => literal(op).map(Binding::Literal),
        }
    }

    pub(super) fn before<'a>(&mut self, ops: &'a [(usize, Op)], i: usize) -> &'a [(usize, Op)] {
        let (pc, op) = &ops[i];
        if self.entries.contains(pc) || (i > 0 && ops[i - 1].1.ends_block()) {
            self.current.clone_from(&self.stable);
            self.block = i;
        }
        let before = &ops[self.block..i];
        match op {
            Op::Store(_, slot) => {
                let mut stack = before;
                let value = match before.last() {
                    Some((pc, Op::InvokeDynamic(_))) => Some(Binding::Result(*pc)),
                    Some((pc, Op::Call { method, .. }))
                        if !class_accessor(method)
                            && method.descriptor.ends_with(")Ljava/lang/String;") =>
                    {
                        Some(Binding::Result(*pc))
                    }
                    _ => operand(&mut stack).and_then(|op| op.binding(self)),
                };
                if let Some(value) = value {
                    self.current.insert(*slot, value);
                } else {
                    self.current.remove(slot);
                }
            }
            Op::Increment(slot, _) => {
                self.current.remove(slot);
            }
            _ => {}
        }
        before
    }
}
