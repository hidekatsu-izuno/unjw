//! Bounds are stored in the backing tree's order and shared by reversed views.

use crate::wasm::bytecode::concat;

use super::{node::Search, *};

const LOW: u32 = 0;
const HIGH: u32 = 1;
const FLAGS: u32 = 2;
const CACHED_SIZE: u32 = 3;
const CACHED_VERSION: u32 = 4;

pub(in crate::wasm::bytecode::collections) const FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Kind {
    Both,
    Head,
    Tail,
}

#[derive(Clone, Copy)]
struct Endpoint {
    key: u32,
    inclusive: Option<u32>,
    from: bool,
}

impl Endpoint {
    fn flag(self) -> W<'static> {
        self.inclusive
            .map(W::LocalGet)
            .unwrap_or(W::I32Const(i32::from(self.from)))
    }
}

impl Kind {
    pub(in crate::wasm::bytecode::collections) fn create<R: Read + Seek>(
        self,
        layout: Layout,
        explicit: bool,
        unbounded_owner: Option<u32>,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Vec<ValType> {
        let end = if explicit { 3 } else { 2 };
        let from = Endpoint {
            key: 1,
            inclusive: explicit.then_some(2),
            from: true,
        };
        let to = Endpoint {
            key: if matches!(self, Self::Both) { end } else { 1 },
            inclusive: explicit.then_some(if matches!(self, Self::Both) { 4 } else { 2 }),
            from: false,
        };
        let next = if matches!(self, Self::Both) {
            to.inclusive.unwrap_or(to.key) + 1
        } else {
            from.inclusive.unwrap_or(from.key) + 1
        };
        let old = next;
        let low = next + 1;
        let high = next + 2;
        let flags = next + 3;

        if unbounded_owner.is_some() {
            self.apply_endpoints(from, to, false, low, high, flags, code);
        } else {
            // An exclusive endpoint can equal an excluded boundary of its parent.
            for endpoint in [!matches!(self, Self::Head), !matches!(self, Self::Tail)]
                .into_iter()
                .zip([from, to])
                .filter_map(|(present, endpoint)| present.then_some(endpoint))
            {
                miss(layout, endpoint.key, endpoint.flag(), linker, code);
                reject(
                    if endpoint.from {
                        "fromKey out of range"
                    } else {
                        "toKey out of range"
                    },
                    linker,
                    code,
                );
            }

            code.extend(get(layout.set, BOUNDS, 0));
            code.extend([
                W::LocalTee(old),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            for (field, local) in [(LOW, low), (HIGH, high), (FLAGS, flags)] {
                code.extend(get(layout.bounds, field, old));
                code.push(W::LocalSet(local));
            }
            code.push(W::End);

            code.extend(get(layout.set, DESCENDING, 0));
            code.push(W::If(BlockType::Empty));
            self.apply_endpoints(from, to, true, low, high, flags, code);
            code.push(W::Else);
            self.apply_endpoints(from, to, false, low, high, flags, code);
            code.push(W::End);
        }
        validate(layout, unbounded_owner, low, high, flags, linker, code);
        if !layout.map {
            code.extend(get(layout.set, STATE, 0));
            code.extend(get(layout.set, DESCENDING, 0));
            code.extend(get(layout.set, ORDER, 0));
        }
        code.extend([
            W::LocalGet(low),
            W::LocalGet(high),
            W::LocalGet(flags),
            W::I32Const(-1),
            W::I32Const(0),
            W::StructNew(layout.bounds),
        ]);
        if layout.map {
            code.push(W::LocalSet(old));
            map_sub_range(layout, unbounded_owner, old, linker, code);
        } else {
            code.extend([
                W::I32Const(0),
                W::StructNew(linker.builtin_instance(Builtin::Collections(TreeSet))),
            ]);
        }
        vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]
    }

    fn apply_endpoints(
        self,
        from: Endpoint,
        to: Endpoint,
        descending: bool,
        low: u32,
        high: u32,
        flags: u32,
        code: &mut Vec<W<'static>>,
    ) {
        if !matches!(self, Self::Head) {
            apply_endpoint(
                from,
                descending,
                if descending { high } else { low },
                flags,
                code,
            );
        }
        if !matches!(self, Self::Tail) {
            apply_endpoint(
                to,
                !descending,
                if descending { low } else { high },
                flags,
                code,
            );
        }
    }
}

fn map_sub_range<R: Read + Seek>(
    layout: Layout,
    unbounded_owner: Option<u32>,
    bounds: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if let Some(owner) = unbounded_owner {
        code.extend(get(owner, STATE, 0));
        code.push(W::I32Const(0));
        code.extend(get(owner, STATE, 0));
        code.extend([
            cast(layout.state),
            W::StructGet {
                struct_type_index: layout.state,
                field_index: ORDERING,
            },
            W::LocalGet(bounds),
        ]);
        new_map_view(false, None, linker, code);
    } else {
        code.extend(get(layout.set, DESCENDING, 0));
        code.push(W::If(BlockType::Result(PAYLOAD)));
        for (descending, end) in [(true, W::Else), (false, W::End)] {
            code.extend(get(layout.set, STATE, 0));
            code.push(W::I32Const(i32::from(descending)));
            code.extend(get(layout.set, ORDER, 0));
            code.push(W::LocalGet(bounds));
            new_map_view(descending, Some(layout.set), linker, code);
            code.push(end);
        }
    }
}

pub(in crate::wasm::bytecode::collections) fn new_map_view<R: Read + Seek>(
    descending: bool,
    parent_range: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = if descending {
        TreeMapDescendingRange
    } else {
        TreeMapAscendingRange
    };
    code.push(W::I32Const(0));
    code.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 4));
    if let Some(parent) = parent_range {
        code.extend(get(parent, super::super::trees_wire::RANGE_ROOT, 0));
    } else {
        code.push(W::LocalGet(0));
    }
    code.push(W::StructNew(
        linker.builtin_instance(Builtin::Collections(class)),
    ));
}

fn present(high: bool) -> i32 {
    if high { 4 } else { 1 }
}

fn closed(high: bool) -> i32 {
    present(high) << 1
}

fn apply_endpoint(
    endpoint: Endpoint,
    high: bool,
    bound: u32,
    flags: u32,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(endpoint.key),
        W::LocalSet(bound),
        W::LocalGet(flags),
        W::I32Const(!(present(high) | closed(high))),
        W::I32And,
        W::I32Const(present(high)),
        W::I32Or,
        endpoint.flag(),
        W::I32Const(if high { 3 } else { 1 }),
        W::I32Shl,
        W::I32Or,
        W::LocalSet(flags),
    ]);
}

fn validate<R: Read + Seek>(
    layout: Layout,
    unbounded_owner: Option<u32>,
    low: u32,
    high: u32,
    flags: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let compare = layout.helper(Helper::Compare, linker);
    let load_order = |code: &mut Vec<W<'static>>| {
        code.extend(get(unbounded_owner.unwrap_or(layout.set), STATE, 0));
        code.extend([
            cast(layout.state),
            W::StructGet {
                struct_type_index: layout.state,
                field_index: ORDERING,
            },
        ]);
    };
    let mask = present(false) | present(true);
    code.extend([
        W::LocalGet(flags),
        W::I32Const(mask),
        W::I32And,
        W::I32Const(mask),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    load_order(code);
    code.extend([
        W::LocalGet(low),
        W::LocalGet(high),
        W::Call(compare),
        W::I32Const(0),
        W::I32GtS,
    ]);
    reject("fromKey > toKey", linker, code);
    code.push(W::Else);
    for (is_high, endpoint) in [(false, low), (true, high)] {
        code.extend([
            W::LocalGet(flags),
            W::I32Const(present(is_high)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        load_order(code);
        code.extend([
            W::LocalGet(endpoint),
            W::LocalGet(endpoint),
            W::Call(compare),
            W::Drop,
            W::End,
        ]);
    }
    code.push(W::End);
}

pub(in crate::wasm::bytecode::collections) fn miss<R: Read + Seek>(
    layout: Layout,
    key: u32,
    respect_exclusive_parent: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(0),
        W::LocalGet(key),
        respect_exclusive_parent,
        W::Call(layout.helper(Helper::RangeMiss, linker)),
    ]);
}

pub(in crate::wasm::bytecode::collections) fn reject<R: Read + Seek>(
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.exception(Builtin::IllegalArgumentException);
    code.push(W::If(BlockType::Empty));
    exceptions::throw_new_with_message(class, W::Call(concat::word(message, linker)), code);
    code.push(W::End);
}

pub(super) fn miss_body<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(layout.helper(Helper::Outside(false), linker)),
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(layout.helper(Helper::Outside(true), linker)),
        W::End,
    ]);
    Vec::new()
}

pub(super) fn outside<R: Read + Seek>(
    layout: Layout,
    high: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const RANGE: u32 = 3;
    const FLAGS_LOCAL: u32 = 4;
    const ORDER: u32 = 5;
    const STATE_LOCAL: u32 = 6;
    const EXPECTED: u32 = 7;
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([
        W::LocalTee(RANGE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.extend(get(layout.bounds, FLAGS, RANGE));
    code.extend([
        W::LocalTee(FLAGS_LOCAL),
        W::I32Const(present(high)),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.extend(get(layout.set, STATE, 0));
    code.push(W::LocalSet(STATE_LOCAL));
    code.extend(get(layout.state, VERSION, STATE_LOCAL));
    code.push(W::LocalSet(EXPECTED));
    code.extend(get(layout.state, ORDERING, STATE_LOCAL));
    code.push(W::LocalGet(1));
    code.extend(get(layout.bounds, if high { HIGH } else { LOW }, RANGE));
    code.extend([
        W::Call(layout.helper(Helper::Compare, linker)),
        W::LocalSet(ORDER),
    ]);
    node::check_version(layout, STATE_LOCAL, EXPECTED, linker, code);
    code.extend([
        W::LocalGet(ORDER),
        W::I32Const(0),
        if high { W::I32GtS } else { W::I32LtS },
        W::LocalGet(ORDER),
        W::I32Eqz,
        W::LocalGet(2),
        W::I32And,
        W::LocalGet(FLAGS_LOCAL),
        W::I32Const(closed(high)),
        W::I32And,
        W::I32Eqz,
        W::I32And,
        W::I32Or,
    ]);
    vec![PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, ValType::I32]
}

pub(super) fn extreme<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const RANGE: u32 = 2;
    const NODE: u32 = 3;
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([W::LocalTee(RANGE), W::RefIsNull, W::If(BlockType::Empty)]);
    layout.owner_state_field(ROOT, code);
    code.extend([
        W::LocalGet(1),
        W::Call(layout.helper(Helper::Extreme, linker)),
        W::Return,
        W::End,
    ]);
    code.extend([W::LocalGet(1), W::If(BlockType::Result(PAYLOAD))]);
    candidate(layout, true, false, RANGE, linker, code);
    filter(layout, false, NODE, linker, code);
    code.push(W::Else);
    candidate(layout, false, false, RANGE, linker, code);
    filter(layout, true, NODE, linker, code);
    code.push(W::End);
    vec![PAYLOAD, PAYLOAD]
}

pub(super) fn find<R: Read + Seek>(
    layout: Layout,
    search: Search,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const NODE: u32 = 2;
    if search == Search::Exact {
        miss(layout, 1, W::I32Const(1), linker, code);
        code.extend([
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        code.extend(get(layout.set, STATE, 0));
        code.extend([
            W::LocalGet(1),
            W::Call(layout.helper(Helper::Find(search), linker)),
        ]);
        return vec![];
    }
    let toward_high = matches!(search, Search::Higher | Search::Ceiling);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(1),
        W::Call(layout.helper(Helper::Outside(!toward_high), linker)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::I32Const(i32::from(!toward_high)),
        W::Call(layout.helper(Helper::ViewExtreme, linker)),
        W::Return,
        W::End,
    ]);
    code.extend(get(layout.set, STATE, 0));
    code.extend([
        W::LocalGet(1),
        W::Call(layout.helper(Helper::Find(search), linker)),
    ]);
    filter(layout, toward_high, NODE, linker, code);
    vec![PAYLOAD]
}

fn filter<R: Read + Seek>(
    layout: Layout,
    high: bool,
    candidate: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalTee(candidate),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(0),
    ]);
    code.extend(get(layout.node, KEY, candidate));
    code.extend([
        W::I32Const(1),
        W::Call(layout.helper(Helper::Outside(high), linker)),
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(candidate),
        W::End,
        W::End,
    ]);
}

pub(super) fn fence<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const RANGE: u32 = 2;
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([
        W::LocalTee(RANGE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    code.extend([W::LocalGet(1), W::If(BlockType::Result(PAYLOAD))]);
    candidate(layout, false, true, RANGE, linker, code);
    code.push(W::Else);
    candidate(layout, true, true, RANGE, linker, code);
    code.push(W::End);
    vec![PAYLOAD]
}

fn candidate<R: Read + Seek>(
    layout: Layout,
    high: bool,
    fence: bool,
    bounds: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (inclusive, exclusive) = match (high, fence) {
        (true, false) => (Search::Floor, Search::Lower),
        (false, false) => (Search::Ceiling, Search::Higher),
        (true, true) => (Search::Higher, Search::Ceiling),
        (false, true) => (Search::Lower, Search::Floor),
    };
    code.extend(get(layout.bounds, FLAGS, bounds));
    code.extend([
        W::I32Const(present(high)),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    code.extend(get(layout.bounds, FLAGS, bounds));
    code.extend([
        W::I32Const(closed(high)),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    for search in [inclusive, exclusive] {
        code.extend(get(layout.set, STATE, 0));
        code.extend(get(layout.bounds, if high { HIGH } else { LOW }, bounds));
        code.push(W::Call(layout.helper(Helper::Find(search), linker)));
        code.push(if search == inclusive { W::Else } else { W::End });
    }
    code.push(W::Else);
    if fence {
        code.push(W::RefNull(NULL_REF));
    } else {
        layout.owner_state_field(ROOT, code);
        code.extend([
            W::I32Const(i32::from(high)),
            W::Call(layout.helper(Helper::Extreme, linker)),
        ]);
    }
    code.push(W::End);
}

pub(super) fn size<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const RANGE: u32 = 1;
    const ENTRY: u32 = 2;
    const FENCE_NODE: u32 = 3;
    const VERSION_LOCAL: u32 = 4;
    const COUNT: u32 = 5;
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([W::LocalTee(RANGE), W::RefIsNull, W::If(BlockType::Empty)]);
    layout.owner_state_field(SIZE, code);
    code.extend([W::Return, W::End]);
    layout.owner_state_field(VERSION, code);
    code.push(W::LocalTee(VERSION_LOCAL));
    code.extend(get(layout.bounds, CACHED_VERSION, RANGE));
    code.push(W::I32Eq);
    code.extend(get(layout.bounds, CACHED_SIZE, RANGE));
    code.extend([
        W::LocalTee(COUNT),
        W::I32Const(0),
        W::I32GeS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(COUNT),
        W::Return,
        W::End,
    ]);
    code.extend([W::I32Const(0), W::LocalSet(COUNT)]);
    ascending_range(layout, ENTRY, FENCE_NODE, linker, code);
    open_scan(ENTRY, FENCE_NODE, code);
    code.extend([
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(COUNT),
        W::LocalGet(ENTRY),
        W::Call(layout.helper(Helper::Step(false), linker)),
        W::LocalSet(ENTRY),
        W::Br(0),
        W::End,
        W::End,
    ]);
    write(
        layout.bounds,
        CACHED_VERSION,
        RANGE,
        W::LocalGet(VERSION_LOCAL),
        code,
    );
    write(layout.bounds, CACHED_SIZE, RANGE, W::LocalGet(COUNT), code);
    code.push(W::LocalGet(COUNT));
    vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]
}

pub(in crate::wasm::bytecode::collections) fn clear<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const STATE_LOCAL: u32 = 1;
    const ENTRY: u32 = 2;
    const FENCE_NODE: u32 = 3;
    const NEXT_ENTRY: u32 = 4;
    code.extend(get(layout.set, STATE, 0));
    code.push(W::LocalSet(STATE_LOCAL));
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    write(layout.state, ROOT, STATE_LOCAL, W::RefNull(NULL_REF), code);
    write(layout.state, SIZE, STATE_LOCAL, W::I32Const(0), code);
    bump(layout.state, VERSION, STATE_LOCAL, 1, code);
    code.push(W::Else);
    ascending_range(layout, ENTRY, FENCE_NODE, linker, code);
    open_scan(ENTRY, FENCE_NODE, code);
    code.extend([
        W::LocalGet(ENTRY),
        W::Call(layout.helper(Helper::Step(false), linker)),
        W::LocalSet(NEXT_ENTRY),
        W::LocalGet(STATE_LOCAL),
        W::LocalGet(ENTRY),
        W::Call(layout.helper(Helper::Erase, linker)),
        W::LocalGet(NEXT_ENTRY),
        W::LocalSet(ENTRY),
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    vec![PAYLOAD; 4]
}

fn ascending_range<R: Read + Seek>(
    layout: Layout,
    entry: u32,
    fence: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(layout.helper(Helper::ViewExtreme, linker)),
        W::LocalSet(entry),
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(layout.helper(Helper::Fence, linker)),
        W::LocalSet(fence),
    ]);
}

pub(in crate::wasm::bytecode::collections) fn open_scan(
    entry: u32,
    fence: u32,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(entry),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(entry),
        W::LocalGet(fence),
        W::RefEq,
        W::BrIf(1),
    ]);
}
