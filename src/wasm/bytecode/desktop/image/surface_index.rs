//! Ordered color dithering for the default Java2D byte-indexed surface.

use std::sync::OnceLock;

use crate::wasm::bytecode::Value;

use super::*;

pub(super) const METHOD: &str = "ditherIndexed";
pub(super) const DESCRIPTOR: &str = "(III)I";

const AXIS: usize = 32;
const INVERSE_LEN: usize = AXIS * AXIS * AXIS;
const DITHER_LEN: usize = 64;

pub(super) fn emit<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RGB: u32 = 0;
    const X: u32 = 1;
    const Y: u32 = 2;
    const CELL: u32 = 3;
    const COMPONENT: u32 = 4;

    let array = linker.classes.load("[B")?;
    let cache = linker.global(Value::Ref(array));
    static TABLES: OnceLock<Vec<u8>> = OnceLock::new();
    let tables = TABLES.get_or_init(make_tables);
    let data = linker.passive_data(tables.clone());

    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::I32Const(tables.len() as i32),
        W::ArrayNewData {
            array_type_index: array,
            array_data_index: data,
        },
        W::GlobalSet(cache),
        W::End,
    ]);
    // White and the last gray (252) share a quantized cell. Preserve
    // exact white without changing the lookup for nearby gray values.
    code.extend([
        W::LocalGet(RGB),
        W::I32Const(0xffffff),
        W::I32And,
        W::I32Const(0xffffff),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(215),
        W::Return,
        W::End,
    ]);
    if linker.classes.target_release() >= 11 {
        // Exact cube corners retain their RGB levels. Each channel is either all
        // zeros or all ones, so no adjacent bit may differ within that channel.
        code.extend([
            W::LocalGet(RGB),
            W::LocalGet(RGB),
            W::I32Const(1),
            W::I32ShrU,
            W::I32Xor,
            W::I32Const(0x007f_7f7f),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::GlobalGet(cache),
            W::RefCastNonNull(HeapType::Concrete(array)),
        ]);
        for (shift, mask) in [(9, 0x7c00), (6, 0x03e0), (3, 0x001f)] {
            code.extend([
                W::LocalGet(RGB),
                W::I32Const(shift),
                W::I32ShrU,
                W::I32Const(mask),
                W::I32And,
            ]);
            if shift != 9 {
                code.push(W::I32Or);
            }
        }
        code.extend([W::ArrayGetU(array), W::Return, W::End]);
    }
    code.extend([
        W::LocalGet(Y),
        W::I32Const(7),
        W::I32And,
        W::I32Const(3),
        W::I32Shl,
        W::LocalGet(X),
        W::I32Const(7),
        W::I32And,
        W::I32Or,
        W::LocalSet(CELL),
        W::GlobalGet(cache),
        W::RefCastNonNull(HeapType::Concrete(array)),
    ]);
    for (component, shift) in [16, 8, 0].into_iter().enumerate() {
        channel(RGB, shift, code);
        code.extend([
            W::GlobalGet(cache),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::LocalGet(CELL),
            W::I32Const((INVERSE_LEN + component * DITHER_LEN) as i32),
            W::I32Add,
            W::ArrayGetS(array),
            W::I32Add,
            W::LocalTee(COMPONENT),
            W::I32Const(0),
            W::LocalGet(COMPONENT),
            W::I32Const(0),
            W::I32GtS,
            W::Select,
            W::LocalTee(COMPONENT),
            W::I32Const(255),
            W::LocalGet(COMPONENT),
            W::I32Const(255),
            W::I32LtU,
            W::Select,
            W::I32Const(3),
            W::I32ShrU,
            W::I32Const((2 - component) as i32 * 5),
            W::I32Shl,
        ]);
        if component > 0 {
            code.push(W::I32Or);
        }
    }
    code.push(W::ArrayGetU(array));
    Ok(vec![ValType::I32; 2])
}

fn make_tables() -> Vec<u8> {
    let mut tables = inverse_palette();
    for channel in 0..3 {
        tables.extend((0..DITHER_LEN).map(|cell| {
            let (mut x, mut y) = (cell % 8, cell / 8);
            // Opposite phases keep the three color channels from dithering in unison.
            if channel == 1 {
                x = 7 - x;
            }
            if channel == 2 {
                y = 7 - y;
            }
            bayer_offset(x, y) as u8
        }));
    }
    tables
}

fn bayer_offset(x: usize, y: usize) -> i8 {
    let rank = (0..3).fold(0, |rank, bit| {
        let horizontal = (x >> bit) & 1;
        let vertical = (y >> bit) & 1;
        4 * rank + 2 * (horizontal ^ vertical) + vertical
    });
    // The 256-color surface uses an amplitude of 20 in either direction.
    (rank * 40 / DITHER_LEN) as i8 - 20
}

fn inverse_palette() -> Vec<u8> {
    let mut vertices = vec![None; INVERSE_LEN];
    let mut frontier = Vec::new();
    // The alternating seed order and reverse traversal of each distance layer
    // resolve collisions between palette entries and equidistant colors.
    for low in 0..128 {
        for index in [low, 255 - low] {
            let cell = palette_vertex(index);
            if vertices[cell].is_none() {
                vertices[cell] = Some(index as u8);
                frontier.push(cell);
            }
        }
    }
    let mut next = Vec::new();
    while !frontier.is_empty() {
        for cell in frontier.drain(..).rev() {
            for stride in [AXIS * AXIS, AXIS, 1] {
                let coordinate = (cell / stride) % AXIS;
                let neighbors = [
                    (coordinate != 0).then(|| cell - stride),
                    (coordinate + 1 < AXIS).then(|| cell + stride),
                ];
                for neighbor in neighbors.into_iter().flatten() {
                    if vertices[neighbor].is_none() {
                        vertices[neighbor] = vertices[cell];
                        next.push(neighbor);
                    }
                }
            }
        }
        std::mem::swap(&mut frontier, &mut next);
    }
    vertices
        .into_iter()
        .map(|index| index.expect("all color cube cells have a palette entry"))
        .collect()
}

fn palette_vertex(index: usize) -> usize {
    let channels = if index < 216 {
        [index / 36, index / 6 % 6, index % 6].map(|sample| sample * 51)
    } else {
        [18 + (index - 216) * 6; 3]
    };
    let [red, green, blue] = channels.map(|sample| sample >> 3);
    (red * AXIS + green) * AXIS + blue
}
