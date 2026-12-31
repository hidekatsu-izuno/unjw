use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::spring::{Operand, Operation, SpringRuntime};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
struct Host<'a, T: 'static> {
    c: Caller<'a, T>,
    values: Rooted<ArrayRef>,
    nodes: [Object; 3],
    op: Operation,
    axis: usize,
    get: [TypedFunc<Object, i32>; 4],
    set: TypedFunc<(Object, i32), ()>,
    sizes: [TypedFunc<Object, Object>; 3],
}
impl<T: 'static> SpringRuntime for Host<'_, T> {
    type Error = wasmtime::Error;
    fn operation(&self) -> Operation {
        self.op
    }
    fn cached(&mut self, i: usize) -> Result<i32> {
        Ok(self.values.get(&mut self.c, i as u32)?.unwrap_i32())
    }
    fn cache(&mut self, i: usize, n: i32) -> Result<()> {
        self.values.set(&mut self.c, i as u32, Val::I32(n))
    }
    fn bound(&mut self, i: usize) -> Result<i32> {
        if self.op == Operation::Constant {
            return self.cached(i + 4);
        }
        let dim = self.sizes[i]
            .call(&mut self.c, self.nodes[1])?
            .ok_or_else(|| wasmtime::Error::msg("missing spring dimension"))?
            .unwrap_rooted_struct(&mut self.c)?;
        Ok(dim.payload_field(&mut self.c, self.axis)?.unwrap_i32())
    }
    fn get(&mut self, operand: Operand, i: usize) -> Result<i32> {
        if matches!(operand, Operand::This) {
            return self.read(i);
        }
        self.get[i].call(&mut self.c, self.nodes[operand as usize])
    }
    fn set(&mut self, operand: Operand, n: i32) -> Result<()> {
        self.set
            .call(&mut self.c, (self.nodes[operand as usize], n))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn spring<T: 'static>(
    c: Caller<'_, T>,
    values: Rooted<ArrayRef>,
    first: Object,
    second: Object,
    kind: i32,
    factor: f32,
    axis: i32,
    query: i32,
    n: i32,
    min: Option<Func>,
    pref: Option<Func>,
    max: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
    min_size: Option<Func>,
    pref_size: Option<Func>,
    max_size: Option<Func>,
) -> Result<i32> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing spring callback"));
    let op = match kind {
        0 => Operation::Constant,
        1 | 2 => Operation::Component,
        3 => Operation::Negative,
        4 => Operation::Scale(factor),
        5 => Operation::Sum,
        6 => Operation::Maximum,
        _ => return Err(wasmtime::Error::msg("invalid spring operation")),
    };
    let mut host = Host {
        get: [
            f(min)?.typed(&c)?,
            f(pref)?.typed(&c)?,
            f(max)?.typed(&c)?,
            f(get)?.typed(&c)?,
        ],
        set: f(set)?.typed(&c)?,
        sizes: [
            f(min_size)?.typed(&c)?,
            f(pref_size)?.typed(&c)?,
            f(max_size)?.typed(&c)?,
        ],
        c,
        values,
        nodes: [None, first, second],
        op,
        axis: axis as usize,
    };
    if query == 4 {
        host.assign(n)?;
        Ok(0)
    } else {
        host.read(query as usize)
    }
}
