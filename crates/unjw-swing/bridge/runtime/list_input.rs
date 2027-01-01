//! Keep the application list and event rooted across selection callbacks.
use super::*;
use unjw_swing::choice::input::{self as policy, Op};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(super) fn input<T: 'static>(
    mut c: Caller<'_, T>,
    list: Object,
    event: Object,
    id: i32,
    call: Option<Func>,
) -> Result<()> {
    let apply = call
        .ok_or_else(|| wasmtime::Error::msg("missing list input callback"))?
        .typed::<(Object, Object, i32, i32, i32, i32, i32), i32>(&c)?;
    policy::input(id, |op, a, b| {
        if op == Op::Scroll && b != 0 {
            let target = policy::scroll::target(a, b, |query, i, j| {
                apply.call(&mut c, (list, event, query as i32, i, j, 0, 0))
            })?;
            if let Some(r) = target {
                apply.call(
                    &mut c,
                    (
                        list,
                        event,
                        Op::ScrollRect as i32,
                        r.x,
                        r.y,
                        r.width,
                        r.height,
                    ),
                )?;
            }
            return Ok(0);
        }
        apply.call(&mut c, (list, event, op as i32, a, b, 0, 0))
    })
}
