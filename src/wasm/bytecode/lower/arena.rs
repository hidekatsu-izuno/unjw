//! Closed-class linear-memory bump arena with scoped region resets.
//!
//! When a `final` direct subclass of `java/lang/Object` has only primitive and
//! self-reference instance fields, a direct-order trivial constructor, and
//! whole-archive analysis proves that no instance ever escapes to static fields,
//! other classes' fields, arrays, supertypes (`Object`), `Class` literals,
//! reflection, `invokedynamic`, or synchronization, its instances are stored in
//! a private unexported linear memory (`memory 1`) and represented as `i31ref`
//! byte offsets inside `PAYLOAD` (`eqref`, with `ref.null eq` for Java `null`).
//!
//! Because instances can only live on the call stack, any method taking no
//! arena-class parameters and returning no arena class is a strict LIFO region
//! root: it saves `$arena_ptr` on entry and restores it on normal return or
//! exception unwind (`try_table (catch TAG)`). Furthermore, structured loops
//! whose allocated arena classes have all `final` fields and write no arena
//! reference into a local live at loop entry or exit reset `$arena_ptr` at the
//! start of each iteration, keeping working sets L2-cache-resident with zero GC
//! allocations or pauses.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    io::{Read, Seek},
};

use wasm_encoder::{
    AbstractHeapType, BlockType, HeapType, Instruction as W, MemArg, MemArgTarget, ValType,
};

use super::*;
use crate::{
    java::classfile::{
        ABSTRACT, ClassFile, FINAL, INTERFACE, NATIVE, Number, STATIC, SYNCHRONIZED, VOLATILE,
    },
    wasm::bytecode::{
        Body,
        decode::{self, CallKind, Comparison, Op},
        exceptions::{PAYLOAD, TAG},
        link::CONSTRUCTOR,
    },
};

/// Maximum arena linear memory size: 4096 pages = 256 MiB (fits easily in u31).
pub(in crate::wasm::bytecode) const MAX_ARENA_PAGES: u64 = 4096;
/// Initial bump pointer (non-zero so 0 always encodes Java `null` in stored fields).
pub(in crate::wasm::bytecode) const INITIAL_PTR: i32 = 16;
/// Initial capacity in bytes (1 Wasm page = 64 KiB).
pub(in crate::wasm::bytecode) const INITIAL_CAP: i32 = 65536;
/// Memory index reserved for the private arena.
pub(in crate::wasm::bytecode) const ARENA_MEMORY: u32 = 1;

const I31_HEAP: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::I31,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum FieldKind {
    Bool,
    Byte,
    Short,
    Char,
    Int,
    Long,
    Float,
    Double,
    SelfRef,
}

impl FieldKind {
    fn from_descriptor(desc: &str, owner: &str) -> Option<Self> {
        match desc {
            "Z" => Some(Self::Bool),
            "B" => Some(Self::Byte),
            "S" => Some(Self::Short),
            "C" => Some(Self::Char),
            "I" => Some(Self::Int),
            "J" => Some(Self::Long),
            "F" => Some(Self::Float),
            "D" => Some(Self::Double),
            _ => {
                let inner = desc.strip_prefix('L')?.strip_suffix(';')?;
                (inner == owner).then_some(Self::SelfRef)
            }
        }
    }

    fn size_and_align(self) -> (u32, u32) {
        match self {
            Self::Bool | Self::Byte => (1, 0),
            Self::Short | Self::Char => (2, 1),
            Self::Int | Self::Float | Self::SelfRef => (4, 2),
            Self::Long | Self::Double => (8, 3),
        }
    }

    fn value_kind(self) -> Value {
        match self {
            Self::Bool | Self::Byte | Self::Short | Self::Char | Self::Int => Value::Int,
            Self::Long => Value::Long,
            Self::Float => Value::Float,
            Self::Double => Value::Double,
            Self::SelfRef => Value::Ref(OBJECT),
        }
    }

    fn mem_arg(self, offset: u32) -> MemArg {
        let (_, align) = self.size_and_align();
        MemArg {
            offset: u64::from(offset),
            align,
            target: MemArgTarget::Memory(ARENA_MEMORY),
            ordering: None,
        }
    }
}

#[derive(Clone, Debug)]
pub(in crate::wasm::bytecode) struct FieldLayout {
    pub kind: FieldKind,
    pub offset: u32,
}

#[derive(Clone, Debug)]
pub(in crate::wasm::bytecode) struct ClassLayout {
    pub name: String,
    pub ctor_descriptor: String,
    pub size: u32,
    pub all_fields_final: bool,
    pub fields: Vec<FieldLayout>,
}

type MethodKey = (String, String, String);

#[derive(Clone, Debug, Default)]
pub(in crate::wasm::bytecode) struct Plan {
    /// Arena-eligible class name -> layout.
    classes: HashMap<String, ClassLayout>,
    /// Methods that directly or transitively allocate at least one arena class,
    /// mapped to the set of arena class names they may allocate.
    method_allocs: HashMap<MethodKey, BTreeSet<String>>,
}

impl Plan {
    pub(in crate::wasm::bytecode) fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }

    pub(in crate::wasm::bytecode) fn class(&self, name: &str) -> Option<&ClassLayout> {
        self.classes.get(name)
    }

    pub(in crate::wasm::bytecode) fn method_allocates(
        &self,
        class: &str,
        name: &str,
        descriptor: &str,
    ) -> Option<&BTreeSet<String>> {
        self.method_allocs
            .get(&(class.to_owned(), name.to_owned(), descriptor.to_owned()))
    }

    pub(in crate::wasm::bytecode) fn descriptor_mentions_arena(&self, descriptor: &str) -> bool {
        if self.classes.is_empty() {
            return false;
        }
        referenced_classes(descriptor)
            .into_iter()
            .any(|c| self.classes.contains_key(c))
    }

    pub(in crate::wasm::bytecode) fn return_mentions_arena(&self, descriptor: &str) -> bool {
        if self.classes.is_empty() {
            return false;
        }
        let Some((_, ret)) = parse_method_descriptor(descriptor) else {
            return false;
        };
        referenced_classes(ret)
            .into_iter()
            .any(|c| self.classes.contains_key(c))
    }

    /// Whole-archive closed-world analysis.
    pub(in crate::wasm::bytecode) fn analyze<R: Read + Seek>(
        classes: &mut super::super::classes::Classes<R>,
    ) -> Self {
        let names = classes.classpath_class_names();
        if names.is_empty() {
            return Self::default();
        }
        // Pass 1: find structurally eligible closed candidate classes.
        let mut candidates = HashMap::<String, ClassLayout>::new();
        for name in &names {
            let Some(file) = classes.bean_file(name) else {
                continue;
            };
            if let Some(layout) = candidate_layout(&file) {
                candidates.insert(file.name.clone(), layout);
            }
        }
        if candidates.is_empty() {
            return Self::default();
        }

        // Pass 2: verify closed-world non-escape across every class in the archive,
        // and collect direct allocation + call graph edges.
        let mut rejected = HashSet::<String>::new();
        let mut direct_allocs = HashMap::<MethodKey, BTreeSet<String>>::new();
        let mut call_edges = HashMap::<MethodKey, Vec<MethodKey>>::new();

        for name in &names {
            let Some(file) = classes.bean_file(name) else {
                // An unreadable class prevents a closed-world proof.
                return Self::default();
            };
            // A method handle (including a lambda bootstrap argument) can
            // construct a real GC struct or access its fields outside the
            // bytecode allocation rewrite. Keep such classes on the GC heap.
            for index in 1..file.pool_size() {
                if !matches!(file.is_method_handle_constant(index as u16), Ok(true)) {
                    continue;
                }
                let Ok(handle) = file.method_handle(index as u16) else {
                    return Self::default();
                };
                let target = handle.target;
                if candidates.contains_key(&target.class) {
                    rejected.insert(target.class);
                }
                for name in referenced_classes(&target.descriptor) {
                    if candidates.contains_key(name) {
                        rejected.insert(name.to_owned());
                    }
                }
            }
            // Reject any candidate referenced in another class's field or a static field.
            for field in &file.fields {
                let is_self_instance =
                    candidates.contains_key(&file.name) && (field.access & STATIC == 0);
                if !is_self_instance {
                    for mentioned in referenced_classes(&field.descriptor) {
                        if candidates.contains_key(mentioned) {
                            rejected.insert(mentioned.to_owned());
                        }
                    }
                }
            }
            if let Some(sup) = &file.super_class
                && candidates.contains_key(sup)
            {
                rejected.insert(sup.clone());
            }
            for method in &file.methods {
                // Skip verified trivial constructors of candidate classes themselves.
                if let Some(layout) = candidates.get(&file.name)
                    && method.name == CONSTRUCTOR
                    && method.descriptor == layout.ctor_descriptor
                {
                    continue;
                }
                let Some(code) = method.code.as_ref() else {
                    for mentioned in referenced_classes(&method.descriptor) {
                        if candidates.contains_key(mentioned) {
                            rejected.insert(mentioned.to_owned());
                        }
                    }
                    continue;
                };
                let Ok(ops) = decode::instructions(&file, &code.bytes) else {
                    // Even a method with a primitive-only signature can store
                    // candidate instances into Object fields or start threads.
                    return Self::default();
                };
                // Disable arena if the archive starts Java threads (fibers would interleave globals)
                // or defines classes dynamically at runtime.
                for (_, op) in &ops {
                    if let Op::Call { method: callee, .. } = op
                        && ((callee.class == "java/lang/Thread"
                            && matches!(
                                callee.name.as_str(),
                                "start" | "startVirtualThread" | "ofVirtual" | "ofPlatform"
                            ))
                            || matches!(callee.name.as_str(), "defineClass" | "defineHiddenClass"))
                    {
                        return Self::default();
                    }
                }

                // Quick check: does this method touch any candidate at all?
                if !method_mentions_any_candidate(&file.name, &method.descriptor, &ops, &candidates)
                {
                    continue;
                }

                let key = (
                    file.name.clone(),
                    method.name.clone(),
                    method.descriptor.clone(),
                );
                inspect_method(
                    &file,
                    method,
                    code,
                    &ops,
                    &candidates,
                    &mut rejected,
                    &mut direct_allocs,
                    &mut call_edges,
                    key,
                );
            }
        }

        for bad in &rejected {
            candidates.remove(bad);
        }
        if candidates.is_empty() {
            return Self::default();
        }
        // Filter direct_allocs to surviving candidates only.
        for allocs in direct_allocs.values_mut() {
            allocs.retain(|c| candidates.contains_key(c));
        }
        direct_allocs.retain(|_, v| !v.is_empty());

        // Fixed-point propagation of transitive allocations along call_edges.
        let mut method_allocs = direct_allocs;
        let mut changed = true;
        while changed {
            changed = false;
            for (caller, callees) in &call_edges {
                let mut added = Vec::new();
                for callee in callees {
                    if let Some(callee_allocs) = method_allocs.get(callee) {
                        for c in callee_allocs {
                            if !method_allocs
                                .get(caller)
                                .is_some_and(|existing| existing.contains(c))
                            {
                                added.push(c.clone());
                            }
                        }
                    }
                }
                if !added.is_empty() {
                    let entry = method_allocs.entry(caller.clone()).or_default();
                    for c in added {
                        entry.insert(c);
                    }
                    changed = true;
                }
            }
        }

        Self {
            classes: candidates,
            method_allocs,
        }
    }
}

fn referenced_classes(descriptor: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = descriptor;
    while let Some(pos) = rest.find('L') {
        rest = &rest[pos + 1..];
        let Some(end) = rest.find(';') else {
            break;
        };
        out.push(&rest[..end]);
        rest = &rest[end + 1..];
    }
    out
}

fn candidate_layout(file: &ClassFile) -> Option<ClassLayout> {
    if file.access & FINAL == 0
        || file.access & (INTERFACE | ABSTRACT) != 0
        || file.super_class.as_deref() != Some("java/lang/Object")
        || !file.interfaces.is_empty()
    {
        return None;
    }
    if file.fields.is_empty()
        || file
            .fields
            .iter()
            .any(|f| f.access & (STATIC | VOLATILE) != 0)
    {
        return None;
    }
    // Require no <clinit>, finalize, synchronized, native, or Object overrides,
    // and exactly one constructor.
    let mut ctor = None;
    for method in &file.methods {
        if method.access & (SYNCHRONIZED | NATIVE) != 0 {
            return None;
        }
        if matches!(
            method.name.as_str(),
            "<clinit>" | "finalize" | "toString" | "equals" | "hashCode" | "clone"
        ) {
            return None;
        }
        if method.name == CONSTRUCTOR {
            if ctor.is_some() {
                return None;
            }
            ctor = Some(method);
        }
    }
    let ctor = ctor?;
    if ctor.access & STATIC != 0 {
        return None;
    }
    let body = ctor.code.as_ref()?;
    if !body.handlers.is_empty() {
        return None;
    }
    let ops = decode::instructions(file, &body.bytes).ok()?;
    let expected_len = 2 + file.fields.len() * 3 + 1;
    if ops.len() != expected_len {
        return None;
    }
    let [
        (_, Op::Load(Value::Ref(_), 0)),
        (
            _,
            Op::Call {
                kind: CallKind::Special,
                method: super_ctor,
                interface: false,
                ..
            },
        ),
        rest @ ..,
        (_, Op::Return(None)),
    ] = ops.as_slice()
    else {
        return None;
    };
    if super_ctor.class != "java/lang/Object"
        || super_ctor.name != CONSTRUCTOR
        || super_ctor.descriptor != "()V"
    {
        return None;
    }

    let mut has_self_ref = false;
    let mut fields = Vec::with_capacity(file.fields.len());
    let mut offset = 0u32;
    let mut expected_desc = String::from("(");
    let mut next_slot = 1u16;
    let all_fields_final = file.fields.iter().all(|f| f.access & FINAL != 0);

    for (idx, field) in file.fields.iter().enumerate() {
        let kind = FieldKind::from_descriptor(&field.descriptor, &file.name)?;
        if kind == FieldKind::SelfRef {
            has_self_ref = true;
        }
        let [
            (_, Op::Load(Value::Ref(_), 0)),
            (_, Op::Load(load_kind, slot)),
            (
                _,
                Op::Field {
                    field: put_field,
                    write: true,
                    is_static: false,
                    ..
                },
            ),
        ] = &rest[idx * 3..idx * 3 + 3]
        else {
            return None;
        };
        if *slot != next_slot
            || put_field.class != file.name
            || put_field.name != field.name
            || put_field.descriptor != field.descriptor
            || *load_kind != kind.value_kind()
        {
            return None;
        }
        let (fsize, align_log2) = kind.size_and_align();
        let align = 1u32 << align_log2;
        offset = (offset + align - 1) & !(align - 1);
        fields.push(FieldLayout { kind, offset });
        offset += fsize;
        expected_desc.push_str(&field.descriptor);
        next_slot += kind.value_kind().slots() as u16;
    }
    expected_desc.push_str(")V");
    if !has_self_ref || ctor.descriptor != expected_desc {
        return None;
    }
    let size = ((offset + 7) & !7).max(8);
    Some(ClassLayout {
        name: file.name.clone(),
        ctor_descriptor: expected_desc,
        size,
        all_fields_final,
        fields,
    })
}

fn method_mentions_any_candidate(
    owner: &str,
    descriptor: &str,
    ops: &[(usize, Op)],
    candidates: &HashMap<String, ClassLayout>,
) -> bool {
    if candidates.contains_key(owner)
        || referenced_classes(descriptor)
            .into_iter()
            .any(|c| candidates.contains_key(c))
    {
        return true;
    }
    for (_, op) in ops {
        match op {
            Op::New { name, .. } | Op::Cast { class: name, .. } | Op::ClassLiteral { name, .. } => {
                if candidates.contains_key(name)
                    || referenced_classes(name)
                        .into_iter()
                        .any(|c| candidates.contains_key(c))
                {
                    return true;
                }
            }
            Op::NewReferenceArray { component, .. } | Op::MultiArray { class: component, .. } => {
                if candidates.contains_key(component)
                    || referenced_classes(component)
                        .into_iter()
                        .any(|c| candidates.contains_key(c))
                {
                    return true;
                }
            }
            Op::MethodTypeLiteral(_, desc) => {
                if referenced_classes(desc)
                    .into_iter()
                    .any(|c| candidates.contains_key(c))
                {
                    return true;
                }
            }
            Op::Field { field, .. } => {
                if candidates.contains_key(&field.class)
                    || referenced_classes(&field.descriptor)
                        .into_iter()
                        .any(|c| candidates.contains_key(c))
                {
                    return true;
                }
            }
            Op::Call { method, .. } => {
                if candidates.contains_key(&method.class)
                    || referenced_classes(&method.descriptor)
                        .into_iter()
                        .any(|c| candidates.contains_key(c))
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Abstract value lattice for closed-world escape analysis inside one method.
#[derive(Clone, Debug, Eq, PartialEq)]
enum AbsVal {
    Bottom,
    Other,
    Null,
    Cand(String),
    UninitCand(String, usize),
    /// Local slot merged a candidate with an incompatible type; only rejects if loaded.
    Ambiguous(Vec<String>),
}

impl AbsVal {
    fn is_cand(&self) -> Option<&str> {
        match self {
            Self::Cand(c) | Self::UninitCand(c, _) => Some(c.as_str()),
            _ => None,
        }
    }

    fn reject_if_cand(&self, rejected: &mut HashSet<String>) {
        match self {
            Self::Cand(c) | Self::UninitCand(c, _) => {
                rejected.insert(c.clone());
            }
            Self::Ambiguous(cs) => {
                for c in cs {
                    rejected.insert(c.clone());
                }
            }
            _ => {}
        }
    }

    fn merge_local(&self, other: &Self) -> Self {
        if self == other {
            return self.clone();
        }
        match (self, other) {
            (Self::Bottom, x) | (x, Self::Bottom) => x.clone(),
            (Self::Null, Self::Cand(c)) | (Self::Cand(c), Self::Null) => Self::Cand(c.clone()),
            (Self::Null, Self::Other) | (Self::Other, Self::Null) => Self::Other,
            (a, b) => {
                let mut set = Vec::new();
                for v in [a, b] {
                    match v {
                        Self::Cand(c) | Self::UninitCand(c, _) => {
                            if !set.contains(c) {
                                set.push(c.clone());
                            }
                        }
                        Self::Ambiguous(cs) => {
                            for c in cs {
                                if !set.contains(c) {
                                    set.push(c.clone());
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if set.is_empty() {
                    Self::Other
                } else {
                    set.sort();
                    Self::Ambiguous(set)
                }
            }
        }
    }

    fn merge_stack(&self, other: &Self, rejected: &mut HashSet<String>) -> Self {
        let merged = self.merge_local(other);
        if let Self::Ambiguous(cs) = &merged {
            for c in cs {
                rejected.insert(c.clone());
            }
        }
        merged
    }
}

fn parse_method_descriptor(desc: &str) -> Option<(Vec<&str>, &str)> {
    let rest = desc.strip_prefix('(')?;
    let close = rest.find(')')?;
    let mut params = Vec::new();
    let mut s = &rest[..close];
    while !s.is_empty() {
        let start = s;
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() && bytes[i] == b'[' {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        if bytes[i] == b'L' {
            let semi = s[i..].find(';')?;
            let end = i + semi + 1;
            params.push(&start[..end]);
            s = &s[end..];
        } else {
            params.push(&start[..i + 1]);
            s = &s[i + 1..];
        }
    }
    Some((params, &rest[close + 1..]))
}

fn descriptor_slots(desc: &str) -> u8 {
    match desc {
        "J" | "D" => 2,
        _ => 1,
    }
}

fn descriptor_abs(desc: &str, candidates: &HashMap<String, ClassLayout>) -> AbsVal {
    if let Some(inner) = desc.strip_prefix('L').and_then(|s| s.strip_suffix(';'))
        && candidates.contains_key(inner)
    {
        return AbsVal::Cand(inner.to_owned());
    }
    AbsVal::Other
}

fn exact_cand_descriptor(desc: &str, cand: &str) -> bool {
    desc.strip_prefix('L').and_then(|s| s.strip_suffix(';')) == Some(cand)
}

#[allow(clippy::too_many_arguments)]
fn inspect_method(
    file: &ClassFile,
    method: &crate::java::classfile::Method,
    code: &crate::java::classfile::Code,
    ops: &[(usize, Op)],
    candidates: &HashMap<String, ClassLayout>,
    rejected: &mut HashSet<String>,
    direct_allocs: &mut HashMap<MethodKey, BTreeSet<String>>,
    call_edges: &mut HashMap<MethodKey, Vec<MethodKey>>,
    key: MethodKey,
) {
    let reject_all_touched = |rejected: &mut HashSet<String>| {
        if candidates.contains_key(&file.name) {
            rejected.insert(file.name.clone());
        }
        for c in referenced_classes(&method.descriptor) {
            if candidates.contains_key(c) {
                rejected.insert(c.to_owned());
            }
        }
        for (_, op) in ops {
            match op {
                Op::New { name, .. }
                | Op::Cast { class: name, .. }
                | Op::ClassLiteral { name, .. } => {
                    if candidates.contains_key(name) {
                        rejected.insert(name.clone());
                    }
                    for c in referenced_classes(name) {
                        if candidates.contains_key(c) {
                            rejected.insert(c.to_owned());
                        }
                    }
                }
                Op::Field { field, .. } => {
                    if candidates.contains_key(&field.class) {
                        rejected.insert(field.class.clone());
                    }
                    for c in referenced_classes(&field.descriptor) {
                        if candidates.contains_key(c) {
                            rejected.insert(c.to_owned());
                        }
                    }
                }
                Op::Call { method: callee, .. } => {
                    if candidates.contains_key(&callee.class) {
                        rejected.insert(callee.class.clone());
                    }
                    for c in referenced_classes(&callee.descriptor) {
                        if candidates.contains_key(c) {
                            rejected.insert(c.to_owned());
                        }
                    }
                }
                _ => {}
            }
        }
    };

    // Quick syntactic rejections independent of flow.
    for (_, op) in ops {
        match op {
            Op::Jsr { .. } | Op::Ret(_) | Op::EnterSubroutine { .. } => {
                reject_all_touched(rejected);
                return;
            }
            Op::NewReferenceArray { component, .. } | Op::MultiArray { class: component, .. } => {
                if candidates.contains_key(component) {
                    rejected.insert(component.clone());
                }
                for c in referenced_classes(component) {
                    if candidates.contains_key(c) {
                        rejected.insert(c.to_owned());
                    }
                }
            }
            Op::ClassLiteral { name, .. } => {
                if candidates.contains_key(name) {
                    rejected.insert(name.clone());
                }
                for c in referenced_classes(name) {
                    if candidates.contains_key(c) {
                        rejected.insert(c.to_owned());
                    }
                }
            }
            Op::MethodTypeLiteral(_, desc) => {
                for c in referenced_classes(desc) {
                    if candidates.contains_key(c) {
                        rejected.insert(c.to_owned());
                    }
                }
            }
            Op::Cast { class, .. } => {
                if candidates.contains_key(class) {
                    rejected.insert(class.clone());
                }
            }
            _ => {}
        }
    }

    let Some((params, ret_desc)) = parse_method_descriptor(&method.descriptor) else {
        reject_all_touched(rejected);
        return;
    };

    // Build basic block leaders (same boundaries as lower.rs).
    let mut leaders_set = BTreeSet::from([0usize]);
    for handler in &code.handlers {
        leaders_set.insert(handler.start);
        leaders_set.insert(handler.target);
        if handler.end < code.bytes.len() {
            leaders_set.insert(handler.end);
        }
    }
    for (idx, (_, op)) in ops.iter().enumerate() {
        for target in op.targets() {
            leaders_set.insert(target);
        }
        if op.ends_block()
            && let Some((next_pc, _)) = ops.get(idx + 1)
        {
            leaders_set.insert(*next_pc);
        }
    }
    let leaders: Vec<usize> = leaders_set.into_iter().collect();
    let pc_to_block: HashMap<usize, usize> = leaders
        .iter()
        .enumerate()
        .map(|(b, &pc)| (pc, b))
        .collect();
    let mut starts = Vec::with_capacity(leaders.len());
    for &pc in &leaders {
        let Ok(idx) = ops.binary_search_by_key(&pc, |(p, _)| *p) else {
            reject_all_touched(rejected);
            return;
        };
        starts.push(idx);
    }

    // Initialize entry frame: non-parameter slots start as Bottom (unassigned).
    let num_locals = usize::from(code.max_locals).max(params.len() * 2 + 2);
    let mut init_locals = vec![AbsVal::Bottom; num_locals];
    let mut slot = 0usize;
    if method.access & STATIC == 0 {
        init_locals[0] = if candidates.contains_key(&file.name) {
            AbsVal::Cand(file.name.clone())
        } else {
            AbsVal::Other
        };
        slot = 1;
    }
    for p in &params {
        if slot < init_locals.len() {
            init_locals[slot] = descriptor_abs(p, candidates);
        }
        slot += usize::from(descriptor_slots(p));
    }

    #[derive(Clone, Eq, PartialEq)]
    struct BlockState {
        locals: Vec<AbsVal>,
        stack: Vec<(AbsVal, u8)>,
    }

    let mut entry_states: Vec<Option<BlockState>> = vec![None; leaders.len()];
    entry_states[0] = Some(BlockState {
        locals: init_locals,
        stack: Vec::new(),
    });
    let mut worklist = VecDeque::new();
    worklist.push_back(0usize);

    let merge_into = |target_block: usize,
                      incoming: &BlockState,
                      entry_states: &mut [Option<BlockState>],
                      worklist: &mut VecDeque<usize>,
                      rejected: &mut HashSet<String>| {
        match &mut entry_states[target_block] {
            None => {
                entry_states[target_block] = Some(incoming.clone());
                worklist.push_back(target_block);
            }
            Some(existing) => {
                let mut changed = false;
                for (dst, src) in existing.locals.iter_mut().zip(&incoming.locals) {
                    let merged = dst.merge_local(src);
                    if merged != *dst {
                        *dst = merged;
                        changed = true;
                    }
                }
                if existing.stack.len() == incoming.stack.len() {
                    for ((dst, _), (src, _)) in existing.stack.iter_mut().zip(&incoming.stack) {
                        let merged = dst.merge_stack(src, rejected);
                        if merged != *dst {
                            *dst = merged;
                            changed = true;
                        }
                    }
                } else {
                    for (v, _) in existing.stack.iter().chain(&incoming.stack) {
                        v.reject_if_cand(rejected);
                    }
                }
                if changed {
                    worklist.push_back(target_block);
                }
            }
        }
    };

    while let Some(block) = worklist.pop_front() {
        let Some(mut state) = entry_states[block].clone() else {
            continue;
        };
        let start = starts[block];
        let end = starts.get(block + 1).copied().unwrap_or(ops.len());
        let mut pending_news: Vec<(usize, String, usize)> = Vec::new();
        let mut aborted = false;

        for (rel_pos, (pc, op)) in ops[start..end].iter().enumerate() {
            // Propagate locals to any active exception handler at this instruction.
            for handler in &code.handlers {
                if (handler.start..handler.end).contains(pc)
                    && let Some(&target_block) = pc_to_block.get(&handler.target)
                {
                    let h_state = BlockState {
                        locals: state.locals.clone(),
                        stack: vec![(AbsVal::Other, 1)],
                    };
                    merge_into(target_block, &h_state, &mut entry_states, &mut worklist, rejected);
                }
            }

            let pop1 = |stack: &mut Vec<(AbsVal, u8)>| {
                stack.pop().map_or(AbsVal::Other, |(v, _)| v)
            };
            match op {
                Op::Nop | Op::Increment(_, _) | Op::Jump(_) => {}
                Op::Null => state.stack.push((AbsVal::Null, 1)),
                Op::Constant(num) => {
                    let w = match num {
                        Number::Long(_) | Number::Double(_) => 2,
                        _ => 1,
                    };
                    state.stack.push((AbsVal::Other, w));
                }
                Op::String(_)
                | Op::ClassLiteral { .. }
                | Op::MethodHandleLiteral(_)
                | Op::MethodTypeLiteral(_, _)
                | Op::DynamicConstant(_) => state.stack.push((AbsVal::Other, 1)),
                Op::Load(kind, slot) => {
                    let s = usize::from(*slot);
                    let v = if kind.is_reference() {
                        let loaded = state.locals.get(s).cloned().unwrap_or(AbsVal::Other);
                        if let AbsVal::Ambiguous(ref cs) = loaded {
                            for c in cs {
                                rejected.insert(c.clone());
                            }
                            AbsVal::Other
                        } else {
                            loaded
                        }
                    } else {
                        AbsVal::Other
                    };
                    state.stack.push((v, kind.slots() as u8));
                }
                Op::Store(kind, slot) => {
                    let v = pop1(&mut state.stack);
                    let s = usize::from(*slot);
                    if s < state.locals.len() {
                        state.locals[s] = if kind.is_reference() { v } else { AbsVal::Other };
                    }
                }
                Op::Drop(width) => {
                    let mut rem = *width;
                    while rem > 0 {
                        let Some((v, w)) = state.stack.pop() else {
                            break;
                        };
                        if let AbsVal::UninitCand(c, _) = v {
                            rejected.insert(c);
                        }
                        rem = rem.saturating_sub(usize::from(w));
                    }
                }
                Op::Duplicate { width, beneath } => {
                    if *width == 1 && *beneath == 0 {
                        let top = state.stack.last().cloned().unwrap_or((AbsVal::Other, 1));
                        state.stack.push(top);
                    } else {
                        // Conservative: reject any candidate value involved in complex dup.
                        let total_slots = *width + *beneath;
                        let mut seen = 0usize;
                        for (v, w) in state.stack.iter().rev() {
                            if let Some(c) = v.is_cand() {
                                rejected.insert(c.to_owned());
                            }
                            seen += usize::from(*w);
                            if seen >= total_slots {
                                break;
                            }
                        }
                        // Preserve approximate stack height for non-candidate slots.
                        let mut dup_slots = *width;
                        let mut copied = Vec::new();
                        for &(ref v, w) in state.stack.iter().rev() {
                            if dup_slots == 0 {
                                break;
                            }
                            copied.push((v.clone(), w));
                            dup_slots = dup_slots.saturating_sub(usize::from(w));
                        }
                        copied.reverse();
                        state.stack.extend(copied);
                    }
                }
                Op::Swap => {
                    let len = state.stack.len();
                    if len >= 2 {
                        state.stack.swap(len - 1, len - 2);
                    }
                }
                Op::New { name, .. } => {
                    if candidates.contains_key(name) {
                        direct_allocs
                            .entry(key.clone())
                            .or_default()
                            .insert(name.clone());
                        let next_is_dup = rel_pos + 1 < end - start
                            && matches!(
                                ops[start + rel_pos + 1].1,
                                Op::Duplicate {
                                    width: 1,
                                    beneath: 0
                                }
                            );
                        if !next_is_dup {
                            rejected.insert(name.clone());
                        } else {
                            pending_news.push((*pc, name.clone(), state.stack.len()));
                        }
                        state.stack.push((AbsVal::UninitCand(name.clone(), *pc), 1));
                    } else {
                        state.stack.push((AbsVal::Other, 1));
                    }
                }
                Op::NewArray(_) | Op::NewReferenceArray { .. } => {
                    pop1(&mut state.stack);
                    state.stack.push((AbsVal::Other, 1));
                }
                Op::MultiArray { dimensions, .. } => {
                    for _ in 0..*dimensions {
                        pop1(&mut state.stack);
                    }
                    state.stack.push((AbsVal::Other, 1));
                }
                Op::ArrayLength => {
                    let v = pop1(&mut state.stack);
                    if let Some(c) = v.is_cand() {
                        rejected.insert(c.to_owned());
                    }
                    state.stack.push((AbsVal::Other, 1));
                }
                Op::ArrayAccess { element, write } => {
                    if *write {
                        let val = pop1(&mut state.stack);
                        let _idx = pop1(&mut state.stack);
                        let arr = pop1(&mut state.stack);
                        if let Some(c) = val.is_cand() {
                            rejected.insert(c.to_owned());
                        }
                        if let Some(c) = arr.is_cand() {
                            rejected.insert(c.to_owned());
                        }
                    } else {
                        let _idx = pop1(&mut state.stack);
                        let arr = pop1(&mut state.stack);
                        if let Some(c) = arr.is_cand() {
                            rejected.insert(c.to_owned());
                        }
                        let w = match element {
                            Element::Primitive(b'J' | b'D') => 2,
                            _ => 1,
                        };
                        state.stack.push((AbsVal::Other, w));
                    }
                }
                Op::Field {
                    field,
                    write,
                    is_static,
                    ..
                } => {
                    if *write {
                        let val = pop1(&mut state.stack);
                        if !*is_static {
                            let recv = pop1(&mut state.stack);
                            if let Some(c) = val.is_cand()
                                && (field.class != c
                                    || !exact_cand_descriptor(&field.descriptor, c))
                            {
                                rejected.insert(c.to_owned());
                            }
                            if let Some(c) = recv.is_cand()
                                && field.class != c
                            {
                                rejected.insert(c.to_owned());
                            }
                        } else if let Some(c) = val.is_cand() {
                            rejected.insert(c.to_owned());
                        }
                    } else {
                        if !*is_static {
                            let recv = pop1(&mut state.stack);
                            if let Some(c) = recv.is_cand()
                                && field.class != c
                            {
                                rejected.insert(c.to_owned());
                            }
                        }
                        state.stack.push((
                            descriptor_abs(&field.descriptor, candidates),
                            descriptor_slots(&field.descriptor),
                        ));
                    }
                }
                Op::Call {
                    kind,
                    method: callee,
                    ..
                } => {
                    let Some((c_params, c_ret)) = parse_method_descriptor(&callee.descriptor) else {
                        reject_all_touched(rejected);
                        aborted = true;
                        break;
                    };
                    let mut arg_vals = Vec::with_capacity(c_params.len());
                    for _ in 0..c_params.len() {
                        arg_vals.push(pop1(&mut state.stack));
                    }
                    arg_vals.reverse();
                    for (val, &p_desc) in arg_vals.iter().zip(&c_params) {
                        if let Some(c) = val.is_cand()
                            && !exact_cand_descriptor(p_desc, c)
                        {
                            rejected.insert(c.to_owned());
                        }
                    }
                    if !matches!(kind, CallKind::Static) {
                        let recv = pop1(&mut state.stack);
                        match &recv {
                            AbsVal::UninitCand(c, alloc_pc) => {
                                let matched = matches!(kind, CallKind::Special)
                                    && callee.class == *c
                                    && callee.name == CONSTRUCTOR
                                    && pending_news.last().is_some_and(|(p, cn, base)| {
                                        p == alloc_pc
                                            && cn == c
                                            && state.stack.len() == *base + 1
                                            && state.stack[*base].0
                                                == AbsVal::UninitCand(c.clone(), *p)
                                    });
                                if matched {
                                    let (_, cn, base) = pending_news.pop().unwrap();
                                    state.stack[base] = (AbsVal::Cand(cn), 1);
                                } else {
                                    rejected.insert(c.clone());
                                }
                            }
                            AbsVal::Cand(c) => {
                                if callee.class != *c {
                                    rejected.insert(c.clone());
                                }
                            }
                            _ => {}
                        }
                    }
                    // Record call edge for transitive allocation propagation.
                    if candidates.contains_key(&callee.class)
                        || referenced_classes(&callee.descriptor)
                            .into_iter()
                            .any(|c| candidates.contains_key(c))
                    {
                        call_edges.entry(key.clone()).or_default().push((
                            callee.class.clone(),
                            callee.name.clone(),
                            callee.descriptor.clone(),
                        ));
                    }
                    if c_ret != "V" {
                        state.stack.push((
                            descriptor_abs(c_ret, candidates),
                            descriptor_slots(c_ret),
                        ));
                    }
                }
                Op::InvokeDynamic(index) => {
                    if let Ok(site) = file.dynamic_call(*index)
                        && let Some((c_params, c_ret)) = parse_method_descriptor(&site.descriptor)
                    {
                        for c in referenced_classes(&site.descriptor) {
                            if candidates.contains_key(c) {
                                rejected.insert(c.to_owned());
                            }
                        }
                        for _ in 0..c_params.len() {
                            let val = pop1(&mut state.stack);
                            if let Some(c) = val.is_cand() {
                                rejected.insert(c.to_owned());
                            }
                        }
                        if c_ret != "V" {
                            state
                                .stack
                                .push((AbsVal::Other, descriptor_slots(c_ret)));
                        }
                    } else {
                        for (v, _) in &state.stack {
                            if let Some(c) = v.is_cand() {
                                rejected.insert(c.to_owned());
                            }
                        }
                        for v in &state.locals {
                            if let Some(c) = v.is_cand() {
                                rejected.insert(c.to_owned());
                            }
                        }
                        reject_all_touched(rejected);
                        aborted = true;
                        break;
                    }
                }
                Op::Monitor(_) | Op::Throw => {
                    let v = pop1(&mut state.stack);
                    if let Some(c) = v.is_cand() {
                        rejected.insert(c.to_owned());
                    }
                }
                Op::Cast { .. } => {
                    let v = pop1(&mut state.stack);
                    if let Some(c) = v.is_cand() {
                        rejected.insert(c.to_owned());
                    }
                    state.stack.push((AbsVal::Other, 1));
                }
                Op::Divide { value, .. } => {
                    pop1(&mut state.stack);
                    pop1(&mut state.stack);
                    state.stack.push((AbsVal::Other, value.slots() as u8));
                }
                Op::Numeric { right, output, .. } => {
                    pop1(&mut state.stack);
                    if right.is_some() {
                        pop1(&mut state.stack);
                    }
                    state.stack.push((AbsVal::Other, output.slots() as u8));
                }
                Op::Compare(_, _) => {
                    pop1(&mut state.stack);
                    pop1(&mut state.stack);
                    state.stack.push((AbsVal::Other, 1));
                }
                Op::Branch { comparison, .. } => {
                    let unary = matches!(
                        comparison,
                        Comparison::Int { unary: true, .. }
                            | Comparison::Reference { unary: true, .. }
                    );
                    pop1(&mut state.stack);
                    if !unary {
                        pop1(&mut state.stack);
                    }
                }
                Op::Switch(_) => {
                    pop1(&mut state.stack);
                }
                Op::Return(Some(_)) => {
                    let v = pop1(&mut state.stack);
                    if let Some(c) = v.is_cand()
                        && !exact_cand_descriptor(ret_desc, c)
                    {
                        rejected.insert(c.to_owned());
                    }
                }
                Op::Return(None) => {}
                Op::Jsr { .. } | Op::Ret(_) | Op::EnterSubroutine { .. } => {}
            }
        }
        if aborted {
            break;
        }
        // Any uninitialized candidate still pending at block end means `new` and `<init>`
        // spanned multiple blocks -> reject.
        for (_, c, _) in pending_news {
            rejected.insert(c);
        }
        for (v, _) in &state.stack {
            if let AbsVal::UninitCand(c, _) = v {
                rejected.insert(c.clone());
            }
        }

        // Propagate to successors.
        let (_, last_op) = &ops[end - 1];
        for target_pc in last_op.targets() {
            if let Some(&target_block) = pc_to_block.get(&target_pc) {
                merge_into(target_block, &state, &mut entry_states, &mut worklist, rejected);
            }
        }
        let falls_through = !matches!(
            last_op,
            Op::Jump(_) | Op::Return(_) | Op::Throw | Op::Switch(_)
        );
        if falls_through && block + 1 < leaders.len() {
            merge_into(block + 1, &state, &mut entry_states, &mut worklist, rejected);
        }
    }
}

/// Emit the shared `$arena_grow(needed: i32) -> ()` helper function.
pub(in crate::wasm::bytecode) fn emit_grow(cap_global: u32, oom_class: u32) -> (Signature, Body) {
    let needed = 0u32;
    let needed_pages = 1u32;
    let cur_pages = 2u32;
    let target_pages = 3u32;
    let max_pages = MAX_ARENA_PAGES as i32;

    let code = vec![
        // Guard against signed overflow / negative size.
        W::LocalGet(needed),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::StructNewDefault(oom_class),
        W::Throw(TAG),
        W::End,
        W::LocalGet(needed),
        W::I32Const(65535),
        W::I32Add,
        W::I32Const(16),
        W::I32ShrU,
        W::LocalTee(needed_pages),
        W::I32Const(max_pages),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::StructNewDefault(oom_class),
        W::Throw(TAG),
        W::End,
        W::MemorySize(ARENA_MEMORY),
        W::LocalSet(cur_pages),
        // target_pages = max(needed_pages, cur_pages * 2)
        W::LocalGet(cur_pages),
        W::I32Const(1),
        W::I32Shl,
        W::LocalTee(target_pages),
        W::LocalGet(needed_pages),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(needed_pages),
        W::LocalSet(target_pages),
        W::End,
        // Clamp target_pages to max_pages
        W::LocalGet(target_pages),
        W::I32Const(max_pages),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::I32Const(max_pages),
        W::LocalSet(target_pages),
        W::End,
        // Grow by (target_pages - cur_pages); if failed, retry exact (needed_pages - cur_pages).
        W::LocalGet(target_pages),
        W::LocalGet(cur_pages),
        W::I32Sub,
        W::MemoryGrow(ARENA_MEMORY),
        W::I32Const(-1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(needed_pages),
        W::LocalGet(cur_pages),
        W::I32Sub,
        W::MemoryGrow(ARENA_MEMORY),
        W::I32Const(-1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::StructNewDefault(oom_class),
        W::Throw(TAG),
        W::End,
        W::End,
        // Update $arena_cap = memory.size(1) << 16
        W::MemorySize(ARENA_MEMORY),
        W::I32Const(16),
        W::I32Shl,
        W::GlobalSet(cap_global),
        W::End,
    ];
    let sig = Signature {
        params: vec![Value::Int],
        result: None,
    };
    (
        sig,
        Body::new([ValType::I32, ValType::I32, ValType::I32], code),
    )
}

/// Emit the per-class bump-allocator + field-initializer function
/// `ArenaAlloc(class): (field_0, ..., field_{k-1}) -> PAYLOAD`.
pub(in crate::wasm::bytecode) fn emit_alloc(
    layout: &ClassLayout,
    ptr_global: u32,
    cap_global: u32,
    grow_fn: u32,
) -> (Signature, Body) {
    let params: Vec<Value> = layout.fields.iter().map(|f| f.kind.value_kind()).collect();
    let mut code = Vec::new();
    allocation(layout, ptr_global, cap_global, grow_fn, 0, &mut code);
    code.push(W::End);
    let sig = Signature {
        params,
        result: Some(Value::Ref(OBJECT)),
    };
    (sig, Body::new([ValType::I32, ValType::I32], code))
}

fn allocation(
    layout: &ClassLayout,
    ptr_global: u32,
    cap_global: u32,
    grow_fn: u32,
    base: u32,
    code: &mut Instructions,
) {
    let ptr = base + layout.fields.len() as u32;
    let next = ptr + 1;
    code.extend([
        W::GlobalGet(ptr_global),
        W::LocalTee(ptr),
        W::I32Const(layout.size as i32),
        W::I32Add,
        W::LocalTee(next),
        W::GlobalGet(cap_global),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(next),
        W::Call(grow_fn),
        W::End,
        W::LocalGet(next),
        W::GlobalSet(ptr_global),
    ]);
    for (idx, field) in layout.fields.iter().enumerate() {
        let param_local = base + idx as u32;
        code.push(W::LocalGet(ptr));
        emit_field_store_value(param_local, field, code);
    }
    code.extend([W::LocalGet(ptr), W::RefI31]);
}

// Expand only synthetic allocation calls, after the bytecode-indexed rewrites.
// Keep the uncommon memory growth and OOM path out of line. Bound code growth
// even for a method containing hundreds of allocation sites.
pub(super) fn inline_allocations<R: Read + Seek>(
    link: &mut Linker<R>,
    locals: &mut Locals,
    code: &mut Instructions,
    entry: &mut usize,
    loops: &mut [usize],
    lines: &mut [(usize, i32)],
    catches: &mut [usize],
) {
    if link.arena_plan_is_empty() {
        return;
    }
    let mut sites = Vec::new();
    for (pc, op) in code.iter().enumerate() {
        if let W::Call(function) = op
            && let Some(class) = link.small_allocator(*function)
        {
            sites.push((pc, class));
            if sites.len() == 8 {
                break;
            }
        }
    }
    if sites.is_empty() {
        return;
    }
    let ptr = link.arena_ptr_global();
    let cap = link.arena_cap_global();
    let grow = link.arena_grow_fn();
    for (pc, class) in sites.into_iter().rev() {
        let layout = link.arena_class(class).unwrap();
        let base = locals.params + locals.extra.len() as u32;
        locals
            .extra
            .extend(layout.fields.iter().map(|f| f.kind.value_kind().wasm()));
        locals.extra.extend([ValType::I32, ValType::I32]);
        // All arguments have already been evaluated in Java order.
        let mut body: Instructions = (0..layout.fields.len() as u32)
            .rev()
            .map(|i| W::LocalSet(base + i))
            .collect();
        allocation(layout, ptr, cap, grow, base, &mut body);
        for offset in std::iter::once(&mut *entry)
            .chain(loops.iter_mut())
            .chain(lines.iter_mut().map(|l| &mut l.0))
            .chain(catches.iter_mut())
        {
            if *offset > pc {
                *offset += body.len() - 1;
            }
        }
        code.splice(pc..=pc, body);
        trace_optimization("arena-alloc");
    }
}

fn emit_field_store_value(val_local: u32, field: &FieldLayout, code: &mut Vec<W<'static>>) {
    let mem = field.kind.mem_arg(field.offset);
    match field.kind {
        FieldKind::Bool => {
            code.extend([
                W::LocalGet(val_local),
                W::I32Const(1),
                W::I32And,
                W::I32Store8(mem),
            ]);
        }
        FieldKind::Byte => {
            code.extend([W::LocalGet(val_local), W::I32Store8(mem)]);
        }
        FieldKind::Short | FieldKind::Char => {
            code.extend([W::LocalGet(val_local), W::I32Store16(mem)]);
        }
        FieldKind::Int => {
            code.extend([W::LocalGet(val_local), W::I32Store(mem)]);
        }
        FieldKind::Long => {
            code.extend([W::LocalGet(val_local), W::I64Store(mem)]);
        }
        FieldKind::Float => {
            code.extend([W::LocalGet(val_local), W::F32Store(mem)]);
        }
        FieldKind::Double => {
            code.extend([W::LocalGet(val_local), W::F64Store(mem)]);
        }
        FieldKind::SelfRef => {
            // Branchless null/i31ref -> u32 conversion: avoids 50% mispredicts on tree leaves.
            code.extend([
                W::I32Const(0),
                W::RefI31,
                W::LocalGet(val_local),
                W::LocalGet(val_local),
                W::RefIsNull,
                W::TypedSelect(PAYLOAD),
                W::RefCastNonNull(I31_HEAP),
                W::I31GetU,
                W::I32Store(mem),
            ]);
        }
    }
}

/// Emit a field read or write on an arena-allocated receiver (already non-null on top of stack).
pub(super) fn emit_field_access(
    layout: &ClassLayout,
    field_index: u32,
    write_val_local: Option<u32>,
    locals: &mut Locals,
    code: &mut Vec<W<'static>>,
) {
    let field = &layout.fields[field_index as usize];
    let mem = field.kind.mem_arg(field.offset);
    code.extend([W::RefCastNonNull(I31_HEAP), W::I31GetU]);
    if let Some(val_local) = write_val_local {
        emit_field_store_value(val_local, field, code);
        return;
    }
    match field.kind {
        FieldKind::Bool => code.push(W::I32Load8U(mem)),
        FieldKind::Byte => code.push(W::I32Load8S(mem)),
        FieldKind::Short => code.push(W::I32Load16S(mem)),
        FieldKind::Char => code.push(W::I32Load16U(mem)),
        FieldKind::Int => code.push(W::I32Load(mem)),
        FieldKind::Long => code.push(W::I64Load(mem)),
        FieldKind::Float => code.push(W::F32Load(mem)),
        FieldKind::Double => code.push(W::F64Load(mem)),
        FieldKind::SelfRef => {
            // Branchless u32 -> null/i31ref conversion: avoids branch mispredicts on leaf loads.
            let tmp = locals.fresh_i32();
            code.extend([
                W::I32Load(mem),
                W::LocalTee(tmp),
                W::RefI31,
                W::RefNull(NULL_REF),
                W::LocalGet(tmp),
                W::TypedSelect(PAYLOAD),
            ]);
        }
    }
}

/// A null test immediately consuming an arena link needs only its offset.
/// Leave placeholders until local compaction so source positions stay valid.
pub(super) fn test_link(code: &mut [W<'static>], equal: bool) -> bool {
    let [.., W::I32Load(_), W::LocalTee(a), W::RefI31,
         W::RefNull(null), W::LocalGet(b), W::TypedSelect(ty)] = code else {
        return false;
    };
    if a != b || *null != NULL_REF || *ty != PAYLOAD {
        return false;
    }
    let start = code.len() - 5;
    code[start..].fill(W::Nop);
    if equal {
        code[start] = W::I32Eqz;
    }
    true
}

/// Rewrite `call clinit; struct.new_default $C; dup; <args...>; call $C.<init>`
/// into `<args...>; call $arena_alloc_$C` for arena-allocated classes.
pub(super) fn replace_allocations<R: Read + Seek>(
    candidates: &[trivial_ctor::Candidate],
    offsets: &[usize],
    link: &mut Linker<R>,
    code: &mut [W<'static>],
) {
    for candidate in candidates {
        if link.arena_class(candidate.class).is_none() {
            continue;
        }
        let site = candidate.site_pos;
        let call = candidate.call_pos;
        if site + 2 > call || call + 1 >= offsets.len() {
            continue;
        }
        let new_slice = &code[offsets[site]..offsets[site + 1]];
        let dup_slice = &code[offsets[site + 1]..offsets[site + 2]];
        let call_slice = &code[offsets[call]..offsets[call + 1]];
        if !matches!(new_slice, [W::Call(_), W::StructNewDefault(c)] if *c == candidate.class) {
            continue;
        }
        if !matches!(dup_slice, [W::LocalSet(a), W::LocalGet(b), W::LocalGet(c)] if a == b && b == c)
        {
            continue;
        }
        if !matches!(call_slice, [W::Call(t)] if *t == candidate.target) {
            continue;
        }
        let alloc_fn = link.arena_alloc_fn(candidate.class);
        code[offsets[site]] = W::Nop;
        code[offsets[site] + 1] = W::Nop;
        code[offsets[site + 1]] = W::Nop;
        code[offsets[site + 1] + 1] = W::Nop;
        code[offsets[site + 1] + 2] = W::Nop;
        code[offsets[call]] = W::Call(alloc_fn);
    }
}

/// Check whether a structured loop `[header..=tail]` can safely reset `$arena_ptr`
/// at the start of every iteration (saving `$loop_mark` in the preheader).
#[allow(clippy::too_many_arguments)]
pub(super) fn can_reset_loop<R: Read + Seek>(
    header: usize,
    tail: usize,
    instructions: &[(usize, Op)],
    starts: &[usize],
    leaders: &[usize],
    labels: &BTreeMap<usize, u32>,
    frames: &BTreeMap<usize, Frame>,
    header_frame: &Frame,
    method_returns_arena: bool,
    link: &Linker<R>,
) -> bool {
    if link.arena_plan_is_empty() {
        return false;
    }
    let loop_start = starts[header];
    let loop_end = starts.get(tail + 1).copied().unwrap_or(instructions.len());
    let loop_ops = &instructions[loop_start..loop_end];

    // 1. Collect arena classes allocated directly or via calls inside the loop.
    let mut loop_arenas = BTreeSet::<&str>::new();
    for (_, op) in loop_ops {
        match op {
            Op::New { name, .. } => {
                if let Some(layout) = link.arena_class_by_name(name) {
                    loop_arenas.insert(layout.name.as_str());
                }
            }
            Op::Call { method, .. } => {
                if let Some(allocs) =
                    link.arena_method_allocs(&method.class, &method.name, &method.descriptor)
                {
                    for c in allocs {
                        loop_arenas.insert(c.as_str());
                    }
                }
            }
            Op::Return(Some(_)) if method_returns_arena => return false,
            _ => {}
        }
    }
    if loop_arenas.is_empty() {
        return false;
    }

    // 2. Every arena class allocated inside the loop must have all `final` fields,
    //    so pre-loop nodes can never be mutated to point at loop-allocated nodes.
    if !loop_arenas
        .iter()
        .all(|c| link.arena_class_by_name(c).is_some_and(|l| l.all_fields_final))
    {
        return false;
    }

    let is_maybe_arena = |val: Option<Value>| -> bool {
        match val {
            Some(Value::Ref(c)) => link.arena_class(c).is_some() || c == OBJECT,
            Some(Value::Null | Value::Uninitialized { .. }) => true,
            _ => false,
        }
    };

    // 3. No arena reference live on operand stack at loop header.
    if header_frame.stack.iter().any(|&v| is_maybe_arena(Some(v))) {
        return false;
    }

    // 4. Collect all local slots written inside the loop.
    let mut written_ref_slots = BTreeSet::<u16>::new();
    for (_, op) in loop_ops {
        if let Op::Store(Value::Ref(_), slot) = *op {
            written_ref_slots.insert(slot);
        }
    }

    // Check that no written reference slot can hold an arena ref at header.
    for &slot in &written_ref_slots {
        if is_maybe_arena(header_frame.locals.get(usize::from(slot)).copied().flatten()) {
            return false;
        }
    }

    // 5. Find every exit block outside `header..=tail` and verify no written reference
    //    slot is live with a possible arena ref at any exit block.
    let mut exit_blocks = BTreeSet::<usize>::new();
    for b in header..=tail {
        let b_end = starts.get(b + 1).copied().unwrap_or(instructions.len());
        let (_, last) = &instructions[b_end - 1];
        for target_pc in last.targets() {
            let Some(&target_b) = labels.get(&target_pc) else {
                return false;
            };
            let target_b = target_b as usize;
            if target_b < header || target_b > tail {
                exit_blocks.insert(target_b);
            }
        }
        let falls_through = !matches!(last, Op::Jump(_) | Op::Return(_) | Op::Throw | Op::Switch(_));
        if falls_through && b == tail && tail + 1 < leaders.len() {
            exit_blocks.insert(tail + 1);
        }
    }
    for exit_b in exit_blocks {
        let Some(exit_frame) = frames.get(&leaders[exit_b]) else {
            return false;
        };
        if exit_frame.stack.iter().any(|&v| is_maybe_arena(Some(v))) {
            return false;
        }
        for &slot in &written_ref_slots {
            if is_maybe_arena(exit_frame.locals.get(usize::from(slot)).copied().flatten()) {
                return false;
            }
        }
    }
    true
}
