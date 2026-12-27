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

// Compact a newly constructed view before publishing it. Disabled entries
// are null. Preserve rank ordering and recalculate the winning group.
pub(super) fn compact(id: u32, array: u32, c: &mut Code) -> Vec<ValType> {
    field(id, 0, 0, c);
    c.extend([
        cast(array),
        W::LocalSet(1),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(2),
        W::LocalGet(1),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        cast(array),
        W::LocalGet(2),
        W::ArrayGet(array),
        W::LocalSet(3),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(2),
        W::LocalGet(3),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(1),
        cast(array),
        W::LocalGet(4),
        W::LocalGet(3),
        W::ArraySet(array),
        W::LocalGet(3),
        cast(array),
        W::I32Const(3),
        W::ArrayGet(array),
        W::RefCastNonNull(wasm_encoder::HeapType::I31),
        W::I31GetU,
        W::LocalSet(5),
        W::LocalGet(4),
        W::I32Eqz,
        W::If(E),
        W::LocalGet(5),
        W::LocalSet(6),
        W::End,
        W::LocalGet(7),
        W::LocalGet(5),
        W::LocalGet(6),
        W::I32Eq,
        W::LocalGet(6),
        W::I32Eqz,
        W::LocalGet(5),
        W::I32Const(0x3fff_ffff),
        W::I32Ne,
        W::I32And,
        W::I32Or,
        W::I32Add,
        W::LocalSet(7),
        W::LocalGet(4),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(4),
        W::Br(0),
        W::End,
        W::End,
    ]);
    for (index, local) in [(1, 7), (2, 4)] {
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
    vec![PAYLOAD, I, PAYLOAD, I, I, I, I]
}
