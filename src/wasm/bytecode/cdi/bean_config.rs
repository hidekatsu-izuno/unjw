//! Collect portable registrations while the observer runs in the guest.
use super::*;
type Code = Vec<W<'static>>;

pub(super) fn begin<R: Read + Seek>(event: u32, l: &mut Linker<R>, c: &mut Code) {
    let id = l.builtin_instance(B(BeanConfig));
    c.extend([
        W::LocalGet(0),
        cast(event),
        super::super::NIL,
        super::super::NIL,
        W::I32Const(0),
        W::I32Const(1),
    ]);
    field(event, 2, 0, c);
    c.extend([
        W::StructNew(id),
        W::StructSet {
            struct_type_index: event,
            field_index: 2,
        },
    ]);
    field(event, 2, 0, c);
}

pub(super) fn verify<R: Read + Seek>(
    name: &str,
    descriptor: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let step = match name {
        "read" if descriptor.starts_with("(Ljakarta/enterprise/inject/spi/AnnotatedType;)") => 1,
        "beanClass" => 2,
        "alternative" => 3,
        "priority" => 4,
        "scope" => 5,
        _ => {
            throw(Builtin::UnsupportedOperationException, l, c);
            return Ok(());
        }
    };
    field(id, 3, 0, c);
    c.extend([W::I32Const(step), W::I32Ne, W::If(E)]);
    throw(Builtin::IllegalStateException, l, c);
    c.push(W::End);
    if matches!(step, 2 | 3) {
        c.push(W::LocalGet(1));
        if step == 2 {
            field(id, 0, 0, c);
            c.extend([W::RefEq, W::I32Eqz]);
        } else {
            c.push(W::I32Eqz);
        }
        c.push(W::If(E));
        throw(Builtin::IllegalStateException, l, c);
        c.push(W::End);
    } else {
        c.extend([W::LocalGet(0), cast(id), W::LocalGet(1)]);
        if step == 1 {
            c.push(W::Call(virtual_call(
                Builtin::CdiSpi(spi::Class::AnnotatedType),
                "getJavaClass",
                "()Ljava/lang/Class;",
                l,
            )?));
        }
        c.push(W::StructSet {
            struct_type_index: id,
            field_index: match step {
                1 => 0,
                4 => 2,
                _ => 1,
            },
        });
    }
    c.extend([
        W::LocalGet(0),
        cast(id),
        W::I32Const(step + 1),
        W::StructSet {
            struct_type_index: id,
            field_index: 3,
        },
        W::LocalGet(0),
    ]);
    Ok(())
}

// The linked rows are already ordered except for alternatives whose priority
// was supplied by the observer. Compact and stably insert in the same pass.
// Ranks are signed i64 so both sentinels lie outside the Java int range.
pub(super) fn compact(id: u32, array: u32, bean: u32, c: &mut Code) -> Vec<ValType> {
    const ROWS: u32 = 1;
    const READ: u32 = 2;
    const ROW: u32 = 3;
    const COUNT: u32 = 4;
    const POS: u32 = 5;
    const PREV: u32 = 6;
    const RANK: u32 = 7;
    const LAST: u32 = 8;
    const GROUP: u32 = 9;
    const WINNERS: u32 = 10;
    const TOP: u32 = 11;
    let rows = || [W::LocalGet(ROWS), cast(array)];
    let rank = |local| {
        [
            W::LocalGet(local),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            cast(bean),
            W::StructGet {
                struct_type_index: bean,
                field_index: 12,
            },
        ]
    };
    let increment = |slot| {
        [
            W::LocalGet(slot),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(slot),
        ]
    };
    field(id, 0, 0, c);
    c.extend([
        W::LocalSet(ROWS),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(READ),
    ]);
    c.extend(rows());
    c.extend([W::ArrayLen, W::I32GeU, W::BrIf(1)]);
    c.extend(rows());
    c.extend([W::LocalGet(READ), W::ArrayGet(array), W::LocalSet(ROW)]);
    c.extend(increment(READ));
    c.extend([W::LocalGet(ROW), W::RefIsNull, W::BrIf(0)]);
    c.extend(rank(ROW));
    c.extend([
        W::LocalSet(RANK),
        W::LocalGet(COUNT),
        W::LocalSet(POS),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(POS),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    c.extend(rows());
    c.extend([
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Sub,
        W::ArrayGet(array),
        W::LocalSet(PREV),
    ]);
    c.extend(rank(PREV));
    c.extend([W::LocalGet(RANK), W::I64GeS, W::BrIf(1)]);
    c.extend(rows());
    c.extend([
        W::LocalGet(POS),
        W::LocalGet(PREV),
        W::ArraySet(array),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(POS),
        W::Br(0),
        W::End,
        W::End,
    ]);
    c.extend(rows());
    c.extend([W::LocalGet(POS), W::LocalGet(ROW), W::ArraySet(array)]);
    c.extend(increment(COUNT));
    c.extend([W::Br(0), W::End, W::End]);

    // Instance.select narrows an existing view using dense rank groups.
    // XML alternatives tie with all enabled alternatives, never ordinary beans.
    c.extend([
        W::I64Const(i64::MAX),
        W::LocalSet(LAST),
        W::I32Const(0),
        W::LocalSet(POS),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(POS),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
    c.extend(rows());
    c.extend([W::LocalGet(POS), W::ArrayGet(array), W::LocalSet(ROW)]);
    c.extend(rank(ROW));
    c.extend([W::LocalTee(RANK), W::LocalGet(LAST), W::I64Ne, W::If(E)]);
    c.extend(increment(GROUP));
    c.extend([
        W::LocalGet(RANK),
        W::LocalSet(LAST),
        W::End,
        W::LocalGet(POS),
        W::I32Eqz,
        W::If(E),
        W::LocalGet(RANK),
        W::LocalSet(TOP),
        W::End,
        W::LocalGet(ROW),
        cast(array),
        W::I32Const(3),
        W::I32Const(0x3fff_ffff),
        W::LocalGet(GROUP),
        W::LocalGet(RANK),
        W::I64Const(i64::MIN),
        W::I64Eq,
        W::Select,
        W::RefI31,
        W::ArraySet(array),
        W::LocalGet(RANK),
        W::LocalGet(TOP),
        W::I64Eq,
        W::LocalGet(TOP),
        W::I64Const(i64::MAX),
        W::I64Eq,
        W::LocalGet(RANK),
        W::I64Const(i64::MIN),
        W::I64Ne,
        W::I32And,
        W::I32Or,
        W::LocalGet(WINNERS),
        W::I32Add,
        W::LocalSet(WINNERS),
    ]);
    c.extend(increment(POS));
    c.extend([W::Br(0), W::End, W::End]);
    for (index, local) in [(1, WINNERS), (2, COUNT)] {
        c.extend([
            W::LocalGet(0),
            cast(id),
            W::LocalGet(local),
            W::StructSet {
                struct_type_index: id,
                field_index: index,
            },
        ]);
    }
    c.push(W::LocalGet(0));
    vec![
        PAYLOAD,
        I,
        PAYLOAD,
        I,
        I,
        PAYLOAD,
        ValType::I64,
        ValType::I64,
        I,
        I,
        ValType::I64,
    ]
}
