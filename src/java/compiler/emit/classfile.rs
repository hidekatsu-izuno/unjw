use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

mod debug;

use anyhow::{Context, Result, ensure};

use crate::java::{
    classfile::{AnnotationValue, BRIDGE, RuntimeAnnotation, append_modified_utf8},
    compiler::constants::Constant as JavaConstant,
};

use super::annotations::{
    AnnotationPath, Declarations, LocalVariableRange, RecordAnnotations, TypeAnnotationTarget,
    TypeAnnotations,
};

#[derive(Eq, Hash, PartialEq)]
enum Constant {
    Integer(i32),
    Float(u32),
    Long(i64),
    Double(u64),
    Class(u16),
    Module(u16),
    Package(u16),
    String(u16),
    NameAndType(u16, u16),
    Member(u8, u16, u16),
    MethodHandle(u8, u16),
    MethodType(u16),
    InvokeDynamic(u16, u16),
}

#[derive(PartialEq, Eq)]
struct Bootstrap {
    handle: u16,
    arguments: Vec<u16>,
}

#[derive(Default)]
pub(super) struct Pool {
    entries: HashMap<Constant, u16>,
    text: HashMap<Vec<u8>, u16>,
    slots: u16,
    bytes: Vec<u8>,
    bootstraps: Vec<Bootstrap>,
    class_names: Vec<(u16, Box<str>)>,
}

impl Pool {
    pub(super) fn constant_value(&mut self, value: &JavaConstant) -> Result<u16> {
        match *value {
            JavaConstant::Long(value) => self.long(value),
            JavaConstant::Float(bits) => self.float(if f32::from_bits(bits).is_nan() {
                f32::NAN.to_bits()
            } else {
                bits
            }),
            JavaConstant::Double(bits) => self.double(if f64::from_bits(bits).is_nan() {
                f64::NAN.to_bits()
            } else {
                bits
            }),
            JavaConstant::String(ref value) => self.string(value),
            JavaConstant::Boolean(value) => self.integer(i32::from(value)),
            _ => self.integer(value.int().expect("integer constant")),
        }
    }

    fn insert(&mut self, constant: Constant) -> Result<u16> {
        if let Some(&index) = self.entries.get(&constant) {
            return Ok(index);
        }
        let width = if matches!(constant, Constant::Long(_) | Constant::Double(_)) {
            2
        } else {
            1
        };
        let index = self.allocate(width)?;
        match &constant {
            Constant::Integer(value) => {
                self.bytes.push(3);
                self.bytes.extend(value.to_be_bytes());
            }
            Constant::Float(bits) => {
                self.bytes.push(4);
                self.bytes.extend(bits.to_be_bytes());
            }
            Constant::Long(value) => {
                self.bytes.push(5);
                self.bytes.extend(value.to_be_bytes());
            }
            Constant::Double(bits) => {
                self.bytes.push(6);
                self.bytes.extend(bits.to_be_bytes());
            }
            Constant::Class(name) | Constant::String(name) => {
                self.bytes.push(if matches!(constant, Constant::Class(_)) {
                    7
                } else {
                    8
                });
                put(&mut self.bytes, *name);
            }
            Constant::Module(name) | Constant::Package(name) => {
                self.bytes.push(if matches!(constant, Constant::Module(_)) {
                    19
                } else {
                    20
                });
                put(&mut self.bytes, *name);
            }
            Constant::NameAndType(name, descriptor) => {
                self.bytes.push(12);
                put(&mut self.bytes, *name);
                put(&mut self.bytes, *descriptor);
            }
            Constant::Member(tag, owner, name_and_type) => {
                self.bytes.push(*tag);
                put(&mut self.bytes, *owner);
                put(&mut self.bytes, *name_and_type);
            }
            Constant::MethodHandle(kind, target) => {
                self.bytes.extend([15, *kind]);
                put(&mut self.bytes, *target);
            }
            Constant::MethodType(descriptor) => {
                self.bytes.push(16);
                put(&mut self.bytes, *descriptor);
            }
            Constant::InvokeDynamic(bootstrap, name_and_type) => {
                self.bytes.push(18);
                put(&mut self.bytes, *bootstrap);
                put(&mut self.bytes, *name_and_type);
            }
        }
        self.entries.insert(constant, index);
        Ok(index)
    }

    fn allocate(&mut self, width: u16) -> Result<u16> {
        let slots = self
            .slots
            .checked_add(width)
            .filter(|&n| n < u16::MAX)
            .context("constant pool is full")?;
        let index = self.slots + 1;
        self.slots = slots;
        Ok(index)
    }

    pub(super) fn utf8(&mut self, name: &str) -> Result<u16> {
        // Names and descriptors in platform resources are predominantly
        // ASCII. Look up the original bytes, including on repeated hits.
        if name.is_ascii() && !name.as_bytes().contains(&0) {
            self.text_entry(Cow::Borrowed(name.as_bytes()))
        } else {
            self.utf16(name.encode_utf16())
        }
    }

    fn utf16(&mut self, units: impl IntoIterator<Item = u16>) -> Result<u16> {
        let mut bytes = Vec::new();
        append_modified_utf8(&mut bytes, units);
        self.text_entry(Cow::Owned(bytes))
    }

    fn text_entry(&mut self, bytes: Cow<'_, [u8]>) -> Result<u16> {
        if let Some(&index) = self.text.get(bytes.as_ref()) {
            return Ok(index);
        }
        let length =
            u16::try_from(bytes.len()).context("classfile length or count exceeds 65535")?;
        let index = self.allocate(1)?;
        self.bytes.push(1);
        put(&mut self.bytes, length);
        self.bytes.extend_from_slice(&bytes);
        self.text.insert(bytes.into_owned(), index);
        Ok(index)
    }

    pub(super) fn class(&mut self, name: &str) -> Result<u16> {
        let utf8 = self.utf8(name)?;
        let constant = Constant::Class(utf8);
        if let Some(&index) = self.entries.get(&constant) {
            return Ok(index);
        }
        let index = self.insert(constant)?;
        self.class_names.push((index, name.into()));
        Ok(index)
    }

    // A generated helper can preserve the verifier types of captured locals.
    pub(super) fn class_descriptor(&self, index: u16) -> Result<String> {
        let pos = self
            .class_names
            .binary_search_by_key(&index, |&(id, _)| id)
            .map_err(|_| anyhow::anyhow!("expected class constant {index}"))?;
        let name = &self.class_names[pos].1;
        Ok(if name.starts_with('[') {
            name.to_string()
        } else {
            format!("L{name};")
        })
    }

    pub(super) fn class_names(&self) -> impl Iterator<Item = &str> {
        self.class_names.iter().map(|(_, name)| name.as_ref())
    }

    pub(super) fn module(&mut self, name: &str) -> Result<u16> {
        let name = self.utf8(name)?;
        self.insert(Constant::Module(name))
    }

    pub(super) fn package(&mut self, internal_name: &str) -> Result<u16> {
        let name = self.utf8(internal_name)?;
        self.insert(Constant::Package(name))
    }

    pub(super) fn integer(&mut self, value: i32) -> Result<u16> {
        self.insert(Constant::Integer(value))
    }

    pub(super) fn long(&mut self, value: i64) -> Result<u16> {
        self.insert(Constant::Long(value))
    }

    pub(super) fn float(&mut self, bits: u32) -> Result<u16> {
        self.insert(Constant::Float(bits))
    }

    pub(super) fn double(&mut self, bits: u64) -> Result<u16> {
        self.insert(Constant::Double(bits))
    }

    pub(super) fn string(&mut self, units: &[u16]) -> Result<u16> {
        let text = self.utf16(units.iter().copied())?;
        self.insert(Constant::String(text))
    }

    pub(super) fn member(
        &mut self,
        tag: u8,
        owner: &str,
        name: &str,
        descriptor: &str,
    ) -> Result<u16> {
        let owner = self.class(owner)?;
        let name = self.utf8(name)?;
        let descriptor = self.utf8(descriptor)?;
        let name_and_type = self.insert(Constant::NameAndType(name, descriptor))?;
        self.insert(Constant::Member(tag, owner, name_and_type))
    }

    pub(super) fn handle(&mut self, kind: u8, target: u16) -> Result<u16> {
        self.insert(Constant::MethodHandle(kind, target))
    }

    pub(super) fn method_type(&mut self, descriptor: &str) -> Result<u16> {
        let descriptor = self.utf8(descriptor)?;
        self.insert(Constant::MethodType(descriptor))
    }

    pub(super) fn bootstrap(&mut self, handle: u16, arguments: Vec<u16>) -> Result<u16> {
        let bootstrap = Bootstrap { handle, arguments };
        if let Some(index) = self.bootstraps.iter().position(|entry| *entry == bootstrap) {
            return Ok(index as u16);
        }
        let index = u16::try_from(self.bootstraps.len())?;
        ensure!(index < u16::MAX, "bootstrap table is full");
        self.bootstraps.push(bootstrap);
        Ok(index)
    }

    pub(super) fn dynamic_call(
        &mut self,
        bootstrap: u16,
        name: &str,
        descriptor: &str,
    ) -> Result<u16> {
        let name = self.utf8(name)?;
        let descriptor = self.utf8(descriptor)?;
        let name_and_type = self.insert(Constant::NameAndType(name, descriptor))?;
        self.insert(Constant::InvokeDynamic(bootstrap, name_and_type))
    }
}

struct CharacterRange {
    pc: std::ops::Range<usize>,
    start: u32,
    end: u32,
    flags: u16,
}

#[derive(Default)]
pub(super) struct Code {
    debug: Option<Box<debug::Tables>>,
    character_ranges: Vec<CharacterRange>,
    bytes: Vec<u8>,
    depth: u16,
    max_stack: u16,
    frames: Vec<StackMap>,
    handlers: Vec<ExceptionHandler>,
    type_annotations: TypeAnnotations,
    annotated_locals: Vec<AnnotatedLocal>,
    local_stores: Vec<(usize, u16)>,
    switch_alignment: bool,
}

impl Code {
    pub(super) fn mark_range(
        &mut self,
        positions: Option<&super::ranges::Positions>,
        span: crate::java::compiler::Span,
        pc: std::ops::Range<usize>,
        flags: u16,
    ) {
        if !pc.is_empty() && let Some((start, end)) = positions.and_then(|map| map.range(span)) {
            self.character_ranges.push(CharacterRange { pc, start, end, flags });
        }
    }

    fn write_ranges(&self, out: &mut Vec<u8>, pool: &mut Pool) -> Result<()> {
        if self.character_ranges.is_empty() {
            return Ok(());
        }
        put(out, pool.utf8("CharacterRangeTable")?);
        out.extend(u32::try_from(2 + 14 * self.character_ranges.len())?.to_be_bytes());
        put_count(out, self.character_ranges.len())?;
        for range in &self.character_ranges {
            put_count(out, range.pc.start)?;
            // Unlike an exception handler, the last byte is inclusive.
            put_count(out, range.pc.end - 1)?;
            out.extend(range.start.to_be_bytes());
            out.extend(range.end.to_be_bytes());
            put(out, range.flags);
        }
        Ok(())
    }

    pub(super) fn op(&mut self, bytes: &[u8], pop: u16, push: u16) -> Result<()> {
        self.depth = self
            .depth
            .checked_sub(pop)
            .context("invalid operand stack")?;
        self.grow(push)?;
        self.bytes.extend(bytes);
        Ok(())
    }

    fn grow(&mut self, slots: u16) -> Result<()> {
        self.depth = self
            .depth
            .checked_add(slots)
            .context("operand stack is too large")?;
        self.max_stack = self.max_stack.max(self.depth);
        Ok(())
    }

    pub(super) fn append(&mut self, other: Self) -> Result<()> {
        self.append_with_stack(other, &[])
    }

    pub(super) fn has_frames(&self) -> bool {
        !self.frames.is_empty()
    }

    pub(super) fn append_with_stack(
        &mut self,
        mut other: Self,
        prefix: &[VerificationType],
    ) -> Result<()> {
        if other.has_frames() {
            ensure!(
                prefix.iter().map(|ty| ty.width()).sum::<u16>() == self.depth,
                "missing operand types for a branching expression"
            );
        }
        if other.switch_alignment {
            let padding = (4 - self.bytes.len() % 4) % 4;
            self.bytes.resize(self.bytes.len() + padding, 0); // nop
            self.switch_alignment = true;
        }
        let base = self.bytes.len();
        if let Some(debug) = other.debug {
            self.debug.get_or_insert_with(Default::default).append(*debug, base);
        }
        self.character_ranges.extend(other.character_ranges.into_iter().map(|mut row| {
            row.pc.start += base;
            row.pc.end += base;
            row
        }));
        for frame in &mut other.frames {
            let handler = other
                .handlers
                .iter()
                .any(|handler| handler.target == frame.offset);
            frame.offset += base;
            for ty in frame.locals.iter_mut().chain(&mut frame.stack) {
                if let VerificationType::Uninitialized(offset) = ty {
                    *offset += base;
                }
            }
            if !handler {
                frame.stack.splice(..0, prefix.iter().copied());
            }
        }
        for handler in &mut other.handlers {
            handler.start += base;
            handler.end += base;
            handler.target += base;
        }
        self.type_annotations
            .append_code(other.type_annotations, base);
        self.annotated_locals
            .extend(other.annotated_locals.into_iter().map(|mut local| {
                local.start += base;
                local.end += base;
                local
            }));
        self.local_stores.extend(
            other
                .local_stores
                .into_iter()
                .map(|(offset, slot)| (offset + base, slot)),
        );
        let peak = self
            .depth
            .checked_add(other.max_stack)
            .context("operand stack is too large")?;
        self.max_stack = self.max_stack.max(peak);
        self.grow(other.depth)?;
        self.bytes.extend(other.bytes);
        self.frames.extend(other.frames);
        self.handlers.extend(other.handlers);
        Ok(())
    }

    pub(super) fn require_switch_alignment(&mut self) {
        self.switch_alignment = true;
    }

    pub(super) fn add_frames(&mut self, frames: Vec<StackMap>) {
        self.frames.extend(frames);
    }

    pub(super) fn add_handlers(&mut self, handlers: Vec<ExceptionHandler>) {
        self.handlers.extend(handlers);
    }

    pub(super) fn add_type_annotations(&mut self, annotations: TypeAnnotations, offset: usize) {
        self.type_annotations.append_code(annotations, offset);
    }

    pub(super) fn add_annotated_local(
        &mut self,
        start: usize,
        slot: u16,
        assigned_on_entry: bool,
        declaration: Rc<LocalAnnotation>,
    ) {
        let end = self.position();
        if start < end {
            self.annotated_locals.push(AnnotatedLocal {
                start,
                end,
                slot,
                assigned_on_entry,
                declaration: LocalInfo::Annotation(declaration),
            });
        }
    }

    pub(super) fn indexed(&mut self, opcode: u8, index: u16, pop: u16, push: u16) -> Result<()> {
        let [high, low] = index.to_be_bytes();
        self.op(&[opcode, high, low], pop, push)
    }

    pub(super) fn local(&mut self, opcode: u8, index: u16, pop: u16, push: u16) -> Result<()> {
        let [high, low] = index.to_be_bytes();
        if high == 0 {
            self.op(&[opcode, low], pop, push)?;
        } else {
            self.op(&[0xc4, opcode, high, low], pop, push)?;
        }
        if (0x36..=0x3a).contains(&opcode) {
            self.local_stores.push((self.position(), index));
        }
        Ok(())
    }

    pub(super) fn position(&self) -> usize {
        self.bytes.len()
    }

    pub(super) fn patch_short_branch(&mut self, start: usize) -> Result<()> {
        let offset = i16::try_from(self.position() - start)?;
        self.bytes[start + 1..start + 3].copy_from_slice(&offset.to_be_bytes());
        Ok(())
    }

    pub(super) fn patch_jump(&mut self, start: usize, operand: usize, target: usize) -> Result<()> {
        let displacement = i32::try_from(target as i64 - start as i64)?;
        self.bytes[operand..operand + 4].copy_from_slice(&displacement.to_be_bytes());
        Ok(())
    }

    pub(super) fn enter_block(&mut self, depth: u16) {
        self.depth = depth;
        self.max_stack = self.max_stack.max(depth);
    }

    pub(super) fn body(
        mut self,
        max_locals: u16,
        frames: Vec<StackMap>,
        handlers: Vec<ExceptionHandler>,
    ) -> Result<Body> {
        ensure!(self.depth == 0, "method leaves values on the operand stack");
        ensure!(
            (1..=65535).contains(&self.bytes.len()),
            "invalid method code length"
        );
        self.add_frames(frames);
        self.add_handlers(handlers);
        self.frames.sort_by_key(|frame| frame.offset);
        ensure!(
            self.frames
                .iter()
                .all(|frame| frame.offset < self.bytes.len()),
            "stack map outside method code"
        );
        for adjacent in self.frames.windows(2) {
            ensure!(
                adjacent[0].offset != adjacent[1].offset || adjacent[0] == adjacent[1],
                "incompatible expression stack maps at bytecode offset {}",
                adjacent[0].offset
            );
        }
        self.frames.dedup();
        self.finish_local_annotations();
        if let Some(debug) = &mut self.debug {
            debug.finish(self.bytes.len());
        }
        for (index, handler) in self.handlers.iter().enumerate() {
            self.type_annotations
                .append_at(&handler.annotations, TypeAnnotationTarget::Catch(index));
        }
        Ok(Body {
            frames: std::mem::take(&mut self.frames),
            handlers: std::mem::take(&mut self.handlers),
            code: self,
            max_locals,
        })
    }

    fn finish_local_annotations(&mut self) {
        let mut declarations = Vec::<(Rc<LocalAnnotation>, Vec<LocalVariableRange>)>::new();
        let mut indices = HashMap::new();
        let stores = std::mem::take(&mut self.local_stores);
        for local in std::mem::take(&mut self.annotated_locals) {
            let ranges = local.ranges(&stores, &self.frames);
            if ranges.is_empty() {
                continue;
            }
            let declaration = match local.declaration {
                LocalInfo::Annotation(declaration) => declaration,
                LocalInfo::Variable(variable) => {
                    self.debug.get_or_insert_with(Default::default).add_ranges(variable, ranges);
                    continue;
                }
            };
            // A flow-scoped binding may leave scope and reenter at a later label.
            let index = *indices
                .entry(Rc::as_ptr(&declaration))
                .or_insert_with(|| {
                    declarations.push((declaration, Vec::new()));
                    declarations.len() - 1
                });
            declarations[index].1.extend(ranges);
        }
        for (local, mut ranges) in declarations {
            ranges.sort_unstable_by_key(|range| (range.start, range.slot));
            let mut merged: Vec<LocalVariableRange> = Vec::with_capacity(ranges.len());
            for range in ranges {
                if let Some(previous) = merged.last_mut()
                    && previous.slot == range.slot
                    && range.start <= previous.end
                {
                    previous.end = previous.end.max(range.end);
                } else {
                    merged.push(range);
                }
            }
            self.type_annotations.append_at(
                &local.annotations,
                TypeAnnotationTarget::LocalVariable {
                    resource: local.resource,
                    ranges: Rc::from(merged),
                },
            );
        }
    }
}

pub(super) struct LocalAnnotation {
    pub(super) resource: bool,
    pub(super) annotations: TypeAnnotations,
}

enum LocalInfo {
    Annotation(Rc<LocalAnnotation>),
    Variable(Rc<debug::Variable>),
}

struct AnnotatedLocal {
    start: usize,
    end: usize,
    slot: u16,
    assigned_on_entry: bool,
    declaration: LocalInfo,
}

impl AnnotatedLocal {
    fn ranges(&self, stores: &[(usize, u16)], frames: &[StackMap]) -> Vec<LocalVariableRange> {
        let first_store = stores.partition_point(|&(offset, _)| offset < self.start);
        let first_frame = frames.partition_point(|frame| frame.offset < self.start);
        let mut events: BTreeMap<_, _> = stores[first_store..]
            .iter()
            .take_while(|&&(offset, _)| offset < self.end)
            .filter(|&&(_, slot)| slot == self.slot)
            .map(|&(offset, _)| (offset, true))
            .collect();
        if self.assigned_on_entry {
            events.insert(self.start, true);
        }
        for frame in frames[first_frame..]
            .iter()
            .take_while(|frame| frame.offset < self.end)
        {
            // A branch can enter here without passing through the preceding store.
            events.insert(frame.offset, frame.has_local(self.slot));
        }
        let mut ranges = Vec::new();
        let mut start = None;
        events.insert(self.end, false);
        for (position, live) in events {
            if live {
                start.get_or_insert(position);
            } else if let Some(start) = start.take() {
                ranges.push(LocalVariableRange {
                    start,
                    end: position,
                    slot: self.slot,
                });
            }
        }
        ranges
    }
}

pub(super) struct Body {
    code: Code,
    max_locals: u16,
    frames: Vec<StackMap>,
    handlers: Vec<ExceptionHandler>,
}

pub(super) struct ExceptionHandler {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) target: usize,
    pub(super) class: u16,
    pub(super) annotations: TypeAnnotations,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum VerificationType {
    Top,
    Integer,
    Float,
    Double,
    Long,
    Null,
    UninitializedThis,
    Object(u16),
    Uninitialized(usize),
}

impl VerificationType {
    pub(super) fn descriptor(pool: &mut Pool, descriptor: &str) -> Result<Self> {
        Ok(match descriptor {
            "" => Self::Null,
            "J" => Self::Long,
            "F" => Self::Float,
            "D" => Self::Double,
            "I" | "Z" | "C" | "S" | "B" => Self::Integer,
            _ => {
                let class = if descriptor.starts_with('[') {
                    descriptor
                } else {
                    descriptor
                        .strip_prefix('L')
                        .and_then(|name| name.strip_suffix(';'))
                        .context("invalid reference type in stack map")?
                };
                Self::Object(pool.class(class)?)
            }
        })
    }

    fn width(self) -> u16 {
        if matches!(self, Self::Long | Self::Double) {
            2
        } else {
            1
        }
    }
}

#[derive(Eq, PartialEq)]
pub(super) struct StackMap {
    pub(super) offset: usize,
    pub(super) locals: Vec<VerificationType>,
    pub(super) stack: Vec<VerificationType>,
}

impl StackMap {
    fn has_local(&self, slot: u16) -> bool {
        let mut index = 0;
        for &ty in &self.locals {
            if index == slot {
                return ty != VerificationType::Top;
            }
            index += ty.width();
        }
        false
    }
}

fn write_stack_maps(frames: &[StackMap], pool: &mut Pool) -> Result<Vec<u8>> {
    if frames.is_empty() {
        return Ok(Vec::new());
    }
    let mut bytes = Vec::new();
    put(&mut bytes, pool.utf8("StackMapTable")?);
    let mut table = Vec::new();
    put_count(&mut table, frames.len())?;
    let mut base = 0;
    for frame in frames {
        table.push(255); // full_frame
        put_count(&mut table, frame.offset - base)?;
        base = frame.offset + 1;
        for types in [&frame.locals, &frame.stack] {
            put_count(&mut table, types.len())?;
            for &ty in types {
                table.push(match ty {
                    VerificationType::Top => 0,
                    VerificationType::Integer => 1,
                    VerificationType::Float => 2,
                    VerificationType::Double => 3,
                    VerificationType::Long => 4,
                    VerificationType::Null => 5,
                    VerificationType::UninitializedThis => 6,
                    VerificationType::Object(_) => 7,
                    VerificationType::Uninitialized(_) => 8,
                });
                match ty {
                    VerificationType::Object(class) => put(&mut table, class),
                    VerificationType::Uninitialized(offset) => put_count(&mut table, offset)?,
                    _ => {}
                }
            }
        }
    }
    bytes.extend(u32::try_from(table.len())?.to_be_bytes());
    bytes.extend(table);
    Ok(bytes)
}

pub(super) struct Member {
    pub(super) access: u16,
    pub(super) name: String,
    pub(super) descriptor: String,
    pub(super) body: Option<Body>,
    pub(super) parameters: Vec<(Option<String>, u16)>,
    pub(super) signature: Option<String>,
    pub(super) exceptions: Vec<String>,
    pub(super) annotations: MemberAnnotations,
}

#[derive(Clone, Default)]
pub(super) struct MemberAnnotations {
    pub(super) declaration: Declarations,
    pub(super) parameters: Vec<Declarations>,
    pub(super) type_uses: TypeAnnotations,
}

pub(super) struct RecordField {
    pub(super) name: String,
    pub(super) descriptor: String,
    pub(super) signature: Option<String>,
    pub(super) annotations: RecordAnnotations,
}

pub(super) struct InnerClass {
    pub(super) class: String,
    pub(super) owner: Option<String>,
    pub(super) simple_name: Option<String>,
    pub(super) access: u16,
}

pub(super) struct ClassHeader<'a> {
    pub(super) source_file: Option<&'a str>,
    pub(super) name: &'a str,
    pub(super) superclass: Option<&'a str>,
    pub(super) interfaces: &'a [String],
    pub(super) signature: Option<&'a str>,
    pub(super) record: Option<&'a [RecordField]>,
    pub(super) permits: Option<&'a [String]>,
    pub(super) inner_classes: &'a [InnerClass],
    pub(super) enclosing: Option<&'a crate::java::classfile::EnclosingMethod>,
    pub(super) nest_host: Option<&'a str>,
    pub(super) nest_members: &'a [String],
    pub(super) major: u16,
    pub(super) access: u16,
    pub(super) runtime_binding: bool,
    pub(super) field_constants: Option<&'a HashMap<String, u16>>,
    pub(super) visible_annotations: &'a [RuntimeAnnotation],
    pub(super) invisible_annotations: &'a [RuntimeAnnotation],
    pub(super) annotation_defaults: Option<&'a BTreeMap<String, AnnotationValue>>,
    pub(super) type_annotations: Option<&'a TypeAnnotations>,
}

pub(super) fn write(
    mut pool: Pool,
    class: ClassHeader<'_>,
    fields: &[Member],
    methods: &[Member],
) -> Result<Vec<u8>> {
    let mut header = Vec::new();
    put(&mut header, class.access);
    put(&mut header, pool.class(class.name)?);
    put(
        &mut header,
        class
            .superclass
            .map(|name| pool.class(name))
            .transpose()?
            .unwrap_or(0),
    );
    put_count(&mut header, class.interfaces.len())?;
    for interface in class.interfaces {
        put(&mut header, pool.class(interface)?);
    }
    for (members, constants, defaults) in [
        (fields, class.field_constants, None),
        (methods, None, class.annotation_defaults),
    ] {
        put_count(&mut header, members.len())?;
        for member in members {
            let constant = constants
                .and_then(|indices| indices.get(&member.name))
                .copied();
            let default = defaults.and_then(|values| values.get(&member.name));
            let annotations = &member.annotations.declaration;
            let deprecated = member.access & BRIDGE == 0 && is_deprecated(&annotations.visible);
            let parameter_annotations = &member.annotations.parameters;
            let visible_parameters = parameter_annotations
                .iter()
                .any(|row| !row.visible.is_empty());
            let invisible_parameters = parameter_annotations
                .iter()
                .any(|row| !row.invisible.is_empty());
            put(&mut header, member.access);
            put(&mut header, pool.utf8(&member.name)?);
            put(&mut header, pool.utf8(&member.descriptor)?);
            put(
                &mut header,
                u16::from(member.body.is_some())
                    + u16::from(!member.parameters.is_empty())
                    + u16::from(!member.exceptions.is_empty())
                    + u16::from(constant.is_some())
                    + u16::from(member.signature.is_some())
                    + u16::from(default.is_some())
                    + declaration_attribute_count(
                        &annotations.visible,
                        &annotations.invisible,
                        deprecated,
                    )
                    + u16::from(visible_parameters)
                    + u16::from(invisible_parameters)
                    + type_annotation_count(&member.annotations.type_uses),
            );
            write_declaration_attributes(
                &mut header,
                &mut pool,
                &annotations.visible,
                &annotations.invisible,
                deprecated,
            )?;
            if visible_parameters {
                write_parameter_annotations(&mut header, &mut pool, parameter_annotations, true)?;
            }
            if invisible_parameters {
                write_parameter_annotations(&mut header, &mut pool, parameter_annotations, false)?;
            }
            write_type_annotations(&mut header, &mut pool, &member.annotations.type_uses)?;
            if let Some(index) = constant {
                put(&mut header, pool.utf8("ConstantValue")?);
                header.extend(2_u32.to_be_bytes());
                put(&mut header, index);
            }
            if let Some(Body {
                code,
                max_locals,
                frames,
                handlers,
            }) = &member.body
            {
                let mut attributes = Vec::new();
                put(
                    &mut attributes,
                    u16::from(!frames.is_empty()) + type_annotation_count(&code.type_annotations)
                        + u16::from(!code.character_ranges.is_empty())
                        + code.debug.as_ref().map_or(0, |debug| debug.count()),
                );
                attributes.extend(write_stack_maps(frames, &mut pool)?);
                code.write_ranges(&mut attributes, &mut pool)?;
                if let Some(debug) = &code.debug {
                    debug.write(&mut attributes, &mut pool)?;
                }
                write_type_annotations(&mut attributes, &mut pool, &code.type_annotations)?;
                put(&mut header, pool.utf8("Code")?);
                let length = 10 + code.bytes.len() + 8 * handlers.len() + attributes.len();
                header.extend(u32::try_from(length)?.to_be_bytes());
                put(&mut header, code.max_stack);
                put(&mut header, *max_locals);
                header.extend((code.bytes.len() as u32).to_be_bytes());
                header.extend(&code.bytes);
                put_count(&mut header, handlers.len())?;
                for handler in handlers {
                    put_count(&mut header, handler.start)?;
                    put_count(&mut header, handler.end)?;
                    put_count(&mut header, handler.target)?;
                    put(&mut header, handler.class);
                }
                header.extend(attributes);
            }
            if !member.parameters.is_empty() {
                let count = u8::try_from(member.parameters.len())?;
                put(&mut header, pool.utf8("MethodParameters")?);
                header.extend((1 + u32::from(count) * 4).to_be_bytes());
                header.push(count);
                for (name, access) in &member.parameters {
                    let name = name.as_deref().map(|name| pool.utf8(name)).transpose()?;
                    put(&mut header, name.unwrap_or(0));
                    put(&mut header, *access);
                }
            }
            if let Some(signature) = &member.signature {
                write_signature(&mut header, &mut pool, signature)?;
            }
            if !member.exceptions.is_empty() {
                put(&mut header, pool.utf8("Exceptions")?);
                header.extend(u32::try_from(2 + 2 * member.exceptions.len())?.to_be_bytes());
                put_count(&mut header, member.exceptions.len())?;
                for name in &member.exceptions {
                    put(&mut header, pool.class(name)?);
                }
            }
            if let Some(default) = default {
                let mut bytes = Vec::new();
                write_annotation_value(&mut bytes, &mut pool, default)?;
                write_attribute(&mut header, &mut pool, "AnnotationDefault", &bytes)?;
            }
        }
    }
    let deprecated = is_deprecated(class.visible_annotations);
    put(
        &mut header,
        u16::from(class.source_file.is_some())
            + u16::from(class.signature.is_some())
            + u16::from(class.record.is_some())
            + u16::from(class.permits.is_some())
            + u16::from(!class.inner_classes.is_empty())
            + u16::from(class.enclosing.is_some())
            + u16::from(class.nest_host.is_some())
            + u16::from(!class.nest_members.is_empty())
            + u16::from(class.runtime_binding)
            + declaration_attribute_count(
                class.visible_annotations,
                class.invisible_annotations,
                deprecated,
            )
            + class.type_annotations.map_or(0, type_annotation_count)
            + u16::from(!pool.bootstraps.is_empty()),
    );
    if let Some(name) = class.source_file {
        write_source_file(&mut header, &mut pool, name)?;
    }
    write_declaration_attributes(
        &mut header,
        &mut pool,
        class.visible_annotations,
        class.invisible_annotations,
        deprecated,
    )?;
    if let Some(annotations) = class.type_annotations {
        write_type_annotations(&mut header, &mut pool, annotations)?;
    }
    if class.runtime_binding {
        put(
            &mut header,
            pool.utf8(crate::java::classfile::RUNTIME_BINDING)?,
        );
        header.extend([0; 4]);
    }
    if !class.inner_classes.is_empty() {
        put(&mut header, pool.utf8("InnerClasses")?);
        header.extend(u32::try_from(2 + 8 * class.inner_classes.len())?.to_be_bytes());
        put_count(&mut header, class.inner_classes.len())?;
        for inner in class.inner_classes {
            put(&mut header, pool.class(&inner.class)?);
            let owner = inner
                .owner
                .as_deref()
                .map_or(Ok(0), |owner| pool.class(owner))?;
            let name = inner
                .simple_name
                .as_deref()
                .map_or(Ok(0), |name| pool.utf8(name))?;
            put(&mut header, owner);
            put(&mut header, name);
            put(&mut header, inner.access);
        }
    }
    if let Some(enclosing) = class.enclosing {
        put(&mut header, pool.utf8("EnclosingMethod")?);
        header.extend(4_u32.to_be_bytes());
        put(&mut header, pool.class(&enclosing.class)?);
        let method = if let Some((name, descriptor)) = &enclosing.method {
            let name = pool.utf8(name)?;
            let descriptor = pool.utf8(descriptor)?;
            pool.insert(Constant::NameAndType(name, descriptor))?
        } else {
            0
        };
        put(&mut header, method);
    }
    if let Some(host) = class.nest_host {
        put(&mut header, pool.utf8("NestHost")?);
        header.extend(2_u32.to_be_bytes());
        put(&mut header, pool.class(host)?);
    }
    if !class.nest_members.is_empty() {
        put(&mut header, pool.utf8("NestMembers")?);
        header.extend(u32::try_from(2 + 2 * class.nest_members.len())?.to_be_bytes());
        put_count(&mut header, class.nest_members.len())?;
        for member in class.nest_members {
            put(&mut header, pool.class(member)?);
        }
    }
    if let Some(signature) = class.signature {
        write_signature(&mut header, &mut pool, signature)?;
    }
    if let Some(components) = class.record {
        let mut bytes = Vec::new();
        put_count(&mut bytes, components.len())?;
        for component in components {
            let declaration = &component.annotations.component;
            let ty = &component.annotations.ty;
            put(&mut bytes, pool.utf8(&component.name)?);
            put(&mut bytes, pool.utf8(&component.descriptor)?);
            put(
                &mut bytes,
                u16::from(component.signature.is_some())
                    + declaration_attribute_count(
                        &declaration.visible,
                        &declaration.invisible,
                        false,
                    )
                    + type_annotation_count(ty),
            );
            if let Some(signature) = &component.signature {
                write_signature(&mut bytes, &mut pool, signature)?;
            }
            write_declaration_attributes(
                &mut bytes,
                &mut pool,
                &declaration.visible,
                &declaration.invisible,
                false,
            )?;
            write_type_annotations(&mut bytes, &mut pool, ty)?;
        }
        write_attribute(&mut header, &mut pool, "Record", &bytes)?;
    }
    if let Some(permits) = class.permits {
        put(&mut header, pool.utf8("PermittedSubclasses")?);
        header.extend(u32::try_from(2 + 2 * permits.len())?.to_be_bytes());
        put_count(&mut header, permits.len())?;
        for child in permits {
            put(&mut header, pool.class(child)?);
        }
    }
    if !pool.bootstraps.is_empty() {
        put(&mut header, pool.utf8("BootstrapMethods")?);
        let mut table = Vec::new();
        put_count(&mut table, pool.bootstraps.len())?;
        for bootstrap in &pool.bootstraps {
            put(&mut table, bootstrap.handle);
            put_count(&mut table, bootstrap.arguments.len())?;
            for &argument in &bootstrap.arguments {
                put(&mut table, argument);
            }
        }
        header.extend(u32::try_from(table.len())?.to_be_bytes());
        header.extend(table);
    }

    Ok(finish(pool, class.major, header))
}

fn write_signature(header: &mut Vec<u8>, pool: &mut Pool, signature: &str) -> Result<()> {
    put(header, pool.utf8("Signature")?);
    header.extend(2_u32.to_be_bytes());
    put(header, pool.utf8(signature)?);
    Ok(())
}

pub(super) fn write_package(
    name: &str,
    release: super::JavaVersion,
    annotations: &Declarations,
    source_file: bool,
) -> Result<Vec<u8>> {
    use crate::java::classfile::{ABSTRACT, INTERFACE, SYNTHETIC};

    let mut header = Vec::new();
    let mut pool = Pool::default();
    put(&mut header, ABSTRACT | INTERFACE | SYNTHETIC);
    put(&mut header, pool.class(name)?);
    put(&mut header, pool.class("java/lang/Object")?);
    // A package descriptor has no interfaces, fields, or methods.
    header.extend([0; 6]);
    put(
        &mut header,
        u16::from(source_file)
            + declaration_attribute_count(&annotations.visible, &annotations.invisible, false),
    );
    if source_file {
        write_source_file(&mut header, &mut pool, "package-info.java")?;
    }
    write_declaration_attributes(
        &mut header,
        &mut pool,
        &annotations.visible,
        &annotations.invisible,
        false,
    )?;
    Ok(finish(pool, 44 + release.release(), header))
}

pub(super) fn write_module(
    mut pool: Pool,
    major: u16,
    attribute: &[u8],
    packages: &[u16],
    main_class: Option<&str>,
    annotations: &Declarations,
    source_file: bool,
) -> Result<Vec<u8>> {
    let mut header = Vec::new();
    put(&mut header, crate::java::classfile::MODULE);
    put(&mut header, pool.class("module-info")?);
    // Modules have no superclass, interfaces, fields, or methods.
    header.extend([0; 8]);
    put(
        &mut header,
        1 + u16::from(source_file)
            + u16::from(!packages.is_empty())
            + u16::from(main_class.is_some())
            + declaration_attribute_count(&annotations.visible, &annotations.invisible, false),
    );
    if source_file {
        write_source_file(&mut header, &mut pool, "module-info.java")?;
    }
    write_declaration_attributes(
        &mut header,
        &mut pool,
        &annotations.visible,
        &annotations.invisible,
        false,
    )?;
    put(&mut header, pool.utf8("Module")?);
    header.extend(u32::try_from(attribute.len())?.to_be_bytes());
    header.extend_from_slice(attribute);
    if !packages.is_empty() {
        put(&mut header, pool.utf8("ModulePackages")?);
        header.extend(u32::try_from(2 + 2 * packages.len())?.to_be_bytes());
        put_count(&mut header, packages.len())?;
        for &package in packages {
            put(&mut header, package);
        }
    }
    if let Some(main_class) = main_class {
        put(&mut header, pool.utf8("ModuleMainClass")?);
        header.extend(2_u32.to_be_bytes());
        put(&mut header, pool.class(main_class)?);
    }
    Ok(finish(pool, major, header))
}

fn write_source_file(header: &mut Vec<u8>, pool: &mut Pool, name: &str) -> Result<()> {
    let index = pool.utf8(name)?;
    write_attribute(header, pool, "SourceFile", &index.to_be_bytes())
}

fn finish(pool: Pool, major: u16, header: Vec<u8>) -> Vec<u8> {
    let mut bytes = 0xcafe_babe_u32.to_be_bytes().to_vec();
    put(&mut bytes, 0);
    put(&mut bytes, major);
    put(&mut bytes, pool.slots + 1);
    bytes.extend(pool.bytes);
    bytes.extend(header);
    bytes
}

fn write_attribute(bytes: &mut Vec<u8>, pool: &mut Pool, name: &str, data: &[u8]) -> Result<()> {
    put(bytes, pool.utf8(name)?);
    bytes.extend(u32::try_from(data.len())?.to_be_bytes());
    bytes.extend(data);
    Ok(())
}

fn is_deprecated(annotations: &[RuntimeAnnotation]) -> bool {
    annotations
        .iter()
        .any(|annotation| annotation.descriptor == "Ljava/lang/Deprecated;")
}

fn declaration_attribute_count(
    visible: &[RuntimeAnnotation],
    invisible: &[RuntimeAnnotation],
    deprecated: bool,
) -> u16 {
    u16::from(!visible.is_empty()) + u16::from(!invisible.is_empty()) + u16::from(deprecated)
}

fn write_declaration_attributes(
    header: &mut Vec<u8>,
    pool: &mut Pool,
    visible: &[RuntimeAnnotation],
    invisible: &[RuntimeAnnotation],
    deprecated: bool,
) -> Result<()> {
    if deprecated {
        write_attribute(header, pool, "Deprecated", &[])?;
    }
    for (name, annotations) in [
        ("RuntimeVisibleAnnotations", visible),
        ("RuntimeInvisibleAnnotations", invisible),
    ] {
        if !annotations.is_empty() {
            let mut bytes = Vec::new();
            write_annotations(&mut bytes, pool, annotations)?;
            write_attribute(header, pool, name, &bytes)?;
        }
    }
    Ok(())
}

fn write_parameter_annotations(
    header: &mut Vec<u8>,
    pool: &mut Pool,
    parameters: &[Declarations],
    visible: bool,
) -> Result<()> {
    let mut bytes = vec![u8::try_from(parameters.len())?];
    for parameter in parameters {
        let annotations = if visible {
            &parameter.visible
        } else {
            &parameter.invisible
        };
        write_annotations(&mut bytes, pool, annotations)?;
    }
    let attribute = if visible {
        "RuntimeVisibleParameterAnnotations"
    } else {
        "RuntimeInvisibleParameterAnnotations"
    };
    write_attribute(header, pool, attribute, &bytes)
}

fn type_annotation_count(annotations: &TypeAnnotations) -> u16 {
    u16::from(!annotations.visible.is_empty()) + u16::from(!annotations.invisible.is_empty())
}

fn write_type_annotations(
    header: &mut Vec<u8>,
    pool: &mut Pool,
    annotations: &TypeAnnotations,
) -> Result<()> {
    for (name, entries) in [
        ("RuntimeVisibleTypeAnnotations", &annotations.visible),
        ("RuntimeInvisibleTypeAnnotations", &annotations.invisible),
    ] {
        if entries.is_empty() {
            continue;
        }
        let mut bytes = Vec::new();
        put_count(&mut bytes, entries.len())?;
        for entry in entries {
            match entry.target {
                TypeAnnotationTarget::TypeParameter { method, index } => {
                    bytes.extend([u8::from(method), index])
                }
                TypeAnnotationTarget::Supertype(index) => {
                    bytes.push(0x10);
                    put(&mut bytes, index);
                }
                TypeAnnotationTarget::Bound {
                    method,
                    parameter,
                    index,
                } => bytes.extend([0x11 + u8::from(method), parameter, index]),
                TypeAnnotationTarget::Field => bytes.push(0x13),
                TypeAnnotationTarget::Return => bytes.push(0x14),
                TypeAnnotationTarget::Receiver => bytes.push(0x15),
                TypeAnnotationTarget::Parameter(index) => bytes.extend([0x16, index]),
                TypeAnnotationTarget::Throws(index) => {
                    bytes.push(0x17);
                    put(&mut bytes, index);
                }
                TypeAnnotationTarget::LocalVariable {
                    resource,
                    ref ranges,
                } => {
                    bytes.push(0x40 + u8::from(resource));
                    put_count(&mut bytes, ranges.len())?;
                    for range in ranges.iter() {
                        put_count(&mut bytes, range.start)?;
                        put_count(&mut bytes, range.end - range.start)?;
                        put(&mut bytes, range.slot);
                    }
                }
                TypeAnnotationTarget::Catch(index) => {
                    bytes.push(0x42);
                    put_count(&mut bytes, index)?;
                }
                TypeAnnotationTarget::InstanceOf(offset) => {
                    bytes.push(0x43);
                    put_count(&mut bytes, offset)?;
                }
                TypeAnnotationTarget::New(offset) => {
                    bytes.push(0x44);
                    put_count(&mut bytes, offset)?;
                }
                TypeAnnotationTarget::Cast { offset, index } => {
                    bytes.push(0x47);
                    put_count(&mut bytes, offset)?;
                    bytes.push(index);
                }
                TypeAnnotationTarget::Reference {
                    constructor,
                    offset,
                } => {
                    bytes.push(if constructor { 0x45 } else { 0x46 });
                    put_count(&mut bytes, offset)?;
                }
                TypeAnnotationTarget::InvocationArgument {
                    constructor,
                    offset,
                    index,
                } => {
                    bytes.push(if constructor { 0x48 } else { 0x49 });
                    put_count(&mut bytes, offset)?;
                    bytes.push(index);
                }
                TypeAnnotationTarget::ReferenceArgument {
                    constructor,
                    offset,
                    index,
                } => {
                    bytes.push(if constructor { 0x4a } else { 0x4b });
                    put_count(&mut bytes, offset)?;
                    bytes.push(index);
                }
            }
            bytes.push(u8::try_from(entry.path.len()).context("type annotation path is too long")?);
            for step in &entry.path {
                bytes.extend(match step {
                    AnnotationPath::Array => [0, 0],
                    AnnotationPath::Inner => [1, 0],
                    AnnotationPath::Wildcard => [2, 0],
                    AnnotationPath::Argument(index) => [3, *index],
                });
            }
            write_annotation(&mut bytes, pool, &entry.value)?;
        }
        write_attribute(header, pool, name, &bytes)?;
    }
    Ok(())
}

fn write_annotations(
    bytes: &mut Vec<u8>,
    pool: &mut Pool,
    annotations: &[RuntimeAnnotation],
) -> Result<()> {
    put_count(bytes, annotations.len())?;
    for annotation in annotations {
        write_annotation(bytes, pool, annotation)?;
    }
    Ok(())
}

fn write_annotation(
    bytes: &mut Vec<u8>,
    pool: &mut Pool,
    annotation: &RuntimeAnnotation,
) -> Result<()> {
    put(bytes, pool.utf8(&annotation.descriptor)?);
    put_count(bytes, annotation.elements.len())?;
    for (name, value) in &annotation.elements {
        put(bytes, pool.utf8(name)?);
        write_annotation_value(bytes, pool, value)?;
    }
    Ok(())
}

fn write_annotation_value(
    bytes: &mut Vec<u8>,
    pool: &mut Pool,
    value: &AnnotationValue,
) -> Result<()> {
    let (tag, index) = match value {
        AnnotationValue::Integer(value) => (b'I', pool.integer(*value)?),
        AnnotationValue::Narrow(tag, value) => (*tag, pool.integer(*value)?),
        AnnotationValue::Long(value) => (b'J', pool.long(*value)?),
        AnnotationValue::Float(bits) => (b'F', pool.float(*bits)?),
        AnnotationValue::Double(bits) => (b'D', pool.double(*bits)?),
        AnnotationValue::Boolean(value) => (b'Z', pool.integer(i32::from(*value))?),
        AnnotationValue::String(units) => (b's', pool.utf16(units.iter().copied())?),
        AnnotationValue::Class(descriptor) => (b'c', pool.utf8(descriptor)?),
        AnnotationValue::Enum { descriptor, name } => {
            bytes.push(b'e');
            put(bytes, pool.utf8(descriptor)?);
            put(bytes, pool.utf8(name)?);
            return Ok(());
        }
        AnnotationValue::Annotation(annotation) => {
            bytes.push(b'@');
            return write_annotation(bytes, pool, annotation);
        }
        AnnotationValue::Array(values) => {
            bytes.push(b'[');
            put_count(bytes, values.len())?;
            for value in values {
                write_annotation_value(bytes, pool, value)?;
            }
            return Ok(());
        }
    };
    bytes.push(tag);
    put(bytes, index);
    Ok(())
}

pub(super) fn put(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend(value.to_be_bytes());
}

pub(super) fn put_count(bytes: &mut Vec<u8>, count: usize) -> Result<()> {
    put(
        bytes,
        u16::try_from(count).context("classfile length or count exceeds 65535")?,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_literals_share_modified_utf8_entries() -> Result<()> {
        let mut pool = Pool::default();
        for name in ["Code", "L例;", "a\0b", "𐐀"] {
            let index = pool.utf8(name)?;
            assert_eq!(pool.utf16(name.encode_utf16())?, index);
            assert_eq!(pool.utf8(name)?, index);
        }
        assert_eq!(pool.slots, 4);
        let start = pool.bytes.len();
        assert_eq!(pool.utf16([0, 0xd800])?, 5);
        assert_eq!(
            &pool.bytes[start..],
            &[1, 0, 5, 0xc0, 0x80, 0xed, 0xa0, 0x80]
        );
        assert_eq!(pool.long(5)?, 6);
        assert_eq!(pool.utf8("next")?, 8);
        assert!(pool.utf8(&"a".repeat(65536)).is_err());
        assert_eq!(pool.slots, 8);
        Ok(())
    }
}
