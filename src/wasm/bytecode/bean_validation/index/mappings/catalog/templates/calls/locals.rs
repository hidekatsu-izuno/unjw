//! Resolve XML operands within a basic block. Only immutable parameters
//! and names stored once in a fresh local can survive a control-flow merge.
//! A guard with a single incoming edge needs no merge.
use super::*;

pub(super) struct Locals {
    pub(super) arity: usize,
    pub(super) constants: HashMap<MethodRef, String>,
    current: BTreeMap<u16, Binding>,
    stable: BTreeMap<u16, Binding>,
    single_store: HashSet<u16>,
    entries: HashSet<usize>,
    guards: HashSet<usize>,
    pending: HashMap<usize, BTreeMap<u16, Binding>>,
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
        let mut guards = HashSet::new();
        let mut assigned = HashSet::new();
        let mut single_store = HashSet::new();
        for (pc, op) in ops {
            for target in op.targets() {
                if !entries.insert(target) {
                    guards.remove(&target);
                } else if target > *pc && matches!(op, Op::Branch { .. }) {
                    guards.insert(target);
                }
            }
            if let Op::Store(_, index) | Op::Increment(index, _) = op {
                stable.remove(index);
                // A parameter slot can retain its initial value on another path.
                if usize::from(*index) >= slot {
                    if assigned.insert(*index) && matches!(op, Op::Store(..)) {
                        single_store.insert(*index);
                    } else {
                        single_store.remove(index);
                    }
                }
            }
        }
        for handler in &method.code.as_ref()?.handlers {
            entries.insert(handler.target);
            guards.remove(&handler.target);
        }
        // Only the branch reaches this instruction. In particular, a
        // preceding throw/return cannot supply another value for a reused slot.
        guards.retain(|target| {
            let i = ops.partition_point(|(pc, _)| pc < target);
            i > 0 && matches!(ops[i - 1].1, Op::Throw | Op::Return(_))
        });
        Some(Self {
            arity: current.len(),
            constants: HashMap::new(),
            current,
            stable,
            single_store,
            entries,
            guards,
            pending: HashMap::new(),
            block: 0,
        })
    }

    pub(super) fn value(&self, op: &Op) -> Option<Binding> {
        match op {
            Op::Load(_, local) => Some(
                self.current
                    .get(local)
                    .or_else(|| self.stable.get(local))
                    .cloned()
                    .unwrap_or(Binding::Unknown),
            ),
            Op::Constant(_) | Op::Null => Some(Binding::Unknown),
            Op::Field {
                field,
                is_static: true,
                write: false,
                ..
            }
            | Op::Call {
                kind: decode::CallKind::Static,
                method: field,
                ..
            } => self
                .constants
                .get(field)
                .cloned()
                .or_else(|| literal(op))
                .map(Binding::Literal),
            _ => literal(op).map(Binding::Literal),
        }
    }

    pub(super) fn before<'a>(&mut self, ops: &'a [(usize, Op)], i: usize) -> &'a [(usize, Op)] {
        let (pc, op) = &ops[i];
        if self.entries.contains(pc) || (i > 0 && ops[i - 1].1.ends_block()) {
            self.current = self.pending.remove(pc).unwrap_or_default();
            self.block = i;
        }
        let before = &ops[self.block..i];
        match op {
            Op::Branch { target, .. } if self.guards.contains(target) => {
                // The next instruction starts a fresh block in either case.
                self.pending
                    .insert(*target, std::mem::take(&mut self.current));
            }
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
                    // A single assignment preserves both immutable names and
                    // aliases of incoming arguments across control-flow merges.
                    // A store at a branch target has no preceding stack here.
                    if self.single_store.contains(slot)
                        && (matches!(&value, Binding::Parameter(_) | Binding::ClassName(..))
                            || matches!(&value, Binding::Literal(name) if valid_name(name)))
                    {
                        self.stable.insert(*slot, value);
                    } else {
                        self.current.insert(*slot, value);
                    }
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
