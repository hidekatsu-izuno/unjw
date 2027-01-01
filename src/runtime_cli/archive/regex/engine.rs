//! Ordered backtracking with a reversible trail for captures and repetitions.

mod behind;
#[cfg(test)]
mod measure;
mod pike;
mod text;
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
};
use text::Prefix;
pub(super) use text::Text;
use unjw::java::regex::linear::{self, Plan};

use memchr::memmem::Finder;
use unjw::{java::identifier::CharacterProperty as Query, wasm::archive_runtime::regex as abi};

use super::{
    super::{break_iterator::grapheme::Grapheme, string_case::CaseData},
    classes,
    parse::{self, Anchor, Assertion, Atom, Node},
    point_at,
};

pub(super) struct Program {
    pub ascii: Option<std::sync::Arc<super::ascii::Key>>,
    code: Code,
    ordered: Option<pike::Machine>,
    minimum: usize,
    direct: DirectInput,
    prefix: Option<Prefix>,
    pub groups: usize,
    pub names: HashMap<String, usize>,
    pub flags: i32,
    release: i32,
    case: CaseData,
}

#[derive(Default)]
struct Code {
    ops: Vec<Op>,
    repetitions: usize,
    unique_entry: bool,
}

enum Op {
    Rune(Atom),
    GreedyRange {
        terminal: bool,
        low: u16,
        high: u16,
        min: usize,
        max: usize,
    },
    BehindLiteral(bool, Box<[u16]>),
    Fork(usize),
    Jump(usize),
    OpenGroup(usize),
    CloseGroup(usize),
    Enter(usize),
    Repeat {
        id: usize,
        min: usize,
        max: usize,
        end: usize,
        greedy: bool,
    },
    Increment(usize, usize),
    Assert(Assertion, Box<Code>, Option<behind::Span>),
    Accept,
}

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub from: usize,
    pub to: usize,
    pub anchoring: bool,
    pub transparent: bool,
    pub previous: usize,
}

#[derive(Clone, Default)]
pub(super) struct EndState {
    pub hit: bool,
    pub required: bool,
    // A failed candidate before the winning match ran out of input.
    pub earlier_hit: bool,
}

impl Program {
    pub fn compile(source: &[u16], flags: i32, release: i32) -> Result<Self, parse::Error> {
        let parsed = parse::parse(source, flags, release)?;
        let case = CaseData::load(release).map_err(|_| parse::Error {
            message: "Unsupported Java release".to_owned(),
            index: -1,
        })?;
        let minimum = parsed.node.minimum_length();
        let ordered = (linear::plan(&parsed.node) == Plan::Ordered
            && !terminal_range(&parsed.node))
        .then(|| pike::Machine::compile(&parsed.node));
        let mut code = if ordered.is_some() {
            Code::default()
        } else {
            Code::compile(parsed.node)
        };
        // The first assertion is entered once per search start. A lookbehind
        // also keys its attempts by that end position, so none can recur.
        if let Some(Op::Assert(_, first, _)) = code.ops.first_mut() {
            first.unique_entry = true;
        }
        let prefix = ordered
            .as_ref()
            .map_or_else(|| code.literal_prefix(), pike::Machine::literal_prefix);
        Ok(Self {
            direct: code.direct_input(),
            code,
            ordered,
            minimum,
            ascii: super::ascii::Key::new(source, flags, release),
            prefix: prefix.map(Prefix::new),
            groups: parsed.groups,
            names: parsed.names,
            flags: parsed.flags,
            release,
            case,
        })
    }

    pub fn can_borrow_input(&self, operation: i32) -> bool {
        match self.direct {
            DirectInput::Never => false,
            DirectInput::Bounded => true,
            // A minimum above one can rescan a long partial run at every
            // search start. Only borrow when there is a single start.
            DirectInput::Anchored => matches!(operation, abi::MATCHES | abi::LOOKING_AT),
        }
    }

    pub fn literal_unit(&self) -> Option<u16> {
        match self.code.ops.as_slice() {
            [
                Op::Rune(Atom::Rune(classes::Set::Range(start, end, flags))),
                Op::Accept,
            ] if start == end
                && flags & abi::CASE_INSENSITIVE == 0
                && !(0xd800..=0xdfff).contains(start) =>
            {
                u16::try_from(*start).ok()
            }
            _ => None,
        }
    }

    pub fn find(
        &self,
        text: Text<'_>,
        bounds: Bounds,
        at: usize,
        search: bool,
        require_end: bool,
        ends: &mut EndState,
        workspace: &mut Workspace,
        previous_groups: Option<&mut Vec<i32>>,
    ) -> Option<Vec<i32>> {
        let anchored_end = require_end.then_some(bounds.to);
        let nested = RefCell::new(None);
        let context = Context {
            nested: &nested,
            canonical_units: &OnceCell::new(),
            failures: &RefCell::default(),
            text,
            bounds,
            release: self.release,
            case: &self.case,
            anchor_from: if bounds.anchoring { bounds.from } else { 0 },
            anchor_to: if bounds.anchoring {
                bounds.to
            } else {
                text.len()
            },
        };
        if let Some(machine) = &self.ordered {
            let mut buffers = workspace.ordered.take().unwrap_or_default();
            let result = machine.find(
                self,
                context,
                at,
                search,
                anchored_end,
                ends,
                &mut buffers,
                previous_groups,
            );
            workspace.ordered = buffers.retained();
            return result;
        }
        if let Some(groups) = previous_groups {
            workspace.recycle_groups(groups);
        }
        let mut start = at;
        let mut scratch = workspace.outer.take().unwrap_or_default();
        nested.replace(workspace.nested.take());
        let prefix = self.prefix.as_ref().filter(|_| search);
        let result = loop {
            if let Some(prefix) = prefix {
                let Some(offset) = prefix.find(text.slice(start..bounds.to)) else {
                    ends.hit = true;
                    break None;
                };
                start += offset;
            }
            // Pattern.Start stops before an impossible suffix. Running a
            // zero-width boundary there could incorrectly set requireEnd.
            if search && bounds.to.saturating_sub(start) < self.minimum {
                ends.hit = true;
                break None;
            }
            scratch.reset(&self.code, 2 * (self.groups + 1));
            if let Some(end) = context.execute(&self.code, start, anchored_end, &mut scratch, ends)
            {
                let mut groups = std::mem::take(&mut scratch.groups);
                groups[0] = start as i32;
                groups[1] = end as i32;
                break Some(groups);
            }
            ends.earlier_hit |= ends.hit;
            if !search {
                break None;
            }
            if start >= bounds.to {
                ends.hit = true;
                break None;
            }
            start += text.point(start, bounds.to).1;
        };
        workspace.outer = scratch.retained();
        workspace.nested = nested.into_inner();
        result
    }
}

// Search native-endian UTF-16 bytes. A byte match spanning two adjacent
// units is not a candidate. Resume at the next aligned position, preserving
// overlapping occurrences even if an earlier occurrence failed its suffix.
fn find_prefix(prefix: &Finder<'_>, text: &[u16]) -> Option<usize> {
    let bytes: &[u8] = bytemuck::cast_slice(text);
    let mut pos = 0;
    loop {
        pos += prefix.find(&bytes[pos..])?;
        if pos % 2 == 0 {
            return Some(pos / 2);
        }
        pos += 1;
    }
}

#[test]
fn prefix_search_skips_odd_byte_matches_without_skipping_overlaps() {
    let finder = Finder::new(&[7, 7]);
    let odd = u16::from_ne_bytes([0, 7]);
    let even = u16::from_ne_bytes([7, 7]);
    assert_eq!(find_prefix(&finder, &[]), None);
    assert_eq!(
        find_prefix(&finder, &[odd, u16::from_ne_bytes([7, 0])]),
        None
    );
    assert_eq!(find_prefix(&finder, &[odd, even]), Some(1));
    assert_eq!(find_prefix(&finder, &[even, even]), Some(0));
}

// A matching BMP range consumes exactly one UTF-16 unit. In particular,
// never split a surrogate pair or bypass Java case folding.
fn unit_range(set: &classes::Set) -> Option<(u16, u16)> {
    if let classes::Set::Union(items) = set
        && let [only] = items.as_slice()
    {
        return unit_range(only);
    }
    let classes::Set::Range(lo, hi, flags) = *set else {
        return None;
    };
    if flags & abi::CASE_INSENSITIVE != 0 || (lo <= 0xdfff && hi >= 0xd800) {
        return None;
    }
    Some((lo.try_into().ok()?, hi.try_into().ok()?))
}

// Keep the bulk scan when a fixed prefix ends in a single greedy BMP
// range. There is no suffix to reject a successful run and restart it.
fn terminal_range(node: &Node) -> bool {
    match node {
        Node::Sequence(nodes) => nodes.split_last().is_some_and(|(last, prefix)| {
            prefix
                .iter()
                .all(|n| matches!(n, Node::Atom(Atom::Rune(_) | Atom::Dot(_))))
                && terminal_range(last)
        }),
        Node::Group(_, child) => terminal_range(child),
        Node::Repeat {
            node, greedy: true, ..
        } => matches!(node.as_ref(), Node::Atom(Atom::Rune(set)) if unit_range(set).is_some()),
        _ => false,
    }
}

fn literal_unit(op: &Op) -> Option<u16> {
    let Op::Rune(Atom::Rune(set)) = op else {
        return None;
    };
    let (lo, hi) = unit_range(set)?;
    (lo == hi).then_some(lo)
}

#[derive(Clone, Copy)]
enum DirectInput {
    Never,
    Bounded,
    Anchored,
}

impl Code {
    // Bound work inside a borrowed guest slice. Each failed start inspects
    // at most a fixed prefix. A terminal greedy range with minimum 0 or 1
    // either fails on its first unit or wins without retrying a shorter run.
    // Captures after the range may close, but nothing else can reject it.
    fn direct_input(&self) -> DirectInput {
        let [body @ .., Op::Accept] = self.ops.as_slice() else {
            return DirectInput::Never;
        };
        if body.is_empty() || body.len() > 128 {
            return DirectInput::Never;
        }
        for op in body {
            match op {
                Op::OpenGroup(_) | Op::CloseGroup(_) => {}
                Op::Rune(Atom::Rune(set)) if unit_range(set).is_some() => {}
                Op::GreedyRange {
                    terminal: true,
                    min,
                    ..
                } => {
                    return if *min <= 1 {
                        DirectInput::Bounded
                    } else {
                        DirectInput::Anchored
                    };
                }
                _ => return DirectInput::Never,
            }
        }
        DirectInput::Bounded
    }

    fn literal_prefix(&self) -> Option<Box<Finder<'static>>> {
        let mut bytes = Vec::new();
        // A shorter mandatory prefix remains sound for very long patterns.
        for op in self.ops.iter().take(128) {
            // Capture markers consume no input. They still execute at
            // the candidate position, as does a leading literal lookbehind.
            if matches!(
                op,
                Op::OpenGroup(_) | Op::CloseGroup(_) | Op::BehindLiteral(..)
            ) {
                continue;
            }
            let Some(unit) = literal_unit(op) else { break };
            bytes.extend(unit.to_ne_bytes());
        }
        (!bytes.is_empty()).then(|| Box::new(Finder::new(&bytes).into_owned()))
    }

    fn compile(node: Node) -> Self {
        let mut code = Self::default();
        code.emit(node);
        // Only closing captures may follow the run. They cannot reject a
        // match or consume more input. Classify once, outside the VM loop.
        if let Some(Op::GreedyRange { terminal, .. }) = code
            .ops
            .iter_mut()
            .rev()
            .find(|op| !matches!(op, Op::CloseGroup(_)))
        {
            *terminal = true;
        }
        code.ops.push(Op::Accept);
        code
    }

    fn emit(&mut self, node: Node) {
        match node {
            Node::Atom(atom) => self.ops.push(Op::Rune(atom)),
            Node::Sequence(nodes) => {
                for node in nodes {
                    self.emit(node);
                }
            }
            Node::Choice(nodes) => {
                let mut choices = nodes.into_iter().peekable();
                let mut exits = Vec::new();
                while let Some(node) = choices.next() {
                    if choices.peek().is_none() {
                        self.emit(node);
                        break;
                    }
                    let alternative = self.ops.len();
                    self.ops.push(Op::Fork(0));
                    self.emit(node);
                    exits.push(self.ops.len());
                    self.ops.push(Op::Jump(0));
                    self.ops[alternative] = Op::Fork(self.ops.len());
                }
                for exit in exits {
                    self.ops[exit] = Op::Jump(self.ops.len());
                }
            }
            Node::Group(id, node) => {
                self.ops.push(Op::OpenGroup(id));
                self.emit(*node);
                self.ops.push(Op::CloseGroup(id));
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
                ..
            } => {
                // No capture or other side effect inside this loop. All
                // shorter matches can share a single undo checkpoint.
                if greedy
                    && let Node::Atom(Atom::Rune(set)) = node.as_ref()
                    && let Some((low, high)) = unit_range(set)
                {
                    self.ops.push(Op::GreedyRange {
                        terminal: false,
                        low,
                        high,
                        min,
                        max,
                    });
                    return;
                }
                let id = self.repetitions;
                self.repetitions += 1;
                self.ops.push(Op::Enter(id));
                let head = self.ops.len();
                self.ops.push(Op::Repeat {
                    id,
                    min,
                    max,
                    end: 0,
                    greedy,
                });
                self.emit(*node);
                self.ops.push(Op::Increment(id, head));
                self.ops[head] = Op::Repeat {
                    id,
                    min,
                    max,
                    end: self.ops.len(),
                    greedy,
                };
            }
            Node::Assert(assertion, node) => {
                let span = match assertion {
                    Assertion::Behind { .. } => behind::Span::of(&node),
                    _ => None,
                };
                let inner = Self::compile(*node);
                if let Assertion::Behind { positive, .. } = assertion
                    && let Some(units) = inner.ops[..inner.ops.len() - 1]
                        .iter()
                        .map(literal_unit)
                        .collect::<Option<Vec<_>>>()
                {
                    self.ops
                        .push(Op::BehindLiteral(positive, units.into_boxed_slice()));
                } else {
                    self.ops.push(Op::Assert(assertion, Box::new(inner), span));
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct RepeatState {
    count: usize,
    position: usize,
    stalled: bool,
}

enum Undo {
    Capture(usize, i32),
    GroupStart(usize, i32),
    Repeat(usize, RepeatState),
}

struct Frame {
    instruction: usize,
    position: usize,
    checkpoint: usize,
    floor: usize,
}

// A MatchResult snapshot must not copy search stacks or keep their capacity.
#[derive(Default)]
pub(super) struct Workspace {
    outer: Option<Box<State>>,
    nested: Option<Box<State>>,
    ordered: Option<Box<pike::Buffers>>,
}

impl Clone for Workspace {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl Workspace {
    fn recycle_groups(&mut self, groups: &mut Vec<i32>) {
        if let Some(state) = &mut self.outer
            && groups.capacity() > state.groups.capacity()
        {
            state.groups = std::mem::take(groups);
        }
    }
}

#[derive(Default)]
struct State {
    groups: Vec<i32>,
    starts: Vec<i32>,
    repeats: Vec<RepeatState>,
    trail: Vec<Undo>,
    choices: Vec<Frame>,
}

impl State {
    // Limit only storage between uses, never the current search.
    fn retained(self: Box<Self>) -> Option<Box<Self>> {
        let bytes = (self.groups.capacity() + self.starts.capacity()) * size_of::<i32>()
            + self.repeats.capacity() * size_of::<RepeatState>()
            + self.trail.capacity() * size_of::<Undo>()
            + self.choices.capacity() * size_of::<Frame>();
        (bytes <= 16 * 1024).then_some(self)
    }

    fn reset(&mut self, code: &Code, slots: usize) {
        self.groups.clear();
        #[cfg(test)]
        measure::grow(measure::Buffer::Vm, &self.groups, slots);
        self.groups.resize(slots, -1);
        self.starts.clear();
        if slots > 2 {
            #[cfg(test)]
            measure::grow(measure::Buffer::Vm, &self.starts, slots / 2);
            self.starts.resize(slots / 2, -1);
        }
        self.repeats.clear();
        #[cfg(test)]
        measure::grow(measure::Buffer::Vm, &self.repeats, code.repetitions);
        self.repeats
            .resize(code.repetitions, RepeatState::default());
        self.choices.clear();
        self.trail.clear();
    }

    fn open_group(&mut self, group: usize, position: i32) {
        let previous = std::mem::replace(&mut self.starts[group], position);
        if !self.choices.is_empty() {
            #[cfg(test)]
            measure::grow(measure::Buffer::Vm, &self.trail, self.trail.len() + 1);
            self.trail.push(Undo::GroupStart(group, previous));
        }
    }

    fn save(&mut self, slot: usize, position: i32) {
        let previous = std::mem::replace(&mut self.groups[slot], position);
        if !self.choices.is_empty() {
            #[cfg(test)]
            measure::grow(measure::Buffer::Vm, &self.trail, self.trail.len() + 1);
            self.trail.push(Undo::Capture(slot, previous));
        }
    }

    fn repeat(&mut self, id: usize, value: RepeatState) {
        let previous = std::mem::replace(&mut self.repeats[id], value);
        if !self.choices.is_empty() {
            #[cfg(test)]
            measure::grow(measure::Buffer::Vm, &self.trail, self.trail.len() + 1);
            self.trail.push(Undo::Repeat(id, previous));
        }
    }

    fn fork(&mut self, instruction: usize, position: usize) {
        self.fork_range(instruction, position, position);
    }

    fn fork_range(&mut self, instruction: usize, position: usize, floor: usize) {
        #[cfg(test)]
        measure::grow(measure::Buffer::Vm, &self.choices, self.choices.len() + 1);
        self.choices.push(Frame {
            floor,
            instruction,
            position,
            checkpoint: self.trail.len(),
        });
    }

    fn backtrack(&mut self) -> Option<Frame> {
        let frame = self.choices.pop()?;
        while self.trail.len() > frame.checkpoint {
            match self.trail.pop().unwrap() {
                Undo::Capture(slot, value) => self.groups[slot] = value,
                Undo::GroupStart(group, value) => self.starts[group] = value,
                Undo::Repeat(id, value) => self.repeats[id] = value,
            }
        }
        if frame.position > frame.floor {
            self.fork_range(frame.instruction, frame.position - 1, frame.floor);
        }
        Some(frame)
    }
}

// Scoped to a single search. The same assertion always sees the same
// bounds (including transparent lookaround) and input during this call.
#[derive(Hash, PartialEq, Eq)]
struct Attempt {
    code: *const Code,
    position: usize,
    required_end: Option<usize>,
}

#[derive(Clone, Copy)]
struct Context<'a> {
    nested: &'a RefCell<Option<Box<State>>>,
    failures: &'a RefCell<HashMap<Attempt, (Vec<i32>, EndState)>>,
    text: Text<'a>,
    canonical_units: &'a OnceCell<Vec<u16>>,
    bounds: Bounds,
    release: i32,
    case: &'a CaseData,
    anchor_from: usize,
    anchor_to: usize,
}

impl Context<'_> {
    fn run(
        self,
        code: &Code,
        position: usize,
        required_end: Option<usize>,
        groups: &[i32],
        ends: &mut EndState,
    ) -> Option<(usize, Box<State>)> {
        let key = Attempt {
            code,
            position,
            required_end,
        };
        if !code.unique_entry
            && let Some((previous, observed)) = self.failures.borrow().get(&key)
            && previous == groups
        {
            ends.merge(observed);
            return None;
        }
        // Take before executing: deeper assertions cannot overwrite this frame.
        let mut state = self.nested.take().unwrap_or_default();
        state.reset(code, groups.len());
        state.groups.copy_from_slice(groups);
        let mut observed = EndState::default();
        let result = self.execute(code, position, required_end, &mut state, &mut observed);
        ends.merge(&observed);
        if result.is_none() && !code.unique_entry {
            // Limit cache storage only. Eviction simply repeats normal evaluation.
            let mut cache = self.failures.borrow_mut();
            if cache.len() >= 32768 / (groups.len() + 16) {
                cache.clear();
            }
            if groups.len() < 32768 {
                cache.insert(key, (groups.to_vec(), observed));
            }
        }
        if let Some(end) = result {
            Some((end, state))
        } else {
            self.nested.replace(state.retained());
            None
        }
    }

    fn execute(
        self,
        code: &Code,
        mut position: usize,
        required_end: Option<usize>,
        state: &mut State,
        ends: &mut EndState,
    ) -> Option<usize> {
        let mut pc = 0;
        loop {
            let advanced = match &code.ops[pc] {
                Op::BehindLiteral(positive, units) => {
                    let from = if self.bounds.transparent {
                        0
                    } else {
                        self.bounds.from
                    };
                    let matched = position
                        .checked_sub(units.len())
                        .is_some_and(|start| start >= from && self.text.literal(start, units));
                    matched == *positive
                }
                Op::GreedyRange {
                    terminal,
                    low,
                    high,
                    min,
                    max,
                } => {
                    let start = position;
                    let limit = start.saturating_add(*max).min(self.bounds.to);
                    position = self.text.scan(position, limit, *low, *high);
                    let count = position - start;
                    if position == self.bounds.to && count < *max {
                        ends.hit = true;
                    }
                    // Shortening a terminal run cannot reach an end farther
                    // right. Lookbehind may require an earlier end, however.
                    if count > *min
                        && (!*terminal || required_end.is_some_and(|end| end < position))
                    {
                        state.fork_range(pc + 1, position - 1, start + min);
                    }
                    count >= *min
                }
                Op::Rune(Atom::Composed(set)) => {
                    if position >= self.bounds.to {
                        ends.hit = true;
                        false
                    } else {
                        let mut best = None;
                        super::canonical::class_ends(
                            set,
                            &self.text.canonical(self.canonical_units)[..self.bounds.to],
                            position,
                            self.case,
                            |end| {
                                if let Some(previous) = best.replace(end) {
                                    state.fork(pc + 1, previous);
                                }
                            },
                        );
                        if let Some(end) = best {
                            position = end;
                            true
                        } else {
                            if self.release <= 17
                                && position + self.text.point(position, self.text.len()).1
                                    == self.bounds.to
                            {
                                ends.hit = true;
                            }
                            false
                        }
                    }
                }
                Op::Rune(atom) => {
                    if let Some(end) = self.rune(atom, position, &state.groups, ends) {
                        position = end;
                        true
                    } else {
                        false
                    }
                }
                Op::Fork(alternative) => {
                    state.fork(*alternative, position);
                    true
                }
                Op::Jump(target) => {
                    pc = *target;
                    continue;
                }
                Op::OpenGroup(group) => {
                    state.open_group(*group, position as i32);
                    true
                }
                Op::CloseGroup(group) => {
                    state.save(2 * group, state.starts[*group]);
                    state.save(2 * group + 1, position as i32);
                    true
                }
                Op::Enter(id) => {
                    state.repeat(
                        *id,
                        RepeatState {
                            position,
                            ..RepeatState::default()
                        },
                    );
                    true
                }
                Op::Repeat {
                    id,
                    min,
                    max,
                    end,
                    greedy,
                } => {
                    let repetition = state.repeats[*id];
                    if repetition.count >= *min {
                        if repetition.count == *max || repetition.stalled {
                            pc = *end;
                            continue;
                        }
                        if *greedy {
                            state.fork(*end, position);
                        } else {
                            state.fork(pc + 1, position);
                            pc = *end;
                            continue;
                        }
                    }
                    true
                }
                Op::Increment(id, target) => {
                    let previous = state.repeats[*id];
                    state.repeat(
                        *id,
                        RepeatState {
                            count: previous.count + 1,
                            position,
                            stalled: previous.position == position,
                        },
                    );
                    pc = *target;
                    continue;
                }
                Op::Assert(kind, inner, span) => {
                    self.assert(*kind, inner, *span, &mut position, state, ends)
                }
                Op::Accept if required_end.is_none_or(|end| end == position) => {
                    return Some(position);
                }
                Op::Accept => false,
            };
            if advanced {
                pc += 1;
            } else {
                let retry = state.backtrack()?;
                pc = retry.instruction;
                position = retry.position;
            }
        }
    }

    fn assert(
        self,
        kind: Assertion,
        code: &Code,
        span: Option<behind::Span>,
        position: &mut usize,
        state: &mut State,
        ends: &mut EndState,
    ) -> bool {
        let mut look = self;
        if self.bounds.transparent && !matches!(kind, Assertion::Atomic) {
            look.bounds.from = 0;
            look.bounds.to = self.text.len();
        }
        let matched = match kind {
            Assertion::Ahead(_) => look.run(code, *position, None, &state.groups, ends),
            Assertion::Behind { points, .. } => {
                let attempt = |start| {
                    #[cfg(test)]
                    measure::attempt();
                    look.run(code, start, Some(*position), &state.groups, ends)
                };
                match span {
                    Some(span) => {
                        span.search(look.text, look.bounds.from, *position, points, attempt)
                    }
                    None => (look.bounds.from..=*position).rev().find_map(attempt),
                }
            }
            Assertion::Atomic => self.run(code, *position, None, &state.groups, ends),
        };
        if matches!(
            kind,
            Assertion::Ahead(false)
                | Assertion::Behind {
                    positive: false,
                    ..
                }
        ) {
            if matches!(kind, Assertion::Ahead(false)) && *position >= look.bounds.to {
                ends.required = true;
            }
            if let Some((_, inner)) = matched {
                self.nested.replace(inner.retained());
                return false;
            }
            return true;
        }
        let Some((end, inner)) = matched else {
            return false;
        };
        if matches!(kind, Assertion::Atomic) {
            *position = end;
        }
        for (slot, group) in inner.groups.iter().copied().enumerate() {
            if group != state.groups[slot] {
                state.save(slot, group);
            }
        }
        self.nested.replace(inner.retained());
        true
    }

    fn rune(
        self,
        atom: &Atom,
        position: usize,
        groups: &[i32],
        ends: &mut EndState,
    ) -> Option<usize> {
        if let Atom::Anchor(anchor, flags) = atom {
            return self
                .anchor(*anchor, *flags, position, ends)
                .then_some(position);
        }
        if let Atom::Reference(group, flags) = atom {
            let [start, end] = *groups.get(group.checked_mul(2)?..)?.first_chunk::<2>()?;
            if start < 0 || end < start || end as usize > self.text.len() {
                return None;
            }
            let captured = self.text.slice(start as usize..end as usize);
            let target_end = position + captured.len();
            if target_end > self.bounds.to {
                ends.hit = true;
                return None;
            }
            let target = self.text.slice(position..target_end);
            if *flags & abi::CASE_INSENSITIVE == 0 {
                return (captured == target).then_some(target_end);
            }
            let mut cursor = 0;
            while cursor < captured.len() {
                let (left, width) = captured.point(cursor, captured.len());
                let (right, right_width) = target.point(cursor, target.len());
                if width != right_width || !classes::equivalent(left, right, *flags, self.case) {
                    return None;
                }
                cursor += width;
            }
            return Some(target_end);
        }
        if position >= self.bounds.to {
            ends.hit = true;
            return None;
        }
        let (point, width) = self.text.point(position, self.bounds.to);
        match atom {
            Atom::Canonical(literal) => literal.consume(
                &self.text.canonical(self.canonical_units)[..self.bounds.to],
                position,
                self.case,
                &mut ends.hit,
            ),
            Atom::Composed(_) => unreachable!(),
            Atom::Rune(set) => {
                let matched = set.contains(point, self.case);
                if position + 1 == self.bounds.to && (0xd800..=0xdbff).contains(&point) {
                    // A following low surrogate replaces this standalone unit with
                    // one of 1024 code points. Only flag a change in membership.
                    let base = 0x10000 + ((point - 0xd800) << 10);
                    if (base..base + 1024).any(|cp| set.contains(cp, self.case) != matched) {
                        ends.hit = true;
                        ends.required |= matched;
                    }
                }
                matched.then_some(position + width)
            }
            Atom::Dot(flags) => (*flags & abi::DOTALL != 0
                || !parse::line_terminator(point, *flags))
            .then_some(position + width),
            Atom::LineBreak => {
                let extra = point == 13 && self.at(position + 1) == Some(10);
                matches!(point, 10..=13 | 0x85 | 0x2028 | 0x2029)
                    .then_some(position + width + usize::from(extra))
            }
            Atom::Grapheme => Some(
                self.text
                    .next_cluster(self.release, position, self.bounds.to),
            ),
            Atom::Anchor(_, _) | Atom::Reference(_, _) => unreachable!(),
        }
    }

    fn at(self, position: usize) -> Option<u32> {
        self.text
            .get(position)
            .filter(|_| position < self.bounds.to)
            .map(u32::from)
    }

    fn anchor(self, anchor: Anchor, flags: i32, position: usize, ends: &mut EndState) -> bool {
        let multiline = flags & abi::MULTILINE != 0;
        let at_end = position == self.anchor_to;
        let at_start = position == self.anchor_from;
        let here = self.text.get(position).map(u32::from);
        let previous = position
            .checked_sub(1)
            .and_then(|index| self.text.get(index))
            .map(u32::from);
        match anchor {
            Anchor::Start => at_start,
            Anchor::LastEnd => position == self.bounds.previous,
            Anchor::End => {
                ends.hit |= at_end;
                ends.required |= at_end;
                at_end
            }
            Anchor::LineStart => {
                if multiline && at_end {
                    ends.hit = true;
                    return false;
                }
                at_start
                    || multiline
                        && position > self.anchor_from
                        && previous.is_some_and(|point| parse::line_terminator(point, flags))
                        && !(flags & abi::UNIX_LINES == 0
                            && previous == Some(13)
                            && here == Some(10))
            }
            Anchor::LineEnd | Anchor::FinalEnd => {
                let line_break = position < self.anchor_to
                    && here.is_some_and(|point| parse::line_terminator(point, flags))
                    && !(flags & abi::UNIX_LINES == 0
                        && here == Some(10)
                        && previous == Some(13)
                        && position > self.anchor_from);
                let before_last_break = line_break
                    && (position + 1 == self.anchor_to
                        || here == Some(13)
                            && self.text.get(position + 1) == Some(10)
                            && position + 2 == self.anchor_to);
                let multiple = matches!(anchor, Anchor::LineEnd) && multiline;
                if at_end || !multiple && before_last_break {
                    ends.hit = true;
                    ends.required = true;
                    true
                } else {
                    multiple && line_break
                }
            }
            Anchor::Word(wanted) => self.word_boundary(flags, position, ends) == wanted,
            Anchor::Grapheme => self.grapheme_boundary(position, ends),
        }
    }

    fn grapheme_boundary(self, position: usize, ends: &mut EndState) -> bool {
        let (begin, end) = if self.bounds.transparent {
            (0, self.text.len())
        } else {
            (self.bounds.from, self.bounds.to)
        };
        if position == begin {
            return true;
        }
        if position >= end {
            ends.hit = true;
            ends.required = true;
            return true;
        }
        if (0xd800..=0xdbff).contains(&self.text.get(position - 1).unwrap())
            && (0xdc00..=0xdfff).contains(&self.text.get(position).unwrap())
        {
            return false;
        }
        let rules = Grapheme::new(self.release);
        let (left, mut at) = previous(self.text, position, begin);
        let (right, _) = self.text.point(position, end);
        if self.release == 11 || !rules.needs_context(left, right) {
            return rules.pair_boundary(left, right);
        }
        // For flags, emoji and Indic conjuncts, restart at a guaranteed
        // boundary inside the visible region, even after backtracking.
        let mut current = left;
        while at > begin {
            let (prior, offset) = previous(self.text, at, begin);
            if !rules.needs_context(prior, current) && rules.pair_boundary(prior, current) {
                break;
            }
            current = prior;
            at = offset;
        }
        while at < position {
            at = self.text.next_cluster(self.release, at, end);
        }
        at == position
    }

    fn word_boundary(self, flags: i32, position: usize, ends: &mut EndState) -> bool {
        let (begin, end) = if self.bounds.transparent {
            (0, self.text.len())
        } else {
            (self.bounds.from, self.bounds.to)
        };
        let unicode = flags & abi::UNICODE_CHARACTER_CLASS != 0;
        let word = |point| {
            if unicode {
                classes::unicode_word(point, self.release)
            } else if self.release <= 17 {
                point == 95 || classes::query(point, self.release, Query::IsLetterOrDigit) != 0
            } else {
                classes::ascii_word(point)
            }
        };
        let left = if position > begin {
            let (point, offset) = previous(self.text, position, begin);
            word(point)
                || !unicode
                    && classes::query(point, self.release, Query::Type) == 6
                    && base_character(self.text, offset, begin, self.release)
        } else {
            false
        };
        let right = if position < end {
            let (point, _) = self.text.point(position, end);
            word(point)
                || !unicode
                    && classes::query(point, self.release, Query::Type) == 6
                    && base_character(self.text, position, begin, self.release)
        } else {
            ends.hit = true;
            ends.required = true;
            false
        };
        left != right
    }
}

fn previous(text: Text<'_>, position: usize, begin: usize) -> (u32, usize) {
    let mut at = position - 1;
    if (0xdc00..=0xdfff).contains(&text.get(at).unwrap())
        && at > begin
        && (0xd800..=0xdbff).contains(&text.get(at - 1).unwrap())
    {
        at -= 1;
    }
    (text.point(at, position).0, at)
}

fn base_character(text: Text<'_>, mut position: usize, begin: usize, release: i32) -> bool {
    while position > begin {
        let (point, at) = previous(text, position, begin);
        if classes::query(point, release, Query::Type) != 6 {
            return if release >= 21 {
                classes::ascii_word(point)
            } else {
                classes::query(point, release, Query::IsLetterOrDigit) != 0
            };
        }
        position = at;
    }
    false
}
