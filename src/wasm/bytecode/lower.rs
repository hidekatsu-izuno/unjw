pub(super) mod arena;
mod array_loop;
mod array_init;
mod byte_loop;
mod append;
mod range;
mod array_temporary;
mod assertions;
mod character_loop;
mod decimal_sum;
mod direct_lookup;
mod empty_close;
pub(super) mod fixed_properties;
mod frequency;
mod group_int;
mod indexed_helper;
mod internal;
mod iterator_step;
mod sequences;
mod value_array;
mod varargs_sum;
pub(super) use direct_lookup::Forward;
pub(super) use internal::Reduction;
mod leaf;
mod legacy_frames;
pub mod lifetime;
mod literal_arrays;
pub(super) use literal_arrays::forwards_proxy_interface;
mod local_slots;
pub(super) use local_slots::remove_nops;
mod loop_field;
mod matrix;
mod minimum;
mod non_null;
mod null_detail;
mod primitive_literal;
mod scalar_pair;
mod simd;
mod local_collections;
mod local_matcher;
mod string_hash;
mod resumable;
mod structured;
mod trivial_ctor;
mod string_reads;
mod recursive_leaf;
pub(super) mod tree_fold;
mod subroutines;
mod verification;

pub(super) use indexed_helper::needs_array_entry;
pub(super) use simd::MAX_STAGE_PAGES;
pub(in crate::wasm) use verification::{verification_errors, verify_class};
pub(super) use verification::verify_with_loads;

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt,
    io::{Read, Seek},
};

use anyhow::{Context, Result, bail, ensure};
use non_null::{FlowFacts, Origin};
use null_detail::Source;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ClassFile, Code, MethodRef, Reader},
    wasm::archive_runtime::{Import, stack_trace::Frame as TraceFrame},
};

use super::{
    Body, Signature, Value,
    arrays::{self, ARRAY_HEAP, Component, Element, Helper as ArrayHelper},
    classes::{NestHostFailure, OBJECT},
    concat,
    decode::{self, CallKind, Comparison, Op, Switch, SwitchCases},
    exceptions::{self, Builtin, LinkageFailure, TAG},
    field_type,
    link::{CONSTRUCTOR, Linker, NULL_REF, builder_join::Join, immediate::Temporary, narrow},
    reflection::Hint,
};

type Instructions = Vec<W<'static>>;

fn trace_optimization(kind: &str) {
    static TRACE: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("UNJW_TRACE_OPTIMIZATIONS").is_some());
    if *TRACE {
        eprintln!("unjw optimize {kind}");
    }
}

#[derive(Clone, Copy)]
struct Allocation {
    class: u32,
    deferred: bool,
}

#[derive(Debug)]
pub(super) struct MissingVerificationClass(pub String);

impl fmt::Display for MissingVerificationClass {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "verification requires class {}", self.0)
    }
}

impl std::error::Error for MissingVerificationClass {}

// Each specialized entry is shared across callers. No caller-specific type
// or value is embedded in the body, only the property it has proved.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum ArrayProof {
    InBounds,
    Assignable,
}

pub(super) enum MethodEntry {
    Static(Option<u32>),
    Array(Option<u32>, ArrayProof),
    Internal(Option<u32>, Reduction),
    Instance,
}

pub(super) fn compile<R: Read + Seek>(
    class: &ClassFile,
    owner: u32,
    method: &Code,
    signature: &Signature,
    current: &MethodRef,
    link: &mut Linker<R>,
    entry: MethodEntry,
) -> Result<Body> {
    let mut decoded = decode::instructions(class, &method.bytes)?;
    if decoded.iter().any(|(_, op)| matches!(op, Op::Call { method, .. }
        if method.class == "java/util/regex/Matcher" && method.name == "matches")) {
        super::text::regular::straight::collect(class, link);
    }
    if let Some(pending) = &mut link.pending_jsp_getters {
        super::link::jsp_getters::defer(&link.classes, &mut decoded, pending);
    }
    if let MethodEntry::Internal(_, reduction) = entry
        && let Some(id) = reduction.forwarded
    {
        link.forwarded_handles[id as usize].apply(&mut decoded);
    }
    let mut allocations = BTreeMap::new();
    for (offset, operation) in &decoded {
        if let Op::New { name, .. } = operation {
            let class = link
                .classes
                .nominal_verification_type(name)
                .with_context(|| format!("bytecode offset {offset}"))?;
            let deferred = link
                .classes
                .missing_verification_dependency(class)
                .is_some()
                && (link.classes.archive_key(owner).is_some()
                    || link.classes.defined_identity(owner).is_some());
            allocations.insert(*offset, Allocation { class, deferred });
        }
    }
    let initial = Frame::new(
        signature.params.iter().copied().map(Some),
        Vec::new(),
        method,
    )?;
    let mut expanded = decoded
        .iter()
        .any(|(_, operation)| matches!(operation, Op::Jsr { .. } | Op::Ret(_)))
        .then(|| {
            subroutines::expand(
                &decoded,
                method,
                &initial,
                (owner, current, signature, link),
                &allocations,
            )
        })
        .transpose()?;
    let mut next_frame = Some(initial.clone());
    let uninitialized_this = (current.name == CONSTRUCTOR).then_some(Value::Uninitialized {
        class: owner,
        allocation: None,
    });
    let mut stack_map_type = |tag, input: &mut Reader<'_>| {
        Ok(match tag {
            5 => Value::Null,
            6 => uninitialized_this.context("uninitializedThis outside constructor")?,
            7 => Value::Ref(
                link.classes
                    .verification_type(&class.class_ref(input.u16()?)?)?,
            ),
            8 => {
                let offset = usize::from(input.u16()?);
                let class = allocations
                    .get(&offset)
                    .context("invalid uninitialized allocation site")?
                    .class;
                Value::Uninitialized {
                    class,
                    allocation: Some(offset),
                }
            }
            _ => bail!("invalid StackMapTable verification type {tag}"),
        })
    };
    let mut frames = match &mut expanded {
        Some(expanded) => std::mem::take(&mut expanded.frames),
        None => read_stack_maps(method, signature, &mut stack_map_type)?,
    };
    if expanded.is_none()
        && class.version.major >= 51
        && !link.classes.keep_assertions()
        && assertions::strip(class, method, current, &mut decoded, &mut frames, link)
    {
        link.classes.stripped_assertions = true;
    }
    let forwarded = if expanded.is_none()
        && class.version.major >= 51
        && method.handlers.is_empty()
        && !crate::wasm::split::enabled()
        && !link.verifies_references_at_runtime(owner)
        && link.classes.defined_identity(owner).is_none()
        && link.classes.name(owner) == class.name
    {
        direct_lookup::fold(
            class, owner, link, &mut decoded, &frames, signature,
            matches!(entry, MethodEntry::Instance) && current.name != CONSTRUCTOR,
        )
    } else {
        HashMap::new()
    };
    let mut omit_cleanup = false;
    let mut property_helper = None;
    if expanded.is_none()
        && class.version.major >= 51
        && let Some(plan) = fixed_properties::fold(owner, method, &mut decoded, link)
    {
        property_helper = plan.helper;
        frames.clear();
        omit_cleanup = true;
    }
    if expanded.is_none()
        && class.version.major >= 51
        && let Some((end, handler)) = empty_close::cleanup(method, &decoded, &allocations, link)
        && frames.keys().all(|pc| *pc >= decoded[handler].0)
    {
        decoded.truncate(handler);
        decoded.drain(end..end + 2);
        frames.clear();
        omit_cleanup = true;
    }
    let instructions = expanded
        .as_ref()
        .map_or(decoded.as_slice(), |expanded| &expanded.instructions);
    let exception_handlers = if omit_cleanup {
        &[][..]
    } else {
        expanded
            .as_ref()
            .map_or(method.handlers.as_slice(), |expanded| &expanded.handlers)
    };
    let code_end = expanded
        .as_ref()
        .map_or(method.bytes.len(), |expanded| expanded.instructions.len());
    let legacy = expanded.is_some() || class.version.major <= 50 && method.stack_map.is_none();
    let mut leaders = BTreeSet::from([0]);
    leaders.extend(frames.keys().copied());
    for handler in exception_handlers {
        leaders.extend([handler.start, handler.target]);
        if handler.end < code_end {
            leaders.insert(handler.end);
        }
    }
    let mut loop_headers = BTreeSet::new();
    let mut back_edges = Vec::new();
    for (index, (offset, operation)) in instructions.iter().enumerate() {
        for target in operation.targets() {
            ensure!(
                legacy || target == 0 || frames.contains_key(&target),
                "branch from offset {offset} to {target} requires a StackMapTable frame in classfile version {}",
                class.version.major
            );
            leaders.insert(target);
            if target <= *offset {
                loop_headers.insert(target);
                back_edges.push(target..=*offset);
            }
        }
        if operation.ends_block()
            && let Some((next, _)) = instructions.get(index + 1)
        {
            leaders.insert(*next);
        }
    }
    let waits = if !legacy && matches!(entry, MethodEntry::Instance) {
        resumable::sites(class, current, instructions)
    } else {
        BTreeSet::new()
    };
    leaders.extend(waits.iter().copied());
    let leaders: Vec<_> = leaders.into_iter().collect();
    let starts = leaders
        .iter()
        .map(|offset| {
            instructions
                .binary_search_by_key(offset, |(current, _)| *current)
                .map_err(|_| {
                    anyhow::anyhow!("block at offset {offset} does not start on an instruction")
                })
        })
        .collect::<Result<Vec<_>>>()?;
    let inferred = expanded.is_some() || legacy && (leaders.len() > 1 || !loop_headers.is_empty());
    if inferred && expanded.is_none() {
        frames = legacy_frames::infer(
            instructions,
            &leaders,
            &starts,
            method,
            &initial,
            (owner, current, signature, link),
            &allocations,
        )?;
    }
    let mut handlers = Vec::new();
    for handler in exception_handlers {
        let frame = match frames.get(&handler.target) {
            Some(frame) => frame,
            None if inferred => continue,
            None => bail!("exception handler requires a StackMapTable frame"),
        };
        let caught = link.catch_type(handler.class.as_deref())?;
        ensure!(
            matches!(frame.stack.as_slice(), &[value] if link.assignable(Value::Ref(caught), value)),
            "handler at offset {} must start with a compatible exception operand",
            handler.target
        );
        handlers.push(Handler {
            start: handler.start,
            end: handler.end,
            target: handler.target,
            class: handler.class.as_ref().map(|_| caught),
            frame,
        });
    }
    let labels: BTreeMap<_, _> = leaders.iter().copied().zip(0_u32..).collect();
    let mut literal_proxies = BTreeSet::new();
    let proxies = literal_arrays::proxy_interfaces(instructions, &starts, |names| {
        link.register_proxy_interfaces(names.iter().map(String::as_str));
    });
    for (interfaces, call) in proxies {
        if link.register_proxy_interfaces(interfaces.into_iter())
            && let Some(offset) = call
        {
            literal_proxies.insert(offset);
        }
    }
    // Observe the hints produced by normal bytecode lowering. This preserves
    // loader and access checks for class literals, including deferred failures.
    let mut literal_producers = BTreeMap::new();
    let mut literal_reads = BTreeMap::new();
    let mut literal_sets = Vec::new();
    if !legacy {
        let parameter_slots = signature.params.iter().map(|value| value.slots()).sum();
        for array in literal_arrays::analyze(instructions, &starts, parameter_slots) {
            let id = literal_sets.len();
            literal_sets.push((array.producers.len(), None));
            literal_producers.extend(array.producers.into_iter().map(|offset| (offset, id)));
            literal_reads.extend(array.reads.into_iter().map(|offset| (offset, id)));
        }
    }
    let diagnostics = link.classes.target_release() >= 17 && expanded.is_none();
    let mut incoming_operands = BTreeMap::<usize, null_detail::Operands>::new();
    let mut locals = Locals::new(signature);
    locals.back_edges = back_edges;
    locals.code_points = instructions.iter().any(|(_, op)| matches!(op, Op::Call { method, .. }
        if method.class == "java/lang/String" && method.name == "codePointAt"));
    let mut code = Vec::new();
    match entry {
        MethodEntry::Internal(initializer, reduction) => {
            reduction.remap(&mut locals);
            if reduction.recursive {
                trace_optimization("recursive-entry");
            } else {
                code.extend(initializer.map(W::Call));
            }
        }
        MethodEntry::Static(initializer) | MethodEntry::Array(initializer, _) => {
            code.extend(initializer.map(W::Call))
        }
        MethodEntry::Instance if current.name != CONSTRUCTOR => {
            code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            code.extend(exceptions::throw_new(
                link.exception(Builtin::NullPointerException),
            ));
            code.push(W::End);
        }
        MethodEntry::Instance => {}
    }
    let mut trace_entry = code.len();
    let arena_restore = (expanded.is_none() && link.arena_method_is_root(owner, current)).then(
        || {
            let saved = locals.fresh_i32();
            let ptr_global = link.arena_ptr_global();
            (saved, ptr_global)
        },
    );
    let method_returns_arena = link.arena_method_returns_arena(&current.descriptor);
    let dispatch = leaders.len() > 1
        || instructions
            .iter()
            .any(|(_, operation)| operation.targets().next().is_some());
    let mut loop_entries = Vec::new();
    let mut catches = Vec::new();
    let mut int_loop = None;
    let mut range_loop = None;
    let mut compute_ticket = None;
    if arena_restore.is_none()
        && matches!(entry, MethodEntry::Static(_))
        && method.handlers.is_empty()
        && expanded.is_none()
    {
        if link.classes.defined_identity(owner).is_none() {
            local_collections::emit(
                class, instructions, signature, (&starts, &leaders, &labels),
                &mut locals, link, &mut code, &mut loop_entries,
            );
        }
        if matches!(instructions.len(), 28 | 29 | 47)
            && link.classes.defined_identity(owner).is_none()
        {
            frequency::emit(instructions, signature, &mut locals, link, &mut code);
        }
        if class.version.major >= 51 && current.descriptor == "(Ljava/util/Properties;)V" {
            fixed_properties::shared(owner, instructions, link, &mut code);
        }
        matrix::emit(instructions, signature, link, &mut locals, &mut compute_ticket, &mut code);
        array_loop::emit(
            instructions,
            signature,
            link,
            &mut locals,
            &mut loop_entries,
            &mut int_loop,
            &mut code,
        );
        range_loop = range::Plan::recognize(instructions, signature);
        if int_loop.is_some() || range_loop.is_some() {
            compute_ticket = Some(locals.fresh_i32());
        }
    }
    if arena_restore.is_none()
        && matches!(entry, MethodEntry::Static(_))
        && method.handlers.is_empty()
        && expanded.is_none()
        && instructions.len() == 10
    {
        minimum::emit(instructions, signature, &mut locals, link, &mut code);
    }
    let mut sum = if arena_restore.is_none()
        && matches!(entry, MethodEntry::Static(_))
        && method.handlers.is_empty()
        && expanded.is_none()
        && matches!(instructions.len(), 25 | 26 | 33)
    {
        decimal_sum::Sum::recognize(instructions, signature, link)
    } else {
        None
    };
    if let Some((saved, ptr_global)) = arena_restore {
        code.extend([
            W::GlobalGet(ptr_global),
            W::LocalSet(saved),
            W::Block(BlockType::Result(exceptions::PAYLOAD)),
            W::TryTable(
                BlockType::Empty,
                Cow::Borrowed(&[wasm_encoder::Catch::One { tag: TAG, label: 0 }]),
            ),
        ]);
    }
    let array_proof = match entry {
        MethodEntry::Array(_, proof)
            if expanded.is_none() && indexed_helper::stable_parameters(instructions, proof) =>
        {
            Some(proof)
        }
        _ => None,
    };
    let mut structured = (dispatch
        && waits.is_empty()
        && handlers.is_empty()
        && expanded.is_none()
        && !legacy
        && sum.is_none())
    .then(|| structured::Plan::analyze(instructions, &starts, &leaders, &labels))
    .flatten()
    .map(structured::Plan::into_emitter);
    let pc = (dispatch && structured.is_none())
        .then(|| locals.index(Location::ProgramCounter, Value::Int));
    let resume = pc.filter(|_| !waits.is_empty() && arena_restore.is_none())
        .and_then(|pc| resumable::enter(pc, &mut locals, link, &mut code));
    if let Some(structured) = &mut structured {
        structured.open_root(&mut code);
    } else if let Some(pc) = pc {
        code.push(W::Loop(BlockType::Empty));
        code.push(W::Block(BlockType::Empty));
        code.extend((0..leaders.len()).map(|_| W::Block(BlockType::Empty)));
        code.extend([
            W::LocalGet(pc),
            W::BrTable(
                Cow::Owned((0..leaders.len() as u32).collect()),
                leaders.len() as u32,
            ),
        ]);
    }
    // Exception edges and subroutines require separate predecessor models.
    let mut loops = (!loop_headers.is_empty() && handlers.is_empty() && expanded.is_none())
        .then(|| non_null::Loops::new(instructions, &starts, &labels));
    let mut incoming_facts = BTreeMap::new();
    let mut incoming_hints = BTreeMap::<usize, IncomingHints>::new();
    let mut lines = Vec::new();
    let mut line_entries = method.lines.iter().peekable();
    let mut line = -1;
    let mut mapped_line = -1;
    let mut sites = Vec::new();
    let scratch_arrays = expanded.is_none()
        && method.handlers.is_empty()
        && (1..=16).contains(
            &instructions
                .iter()
                .filter(|(_, op)| matches!(op, Op::NewArray(_)))
                .take(17)
                .count(),
        );
    let mut sequences = if !legacy && method.handlers.is_empty() && !crate::wasm::split::enabled() {
        sequences::Plan::analyze(instructions, &starts, signature, owner, class, link)
    } else {
        None
    };
    let mut analysis = lifetime::Analysis::start(method, instructions, expanded.is_some());
    let mut reference_reads = None;
    let mut materialize = Vec::<scalar_pair::Materialize>::new();
    let mut hoisted_arrays = BTreeMap::<u16, (structured::HoistedArray, usize)>::new();
    let mut staged_loop: Option<simd::StagedLoop> = None;
    for (block, &start) in starts.iter().enumerate() {
        let offset = leaders[block];
        if inferred && !frames.contains_key(&offset) {
            code.extend([W::End, W::Unreachable]);
            continue;
        }
        let active: Vec<_> = handlers
            .iter()
            .filter(|handler| (handler.start..handler.end).contains(&offset))
            .collect();
        let protected = !active.is_empty();
        let depth = (leaders.len() - block) as u32;
        let mut frame = if let Some(declared) = frames.get(&offset) {
            if let Some(incoming) = &next_frame {
                incoming
                    .check_assignable(declared, |actual, expected| {
                        verify_operand_type(owner, link, actual, expected)
                    })
                    .with_context(|| format!("fallthrough to bytecode offset {offset}"))?;
            }
            declared.clone()
        } else {
            next_frame.take().with_context(|| {
                format!("missing StackMapTable frame at bytecode offset {offset}")
            })?
        };
        next_frame = None;
        if let Some(incoming) = incoming_hints.remove(&offset) {
            frame.hints = incoming.stack;
            frame.local_hints = incoming.locals;
        }
        frame.facts = incoming_facts.remove(&offset).unwrap_or_default();
        if loop_headers.contains(&offset) {
            frame.hints.clear();
            if let Some(loops) = &mut loops {
                loops.enter(
                    block,
                    &mut frame.facts,
                    &mut frame.local_hints,
                    instructions,
                    &starts,
                );
            } else {
                frame.local_hints.clear();
            }
        }
        let mut guard = None;
        if diagnostics {
            frame.operands = incoming_operands.remove(&offset).unwrap_or_default();
        }
        if offset == 0
            && !loop_headers.contains(&0)
            && let MethodEntry::Internal(_, reduction) = entry
        {
            reduction.enter(&mut frame);
        }
        if offset == 0
            && !loop_headers.contains(&0)
            && current.name != CONSTRUCTOR
            && matches!(entry, MethodEntry::Instance)
        {
            frame.facts.locals.insert(0);
        }
        if let Some(structured) = &mut structured {
            structured.close_block_entry(block, &mut code);
            if staged_loop
                .as_ref()
                .is_some_and(|staged| staged.exit_block == block)
            {
                let staged = staged_loop.take().unwrap();
                staged.emit_flush(link, &mut code);
            }
            let mut arena_loop_mark: Option<u32> = None;
            structured.enter_loop_if_header(block, &mut code, |tail, code, structured_ref| {
                    if arena::can_reset_loop(
                        block,
                        tail,
                        instructions,
                        &starts,
                        &leaders,
                        &labels,
                        &frames,
                        &frame,
                        method_returns_arena,
                        link,
                    ) {
                        let mark = locals.fresh_i32();
                        let ptr_global = link.arena_ptr_global();
                        code.extend([W::GlobalGet(ptr_global), W::LocalSet(mark)]);
                        arena_loop_mark = Some(mark);
                    }
                    let loop_end = starts.get(tail + 1).copied().unwrap_or(instructions.len());
                    let loop_ops = &instructions[start..loop_end];
                    if locals.code_points && !crate::wasm::split::enabled() {
                        string_reads::hoist(loop_ops, &frame, &mut locals, link, code);
                    }
                    if !loop_ops
                        .iter()
                        .any(|(_, op)| matches!(op, Op::ArrayAccess { .. } | Op::ArrayLength))
                    {
                        return;
                    }
                    let mut modified = BTreeSet::new();
                    let mut loaded = BTreeSet::new();
                    for (_, op) in loop_ops {
                        match *op {
                            Op::Store(kind, slot) => {
                                modified.insert(slot);
                                if kind.slots() == 2 {
                                    modified.insert(slot.saturating_add(1));
                                }
                            }
                            Op::Increment(slot, _) => {
                                modified.insert(slot);
                            }
                            Op::Load(Value::Ref(_), slot) => {
                                loaded.insert(slot);
                            }
                            _ => {}
                        }
                    }
                    for slot in loaded {
                        if hoisted_arrays.contains_key(&slot)
                            || modified.contains(&slot)
                            || !frame.facts.locals.contains(&slot)
                        {
                            continue;
                        }
                        let Some(Some(Value::Ref(class))) = frame.locals.get(usize::from(slot))
                        else {
                            continue;
                        };
                        let Some(component) = link.classes.component(*class) else {
                            continue;
                        };
                        let heap = if matches!(component, Component::Reference(_)) {
                            let Some(refs) = link.classes.reference_array() else {
                                continue;
                            };
                            refs
                        } else {
                            *class
                        };
                        let java_local = locals.index(Location::Java(slot), Value::Ref(OBJECT));
                        let ref_local = locals.fresh_typed_ref(heap);
                        let len_local = locals.fresh_i32();
                        code.extend([
                            W::LocalGet(java_local),
                            W::RefCastNonNull(HeapType::Concrete(heap)),
                            W::LocalTee(ref_local),
                            W::ArrayLen,
                            W::LocalSet(len_local),
                        ]);
                        hoisted_arrays.insert(
                            slot,
                            (
                                structured::HoistedArray {
                                    heap,
                                    ref_local,
                                    len_local,
                                },
                                tail,
                            ),
                        );
                    }
                    if staged_loop.is_none() {
                        staged_loop = simd::try_stage_outer_loop(
                            block,
                            tail,
                            instructions,
                            &starts,
                            &leaders,
                            &labels,
                            &frames,
                            &frame,
                            structured_ref,
                            &hoisted_arrays,
                            &mut locals,
                            link,
                            code,
                        );
                    }
                    if frame.stack.is_empty() && staged_loop.is_none()
                        && let Some((exit, _)) = instructions.get(loop_end)
                        && !crate::wasm::split::enabled()
                    {
                        byte_loop::emit(loop_ops, *exit, &hoisted_arrays, &frame, &mut locals,
                            link, code, &mut loop_entries);
                    }
                    simd::try_emit_inner_kernel(
                        block,
                        tail,
                        instructions,
                        &starts,
                        &leaders,
                        &labels,
                        &frame,
                        &hoisted_arrays,
                        staged_loop.as_ref(),
                        &mut locals,
                        link,
                        code,
                    );
                },
            );
            if let Some(mark) = arena_loop_mark {
                let ptr_global = link.arena_ptr_global();
                code.extend([W::LocalGet(mark), W::GlobalSet(ptr_global)]);
            }
            if loop_headers.contains(&offset) {
                loop_entries.push(code.len());
            }
            for (depth, &ty) in frame.stack.iter().enumerate() {
                code.push(W::LocalGet(locals.index(Location::Operand(depth), ty)));
            }
        } else if pc.is_some() {
            code.push(W::End);
            if protected {
                catches.push(code.len());
                exceptions::open_catch(&mut code);
            }
            if loop_headers.contains(&offset) {
                loop_entries.push(code.len());
            }
            if let Some(plan) = &resume
                && waits.contains(&offset)
                && block > 0
                && matches!(frame.stack.as_slice(), [ty] if ty.is_reference())
            {
                plan.suspend(block as i32, link, &mut code);
            }
            for (depth, &ty) in frame.stack.iter().enumerate() {
                code.push(W::LocalGet(locals.index(Location::Operand(depth), ty)));
            }
        }
        for plan in materialize.drain(..) {
            plan.emit(&mut code);
        }
        let end = starts.get(block + 1).copied().unwrap_or(instructions.len());
        if pc.is_some() && loop_headers.contains(&offset) && frame.stack.is_empty()
            && expanded.is_none() && !legacy && !crate::wasm::split::enabled()
        {
            array_init::emit(&instructions[start..], &frame, &mut locals, link, &mut code, &mut loop_entries);
        }
        let indexed = loops
            .as_ref()
            .and_then(|cfg| indexed_helper::Index::recognize(instructions, &starts, block, cfg));
        let loop_read = indexed
            .as_ref()
            .filter(|_| {
                !crate::wasm::split::enabled()
                    && !link.verifies_references_at_runtime(owner)
                    && link.arena_class(owner).is_none()
            })
            .and_then(|pair| {
                loop_field::Invariant::recognize(class, &instructions[start..end], pair.index)
            });
        let mut flow = Flow::Next;
        // Only trust normal fallthrough within this basic block. A handler
        // or branch target may have a different pair at the same depth.
        frame.checked_index = None;
        let track_pairs = expanded.is_none()
            && method.handlers.is_empty()
            && (1..=16).contains(&allocations.len())
            && !crate::wasm::split::enabled()
            && instructions[start..end].iter().any(|(_, op)| {
                matches!(op,
                Op::Call { method, .. } if method.name == CONSTRUCTOR && method.descriptor != "()V")
            })
            && !instructions[start..end]
                .iter()
                .any(|(_, op)| matches!(op, Op::NewArray(_) | Op::NewReferenceArray { .. }));
        let track_arrays = scratch_arrays && array_temporary::track(&instructions[start..end]);
        let mut op_offsets = Vec::new();
        let mut duplicated_pair = false;
        let mut array_site = 0;
        let track_ctors = expanded.is_none()
            && !crate::wasm::split::enabled()
            && instructions[start..end]
                .iter()
                .any(|(_, op)| matches!(op, Op::New { .. }));
        let mut pending_ctors: Vec<(usize, usize, u32, usize)> = Vec::new();
        let mut ctor_candidates: Vec<trivial_ctor::Candidate> = Vec::new();
        let mut temporary = None;
        let mut stored = None;
        let mut join = Join::default();
        let mut literal_end = 0;
        for (position, (offset, operation)) in instructions[start..end].iter().enumerate() {
            if track_pairs || track_arrays || track_ctors {
                op_offsets.push(code.len());
            }
            if position < literal_end {
                continue;
            }
            let origin = if let Some(expanded) = &expanded {
                let origin = expanded.origins[*offset];
                let index = method.lines.partition_point(|&(start, _)| start <= origin);
                line = index
                    .checked_sub(1)
                    .map_or(-1, |index| i32::from(method.lines[index].1));
                origin
            } else {
                while let Some((_, next_line)) =
                    line_entries.next_if(|&&(start, _)| start <= *offset)
                {
                    line = i32::from(*next_line);
                }
                *offset
            };
            if matches!(operation, Op::Call { .. } | Op::InvokeDynamic(_)) {
                lines.push((code.len(), -3 - sites.len() as i32));
                sites.push((line, origin as i32));
                mapped_line = line;
            } else if line != mapped_line {
                lines.push((code.len(), line));
                mapped_line = line;
            }
            if expanded.is_none() {
                for handler in &active {
                    check_exception_edge(owner, &frame, handler.frame, operation, link)
                        .with_context(|| {
                            format!("exception edge from offset {origin} to {}", handler.target)
                        })?;
                }
            }
            if let Op::Branch { comparison, .. } = operation {
                guard = frame.facts.guard(frame.stack.len(), comparison);
            }
            if let Some(ticket) = compute_ticket
                && matches!(operation, Op::Return(_))
            {
                array_loop::finish(link, ticket, &mut code);
            }
            frame.producer = diagnostics.then_some(origin);
            let before = code.len();
            let previous = temporary.take();
            let saved = stored.take();
            let checked_load =
                duplicated_pair && matches!(operation, Op::ArrayAccess { write: false, .. });
            duplicated_pair = matches!(
                operation,
                Op::Duplicate {
                    width: 2,
                    beneath: 0
                }
            );
            if let Some(&function) = forwarded.get(&origin)
                && let Op::Call { method, .. } = operation
            {
                join = Join::default();
                let call = link.signature(&method.descriptor)?;
                for &param in call.params.iter().rev() {
                    frame.pop_verified(owner, param, link)?;
                }
                if let Some(result) = call.result {
                    frame.push(result)?;
                }
                code.push(W::Call(function));
                continue;
            }
            if let Some((pc, action)) = &property_helper
                && *pc == origin
            {
                join = Join::default();
                match action {
                    fixed_properties::Action::Lookup(function) => {
                        let string = Value::Ref(link.runtime_string());
                        frame.pop_verified(owner, string, link)?;
                        frame.push(string)?;
                        code.push(W::Call(*function));
                    }
                    fixed_properties::Action::Load(function) => {
                        let class = link.classes.load_builtin(Builtin::Collections(
                            super::collections::Class::Properties,
                        ));
                        frame.pop_verified(owner, Value::Ref(class), link)?;
                        code.push(W::Call(*function));
                    }
                }
                continue;
            }
            // Only adjacent loads within this block prove the identity of both
            // operands. A branch into the sequence can supply another pair.
            let proof = if matches!(
                operation,
                Op::Call {
                    kind: CallKind::Static,
                    interface: false,
                    ..
                }
            ) && indexed
                .as_ref()
                .is_some_and(|pair| pair.matches(&instructions[start..start + position]))
            {
                Some(ArrayProof::InBounds)
            } else {
                array_proof.filter(|&p| {
                    indexed_helper::uses_arguments(&instructions[start..=start + position], p)
                })
            };
            let drop_width = match instructions[start + position + 1..end].first() {
                Some((_, Op::Drop(width))) => *width,
                _ => 0,
            };
            if !legacy
                && let Some(descriptor) =
                    literal_arrays::lookup_parameters(&instructions[start..=start + position])
                && !frame.stack.is_empty()
            {
                frame.set_top_hint(link.lookup_parameter_hint(descriptor));
            }
            link.begin_module_operand(owner, operation);
            let emitted = emit(
                (
                    origin,
                    operation,
                    literal_proxies.contains(offset),
                    proof,
                    drop_width,
                ),
                &mut frame,
                &mut locals,
                (owner, current, signature, link),
                &allocations,
                &hoisted_arrays,
                staged_loop.as_ref(),
                arena_restore,
                &mut code,
            )
            .with_context(|| format!("bytecode offset {origin}"));
            let guard = link.finish_module_operand();
            flow = emitted?;
            if let Some(plan) = &mut range_loop {
                plan.observe(start + position, guard.is_empty(), &code[before..]);
            }
            if let Some(plan) = &mut int_loop {
                plan.observe(start + position, guard.is_empty(), &code[before..]);
            }
            if matches!(operation, Op::NewArray(_))
                && !legacy
                && method.handlers.is_empty()
                && guard.is_empty()
                && position > 0
                && let Op::Constant(crate::java::classfile::Number::Int(count)) =
                    instructions[start + position - 1].1
                && let [.., W::I32Const(length), W::ArrayNewDefault(class)] = code.as_slice()
                && *length == count
                && let Some(component) = link.classes.component(*class)
                && let Some(data) = primitive_literal::recognize(
                    &instructions[start + position + 1..end],
                    component,
                    count,
                    frame.max_stack - frame.slots,
                )
            {
                let array_type_index = *class;
                let array_data_index = link.passive_data(data);
                // Replace the length with the byte offset, then supply the
                // original element count. Each execution allocates a fresh array.
                let length_at = code.len() - 2;
                code[length_at] = W::I32Const(0);
                code[length_at + 1] = W::I32Const(count);
                code.push(W::ArrayNewData {
                    array_type_index,
                    array_data_index,
                });
                literal_end = position + 1 + count as usize * 4;
            }
            if matches!(
                operation,
                Op::Field {
                    write: false,
                    is_static: false,
                    ..
                }
            ) && guard.is_empty()
                && non_null::reuse_array_field(
                    &instructions[start..=start + position],
                    before,
                    link,
                    &mut code,
                )
            {
                frame.mark_nonnull();
            }
            if guard.is_empty()
                && let Some(read) = &loop_read
                && position == read.position
            {
                read.emit(before, &mut locals, link, &mut code);
            }
            // Verification still observes the original Java return and pop.
            // Wasm return discards the remaining stack for a void signature.
            if matches!(operation, Op::Return(Some(_)))
                && matches!(entry, MethodEntry::Internal(_, r) if r.discard)
                && before > 0
                && internal::pure(&code[before - 1])
            {
                code[before - 1] = W::Nop;
            }
            if matches!(operation, Op::Drop(_))
                && position != 0
                && matches!(instructions[start + position - 1].1, Op::Call { .. })
                && let [.., W::Call(target), W::Drop] = code.as_slice()
                && link.reduction(*target).is_some_and(|r| r.discard)
            {
                code[before] = W::Nop;
            }
            if guard.is_empty() {
                if let Some(candidate) = &mut sum {
                    candidate.observe(operation, &code[before..], link);
                }
                join.observe(operation, before, &mut code, link);
            } else {
                join = Join::default();
            }
            // Keep normal verification and linkage. No branch can enter
            // this sequence or observe a store before the adjacent load.
            if guard.is_empty() {
                match (operation, &code[before..]) {
                    (
                        Op::Call { kind: CallKind::Virtual, interface: false, method, .. },
                        [.., W::Call(_)],
                    ) if !legacy && handlers.is_empty() && !loop_headers.is_empty()
                        && method.class == "java/lang/StringBuilder" && method.name == "toString"
                        && method.descriptor == "()Ljava/lang/String;" =>
                    {
                        local_matcher::snapshot(instructions, start + position, end, &mut locals, link, &mut code);
                        temporary = None;
                    }
                    (
                        Op::Call { kind: CallKind::Virtual, interface: false, method, .. },
                        [.., W::Call(_)],
                    ) if !legacy && handlers.is_empty() && !loop_headers.is_empty()
                        && method.class == "java/util/regex/Pattern" && method.name == "matcher"
                        && method.descriptor == "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;" =>
                    {
                        local_matcher::reuse(instructions, start + position, end, &mut locals, link, &mut code);
                        temporary = None;
                    }
                    // Only a literal followed immediately by ifnull/ifnonnull
                    // in this block. The result cannot escape as a String.
                    (
                        Op::Call {
                            kind: CallKind::Static,
                            interface: false,
                            method: target,
                            ..
                        },
                        [W::Call(_)],
                    ) if target.class == "java/lang/System"
                        && target.name == "getenv"
                        && target.descriptor == "(Ljava/lang/String;)Ljava/lang/String;"
                        && position > 0
                        && matches!(instructions[start + position - 1].1, Op::String(_))
                        && matches!(
                            &instructions[start + position + 1..end],
                            [
                                (
                                    _,
                                    Op::Branch {
                                        comparison: Comparison::Reference { unary: true, .. },
                                        ..
                                    }
                                ),
                                ..
                            ]
                        ) =>
                    {
                        let string = link.runtime_string();
                        let chars = link.classes.load("[C")?;
                        code.truncate(before);
                        code.extend(super::standard::backing(string, chars));
                        code.push(W::Call(link.import(Import::SystemEnvironmentPresent)));
                    }
                    (
                        Op::Call { kind: CallKind::Virtual, interface: false, method, .. },
                        [.., W::Call(_)],
                    ) if position > 0 && method.class == "java/lang/String"
                        && method.name == "length" && method.descriptor == "()I"
                        && matches!(&instructions[start + position - 1].1, Op::Call{method,..}
                            if method.class == "java/util/regex/Matcher" && method.name == "group") =>
                    {
                        group_int::inline(
                            &instructions[start + position - 1].1, true,
                            link, &mut locals, &mut code, &mut lines,
                        );
                        temporary = None;
                    }
                    (
                        Op::Call { kind: CallKind::Static, interface: false, method, .. },
                        [W::Call(_)],
                    ) if position > 0 && method.class == "java/lang/Integer"
                        && method.name == "parseInt"
                        && method.descriptor == "(Ljava/lang/String;)I" =>
                    {
                        group_int::inline(
                            &instructions[start + position - 1].1, false,
                            link, &mut locals, &mut code, &mut lines,
                        );
                        temporary = None;
                    }
                    (
                        Op::Call {
                            kind: CallKind::Static,
                            interface: false,
                            method,
                            ..
                        },
                        [W::Call(function)],
                    ) => {
                        let function = *function;
                        temporary = if proof == Some(ArrayProof::InBounds)
                            && indexed_helper::inline(
                                method,
                                function,
                                link,
                                &mut locals,
                                &mut code,
                            )
                            .is_some()
                        {
                            None
                        } else {
                            link.temporary_result(function).map(|t| (t, before))
                        };
                        if temporary.is_some() {
                            frame.mark_nonnull();
                        } else if matches!(
                            &instructions[start + position + 1..end],
                            [(_, Op::ArrayLength), ..]
                                | [
                                    (
                                        _,
                                        Op::Constant(crate::java::classfile::Number::Int(_))
                                            | Op::Load(Value::Int, _)
                                    ),
                                    (
                                        _,
                                        Op::ArrayAccess {
                                            element: Element::Reference,
                                            write: false
                                        }
                                    ),
                                    ..
                                ]
                        ) && let Some(view) = link.enum_view(function)
                        {
                            code[before] = W::Call(view);
                        }
                    }
                    (Op::Store(Value::Ref(_), slot), [W::LocalSet(local)]) => {
                        if let Some((value, start)) = previous
                            && start + 1 == before
                        {
                            stored = Some((*slot, *local, value, start));
                        }
                    }
                    (Op::Load(Value::Ref(_), slot), [W::LocalGet(local)]) => {
                        if let Some((dest, index, value, start)) = saved
                            && dest == *slot
                            && index == *local
                        {
                            // Count all reference reads, including catch handlers
                            // and back edges. Slot reuse can only inhibit folding.
                            let reads = reference_reads.get_or_insert_with(|| {
                                let mut counts = vec![0u8; usize::from(method.max_locals)];
                                for (_, op) in instructions {
                                    if let Op::Load(Value::Ref(_), i) = op
                                        && let Some(n) = counts.get_mut(usize::from(*i))
                                    {
                                        *n = n.saturating_add(1);
                                    }
                                }
                                counts
                            });
                            if reads[usize::from(dest)] == 1 {
                                temporary = Some((value, start));
                            }
                        }
                    }
                    (
                        Op::NewArray(_) | Op::NewReferenceArray { .. },
                        [.., W::ArrayNewDefault(_)],
                    ) => {
                        array_site = origin;
                        temporary = Some((Temporary::NewArray, code.len() - 1));
                    }
                    (Op::Constant(_), [W::I32Const(index)]) => {
                        temporary = match previous {
                            Some((Temporary::CharacterString, start)) if *index == 0 => {
                                Some((Temporary::CharacterStringAtZero, start))
                            }
                            Some((Temporary::NewArray, start)) => {
                                Some((Temporary::InitialElement(*index), start))
                            }
                            Some((Temporary::EnumValues(owner), start)) => {
                                Some((Temporary::EnumElement(owner, *index), start))
                            }
                            _ => None,
                        };
                    }
                    (Op::ArrayLength, _) => match previous {
                        Some((Temporary::EnumValues(owner), start)) => {
                            link.consume_enum_values(owner, None, &mut code[start..]);
                        }
                        Some((Temporary::NewArray, start)) => {
                            array_temporary::length(start, &mut code);
                            if !matches!(code[start], W::ArrayNewDefault(_))
                                && let Some(site) = analysis.get(array_site)
                            {
                                site.scalar("array_length", origin);
                                if !matches!(code[start - 1], W::I32Const(_)) {
                                    site.max_live_objects = Some(1);
                                    site.decision = "guarded_length";
                                }
                            }
                        }
                        _ => {}
                    },
                    (Op::ArrayAccess { write: false, .. }, _) => match previous {
                        Some((Temporary::EnumElement(owner, index), start)) => {
                            link.consume_enum_values(owner, Some(index), &mut code[start..]);
                        }
                        Some((Temporary::InitialElement(index), start)) => {
                            array_temporary::element(
                                start,
                                index,
                                *frame.stack.last().unwrap(),
                                &mut code,
                                &mut lines,
                            );
                            if !matches!(code[start], W::ArrayNewDefault(_))
                                && let Some(site) = analysis.get(array_site)
                            {
                                site.scalar("initial_element", origin);
                                site.indices.insert(index);
                                if !matches!(code[start - 1], W::I32Const(_)) {
                                    site.max_live_objects = Some(1);
                                    site.decision = "guarded_element";
                                }
                            }
                        }
                        _ => {}
                    },
                    (
                        Op::Call {
                            kind: CallKind::Virtual,
                            interface: false,
                            ..
                        },
                        [W::Call(function)],
                    ) => {
                        if let Some((value, start)) = previous {
                            link.consume_temporary(
                                value,
                                start,
                                *function,
                                |kind| locals.index(Location::Temporary(0), kind),
                                &mut code,
                            );
                        }
                    }
                    _ => {}
                }
            }
            if checked_load {
                // dup2; xaload leaves array, index, value. The reference
                // and index are the ones just checked, even if the RHS
                // subsequently changes their source locals or array contents.
                frame.checked_index = Some(frame.stack.len() - 1);
            }
            if guard.is_empty()
                && let Some(plan) = &mut sequences
            {
                plan.record(start + position, before..code.len());
            }
            for check in guard.into_iter().rev() {
                if matches!(operation, Op::Cast { .. }) {
                    // checkcast and instanceof do not resolve the class for null.
                    let temp = locals.index(Location::Temporary(0), Value::Ref(OBJECT));
                    code.splice(
                        before..before,
                        [
                            W::LocalTee(temp),
                            W::RefIsNull,
                            W::I32Eqz,
                            W::If(BlockType::Empty),
                            W::Call(check),
                            W::End,
                            W::LocalGet(temp),
                        ],
                    );
                } else {
                    code.insert(before, W::Call(check));
                }
            }
            if diagnostics {
                frame.describe_op(
                    method,
                    origin,
                    operation,
                    signature,
                    matches!(entry, MethodEntry::Instance),
                );
            }
            if let Some(&id) = literal_producers.get(offset)
                && let Some(value) = frame.hint_from_top(1)
            {
                let (remaining, merged) = &mut literal_sets[id];
                *merged = match *merged {
                    None => Some(value),
                    Some(previous) => link.merge_hint(previous, value),
                };
                if merged.is_some() {
                    *remaining -= 1;
                }
            }
            if let Some(&id) = literal_reads.get(offset)
                && let (0, Some(hint)) = literal_sets[id]
            {
                frame.set_top_hint(hint);
            }
            if track_ctors {
                if matches!(operation, Op::New { .. })
                    && position + 1 < end - start
                    && matches!(
                        instructions[start + position + 1].1,
                        Op::Duplicate {
                            width: 1,
                            beneath: 0
                        }
                    )
                    && let Some(Value::Uninitialized {
                        class,
                        allocation: Some(alloc_pc),
                    }) = frame.stack.last().copied()
                {
                    pending_ctors.push((position, alloc_pc, class, frame.stack.len() - 1));
                } else if matches!(
                    operation,
                    Op::Duplicate {
                        width: 1,
                        beneath: 0
                    }
                ) && pending_ctors
                    .last()
                    .is_some_and(|&(site_pos, ..)| site_pos + 1 == position)
                {
                    // Duplicate paired with the pending Op::New above.
                } else {
                    if let Op::Call {
                        kind: CallKind::Special,
                        method: ctor_method,
                        interface: false,
                        ..
                    } = operation
                        && ctor_method.name == CONSTRUCTOR
                        && let Some(&(site_pos, _, class, base_depth)) = pending_ctors.last()
                        && frame.stack.len() == base_depth + 1
                        && frame.stack.get(base_depth) == Some(&Value::Ref(class))
                        && let [W::Call(target)] = &code[before..]
                    {
                        pending_ctors.pop();
                        ctor_candidates.push(trivial_ctor::Candidate {
                            site_pos,
                            call_pos: position,
                            class,
                            method: ctor_method.clone(),
                            target: *target,
                        });
                    }
                    pending_ctors.retain(|&(_, alloc_pc, class, base_depth)| {
                        let expected = Value::Uninitialized {
                            class,
                            allocation: Some(alloc_pc),
                        };
                        frame.stack.len() >= base_depth + 2
                            && frame.stack[base_depth] == expected
                            && frame.stack[base_depth + 1] == expected
                    });
                }
            }
        }
        if track_pairs || track_arrays || track_ctors {
            op_offsets.push(code.len());
        }
        if track_arrays {
            array_temporary::replace(
                instructions,
                start,
                &op_offsets,
                &mut locals,
                &mut code,
                &mut analysis,
            );
        }
        if track_pairs {
            materialize = scalar_pair::replace(
                instructions,
                start,
                &op_offsets,
                &mut analysis,
                link,
                &mut locals,
                &mut code,
            );
        }
        if !ctor_candidates.is_empty() {
            arena::replace_allocations(&ctor_candidates, &op_offsets, link, &mut code);
            trivial_ctor::replace(&ctor_candidates, &op_offsets, link, &mut code);
        }
        if matches!(flow, Flow::Return) {
            if let Some(structured) = &mut structured {
                if structured.close_loops_at(block, &mut code) {
                    hoisted_arrays.retain(|_, (_, exit)| *exit != block);
                }
            } else if protected {
                catches.push(code.len());
                catch_block(
                    &active,
                    &labels,
                    &mut locals,
                    pc.unwrap(),
                    depth,
                    link,
                    &mut code,
                );
                catches.push(code.len());
            }
            continue;
        }
        ensure!(dispatch, "method falls through end of Code");
        let fallthrough = if matches!(flow, Flow::Jump(_) | Flow::Switch(_)) {
            None
        } else {
            let target = match &expanded {
                Some(expanded) => expanded.fallthrough.get(&offset),
                None => leaders.get(block + 1),
            };
            Some(*target.context("method falls through end of Code")?)
        };
        let branch = |target, link: &Linker<R>| {
            if expanded.is_none() {
                frame
                    .check_assignable(
                        frames.get(&target).unwrap_or(&initial),
                        |actual, expected| verify_operand_type(owner, link, actual, expected),
                    )
                    .with_context(|| format!("branch to bytecode offset {target}"))?;
            }
            Ok::<_, anyhow::Error>(labels[&target] as i32)
        };
        if let Some(structured) = &mut structured {
            let selector = (matches!(flow, Flow::Conditional(_)) && !frame.stack.is_empty())
                .then(|| {
                    let selector = locals.index(Location::Condition, Value::Int);
                    code.push(W::LocalSet(selector));
                    selector
                });
            for (depth, &ty) in frame.stack.iter().enumerate().rev() {
                code.push(W::LocalSet(locals.index(Location::Operand(depth), ty)));
            }
            match flow {
                Flow::Next => {}
                Flow::Jump(target) => {
                    let target_block = branch(target, link)? as usize;
                    if target_block != block + 1 {
                        code.push(W::Br(structured.depth(block, target_block)));
                    }
                }
                Flow::Conditional(target) => {
                    let target_block = branch(target, link)? as usize;
                    if let Some(selector) = selector {
                        code.push(W::LocalGet(selector));
                    }
                    if target_block == block + 1 {
                        code.push(W::Drop);
                    } else {
                        code.push(W::BrIf(structured.depth(block, target_block)));
                    }
                }
                Flow::Switch(_) => unreachable!("switches use pc dispatch"),
                Flow::Return => unreachable!("return handled before dispatch"),
            }
            if structured.close_loops_at(block, &mut code) {
                hoisted_arrays.retain(|_, (_, exit)| *exit != block);
            }
        } else {
            let pc = pc.unwrap();
            let selector = matches!(flow, Flow::Conditional(_) | Flow::Switch(_)).then(|| {
                let selector = locals.index(Location::Condition, Value::Int);
                code.push(W::LocalSet(selector));
                selector
            });
            for (depth, &ty) in frame.stack.iter().enumerate().rev() {
                code.push(W::LocalSet(locals.index(Location::Operand(depth), ty)));
            }
            let next = fallthrough.map(|offset| labels[&offset] as i32);
            match flow {
                Flow::Next => code.push(W::I32Const(next.unwrap())),
                Flow::Jump(target) => code.push(W::I32Const(branch(target, link)?)),
                Flow::Conditional(target) => code.extend([
                    W::I32Const(branch(target, link)?),
                    W::I32Const(next.unwrap()),
                    W::LocalGet(selector.unwrap()),
                    W::Select,
                ]),
                Flow::Switch(switch) => {
                    lower_switch(switch, selector.unwrap(), branch, link, &mut code)?
                }
                Flow::Return => unreachable!("return handled before dispatch"),
            }
            code.extend([
                W::LocalSet(pc),
                W::Br(depth + if protected { 2 } else { 0 }),
            ]);
        }
        // A handler can be entered before a check succeeds, and a loop
        // header has predecessors that have not been emitted yet.
        if expanded.is_none() {
            let taken = instructions[end - 1]
                .1
                .targets()
                .map(|target| (target, true));
            for (target, branch) in taken.chain(fallthrough.map(|target| (target, false))) {
                if target <= offset || handlers.iter().any(|handler| handler.target == target) {
                    continue;
                }
                if loops.is_some() || !loop_headers.contains(&target) {
                    let extra = guard
                        .filter(|&(outcome, _)| outcome == branch)
                        .map(|(_, slot)| slot);
                    let divisor = FlowFacts::divisor_guard(&instructions[start..end], branch);
                    frame
                        .facts
                        .propagate(&mut incoming_facts, target, extra, divisor);
                }
                if diagnostics {
                    incoming_operands
                        .entry(target)
                        .and_modify(|operands| operands.merge(&frame.operands))
                        .or_insert_with(|| frame.operands.clone());
                }
            }
        }
        // The verifier supplies types at stack maps, but no literal values.
        // Only forward joins have all predecessors available during emission.
        if !legacy {
            for target in instructions[end - 1].1.targets().chain(fallthrough) {
                if target <= offset
                    || !frames.contains_key(&target)
                    || loop_headers.contains(&target) && loops.is_none()
                    || handlers.iter().any(|handler| handler.target == target)
                {
                    continue;
                }
                incoming_hints
                    .entry(target)
                    .and_modify(|incoming| incoming.merge(&frame, link))
                    .or_insert_with(|| IncomingHints {
                        stack: frame.hints.clone(),
                        locals: frame.local_hints.clone(),
                    });
            }
        }
        if fallthrough.is_some() && expanded.is_none() {
            next_frame = Some(frame);
        }
        if protected {
            catches.push(code.len());
            catch_block(&active, &labels, &mut locals, pc.unwrap(), depth, link, &mut code);
            catches.push(code.len());
        }
    }
    if let Some(structured) = structured {
        structured.finish();
    } else if pc.is_some() {
        code.extend([W::End, W::Unreachable, W::End]);
    }
    if let Some((saved, ptr_global)) = arena_restore {
        code.extend([
            W::Unreachable,
            W::End,
            W::Unreachable,
            W::End,
            W::LocalGet(saved),
            W::GlobalSet(ptr_global),
            W::Throw(TAG),
            W::End,
        ]);
    } else {
        code.extend([W::Unreachable, W::End]);
    }
    if let Some(plan) = sequences {
        plan.apply(
            link,
            &mut locals,
            &mut code,
            &mut lines,
            &mut loop_entries,
            |index, reason, last| {
                if let Some(site) = analysis.get(instructions[index].0) {
                    if let Some(last) = last {
                        site.scalar(reason, instructions[last].0);
                    } else {
                        // Element references disappear, but storage is still GC-managed.
                        site.reason = Some(reason);
                    }
                }
            },
        )?;
    }
    let prefix = if let Some(sum) = sum {
        Some(sum.emit(&mut locals, link, &labels))
    } else {
        int_loop.and_then(|plan| plan.emit(link, &mut locals, compute_ticket?))
            .or_else(|| range_loop.and_then(|plan| plan.emit(link, &mut locals, compute_ticket?)))
    };
    if let Some(prefix) = prefix {
        for offset in &mut loop_entries {
            *offset += prefix.len();
        }
        for (offset, _) in &mut lines {
            *offset += prefix.len();
        }
        code.splice(trace_entry..trace_entry, prefix);
    }
    arena::inline_allocations(
        link,
        &mut locals,
        &mut code,
        &mut trace_entry,
        &mut loop_entries,
        &mut lines,
        &mut catches,
    );
    local_slots::optimize(
        &mut locals,
        &mut code,
        &mut trace_entry,
        &mut loop_entries,
        &mut lines,
        &mut catches,
    );
    if !link.arena_plan_is_empty() && !crate::wasm::split::enabled() && method.handlers.is_empty() {
        tree_fold::replace(link, &mut locals, &mut code);
    }
    if matches!(entry, MethodEntry::Internal(_, r) if r.recursive)
        && loop_entries.is_empty()
        && catches.is_empty()
        && trace_entry == 0
        && !crate::wasm::split::enabled()
    {
        recursive_leaf::expand(current, signature, link, &mut locals, &mut code, &mut lines);
    }
    let mut body = Body::new(locals.extra, code);
    body.defer_catches(catches);
    body.loop_entries = loop_entries;
    body.trace = Some(TraceFrame {
        class: link.classes.binary_name(owner),
        method: current.name.clone(),
        descriptor: current.descriptor.clone(),
        sites,
        file: class.source_file.clone(),
        entry: trace_entry,
        app_loader: link.classes.trace_app_loader(link.classes.name(owner)),
        definition: link.classes.trace_definition(link.classes.name(owner)),
        hidden_at_capture: matches!(current.name.as_str(), "<init>" | "fillInStackTrace")
            && link
                .classes
                .ancestors(owner)
                .any(|class| link.classes.builtin(class) == Some(Builtin::Throwable)),
        lines,
    });
    analysis.finish(class, current);
    Ok(body)
}

struct Handler<'a> {
    start: usize,
    end: usize,
    target: usize,
    class: Option<u32>,
    frame: &'a Frame,
}

fn check_exception_edge<R: Read + Seek>(
    owner: u32,
    frame: &Frame,
    target: &Frame,
    operation: &Op,
    link: &mut Linker<R>,
) -> Result<()> {
    if let Op::Call {
        kind: CallKind::Special,
        method,
        ..
    } = operation
        && method.name == CONSTRUCTOR
    {
        let arguments = link.signature(&method.descriptor)?.params.len();
        let receiver = frame
            .stack
            .len()
            .checked_sub(arguments + 1)
            .map(|index| frame.stack[index])
            .context("constructor receiver missing")?;
        if let Value::Uninitialized { allocation, .. } = receiver {
            ensure!(
                allocation.is_some(),
                "exception handler around this or super constructor invocation requires constructor failure support"
            );
            ensure!(
                !target.locals.contains(&Some(receiver)),
                "exception handler retains an uninitialized constructor receiver"
            );
        }
    }
    frame.check_locals(target, |actual, expected| {
        verify_operand_type(owner, link, actual, expected)
    })
}

fn verify_operand_type<R: Read + Seek>(
    owner: u32,
    linker: &Linker<R>,
    actual: Value,
    expected: Value,
) -> Result<bool> {
    if linker.assignable(actual, expected) {
        return Ok(true);
    }
    if let (Value::Ref(actual), Value::Ref(expected)) = (actual, expected) {
        if let Some(missing) = [expected, actual]
            .into_iter()
            .find_map(|class| linker.classes.missing_verification_dependency(class))
        {
            // Comparing two nominal descriptors can require resolving a type
            // before the JVM can determine whether the frame is valid.
            if linker.verifies_references_at_runtime(owner) {
                return Ok(true);
            }
            return Err(MissingVerificationClass(missing.to_owned()).into());
        }
    }
    Ok(false)
}

fn catch_block<R: Read + Seek>(
    handlers: &[&Handler<'_>],
    labels: &BTreeMap<usize, u32>,
    locals: &mut Locals,
    pc: u32,
    depth: u32,
    link: &mut Linker<R>,
    code: &mut Instructions,
) {
    exceptions::close_catch(code);
    let exception = locals.index(Location::CaughtException, Value::Ref(OBJECT));
    let operand = locals.index(Location::Operand(0), Value::Ref(OBJECT));
    code.push(W::LocalSet(exception));
    for handler in handlers {
        if let Some(class) = handler.class {
            code.push(W::LocalGet(exception));
            link.type_test(class, code);
            code.push(W::If(BlockType::Empty));
        }
        code.extend([
            W::LocalGet(exception),
            W::LocalSet(operand),
            W::I32Const(labels[&handler.target] as i32),
            W::LocalSet(pc),
            W::Br(depth + u32::from(handler.class.is_some())),
        ]);
        if handler.class.is_some() {
            code.push(W::End);
        } else {
            return;
        }
    }
    code.extend([W::LocalGet(exception), W::Throw(TAG)]);
}

#[derive(Clone, Copy)]
enum Flow<'a> {
    Next,
    Jump(usize),
    Conditional(usize),
    Switch(&'a Switch),
    Return,
}

fn unresolved_receiver<R: Read + Seek>(link: &mut Linker<R>, name: &str) -> Result<u32> {
    match link.classes.load(name) {
        Err(error) if error.is::<LinkageFailure>() => Ok(OBJECT),
        result => result,
    }
}

pub(super) fn linkage_throw<R: Read + Seek>(
    link: &mut Linker<R>,
    error: anyhow::Error,
    arguments: usize,
    result: Option<Value>,
    code: &mut Instructions,
) -> Result<()> {
    emit_linkage_throw(link, error, None, arguments, result, code)
}

fn emit_linkage_throw<R: Read + Seek>(
    link: &mut Linker<R>,
    error: anyhow::Error,
    class_symbol: Option<(u32, &str)>,
    arguments: usize,
    result: Option<Value>,
    code: &mut Instructions,
) -> Result<()> {
    emit_resolution_error(link, error, class_symbol, arguments, result, false, code)
}

pub(super) fn emit_resolution_error<R: Read + Seek>(
    link: &mut Linker<R>,
    error: anyhow::Error,
    class_symbol: Option<(u32, &str)>,
    arguments: usize,
    result: Option<Value>,
    bootstrap: bool,
    code: &mut Instructions,
) -> Result<()> {
    let Some(failure) = error.downcast_ref::<LinkageFailure>() else {
        return Err(error);
    };
    // Retain the instruction's JVM stack effect for verification of its
    // nominal successor. The block always throws when the instruction runs.
    code.extend(std::iter::repeat_n(W::Drop, arguments));
    code.push(W::Block(result.map_or(BlockType::Empty, |value| {
        BlockType::Result(value.wasm())
    })));
    if let Some(owner) = failure.loader_owner {
        let name = failure
            .message
            .as_deref()
            .expect("failed symbolic class name");
        code.extend([
            W::GlobalGet(link.class_resolution_error(owner, name)),
            W::Throw(TAG),
            W::End,
        ]);
        return Ok(());
    }
    if let Some(failure) = error.downcast_ref::<NestHostFailure>() {
        code.extend([
            W::Call(link.nest_host_failure(failure.clone())),
            W::Unreachable,
            W::End,
        ]);
        return Ok(());
    }
    let class = link.exception(failure.class);
    if let Some(message) = &failure.message {
        let mut cause = W::RefNull(NULL_REF);
        let mut detail = message.as_str();
        if let Some((owner, symbol)) = class_symbol
            && failure.class == Builtin::NoClassDefFoundError
            && failure.definitions.direct.is_none()
        {
            cause = W::Call(link.missing_class_cause(owner, symbol, message));
            // If the array's leaf itself is absent, HotSpot names the
            // symbolic array. An absent dependency of a real leaf keeps
            // the dependency's name.
            if symbol.starts_with('[')
                && symbol
                    .trim_start_matches('[')
                    .strip_prefix('L')
                    .and_then(|leaf| leaf.strip_suffix(';'))
                    == Some(message)
            {
                detail = symbol;
            }
        }
        let locks_cause = matches!(cause, W::Call(_));
        let detail = concat::word(detail, link);
        if bootstrap && locks_cause {
            // The first bootstrap exposes the loader exception. Replaying
            // the failed instruction constructs a fresh error without it.
            let seen = link.global(Value::Int);
            code.extend([W::GlobalGet(seen), W::If(BlockType::Empty)]);
            exceptions::throw_new_with_message(class, W::Call(detail), code);
            code.extend([W::End, W::I32Const(1), W::GlobalSet(seen)]);
        }
        code.extend(exceptions::new_throwable(
            class,
            cause,
            W::Call(detail),
            locks_cause,
        ));
        code.push(W::Throw(TAG));
    } else {
        code.extend(exceptions::throw_new(class));
    }
    code.push(W::End);
    Ok(())
}

// A launcher agent may have added a parent definition since compilation.
// Evaluate operands once, then choose the linked member only for the
// original class. A loader can also relink its own class against a new parent.
fn agent_member_branch<R: Read + Seek>(
    nominal: u32,
    params: &[Value],
    result: Option<Value>,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
    symbolic: impl FnOnce(&mut Linker<R>, &mut Instructions) -> Result<()>,
) -> Result<()> {
    let args: Vec<_> = params
        .iter()
        .enumerate()
        .map(|(i, &kind)| locals.index(Location::Temporary(i), kind))
        .collect();
    code.extend(args.iter().rev().copied().map(W::LocalSet));
    let class = link.builtin_instance(Builtin::Class);
    code.extend([
        W::Call(link.lookup_mirror(nominal).1),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: crate::wasm::dynamic_class::MIRROR_ID,
        },
        W::I32Const(link.classes.mirror_id(nominal)),
        W::I32Ne,
        W::If(result.map_or(BlockType::Empty, |kind| BlockType::Result(kind.wasm()))),
    ]);
    code.extend(args.iter().copied().map(W::LocalGet));
    symbolic(link, code)?;
    code.push(W::Else);
    code.extend(args.into_iter().map(W::LocalGet));
    Ok(())
}

fn emit<'a, R: Read + Seek>(
    (offset, operation, literal_proxy, proof, drop_width): (
        usize,
        &'a Op,
        bool,
        Option<ArrayProof>,
        usize,
    ),
    frame: &mut Frame,
    locals: &mut Locals,
    (owner, current, signature, link): (u32, &MethodRef, &Signature, &mut Linker<R>),
    allocations: &BTreeMap<usize, Allocation>,
    hoisted_arrays: &BTreeMap<u16, (structured::HoistedArray, usize)>,
    staged_loop: Option<&simd::StagedLoop>,
    arena_restore: Option<(u32, u32)>,
    code: &mut Instructions,
) -> Result<Flow<'a>> {
    use Value::Int;
    match operation {
        Op::Nop => {}
        Op::Null => {
            frame.push(Value::Null)?;
            code.push(W::RefNull(NULL_REF));
        }
        Op::New { name, index } => {
            let Allocation { class, deferred } = allocations[&offset];
            let value = Value::Uninitialized {
                class,
                allocation: Some(offset),
            };
            ensure!(
                !frame.stack.contains(&value),
                "allocation site reused with an uninitialized operand"
            );
            for local in &mut frame.locals {
                if *local == Some(value) {
                    *local = None;
                }
            }
            frame.push(value)?;
            if deferred {
                link.emit_class_constant(owner, *index, code)?;
                code.push(W::Call(link.allocate_resolved_object()));
                return Ok(Flow::Next);
            }
            let delegated = link.agent_member_target(owner, class);
            if delegated {
                agent_member_branch(class, &[], Some(value), locals, link, code, |link, code| {
                    link.emit_class_constant(owner, *index, code)?;
                    code.push(W::Call(link.allocate_resolved_object()));
                    Ok(())
                })?;
            }
            match link.allocate(owner, name) {
                Ok(class) => code.extend([W::Call(link.initialize(class)), link.new_object(class)]),
                Err(error) => {
                    emit_linkage_throw(link, error, Some((owner, name)), 0, Some(value), code)?
                }
            }
            if delegated {
                code.push(W::End);
            }
        }
        Op::NewArray(descriptor) => {
            frame.pop(Int)?;
            frame.push(new_array(owner, descriptor, None, locals, link, code)?.0)?;
            frame.mark_nonnull();
        }
        Op::NewReferenceArray { component, index } => {
            let descriptor = arrays::reference_descriptor(component);
            frame.pop(Int)?;
            let (array, exact) = new_array(
                owner,
                &descriptor,
                Some((component, *index)),
                locals,
                link,
                code,
            )?;
            frame.push(array)?;
            if let (Value::Ref(class), true) = (array, exact) {
                frame.set_top_hint(Hint::ExactArray(class));
            }
            frame.mark_nonnull();
        }
        Op::MultiArray {
            class,
            index,
            dimensions,
        } => {
            let rank = class.bytes().take_while(|&byte| byte == b'[').count();
            ensure!(
                *dimensions > 0 && usize::from(*dimensions) <= rank,
                "multianewarray dimensions exceed the array rank"
            );
            for _ in 0..*dimensions {
                frame.pop(Int)?;
            }
            let (array, resolution) = type_operand(owner, class, Some((class, *index)), link)?;
            let result = Value::Ref(array);
            frame.push(result)?;
            let runtime = match resolution {
                TypeResolution::Direct => None,
                TypeResolution::Runtime(index) => Some(index),
                TypeResolution::Failed(error) => {
                    emit_linkage_throw(
                        link,
                        error,
                        Some((owner, class)),
                        usize::from(*dimensions),
                        Some(result),
                        code,
                    )?;
                    return Ok(Flow::Next);
                }
            };
            let constant_sizes = code
                .iter()
                .rev()
                .take(usize::from(*dimensions))
                .take_while(|op| matches!(op, W::I32Const(n) if *n >= 0))
                .count();
            if runtime.is_none() {
                resolve_operand_packages(array, None, link, code);
            }
            if runtime.is_none() && constant_sizes == usize::from(*dimensions) {
                code.push(W::Call(link.array_helper(ArrayHelper::Multi {
                    array,
                    dimensions: *dimensions,
                })));
                frame.mark_nonnull();
                return Ok(Flow::Next);
            }
            let sizes: Vec<_> = (0..usize::from(*dimensions))
                .map(|slot| locals.index(Location::Temporary(slot), Int))
                .collect();
            code.extend(sizes.iter().rev().copied().map(W::LocalSet));
            if let Some(index) = runtime {
                link.emit_class_constant(owner, index, code)?;
            }
            for &size in &sizes[..sizes.len() - constant_sizes] {
                arrays::check_length(size, link.throw_negative_array_size(), code);
            }
            code.extend(sizes.into_iter().map(W::LocalGet));
            if runtime.is_some() {
                let ints = link.classes.load("[I")?;
                code.extend([
                    W::ArrayNewFixed {
                        array_type_index: ints,
                        array_size: u32::from(*dimensions),
                    },
                    W::I32Const(0),
                    W::Call(link.array_helper(ArrayHelper::MultiByClass)),
                ]);
            } else {
                code.push(W::Call(link.array_helper(ArrayHelper::Multi {
                    array,
                    dimensions: *dimensions,
                })));
            }
            frame.mark_nonnull();
        }
        Op::ArrayLength => {
            let receiver_origin = frame.facts.stack.get(&frame.stack.len()).copied();
            let source = frame.source();
            let known = frame.dereference_top();
            let array = frame.pop_top()?;
            ensure!(
                array == Value::Null
                    || matches!(array, Value::Ref(class) if link.classes.component(class).is_some()),
                "arraylength requires an array reference"
            );
            frame.push(Int)?;
            if let Some(Origin::Local(slot) | Origin::NonNullLocal(slot)) = receiver_origin
                && let Some(&(hoisted, _)) = hoisted_arrays.get(&slot)
            {
                code.extend([W::Drop, W::LocalGet(hoisted.len_local)]);
            } else {
                if !known {
                    let temporary = locals.index(Location::Temporary(0), Value::Ref(OBJECT));
                    null_detail::check(
                        code,
                        temporary,
                        link,
                        || "Cannot read the array length".into(),
                        source,
                    );
                }
                code.extend([W::RefCastNonNull(ARRAY_HEAP), W::ArrayLen]);
            }
        }
        Op::ArrayAccess { element, write } => array_access(
            owner,
            *element,
            (*write, proof),
            frame,
            locals,
            link,
            hoisted_arrays,
            staged_loop,
            code,
        )?,
        Op::Constant(number) => {
            let (kind, instruction) = Value::literal(*number);
            frame.push(kind)?;
            if matches!(&instruction, W::I32Const(0)) {
                frame.set_top_hint(Hint::IntZero);
            }
            code.push(instruction);
        }
        Op::String(units) => {
            let (kind, function) = link.string_literal(units);
            frame.push(kind)?;
            frame.mark_nonnull();
            frame.set_top_hint(Hint::StringLiteral(function));
            code.push(W::Call(function));
        }
        Op::DynamicConstant(index) => {
            let (kind, function) = link.dynamic_constant(owner, *index)?;
            frame.push(kind)?;
            code.push(W::Call(function));
        }
        Op::MethodHandleLiteral(index) => {
            let (kind, function) = link.method_handle_literal(owner, *index);
            frame.push(kind)?;
            code.push(W::Call(function));
        }
        Op::MethodTypeLiteral(index, descriptor) => {
            let class = link.emit_method_type_literal(owner, *index, descriptor, code)?;
            frame.push(Value::Ref(class))?;
        }
        Op::ClassLiteral { name, index } if link.dynamic_class_constant(owner, *index, name) => {
            frame.push(link.emit_class_constant(owner, *index, code)?)?;
            // Member class constants still go through the shared resolution
            // cache at execution time. For a known archive definition in the
            // same loader, keep the lookup bound for reflection reachability.
            if link.classes.defined_identity(owner).is_some() {
                if let Some(class) = link.classes.linked_archive_literal(owner, name) {
                    link.class_mirror(class);
                }
            } else if let Ok(class) = link.cast_target(owner, name)
                && link.classes.archive_key(class).is_some()
                && link
                    .classes
                    .same_defining_loader(link.classes.name(owner), name)
            {
                link.class_mirror(class);
                if !link.agent_searchable(class) {
                    frame.set_top_hint(Hint::ClassByName(class));
                }
            }
        }
        Op::ClassLiteral { name, index } => match link.cast_target(owner, name) {
            Ok(class) if name.starts_with('[') && link.agent_type_target(owner, class) => {
                frame.push(link.emit_class_constant(owner, *index, code)?)?;
                frame.mark_nonnull();
            }
            Ok(class) => {
                let (kind, function) = link.lookup_mirror(class);
                frame.push(kind)?;
                frame.mark_nonnull();
                if !link.agent_searchable(class) {
                    frame.set_top_hint(Hint::ClassLiteral(class));
                }
                code.push(W::Call(function));
            }
            Err(error) if link.defer_missing_class_constant(owner, &error) => {
                frame.push(link.emit_class_constant(owner, *index, code)?)?;
            }
            Err(error) => {
                let kind = Value::Ref(link.classes.load_builtin(Builtin::Class));
                frame.push(kind)?;
                emit_linkage_throw(link, error, Some((owner, name)), 0, Some(kind), code)?;
            }
        },
        Op::Load(kind, slot) => {
            let found = frame.local(*slot)?;
            ensure!(
                found == *kind || kind.is_reference() && found.is_reference(),
                "local {slot} is not initialized as {kind:?}"
            );
            frame.push(found)?;
            if found.is_reference() {
                let origin = if frame.facts.locals.contains(slot) {
                    Origin::NonNullLocal(*slot)
                } else {
                    Origin::Local(*slot)
                };
                frame.facts.stack.insert(frame.stack.len(), origin);
            }
            if let Some(&hint) = frame.local_hints.get(slot) {
                frame.set_top_hint(hint);
            }
            code.push(W::LocalGet(locals.index(Location::Java(*slot), found)));
        }
        Op::Store(kind, slot) => {
            let hint = frame.hint_from_top(1);
            let known = frame.facts.known(frame.stack.len());
            let found = frame.pop_top()?;
            ensure!(
                found == *kind
                    || kind.is_reference()
                        && (found.is_reference() || matches!(found, Value::ReturnAddress(_))),
                "operand stack expected {kind:?}, found {found:?}"
            );
            frame.store(*slot, found, hint)?;
            // A receiver below the stored value can still refer to the old local.
            for written in *slot..=*slot + (found.slots() - 1) as u16 {
                frame.facts.invalidate(written);
            }
            if known {
                frame.facts.locals.insert(*slot);
            }
            code.push(W::LocalSet(locals.index(Location::Java(*slot), found)));
        }
        Op::Increment(slot, increment) => {
            ensure!(frame.local(*slot)? == Int, "iinc requires an int local");
            frame.local_hints.remove(slot);
            frame.facts.invalidate(*slot);
            let local = locals.index(Location::Java(*slot), Int);
            code.extend([
                W::LocalGet(local),
                W::I32Const(*increment),
                W::I32Add,
                W::LocalSet(local),
            ]);
        }
        Op::Drop(width) => code.extend(frame.take_slots(*width)?.iter().map(|_| W::Drop)),
        Op::Duplicate { width, beneath } => rearrange(frame, locals, *width, *beneath, true, code)?,
        Op::Swap => rearrange(frame, locals, 1, 1, false, code)?,
        Op::Monitor(operation) => {
            if link.classes.target_release() >= 17
                && matches!(
                    operation,
                    super::monitor::Operation::Tracking(super::monitor::TraceAction::Enter(_))
                )
            {
                let temporary = locals.index(Location::Temporary(0), Value::Ref(OBJECT));
                null_detail::check(
                    code,
                    temporary,
                    link,
                    || "Cannot enter synchronized block".into(),
                    frame.source(),
                );
            }
            frame.pop_verified(owner, Value::Ref(OBJECT), link)?;
            code.push(W::Call(link.monitor(*operation)));
        }
        Op::Throw => {
            let source = frame.source();
            let throwable = link.catch_type(None)?;
            frame.pop_verified(owner, Value::Ref(throwable), link)?;
            let temporary = locals.index(Location::Temporary(0), Value::Ref(throwable));
            null_detail::check(
                code,
                temporary,
                link,
                || "Cannot throw exception".into(),
                source,
            );
            code.push(W::Throw(TAG));
            return Ok(Flow::Return);
        }
        Op::Divide { value, remainder } => {
            frame.pop(*value)?;
            frame.pop(*value)?;
            frame.push(*value)?;
            match value {
                Value::Float | Value::Double => code.push(W::Call(link.floating_remainder(*value))),
                _ if divide_by_constant(*value, *remainder, code) => {}
                _ if frame
                    .facts
                    .safe_divisor(code.last(), locals, *value, *remainder) =>
                {
                    code.push(match (*value == Value::Long, *remainder) {
                        (true, true) => W::I64RemS,
                        (true, false) => W::I64DivS,
                        (false, true) => W::I32RemS,
                        (false, false) => W::I32DivS,
                    });
                }
                _ => divide(
                    *value,
                    *remainder,
                    locals,
                    link.exception(Builtin::ArithmeticException),
                    concat::word("/ by zero", link),
                    code,
                ),
            }
        }
        Op::Numeric {
            left,
            right,
            output,
            instructions,
        } => {
            if let Some(kind) = right {
                frame.pop(*kind)?;
            }
            frame.pop(*left)?;
            frame.push(*output)?;
            code.extend(instructions.iter().cloned());
        }
        Op::Compare(kind, unordered) => {
            frame.pop(*kind)?;
            frame.pop(*kind)?;
            frame.push(Int)?;
            compare(*kind, *unordered, locals, code);
        }
        Op::InvokeDynamic(index) => {
            let (call, function) = link.dynamic_call(owner, *index, current, offset)?;
            for &param in call.params.iter().rev() {
                frame.pop_verified(owner, param, link)?;
            }
            if let Some(result) = call.result {
                frame.push(result)?;
            }
            code.push(W::Call(function));
        }
        Op::Call {
            kind,
            method,
            interface,
            index,
            class_index,
        } => {
            use crate::wasm::dynamic_class::InvocationKind;
            let invocation = match kind {
                CallKind::Static => InvocationKind::Static,
                CallKind::Special => InvocationKind::Special,
                CallKind::Virtual => InvocationKind::Virtual,
                CallKind::Interface(_) => InvocationKind::Interface,
            };
            let call = link.signature(&method.descriptor)?;
            let result_origin =
                if matches!(kind, CallKind::Static) && method.class == "java/util/Objects" {
                    frame.facts.objects_call(method, frame.stack.len())
                } else {
                    None
                };
            let call_proof = if matches!(kind, CallKind::Static)
                && !*interface
                && method.descriptor.starts_with("([")
            {
                match (call.params.as_slice(), frame.stack.as_slice()) {
                    ([Value::Ref(_), Int], _) => proof,
                    ([Value::Ref(_), Int, Value::Ref(_)], [.., Value::Ref(array), Int, value])
                        if link.classes.component(*array).is_some_and(|component| {
                            matches!(component, Component::Reference(_))
                                && store_proven(
                                    owner,
                                    component,
                                    Some(*value),
                                    frame.hint_from_top(3),
                                    link,
                                )
                        }) =>
                    {
                        Some(ArrayProof::Assignable)
                    }
                    _ => None,
                }
            } else {
                None
            };
            let reduction =
                if matches!(kind, CallKind::Static) && !*interface && call_proof.is_none() {
                    Reduction::analyze(owner, method, method == current, &call, drop_width, frame, link)
                } else {
                    None
                };
            let first_argument = frame.hint_from_top(call.params.len());
            let second_argument = frame.hint_from_top(call.params.len().saturating_sub(1));
            let receiver_hint = frame.hint_from_top(call.params.len() + 1);
            let hash_receiver = if matches!(kind, CallKind::Virtual)
                && !*interface
                && method.class == "java/lang/String"
                && method.name == "hashCode"
                && method.descriptor == "()I"
                && frame.facts.known(frame.stack.len())
            {
                receiver_hint
            } else {
                None
            };
            let last_argument = frame.hint_from_top(1);
            let literal = last_argument.filter(|hint| {
                matches!(hint, Hint::StringLiteral(_))
                    && method.name == CONSTRUCTOR
                    && frame.facts.known(frame.stack.len())
            });
            let mut result_hint = None;
            if let CallKind::Interface(count) = kind {
                ensure!(
                    usize::from(*count)
                        == 1 + call.params.iter().map(|param| param.slots()).sum::<usize>(),
                    "invokeinterface count does not match its descriptor"
                );
            }
            let fixed_stream = matches!(kind, CallKind::Virtual)
                && !*interface
                && method.class == "java/lang/Class"
                && method.name == "getResourceAsStream"
                && method.descriptor == "(Ljava/lang/String;)Ljava/io/InputStream;"
                && matches!(receiver_hint, Some(Hint::ClassLiteral(class)) if class == owner)
                && frame.facts.known(frame.stack.len().saturating_sub(1));
            let path = match first_argument {
                Some(Hint::StringLiteral(id)) if frame.facts.known(frame.stack.len()) => Some(id),
                _ => None,
            };
            for &param in call.params.iter().rev() {
                frame.pop_verified(owner, param, link)?;
            }
            if fixed_stream && link.builtin_stream(owner, path, code)? {
                let class = link.classes.load_builtin(Builtin::Class);
                frame.pop_verified(owner, Value::Ref(class), link)?;
                frame.push(call.result.unwrap())?;
                return Ok(Flow::Next);
            }
            if method.name != CONSTRUCTOR
                && (link.classes.archive_key(owner).is_some()
                    || link.classes.defined_identity(owner).is_some())
            {
                let nominal = link.classes.nominal_verification_type(&method.class)?;
                if !matches!(kind, CallKind::Special) && link.agent_member_target(owner, nominal) {
                    let target = if invocation.is_static() {
                        link.call(owner, method, *interface)
                    } else {
                        link.virtual_call(owner, method, *interface)
                            .map(|(function, _)| function)
                    };
                    let mut params = call.params.clone();
                    if !invocation.is_static() {
                        let receiver = if *interface { OBJECT } else { nominal };
                        frame.pop_verified(owner, Value::Ref(receiver), link)?;
                        params.insert(0, Value::Ref(receiver));
                    }
                    if let Some(result) = call.result {
                        frame.push(result)?;
                    }
                    agent_member_branch(
                        nominal,
                        &params,
                        call.result,
                        locals,
                        link,
                        code,
                        |link, code| {
                            link.emit_symbolic_invocation(
                                owner,
                                *index,
                                *class_index,
                                &method.descriptor,
                                invocation,
                                code,
                            )
                        },
                    )?;
                    match target {
                        Ok(function) => code.push(W::Call(function)),
                        Err(mut error) => {
                            link.invocation_error_message(
                                method, invocation, *interface, &mut error,
                            );
                            linkage_throw(link, error, params.len(), call.result, code)?;
                        }
                    }
                    code.push(W::End);
                    return Ok(Flow::Next);
                }
                if link
                    .classes
                    .missing_verification_dependency(nominal)
                    .is_some()
                {
                    if !invocation.is_static() {
                        let receiver = match invocation {
                            InvocationKind::Special => owner,
                            InvocationKind::Interface => OBJECT,
                            _ => nominal,
                        };
                        frame.pop_verified(owner, Value::Ref(receiver), link)?;
                    }
                    if let Some(result) = call.result {
                        frame.push(result)?;
                    }
                    link.emit_symbolic_invocation(
                        owner,
                        *index,
                        *class_index,
                        &method.descriptor,
                        invocation,
                        code,
                    )?;
                    return Ok(Flow::Next);
                }
            }
            let target = match kind {
                CallKind::Static => link
                    .call_with_proof(
                        owner,
                        method,
                        *interface,
                        [first_argument, second_argument],
                        literal_proxy,
                        (call_proof, reduction),
                    )
                    .map(|function| {
                        result_hint = link.get_class_hint(function, None);
                        Some(function)
                    }),
                CallKind::Special if method.name == CONSTRUCTOR => {
                    let receiver = frame.pop_top()?;
                    let Value::Uninitialized { class, allocation } = receiver else {
                        bail!("constructor requires an uninitialized receiver");
                    };
                    let deferred = allocation.is_some_and(|site| allocations[&site].deferred);
                    let (selected, failure) = if deferred {
                        (link.classes.nominal_verification_type(&method.class)?, None)
                    } else {
                        link.classes.verification_operand(&method.class)?
                    };
                    if allocation.is_some() {
                        ensure!(
                            selected == class,
                            "constructor must initialize the allocated class"
                        );
                    } else {
                        ensure!(
                            current.name == CONSTRUCTOR
                                && (selected == owner
                                    || link.classes.parent(owner) == Some(selected)),
                            "constructor must call its own or its direct superclass constructor"
                        );
                    }
                    ensure!(call.result.is_none(), "constructor must return void");
                    if allocation.is_some()
                        && !deferred
                        && link.agent_member_target(owner, selected)
                    {
                        let mut params = call.params.clone();
                        params.insert(0, Value::Ref(OBJECT));
                        agent_member_branch(
                            selected,
                            &params,
                            None,
                            locals,
                            link,
                            code,
                            |link, code| {
                                code.push(W::Call(
                                    link.resolved_constructor(owner, *index, method),
                                ));
                                Ok(())
                            },
                        )?;
                        match link.construct_with_literal(owner, method, selected, class, None) {
                            Ok(Some(function)) => code.push(W::Call(function)),
                            Ok(None) => code.push(W::Drop),
                            Err(error) => linkage_throw(link, error, params.len(), None, code)?,
                        }
                        code.push(W::End);
                        frame.initialize(receiver, class);
                        return Ok(Flow::Next);
                    }
                    let target = match failure {
                        Some(error) => Err(error),
                        None if deferred => {
                            Ok(Some(link.resolved_constructor(owner, *index, method)))
                        }
                        None => link.construct_with_literal(
                            owner,
                            method,
                            selected,
                            class,
                            literal.map(|hint| (hint, &mut *code)),
                        ),
                    };
                    frame.initialize(receiver, class);
                    target
                }
                _ => {
                    let target = if matches!(kind, CallKind::Special) {
                        link.special_call(owner, method, *interface)
                    } else if matches!(kind, CallKind::Virtual)
                        && !*interface
                        && method.class == "java/lang/Object"
                        && method.name == "clone"
                        && method.descriptor == "()Ljava/lang/Object;"
                        && let Some(&Value::Ref(array)) = frame.stack.last()
                        && link.classes.component(array).is_some()
                    {
                        // Older compilers can name Object as the owner of an
                        // array clone. The array's clone method is public even
                        // though the declaration in Object is protected.
                        Ok((link.array_helper(ArrayHelper::Clone), array))
                    } else {
                        link.virtual_call_with_hints(
                            owner,
                            method,
                            *interface,
                            receiver_hint,
                            [first_argument, second_argument, last_argument],
                        )
                    };
                    let (function, receiver) = match target {
                        Ok((function, receiver)) => (Ok(Some(function)), receiver),
                        Err(error) if error.is::<LinkageFailure>() => {
                            let receiver = match kind {
                                CallKind::Interface(_) => OBJECT,
                                CallKind::Special => owner,
                                _ => unresolved_receiver(link, &method.class)?,
                            };
                            (Err(error), receiver)
                        }
                        Err(error) => return Err(error),
                    };
                    if let Ok(Some(index)) = function {
                        result_hint = if matches!(kind, CallKind::Virtual)
                            && method.class == "java/lang/Class"
                            && method.name == "getName"
                            && method.descriptor == "()Ljava/lang/String;"
                        {
                            link.class_name_hint(receiver_hint)
                        } else if matches!(method.name.as_str(), "getMethod" | "getDeclaredMethod") {
                            link.reflected_name_hint(index, first_argument)
                        } else {
                            link.get_class_hint(index, frame.stack.last().copied())
                        };
                        if link.classes.target_release() >= 17 {
                            if !frame.dereference_top() {
                                null_detail::invocation(
                                    frame,
                                    locals,
                                    link,
                                    code,
                                    method,
                                    &call.params,
                                )?;
                            }
                        } else if link.checks_virtual_receiver(index) {
                            frame.dereference_top();
                        }
                    }
                    frame.pop_verified(owner, Value::Ref(receiver), link)?;
                    function
                }
            };
            if let Some(kind) = call.result {
                frame.push(kind)?;
                if let Some(origin) = result_origin {
                    frame.facts.stack.insert(frame.stack.len(), origin);
                }
                if (kind.is_reference() || kind == Int) && frame.producer.is_some() {
                    frame.describe(Source::returned(null_detail::method_name(method)?));
                }
                if let Some(hint) = result_hint {
                    frame.set_top_hint(hint);
                }
            }
            match target {
                Ok(Some(function)) => {
                    #[cfg(feature = "native-access")]
                    {
                        super::native_access::restricted(owner, method, link, code)?;
                        if let Some(load) = super::native_access::caller_target(owner, method, link, code) {
                            code.push(W::Call(load));
                            return Ok(Flow::Next);
                        }
                    }
                    if matches!(kind, CallKind::Static) && !*interface
                        && method.class == "java/lang/Character" && method.name == "charCount"
                        && method.descriptor == "(I)I" && link.direct_method(function, method)
                        && !crate::wasm::split::enabled()
                    {
                        code.extend([W::I32Const(0x10000), W::I32GeS, W::I32Const(1), W::I32Add]);
                        return Ok(Flow::Next);
                    }
                    if locals.code_points && matches!(kind, CallKind::Virtual) && !*interface
                        && method.class == "java/lang/String"
                        && string_reads::inline(offset, method, function, locals, link, code).is_some()
                    {
                        return Ok(Flow::Next);
                    }
                    if let Some(reduction) = link.reduction(function) {
                        reduction.arguments(&call.params, locals, code);
                        code.push(W::Call(function));
                        return Ok(Flow::Next);
                    }
                    if matches!(kind, CallKind::Virtual) && !*interface
                        && method.class == "java/lang/StringBuilder" && method.name == "append"
                        && append::inline(offset, method, function, last_argument, locals, link, code).is_some()
                    {
                        frame.mark_nonnull();
                        return Ok(Flow::Next);
                    }
                    if matches!(kind, CallKind::Static)
                        && leaf::inline(owner, method, function, link, locals, code).is_some()
                    {
                        return Ok(Flow::Next);
                    }
                    if matches!(kind, CallKind::Static)
                        && frame
                            .facts
                            .division_helper(method, function, locals, link, code)
                    {
                        return Ok(Flow::Next);
                    }
                    if matches!(kind, CallKind::Interface(_) | CallKind::Virtual)
                        && let Some(wrapped) = link.decorator_self_call(owner, current, function, method)
                    {
                        code.extend([W::LocalGet(0), W::Call(wrapped)]);
                        return Ok(Flow::Next);
                    }
                    if !hash_receiver.is_some_and(|hint| link.literal_hash(hint, function, code)) {
                        code.push(W::Call(function));
                    }
                }
                Ok(None) => code.push(W::Drop), // java.lang.Object constructor
                Err(mut error) => {
                    link.invocation_error_message(method, invocation, *interface, &mut error);
                    linkage_throw(
                        link,
                        error,
                        call.params.len() + usize::from(!invocation.is_static()),
                        call.result,
                        code,
                    )?;
                }
            }
        }
        Op::Field {
            field,
            index,
            class_index,
            write,
            is_static,
        } => {
            if let Some((kind, mirror)) = link.primitive_type_field(field, *is_static, *write)? {
                frame.push(kind)?;
                code.push(W::Call(mirror));
                return Ok(Flow::Next);
            }
            let nominal = link.classes.nominal_verification_type(&field.class)?;
            if link
                .classes
                .missing_verification_dependency(nominal)
                .is_some()
                && (link.classes.archive_key(owner).is_some()
                    || link.classes.defined_identity(owner).is_some())
            {
                let kind = field_type(&field.descriptor, |name| {
                    link.classes.nominal_verification_type(name)
                })?;
                if *write {
                    frame.pop_verified(owner, kind, link)?;
                }
                if !is_static {
                    frame.pop_verified(owner, Value::Ref(nominal), link)?;
                }
                if !write {
                    frame.push(kind)?;
                }
                link.emit_symbolic_field(
                    owner,
                    *index,
                    *class_index,
                    field,
                    crate::wasm::dynamic_class::FieldOperation::new(*is_static, *write),
                    current,
                    code,
                )?;
                return Ok(Flow::Next);
            }
            let (slot, failure) = match link.field(owner, current, field, *is_static, *write) {
                Ok(slot) => (Some(slot), None),
                Err(error) if error.is::<LinkageFailure>() => (None, Some(error)),
                Err(error) => return Err(error),
            };
            let kind = if let Some(slot) = &slot {
                slot.kind
            } else {
                field_type(&field.descriptor, |class| {
                    link.classes.verification_type(class)
                })?
            };
            if *write {
                frame.pop_verified(owner, kind, link)?;
            }
            let source = (!is_static).then(|| frame.source()).flatten();
            let known = !is_static && frame.dereference_top();
            if !is_static {
                let receiver = frame.pop_top()?;
                let (declaring, expected) = if let Some(slot) = &slot {
                    (slot.owner, slot.receiver)
                } else {
                    let symbolic = unresolved_receiver(link, &field.class)?;
                    (symbolic, symbolic)
                };
                let early_write = *write
                    && declaring == owner
                    && expected == owner
                    && current.name == CONSTRUCTOR
                    && receiver
                        == (Value::Uninitialized {
                            class: owner,
                            allocation: None,
                        });
                ensure!(
                    early_write
                        || verify_operand_type(owner, link, receiver, Value::Ref(expected))?,
                    "incompatible instance field receiver"
                );
            }
            let result = (!write).then_some(kind);
            if let Some(result) = result {
                frame.push(result)?;
            }
            let delegated = link.agent_member_target(owner, nominal);
            if delegated {
                let params: Vec<_> = (!is_static)
                    .then_some(Value::Ref(nominal))
                    .into_iter()
                    .chain(write.then_some(kind))
                    .collect();
                agent_member_branch(
                    nominal,
                    &params,
                    result,
                    locals,
                    link,
                    code,
                    |link, code| {
                        link.emit_symbolic_field(
                            owner,
                            *index,
                            *class_index,
                            field,
                            crate::wasm::dynamic_class::FieldOperation::new(*is_static, *write),
                            current,
                            code,
                        )
                    },
                )?;
            }
            if let Some(error) = failure {
                linkage_throw(
                    link,
                    error,
                    usize::from(!is_static) + usize::from(*write),
                    result,
                    code,
                )?;
                if delegated {
                    code.push(W::End);
                }
                return Ok(Flow::Next);
            }
            if !write && (kind.is_reference() || kind == Int) && frame.producer.is_some() {
                let path = if *is_static {
                    Source::name(format!("{}.{}", field.class.replace('/', "."), field.name))
                } else {
                    Source::field(source.clone(), &field.name)
                };
                frame.describe(path);
            }
            let slot = slot.unwrap();
            // A callback compiled in another image can capture a concrete
            // builtin in an instance field. Its constructor ran in the
            // originating image, just like those of callback arguments.
            if !write && !is_static && link.classes.defined_identity(slot.owner).is_some() {
                link.retain_callback_receiver(slot.kind);
            }
            if let Some(check) = slot.constraint {
                code.push(W::Call(check));
            }
            if *is_static {
                code.push(W::Call(link.initialize(slot.owner)));
                if *write {
                    code.extend(narrow(&field.descriptor));
                    code.push(W::GlobalSet(slot.index));
                } else {
                    code.push(W::GlobalGet(slot.index));
                }
            } else {
                let heap = HeapType::Concrete(slot.owner);
                let value = write.then(|| {
                    let temporary = locals.index(Location::Temporary(0), slot.kind);
                    code.extend(narrow(&field.descriptor));
                    code.push(W::LocalSet(temporary));
                    temporary
                });
                if !known {
                    let receiver = locals.index(Location::Temporary(1), Value::Ref(slot.owner));
                    null_detail::check(
                        code,
                        receiver,
                        link,
                        || {
                            let action = if *write { "assign" } else { "read" };
                            format!("Cannot {action} field \"{}\"", field.name)
                        },
                        source,
                    );
                }
                if let Some(layout) = link.arena_field_layout(slot.owner) {
                    arena::emit_field_access(layout, slot.index, value, locals, code);
                } else if let Some(temporary) = value {
                    code.extend([
                        W::RefCastNonNull(heap),
                        W::LocalGet(temporary),
                        W::StructSet {
                            struct_type_index: slot.owner,
                            field_index: slot.index,
                        },
                    ]);
                } else {
                    code.extend([
                        W::RefCastNonNull(heap),
                        W::StructGet {
                            struct_type_index: slot.owner,
                            field_index: slot.index,
                        },
                    ]);
                }
            }
            if delegated {
                code.push(W::End);
            }
        }
        Op::Cast {
            class: symbol,
            index,
            test,
        } => {
            let source = frame.source();
            let origin = frame.facts.stack.get(&frame.stack.len()).copied();
            frame.pop_verified(owner, Value::Ref(OBJECT), link)?;
            let (class, resolution) = type_operand(owner, symbol, Some((symbol, *index)), link)?;
            let result = if *test { Int } else { Value::Ref(class) };
            frame.push(result)?;
            if *test {
                if let Some(Origin::Local(slot)) = origin {
                    frame.facts.stack.insert(
                        frame.stack.len(),
                        Origin::Guard {
                            slot,
                            when_true: true,
                        },
                    );
                }
            } else {
                if let Some(origin) = origin {
                    frame.facts.stack.insert(frame.stack.len(), origin);
                }
                if let Some(source) = source {
                    frame.describe(source);
                }
            }
            if let TypeResolution::Runtime(index) = resolution {
                let reference = locals.index(Location::Temporary(0), Value::Ref(OBJECT));
                // The first successful check resolves the constant and
                // checks access normally. Cache only positive exact matches
                // on nominal final classes within one method invocation.
                let cached = (!*test && link.classes.archive_key(class).is_some()
                    && link.classes.defined_identity(owner).is_none()
                    && link.classes.defined_identity(class).is_none()
                    && link.classes.access(class) & crate::java::classfile::FINAL != 0
                    && link.classes.system_loader().is_none()
                    && !link.agent_type_target(owner, class)
                    && !crate::wasm::split::enabled()).then(|| locals.fresh_i32());
                if let Some(flag) = cached {
                    trace_optimization("resolved-cast");
                    code.extend([
                        W::LocalSet(reference),
                        W::Block(BlockType::Result(result.wasm())),
                        W::LocalGet(reference),
                        W::LocalGet(flag),
                        W::LocalGet(reference),
                        W::RefTestNonNull(HeapType::Concrete(class)),
                        W::I32And,
                        W::BrIf(0),
                    ]);
                }
                code.extend([
                    W::LocalTee(reference),
                    W::RefIsNull,
                    W::If(BlockType::Result(result.wasm())),
                    if *test {
                        W::I32Const(0)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                    W::Else,
                ]);
                link.emit_class_constant(owner, index, code)?;
                let target = locals.index(Location::Temporary(1), Value::Ref(OBJECT));
                if !test {
                    code.push(W::LocalTee(target));
                }
                code.extend([
                    W::LocalGet(reference),
                    W::Call(super::documents::virtual_call(
                        Builtin::Class,
                        "isInstance",
                        "(Ljava/lang/Object;)Z",
                        link,
                    )?),
                ]);
                if !test {
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    link.cast_failure(reference, W::LocalGet(target), code);
                    code.extend([W::End, W::LocalGet(reference)]);
                }
                if let Some(flag) = cached {
                    code.extend([
                        W::LocalGet(reference),
                        W::RefTestNonNull(HeapType::Concrete(class)),
                        W::LocalSet(flag), W::End,
                    ]);
                }
                code.push(W::End);
                return Ok(Flow::Next);
            }
            if let TypeResolution::Failed(error) = resolution {
                code.extend([
                    W::RefIsNull,
                    W::If(BlockType::Result(result.wasm())),
                    if *test {
                        W::I32Const(0)
                    } else {
                        W::RefNull(NULL_REF)
                    },
                    W::Else,
                ]);
                emit_linkage_throw(link, error, Some((owner, symbol)), 0, Some(result), code)?;
                code.push(W::End);
                return Ok(Flow::Next);
            }
            resolve_operand_packages(class, Some(locals), link, code);
            if *test {
                link.type_test(class, code);
            } else {
                let temporary = locals.index(Location::Temporary(0), Value::Ref(class));
                link.bytecode_cast(class, temporary, code);
            }
        }
        Op::Jump(target) => return Ok(Flow::Jump(*target)),
        Op::EnterSubroutine { address, target } => {
            frame.push(Value::ReturnAddress(*address))?;
            // The destination was bound by the verifier for this call site.
            code.push(W::I32Const(0));
            return Ok(Flow::Jump(*target));
        }
        Op::Jsr { .. } | Op::Ret(_) => unreachable!("legacy subroutines must be expanded"),
        Op::Branch { target, comparison } => {
            match comparison {
                Comparison::Int { instruction, unary } => {
                    frame.pop(Int)?;
                    if *unary {
                        code.push(W::I32Const(0));
                    } else {
                        frame.pop(Int)?;
                    }
                    code.push(instruction.clone());
                }
                Comparison::Reference { equal, unary } => {
                    frame.pop_verified(owner, Value::Ref(OBJECT), link)?;
                    if *unary && !link.arena_plan_is_empty() && arena::test_link(code, *equal) {
                        return Ok(Flow::Conditional(*target));
                    }
                    if *unary {
                        code.push(W::RefIsNull);
                    } else {
                        frame.pop_verified(owner, Value::Ref(OBJECT), link)?;
                        code.push(W::RefEq);
                    }
                    if !equal {
                        code.push(W::I32Eqz);
                    }
                }
            }
            return Ok(Flow::Conditional(*target));
        }
        Op::Switch(switch) => {
            frame.pop(Int)?;
            return Ok(Flow::Switch(switch));
        }
        Op::Return(kind) => {
            ensure!(
                !frame.uninitialized_this,
                "constructor returns before its superclass is initialized"
            );
            match (*kind, signature.result) {
                (None, None) => {}
                (Some(opcode), Some(wanted))
                    if opcode == wanted || opcode.is_reference() && wanted.is_reference() =>
                {
                    frame.pop_verified(owner, wanted, link)?;
                }
                _ => bail!("return opcode does not match method descriptor"),
            }
            if let Some((saved, ptr_global)) = arena_restore {
                code.extend([W::LocalGet(saved), W::GlobalSet(ptr_global)]);
            }
            code.push(W::Return);
            return Ok(Flow::Return);
        }
    }
    Ok(Flow::Next)
}

fn lower_switch<R: Read + Seek>(
    switch: &Switch,
    selector: u32,
    branch: impl Fn(usize, &Linker<R>) -> Result<i32>,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Result<()> {
    let default = branch(switch.default, link)?;
    match &switch.cases {
        SwitchCases::Table { low, targets } => {
            let targets = targets
                .iter()
                .copied()
                .map(|target| branch(target, link))
                .collect::<Result<Vec<_>>>()?;
            let mut labels = targets.clone();
            labels.push(default);
            labels.sort_unstable();
            labels.dedup();
            let depth = |label: &i32| labels.binary_search(label).unwrap() as u32;
            code.push(W::Block(BlockType::Result(ValType::I32)));
            code.extend((0..labels.len()).map(|_| W::Block(BlockType::Empty)));
            code.extend([
                W::LocalGet(selector),
                W::I32Const(*low),
                W::I32Sub,
                W::BrTable(
                    Cow::Owned(targets.iter().map(depth).collect()),
                    depth(&default),
                ),
            ]);
            for (index, &label) in labels.iter().enumerate() {
                code.extend([
                    W::End,
                    W::I32Const(label),
                    W::Br((labels.len() - index - 1) as u32),
                ]);
            }
            code.push(W::End);
        }
        SwitchCases::Lookup(pairs) => {
            let mut pairs = pairs
                .iter()
                .map(|&(key, target)| Ok((key, branch(target, link)?)))
                .collect::<Result<Vec<_>>>()?;
            pairs.retain(|&(_, label)| label != default);
            if !link.sparse_switch(&pairs, selector, default, code) {
                lookup_switch(&pairs, selector, default, code);
            }
        }
    }
    Ok(())
}

// Resolving an array type loads its leaf class without initializing it.
// Casts and instanceof skip resolution entirely for a null reference.
fn resolve_operand_packages<R: Read + Seek>(
    class: u32,
    cast_locals: Option<&mut Locals>,
    link: &mut Linker<R>,
    code: &mut Instructions,
) {
    let Some(element) = link.classes.array_element_class(class) else {
        return;
    };
    let packages = link.hierarchy_packages(element);
    if packages.is_empty() {
        return;
    }
    let reference = cast_locals.map(|locals| {
        let temp = locals.index(Location::Temporary(0), Value::Ref(OBJECT));
        code.extend([
            W::LocalTee(temp),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        temp
    });
    code.extend(packages.into_iter().flat_map(|f| [W::Call(f), W::Drop]));
    if let Some(temp) = reference {
        code.extend([W::End, W::LocalGet(temp)]);
    }
}

fn new_array<R: Read + Seek>(
    owner: u32,
    descriptor: &str,
    component: Option<(&str, u16)>,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Result<(Value, bool)> {
    let (class, resolution) = type_operand(owner, descriptor, component, link)?;
    let result = Value::Ref(class);
    // A trailing literal is the actual operand on every incoming path.
    // Do not skip class resolution, even for a constant length.
    let nonnegative = matches!(code.last(), Some(W::I32Const(n)) if *n >= 0);
    if let TypeResolution::Runtime(index) = resolution {
        let length = locals.index(Location::Temporary(0), Value::Int);
        code.push(W::LocalSet(length));
        // A declared member can share its constant pool entry with reflection.
        // Resolve it normally until we see the exact compiled array mirror.
        // Only archive owners have a stable binding for the instance lifetime.
        let cache = if !crate::wasm::split::enabled()
            && link.classes.defined_identity(owner).is_none()
            && let Some((name, _)) = component
            && link.dynamic_class_constant(owner, index, name)
            && let Some(Component::Reference(leaf)) = link.classes.component(class)
            && link.classes.file(leaf).is_some()
            && link.classes.defined_identity(leaf).is_none()
            && link.classes.name(leaf) == name
            && link.classes.missing_verification_dependency(class).is_none()
            && link.classes.missing_verification_dependency(leaf).is_none()
        {
            let bound = link.global(Value::Int);
            code.extend([
                W::Block(BlockType::Result(exceptions::PAYLOAD)),
                W::GlobalGet(bound),
                W::If(BlockType::Empty),
            ]);
            if !nonnegative {
                arrays::check_length(length, link.throw_negative_array_size(), code);
            }
            code.extend([W::LocalGet(length), link.new_array(class), W::Br(1), W::End]);
            Some(bound)
        } else {
            None
        };
        link.emit_class_constant(owner, index, code)?;
        if !nonnegative {
            arrays::check_length(length, link.throw_negative_array_size(), code);
        }
        code.push(W::Call(link.array_class()));
        if let Some(bound) = cache {
            let resolved = locals.index(Location::Temporary(1), Value::Ref(OBJECT));
            let mirror = link.builtin_instance(Builtin::Class);
            // Filter IDs before calling a factory to avoid initiating unrelated
            // classes. Equal names or IDs alone do not prove loader identity.
            code.extend([
                W::LocalTee(resolved),
                W::RefCastNonNull(HeapType::Concrete(mirror)),
                W::StructGet {
                    struct_type_index: mirror,
                    field_index: crate::wasm::dynamic_class::MIRROR_ID,
                },
                W::I32Const(link.classes.mirror_id(class)),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(resolved),
                W::Call(link.class_mirror(class).1),
                W::RefEq,
                W::If(BlockType::Empty),
                W::I32Const(1),
                W::GlobalSet(bound),
                W::LocalGet(length),
                link.new_array(class),
                W::Br(2),
                W::End,
                W::End,
                W::LocalGet(resolved),
            ]);
        }
        code.extend([
            W::LocalGet(length),
            W::Call(link.array_helper(ArrayHelper::NewByClass)),
        ]);
        if cache.is_some() {
            code.push(W::End);
        }
        return Ok((result, false));
    }

    let exact = matches!(resolution, TypeResolution::Direct);
    if exact && component.is_some() {
        resolve_operand_packages(class, None, link, code);
    }
    if let TypeResolution::Failed(error) = resolution {
        let symbol = component.map_or(&descriptor[1..], |(name, _)| name);
        emit_linkage_throw(link, error, Some((owner, symbol)), 1, Some(result), code)?;
    } else if nonnegative {
        code.push(link.new_array(class));
    } else {
        let length = locals.index(Location::Temporary(0), Value::Int);
        code.push(W::LocalSet(length));
        arrays::check_length(length, link.throw_negative_array_size(), code);
        code.extend([W::LocalGet(length), link.new_array(class)]);
    }
    Ok((result, exact))
}

enum TypeResolution {
    Direct,
    Runtime(u16),
    Failed(anyhow::Error),
}

fn type_operand<R: Read + Seek>(
    owner: u32,
    type_name: &str,
    constant: Option<(&str, u16)>,
    link: &mut Linker<R>,
) -> Result<(u32, TypeResolution)> {
    if let Some((name, index)) = constant
        && link.dynamic_class_constant(owner, index, name)
    {
        let class = link.classes.nominal_verification_type(type_name)?;
        return Ok((class, TypeResolution::Runtime(index)));
    }

    let (class, failure) = link.classes.verification_operand(type_name)?;
    if let Some((_, index)) = constant
        && link.agent_type_target(owner, class)
    {
        // Resolve the original constant pool entry. For anewarray this is
        // the component type, for multianewarray it is the full array type.
        return Ok((class, TypeResolution::Runtime(index)));
    }
    let resolution = match failure.or_else(|| link.check_class_access(owner, class).err()) {
        Some(error) => {
            if let Some((_, index)) = constant
                && link.defer_missing_class_constant(owner, &error)
            {
                TypeResolution::Runtime(index)
            } else {
                TypeResolution::Failed(error)
            }
        }
        None => TypeResolution::Direct,
    };
    Ok((class, resolution))
}

fn lookup_switch(pairs: &[(i32, i32)], selector: u32, default: i32, code: &mut Instructions) {
    let (before, after) = pairs.split_at(pairs.len() / 2);
    let Some((&(key, label), after)) = after.split_first() else {
        code.push(W::I32Const(default));
        return;
    };
    code.extend([
        W::LocalGet(selector),
        W::I32Const(key),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(label),
        W::Else,
    ]);
    if before.is_empty() || after.is_empty() {
        lookup_switch(
            if before.is_empty() { after } else { before },
            selector,
            default,
            code,
        );
    } else {
        code.extend([
            W::LocalGet(selector),
            W::I32Const(key),
            W::I32LtS,
            W::If(BlockType::Result(ValType::I32)),
        ]);
        lookup_switch(before, selector, default, code);
        code.push(W::Else);
        lookup_switch(after, selector, default, code);
        code.push(W::End);
    }
    code.push(W::End);
}

// The verifier accepts covariant arrays. Only an allocation with known
// identity or a non-array final component rules out a narrower runtime type.
fn store_proven<R: Read + Seek>(
    owner: u32,
    component: Component,
    stored: Option<Value>,
    hint: Option<Hint>,
    link: &Linker<R>,
) -> bool {
    if stored == Some(Value::Null) {
        return true;
    }
    let (Component::Reference(declared), Some(Value::Ref(value))) = (component, stored) else {
        return false;
    };
    if crate::wasm::split::enabled() || link.verifies_references_at_runtime(owner) {
        return false;
    }
    let classes = &link.classes;
    let target = match hint {
        Some(Hint::ExactArray(array)) => match classes.component(array) {
            Some(Component::Reference(actual)) => actual,
            _ => return false,
        },
        _ if classes.access(declared) & crate::java::classfile::FINAL != 0 => declared,
        _ => return false,
    };
    // An interface verification type alone does not prove implementation.
    classes.component(target).is_none()
        && !classes.is_interface(target)
        && [target, value].into_iter().all(|class| {
            classes.defined_identity(class).is_none()
                && classes.missing_verification_dependency(class).is_none()
        })
        && classes.is_assignable(value, target)
}

fn array_access<R: Read + Seek>(
    owner: u32,
    element: Element,
    (write, proof): (bool, Option<ArrayProof>),
    frame: &mut Frame,
    locals: &mut Locals,
    link: &mut Linker<R>,
    hoisted_arrays: &BTreeMap<u16, (structured::HoistedArray, usize)>,
    staged_loop: Option<&simd::StagedLoop>,
    code: &mut Instructions,
) -> Result<()> {
    use Value::{Int, Null, Ref};
    let stored = frame.stack.last().copied();
    if write {
        let operand = element.null_component().kind();
        frame.pop_verified(owner, operand, link)?;
    }
    let checked = proof == Some(ArrayProof::InBounds)
        || write && frame.checked_index == Some(frame.stack.len());
    let subscript = frame.source();
    frame.pop(Int)?;
    let receiver_origin = frame.facts.stack.get(&frame.stack.len()).copied();
    let source = frame.source();
    let array_hint = frame.hint_from_top(1);
    let known = frame.dereference_top();
    let receiver = frame.pop_top()?;
    let (class, component) = match receiver {
        Ref(class) => (
            class,
            link.classes
                .component(class)
                .context("array access requires an array reference")?,
        ),
        Null => {
            let component = element.null_component();
            let descriptor = match component {
                Component::Primitive(code) => format!("[{}", char::from(code)),
                Component::Reference(_) => "[Ljava/lang/Object;".into(),
            };
            (link.classes.load(&descriptor)?, component)
        }
        _ => bail!("array access requires an initialized array reference"),
    };
    element.verify(component)?;
    let kind = component.kind();
    let reference = matches!(component, Component::Reference(_));
    let heap = if reference {
        link.classes
            .reference_array()
            .expect("reference array storage exists")
    } else {
        class
    };
    let needs_store_check = write
        && reference
        && proof != Some(ArrayProof::Assignable)
        && !store_proven(owner, component, stored, array_hint, link);
    let (index, value) = (
        locals.index(Location::Temporary(1), Int),
        locals.index(Location::Temporary(2), kind),
    );
    if write {
        code.push(W::LocalSet(value));
    }
    code.push(W::LocalSet(index));
    let hoisted = match receiver_origin {
        Some(Origin::Local(slot) | Origin::NonNullLocal(slot)) => hoisted_arrays
            .get(&slot)
            .map(|&(h, _)| (slot, h))
            .filter(|(_, h)| h.heap == heap),
        _ => None,
    };
    if let Some((slot, hoisted)) = hoisted {
        code.push(W::Drop);
        if !checked {
            code.extend([
                W::LocalGet(hoisted.len_local),
                W::LocalGet(index),
                W::I32LeU,
                W::If(BlockType::Empty),
            ]);
            if let Some(staged) = staged_loop {
                staged.emit_flush(link, code);
            }
            code.extend(exceptions::throw_new(
                link.exception(Builtin::ArrayIndexOutOfBoundsException),
            ));
            code.push(W::End);
        }
        if let Some(staged) = staged_loop
            && let Some(staged_arr) = staged.find(slot)
        {
            if write {
                code.extend([
                    W::LocalGet(staged.active_local),
                    W::If(BlockType::Empty),
                    W::LocalGet(staged_arr.mem_base_local),
                    W::LocalGet(index),
                    W::I32Const(staged_arr.elem.shift()),
                    W::I32Shl,
                    W::I32Add,
                    W::LocalGet(value),
                    staged_arr.elem.scalar_store(0),
                    W::Else,
                    W::LocalGet(hoisted.ref_local),
                    W::LocalGet(index),
                    W::LocalGet(value),
                    W::ArraySet(heap),
                    W::End,
                ]);
            } else {
                frame.push(kind)?;
                if kind == Int && frame.producer.is_some() {
                    frame.describe(Source::array(source, subscript));
                }
                code.extend([
                    W::LocalGet(staged.active_local),
                    W::If(BlockType::Result(staged_arr.elem.val_type())),
                    W::LocalGet(staged_arr.mem_base_local),
                    W::LocalGet(index),
                    W::I32Const(staged_arr.elem.shift()),
                    W::I32Shl,
                    W::I32Add,
                    staged_arr.elem.scalar_load(0),
                    W::Else,
                    W::LocalGet(hoisted.ref_local),
                    W::LocalGet(index),
                    component.get(heap),
                    W::End,
                ]);
            }
            return Ok(());
        }
        if needs_store_check {
            code.extend([
                W::LocalGet(hoisted.ref_local),
                W::LocalGet(value),
                W::Call(link.array_helper(ArrayHelper::Store)),
            ]);
        }
        code.extend([W::LocalGet(hoisted.ref_local), W::LocalGet(index)]);
    } else if !checked {
        let typed = locals.typed_ref(heap);
        if !known {
            let array = locals.index(Location::Temporary(0), Ref(OBJECT));
            null_detail::check(
                code,
                array,
                link,
                || {
                    let action = if write { "store to" } else { "load from" };
                    format!(
                        "Cannot {action} {} array",
                        null_detail::element_name(element)
                    )
                },
                source.clone(),
            );
        }
        code.extend([
            W::RefCastNonNull(HeapType::Concrete(heap)),
            W::LocalTee(typed),
        ]);
        arrays::check_index_on_stack(
            index,
            link.exception(Builtin::ArrayIndexOutOfBoundsException),
            code,
        );
        if needs_store_check {
            code.extend([
                W::LocalGet(typed),
                W::LocalGet(value),
                W::Call(link.array_helper(ArrayHelper::Store)),
            ]);
        }
        code.extend([W::LocalGet(typed), W::LocalGet(index)]);
    } else {
        let array = locals.index(Location::Temporary(0), Ref(OBJECT));
        code.push(W::LocalSet(array));
        if needs_store_check {
            code.extend([
                W::LocalGet(array),
                W::LocalGet(value),
                W::Call(link.array_helper(ArrayHelper::Store)),
            ]);
        }
        code.extend([
            W::LocalGet(array),
            W::RefCastNonNull(HeapType::Concrete(heap)),
            W::LocalGet(index),
        ]);
    }
    if write {
        code.push(W::LocalGet(value));
        if component == Component::Primitive(b'Z') {
            code.extend(narrow("Z"));
        }
        code.push(W::ArraySet(heap));
    } else {
        frame.push(if receiver == Null && reference {
            Null
        } else {
            kind
        })?;
        if (reference || kind == Int) && frame.producer.is_some() {
            frame.describe(Source::array(source, subscript));
        }
        code.push(component.get(heap));
    }
    Ok(())
}

// The last Wasm instruction, if a literal, is the divisor on every path.
// Keep the dividend evaluation even when the result is always zero.
fn divide_by_constant(kind: Value, remainder: bool, code: &mut Instructions) -> bool {
    let divisor = match (kind, code.last()) {
        (Value::Int, Some(W::I32Const(n))) => i64::from(*n),
        (Value::Long, Some(W::I64Const(n))) => *n,
        _ => return false,
    };
    let long = kind == Value::Long;
    match (divisor, remainder) {
        (0, _) => return false,
        (1, false) => *code.last_mut().unwrap() = W::Nop,
        (-1 | 1, true) => {
            *code.last_mut().unwrap() = W::Drop;
            code.push(if long { W::I64Const(0) } else { W::I32Const(0) });
        }
        // Wasm div_s traps on MIN / -1. Multiplication wraps as Java requires.
        (-1, false) => code.push(if long { W::I64Mul } else { W::I32Mul }),
        (_, true) => code.push(if long { W::I64RemS } else { W::I32RemS }),
        (_, false) => code.push(if long { W::I64DivS } else { W::I32DivS }),
    }
    true
}

fn divide(
    kind: Value,
    remainder: bool,
    locals: &mut Locals,
    exception: u32,
    message: u32,
    code: &mut Instructions,
) {
    let left = locals.index(Location::Temporary(0), kind);
    let right = locals.index(Location::Temporary(1), kind);
    let (zero, minus_one, eqz, eq, sub, div, rem) = if kind == Value::Long {
        (
            W::I64Const(0),
            W::I64Const(-1),
            W::I64Eqz,
            W::I64Eq,
            W::I64Sub,
            W::I64DivS,
            W::I64RemS,
        )
    } else {
        (
            W::I32Const(0),
            W::I32Const(-1),
            W::I32Eqz,
            W::I32Eq,
            W::I32Sub,
            W::I32DivS,
            W::I32RemS,
        )
    };
    code.extend([
        W::LocalSet(right),
        W::LocalSet(left),
        W::LocalGet(right),
        eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::new_throwable(
        exception,
        W::RefNull(NULL_REF),
        W::Call(message),
        false,
    ));
    code.push(W::Throw(TAG));
    code.push(W::End);
    if remainder {
        code.extend([W::LocalGet(left), W::LocalGet(right), rem]);
    } else {
        // JVM negation already has the wrapping semantics for MIN_VALUE / -1.
        code.extend([
            W::LocalGet(right),
            minus_one,
            eq,
            W::If(BlockType::Result(kind.wasm())),
            zero,
            W::LocalGet(left),
            sub,
            W::Else,
            W::LocalGet(left),
            W::LocalGet(right),
            div,
            W::End,
        ]);
    }
}

fn rearrange(
    frame: &mut Frame,
    locals: &mut Locals,
    width: usize,
    beneath: usize,
    duplicate: bool,
    code: &mut Instructions,
) -> Result<()> {
    let height = frame.stack.len();
    let sources: Vec<_> = (height.saturating_sub(width + beneath) + 1..=height)
        .map(|i| {
            (
                frame.operands.get(i),
                frame.facts.stack.get(&i).copied(),
                frame.hints.get(&(i - 1)).copied(),
            )
        })
        .collect();
    let top = frame.take_slots(width)?;
    // In postfix expressions dup_x2 / dup2_x2 inserts a copy of the
    // previous value under the checked pair. Both operands move together.
    let move_pair = duplicate && beneath == 2 && frame.checked_index == Some(frame.stack.len());
    let bottom = frame.take_slots(beneath)?;
    if move_pair && bottom.len() == 2 {
        frame.checked_index = Some(height);
    }
    let first = sources.len() - top.len() - bottom.len();
    let upper = top
        .into_iter()
        .enumerate()
        .map(|(index, kind)| (index + bottom.len(), kind));
    let lower = bottom.iter().copied().enumerate();
    for (temporary, kind) in lower.clone().chain(upper.clone()).rev() {
        code.push(W::LocalSet(
            locals.index(Location::Temporary(temporary), kind),
        ));
    }
    let repeat = duplicate.then_some(upper.clone()).into_iter().flatten();
    for (temporary, kind) in upper.chain(lower).chain(repeat) {
        frame.push(kind)?;
        let (source, origin, hint) = &sources[first + temporary];
        // javac duplicates the array/object reference for initializer stores and calls.
        if let Some(hint @ (Hint::ExactArray(_) | Hint::ExactClass(_))) = hint {
            frame.set_top_hint(*hint);
        }
        if let Some(source) = source {
            frame.describe(source.clone());
        }
        if let Some(origin) = origin {
            frame.facts.stack.insert(frame.stack.len(), *origin);
        }
        code.push(W::LocalGet(
            locals.index(Location::Temporary(temporary), kind),
        ));
    }
    Ok(())
}

fn compare(kind: Value, unordered: i32, locals: &mut Locals, code: &mut Instructions) {
    let (less, greater, equal) = match kind {
        Value::Long => (W::I64LtS, W::I64GtS, W::I64Eq),
        Value::Float => (W::F32Lt, W::F32Gt, W::F32Eq),
        Value::Double => (W::F64Lt, W::F64Gt, W::F64Eq),
        Value::Int => unreachable!("decoder uses direct branches for int comparisons"),
        _ => unreachable!("numeric comparison cannot consume a reference"),
    };
    let left = locals.index(Location::Temporary(0), kind);
    let right = locals.index(Location::Temporary(1), kind);
    let operands = [W::LocalGet(left), W::LocalGet(right)];
    code.extend([W::LocalSet(right), W::LocalSet(left)]);
    code.extend(operands.clone());
    code.extend([
        less,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
    ]);
    code.extend(operands.clone());
    code.extend([
        greater,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    if unordered == 0 {
        code.push(W::I32Const(0));
    } else {
        code.extend([W::I32Const(0), W::I32Const(unordered)]);
        code.extend(operands);
        code.extend([equal, W::Select]);
    }
    code.extend([W::End, W::End]);
}

struct IncomingHints {
    stack: BTreeMap<usize, Hint>,
    locals: BTreeMap<u16, Hint>,
}

impl IncomingHints {
    fn merge<R: Read + Seek>(&mut self, frame: &Frame, link: &mut Linker<R>) {
        // Absence on even one path invalidates the bound for that slot.
        fn join<K: Ord, R: Read + Seek>(
            result: &mut BTreeMap<K, Hint>,
            path: &BTreeMap<K, Hint>,
            link: &mut Linker<R>,
        ) {
            result.retain(|slot, hint| {
                let Some(merged) = path
                    .get(slot)
                    .and_then(|other| link.merge_hint(*hint, *other))
                else {
                    return false;
                };
                *hint = merged;
                true
            });
        }
        join(&mut self.stack, &frame.hints, link);
        join(&mut self.locals, &frame.local_hints, link);
    }
}

#[derive(Clone)]
struct Frame {
    operands: null_detail::Operands,
    producer: Option<usize>,
    facts: FlowFacts,
    // Value stack height through the index of a successfully read pair.
    checked_index: Option<usize>,
    locals: Vec<Option<Value>>,
    stack: Vec<Value>,
    // A declared frame starts without hints until its incoming paths are joined.
    hints: BTreeMap<usize, Hint>,
    local_hints: BTreeMap<u16, Hint>,
    slots: usize,
    max_locals: usize,
    max_stack: usize,
    uninitialized_this: bool,
}

impl Frame {
    fn expire_subroutines(&mut self, expired: &[usize]) {
        for slot in &mut self.locals {
            if matches!(slot, Some(Value::ReturnAddress(address)) if expired.contains(address)) {
                *slot = None;
            }
        }
        for operand in &mut self.stack {
            if matches!(operand, Value::ReturnAddress(address) if expired.contains(address)) {
                *operand = Value::ReturnAddress(0);
            }
        }
    }

    fn new(
        locals: impl IntoIterator<Item = Option<Value>>,
        stack: Vec<Value>,
        method: &Code,
    ) -> Result<Self> {
        let mut slots = Vec::new();
        for local in locals {
            slots.push(local);
            if local.is_some_and(|kind| kind.slots() == 2) {
                slots.push(None);
            }
        }
        let max_locals = usize::from(method.max_locals);
        let max_stack = usize::from(method.max_stack);
        let used = stack.iter().map(|kind| kind.slots()).sum();
        let uninitialized_this = slots.iter().flatten().chain(stack.iter()).any(|value| {
            matches!(
                value,
                Value::Uninitialized {
                    allocation: None,
                    ..
                }
            )
        });
        ensure!(slots.len() <= max_locals, "frame locals exceed max_locals");
        ensure!(used <= max_stack, "frame operand stack exceeds max_stack");
        Ok(Self {
            operands: null_detail::Operands::default(),
            producer: None,
            facts: FlowFacts::default(),
            checked_index: None,
            locals: slots,
            stack,
            hints: BTreeMap::new(),
            local_hints: BTreeMap::new(),
            slots: used,
            max_locals,
            max_stack,
            uninitialized_this,
        })
    }

    fn check_assignable(
        &self,
        expected: &Self,
        mut assignable: impl FnMut(Value, Value) -> Result<bool>,
    ) -> Result<()> {
        ensure!(
            self.stack.len() == expected.stack.len(),
            "inconsistent operand stack at control-flow merge"
        );
        for (&actual, &expected) in self.stack.iter().zip(&expected.stack) {
            ensure!(
                assignable(actual, expected)?,
                "inconsistent operand stack at control-flow merge"
            );
        }
        self.check_locals(expected, assignable)
    }

    fn check_locals(
        &self,
        expected: &Self,
        mut assignable: impl FnMut(Value, Value) -> Result<bool>,
    ) -> Result<()> {
        ensure!(
            self.uninitialized_this == expected.uninitialized_this,
            "inconsistent constructor initialization state at control-flow merge"
        );
        for (slot, kind) in expected.locals.iter().enumerate() {
            if let Some(kind) = kind {
                ensure!(
                    assignable(self.local(slot as u16)?, *kind)?,
                    "inconsistent type for local {slot} at control-flow merge"
                );
            }
        }
        Ok(())
    }

    fn local(&self, slot: u16) -> Result<Value> {
        self.locals
            .get(usize::from(slot))
            .copied()
            .flatten()
            .with_context(|| format!("local {slot} is not initialized"))
    }

    fn initialize(&mut self, previous: Value, class: u32) {
        // A successful new/dup/invokespecial initializes every remaining alias.
        if matches!(
            previous,
            Value::Uninitialized {
                allocation: Some(_),
                ..
            }
        ) {
            for (index, &operand) in self.stack.iter().enumerate() {
                if operand == previous {
                    self.facts.stack.insert(index + 1, Origin::NonNull);
                    self.hints.insert(index, Hint::ExactClass(class));
                }
            }
            for (slot, &local) in self.locals.iter().enumerate() {
                if local == Some(previous) {
                    self.facts.locals.insert(slot as u16);
                    self.local_hints
                        .insert(slot as u16, Hint::ExactClass(class));
                }
            }
        }
        for value in self
            .locals
            .iter_mut()
            .flatten()
            .chain(self.stack.iter_mut())
        {
            if *value == previous {
                *value = Value::Ref(class);
            }
        }
        if matches!(
            previous,
            Value::Uninitialized {
                allocation: None,
                ..
            }
        ) {
            self.uninitialized_this = false;
        }
    }

    fn store(&mut self, local: u16, kind: Value, hint: Option<Hint>) -> Result<()> {
        let slot = usize::from(local);
        let end = slot + kind.slots();
        ensure!(end <= self.max_locals, "local {slot} exceeds max_locals");
        if self.locals.len() < end {
            self.locals.resize(end, None);
        }
        if slot > 0 && self.locals[slot - 1].is_some_and(|kind| kind.slots() == 2) {
            self.locals[slot - 1] = None;
        }
        self.locals[slot] = Some(kind);
        self.local_hints.remove(&local);
        if let Some(hint) = hint {
            self.local_hints.insert(local, hint);
        }
        if kind.slots() == 2 {
            self.locals[slot + 1] = None;
            self.local_hints.remove(&(local + 1));
        }
        Ok(())
    }

    fn push(&mut self, kind: Value) -> Result<()> {
        self.slots += kind.slots();
        ensure!(
            self.slots <= self.max_stack,
            "operand stack exceeds max_stack"
        );
        self.stack.push(kind);
        Ok(())
    }

    fn pop(&mut self, expected: Value) -> Result<()> {
        self.pop_assignable(expected, |actual, expected| Ok(actual == expected))
    }

    fn pop_verified<R: Read + Seek>(
        &mut self,
        owner: u32,
        expected: Value,
        link: &Linker<R>,
    ) -> Result<()> {
        self.pop_assignable(expected, |actual, expected| {
            verify_operand_type(owner, link, actual, expected)
        })
    }

    fn pop_assignable(
        &mut self,
        expected: Value,
        mut assignable: impl FnMut(Value, Value) -> Result<bool>,
    ) -> Result<()> {
        let kind = self.pop_top()?;
        ensure!(
            assignable(kind, expected)?,
            "operand stack expected {expected:?}, found {kind:?}"
        );
        Ok(())
    }

    fn pop_top(&mut self) -> Result<Value> {
        let kind = self.stack.pop().context("operand stack underflow")?;
        if self.checked_index == Some(self.stack.len() + 1) {
            self.checked_index = None;
        }
        self.facts.stack.remove(&(self.stack.len() + 1));
        self.operands.pop(self.stack.len() + 1);
        self.hints.remove(&self.stack.len());
        self.slots -= kind.slots();
        Ok(kind)
    }

    fn mark_nonnull(&mut self) {
        self.facts.stack.insert(self.stack.len(), Origin::NonNull);
    }

    // A successful dereference proves the local non-null on normal continuation.
    fn dereference_top(&mut self) -> bool {
        let height = self.stack.len();
        match self.facts.stack.get(&height) {
            Some(Origin::NonNull | Origin::NonNullLocal(_)) => true,
            Some(Origin::Local(slot)) => !self.facts.locals.insert(*slot),
            Some(Origin::Guard { .. }) | None => false,
        }
    }

    fn set_top_hint(&mut self, hint: Hint) {
        self.hints.insert(self.stack.len() - 1, hint);
    }

    fn hint_from_top(&self, depth: usize) -> Option<Hint> {
        self.stack
            .len()
            .checked_sub(depth)
            .and_then(|index| self.hints.get(&index).copied())
    }

    fn take_slots(&mut self, mut width: usize) -> Result<Vec<Value>> {
        let mut values = Vec::with_capacity(width);
        while width > 0 {
            let value = self.pop_top()?;
            width = width
                .checked_sub(value.slots())
                .context("stack operation splits a category-2 operand")?;
            values.push(value);
        }
        values.reverse();
        Ok(values)
    }
}

fn read_stack_maps(
    method: &Code,
    signature: &Signature,
    reference: &mut impl FnMut(u8, &mut Reader<'_>) -> Result<Value>,
) -> Result<BTreeMap<usize, Frame>> {
    let mut frames = BTreeMap::new();
    method.visit_stack_maps(
        signature.params.iter().copied().map(Some).collect(),
        |input| verification_type(input, reference),
        |value| value.context("unusable operand in StackMapTable frame"),
        |_, offset, locals, stack| {
            frames.insert(offset, Frame::new(locals.iter().copied(), stack, method)?);
            Ok(())
        },
    )?;
    Ok(frames)
}

fn verification_type(
    input: &mut Reader<'_>,
    reference: &mut impl FnMut(u8, &mut Reader<'_>) -> Result<Value>,
) -> Result<Option<Value>> {
    Ok(match input.u8()? {
        0 => None,
        1 => Some(Value::Int),
        2 => Some(Value::Float),
        3 => Some(Value::Double),
        4 => Some(Value::Long),
        tag => Some(reference(tag, input)?),
    })
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Location {
    Java(u16),
    Operand(usize),
    Temporary(usize),
    LoopField,
    Presence(u16),
    GroupMatcher,
    IteratorStep,
    StringHash,
    AppendLiteral(u32),
    ProgramCounter,
    Condition,
    CaughtException,
}

struct Locals {
    indices: HashMap<(Location, Value), u32>,
    typed_refs: HashMap<u32, u32>,
    extra: Vec<ValType>,
    params: u32,
    append: Option<append::Scratch>,
    back_edges: Vec<std::ops::RangeInclusive<usize>>,
    code_points: bool,
    string_scans: BTreeMap<usize, (u32, u32)>,
}

impl Locals {
    fn new(signature: &Signature) -> Self {
        let mut slot = 0;
        let mut indices = HashMap::new();
        for (index, &kind) in signature.params.iter().enumerate() {
            indices.insert((Location::Java(slot), physical_local(kind)), index as u32);
            slot += kind.slots() as u16;
        }
        Self {
            indices,
            typed_refs: HashMap::new(),
            extra: Vec::new(),
            params: signature.params.len() as u32,
            append: None,
            back_edges: Vec::new(),
            code_points: false,
            string_scans: BTreeMap::new(),
        }
    }

    fn index(&mut self, location: Location, kind: Value) -> u32 {
        *self
            .indices
            .entry((location, physical_local(kind)))
            .or_insert_with(|| {
                let index = self.params + self.extra.len() as u32;
                self.extra.push(kind.wasm());
                index
            })
    }

    fn typed_ref(&mut self, heap: u32) -> u32 {
        *self.typed_refs.entry(heap).or_insert_with(|| {
            let index = self.params + self.extra.len() as u32;
            self.extra.push(ValType::Ref(wasm_encoder::RefType {
                nullable: true,
                heap_type: HeapType::Concrete(heap),
            }));
            index
        })
    }

    fn fresh_typed_ref(&mut self, heap: u32) -> u32 {
        let index = self.params + self.extra.len() as u32;
        self.extra.push(ValType::Ref(wasm_encoder::RefType {
            nullable: true,
            heap_type: HeapType::Concrete(heap),
        }));
        index
    }

    fn fresh_i32(&mut self) -> u32 {
        let index = self.params + self.extra.len() as u32;
        self.extra.push(ValType::I32);
        index
    }

    fn fresh_v128(&mut self) -> u32 {
        let index = self.params + self.extra.len() as u32;
        self.extra.push(ValType::V128);
        index
    }
}

fn physical_local(kind: Value) -> Value {
    match kind {
        Value::ReturnAddress(_) => Value::Int,
        kind if kind.is_reference() => Value::Ref(OBJECT),
        kind => kind,
    }
}
