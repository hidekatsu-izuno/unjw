//! RemoteObject's private serialization callbacks. The endpoint is part of
//! the reference, not the address used for the enclosing JRMP call.
use super::*;
use crate::wasm::bytecode::standard;
use wasm_encoder::HeapType;

const OUT: Builtin = Builtin::ObjectOutputStream;
const IN: Builtin = Builtin::ObjectInputStream;
const REF: u32 = 2;
const TEXT: u32 = 3;
const PORT: u32 = 4;
const ID: u32 = 5;
const FACTORY: u32 = 6;
const FORMAT: u32 = 7;
const REF2: u32 = 8;

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    write: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let bytes = l.classes.load("[B")?;
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    let network = l.classes.load_builtin(builtin(NetworkRef));
    if write {
        let write_utf = virtual_call(OUT, "writeUTF", "(Ljava/lang/String;)V", l)?;
        field(class, 0, 0, c);
        c.extend([W::LocalTee(REF), W::RefIsNull, W::If(BlockType::Empty)]);
        unicast::fail(class, MarshalException, "Invalid remote object", TEXT, l, c)?;
        c.push(W::End);
        c.extend([
            W::LocalGet(REF),
            W::RefTestNonNull(HeapType::Concrete(network)),
            W::If(BlockType::Empty),
        ]);
        field(network, network::FACTORY, REF, c);
        c.push(W::LocalSet(FACTORY));
        field(network, 0, REF, c);
        c.extend([
            W::LocalTee(ID),
            cast(bytes),
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Call(l.import(Import::RmiRefParts)),
            W::LocalSet(PORT),
            cast(chars),
            W::StructNew(string),
            W::LocalSet(TEXT),
        ]);
        field(network, network::REF2, REF, c);
        c.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(word("UnicastRef", l)),
            W::Call(write_utf),
            W::Else,
            W::LocalGet(1),
            W::Call(word("UnicastRef2", l)),
            W::Call(write_utf),
            W::LocalGet(1),
            W::LocalGet(FACTORY),
            W::RefIsNull,
            W::I32Eqz,
            W::Call(virtual_call(OUT, "writeByte", "(I)V", l)?),
            W::End,
            W::LocalGet(1),
            W::LocalGet(TEXT),
            W::Call(write_utf),
            W::LocalGet(1),
            W::LocalGet(PORT),
            W::Call(virtual_call(OUT, "writeInt", "(I)V", l)?),
            W::LocalGet(FACTORY),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::LocalGet(FACTORY),
            W::Call(virtual_call(
                OUT,
                "writeObject",
                "(Ljava/lang/Object;)V",
                l,
            )?),
            W::End,
            W::LocalGet(1),
            W::LocalGet(ID),
            W::I32Const(0),
            W::I32Const(22),
            W::Call(virtual_call(OUT, "write", "([BII)V", l)?),
            W::LocalGet(1),
            W::I32Const(0),
            W::Call(virtual_call(OUT, "writeBoolean", "(Z)V", l)?),
            W::Return,
            W::End,
        ]);
        // A local stub has no externally reachable endpoint.
        let local = l.classes.load_builtin(builtin(LocalRef));
        c.extend([
            W::LocalGet(REF),
            W::RefTestNonNull(HeapType::Concrete(local)),
            W::If(BlockType::Empty),
        ]);
        unicast::fail(class, MarshalException, "Invalid remote object", TEXT, l, c)?;
        c.push(W::End);
        c.extend([
            W::LocalGet(REF),
            W::LocalGet(1),
            W::Call(virtual_call(
                builtin(RemoteRef),
                "getRefClass",
                "(Ljava/io/ObjectOutput;)Ljava/lang/String;",
                l,
            )?),
            W::LocalTee(TEXT),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Call(word("", l)),
            W::LocalSet(TEXT),
            W::End,
            W::LocalGet(1),
            W::LocalGet(TEXT),
            W::Call(write_utf),
            W::LocalGet(TEXT),
            W::Call(virtual_call(Builtin::String, "length", "()I", l)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::LocalGet(REF),
            W::Call(virtual_call(
                OUT,
                "writeObject",
                "(Ljava/lang/Object;)V",
                l,
            )?),
            W::Else,
            W::LocalGet(REF),
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Document(documents::Class::Externalizable),
                "writeExternal",
                "(Ljava/io/ObjectOutput;)V",
                l,
            )?),
            W::End,
        ]);
    } else {
        let read_utf = virtual_call(IN, "readUTF", STR, l)?;
        let equals = l.string_equals();
        c.extend([
            W::LocalGet(1),
            W::Call(read_utf),
            W::LocalTee(TEXT),
            W::Call(word("", l)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(virtual_call(IN, "readObject", "()Ljava/lang/Object;", l)?),
        ]);
        let reference = l.classes.load_builtin(builtin(RemoteRef));
        l.checked_cast(reference, REF, c);
        c.extend([
            W::LocalSet(REF),
            W::Else,
            W::LocalGet(TEXT),
            W::Call(word("UnicastRef2", l)),
            W::Call(equals),
            W::LocalTee(REF2),
            W::If(BlockType::Result(I32)),
            W::LocalGet(1),
            W::Call(virtual_call(IN, "readUnsignedByte", "()I", l)?),
            W::LocalTee(FORMAT),
            W::I32Const(1),
            W::I32GtU,
            W::Else,
            W::LocalGet(TEXT),
            W::Call(word("UnicastRef", l)),
            W::Call(equals),
            W::I32Eqz,
            W::End,
            W::If(BlockType::Empty),
        ]);
        documents::throw(Builtin::ClassNotFoundException, l, c);
        c.extend([
            W::End,
            W::LocalGet(1),
            W::Call(read_utf),
            W::LocalSet(TEXT),
            W::LocalGet(1),
            W::Call(virtual_call(IN, "readInt", "()I", l)?),
            W::LocalSet(PORT),
            W::LocalGet(FORMAT),
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(virtual_call(IN, "readObject", "()Ljava/lang/Object;", l)?),
            W::LocalTee(FACTORY),
        ]);
        let client = l.classes.load_builtin(builtin(ClientSockets));
        l.type_test(client, c);
        c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        documents::throw(Builtin::IOException, l, c);
        c.extend([
            W::End,
            W::End,
            W::LocalGet(1),
            W::I32Const(22),
            W::ArrayNewDefault(bytes),
            W::LocalTee(ID),
            W::Call(virtual_call(IN, "readFully", "([B)V", l)?),
            W::LocalGet(1),
            W::Call(virtual_call(IN, "readBoolean", "()Z", l)?),
            W::LocalSet(FORMAT),
        ]);
        // Registry operations always target the well-known zero ObjID.
        c.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(builtin(RegistryStub)),
            )),
            W::If(BlockType::Empty),
            W::LocalGet(ID),
            W::I32Const(22),
            W::ArrayNewDefault(bytes),
            W::Call(l.call(
                class,
                &MethodRef {
                    class: "java/util/Arrays".into(),
                    name: "equals".into(),
                    descriptor: "([B[B)Z".into(),
                },
                false,
            )?),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        documents::throw(Builtin::IOException, l, c);
        c.extend([W::End, W::End]);
        c.extend(standard::text(TEXT, string, chars));
        c.extend([
            W::LocalGet(PORT),
            W::LocalGet(ID),
            cast(bytes),
            W::Call(l.import(Import::RmiRefToken)),
            W::LocalTee(ID),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        documents::throw(Builtin::IOException, l, c);
        c.extend([
            W::End,
            W::LocalGet(ID),
            W::LocalGet(FACTORY),
            W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            W::LocalGet(REF2),
            W::StructNew(l.builtin_instance(builtin(NetworkRef))),
            W::LocalSet(REF),
        ]);
        streams::save_reference(class, REF, FORMAT, TEXT, l, c)?;
        c.extend([
            W::End,
            W::LocalGet(0),
            cast(class),
            W::LocalGet(REF),
            W::StructSet {
                struct_type_index: class,
                field_index: 0,
            },
        ]);
    }
    Ok(vec![PAYLOAD, PAYLOAD, I32, PAYLOAD, PAYLOAD, I32, I32])
}
