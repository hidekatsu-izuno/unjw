//! Reversed ordered-map views share their tree state and range bounds.

use super::*;
use tree_set::{BOUNDS, DESCENDING};

pub(super) const MAP_CACHE: u32 = 4;
pub(super) const RANGE_CACHE: u32 = 8;
pub(super) const NAVIGABLE: &str = "()Ljava/util/NavigableMap;";
const REVERSE_ORDER: &str = "(Ljava/util/Comparator;)Ljava/util/Comparator;";

pub(super) fn map<R: Read + Seek>(
    layout: Layout,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CACHED: u32 = 1;
    let bounded = class == layout.range;
    let slot = if bounded { RANGE_CACHE } else { MAP_CACHE };
    let reverse = linker.call(
        class,
        &MethodRef {
            class: Collections.name().into(),
            name: "reverseOrder".into(),
            descriptor: REVERSE_ORDER.into(),
        },
        false,
    )?;
    code.extend(get(class, slot, 0));
    code.extend([W::LocalTee(CACHED), W::RefIsNull, W::If(BlockType::Empty)]);

    if bounded {
        code.extend(get(class, DESCENDING, 0));
        code.push(W::If(BlockType::Result(PAYLOAD)));
        reversed_view(layout, class, false, reverse, linker, code);
        code.push(W::Else);
    }
    reversed_view(layout, class, true, reverse, linker, code);
    if bounded {
        code.push(W::End);
    }
    code.push(W::LocalSet(CACHED));
    write(class, slot, 0, W::LocalGet(CACHED), code);
    code.extend([W::End, W::LocalGet(CACHED)]);
    Ok(vec![PAYLOAD])
}

fn reversed_view<R: Read + Seek>(
    layout: Layout,
    class: u32,
    descending: bool,
    reverse: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    layout.owner_state(class, 0, code);
    code.push(W::I32Const(i32::from(descending)));
    layout.owner_state(class, 0, code);
    layout.state_field(ORDERING, code);
    if descending {
        code.push(W::Call(reverse));
    }
    if class == layout.range {
        code.extend(get(class, BOUNDS, 0));
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    range::new_map_view(descending, (class == layout.range).then_some(class), linker, code);
}

// Relative to the underlying tree's order, including inverted range views.
pub(super) fn direction(
    layout: Layout,
    range: Option<u32>,
    reverse: bool,
    code: &mut Vec<W<'static>>,
) {
    if let Some(owner) = range {
        code.extend([
            W::LocalGet(owner),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(i32::from(reverse)),
            W::Else,
        ]);
        code.extend(get(layout.range, DESCENDING, owner));
        code.extend([W::I32Const(i32::from(reverse)), W::I32Xor, W::End]);
    } else {
        code.push(W::I32Const(i32::from(reverse)));
    }
}

pub(super) fn step<R: Read + Seek>(node: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::If(BlockType::Result(PAYLOAD)));
    for (reverse, branch) in [(true, W::Else), (false, W::End)] {
        code.extend([
            W::LocalGet(node),
            W::Call(linker.tree_map_helper(Helper::Step(reverse))),
            branch,
        ]);
    }
}

pub(super) fn key_range<R: Read + Seek>(
    class: u32,
    kind: range::Kind,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(get(class, OWNER, 0));
    let (name, descriptor) = match kind {
        range::Kind::Both => {
            code.extend(if explicit {
                [
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::LocalGet(4),
                ]
            } else {
                [
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::LocalGet(2),
                    W::I32Const(0),
                ]
            });
            ("subMap", NAV_RANGE)
        }
        range::Kind::Head | range::Kind::Tail => {
            let tail = matches!(kind, range::Kind::Tail);
            code.extend([
                W::LocalGet(1),
                if explicit {
                    W::LocalGet(2)
                } else {
                    W::I32Const(i32::from(tail))
                },
            ]);
            (if tail { "tailMap" } else { "headMap" }, NAV_BOUND)
        }
    };
    code.extend([
        W::Call(map::virtual_method(
            class,
            NavigableMap,
            name,
            descriptor,
            linker,
        )?),
        W::Call(map::virtual_method(
            class,
            NavigableMap,
            "navigableKeySet",
            NAV_SET,
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn find<R: Read + Seek>(
    layout: Layout,
    owner: u32,
    search: Search,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let directed = search != Search::Exact;
    if directed {
        code.extend(get(layout.range, DESCENDING, owner));
        code.extend([
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(owner),
            W::LocalGet(1),
            W::Call(linker.tree_map_helper(Helper::ViewFind(search.reversed()))),
            W::Else,
        ]);
    }
    code.extend([
        W::LocalGet(owner),
        W::LocalGet(1),
        W::Call(linker.tree_map_helper(Helper::ViewFind(search))),
    ]);
    if directed {
        code.push(W::End);
    }
}
