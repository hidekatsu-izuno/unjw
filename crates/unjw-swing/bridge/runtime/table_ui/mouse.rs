//! Invoke the live table and editor through the handler's application adapter.
use super::*;
use unjw_swing::table_view::ui::mouse;
pub(in super::super) fn input<T: 'static>(
    mut c: Caller<'_, T>,
    handler: Object,
    event: Object,
    id: i32,
    apply: Option<Func>,
) -> Result<()> {
    let apply = callback(apply)?.typed::<(Object, Object, i32, i32, i32, i32), i32>(&c)?;
    mouse::input(id, |action, row, col, arg| {
        apply.call(&mut c, (handler, event, action as i32, row, col, arg))
    })
}
