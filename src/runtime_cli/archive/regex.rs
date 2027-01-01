//! Java regex pattern programs and per-matcher state owned by the Rust runtime.

#![forbid(unsafe_code)]

mod ascii;
pub(super) mod dfa;
mod engine;
#[cfg(test)]
mod input_memory;
mod scanner;

use unjw::java::regex::{canonical, classes, parse};

use regex::bytes::{CaptureLocations, Regex};
use std::{
    cell::RefCell,
    ops::Range,
    sync::{Arc, Weak},
};

thread_local! {
    static FAST_CAPTURES: RefCell<Option<(Weak<Regex>, CaptureLocations)>> = const { RefCell::new(None) };
}

use unjw::wasm::archive_runtime::{Import, MODULE, regex as abi};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val, bail,
    error::Context,
};

use super::{
    http::{GuestArray, char_array, char_array_from_slice, units},
    object::{Payload, PayloadAllocator},
    string_case::point_at,
};
use engine::{Bounds, EndState, Program, Text};

use crate::runtime_cli::archive::Handle;

pub(super) struct CompleteMatch(Program);

impl CompleteMatch {
    pub fn new(
        source: &[u16],
        flags: i32,
        release: i32,
    ) -> std::result::Result<Self, (String, i32)> {
        Program::compile(source, flags, release)
            .map(Self)
            .map_err(|error| (error.message, error.index))
    }

    fn ascii_full(&self, len: usize) -> Option<Arc<Regex>> {
        self.0.ascii.as_ref()?.get(ascii::Mode::Full, len)
    }

    fn matches_java(&self, text: &[u16]) -> bool {
        Matcher::new(text.len()).search(&self.0, text, abi::MATCHES, 0) == 1
    }

    pub fn matches(&self, text: &[u16]) -> bool {
        if let Some(regex) = self.ascii_full(text.len()) {
            return ascii::full_input(text).is_some_and(|bytes| regex.is_match(&bytes));
        }
        self.matches_java(text)
    }

    pub(super) fn captures(&self, text: &[u16]) -> Option<Vec<i32>> {
        let mut matcher = Matcher::new(text.len());
        (matcher.search(&self.0, text, abi::MATCHES, 0) == 1).then_some(matcher.groups)
    }

    pub fn matches_path<T: 'static>(
        caller: &mut Caller<'_, T>,
        handle: &Handle,
        path: &GuestArray,
    ) -> Result<bool> {
        use super::host_ref;

        let len = path.len(&*caller)? as usize;
        let matcher = host_ref::<Self, _>(caller, handle, "invalid path matcher")?;
        if let Some(regex) = matcher.ascii_full(len) {
            // Release the WasmGC borrow before invoking the regex engine.
            let bytes = with_input_text(caller, path, len, |text| match text {
                Text::Latin1(bytes) => bytes.is_ascii().then(|| bytes.to_vec()),
                Text::Utf16(units) => ascii::full_input(units),
            })?;
            return Ok(bytes.is_some_and(|bytes| regex.is_match(&bytes)));
        }
        let text = copy_input(&mut *caller, path, len, false)?;
        let matcher = host_ref::<Self, _>(caller, handle, "invalid path matcher")?;
        Ok(Matcher::new(len).search_view(&matcher.0, text.view(), abi::MATCHES, 0) == 1)
    }
}

// Retain at most 128 KiB of UTF-16 plus a lazy 64 KiB ASCII view.
// Larger inputs and mutable CharSequences are never retained.
const MAX_CACHED_UNITS: usize = 64 * 1024;

#[derive(Clone)]
enum Input {
    Latin1(Vec<u8>),
    Utf16(Vec<u16>, Option<Vec<u8>>),
}

impl Input {
    fn len(&self) -> usize {
        match self {
            Self::Latin1(bytes) => bytes.len(),
            Self::Utf16(units, _) => units.len(),
        }
    }

    // The byte regex translator only emits positive ASCII classes. Bytes
    // 128..=255 therefore preserve both offsets and the original Latin-1
    // text, including for a later usePattern or end-state replay.
    fn latin1(units: &[u16]) -> Option<Self> {
        ascii::latin1(units).map(Self::Latin1)
    }

    fn cached(units: &[u16], ascii: bool) -> Self {
        if !ascii {
            return Self::Utf16(units.to_vec(), None);
        }
        Self::latin1(units)
            .unwrap_or_else(|| Self::Utf16(units.to_vec(), Some(ascii::project(units))))
    }

    fn prepare(&mut self) {
        if let Self::Utf16(units, projected @ None) = self {
            if let Some(narrow) = Self::latin1(units) {
                #[cfg(test)]
                input_memory::before_swap(units, &narrow);
                *self = narrow;
            } else {
                *projected = Some(ascii::project(units));
            }
        }
    }

    fn bytes(&self) -> &[u8] {
        match self {
            Self::Latin1(bytes) | Self::Utf16(_, Some(bytes)) => bytes,
            Self::Utf16(_, None) => unreachable!("unprepared regex input"),
        }
    }

    fn view(&self) -> Text<'_> {
        match self {
            Self::Latin1(bytes) => Text::Latin1(bytes),
            Self::Utf16(units, _) => Text::Utf16(units),
        }
    }
}

// End flags describe failed alternatives as well as the winning match.
// Retain the immutable inputs for the most recent operation until queried.
#[derive(Clone)]
struct Replay {
    program: Arc<Program>,
    input: Arc<Input>,
    at: usize,
    search: bool,
}

struct AsciiStep {
    regex: Arc<Regex>,
    at: usize,
    search: bool,
}

struct Matcher {
    workspace: engine::Workspace,
    input: Option<Arc<Input>>,
    replay: Option<Replay>,
    captures: Option<(Weak<Regex>, CaptureLocations)>,
    first: i32,
    last: usize,
    previous: Option<usize>,
    append_position: usize,
    groups: Vec<i32>,
    from: usize,
    to: usize,
    anchoring: bool,
    transparent: bool,
    ends: EndState,
}

impl Matcher {
    fn new(length: usize) -> Self {
        Self {
            workspace: engine::Workspace::default(),
            input: None,
            replay: None,
            captures: None,
            first: -1,
            last: 0,
            previous: None,
            append_position: 0,
            groups: Vec::new(),
            from: 0,
            to: length,
            anchoring: true,
            transparent: false,
            ends: EndState::default(),
        }
    }

    fn reset(&mut self, length: usize) {
        self.first = -1;
        self.last = 0;
        self.previous = None;
        self.append_position = 0;
        self.groups.clear();
        self.from = 0;
        self.to = length;
    }

    fn ascii_step(&self, program: &Program, len: usize, operation: i32) -> Option<AsciiStep> {
        let search = operation == abi::FIND;
        let at = if search {
            self.last + usize::from(self.first == self.last as i32)
        } else {
            0
        };
        let mode = if search {
            ascii::Mode::Search
        } else {
            ascii::Mode::Full
        };
        if (search || operation == abi::MATCHES)
            && self.from == 0
            && self.to == len
            && at <= self.to
            && self.anchoring
            && !self.transparent
            && let Some(regex) = program.ascii.as_ref().and_then(|key| key.get(mode, len))
        {
            Some(AsciiStep { regex, at, search })
        } else {
            None
        }
    }

    fn step(
        &mut self,
        program: &Arc<Program>,
        input: &mut Arc<Input>,
        operation: i32,
        index: i32,
        ascii: Option<AsciiStep>,
    ) -> i32 {
        if let Some(AsciiStep { regex, at, search }) = ascii {
            self.replay = None;
            if matches!(**input, Input::Utf16(_, None)) {
                Arc::make_mut(input).prepare();
            }
            let bytes = input.bytes();
            self.replay = Some(Replay {
                program: program.clone(),
                input: input.clone(),
                at,
                search,
            });
            self.ends = EndState::default();
            self.groups.clear();
            if program.groups == 0 {
                if search {
                    if let Some(hit) = regex.find_at(bytes, at) {
                        self.groups.extend([hit.start() as i32, hit.end() as i32]);
                    }
                } else if regex.is_match(bytes) {
                    self.groups.extend([0, bytes.len() as i32]);
                }
            } else {
                let key = Arc::downgrade(&regex);
                if self
                    .captures
                    .as_ref()
                    .is_none_or(|(old, _)| !old.ptr_eq(&key))
                {
                    self.captures = Some((key, regex.capture_locations()));
                }
                let (_, locations) = self.captures.as_mut().unwrap();
                if regex.captures_read_at(locations, bytes, at).is_some() {
                    for i in 0..=program.groups {
                        self.groups.extend(
                            locations
                                .get(i)
                                .map_or([-1, -1], |(a, b)| [a as i32, b as i32]),
                        );
                    }
                }
            }
            self.first = self.groups.first().copied().unwrap_or(-1);
            if self.first >= 0 {
                self.last = self.groups[1] as usize;
            }
            self.previous = Some(self.last);
            return i32::from(self.first >= 0);
        }
        self.search_view(program, input.view(), operation, index)
    }

    fn resolve_ends(&mut self) {
        if let Some(replay) = self.replay.take() {
            let bounds = Bounds {
                from: 0,
                to: replay.input.len(),
                anchoring: true,
                transparent: false,
                previous: replay.at,
            };
            replay.program.find(
                replay.input.view(),
                bounds,
                replay.at,
                replay.search,
                !replay.search,
                &mut self.ends,
                &mut self.workspace,
                None,
            );
        }
    }

    fn search(&mut self, program: &Program, text: &[u16], operation: i32, index: i32) -> i32 {
        self.search_view(program, Text::Utf16(text), operation, index)
    }

    fn search_view(
        &mut self,
        program: &Program,
        text: Text<'_>,
        operation: i32,
        index: i32,
    ) -> i32 {
        let at = match operation {
            abi::FIND => {
                let at = (self.last + usize::from(self.first == self.last as i32)).max(self.from);
                if at > self.to {
                    self.groups.clear();
                    return 0;
                }
                at
            }
            abi::FIND_AT => {
                if index < 0 || index as usize > text.len() {
                    return abi::BAD_INDEX;
                }
                self.reset(text.len());
                index as usize
            }
            abi::MATCHES | abi::LOOKING_AT => self.from,
            _ => return abi::BAD_INDEX,
        };
        if self.to > text.len() {
            return abi::BAD_INDEX;
        }
        self.replay = None;
        self.ends = EndState::default();
        let bounds = Bounds {
            from: self.from,
            to: self.to,
            anchoring: self.anchoring,
            transparent: self.transparent,
            previous: self.previous.unwrap_or(at),
        };
        let search = matches!(operation, abi::FIND | abi::FIND_AT);
        let result = program.find(
            text,
            bounds,
            at,
            search,
            operation == abi::MATCHES,
            &mut self.ends,
            &mut self.workspace,
            Some(&mut self.groups),
        );
        if let Some(groups) = result {
            self.first = groups[0];
            self.last = groups[1] as usize;
            self.groups = groups;
        } else {
            self.first = -1;
            self.groups.clear();
        }
        self.previous = Some(self.last);
        i32::from(self.first >= 0)
    }

    fn offsets(
        &self,
        program: &Program,
        operation: i32,
        group: i32,
        name: Option<&str>,
    ) -> (i32, i32) {
        if self.first < 0 {
            return (abi::UNMATCHED, -1);
        }
        let group = match operation {
            abi::WHOLE_MATCH => return (self.first, self.last as i32),
            abi::NAME => match name.and_then(|name| program.names.get(name)) {
                Some(&group) => group,
                None => return (abi::BAD_NAME, -1),
            },
            _ if (0..=program.groups as i32).contains(&group) => group as usize,
            _ => return (abi::BAD_INDEX, -1),
        };
        self.groups
            .get(2 * group..)
            .and_then(|slice| slice.first_chunk::<2>())
            .map_or((-1, -1), |&[start, end]| (start, end))
    }
}

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!([RegexDfaMatch], |l, r, _, _| dfa::link(l, r)),
        service!(
            [
                ScannerAdvance,
                ScannerNumber,
                ScannerNumberMatch,
                ScannerScan,
                ScannerSource,
                ScannerText
            ],
            |l, _, _, _| scanner::link(l)
        ),
        service!([RegexCompactMatch], |l, _, _, _| compact_match(l)),
        service!(
            [RegexCompile, RegexDiagnosticPattern],
            |l, _, _, _| pattern(l)
        ),
        service!(
            [
                RegexControl,
                RegexFastMatch,
                RegexProperty,
                RegexSnapshot,
                RegexState,
                RegexStep
            ],
            |l, _, _, _| matcher_ops(l)
        ),
        service!([RegexNames, RegexOffsets], |l, _, _, _| names_and_offsets(
            l
        )),
        service!([RegexReplace], |l, _, _, _| replace_ops(l)),
        service!([RegexQuote], |l, _, _, _| quote_op(l)),
        service!([RegexSplit, RegexSplitOffsets], |l, _, _, _| split_op(l)),
    ]
}

// Only unaligned or big-endian UTF-16 needs scratch space. The first
// chunk must cover every fixed run and the variable prefix.
const MATCH_CHUNK: usize = 4096;
const _: () = assert!(MATCH_CHUNK >= abi::compact::LIMIT);

// General matching needs random access to the entire input. Borrow the
// checked packed array when possible; only unaligned or big-endian i16
// storage needs decoding. No guest reference escapes the callback.
fn with_input_text<T: 'static, R>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    len: usize,
    read: impl FnOnce(Text<'_>) -> R,
) -> Result<R> {
    with_input_range(store, input, 0, len, read)
}

fn with_input_range<T: 'static, R>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    start: u32,
    len: usize,
    read: impl FnOnce(Text<'_>) -> R,
) -> Result<R> {
    input.with_packed_bytes_and_data(store, start, len, |ty, bytes, _| {
        if matches!(ty, wasmtime::StorageType::I8) {
            return Ok(read(Text::Latin1(bytes)));
        }
        #[cfg(target_endian = "little")]
        if let Ok(units) = bytemuck::try_cast_slice(bytes) {
            return Ok(read(Text::Utf16(units)));
        }
        let mut units = Vec::new();
        units
            .try_reserve_exact(len)
            .context("copying regex input")?;
        units.extend(
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_le_bytes),
        );
        Ok(read(Text::Utf16(&units)))
    })?
}

fn copy_input<T: 'static>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    len: usize,
    ascii: bool,
) -> Result<Input> {
    with_input_text(store, input, len, |text| match text {
        Text::Latin1(bytes) => Input::Latin1(bytes.to_vec()),
        Text::Utf16(units) => Input::cached(units, ascii),
    })
}

fn fast_ascii<T: 'static>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    out: &mut [u8],
) -> Result<bool> {
    with_input_text(store, input, out.len(), |text| {
        match text {
            Text::Latin1(bytes) if bytes.is_ascii() => out.copy_from_slice(bytes),
            Text::Utf16(units) if encoding_rs::mem::is_basic_latin(units) => {
                encoding_rs::mem::convert_utf16_to_latin1_lossy(units, out);
            }
            _ => return false,
        }
        true
    })
}

fn scan_string<T: 'static>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    len: usize,
    mut check: impl FnMut(Text<'_>, bool) -> bool,
) -> Result<bool> {
    input.with_packed_bytes_and_data(store, 0, len, |ty, bytes, _| {
        if matches!(ty, wasmtime::StorageType::I8) {
            return check(Text::Latin1(bytes), true);
        }
        #[cfg(target_endian = "little")]
        if let Ok(units) = bytemuck::try_cast_slice(bytes) {
            return check(Text::Utf16(units), true);
        }
        scan_unaligned(bytes, check)
    })
}

#[cold]
fn scan_unaligned(bytes: &[u8], mut check: impl FnMut(Text<'_>, bool) -> bool) -> bool {
    let mut units = [0; MATCH_CHUNK];
    for (i, chunk) in bytes.chunks(2 * MATCH_CHUNK).enumerate() {
        let pairs = chunk.as_chunks::<2>().0;
        for (dst, &pair) in units.iter_mut().zip(pairs) {
            *dst = u16::from_le_bytes(pair);
        }
        if !check(Text::Utf16(&units[..pairs.len()]), i == 0) {
            return false;
        }
    }
    true
}

fn compact_input<T: 'static>(
    store: impl wasmtime::AsContextMut<Data = T>,
    input: &GuestArray,
    words: [i64; 3],
) -> Result<bool> {
    let len = input.len(store.as_context())? as usize;
    if len == 0 || (len > abi::compact::LIMIT && !abi::compact::variable(words[0])) {
        return Ok(false);
    }
    scan_string(store, input, len, |part, first| match (part, first) {
        (Text::Latin1(bytes), true) => abi::compact::matches(words, bytes),
        (Text::Utf16(units), true) => abi::compact::matches(words, units),
        (Text::Latin1(bytes), false) => abi::compact::matches_tail(words[0], bytes),
        (Text::Utf16(units), false) => abi::compact::matches_tail(words[0], units),
    })
}

fn compact_match<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::RegexCompactMatch.name(),
        |caller: Caller<'_, T>, input: GuestArray, a: i64, b: i64, c: i64| -> Result<i32> {
            compact_input(caller, &input, [a, b, c]).map(i32::from)
        },
    )?;
    Ok(())
}

fn pattern<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::RegexCompile.name(), compile::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::RegexDiagnosticPattern.name(),
        |mut caller: Caller<'_, T>, pattern: GuestArray, release: i32| {
            let source = units(&mut caller, &pattern)?;
            if let Some(expanded) = canonical::rewrite(&source, release, true) {
                char_array_from_slice(&mut caller, &pattern, &expanded)
            } else {
                Ok(pattern)
            }
        },
    )?;
    Ok(())
}

fn matcher_ops<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::RegexState.name(),
        |mut caller: Caller<'_, T>, length: i32| {
            ExternRef::new(&mut caller, Matcher::new(length as usize))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegexSnapshot.name(),
        |mut caller: Caller<'_, T>, state: Handle| {
            // MatchResult owns its Java text snapshot. Copy the offsets only;
            // cloning the matcher would allocate a second CaptureLocations.
            let state = matcher(&caller, &state)?;
            let copy = Matcher {
                first: state.first,
                last: state.last,
                groups: state.groups.clone(),
                ..Matcher::new(state.to)
            };
            ExternRef::new(&mut caller, copy)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegexStep.name(),
        |mut caller: Caller<'_, T>,
         pattern: Handle,
         state: Handle,
         input: GuestArray,
         operation: i32,
         index: i32|
         -> Result<i32> {
            let program = program(&caller, &pattern)?;
            let immutable = operation & abi::STRING_INPUT != 0;
            let operation = operation & !abi::STRING_INPUT;
            let current = matcher(&caller, &state)?;
            let cached = current.input.as_ref().filter(|_| immutable);
            let len = match cached {
                Some(text) => text.len(),
                None => input.len(&caller)? as usize,
            };
            if !immutable || len > MAX_CACHED_UNITS {
                // sequence() has already snapshotted mutable CharSequences.
                // Borrow only for a bounded search, never across Java calls.
                if program.can_borrow_input(operation) {
                    return with_matcher_input(&mut caller, &state, &input, len, |active, text| {
                        active.input = None;
                        active.search_view(&program, text, operation, index)
                    });
                }
                let text = copy_input(&mut caller, &input, len, false)?;
                let state = matcher_mut(&mut caller, &state)?;
                state.input = None;
                return Ok(state.search_view(&program, text.view(), operation, index));
            }
            // Select once. The ASCII translation cache counts each use, so
            // asking again during matching could change the selected route.
            let ascii = current.ascii_step(&program, len, operation);
            let fresh = if cached.is_none() {
                // The checked slice is borrowed only while preparing the owned
                // cache. Neither matching nor replay runs under the GC guard.
                let text = copy_input(&mut caller, &input, len, ascii.is_some())?;
                Some(Arc::new(text))
            } else {
                None
            };
            let state = matcher_mut(&mut caller, &state)?;
            let mut input = fresh
                .or_else(|| state.input.take())
                .expect("cached or fresh regex input");
            let status = state.step(&program, &mut input, operation, index, ascii);
            state.input = Some(input);
            Ok(status)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegexFastMatch.name(),
        |mut caller: Caller<'_, T>,
         pattern: Handle,
         input: GuestArray,
         groups: GuestArray,
         operation: i32|
         -> Result<i32> {
            let mode = match operation {
                abi::MATCHES => ascii::Mode::Full,
                abi::FIND => ascii::Mode::Search,
                _ => return Ok(-1),
            };
            let len = input.len(&caller)? as usize;
            if len > 1024 {
                return Ok(-1);
            }
            let program = program(&caller, &pattern)?;
            let Some(regex) = program
                .ascii
                .as_ref()
                .and_then(|key| key.get_fast(mode, len))
            else {
                return Ok(-1);
            };
            let mut latin1 = [0u8; 1024];
            if !fast_ascii(&mut caller, &input, &mut latin1[..len])? {
                return Ok(-1);
            }
            let bytes = &latin1[..len];
            let group_count = program.groups;
            if group_count == 0 {
                let hit = if operation == abi::FIND {
                    regex
                        .find(bytes)
                        .map(|m| (m.start() as i32, m.end() as i32))
                } else if regex.is_match(bytes) {
                    Some((0, len as i32))
                } else {
                    None
                };
                return if let Some((s, e)) = hit {
                    groups.copy_i32_range_from_slice(&mut caller, 0, &[s, e])?;
                    Ok(1)
                } else {
                    Ok(0)
                };
            }
            let slots = (group_count + 1) * 2;
            let mut stack_out = [0i32; 64];
            let mut vec_out = Vec::new();
            let out: &mut [i32] = if slots <= stack_out.len() {
                &mut stack_out[..slots]
            } else {
                vec_out.resize(slots, -1);
                &mut vec_out[..]
            };
            let matched = FAST_CAPTURES.with(|cell| {
                let mut slot = cell.borrow_mut();
                let ptr = Arc::as_ptr(regex);
                if slot.as_ref().is_none_or(|(old, _)| {
                    !std::ptr::eq(old.as_ptr(), ptr) || old.strong_count() == 0
                }) {
                    *slot = Some((Arc::downgrade(regex), regex.capture_locations()));
                }
                let (_, locs) = slot.as_mut().unwrap();
                if regex.captures_read_at(locs, bytes, 0).is_some() {
                    for i in 0..=group_count {
                        let (s, e) = locs.get(i).map_or((-1, -1), |(a, b)| (a as i32, b as i32));
                        out[i * 2] = s;
                        out[i * 2 + 1] = e;
                    }
                    true
                } else {
                    false
                }
            });
            if matched {
                groups.copy_i32_range_from_slice(&mut caller, 0, out)?;
                Ok(1)
            } else {
                Ok(0)
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegexControl.name(),
        |mut caller: Caller<'_, T>,
         state: Handle,
         operation: i32,
         a: i32,
         b: i32,
         length: i32|
         -> Result<i32> {
            let state = matcher_mut(&mut caller, &state)?;
            match operation {
                abi::RESET => {
                    if a != 0 {
                        state.input = None;
                    }
                    state.reset(length as usize);
                }
                abi::REGION if a < 0 || b < a || b > length => return Ok(abi::BAD_INDEX),
                abi::REGION => {
                    state.reset(length as usize);
                    state.from = a as usize;
                    state.to = b as usize;
                }
                abi::USE_PATTERN => state.groups.clear(),
                abi::SET_ANCHORING => state.anchoring = a != 0,
                abi::SET_TRANSPARENT => state.transparent = a != 0,
                abi::COMMIT_APPEND => state.append_position = state.last,
                _ => bail!("unknown regex control {operation}"),
            }
            Ok(0)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegexProperty.name(),
        |mut caller: Caller<'_, T>,
         pattern: Handle,
         state: Handle,
         operation: i32|
         -> Result<i32> {
            if matches!(operation, abi::HIT_END | abi::REQUIRE_END) {
                matcher_mut(&mut caller, &state)?.resolve_ends();
            }
            let state = matcher(&caller, &state)?;
            Ok(match operation {
                abi::APPEND_POSITION => state.append_position as i32,
                abi::REGION_START => state.from as i32,
                abi::REGION_END => state.to as i32,
                abi::ANCHORING => i32::from(state.anchoring),
                abi::TRANSPARENT => i32::from(state.transparent),
                abi::HIT_END => i32::from(state.ends.hit),
                abi::REQUIRE_END => i32::from(state.ends.required),
                abi::HAS_MATCH => i32::from(state.first >= 0),
                abi::GROUP_COUNT => program(&caller, &pattern)?.groups as i32,
                _ => bail!("unknown regex query {operation}"),
            })
        },
    )?;
    Ok(())
}

fn names_and_offsets<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::RegexOffsets.name(),
        |mut caller: Caller<'_, T>,
         pattern: Handle,
         state: Handle,
         name: Option<GuestArray>,
         operation: i32,
         group: i32|
         -> Result<(i32, i32)> {
            let name = name
                .map(|array| units(&mut caller, &array))
                .transpose()?
                .as_deref()
                .map(String::from_utf16_lossy);
            let regex = program(&caller, &pattern)?;
            Ok(matcher(&caller, &state)?.offsets(&regex, operation, group, name.as_deref()))
        },
    )?;
    linker.func_wrap(MODULE, Import::RegexNames.name(), names::<T>)?;
    Ok(())
}

fn replace_ops<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::RegexReplace.name(), replace::<T>)?;
    Ok(())
}

fn quote_op<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::RegexQuote.name(), quote::<T>)?;
    Ok(())
}

fn split_op<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::RegexSplit.name(), split::<T>)?;
    linker.func_wrap(MODULE, Import::RegexSplitOffsets.name(), split_offsets::<T>)?;
    Ok(())
}

fn compile<T>(
    mut caller: Caller<'_, T>,
    pattern: GuestArray,
    flags: i32,
    release: i32,
) -> Result<(Option<Handle>, Option<GuestArray>, i32, i32)> {
    let source = units(&mut caller, &pattern)?;
    match Program::compile(&source, flags, release) {
        Ok(program) => {
            let effective = program.flags;
            let groups = program.groups as i32;
            Ok((
                Some(ExternRef::new(&mut caller, Arc::new(program))?),
                None,
                groups,
                effective,
            ))
        }
        Err(error) => Ok((
            None,
            Some(char_array(
                &mut caller,
                &pattern,
                error.message.encode_utf16(),
            )?),
            error.index,
            0,
        )),
    }
}

fn program<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Arc<Program>> {
    crate::runtime_cli::archive::host_ref_opt::<Arc<Program>, _>(caller, &handle)?
        .cloned()
        .context("invalid regex pattern")
}

fn matcher<'a, T>(caller: &'a Caller<'_, T>, handle: &'a Handle) -> Result<&'a Matcher> {
    crate::runtime_cli::archive::host_ref::<Matcher, _>(caller, &handle, "invalid regex matcher")
}

fn matcher_mut<'a, T: 'static>(
    caller: &'a mut Caller<'_, T>,
    handle: &'a Handle,
) -> Result<&'a mut Matcher> {
    handle
        .data_mut(caller)?
        .and_then(|state| state.downcast_mut::<Matcher>())
        .context("invalid regex matcher")
}

// Detach the matcher while the checked guest slice has exclusive store
// access. The callback cannot enter Java. Restore even on a range error.
fn with_matcher_input<T: 'static, R>(
    caller: &mut Caller<'_, T>,
    state: &Handle,
    input: &GuestArray,
    len: usize,
    inspect: impl FnOnce(&mut Matcher, Text<'_>) -> R,
) -> Result<R> {
    let mut active = std::mem::replace(matcher_mut(caller, state)?, Matcher::new(0));
    let result = with_input_text(&mut *caller, input, len, |text| inspect(&mut active, text));
    *matcher_mut(caller, state)? = active;
    result
}

fn replace<T: 'static>(
    mut caller: Caller<'_, T>,
    pattern: Handle,
    state: Handle,
    input: GuestArray,
    replacement: Option<GuestArray>,
    operation: i32,
) -> Result<(Option<GuestArray>, i32)> {
    let program = program(&caller, &pattern)?;
    // Older Wasm modules request a separate array for the unchanged tail.
    if operation == abi::APPEND_TAIL {
        let start = matcher(&caller, &state)?.append_position;
        let Some(count) = (input.len(&caller)? as usize).checked_sub(start) else {
            return Ok((None, abi::BAD_INDEX));
        };
        let tail = input.with_i16_range(&mut caller, start as u32, count, <[u16]>::to_vec)?;
        return Ok((Some(char_array_from_slice(&mut caller, &input, &tail)?), 0));
    }
    // Replacement strings cross this ABI as char[]. Their type is also
    // the result type, independent of the source string's storage width.
    let output_template = replacement;
    let replacement = replacement
        .map(|array| units(&mut caller, &array))
        .transpose()?;
    let mut result = Vec::new();
    if operation == abi::APPEND_REPLACEMENT {
        // Only the unmatched span and referenced groups are copied.
        let len = input.len(&caller)? as usize;
        let status = with_matcher_input(&mut caller, &state, &input, len, |current, text| {
            append(&program, current, text, replacement.as_deref(), &mut result)
        });
        if let Err(status) = status? {
            return Ok((None, status));
        }
    } else {
        if operation == abi::REPLACE_FIRST && replacement.is_none() {
            return Ok((None, abi::NULL_REPLACEMENT));
        }
        // RegexStep caches only immutable Strings. reset(CharSequence) clears
        // that cache even when the replacement input has the same length.
        let cached = matcher(&caller, &state)?.input.clone();
        let fresh;
        let text = if let Some(input) = cached.as_deref() {
            input.view()
        } else {
            let len = input.len(&caller)? as usize;
            fresh = copy_input(&mut caller, &input, len, false)?;
            fresh.view()
        };
        let mut current = matcher_mut(&mut caller, &state)?;
        current.reset(text.len());
        if current.search_view(&program, text, abi::FIND, 0) != 1 {
            return Ok((None, 0));
        }
        let Some(replacement) = replacement.as_deref() else {
            return Ok((None, abi::NULL_REPLACEMENT));
        };
        // For a compressed cache of a wide source prefer long original
        // slices. Native i8 sources widen only the requested ranges.
        let direct = cached.is_some() && matches!(text, Text::Latin1(_));
        const DIRECT_COPY_MIN: usize = 1024;
        loop {
            let gap = current.append_position..current.first as usize;
            if direct && gap.len() >= DIRECT_COPY_MIN {
                with_input_range(&mut caller, &input, gap.start as u32, gap.len(), |part| {
                    part.append_range(0..part.len(), &mut result);
                })?;
                current = matcher_mut(&mut caller, &state)?;
            } else if !text.append_range(gap, &mut result) {
                return Ok((None, abi::BAD_INDEX));
            }
            if let Err(status) = substitute(&program, current, text, replacement, &mut result) {
                return Ok((None, status));
            }
            current.append_position = current.last;
            if operation == abi::REPLACE_FIRST
                || current.search_view(&program, text, abi::FIND, 0) != 1
            {
                break;
            }
        }
        let tail = current.append_position..text.len();
        if direct && tail.len() >= DIRECT_COPY_MIN {
            with_input_range(&mut caller, &input, tail.start as u32, tail.len(), |part| {
                part.append_range(0..part.len(), &mut result);
            })?;
        } else {
            text.append_range(tail, &mut result);
        }
    }
    let template = output_template.context("missing replacement result type")?;
    Ok((
        Some(char_array_from_slice(&mut caller, &template, &result)?),
        0,
    ))
}

fn append(
    program: &Program,
    state: &Matcher,
    text: Text<'_>,
    replacement: Option<&[u16]>,
    output: &mut Vec<u16>,
) -> std::result::Result<(), i32> {
    if state.first < 0 {
        return Err(abi::UNMATCHED);
    }
    let replacement = replacement.ok_or(abi::NULL_REPLACEMENT)?;
    if !text.append_range(state.append_position..state.first as usize, output) {
        return Err(abi::BAD_INDEX);
    }
    substitute(program, state, text, replacement, output)?;
    Ok(())
}

fn substitute(
    program: &Program,
    state: &Matcher,
    text: Text<'_>,
    replacement: &[u16],
    output: &mut Vec<u16>,
) -> std::result::Result<(), i32> {
    let mut cursor = 0;
    while let Some(&unit) = replacement.get(cursor) {
        cursor += 1;
        let group = match unit {
            92 => {
                output.push(*replacement.get(cursor).ok_or(abi::BAD_REPLACEMENT)?);
                cursor += 1;
                continue;
            }
            36 if replacement.get(cursor) == Some(&123) => {
                cursor += 1;
                let start = cursor;
                while replacement
                    .get(cursor)
                    .is_some_and(|unit| matches!(unit, 48..=57 | 65..=90 | 97..=122))
                {
                    cursor += 1;
                }
                if replacement.get(cursor) != Some(&125) || start == cursor {
                    return Err(abi::BAD_REPLACEMENT);
                }
                let name = String::from_utf16_lossy(&replacement[start..cursor]);
                cursor += 1;
                *program.names.get(&name).ok_or(abi::BAD_NAME)?
            }
            36 => {
                let mut group = replacement
                    .get(cursor)
                    .filter(|&&unit| (48..=57).contains(&unit))
                    .ok_or(abi::BAD_REPLACEMENT)
                    .map(|unit| (unit - 48) as usize)?;
                cursor += 1;
                if group > program.groups {
                    return Err(abi::BAD_INDEX);
                }
                while let Some(unit) = replacement
                    .get(cursor)
                    .filter(|&&unit| (48..=57).contains(&unit))
                {
                    let candidate = group * 10 + (unit - 48) as usize;
                    if candidate > program.groups {
                        break;
                    }
                    cursor += 1;
                    group = candidate;
                }
                group
            }
            _ => {
                output.push(unit);
                continue;
            }
        };
        let (start, end) = state.offsets(program, abi::GROUP, group as i32, None);
        if start >= 0 && !text.append_range(start as usize..end as usize, output) {
            return Err(abi::BAD_INDEX);
        }
    }
    Ok(())
}

fn quote<T: 'static>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    operation: i32,
) -> Result<GuestArray> {
    let len = input.len(&caller)? as usize;
    let result = with_input_text(&mut caller, &input, len, |text| match text {
        Text::Latin1(bytes) => quote_units(bytes, operation).map(Input::Latin1),
        Text::Utf16(units) => quote_units(units, operation).map(|v| Input::Utf16(v, None)),
    })?;
    match result {
        Some(Input::Latin1(bytes)) => {
            let ty = input.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_from_i8_slice(&mut caller, &pre, &bytes)
        }
        Some(Input::Utf16(units, _)) => char_array_from_slice(&mut caller, &input, &units),
        None => Ok(input),
    }
}

// All escapes are ASCII. A quoted string always fits the original width.
fn quote_units<U: Copy + From<u8> + Eq>(text: &[U], operation: i32) -> Option<Vec<U>> {
    let slash = U::from(b'\\');
    if operation == abi::QUOTE_REPLACEMENT {
        let escape = |&u: &U| u == U::from(b'$') || u == slash;
        let first = text.iter().position(escape)?;
        let mut output = Vec::with_capacity(text.len() + 1);
        output.extend_from_slice(&text[..first]);
        for unit in &text[first..] {
            if escape(unit) {
                output.push(slash);
            }
            output.push(*unit);
        }
        return Some(output);
    }
    let begin = [slash, U::from(b'Q')];
    let end = [slash, U::from(b'E')];
    let mut output = Vec::with_capacity(text.len() + 4);
    output.extend(begin);
    let mut start = 0;
    for (index, pair) in text.windows(2).enumerate() {
        if pair == end {
            output.extend_from_slice(&text[start..index]);
            output.extend(end);
            output.push(slash);
            output.extend(end);
            output.extend(begin);
            start = index + 2;
        }
    }
    output.extend_from_slice(&text[start..]);
    output.extend(end);
    Some(output)
}

// Keep the actual capture numbers, including unnamed groups between named ones.
fn names<T>(
    mut caller: Caller<'_, T>,
    pattern: Handle,
    chars: GuestArray,
    array: GuestArray,
    string: Rooted<StructRef>,
) -> Result<GuestArray> {
    let regex = program(&caller, &pattern)?;
    let ty = string.ty(&caller)?;
    let allocator = PayloadAllocator::new(&mut caller, ty);
    let length = regex.names.values().max().map_or(0, |last| last + 1);
    let mut results = vec![Val::AnyRef(None); length];
    for (name, index) in &regex.names {
        let units = char_array(&mut caller, &chars, name.encode_utf16())?;
        let string = PayloadAllocator::allocate(
            &mut caller,
            &allocator,
            &[Val::AnyRef(Some(units.to_anyref().into()))],
        )?;
        results[*index] = Val::AnyRef(Some(string.to_anyref().into()));
    }
    let template = array.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, template);
    ArrayRef::new_fixed(&mut caller, &array, &results)
}

// New guests copy the selected elements directly between WasmGC arrays.
// A null result preserves the original String for an unsplit input; an
// empty array denotes a split whose trailing empty results were removed.
pub(super) fn split_offsets<T: 'static>(
    mut caller: Caller<'_, T>,
    pattern: Handle,
    input: GuestArray,
    limit: i32,
    delimiters: i32,
    template: GuestArray,
) -> Result<Option<GuestArray>> {
    let regex = program(&caller, &pattern)?;
    let length = input.len(&caller)? as usize;
    let (ranges, _) = split_positions(&mut caller, &regex, &input, length, limit, delimiters != 0)?;
    if ranges == [[0, length as i32]] {
        return Ok(None);
    }
    let offsets = ranges.as_flattened();
    let ty = template.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let array = ArrayRef::new(&mut caller, &pre, &Val::I32(0), offsets.len().try_into()?)?;
    array.copy_i32_range_from_slice(&mut caller, 0, offsets)?;
    Ok(Some(array))
}

// Keep the source snapshot only for the old ABI, which constructs strings
// on the host. ASCII search needs no second copy for a narrow input.
fn split_positions<T: 'static>(
    caller: &mut Caller<'_, T>,
    regex: &Program,
    input: &GuestArray,
    length: usize,
    limit: i32,
    delimiters: bool,
) -> Result<(Vec<[i32; 2]>, Option<Input>)> {
    let mut owned = None;
    let ranges = if limit == 1 {
        split_ranges(length, std::iter::empty(), limit, delimiters)
    } else if let Some(delimiter) = regex.literal_unit() {
        with_input_text(&mut *caller, input, length, |text| match text {
            Text::Utf16(units) => {
                let matches = units
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &unit)| (unit == delimiter).then_some(i..i + 1));
                split_ranges(length, matches, limit, delimiters)
            }
            Text::Latin1(bytes) => {
                let matches = u8::try_from(delimiter)
                    .into_iter()
                    .flat_map(|ch| memchr::memchr_iter(ch, bytes))
                    .map(|i| i..i + 1);
                split_ranges(length, matches, limit, delimiters)
            }
        })?
    } else if let Some(fast) = regex
        .ascii
        .as_ref()
        .and_then(|key| key.get(ascii::Mode::Search, length))
    {
        let scan = |bytes: &[u8]| {
            split_ranges(
                length,
                fast.find_iter(bytes).map(|m| m.range()),
                limit,
                delimiters,
            )
        };
        // Keep potentially unbounded searches outside the WasmGC borrow.
        match with_input_text(&mut *caller, input, length, |text| match text {
            Text::Latin1(bytes) if regex.can_borrow_input(abi::FIND) => Ok(scan(bytes)),
            Text::Latin1(bytes) => Err(bytes.to_vec()),
            Text::Utf16(units) => {
                Err(ascii::latin1(units).unwrap_or_else(|| ascii::project(units)))
            }
        })? {
            Ok(ranges) => ranges,
            Err(bytes) => scan(&bytes),
        }
    } else {
        let scan = |text: Text<'_>| {
            let mut matcher = Matcher::new(length);
            let matches = std::iter::from_fn(|| {
                (matcher.search_view(regex, text, abi::FIND, 0) == 1)
                    .then(|| matcher.first as usize..matcher.last)
            });
            // A zero-width separator must not split a supplementary character.
            let matches = matches.filter(|m| {
                let Text::Utf16(units) = text else {
                    return true;
                };
                !m.is_empty()
                    || m.start == 0
                    || m.start == length
                    || !(0xd800..=0xdbff).contains(&units[m.start - 1])
                    || !(0xdc00..=0xdfff).contains(&units[m.start])
            });
            split_ranges(length, matches, limit, delimiters)
        };
        if regex.can_borrow_input(abi::FIND) {
            with_input_text(&mut *caller, input, length, scan)?
        } else {
            let snapshot = copy_input(&mut *caller, input, length, false)?;
            let ranges = scan(snapshot.view());
            owned = Some(snapshot);
            ranges
        }
    };
    Ok((ranges, owned))
}

fn split<T: 'static>(
    mut caller: Caller<'_, T>,
    pattern: Handle,
    input: GuestArray,
    limit: i32,
    delimiters: i32,
    array: GuestArray,
    string: Rooted<StructRef>,
) -> Result<GuestArray> {
    let regex = program(&caller, &pattern)?;
    let length = input.len(&caller)? as usize;
    let (ranges, owned) =
        split_positions(&mut caller, &regex, &input, length, limit, delimiters != 0)?;
    // Mutable CharSequences supply a default String with
    // no backing array. Only reuse a String backed by this exact input.
    let mut results = Vec::with_capacity(ranges.len());
    if ranges.len() == 1
        && ranges[0] == [0, length as i32]
        && let Val::AnyRef(Some(backing)) = string.payload_field(&mut caller, 0)?
        && crate::runtime_cli::archive::object::ref_eq(
            &caller,
            &backing,
            &input.to_anyref().into(),
        )?
    {
        results.push(Val::AnyRef(Some(string.to_anyref().into())));
    } else if !ranges.is_empty() {
        let text = match owned {
            Some(text) => text,
            None => copy_input(&mut caller, &input, length, false)?,
        };
        let string_type = string.ty(&caller)?;
        let allocator = PayloadAllocator::new(&mut caller, string_type);
        let chars = input.ty(&caller)?;
        let chars = ArrayRefPre::new(&mut caller, chars);
        for [first, last] in ranges {
            let range = first as usize..last as usize;
            let units = match text.view() {
                Text::Latin1(bytes) => {
                    ArrayRef::new_from_i8_slice(&mut caller, &chars, &bytes[range])?
                }
                Text::Utf16(units) => {
                    ArrayRef::new_from_i16_slice(&mut caller, &chars, &units[range])?
                }
            };
            let string = PayloadAllocator::allocate(
                &mut caller,
                &allocator,
                &[Val::AnyRef(Some(units.to_anyref().into()))],
            )?;
            results.push(Val::AnyRef(Some(string.to_anyref().into())));
        }
    }
    let template = array.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, template);
    ArrayRef::new_fixed(&mut caller, &array, &results)
}

fn split_ranges(
    length: usize,
    mut matches: impl Iterator<Item = Range<usize>>,
    limit: i32,
    delimiters: bool,
) -> Vec<[i32; 2]> {
    let mut ranges = Vec::new();
    let mut cursor = 0;
    let mut elements = 0;
    while limit <= 0 || elements < limit - 1 {
        let Some(found) = matches.next() else {
            break;
        };
        if found.start == 0 && found.is_empty() && cursor == 0 {
            continue;
        }
        ranges.push([cursor as i32, found.start as i32]);
        cursor = found.end;
        if delimiters {
            ranges.push([found.start as i32, found.end as i32]);
        }
        elements += 1;
    }
    ranges.push([cursor as i32, length as i32]);
    if limit == 0 && elements > 0 {
        while ranges.last().is_some_and(|[a, b]| a == b) {
            ranges.pop();
        }
    }
    ranges
}
