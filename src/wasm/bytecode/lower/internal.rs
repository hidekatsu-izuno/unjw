//! Narrow only the direct Wasm entry. The JVM descriptor continues to drive
//! verification, stack maps, diagnostics and ordinary/reflective invocation.
use super::super::language::method_handle::member::{FIND, FIND_CONSTRUCTOR};
use super::*;
use crate::java::classfile::{NATIVE, PRIVATE, STATIC, SYNCHRONIZED};
use std::collections::HashSet;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) struct Reduction {
    pub(in crate::wasm::bytecode) recursive: bool,
    pub(super) forwarded: Option<u32>,
    lookup: Option<Lookup>,
    unused: u32,
    nonnull_slots: u64,
    pub(in crate::wasm::bytecode) discard: bool,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Lookup {
    owner: Hint,
    name: Option<u32>,
}

impl Reduction {
    pub(in crate::wasm::bytecode) fn forwarding(id: u32, unused: u32) -> Self {
        Self {
            recursive: false,
            lookup: None,
            forwarded: Some(id),
            unused,
            nonnull_slots: 0,
            discard: false,
        }
    }

    pub(super) fn analyze<R: Read + Seek>(
        owner: u32,
        method: &MethodRef,
        recursive: bool,
        signature: &Signature,
        drop_width: usize,
        caller: &Frame,
        link: &mut Linker<R>,
    ) -> Option<Self> {
        if signature.params.len() > 32
            || (signature.params.is_empty() && drop_width == 0)
            || method.class != link.classes.name(owner)
            || link.verifies_references_at_runtime(owner)
            || crate::wasm::split::enabled()
        {
            return None;
        }
        let file = link.classes.file(owner)?;
        let helper = file
            .methods
            .iter()
            .find(|m| m.name == method.name && m.descriptor == method.descriptor)?;
        if helper.access & (STATIC | NATIVE | SYNCHRONIZED) != STATIC {
            return None;
        }
        let body = helper.code.as_ref()?;
        // A direct entry has its own task key. Even a non-private wrapper can
        // keep its original ABI and a separate entry for unknown callers.
        if matches!(method.descriptor.as_str(), FIND | FIND_CONSTRUCTOR)
            && body.handlers.is_empty()
            && body.bytes.len() <= 13
            && let Some(owner @ (Hint::ClassLiteral(_) | Hint::ClassByName(_))) =
                caller.hint_from_top(signature.params.len())
            && lookup_wrapper(
                &decode::instructions(&file, &body.bytes).ok()?,
                &method.descriptor,
            )
        {
            let name = match (method.descriptor.as_str(), caller.hint_from_top(2)) {
                (FIND, Some(Hint::StringLiteral(id))) => Some(id),
                _ => None,
            };
            return Some(Self {
                recursive: false,
                lookup: Some(Lookup { owner, name }),
                forwarded: None,
                unused: 0,
                nonnull_slots: 0,
                discard: false,
            });
        }
        if helper.access & PRIVATE == 0 {
            return None;
        }
        if body.bytes.len() > 512 {
            return None;
        }
        // Only a direct self-call can enter here. The invoking frame has
        // already run (or is running) the declaring class initializer.
        // Retain the descriptor and a real Java frame for each recursion.
        if recursive {
            return Some(Self {
                recursive: true,
                lookup: None,
                forwarded: None,
                unused: 0,
                nonnull_slots: 0,
                discard: false,
            });
        }
        let ops = decode::instructions(&file, &body.bytes).ok()?;
        // Keep at most one non-null variant per reduced signature. Only
        // specialize short helpers that actually dereference their arguments.
        let slots = if body.bytes.len() <= 48 && body.handlers.is_empty() {
            Self::proven_slots(signature, &ops, caller)
        } else {
            0
        };
        let mut reduction = Self::from_ops(signature, drop_width, &ops, slots)?;
        // Avoid duplicating a method just because some direct callers pop
        // its result. Decode each declaring class at most once for this test.
        if reduction.discard {
            let consumed = link
                .consumed_results
                .entry(owner)
                .or_insert_with(|| consumed_results(&file));
            if consumed.as_ref().is_none_or(|used| used.contains(method)) {
                reduction.discard = false;
            }
        }
        (reduction.unused != 0 || reduction.discard || slots != 0).then_some(reduction)
    }

    fn proven_slots(signature: &Signature, ops: &[(usize, Op)], caller: &Frame) -> u64 {
        let Some(base) = caller.stack.len().checked_sub(signature.params.len()) else {
            return 0;
        };
        let mut references = 0u64;
        let mut known = 0u64;
        let mut slot = 0;
        for (i, kind) in signature.params.iter().enumerate() {
            if kind.is_reference() {
                references |= 1 << slot;
                if caller.facts.known(base + i + 1) {
                    known |= 1 << slot;
                }
            }
            slot += kind.slots();
        }
        if known == 0 {
            return 0;
        }
        let mut used = 0;
        for pair in ops.windows(2) {
            if let [
                (_, Op::Load(Value::Ref(_), slot)),
                (
                    _,
                    Op::ArrayLength
                    | Op::Field {
                        is_static: false,
                        write: false,
                        ..
                    },
                ),
            ] = pair
                && *slot < 64
            {
                used |= 1u64 << slot;
            }
        }
        used &= references;
        if used & !known == 0 { used } else { 0 }
    }

    pub(super) fn enter(self, frame: &mut Frame) {
        if let Some(lookup) = self.lookup {
            // A runtime-resolved class keeps its original reachability hint.
            // The caller still evaluates the class constant and can fail.
            frame.local_hints.insert(0, lookup.owner);
            if let Some(name) = lookup.name {
                frame.local_hints.insert(1, Hint::StringLiteral(name));
            }
        }
        let mut slots = self.nonnull_slots;
        while slots != 0 {
            frame.facts.locals.insert(slots.trailing_zeros() as u16);
            slots &= slots - 1;
        }
    }

    fn from_ops(
        signature: &Signature,
        drop_width: usize,
        ops: &[(usize, Op)],
        nonnull_slots: u64,
    ) -> Option<Self> {
        // Account for both JVM slots of long/double, including a later store
        // reusing the second half or overwriting it from a preceding slot.
        let mut touched = 0u64;
        for (_, op) in ops {
            let (slot, width) = match op {
                Op::Load(kind, slot) | Op::Store(kind, slot) => (*slot, kind.slots()),
                Op::Increment(slot, _) => (*slot, 1),
                Op::Jsr { .. } | Op::Ret(_) => return None,
                _ => continue,
            };
            if slot < 64 {
                touched |= ((1u64 << width) - 1) << slot;
            }
        }
        let mut unused = 0;
        let mut slot = 0;
        for (i, kind) in signature.params.iter().enumerate() {
            let bits = ((1u64 << kind.slots()) - 1) << slot;
            if touched & bits == 0 {
                unused |= 1 << i;
            }
            slot += kind.slots();
        }
        let discard = signature.result.is_some_and(|v| v.slots() == drop_width);
        (unused != 0 || discard || nonnull_slots != 0).then_some(Self {
            recursive: false,
            lookup: None,
            forwarded: None,
            unused,
            discard,
            nonnull_slots,
        })
    }

    pub(in crate::wasm::bytecode) fn apply(self, signature: &mut Signature) {
        let mut index = 0;
        signature.params.retain(|_| {
            let keep = self.unused & (1 << index) == 0;
            index += 1;
            keep
        });
        if self.discard {
            signature.result = None;
        }
    }

    pub(super) fn remap(self, locals: &mut Locals) {
        locals.indices.retain(|_, index| {
            let bit = 1u32 << *index;
            if self.unused & bit != 0 {
                return false;
            }
            *index -= (self.unused & (bit - 1)).count_ones();
            true
        });
        locals.params -= self.unused.count_ones();
    }

    pub(super) fn arguments(self, params: &[Value], locals: &mut Locals, code: &mut Instructions) {
        if self.unused == 0 {
            return;
        }
        let first = self.unused.trailing_zeros() as usize;
        // Simple producers can disappear without changing instruction offsets.
        // A single Java argument can also be a call or a throwing expression.
        if let Some(start) = code.len().checked_sub(params.len() - first)
            && code[start..].iter().all(pure)
        {
            for (i, op) in code[start..].iter_mut().enumerate() {
                if self.unused & (1 << (first + i)) != 0 {
                    *op = W::Nop;
                }
            }
            return;
        }
        // Save live arguments above the first hole. Everything has already
        // run left to right, including discarded expressions.
        for (i, &kind) in params.iter().enumerate().skip(first).rev() {
            if self.unused & (1 << i) == 0 {
                code.push(W::LocalSet(locals.index(Location::Temporary(i), kind)));
            } else {
                code.push(W::Drop);
            }
        }
        for (i, &kind) in params.iter().enumerate().skip(first) {
            if self.unused & (1 << i) == 0 {
                code.push(W::LocalGet(locals.index(Location::Temporary(i), kind)));
            }
        }
    }
}

fn lookup_wrapper(ops: &[(usize, Op)], descriptor: &str) -> bool {
    let [
        (_, lookup),
        loads @ ..,
        (_, find),
        (_, Op::Return(Some(Value::Ref(_)))),
    ] = ops
    else {
        return false;
    };
    let (arity, names): (usize, &[&str]) = match descriptor {
        FIND_CONSTRUCTOR => (2, &["findConstructor"]),
        FIND => (3, &["findStatic", "findVirtual"]),
        _ => return false,
    };
    loads.len() == arity
        && loads.iter().enumerate().all(
            |(i, (_, op))| matches!(op, Op::Load(Value::Ref(_), slot) if usize::from(*slot) == i),
        )
        && direct_lookup::call(
            lookup,
            "java/lang/invoke/MethodHandles",
            "lookup",
            "()Ljava/lang/invoke/MethodHandles$Lookup;",
            true,
        )
        && names.iter().any(|name| {
            direct_lookup::call(
                find,
                "java/lang/invoke/MethodHandles$Lookup",
                name,
                descriptor,
                false,
            )
        })
}

fn consumed_results(file: &ClassFile) -> Option<HashSet<MethodRef>> {
    let mut used = HashSet::new();
    for method in &file.methods {
        let Some(body) = &method.code else { continue };
        let ops = decode::instructions(file, &body.bytes).ok()?;
        for (pos, (_, op)) in ops.iter().enumerate() {
            let Op::Call {
                kind: CallKind::Static,
                method: callee,
                ..
            } = op
            else {
                continue;
            };
            if callee.class != file.name || callee.descriptor.ends_with(")V") {
                continue;
            }
            let width = if callee.descriptor.ends_with(")J") || callee.descriptor.ends_with(")D") {
                2
            } else {
                1
            };
            if !matches!(ops.get(pos + 1), Some((_, Op::Drop(n))) if *n == width) {
                used.insert(callee.clone());
            }
        }
    }
    Some(used)
}

pub(super) fn pure(op: &W<'_>) -> bool {
    matches!(
        op,
        W::LocalGet(_)
            | W::I32Const(_)
            | W::I64Const(_)
            | W::F32Const(_)
            | W::F64Const(_)
            | W::RefNull(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::{Double, Int, Long};

    #[test]
    fn parameters_follow_java_slots_but_wasm_indices_are_dense() {
        let mut sig = Signature {
            params: vec![Long, Double, Int, Int],
            result: Some(Long),
        };
        let ops = [(0, Op::Load(Int, 4)), (1, Op::Increment(5, 1))];
        let mut locals = Locals::new(&sig);
        let r = Reduction::from_ops(&sig, 2, &ops, 0).unwrap();
        r.remap(&mut locals);
        r.apply(&mut sig);
        assert_eq!(sig.params, [Int, Int]);
        assert_eq!(sig.result, None);
        assert_eq!(locals.index(Location::Java(4), Int), 0);
        assert_eq!(locals.index(Location::Java(5), Int), 1);
        assert_eq!(locals.index(Location::Java(6), Long), 2);
        assert_eq!(locals.params, 2);
    }

    #[test]
    fn overlapping_store_and_wrong_pop_width_cannot_remove_values() {
        let sig = Signature {
            params: vec![Long, Double],
            result: Some(Int),
        };
        assert!(Reduction::from_ops(&sig, 2, &[(0, Op::Store(Long, 1))], 0).is_none());
        assert!(Reduction::from_ops(&sig, 1, &[(0, Op::Ret(2))], 0).is_none());
    }

    #[test]
    fn unused_middle_argument_preserves_calls_and_later_operands() {
        let sig = Signature {
            params: vec![Int, Long, Int],
            result: None,
        };
        let r = Reduction {
            recursive: false,
            lookup: None,
            forwarded: None,
            unused: 2,
            nonnull_slots: 0,
            discard: false,
        };
        let mut locals = Locals::new(&sig);
        let mut code = vec![W::Call(0), W::Call(1), W::LocalGet(2)];
        r.arguments(&sig.params, &mut locals, &mut code);
        assert!(matches!(
            code.as_slice(),
            [
                W::Call(0),
                W::Call(1),
                W::LocalGet(2),
                W::LocalSet(3),
                W::Drop,
                W::LocalGet(3)
            ]
        ));
        let mut code = vec![W::Call(0), W::I64Const(3), W::LocalGet(2)];
        r.arguments(&sig.params, &mut locals, &mut code);
        assert!(matches!(
            code.as_slice(),
            [W::Call(0), W::Nop, W::LocalGet(2)]
        ));
    }
}
