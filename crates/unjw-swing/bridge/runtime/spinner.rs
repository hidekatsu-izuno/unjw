//! Guest Number conversions use virtual dispatch. Arithmetic and ordering
//! belong to the native model, so custom bounds and wrappers keep their
//! original identity and can throw through a normal application call.
use super::*;
mod date;
mod widget;
use unjw_swing::spinner::{NumberStep, check_number_bounds};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    date::link(linker)?;
    widget::link(linker)?;
    linker.func_wrap(abi::MODULE, Import::SwingSpinnerBounds.name(), bounds::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingSpinnerStep.name(), step::<T>)?;
    Ok(())
}

fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing Swing spinner callback"))
}
fn bounds<T: 'static>(
    mut caller: Caller<'_, T>,
    value: Object,
    min: Object,
    max: Object,
    compare: Option<Func>,
) -> Result<i32> {
    let compare = callback(compare)?.typed::<(Object, Object), i32>(&caller)?;
    Ok(i32::from(check_number_bounds(min, max, true, |limit| {
        compare.call(&mut caller, (Some(limit), value))
    })?))
}

#[allow(clippy::too_many_arguments)]
fn step<T: 'static>(
    mut caller: Caller<'_, T>,
    value: Object,
    min: Object,
    max: Object,
    amount: Object,
    kind: i32,
    direction: i32,
    compare: Option<Func>,
    long_value: Option<Func>,
    double_value: Option<Func>,
    byte: Option<Func>,
    short: Option<Func>,
    integer: Option<Func>,
    long: Option<Func>,
    float: Option<Func>,
    double: Option<Func>,
) -> Result<Object> {
    let forward = direction > 0;
    let next = if matches!(kind, 4 | 5) {
        let read = callback(double_value)?.typed::<Object, f64>(&caller)?;
        NumberStep::floating(
            kind == 4,
            read.call(&mut caller, value)?,
            read.call(&mut caller, amount)?,
            forward,
        )
    } else {
        let read = callback(long_value)?.typed::<Object, i64>(&caller)?;
        NumberStep::integral(
            kind,
            read.call(&mut caller, value)?,
            read.call(&mut caller, amount)?,
            forward,
        )
    };
    macro_rules! boxed {
        ($method:ident,$t:ty,$n:expr) => {
            callback($method)?
                .typed::<$t, Object>(&caller)?
                .call(&mut caller, $n)?
        };
    }
    let result = match next {
        NumberStep::Byte(n) => boxed!(byte, i32, i32::from(n)),
        NumberStep::Short(n) => boxed!(short, i32, i32::from(n)),
        NumberStep::Integer(n) => boxed!(integer, i32, n),
        NumberStep::Long(n) => boxed!(long, i64, n),
        NumberStep::Float(n) => boxed!(float, f32, n),
        NumberStep::Double(n) => boxed!(double, f64, n),
    };
    let compare = callback(compare)?.typed::<(Object, Object), i32>(&caller)?;
    let valid = check_number_bounds(min, max, false, |limit| {
        compare.call(&mut caller, (Some(limit), result))
    })?;
    Ok(if valid { result } else { None })
}
