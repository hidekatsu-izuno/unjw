//! Summaries of verified application methods used by virtual dispatch.
//! Match complete lowered bodies so that a linkage check, monitor, exception
//! handler or extra instruction automatically rules out substitution.

use super::{
    BlockType, Body, Definition, DispatchTarget, HashMap, HeapType, NULL_REF, TAG, Task, W, narrow,
};

// Keep the allowlist and its inverse together. Only non-trapping operations
// on the operand stack are safe here. In particular integer division and
// remainder must retain their Java exception paths and stack frames.
macro_rules! arithmetic {
    ($($op:ident),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        enum Arithmetic { $($op),+ }
        impl Arithmetic {
            fn recognize(op: &W<'_>) -> Option<Self> {
                match op {
                    $(W::$op => Some(Self::$op),)+
                    _ => None,
                }
            }

            fn instruction(self) -> W<'static> {
                match self { $(Self::$op => W::$op,)+ }
            }
        }
    };
}

arithmetic! {
    I32Add, I32Sub, I32Mul, I32And, I32Or, I32Xor, I32Shl, I32ShrS, I32ShrU,
    I64Add, I64Sub, I64Mul, I64And, I64Or, I64Xor, I64Shl, I64ShrS, I64ShrU,
    I32Extend8S, I32Extend16S, I32WrapI64, I64ExtendI32S, I64ExtendI32U,
    F32Add, F32Sub, F32Mul, F32Div, F32Neg, F64Add, F64Sub, F64Mul, F64Div, F64Neg,
    F32ConvertI32S, F32ConvertI64S, F64ConvertI32S, F64ConvertI64S,
    F32DemoteF64, F64PromoteF32, I32TruncSatF32S, I32TruncSatF64S,
    I64TruncSatF32S, I64TruncSatF64S,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Term {
    Int(i32),
    Long(i64),
    Float(u32),
    Double(u64),
    Null,
    Parameter(u32),
    Read(u32, u32),
    Arithmetic(Arithmetic),
    DivideInt,
    RemainderInt,
    MinMax(u32),
}

#[derive(PartialEq, Eq, Hash)]
pub(super) struct Summary(Effect);

#[derive(PartialEq, Eq, Hash)]
enum Effect {
    Empty,
    Single(Term),
    Expression(Box<[Term]>),
    Write {
        owner: u32,
        field: u32,
        descriptor: &'static str,
        argument: u32,
        result: Option<u32>,
    },
}

impl Summary {
    fn recognize(body: &Body, arity: usize, queue: &[Task]) -> Option<Self> {
        let code = body.decoded()?;
        let [
            W::LocalGet(0),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(_),
            W::Throw(TAG),
            W::End,
            operations @ ..,
            W::Return,
            W::Unreachable,
            W::End,
        ] = code
        else {
            return None;
        };
        if body.trace.as_ref()?.entry != 6 || !body.loop_entries.is_empty() {
            return None;
        }
        if operations.is_empty() {
            return Some(Self(Effect::Empty));
        }
        // A setter can return this or an unchanged parameter. Keep both
        // parameter indices in the summary so overrides writing the same
        // field but returning different objects retain distinct cases.
        let (write, result) = match operations {
            [write @ .., W::LocalGet(index)] if (*index as usize) < arity => (write, Some(*index)),
            _ => (operations, None),
        };
        if let [
            W::LocalGet(0),
            W::LocalGet(argument),
            conversion @ ..,
            W::LocalSet(value),
            W::RefCastNonNull(HeapType::Concrete(owner)),
            W::LocalGet(source),
            W::StructSet {
                struct_type_index,
                field_index,
            },
        ] = write
            && (*argument as usize) < arity
            && owner == struct_type_index
            && value == source
            && (*value as usize) >= arity
        {
            let descriptor = match conversion {
                [] => "",
                [W::I32Const(1), W::I32And] => "Z",
                [W::I32Extend8S] => "B",
                [W::I32Const(0xffff), W::I32And] => "C",
                [W::I32Extend16S] => "S",
                _ => return None,
            };
            return Some(Self(Effect::Write {
                owner: *owner,
                field: *field_index,
                descriptor,
                argument: *argument,
                result,
            }));
        }
        // Limit duplication in polymorphic dispatchers. A receiver read costs
        // three instructions and may only cast the already checked receiver.
        const LIMIT: usize = 8;
        if operations.len() > LIMIT {
            return None;
        }
        let mut rest = operations;
        let mut terms = [Term::Null; LIMIT];
        let mut count: usize = 0;
        while let [first, tail @ ..] = rest {
            rest = tail;
            terms[count] = match first {
                W::I32Const(n) => Term::Int(*n),
                W::I64Const(n) => Term::Long(*n),
                W::F32Const(n) => Term::Float(n.bits()),
                W::F64Const(n) => Term::Double(n.bits()),
                W::RefNull(NULL_REF) => Term::Null,
                W::LocalGet(0)
                    if let [
                        W::RefCastNonNull(HeapType::Concrete(owner)),
                        W::StructGet {
                            struct_type_index,
                            field_index,
                        },
                        next @ ..,
                    ] = tail
                        && owner == struct_type_index =>
                {
                    rest = next;
                    Term::Read(*owner, *field_index)
                }
                W::LocalGet(index) if (*index as usize) < arity => Term::Parameter(*index),
                // Positive constant divisors exclude both Wasm traps
                // (zero and signed MIN / -1).
                W::I32DivS if matches!(count.checked_sub(1).map(|i|terms[i]),Some(Term::Int(n)) if n>0) => {
                    Term::DivideInt
                }
                W::I32RemS if matches!(count.checked_sub(1).map(|i|terms[i]),Some(Term::Int(n)) if n!=0) => {
                    Term::RemainderInt
                }
                W::Call(f)
                    if matches!(queue.get(*f as usize),Some(Task::Method(m)) if
                    matches!(m.class.as_str(),"java/lang/Math"|"java/lang/StrictMath") &&
                    matches!(m.name.as_str(),"min"|"max") && matches!(m.descriptor.as_str(),"(II)I"|"(JJ)J")) =>
                {
                    Term::MinMax(*f)
                }
                op => Term::Arithmetic(Arithmetic::recognize(op)?),
            };
            count += 1;
        }
        Some(Self(if count == 1 {
            Effect::Single(terms[0])
        } else {
            Effect::Expression(terms[..count].into())
        }))
    }

    /// The dispatcher already checked the receiver for null. All arguments
    /// were evaluated by its caller, including parameters that are unused.
    pub fn emit(&self, code: &mut Vec<W<'static>>) {
        match &self.0 {
            Effect::Empty => {}
            Effect::Single(term) => term.emit(code),
            Effect::Expression(terms) => {
                for term in terms {
                    term.emit(code);
                }
            }
            &Effect::Write {
                owner,
                field,
                descriptor,
                argument,
                result,
            } => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(owner)),
                    W::LocalGet(argument),
                ]);
                code.extend(narrow(descriptor));
                code.push(W::StructSet {
                    struct_type_index: owner,
                    field_index: field,
                });
                code.extend(result.map(W::LocalGet));
            }
        }
    }
}

impl Term {
    fn emit(self, code: &mut Vec<W<'static>>) {
        match self {
            Self::MinMax(f) => code.push(W::Call(f)),
            Self::DivideInt => code.push(W::I32DivS),
            Self::RemainderInt => code.push(W::I32RemS),
            Self::Arithmetic(op) => code.push(op.instruction()),
            Self::Int(n) => code.push(W::I32Const(n)),
            Self::Long(n) => code.push(W::I64Const(n)),
            Self::Float(n) => code.push(W::F32Const(f32::from_bits(n).into())),
            Self::Double(n) => code.push(W::F64Const(f64::from_bits(n).into())),
            Self::Null => code.push(W::RefNull(NULL_REF)),
            Self::Parameter(index) => code.push(W::LocalGet(index)),
            Self::Read(owner, index) => code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(owner)),
                W::StructGet {
                    struct_type_index: owner,
                    field_index: index,
                },
            ]),
        }
    }
}

// Redirect only dispatch cases, never direct calls or reflection. The
// representative is always expanded in place, so its class and stack
// trace metadata are never substituted for the original method's.
pub(super) struct Summaries {
    representatives: HashMap<u32, u32>,
    bodies: HashMap<u32, Summary>,
}

impl Summaries {
    pub fn collect(queue: &[Task], definitions: &[Definition]) -> Self {
        let mut representatives = HashMap::new();
        let mut unique = HashMap::new();
        for (index, (task, definition)) in queue.iter().zip(definitions).enumerate() {
            if let (Task::Method(_), Definition::Method(signature, body)) = (task, definition)
                && let Some(summary) = Summary::recognize(body, signature.params.len(), queue)
            {
                let index = index as u32;
                let representative = *unique.entry(summary).or_insert(index);
                if representative != index {
                    representatives.insert(index, representative);
                }
            }
        }
        Self {
            representatives,
            bodies: unique
                .into_iter()
                .map(|(body, index)| (index, body))
                .collect(),
        }
    }

    pub fn canonical(&self, target: DispatchTarget) -> DispatchTarget {
        if let DispatchTarget::Method(index) = target
            && let Some(&shared) = self.representatives.get(&index)
        {
            return DispatchTarget::Method(shared);
        }
        target
    }

    pub fn get(&self, target: DispatchTarget) -> Option<&Summary> {
        match target {
            DispatchTarget::Method(index) => self.bodies.get(&index),
            DispatchTarget::Exception(..) | DispatchTarget::ThrowingMethod(..) => None,
        }
    }

    // A small set of disjoint final classes can share one membership
    // branch. Evaluate only total arithmetic expressions: never speculate
    // a receiver field access, user code, write or possible exception.
    pub fn select(
        &self,
        cases: &[(u32, DispatchTarget)],
        mask: u32,
        code: &mut Vec<W<'static>>,
    ) -> Option<()> {
        if !(2..=4).contains(&cases.len()) {
            return None;
        }
        let mut expressions = Vec::new();
        for &(_, target) in cases {
            let summary = self.get(target)?;
            let terms = match &summary.0 {
                Effect::Single(t) => std::slice::from_ref(t),
                Effect::Expression(terms) => terms.as_ref(),
                _ => return None,
            };
            if terms.iter().any(|term| matches!(term, Term::Read(..))) {
                return None;
            }
            expressions.push(summary);
        }
        for (i, &(class, _)) in cases.iter().enumerate() {
            code.extend([W::LocalGet(0), W::RefTestNonNull(HeapType::Concrete(class))]);
            if i != 0 {
                code.extend([W::I32Const(i as i32), W::I32Shl, W::I32Or]);
            }
        }
        code.extend([W::LocalTee(mask), W::If(BlockType::Empty)]);
        for (i, summary) in expressions.iter().enumerate() {
            summary.emit(code);
            if i != 0 {
                code.extend([
                    W::LocalGet(mask),
                    W::I32Const(1 << i),
                    W::I32And,
                    W::I32Eqz,
                    W::Select,
                ]);
            }
        }
        code.extend([W::Return, W::End]);
        Some(())
    }

    pub fn common(
        &self,
        mut cases: impl Iterator<Item = (u32, DispatchTarget)>,
    ) -> Option<&Summary> {
        let first = cases.next()?.1;
        let summary = self.get(first)?;
        cases.all(|(_, target)| target == first).then_some(summary)
    }
}
