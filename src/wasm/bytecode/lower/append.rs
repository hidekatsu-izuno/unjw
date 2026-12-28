//! Inline common StringBuilder appends that fit the existing buffer.
//! Preserve the linked call for growth, foreign layouts and uncommon inputs.
use super::super::builder::{LENGTH, UTF16, VALUE};
use super::super::concat::integer;
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Scratch {
    uses: u8,
    receiver: u32,
    builder: u32,
    arg: u32,
    number: u32,
    buffer: u32,
    source: u32,
    length: u32,
    count: u32,
    pos: u32,
}

pub(super) fn inline<R: Read + Seek>(
    offset: usize,
    method: &MethodRef,
    function: u32,
    hint: Option<Hint>,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<()> {
    if crate::wasm::split::enabled() {
        return None;
    }
    let class = link.classes.loaded(&method.class)?;
    if link.classes.builtin(class) != Some(Builtin::StringBuilder) {
        return None;
    }
    let string_arg = method.descriptor == "(Ljava/lang/String;)Ljava/lang/StringBuilder;";
    let bool_arg = method.descriptor == "(Z)Ljava/lang/StringBuilder;";
    let char_arg = method.descriptor == "(C)Ljava/lang/StringBuilder;";
    if !string_arg && !bool_arg && !char_arg && method.descriptor != "(I)Ljava/lang/StringBuilder;"
    {
        return None;
    }
    let literal = if string_arg && let Some(Hint::StringLiteral(id)) = hint {
        let units = link.literal_units(id)?;
        if units.len() > 32 {
            return None;
        }
        Some((id, units.to_vec()))
    } else {
        None
    };
    let chars = link.classes.load("[C").ok()?;
    let scratch = locals.append.unwrap_or_else(|| {
        let receiver = locals.params + locals.extra.len() as u32;
        locals.extra.extend([super::super::exceptions::PAYLOAD; 2]);
        Scratch {
            uses: 0,
            receiver,
            builder: locals.fresh_typed_ref(class),
            arg: receiver + 1,
            number: locals.fresh_i32(),
            buffer: locals.fresh_typed_ref(chars),
            source: locals.fresh_typed_ref(chars),
            length: locals.fresh_i32(),
            count: locals.fresh_i32(),
            pos: locals.fresh_i32(),
        }
    });
    let Scratch {
        uses,
        receiver,
        builder,
        arg,
        number,
        buffer,
        source,
        length,
        count,
        pos,
    } = scratch;
    if uses >= 24 {
        return None;
    }
    locals.append = Some(Scratch {
        uses: uses + 1,
        ..scratch
    });
    // An immediately preceding literal load already produced the exact
    // reference. Keep the identity guard for values arriving via locals.
    let direct = matches!((&literal, code.last()), (Some((id, _)), Some(W::Call(f))) if id == f);
    // The literal accessor may intern on first use. Keep that call at ldc,
    // even on a null receiver. Later iterations need the reference only
    // for the fallback (growth or a different receiver layout).
    let argument = if direct
        && let Some((id, _)) = &literal
        && locals.back_edges.iter().any(|range| range.contains(&offset))
    {
        let slot = locals.index(Location::AppendLiteral(*id), Value::Ref(link.runtime_string()));
        *code.last_mut().unwrap() = W::LocalGet(slot);
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Call(*id),
            W::LocalSet(slot),
            W::End,
        ]);
        trace_optimization("loop-append-literal");
        slot
    } else {
        let argument = if string_arg { arg } else { number };
        code.push(W::LocalSet(argument));
        argument
    };
    let get = |field_index| W::StructGet {
        struct_type_index: class,
        field_index,
    };
    code.extend([
        W::LocalSet(receiver),
        W::Block(BlockType::Result(super::super::exceptions::PAYLOAD)),
        W::Block(BlockType::Empty),
        W::LocalGet(receiver),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(receiver),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::LocalTee(builder),
        get(VALUE),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalSet(buffer),
        W::LocalGet(builder),
        get(LENGTH),
        W::LocalSet(length),
    ]);
    if let Some((id, units)) = &literal {
        if !direct {
            code.extend([
                W::LocalGet(arg),
                W::Call(*id),
                W::RefEq,
                W::I32Eqz,
                W::BrIf(0),
            ]);
        }
        code.push(W::I32Const(units.len() as i32));
    } else if string_arg {
        let string = link.runtime_string();
        code.extend([
            W::LocalGet(arg),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(arg),
        ]);
        code.extend(super::super::standard::backing(string, chars));
        code.extend([
            W::LocalTee(source),
            W::ArrayLen,
            W::LocalTee(count),
            W::I32Const(32),
            W::I32GtU,
            W::BrIf(0),
            W::LocalGet(count),
        ]);
    } else if bool_arg {
        code.extend([
            W::I32Const(4),
            W::I32Const(5),
            W::LocalGet(number),
            W::Select,
        ]);
    } else if char_arg {
        code.extend([
            W::LocalGet(number),
            W::I32Const(255),
            W::I32GtU,
            W::BrIf(0),
            W::I32Const(1),
        ]);
    } else {
        // Preserve the original signed argument until the capacity check.
        integer::magnitude(number, code);
        code.push(W::LocalSet(pos));
        integer::digits(pos, code);
        code.extend([W::LocalGet(number), W::I32Const(0), W::I32LtS, W::I32Add]);
    }
    code.extend([
        W::LocalTee(count),
        W::LocalGet(buffer),
        W::ArrayLen,
        W::LocalGet(length),
        W::I32Sub,
        W::I32GtU,
        W::BrIf(0),
    ]);
    if let Some((_, units)) = literal {
        if units.iter().any(|&unit| unit > 255) {
            code.extend([
                W::LocalGet(builder),
                W::I32Const(1),
                W::StructSet {
                    struct_type_index: class,
                    field_index: UTF16,
                },
            ]);
        }
        write_units(buffer, length, chars, units, code);
    } else if bool_arg {
        code.extend([W::LocalGet(number), W::If(BlockType::Empty)]);
        write_units(buffer, length, chars, "true".encode_utf16(), code);
        code.push(W::Else);
        write_units(buffer, length, chars, "false".encode_utf16(), code);
        code.push(W::End);
    } else if string_arg {
        let track = super::super::builder::tracks_encoding(link.classes.target_release());
        let unit = if track { locals.fresh_i32() } else { number };
        super::super::builder::copy_short(
            [class, chars],
            [builder, buffer, length, source, count],
            [pos, number, unit],
            track,
            code,
        );
    } else if char_arg {
        code.extend([
            W::LocalGet(buffer),
            W::LocalGet(length),
            W::LocalGet(number),
            W::ArraySet(chars),
        ]);
    } else {
        code.extend([
            W::LocalGet(number),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(buffer),
            W::LocalGet(length),
            W::I32Const(45),
            W::ArraySet(chars),
            W::End,
            W::LocalGet(pos),
            W::LocalSet(number),
            W::LocalGet(length),
            W::LocalGet(count),
            W::I32Add,
            W::LocalSet(pos),
            W::Loop(BlockType::Empty),
            W::LocalGet(buffer),
            W::LocalGet(pos),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(pos),
            W::LocalGet(number),
            W::I32Const(10),
            W::I32RemU,
            W::I32Const(48),
            W::I32Add,
            W::ArraySet(chars),
            W::LocalGet(number),
            W::I32Const(10),
            W::I32DivU,
            W::LocalTee(number),
            W::BrIf(0),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(builder),
        W::LocalGet(length),
        W::LocalGet(count),
        W::I32Add,
        W::StructSet {
            struct_type_index: class,
            field_index: LENGTH,
        },
        W::LocalGet(builder),
        W::Br(1),
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(argument),
        W::Call(function),
        W::End,
    ]);
    Some(())
}

fn write_units(
    buffer: u32,
    length: u32,
    chars: u32,
    units: impl IntoIterator<Item = u16>,
    code: &mut Instructions,
) {
    for (i, unit) in units.into_iter().enumerate() {
        code.extend([
            W::LocalGet(buffer),
            W::LocalGet(length),
            W::I32Const(i as i32),
            W::I32Add,
            W::I32Const(unit as i32),
            W::ArraySet(chars),
        ]);
    }
}
