//! External data in the java.time serialization delegate.
use super::*;
use crate::wasm::bytecode::{instant::static_call, zoned_date_time::Class as Time};

pub(super) fn read<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = Builtin::Document(documents::Class::DataInput);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(input, "readByte", "()B", linker)?),
        W::I32Const(7), // ZONE_REGION_TYPE
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    documents::throw(
        Builtin::IoException(exceptions::io::Class::StreamCorrupted),
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(0),
        documents::cast(class),
        W::LocalGet(1),
        W::Call(virtual_call(
            input,
            "readUTF",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::I32Const(0),
        W::Call(static_call(
            class,
            Time::ZoneId.builtin(),
            "of",
            "(Ljava/lang/String;Z)Ljava/time/ZoneId;",
            linker,
        )?),
        W::StructSet {
            struct_type_index: class,
            field_index: 0,
        },
    ]);
    Ok(vec![])
}
