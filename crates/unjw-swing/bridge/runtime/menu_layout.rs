use super::*;
use unjw_swing::menu_layout::{LEN, arrange};
use wasmtime::Val;
pub(super) fn apply<T: 'static>(mut c: Caller<'_, T>, array: Rooted<ArrayRef>) -> Result<()> {
    let mut input = [0; LEN];
    for (i, v) in input.iter_mut().enumerate() {
        *v = array.get(&mut c, i as u32)?.unwrap_i32();
    }
    for (i, v) in arrange(&input).into_iter().enumerate() {
        array.set(&mut c, i as u32, Val::I32(v))?;
    }
    Ok(())
}
