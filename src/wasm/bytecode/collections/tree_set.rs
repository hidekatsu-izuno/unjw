//! Navigable sets with shared, AVL-balanced WasmGC node storage.

mod balance;
mod cursor;
mod node;
pub(super) mod range;
mod spliterator;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{
    Body,
    documents::{nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
    sam::COMPARATOR as COMPARATOR_SAM,
};

use super::{
    Class,
    Class::*,
    HAS_NEXT, ITERATOR, NEXT,
    list::{cast, get, set},
    sorted_set::COMPARATOR,
};

pub(super) const STATE: u32 = 0;
pub(super) const DESCENDING: u32 = 1;
pub(super) const ORDER: u32 = 2;
pub(super) const BOUNDS: u32 = 3;
pub(super) const WHOLE_TREE: u32 = 4;

pub(super) const ROOT: u32 = 0;
pub(super) const SIZE: u32 = 1;
pub(super) const VERSION: u32 = 2;
pub(super) const ORDERING: u32 = 3;

pub(super) const KEY: u32 = 0;
const LEFT: u32 = 1;
const RIGHT: u32 = 2;
const PARENT: u32 = 3;
const HEIGHT: u32 = 4;

const INSERT: &str = "(Ljava/lang/Object;)Z";
const QUERY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const COMPARE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)I";
const COLLECTION: &str = "(Ljava/util/Collection;)Z";
const SORTED_BOUND: &str = "(Ljava/lang/Object;)Ljava/util/SortedSet;";
const SORTED_RANGE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;";
const NAV_BOUND: &str = "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;";
const NAV_RANGE: &str = "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32];
pub(super) const STATE_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD];
pub(super) const NODE_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];
pub(super) use cursor::FIELDS as ITERATOR_FIELDS;
pub(super) use cursor::RANGE_FIELDS as RANGE_ITERATOR_FIELDS;
pub(in crate::wasm::bytecode) use node::Helper;
pub(super) use node::{Search, append, check_version, locate};
pub(super) use range::FIELDS as BOUNDS_FIELDS;
pub(super) use spliterator::FIELDS as SPLITERATOR_FIELDS;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Initialize {
        comparator: bool,
        copy: bool,
        sorted: bool,
    },
    Size(bool),
    Clear,
    Comparator,
    RejectEndpoint,
    Add,
    AddAll,
    Membership(bool),
    End {
        last: bool,
        poll: bool,
    },
    Navigate(node::Search),
    Range(range::Kind, bool),
    Reverse,
    Clone,
    Cursor(cursor::Method),
    Spliterator(spliterator::Method),
}

impl Method {
    pub(super) fn lookup(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor).or_else(|| {
            spliterator::Method::operation(class, name, descriptor).map(Self::Spliterator)
        })
    }

    pub(super) fn signatures(
        class: Class,
    ) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(spliterator::Method::operation_signatures(class))
    }

    runtime_methods! {
        [fn] class, name, descriptor => Self;
        (TreeSet, "<init>", "()V" | "(Ljava/util/Comparator;)V" | "(Ljava/util/Collection;)V" | "(Ljava/util/SortedSet;)V") => Self::Initialize {
            comparator: descriptor == "(Ljava/util/Comparator;)V",
            copy: matches!(descriptor, "(Ljava/util/Collection;)V" | "(Ljava/util/SortedSet;)V"),
            sorted: descriptor == "(Ljava/util/SortedSet;)V",
        },
        (TreeSet, "size", "()I") => Self::Size(false),
        (TreeSet, "isEmpty", "()Z") => Self::Size(true),
        (TreeSet, "clear", "()V") => Self::Clear,
        (TreeSet, "comparator", COMPARATOR) => Self::Comparator,
        (TreeSet | ConcurrentSkipListSet, "addFirst" | "addLast", "(Ljava/lang/Object;)V") => Self::RejectEndpoint,
        (TreeSet, "add", INSERT) => Self::Add,
        (TreeSet, "addAll", COLLECTION) => Self::AddAll,
        (TreeSet, "contains" | "remove", INSERT) => Self::Membership(name == "remove"),
        (TreeSet, "first" | "last" | "pollFirst" | "pollLast", NEXT) => Self::End {
            last: matches!(name, "last" | "pollLast"),
            poll: matches!(name, "pollFirst" | "pollLast"),
        },
        (TreeSet, "lower", QUERY) => Self::Navigate(node::Search::Lower),
        (TreeSet, "floor", QUERY) => Self::Navigate(node::Search::Floor),
        (TreeSet, "ceiling", QUERY) => Self::Navigate(node::Search::Ceiling),
        (TreeSet, "higher", QUERY) => Self::Navigate(node::Search::Higher),
        (TreeSet, "subSet", SORTED_RANGE | NAV_RANGE) => Self::Range(range::Kind::Both, descriptor == NAV_RANGE),
        (TreeSet, "headSet", SORTED_BOUND | NAV_BOUND) => Self::Range(range::Kind::Head, descriptor == NAV_BOUND),
        (TreeSet, "tailSet", SORTED_BOUND | NAV_BOUND) => Self::Range(range::Kind::Tail, descriptor == NAV_BOUND),
        (TreeSet, "descendingSet", "()Ljava/util/NavigableSet;") => Self::Reverse,
        (TreeSet, "clone", NEXT) => Self::Clone,
        (TreeSet, "iterator" | "descendingIterator", ITERATOR) => Self::Cursor(cursor::Method::Create(name == "descendingIterator")),
        (TreeSetIterator | TreeSetDescendingIterator | TreeSetRangeIterator | TreeSetDescendingRangeIterator, "hasNext", HAS_NEXT) => Self::Cursor(cursor::Method::HasNext),
        (TreeSetIterator | TreeSetDescendingIterator | TreeSetRangeIterator | TreeSetDescendingRangeIterator, "next", NEXT) => Self::Cursor(cursor::Method::Next(matches!(class, TreeSetDescendingIterator | TreeSetDescendingRangeIterator))),
        (TreeSetIterator | TreeSetDescendingIterator | TreeSetRangeIterator | TreeSetDescendingRangeIterator, "remove", "()V") => Self::Cursor(cursor::Method::Remove),
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let layout = Layout::new(linker);
        let locals = match self {
            Self::RejectEndpoint => {
                throw(Builtin::UnsupportedOperationException, linker, &mut code);
                Vec::new()
            }
            Self::Initialize {
                comparator,
                copy,
                sorted,
            } => initialize(layout, comparator, copy, sorted, linker, &mut code)?,
            Self::Size(is_empty) => {
                if is_empty {
                    code.extend(get(layout.set, BOUNDS, 0));
                    code.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
                    layout.owner_state_field(SIZE, &mut code);
                    code.extend([W::I32Eqz, W::Else]);
                    layout.push_extreme(false, linker, &mut code);
                    code.extend([W::RefIsNull, W::End]);
                } else {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(linker.tree_set_helper(Helper::ViewSize)),
                    ]);
                }
                Vec::new()
            }
            Self::Clear => range::clear(layout, linker, &mut code),
            Self::Comparator => {
                code.extend(get(layout.set, ORDER, 0));
                Vec::new()
            }
            Self::Add => {
                range::miss(layout, 1, W::I32Const(1), linker, &mut code);
                range::reject("key out of range", linker, &mut code);
                code.extend(get(layout.set, STATE, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(linker.tree_set_helper(Helper::Insert)),
                ]);
                Vec::new()
            }
            Self::AddAll => add_all(layout, linker, &mut code)?,
            Self::Membership(remove) => membership(layout, remove, linker, &mut code),
            Self::End { last, poll } => end(layout, last, poll, linker, &mut code),
            Self::Navigate(search) => navigate(layout, search, linker, &mut code),
            Self::Range(kind, explicit) => kind.create(layout, explicit, None, linker, &mut code),
            Self::Reverse => reverse(layout, linker, &mut code)?,
            Self::Clone => clone_set(layout, linker, &mut code)?,
            Self::Cursor(method) => method.emit(layout, class, linker, &mut code),
            Self::Spliterator(method) => method.emit(layout, class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    set: u32,
    state: u32,
    node: u32,
    bounds: u32,
    map: bool,
}

impl Layout {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self::for_nodes(false, linker)
    }

    pub(super) fn for_nodes<R: Read + Seek>(map: bool, linker: &mut Linker<R>) -> Self {
        let mut class = |kind| linker.classes.load_builtin(Builtin::Collections(kind));
        Self {
            set: class(if map { TreeMapRange } else { TreeSet }),
            state: class(TreeSetState),
            node: class(if map { TreeMapEntry } else { TreeSetNode }),
            bounds: class(TreeSetBounds),
            map,
        }
    }

    fn helper<R: Read + Seek>(self, helper: Helper, linker: &mut Linker<R>) -> u32 {
        if self.map {
            linker.tree_map_helper(helper)
        } else {
            linker.tree_set_helper(helper)
        }
    }

    fn owner_state_field(self, index: u32, code: &mut Vec<W<'static>>) {
        code.extend(get(self.set, STATE, 0));
        code.extend([
            cast(self.state),
            W::StructGet {
                struct_type_index: self.state,
                field_index: index,
            },
        ]);
    }

    fn push_extreme<R: Read + Seek>(
        self,
        last: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.push(W::LocalGet(0));
        code.extend(get(self.set, DESCENDING, 0));
        code.extend([
            W::I32Const(i32::from(last)),
            W::I32Xor,
            W::Call(linker.tree_set_helper(Helper::ViewExtreme)),
        ]);
    }
}

fn initialize<R: Read + Seek>(
    layout: Layout,
    comparator: bool,
    copy: bool,
    sorted: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let order = if copy || comparator { 2 } else { 1 };
    if sorted {
        code.extend([
            W::LocalGet(1),
            W::Call(invoke(SortedSet, "comparator", COMPARATOR, linker)?),
            W::LocalSet(order),
        ]);
    } else if comparator {
        code.extend([W::LocalGet(1), W::LocalSet(order)]);
    }
    new_state(layout, 0, order, code);
    if copy {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(invoke(TreeSet, "addAll", COLLECTION, linker)?),
            W::Drop,
        ]);
    }
    Ok(vec![PAYLOAD])
}

pub(super) fn new_state(layout: Layout, owner: u32, order: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(owner),
        cast(layout.set),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(order),
        W::StructNew(layout.state),
        set(layout.set, STATE),
    ]);
    write(layout.set, DESCENDING, owner, W::I32Const(0), code);
    write(layout.set, ORDER, owner, W::LocalGet(order), code);
    write(layout.set, BOUNDS, owner, W::RefNull(NULL_REF), code);
    write(layout.set, WHOLE_TREE, owner, W::I32Const(1), code);
}

fn add_all<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 2;
    const STATE_LOCAL: u32 = 3;
    const COMPARATOR_LOCAL: u32 = 4;
    const EXPECTED: u32 = 5;
    const BUILT: u32 = 6;
    let size = invoke(Collection, "size", "()I", linker)?;
    let iterator = invoke(Collection, "iterator", ITERATOR, linker)?;
    nonnull(1, linker, code);
    code.extend(get(layout.set, STATE, 0));
    code.push(W::LocalSet(STATE_LOCAL));
    code.extend([W::LocalGet(1), W::Call(size), W::LocalSet(LENGTH)]);
    code.extend(get(layout.state, SIZE, STATE_LOCAL));
    code.extend([
        W::I32Eqz,
        W::LocalGet(LENGTH),
        W::I32Const(0),
        W::I32GtS,
        W::I32And,
    ]);
    code.extend(get(layout.set, DESCENDING, 0));
    code.extend([W::I32Eqz, W::I32And]);
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend([W::RefIsNull, W::I32And, W::LocalGet(1)]);
    let sorted = linker.classes.load_builtin(Builtin::Collections(SortedSet));
    linker.type_test(sorted, code);
    // A weakly consistent iterator can yield more or fewer elements than
    // size() reported. Insert those elements through the ordinary loop.
    code.extend([W::I32And, W::LocalGet(1)]);
    let concurrent = linker.classes.load_builtin(Builtin::Collections(ConcurrentSkipListSet));
    linker.type_test(concurrent, code);
    code.extend([W::I32Eqz, W::I32And, W::If(BlockType::Empty)]);
    code.extend(get(layout.state, VERSION, STATE_LOCAL));
    code.push(W::LocalSet(EXPECTED));
    code.extend([
        W::LocalGet(1),
        W::Call(invoke(SortedSet, "comparator", COMPARATOR, linker)?),
        W::LocalTee(COMPARATOR_LOCAL),
    ]);
    code.extend(get(layout.state, ORDERING, STATE_LOCAL));
    code.extend([
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    code.extend([
        W::LocalGet(COMPARATOR_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(COMPARATOR_LOCAL),
    ]);
    code.extend(get(layout.state, ORDERING, STATE_LOCAL));
    code.extend([
        W::Call(virtual_call(Builtin::Object, "equals", INSERT, linker)?),
        W::End,
        W::End,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(iterator),
        W::LocalGet(LENGTH),
        W::Call(linker.tree_set_helper(Helper::Build)),
        W::LocalSet(BUILT),
    ]);
    node::check_version(layout, STATE_LOCAL, EXPECTED, linker, code);
    write(layout.state, ROOT, STATE_LOCAL, W::LocalGet(BUILT), code);
    write(layout.state, SIZE, STATE_LOCAL, W::LocalGet(LENGTH), code);
    bump(layout.state, VERSION, STATE_LOCAL, 1, code);
    code.extend([W::I32Const(1), W::Return, W::End, W::End]);
    code.extend([W::LocalGet(1), W::Call(iterator), W::LocalSet(STATE_LOCAL)]);
    let has_next = invoke(Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = invoke(Iterator, "next", NEXT, linker)?;
    let add = invoke(TreeSet, "add", INSERT, linker)?;
    code.extend([
        W::I32Const(0),
        W::LocalSet(LENGTH),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(STATE_LOCAL),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(STATE_LOCAL),
        W::Call(next),
        W::Call(add),
        W::LocalGet(LENGTH),
        W::I32Or,
        W::LocalSet(LENGTH),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(LENGTH),
    ]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn membership<R: Read + Seek>(
    layout: Layout,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    range::miss(layout, 1, W::I32Const(1), linker, code);
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
    code.extend(get(layout.set, STATE, 0));
    code.extend([
        W::LocalGet(1),
        W::Call(linker.tree_set_helper(Helper::Find(node::Search::Exact))),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    if remove {
        erase(layout, 2, linker, code);
    }
    code.push(W::I32Const(1));
    vec![PAYLOAD]
}

fn end<R: Read + Seek>(
    layout: Layout,
    last: bool,
    poll: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    layout.push_extreme(last, linker, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    if poll {
        code.extend([W::RefNull(NULL_REF), W::Return]);
    } else {
        throw(Builtin::NoSuchElementException, linker, code);
    }
    code.push(W::End);
    code.extend(get(layout.node, KEY, 1));
    if poll {
        erase(layout, 1, linker, code);
    }
    vec![PAYLOAD]
}

fn navigate<R: Read + Seek>(
    layout: Layout,
    search: node::Search,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    code.extend(get(layout.set, DESCENDING, 0));
    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.push(W::LocalGet(0));
    code.extend([
        W::LocalGet(1),
        W::Call(linker.tree_set_helper(Helper::ViewFind(search.reversed()))),
        W::Else,
    ]);
    code.push(W::LocalGet(0));
    code.extend([
        W::LocalGet(1),
        W::Call(linker.tree_set_helper(Helper::ViewFind(search))),
        W::End,
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    code.extend(get(layout.node, KEY, 2));
    code.push(W::End);
    vec![PAYLOAD]
}

fn reverse<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let comparator = linker.call(
        layout.set,
        &MethodRef {
            class: Collections.name().into(),
            name: "reverseOrder".into(),
            descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;".into(),
        },
        false,
    )?;
    code.extend(get(layout.set, STATE, 0));
    code.extend(get(layout.set, DESCENDING, 0));
    code.extend([
        W::I32Eqz,
        W::LocalTee(1),
        W::LocalGet(1),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    layout.owner_state_field(ORDERING, code);
    code.extend([W::Call(comparator), W::Else]);
    layout.owner_state_field(ORDERING, code);
    code.push(W::End);
    code.extend(get(layout.set, BOUNDS, 0));
    code.extend(get(layout.set, WHOLE_TREE, 0));
    code.extend([W::LocalGet(1), W::I32And]);
    code.push(W::StructNew(
        linker.builtin_instance(Builtin::Collections(TreeSet)),
    ));
    Ok(vec![ValType::I32])
}

fn clone_set<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let reference = MethodRef {
        class: TreeSet.name().into(),
        name: "iterator".into(),
        descriptor: ITERATOR.into(),
    };
    let (iterator, _) = linker.special_call(layout.set, &reference, false)?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_clone()),
        W::LocalSet(1),
    ]);
    code.extend(get(layout.set, ORDER, 0));
    code.push(W::LocalSet(2));
    new_state(layout, 1, 2, code);
    code.extend(get(layout.set, STATE, 1));
    code.extend([
        W::LocalTee(3),
        cast(layout.state),
        W::LocalGet(0),
        W::Call(iterator),
    ]);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.tree_set_helper(Helper::ViewSize)),
        W::LocalTee(4),
        W::Call(linker.tree_set_helper(Helper::Build)),
        set(layout.state, ROOT),
    ]);
    write(layout.state, SIZE, 3, W::LocalGet(4), code);
    code.push(W::LocalGet(1));
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn erase<R: Read + Seek>(
    layout: Layout,
    node: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(layout.set, STATE, 0));
    code.extend([
        W::LocalGet(node),
        W::Call(linker.tree_set_helper(Helper::Erase)),
    ]);
}

fn invoke<R: Read + Seek>(
    class: Class,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    virtual_call(Builtin::Collections(class), name, descriptor, linker)
}

pub(super) fn write(
    class: u32,
    field: u32,
    receiver: u32,
    value: W<'static>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(receiver), cast(class), value, set(class, field)]);
}

pub(super) fn bump(class: u32, field: u32, receiver: u32, amount: i32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(receiver), cast(class)]);
    code.extend(get(class, field, receiver));
    code.extend([W::I32Const(amount), W::I32Add, set(class, field)]);
}

fn throw<R: Read + Seek>(class: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(exceptions::throw_new(linker.exception(class)));
}
