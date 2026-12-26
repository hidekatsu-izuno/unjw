use super::*;

#[derive(Clone, Copy)]
pub(super) struct ListData {
    data: u32,
    pub(super) capacity: u32,
    pub(super) len: u32,
    pub(super) version: u32,
}

fn increment(i: u32, code: &mut Instructions) {
    code.extend([W::LocalGet(i), W::I32Const(1), W::I32Add, W::LocalSet(i)]);
}

impl ListData {
    pub(super) fn new(s: &mut State) {
        let data = s.locals.fresh_typed_ref(s.longs);
        let len = s.locals.fresh_i32();
        let version = s.locals.fresh_i32();
        let capacity = s.locals.fresh_i32();
        if let Some(rows) = &s.rows {
            s.code.push(W::LocalSet(capacity));
            rows.allocate(capacity, s.ints, &mut s.code);
        } else {
            s.code
                .extend([W::ArrayNewDefault(s.longs), W::LocalSet(data)]);
        }
        s.list = Some(Self {
            data,
            len,
            version,
            capacity,
        });
    }
    pub(super) fn add(self, s: &mut State) {
        let key = wide(s.locals);
        s.code.extend([
            W::LocalTee(key),
            W::I64Eqz,
            W::BrIf(s.fallback),
            W::LocalGet(self.len),
            W::LocalGet(self.data),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(s.fallback),
            W::LocalGet(self.data),
            W::LocalGet(self.len),
            W::LocalGet(key),
            W::ArraySet(s.longs),
            W::I32Const(1),
        ]);
        increment(self.len, &mut s.code);
        increment(self.version, &mut s.code);
    }
    pub(super) fn get(self, s: &mut State) {
        let index = s.locals.fresh_i32();
        s.code.extend([
            W::LocalTee(index),
            W::LocalGet(self.len),
            W::I32GeU,
            W::BrIf(s.fallback),
        ]);
        if s.rows.is_some() {
            s.code.extend([W::LocalGet(index), W::I64ExtendI32U]);
            return;
        }
        s.code.extend([
            W::LocalGet(self.data),
            W::LocalGet(index),
            W::ArrayGet(s.longs),
        ]);
    }
    pub(super) fn sort(self, s: &mut State) {
        increment(self.version, &mut s.code);
        let i = s.locals.fresh_i32();
        s.code.extend([
            W::LocalGet(self.len),
            W::I32Const(1),
            W::I32GtU,
            W::If(BlockType::Empty),
        ]);
        radix::sort(
            [s.ints, s.longs, self.data, i, self.len],
            s.locals,
            &mut s.code,
        );
        s.code.push(W::End);
    }
}

#[derive(Clone, Copy)]
pub(super) struct Table {
    keys: u32,
    data: u32,
    mask: u32,
    pub(super) len: u32,
}

impl Table {
    pub(super) fn new(s: &mut State) {
        let keys = s.locals.fresh_typed_ref(s.longs);
        let data = s.locals.fresh_typed_ref(s.longs);
        let len = s.locals.fresh_i32();
        let mask = s.locals.fresh_i32();
        // Power of two strictly greater than the requested capacity.
        let cap = s.locals.fresh_i32();
        s.code.extend([
            W::LocalSet(cap),
            W::I32Const(1),
            W::I32Const(32),
            W::LocalGet(cap),
            W::I32Clz,
            W::I32Sub,
            W::I32Shl,
            W::LocalTee(cap),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(mask),
            W::LocalGet(cap),
            W::ArrayNewDefault(s.longs),
            W::LocalSet(keys),
            W::LocalGet(cap),
            W::ArrayNewDefault(s.longs),
            W::LocalSet(data),
        ]);
        s.map = Some(Self {
            keys,
            data,
            mask,
            len,
        });
    }
    pub(super) fn access(self, s: &mut State, put: bool) {
        let key = wide(s.locals);
        let value = wide(s.locals);
        let slot = s.locals.fresh_i32();
        let seen = wide(s.locals);
        let probes = s.locals.fresh_i32();
        if put {
            s.code
                .extend([W::LocalTee(value), W::I64Eqz, W::BrIf(s.fallback)]);
        }
        // Multiplicative mixing uses high bits so leading decimal digits
        // and keys with a large number of trailing zeros spread evenly.
        s.code.extend([
            W::LocalTee(key),
            W::I64Eqz,
            W::BrIf(s.fallback),
            W::LocalGet(key),
            W::I64Const(-7046029254386353131),
            W::I64Mul,
            W::LocalTee(seen),
            W::LocalGet(seen),
            W::I64Const(32),
            W::I64ShrU,
            W::I64Xor,
            W::I64Const(-4658895280553007687),
            W::I64Mul,
            W::I64Const(32),
            W::I64ShrU,
            W::I32WrapI64,
            W::LocalSet(slot),
            W::I32Const(64),
            W::LocalSet(probes),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(self.keys),
            W::LocalGet(slot),
            W::LocalGet(self.mask),
            W::I32And,
            W::LocalTee(slot),
            W::ArrayGet(s.longs),
            W::LocalTee(seen),
            W::I64Eqz,
            W::BrIf(1),
            W::LocalGet(seen),
            W::LocalGet(key),
            W::I64Eq,
            W::BrIf(1),
        ]);
        // Stop probing crowded or badly distributed tables. Replay the
        // side-effect-free prefix with the ordinary Java implementations.
        s.code.extend([
            W::LocalGet(probes),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(probes),
            W::I32Eqz,
            W::BrIf(s.fallback + 2),
        ]);
        increment(slot, &mut s.code);
        s.code.extend([
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(self.data),
            W::LocalGet(slot),
            W::ArrayGet(s.longs),
        ]);
        if put {
            // Keep a free bucket to terminate unsuccessful lookups.
            s.code.extend([
                W::LocalGet(seen),
                W::I64Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(self.len),
                W::LocalGet(self.mask),
                W::I32GeU,
                W::BrIf(s.fallback + 1),
                W::LocalGet(self.keys),
                W::LocalGet(slot),
                W::LocalGet(key),
                W::ArraySet(s.longs),
            ]);
            increment(self.len, &mut s.code);
            s.code.extend([
                W::End,
                W::LocalGet(self.data),
                W::LocalGet(slot),
                W::LocalGet(value),
                W::ArraySet(s.longs),
            ]);
        }
    }
}
