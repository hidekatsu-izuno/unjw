//! Scalar replacement for method-local, non-escaping collections. The
//! abstract stack carries object kinds instead of Java references. Each
//! operation is lowered independently, without matching a loop body.
//! If a key, capacity or access cannot be represented, restart in the
//! original method. Only primitive computations on private data precede
//! this fallback: no caller writes, callbacks, or user initialization.
use super::*;
use crate::java::classfile::{Literal, Number};
mod buffers;
mod fixed_decimal;
mod radix;
mod rows;
mod storage;

const MAP: &str = "java/util/Map";
const LIST: &str = "java/util/List";
const INT: &str = "java/lang/Integer";
const CMP: &str = "java/util/Comparator";
const HASH: &str = "java/util/HashMap";
const ARRAY: &str = "java/util/ArrayList";
const ITER: &str = "java/util/Iterator";
const STRING: &str = "java/lang/String";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Int,
    Long,
    Boxed,
    Key,
    List,
    Map,
    Iterator,
    Natural,
    Row,
    Pending,
    LongArray(u32),
    Decimal(u32),
    Buffer(buffers::Array),
}
use Kind::*;

fn scalar(v: Value) -> Option<Kind> {
    match v {
        Value::Int => Some(Int),
        Value::Long => Some(Long),
        _ => None,
    }
}

fn wide(locals: &mut Locals) -> u32 {
    let i = locals.params + locals.extra.len() as u32;
    locals.extra.push(ValType::I64);
    i
}

struct State<'a> {
    stack: Vec<Kind>,
    refs: BTreeMap<u16, Kind>,
    vars: HashMap<(u16, Value), u32>,
    locals: &'a mut Locals,
    code: Instructions,
    rows: Option<rows::Columns>,
    keys: Kind,
    ints: u32,
    longs: u32,
    list: Option<storage::ListData>,
    map: Option<storage::Table>,
    iter: Option<(u32, u32)>,
    fallback: u32,
}

impl State<'_> {
    fn var(&mut self, slot: u16, ty: Value) -> u32 {
        // Private copies of primitive parameters keep fallback arguments intact.
        let ty = physical_local(ty);
        *self.vars.entry((slot, ty)).or_insert_with(|| {
            if ty == Value::Int {
                self.locals.fresh_i32()
            } else {
                wide(self.locals)
            }
        })
    }

    fn take(&mut self, expected: &[Kind]) -> Option<()> {
        if !self.stack.ends_with(expected) {
            return None;
        }
        self.stack.truncate(self.stack.len() - expected.len());
        Some(())
    }

    fn call(&mut self, method: &MethodRef, kind: CallKind, interface: bool) -> Option<()> {
        let (class, name, desc) = (
            method.class.as_str(),
            method.name.as_str(),
            method.descriptor.as_str(),
        );
        if interface != matches!(class, MAP | LIST | CMP | ITER) {
            return None;
        }
        let object = match class {
            MAP | HASH => Map,
            LIST | ARRAY => List,
            ITER => Iterator,
            INT => Boxed,
            CMP => Natural,
            _ => return None,
        };
        let static_call = matches!((class, name), (INT, "valueOf") | (CMP, "naturalOrder"));
        if static_call {
            if !matches!(kind, CallKind::Static) {
                return None;
            }
        } else if interface {
            let arity = match name {
                "get" | "add" | "sort" => 2,
                "put" => 3,
                _ => 1,
            };
            if !matches!(kind,CallKind::Interface(n) if n==arity) {
                return None;
            }
        } else if !matches!(kind, CallKind::Virtual) {
            return None;
        }
        let result = match (object, name, desc) {
            (Boxed, "valueOf", "(I)Ljava/lang/Integer;") => {
                self.take(&[Int])?;
                // Zero represents null. Signed order is preserved.
                self.code
                    .extend([W::I64ExtendI32S, W::I64Const(2147483649), W::I64Add]);
                Boxed
            }
            (Boxed, "intValue", "()I") => {
                self.take(&[Boxed])?;
                let v = wide(self.locals);
                self.code.extend([
                    W::LocalTee(v),
                    W::I64Eqz,
                    W::BrIf(self.fallback),
                    W::LocalGet(v),
                    W::I64Const(2147483649),
                    W::I64Sub,
                    W::I32WrapI64,
                ]);
                Int
            }
            (Natural, "naturalOrder", "()Ljava/util/Comparator;") => Natural,
            (List, "add", "(Ljava/lang/Object;)Z") => {
                if self.rows.is_some() {
                    return None;
                }
                self.take(&[List, self.keys])?;
                self.list?.add(self);
                Int
            }
            (List, "get", "(I)Ljava/lang/Object;") => {
                self.take(&[List, Int])?;
                self.list?.get(self);
                self.keys
            }
            (Map, "get", "(Ljava/lang/Object;)Ljava/lang/Object;") => {
                self.take(&[Map, self.keys])?;
                self.map?.access(self, false);
                Boxed
            }
            (Map, "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => {
                self.take(&[Map, self.keys, Boxed])?;
                self.map?.access(self, true);
                Boxed
            }
            (Map | List, "size", "()I") => {
                self.take(&[object])?;
                self.code.push(W::LocalGet(if object == Map {
                    self.map?.len
                } else {
                    self.list?.len
                }));
                Int
            }
            (List, "sort", "(Ljava/util/Comparator;)V") => {
                if self.rows.is_some() {
                    return None;
                }
                self.take(&[List, Natural])?;
                self.list?.sort(self);
                return Some(());
            }
            (List, "iterator", "()Ljava/util/Iterator;") => {
                self.take(&[List])?;
                if self.iter.is_some() {
                    return None;
                }
                let pos = self.locals.fresh_i32();
                let version = self.locals.fresh_i32();
                self.iter = Some((pos, version));
                self.code.extend([
                    W::I32Const(0),
                    W::LocalSet(pos),
                    W::LocalGet(self.list?.version),
                    W::LocalSet(version),
                ]);
                Iterator
            }
            (Iterator, "hasNext", "()Z") => {
                self.take(&[Iterator])?;
                self.code.extend([
                    W::LocalGet(self.iter?.0),
                    W::LocalGet(self.list?.len),
                    W::I32Ne,
                ]);
                Int
            }
            (Iterator, "next", "()Ljava/lang/Object;") => {
                self.take(&[Iterator])?;
                let (pos, version) = self.iter?;
                self.code.extend([
                    W::LocalGet(self.list?.version),
                    W::LocalGet(version),
                    W::I32Ne,
                    W::BrIf(self.fallback),
                    W::LocalGet(pos),
                ]);
                self.list?.get(self);
                self.code.extend([
                    W::LocalGet(pos),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(pos),
                ]);
                self.keys
            }
            _ => return None,
        };
        self.stack.push(result);
        Some(())
    }

    fn op(&mut self, op: &Op, recipe: Option<(u32, u8)>) -> Option<()> {
        match op {
            Op::Constant(Number::Int(n)) => {
                self.stack.push(Int);
                self.code.push(W::I32Const(*n))
            }
            Op::Constant(Number::Long(n)) => {
                self.stack.push(Long);
                self.code.push(W::I64Const(*n))
            }
            Op::Load(ty, slot) => {
                let kind = if ty.is_reference() {
                    *self.refs.get(slot)?
                } else {
                    scalar(*ty)?
                };
                if matches!(kind, Int | Long | Boxed | Key | Row | Decimal(_)) {
                    let var = self.var(*slot, *ty);
                    self.code.push(W::LocalGet(var))
                }
                self.stack.push(kind);
            }
            Op::Store(ty, slot) => {
                let value = self.stack.pop()?;
                if ty.is_reference() {
                    // javac saves an enhanced for loop's array in a fresh
                    // local. Retain the actual reference across reallocation.
                    if let LongArray(a) = value {
                        let saved = self.locals.fresh_typed_ref(self.longs);
                        if self.refs.insert(*slot, LongArray(saved)).is_some() {
                            return None;
                        }
                        self.code.extend([W::LocalGet(a), W::LocalSet(saved)]);
                        return Some(());
                    }
                    if matches!(value, Int | Long | List | Map | Natural | Pending | LongArray(_) | Buffer(_))
                        // One cursor per allocation site. A saved alias could
                        // outlive a subsequent execution of iterator() in a loop.
                        || (value == Iterator && self.refs.values().any(|k| *k == Iterator))
                        || self.refs.insert(*slot, value).is_some_and(|old| {
                            !matches!(value, Decimal(_)) || old != value
                        })
                    {
                        return None;
                    }
                } else if value != scalar(*ty)? {
                    return None;
                }
                if value != Iterator {
                    let var = self.var(*slot, *ty);
                    self.code.push(W::LocalSet(var))
                }
            }
            Op::ArrayAccess {
                element: Element::Primitive(kind @ (b'I' | b'B')),
                write,
            } => buffers::access(self, *kind, *write)?,
            Op::Duplicate {
                width: 2,
                beneath: 0,
            } if matches!(self.stack.as_slice(), [.., LongArray(_), Int]) => {
                let i = self.locals.fresh_i32();
                self.code.extend([W::LocalTee(i), W::LocalGet(i)]);
                self.stack.extend_from_within(self.stack.len() - 2..);
            }
            Op::ArrayAccess {
                element: Element::Primitive(b'J'),
                write,
            } => {
                let v = wide(self.locals);
                if *write {
                    self.take(&[Long])?;
                    self.code.push(W::LocalSet(v));
                }
                self.take(&[Int])?;
                let LongArray(a) = self.stack.pop()? else {
                    return None;
                };
                let i = self.locals.fresh_i32();
                self.code.extend([
                    W::LocalTee(i),
                    W::LocalGet(a),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(self.fallback),
                    W::LocalGet(a),
                    W::LocalGet(i),
                ]);
                if *write {
                    self.code.extend([W::LocalGet(v), W::ArraySet(self.longs)])
                } else {
                    self.code.push(W::ArrayGet(self.longs));
                    self.stack.push(Long);
                }
            }
            Op::ArrayLength if matches!(self.stack.last(), Some(LongArray(_))) => {
                let LongArray(a) = self.stack.pop()? else {
                    return None;
                };
                self.code.extend([W::LocalGet(a), W::ArrayLen]);
                self.stack.push(Int);
            }
            Op::ArrayLength => {
                let Buffer(a) = self.stack.pop()? else {
                    return None;
                };
                self.stack.push(Int);
                self.code.push(W::I32Const(a.length));
            }
            Op::Increment(slot, n) => {
                let var = self.var(*slot, Value::Int);
                self.code.extend([
                    W::LocalGet(var),
                    W::I32Const(*n),
                    W::I32Add,
                    W::LocalSet(var),
                ]);
            }
            Op::Numeric {
                left,
                right,
                output,
                instructions,
            } => {
                if let Some(v) = right {
                    self.take(&[scalar(*v)?])?
                }
                self.take(&[scalar(*left)?])?;
                self.stack.push(scalar(*output)?);
                self.code.extend_from_slice(instructions);
            }
            Op::Divide {
                value: Value::Int,
                remainder: true,
            } => {
                self.take(&[Int, Int])?;
                let divisor = self.locals.fresh_i32();
                self.code.extend([
                    W::LocalTee(divisor),
                    W::I32Eqz,
                    W::BrIf(self.fallback),
                    W::LocalGet(divisor),
                    W::I32RemS,
                ]);
                self.stack.push(Int);
            }
            Op::InvokeDynamic(_) => {
                let (arity, sep) = recipe?;
                self.take(&[Int, Int][..arity as usize])?;
                radix::pack(arity, sep, self.fallback, self.locals, &mut self.code);
                self.stack.push(Key);
            }
            Op::Call {
                kind,
                method,
                interface,
                ..
            } => self.call(method, kind.clone(), *interface)?,
            Op::Cast {
                class, test: false, ..
            } if matches!(
                (self.stack.last()?, class.as_str()),
                (Key, STRING) | (Boxed, INT)
            ) => {}
            Op::Drop(1) if matches!(self.stack.pop()?, Int | Boxed | Key) => {
                self.code.push(W::Drop)
            }
            Op::Return(Some(v)) => {
                self.take(&[scalar(*v)?])?;
                self.code.push(W::Return);
            }
            _ => return None,
        }
        Some(())
    }
}

type Blocks<'a> = (&'a [usize], &'a [usize], &'a BTreeMap<usize, u32>);

pub(super) fn emit<R: Read + Seek>(
    class: &ClassFile,
    ops: &[(usize, Op)],
    sig: &Signature,
    blocks: Blocks<'_>,
    locals: &mut Locals,
    link: &mut Linker<R>,
    out: &mut Instructions,
    loops: &mut Vec<usize>,
) {
    let scratch = buffers::size(ops);
    let decimal = ops.iter().any(|(_, op)| {
        matches!(op,
        Op::Call{method,..} if method.class==fixed_decimal::CLASS)
    });
    if ops.len() > 512
        || crate::wasm::split::enabled()
        || !matches!(sig.result, Some(Value::Int | Value::Long))
        || !sig.params.iter().all(|v| *v == Value::Int)
        || scratch.is_none()
            && !decimal
            && !ops
                .iter()
                .any(|(_, op)| matches!(op,Op::New{name,..} if matches!(name.as_str(),HASH|ARRAY)))
    {
        return;
    }
    let start = locals.extra.len();
    if let Some((code, entries)) = lower(class, ops, sig, blocks, locals, link, scratch) {
        trace_optimization(if scratch.is_some() {
            "private-arrays"
        } else if decimal {
            "fixed-decimal"
        } else {
            "local-collections"
        });
        loops.extend(entries.into_iter().map(|at| out.len() + at));
        out.extend(code);
    } else {
        locals.extra.truncate(start);
    }
}

fn lower<R: Read + Seek>(
    class: &ClassFile,
    ops: &[(usize, Op)],
    sig: &Signature,
    (starts, leaders, labels): Blocks<'_>,
    locals: &mut Locals,
    link: &mut Linker<R>,
    scratch: Option<u32>,
) -> Option<(Instructions, Vec<usize>)> {
    let mut flow = structured::Plan::analyze(ops, starts, leaders, labels)?.into_emitter();
    if flow.loop_tail(0).is_some() {
        return None;
    }
    // All string producers must have exactly the same recipe. This
    // allows dropping a shared prefix without changing order or equality.
    let mut format = None;
    let mut recipe = None;
    for (_, op) in ops {
        if let Op::InvokeDynamic(id) = op {
            let site = class.dynamic_call(*id).ok()?;
            if !concat::is_bootstrap(&site, link.classes.target_release())
                || site.bootstrap.name != "makeConcatWithConstants"
            {
                return None;
            }
            let [index] = site.arguments else { return None };
            if format.replace(*index).is_some_and(|prev| prev != *index) {
                return None;
            }
            let Literal::String(text) = class.literal(*index).ok()? else {
                return None;
            };
            let first = text.iter().position(|u| *u == 1)?;
            if text.contains(&2) {
                return None;
            }
            recipe = Some(match (&text[first..], site.descriptor.as_str()) {
                ([1], "(I)Ljava/lang/String;") => (1, 0),
                ([1, sep, 1], "(II)Ljava/lang/String;") if (3..48).contains(sep) => (2, *sep as u8),
                _ => return None,
            });
        }
    }
    // ZERO has the same numerical value at any supported scale. No
    // scale-sensitive observation (including equals) is accepted here.
    let zero_scale = ops
        .windows(2)
        .find_map(|pair| match pair {
            [
                (_, Op::Constant(Number::Int(scale @ 0..=9))),
                (_, Op::Call { method, .. }),
            ] if method.class == fixed_decimal::CLASS
                && method.name == "valueOf"
                && method.descriptor == "(JI)Ljava/math/BigDecimal;" =>
            {
                Some(*scale as u32)
            }
            _ => None,
        })
        .unwrap_or(0);
    let rows = if scratch.is_none()
        && recipe.is_none()
        && ops
            .iter()
            .any(|(_, op)| matches!(op,Op::New{name,..} if name==ARRAY))
    {
        rows::Columns::analyze(class, ops, link, locals)
    } else {
        None
    };
    let mut s = State {
        stack: vec![],
        refs: BTreeMap::new(),
        vars: HashMap::new(),
        locals,
        code: vec![W::Block(BlockType::Empty)],
        keys: if rows.is_some() {
            Row
        } else if recipe.is_some() {
            Key
        } else {
            Boxed
        },
        rows,
        ints: link.classes.load("[I").ok()?,
        longs: link.classes.load("[J").ok()?,
        list: None,
        map: None,
        iter: None,
        fallback: 0,
    };
    let mut offset = 0;
    if let Some(bytes) = scratch {
        buffers::reserve(&mut s, bytes, link);
    }
    for param in 0..sig.params.len() as u32 {
        let copy = s.var(param as u16, Value::Int);
        s.code.extend([W::LocalGet(param), W::LocalSet(copy)]);
    }
    let mut classes = BTreeSet::new();
    if recipe.is_some() {
        classes.insert("java/lang/invoke/StringConcatFactory");
    }
    let mut entries = vec![];
    flow.open_root(&mut s.code);
    for (block, start) in starts.iter().copied().enumerate() {
        flow.close_block_entry(block, &mut s.code);
        if scratch.is_some()
            && let Some(tail) = flow.loop_tail(block)
            && let Some(&end) = starts.get(tail + 1)
            && let Some(plan) = byte_loop::plan(&ops[start..end], ops[end].0, &mut |slot, ty| {
                s.var(slot, ty)
            })
        {
            buffers::preheader(&mut s, plan, &mut entries);
        }
        flow.enter_loop_if_header(block, &mut s.code, |_, _, _| {});
        if flow.loop_tail(block).is_some() {
            entries.push(s.code.len());
        }
        s.fallback = flow.outer_depth();
        let end = starts.get(block + 1).copied().unwrap_or(ops.len());
        let mut rest = &ops[start..end];
        if scratch.is_some() && matches!(rest.last(), Some((_, Op::Throw))) {
            // Replay exceptional paths to preserve exception objects and lines.
            s.code.push(W::Br(s.fallback));
            rest = &[];
        }
        while let Some((_, op)) = rest.first() {
            if scratch.is_some() {
                if let [
                    (_, Op::Constant(Number::Int(n))),
                    (_, Op::NewArray(desc)),
                    (_, Op::Store(Value::Ref(_), slot)),
                    tail @ ..,
                ] = rest
                {
                    buffers::allocate(&mut s, &mut offset, desc, *n, *slot)?;
                    rest = tail;
                    continue;
                }
                if matches!(
                    op,
                    Op::Call { .. } | Op::Field { .. } | Op::New { .. } | Op::InvokeDynamic(_)
                ) {
                    return None;
                }
            }
            if let [
                (_, Op::Constant(Number::Int(n @ 0..=262144))),
                (_, Op::NewArray(desc)),
                (_, Op::Store(Value::Ref(_), slot)),
                tail @ ..,
            ] = rest
                && desc == "[J"
            {
                let a = s.locals.fresh_typed_ref(s.longs);
                if s.refs.insert(*slot, LongArray(a)).is_some() {
                    return None;
                }
                s.code
                    .extend([W::I32Const(*n), W::ArrayNewDefault(s.longs), W::LocalSet(a)]);
                rest = tail;
                continue;
            }
            let count = rows::step(&mut s, rest)?;
            if count > 0 {
                rest = &rest[count..];
                continue;
            }
            let count = fixed_decimal::step(&mut s, rest, zero_scale, link)?;
            if count != 0 {
                rest = &rest[count..];
                continue;
            }
            if let [
                (_, Op::New { name, .. }),
                (
                    _,
                    Op::Duplicate {
                        width: 1,
                        beneath: 0,
                    },
                ),
                (_, cap),
                (
                    _,
                    Op::Call {
                        kind: CallKind::Special,
                        method,
                        interface: false,
                        ..
                    },
                ),
                (_, Op::Store(Value::Ref(_), slot)),
                tail @ ..,
            ] = rest
            {
                if block != 0
                    || !s.stack.is_empty()
                    || method.class != *name
                    || method.name != "<init>"
                    || method.descriptor != "(I)V"
                    || !matches!(cap, Op::Load(Value::Int, _) | Op::Constant(Number::Int(_)))
                {
                    return None;
                }
                let kind = match name.as_str() {
                    ARRAY if s.list.is_none() => List,
                    HASH if s.rows.is_none() && s.map.is_none() => Map,
                    _ => return None,
                };
                if s.refs.insert(*slot, kind).is_some() {
                    return None;
                }
                let id = link.classes.load(name).ok()?;
                link.classes.builtin(id)?;
                s.code.push(W::Call(link.initialize(id)));
                s.op(cap, None)?;
                s.take(&[Int])?;
                let size = s.locals.fresh_i32();
                s.code.extend([
                    W::LocalTee(size),
                    W::I32Const(262144),
                    W::I32GtU,
                    W::BrIf(s.fallback),
                    W::LocalGet(size),
                    W::I32Const(16),
                    W::LocalGet(size),
                    W::I32Const(16),
                    W::I32GtU,
                    W::Select,
                ]);
                if kind == List {
                    storage::ListData::new(&mut s)
                } else {
                    storage::Table::new(&mut s)
                }
                rest = tail;
                continue;
            }
            match op {
                Op::Branch { comparison, target } => {
                    match comparison {
                        Comparison::Int { instruction, unary } => {
                            s.take(if *unary { &[Int] } else { &[Int, Int] })?;
                            if *unary && !matches!(instruction, W::I32Eqz) {
                                s.code.push(W::I32Const(0))
                            }
                            s.code.push(instruction.clone());
                        }
                        Comparison::Reference { unary: true, equal } => {
                            s.take(&[Boxed])?;
                            s.code.push(W::I64Eqz);
                            if !equal {
                                s.code.push(W::I32Eqz)
                            }
                        }
                        _ => return None,
                    }
                    s.code
                        .push(W::BrIf(flow.depth(block, *labels.get(target)? as usize)));
                }
                Op::Jump(target) => s
                    .code
                    .push(W::Br(flow.depth(block, *labels.get(target)? as usize))),
                _ => {
                    if let Op::Call { method, .. } = op {
                        classes.insert(method.class.as_str());
                        if matches!(method.class.as_str(), INT | CMP)
                            && matches!(method.name.as_str(), "valueOf" | "naturalOrder")
                        {
                            let id = link.classes.load(&method.class).ok()?;
                            link.classes.builtin(id)?;
                            s.code.push(W::Call(link.initialize(id)));
                        }
                    }
                    s.op(op, recipe)?;
                }
            }
            rest = &rest[1..];
        }
        if !s.stack.is_empty() {
            return None;
        }
        flow.close_loops_at(block, &mut s.code);
    }
    flow.finish();
    if let Some(bytes) = scratch {
        buffers::unroll(&mut s.code, &mut entries);
        if entries.is_empty() || offset != bytes || !link.request_scratch_memory() {
            return None;
        }
    }
    for name in classes {
        let id = link.classes.load(name).ok()?;
        link.classes.builtin(id)?;
    }
    if s.rows.is_some() {
        trace_optimization("private-columns");
    }
    s.code.extend([W::Unreachable, W::End]);
    Some((s.code, entries))
}
