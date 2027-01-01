use std::{borrow::Cow, mem::size_of, ops::Range};

use wasm_encoder::{BlockType, Encode, Function, HeapType, Instruction as W, ValType};

use crate::wasm::archive_runtime::stack_trace::Frame as TraceFrame;

use super::{exceptions, identity, threads::scheduler};

mod catches;
pub(super) use catches::Effect;

// Function types follow the GC layouts. Resolve these symbolic indices
// when emitting bodies, after the set of reachable classes is known.
pub(super) const RUNNABLE_CALL: u32 = u32::MAX - 3;
pub(super) const SUPPLIER_CALL: u32 = u32::MAX - 4;

pub(super) struct Body {
    locals: Vec<ValType>,
    code: Instructions,
    pub(super) loop_entries: Vec<usize>,
    pub(super) trace: Option<TraceFrame>,
}

enum Instructions {
    Guarded(Box<catches::Guarded>),
    Decoded(Vec<W<'static>>),
    Packed(Box<PackedInstructions>),
}

// Keep ordinary instructions in their final encoding. Relocations retain
// their logical indices and instruction order until the layout is final.
struct PackedInstructions {
    bytes: Box<[u8]>,
    relocations: Box<[Relocation]>,
}

struct Relocation {
    span: Range<usize>,
    instruction: W<'static>,
}

#[derive(Clone, Copy)]
pub(super) struct FunctionTarget {
    pub index: u32,
    pub arm: Option<u8>,
    pub empty_initializer: bool,
}

impl FunctionTarget {
    pub fn direct(self) -> u32 {
        assert!(
            self.arm.is_none(),
            "a grouped function cannot be used without its selector"
        );
        self.index
    }
}

#[derive(Clone, Copy)]
pub(super) struct Emission<'a> {
    pub targets: &'a [FunctionTarget],
    pub host_counters: Option<&'a [Option<u32>]>,
    pub globals: Option<&'a [u32]>,
    pub imported_references: &'a std::collections::BTreeMap<u32, (i32, u32)>,
    pub ticks: [Option<(u32, Option<u32>)>; 2],
    pub thread_types: Option<u32>,
    pub runnable_call: Option<u32>,
    pub supplier_call: Option<u32>,
    pub local_mirror_index: Option<(u32, u32)>,
    pub trace_on_throw: Option<u32>,
    pub trace_on_suspend: Option<u32>,
}

impl Body {
    pub(super) fn new(locals: impl IntoIterator<Item = ValType>, code: Vec<W<'static>>) -> Self {
        Self {
            locals: locals.into_iter().collect(),
            code: Instructions::Decoded(code),
            loop_entries: Vec::new(),
            trace: None,
        }
    }

    pub(super) fn decoded(&self) -> Option<&[W<'static>]> {
        match &self.code {
            Instructions::Decoded(code) => Some(code),
            Instructions::Packed(_) | Instructions::Guarded(_) => None,
        }
    }

    pub(super) fn redirect_call(&mut self, from: u32, to: u32) {
        if let Instructions::Decoded(code) = &mut self.code {
            for op in code {
                if matches!(op, W::Call(index) if *index == from) {
                    *op = W::Call(to);
                }
            }
        }
    }

    pub(super) fn into_instructions(self) -> Vec<W<'static>> {
        let Instructions::Decoded(code) = self.code else {
            unreachable!("only unpacked bodies can contribute instructions to another body");
        };
        code
    }

    pub(super) fn prepend(&mut self, prefix: impl IntoIterator<Item = W<'static>>) {
        let Instructions::Decoded(code) = &mut self.code else {
            unreachable!("only unpacked bodies receive late prefixes");
        };
        code.splice(..0, prefix);
    }

    pub(super) fn compact(&mut self) {
        let Instructions::Decoded(code) = &self.code else {
            return;
        };
        // Keep short bodies in their original allocation.
        if code.len() < 32 {
            return;
        }
        let mut bytes = Vec::with_capacity(code.len());
        let mut relocations = Vec::new();
        let mut marks = Marks::new(&self.loop_entries, self.trace.as_ref());
        let mut loop_entries = Vec::with_capacity(self.loop_entries.len());
        let mut lines = Vec::with_capacity(marks.lines.len());
        let mut entry = usize::MAX;
        for (ordinal, instruction) in code.iter().enumerate() {
            let start = bytes.len();
            let mark = marks.take(ordinal);
            if mark.entry {
                entry = start;
            }
            if let Some(line) = mark.line {
                lines.push((start, line));
            }
            if mark.loop_entry {
                loop_entries.push(start);
            }
            instruction.encode(&mut bytes);
            if retains_instruction(instruction) {
                relocations.push(Relocation {
                    span: start..bytes.len(),
                    instruction: instruction.clone(),
                });
            }
        }
        let packed_size = size_of::<PackedInstructions>()
            + bytes.len()
            + relocations.len() * size_of::<Relocation>();
        if packed_size >= code.capacity() * size_of::<W<'static>>() {
            return;
        }
        self.code = Instructions::Packed(Box::new(PackedInstructions {
            bytes: bytes.into_boxed_slice(),
            relocations: relocations.into_boxed_slice(),
        }));
        self.loop_entries = loop_entries;
        if let Some(trace) = &mut self.trace {
            trace.entry = entry;
            trace.lines = lines;
        }
    }

    pub(super) fn linkage_instructions(&self) -> impl Iterator<Item = &W<'static>> {
        let (decoded, relocations) = match &self.code {
            Instructions::Decoded(code) => (code.as_slice(), &[][..]),
            Instructions::Guarded(body) => (body.code.as_slice(), &[][..]),
            Instructions::Packed(packed) => (&[][..], packed.relocations.as_ref()),
        };
        decoded
            .iter()
            .chain(relocations.iter().map(|relocation| &relocation.instruction))
    }

    pub(super) fn locals(&self) -> &[ValType] {
        &self.locals
    }

    pub(super) fn emit(
        self,
        emission: Emission<'_>,
        identity: &mut identity::Layout,
    ) -> (Function, Option<TraceFrame>) {
        let mut function = emission.function(&self.locals);
        let trace = self.write(&mut function, emission, identity);
        (function, trace)
    }

    pub(super) fn emit_batch(
        arms: Vec<Self>,
        selector: u32,
        result: Option<ValType>,
        emission: Emission<'_>,
        identity: &mut identity::Layout,
    ) -> Function {
        let mut function = emission.function(&arms[0].locals);
        let count = arms.len() as u32;
        // The outer block is the invalid-selector branch. Each inner block
        // labels the start of one arm.
        for _ in 0..=count {
            function.instruction(&W::Block(BlockType::Empty));
        }
        function.instruction(&W::LocalGet(selector));
        function.instruction(&W::BrTable(Cow::Owned((0..count).collect()), count));
        for arm in arms {
            function.instruction(&W::End);
            // This label takes the place of the original function label and
            // consumes the arm's final End. Return still exits the function.
            function.instruction(&W::Block(
                result.map_or(BlockType::Empty, BlockType::Result),
            ));
            assert!(
                arm.trace.is_none(),
                "grouped bodies must have no Java stack frame"
            );
            arm.write(&mut function, emission, identity);
            function.instruction(&W::Return);
        }
        function.instruction(&W::End);
        function.instruction(&W::Unreachable);
        function.instruction(&W::End);
        function
    }

    fn write(
        self,
        function: &mut Function,
        emission: Emission<'_>,
        identity: &mut identity::Layout,
    ) -> Option<TraceFrame> {
        let mut trace = emission.trace_on_throw.and(self.trace);
        let mut writer = Writer {
            function,
            marks: Marks::new(&self.loop_entries, trace.as_ref()),
            entry: 0,
            lines: Vec::new(),
            emission,
            identity,
        };
        match self.code {
            Instructions::Guarded(_) => unreachable!("catch regions resolved during linkage"),
            Instructions::Decoded(code) => {
                for (position, instruction) in code.into_iter().enumerate() {
                    writer.instruction(position, instruction);
                }
            }
            Instructions::Packed(packed) => {
                let PackedInstructions { bytes, relocations } = *packed;
                let mut start = 0;
                for relocation in relocations.into_vec() {
                    writer.raw(&bytes, start..relocation.span.start);
                    writer.instruction(relocation.span.start, relocation.instruction);
                    start = relocation.span.end;
                }
                writer.raw(&bytes, start..bytes.len());
            }
        }
        let Writer { entry, lines, .. } = writer;
        if let Some(trace) = &mut trace {
            trace.entry = entry;
            trace.lines = lines;
        }
        trace
    }
}

impl Emission<'_> {
    fn function(self, locals: &[ValType]) -> Function {
        Function::new_with_locals_types(locals.iter().copied().map(|local| {
            self.thread_types
                .map_or(local, |base| scheduler::relocate_local(local, base))
        }))
    }
}

fn retains_instruction(instruction: &W<'_>) -> bool {
    match instruction {
        // Logical call/allocation edges, identity fields and constructors, or
        // a Java throw that may need a stack trace call.
        W::Call(_)
        | W::RefFunc(_)
        | W::CallRef(RUNNABLE_CALL | SUPPLIER_CALL)
        | W::RefCastNonNull(HeapType::Concrete(RUNNABLE_CALL | SUPPLIER_CALL))
        | W::I64Const(_) // Includes the table keys emitted by resource::Segment.
        | W::GlobalGet(_)
        | W::GlobalSet(_)
        | W::StructNew(_)
        | W::StructNewDefault(_)
        | W::StructGet { .. }
        | W::StructGetS { .. }
        | W::StructGetU { .. }
        | W::StructSet { .. }
        | W::Throw(exceptions::TAG)
        | W::ContNew(_)
        | W::Suspend(scheduler::PAUSE)
        | W::Resume { .. } => true,
        W::Block(BlockType::Result(ValType::Ref(reference))) => {
            is_scheduler_heap(reference.heap_type)
        }
        W::RefNull(heap) | W::RefCastNonNull(heap) => is_scheduler_heap(*heap),
        _ => false,
    }
}

fn is_scheduler_heap(heap: HeapType) -> bool {
    matches!(heap, HeapType::Concrete(scheduler::CONT | scheduler::ENTRY))
}

struct Mark {
    entry: bool,
    line: Option<i32>,
    loop_entry: bool,
}

struct Marks<'a> {
    entry: Option<usize>,
    lines: &'a [(usize, i32)],
    loops: &'a [usize],
}

impl<'a> Marks<'a> {
    fn new(loops: &'a [usize], trace: Option<&'a TraceFrame>) -> Self {
        Self {
            entry: trace.map(|frame| frame.entry),
            lines: trace.map_or(&[], |frame| frame.lines.as_slice()),
            loops,
        }
    }

    fn take(&mut self, position: usize) -> Mark {
        let entry = self.entry == Some(position);
        if entry {
            self.entry = None;
        }
        let line = if let Some((&(offset, line), rest)) = self.lines.split_first()
            && offset == position
        {
            self.lines = rest;
            Some(line)
        } else {
            None
        };
        let loop_entry = if let Some((&offset, rest)) = self.loops.split_first()
            && offset == position
        {
            self.loops = rest;
            true
        } else {
            false
        };
        Mark {
            entry,
            line,
            loop_entry,
        }
    }

    fn next(&self) -> Option<usize> {
        [
            self.entry,
            self.lines.first().map(|&(offset, _)| offset),
            self.loops.first().copied(),
        ]
        .into_iter()
        .flatten()
        .min()
    }
}

struct Writer<'a> {
    function: &'a mut Function,
    marks: Marks<'a>,
    entry: usize,
    lines: Vec<(usize, i32)>,
    emission: Emission<'a>,
    identity: &'a mut identity::Layout,
}

impl Writer<'_> {
    fn mark(&mut self, position: usize) {
        let mark = self.marks.take(position);
        if mark.entry {
            self.entry = self.function.byte_len();
        }
        if let Some(line) = mark.line {
            self.lines.push((self.function.byte_len(), line));
        }
        if mark.loop_entry {
            for (tick, guard) in self.emission.ticks.into_iter().flatten() {
                if let Some(guard) = guard {
                    let global = self
                        .emission
                        .globals
                        .map_or(guard, |indices| indices[guard as usize]);
                    self.function.instruction(&W::GlobalGet(global));
                    self.function.instruction(&W::If(BlockType::Empty));
                    self.function
                        .instruction(&W::Call(self.emission.targets[tick as usize].direct()));
                    self.function.instruction(&W::End);
                } else {
                    self.function
                        .instruction(&W::Call(self.emission.targets[tick as usize].direct()));
                }
            }
        }
    }

    fn raw(&mut self, bytes: &[u8], span: Range<usize>) {
        let mut start = span.start;
        while let Some(position) = self.marks.next()
            && position < span.end
        {
            self.function.raw(bytes[start..position].iter().copied());
            self.mark(position);
            start = position;
        }
        self.function.raw(bytes[start..span.end].iter().copied());
    }

    fn instruction(&mut self, position: usize, instruction: W<'static>) {
        self.mark(position);
        // All String factories (including constructors that initialize an
        // existing object) publish a compact payload. Older char[] consumers
        // get a transient wide view, never a second retained backing store.
        let mut instruction = instruction;
        let mut widen = None;
        if let Some(storage) = self.identity.strings {
            match &mut instruction {
                W::StructNew(ty)
                | W::StructSet {
                    struct_type_index: ty,
                    field_index: 0,
                } if *ty == storage.string => {
                    self.function.instruction(&W::Call(storage.pack));
                }
                W::StructGet {
                    struct_type_index,
                    field_index,
                } if *struct_type_index == storage.string => match *field_index {
                    super::compact_strings::RAW => *field_index = 0,
                    0 => widen = Some(storage.widen()),
                    _ => {}
                },
                _ => {}
            }
        }
        let local_mirror_index = self
            .emission
            .local_mirror_index
            .and_then(|(mirror, lookup)| {
                matches!(
                    instruction,
                    W::StructGet { struct_type_index, field_index: super::reflection::CLASS_ID }
                        if struct_type_index == mirror
                )
                .then_some(lookup)
            });
        if let Some(capture) = self.emission.trace_on_throw
            && matches!(instruction, W::Throw(exceptions::TAG))
        {
            self.function
                .instruction(&W::Call(self.emission.targets[capture as usize].direct()));
        }
        if let Some(capture) = self.emission.trace_on_suspend
            && matches!(instruction, W::Suspend(scheduler::PAUSE))
        {
            self.function
                .instruction(&W::Call(self.emission.targets[capture as usize].direct()));
        }
        let instruction = match instruction {
            W::Call(logical) => {
                let target = self.emission.targets[logical as usize];
                if target.empty_initializer {
                    return;
                }
                if let Some(global) = self.emission.host_counters.and_then(|map| map[logical as usize]) {
                    self.function
                        .instruction(&W::GlobalGet(global))
                        .instruction(&W::I64Const(1))
                        .instruction(&W::I64Add)
                        .instruction(&W::GlobalSet(global));
                }
                if let Some(arm) = target.arm {
                    self.function.instruction(&W::I32Const(i32::from(arm)));
                }
                W::Call(target.index)
            }
            W::RefFunc(logical) => W::RefFunc(self.emission.targets[logical as usize].direct()),
            W::CallRef(RUNNABLE_CALL) => W::CallRef(self.emission.runnable_call.unwrap()),
            W::CallRef(SUPPLIER_CALL) => W::CallRef(self.emission.supplier_call.unwrap()),
            W::RefCastNonNull(HeapType::Concrete(RUNNABLE_CALL)) => {
                W::RefCastNonNull(HeapType::Concrete(self.emission.runnable_call.unwrap()))
            }
            W::RefCastNonNull(HeapType::Concrete(SUPPLIER_CALL)) => {
                W::RefCastNonNull(HeapType::Concrete(self.emission.supplier_call.unwrap()))
            }
            W::GlobalGet(logical) | W::GlobalSet(logical) => {
                let index = self
                    .emission
                    .globals
                    .map_or(logical, |indices| indices[logical as usize]);
                let read = matches!(instruction, W::GlobalGet(_));
                if let Some(&(owner, transfer)) = self.emission.imported_references.get(&logical) {
                    // A read is classified by the exporting archive. On a
                    // write the object still belongs to the calling image.
                    if read {
                        self.function.instruction(&W::GlobalGet(index));
                    }
                    self.function
                        .instruction(&W::I32Const(if read { owner } else { 0 }));
                    self.function
                        .instruction(&W::Call(self.emission.targets[transfer as usize].direct()));
                    if !read {
                        self.function.instruction(&W::GlobalSet(index));
                    }
                    return;
                }
                if read {
                    W::GlobalGet(index)
                } else {
                    W::GlobalSet(index)
                }
            }
            instruction => self.identity.instruction(instruction),
        };
        let instruction = if let Some(base) = self.emission.thread_types {
            scheduler::relocate(instruction, base)
        } else {
            instruction
        };
        self.function.instruction(&instruction);
        if let Some(helper) = widen {
            self.function.instruction(&W::Call(helper));
        }
        if let Some(lookup) = local_mirror_index {
            self.function
                .instruction(&W::Call(self.emission.targets[lookup as usize].direct()));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use wasm_encoder::RefType;

    use super::*;

    fn sample() -> Body {
        let mut code = vec![W::Nop; 80];
        let reference = RefType {
            nullable: true,
            heap_type: HeapType::Concrete(scheduler::CONT),
        };
        code[8] = W::Block(BlockType::Result(ValType::Ref(reference)));
        code[12] = W::Call(1);
        code[17] = W::StructGetS {
            struct_type_index: 2,
            field_index: 3,
        };
        code[30] = W::RefFunc(2);
        code[40] = W::StructNewDefault(3);
        code[42] = W::ContNew(scheduler::CONT);
        code[49] = W::RefCastNonNull(HeapType::Concrete(scheduler::ENTRY));
        code[52] = W::StructNew(2);
        code[60] = W::Resume {
            cont_type_index: scheduler::CONT,
            resume_table: Cow::Borrowed(&[]),
        };
        code[64] = W::Throw(exceptions::TAG);
        code[66] = W::Suspend(scheduler::PAUSE);
        code[76] = W::RefNull(reference.heap_type);
        code[79] = W::End;
        let mut body = Body::new([ValType::Ref(reference)], code);
        body.loop_entries = vec![2, 17, 30, 64, 77];
        body.trace = Some(TraceFrame {
            class: "sample.Body".into(),
            method: "sample".into(),
            sites: Vec::new(),
            descriptor: "()V".into(),
            file: None,
            hidden_at_capture: false,
            app_loader: false,
            definition: None,
            entry: 17,
            lines: vec![(1, 10), (17, 20), (30, 25), (52, 30), (52, 31), (72, 55)],
        });
        body
    }

    #[test]
    fn compact_body_keeps_relocations_dependencies_and_source_offsets() {
        fn edges(body: &Body) -> Vec<(u8, u32)> {
            body.linkage_instructions()
                .filter_map(|instruction| match *instruction {
                    W::Call(index) => Some((0, index)),
                    W::RefFunc(index) => Some((1, index)),
                    W::StructNew(index) | W::StructNewDefault(index) => Some((2, index)),
                    _ => None,
                })
                .collect()
        }

        for enabled in [false, true] {
            let decoded = sample();
            let mut compact = sample();
            compact.compact();
            assert!(matches!(compact.code, Instructions::Packed(_)));
            assert_eq!(edges(&decoded), edges(&compact));
            let targets = [8, 132, 256, 516, 519, 522].map(|index| FunctionTarget {
                index,
                empty_initializer: false,
                arm: (index == 132).then_some(13),
            });
            let emission = Emission {
                targets: &targets,
                host_counters: None,
                globals: None,
                imported_references: &Default::default(),
                ticks: [
                    enabled.then_some((3, None)),
                    enabled.then_some((4, Some(0))),
                ],
                thread_types: enabled.then_some(1024),
                runnable_call: None,
                supplier_call: None,
                local_mirror_index: enabled.then_some((1, 100)),
                trace_on_throw: enabled.then_some(5),
                trace_on_suspend: enabled.then_some(5),
            };
            let emit = |body: Body| body.emit(emission, &mut identity::Layout::new(enabled, 900));
            let (expected_code, expected_trace) = emit(decoded);
            let (actual_code, actual_trace) = emit(compact);
            assert_eq!(expected_code, actual_code);
            let locations =
                |trace: Option<TraceFrame>| trace.map(|frame| (frame.entry, frame.lines));
            assert_eq!(locations(expected_trace), locations(actual_trace));
        }
    }
}
