use super::*;
use unjw_swing::plaf::nimbus;
/// Guest objects are created in the caller's VM. No references to application
/// overrides are retained in the global painter and palette descriptions.
pub(super) fn install(
    table: Obj,
    send: &mut impl FnMut(Encoded, Obj, Obj) -> Result<Obj>,
) -> Result<Obj> {
    let mut values = nimbus::defaults();
    for key in values.keys().cloned().collect::<Vec<_>>() {
        if let Some(value) = encode(values.get(&key)) {
            let entry = send(value, None, None)?;
            send(Encoded(9, Some(key), [0; 4]), table, entry)?;
        }
    }
    Ok(table)
}
