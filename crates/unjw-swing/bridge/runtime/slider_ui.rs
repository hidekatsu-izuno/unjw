use super::*;
use unjw_swing::slider_ui as s;
use wasmtime::Val;
pub(super) fn apply<T: 'static>(
    mut c: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    op: i32,
    a: i32,
    b: i32,
    d: i32,
) -> Result<i32> {
    use s::synth;
    if op == synth::LAYOUT {
        let mut layout = [0; synth::LEN];
        for (i, v) in layout[..16].iter_mut().enumerate() {
            *v = array.get(&mut c, i as u32)?.unwrap_i32();
        }
        synth::layout(&mut layout, a != 0, b != 0);
        for (i, &v) in layout[..20].iter().enumerate() {
            array.set(&mut c, i as u32, Val::I32(v))?;
        }
        return Ok(0);
    }
    let mut data = [0; s::LEN];
    for (i, v) in data.iter_mut().enumerate() {
        *v = array.get(&mut c, i as u32)?.unwrap_i32();
    }
    let scale = s::Scale {
        min: data[0],
        max: data[1],
        inverted: data[2] != 0,
    };
    Ok(match op {
        synth::X | synth::Y | synth::FROM_X | synth::FROM_Y => {
            synth::coordinate(scale, op, a, b, d)
        }
        s::X | s::Y => scale.position(a, b, d, op == s::Y),
        s::FROM_X | s::FROM_Y => scale.value(a, b, d, op == s::FROM_Y),
        s::SNAP => s::snap(a, b, scale.min, d),
        s::STEP => s::step(a, scale.min, scale.max, data[3], b != 0, data[4] != 0, d),
        _ => {
            s::rect(op, &mut data, a != 0, b != 0, d);
            for (i, &v) in data[..4].iter().enumerate() {
                array.set(&mut c, i as u32, Val::I32(v))?;
            }
            0
        }
    })
}
