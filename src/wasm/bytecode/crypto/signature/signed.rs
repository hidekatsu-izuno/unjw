//! Sign a snapshot of a Java serialization stream with the supplied Signature.
use super::*;
use crate::wasm::bytecode::{collections::constructor, documents};
use W::*;

const ENGINE: Builtin = Builtin::Crypto(Signature);
const OUTPUT: Builtin = Builtin::Document(documents::Class::ByteArrayOutput);
const CONTENT: u32 = 0;
const SIGNATURE: u32 = 1;
const ALGORITHM: u32 = 2;

#[derive(Clone, Copy)]
pub(in super::super) enum Method {
    Init,
    Object,
    Bytes,
    Algorithm,
    Verify,
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init => {
                let (bytes, new_bytes) = constructor(id, OUTPUT, "()V", l)?;
                let out = Builtin::ObjectOutputStream;
                let (stream, new_stream) = constructor(id, out, "(Ljava/io/OutputStream;)V", l)?;
                c.extend([
                    StructNewDefault(bytes),
                    LocalTee(4),
                    Call(new_bytes),
                    StructNewDefault(stream),
                    LocalTee(5),
                    LocalGet(4),
                    Call(new_stream),
                    LocalGet(5),
                    LocalGet(1),
                    Call(virtual_call(
                        out,
                        "writeObject",
                        "(Ljava/lang/Object;)V",
                        l,
                    )?),
                    LocalGet(5),
                    Call(virtual_call(out, "flush", "()V", l)?),
                ]);
                set_field(
                    id,
                    CONTENT,
                    [
                        LocalGet(4),
                        Call(virtual_call(OUTPUT, "toByteArray", "()[B", l)?),
                    ],
                    c,
                );
                nonnull(3, l, c);
                c.extend([
                    LocalGet(3),
                    LocalGet(2),
                    Call(virtual_call(
                        ENGINE,
                        "initSign",
                        "(Ljava/security/PrivateKey;)V",
                        l,
                    )?),
                    LocalGet(3),
                ]);
                field(id, CONTENT, 0, c);
                c.extend([
                    Call(l.object_clone()),
                    Call(virtual_call(ENGINE, "update", "([B)V", l)?),
                ]);
                set_field(
                    id,
                    SIGNATURE,
                    [LocalGet(3), Call(virtual_call(ENGINE, "sign", "()[B", l)?)],
                    c,
                );
                set_field(
                    id,
                    ALGORITHM,
                    [
                        LocalGet(3),
                        Call(virtual_call(
                            ENGINE,
                            "getAlgorithm",
                            "()Ljava/lang/String;",
                            l,
                        )?),
                    ],
                    c,
                );
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Object => {
                let (bytes, new_bytes) =
                    constructor(id, Builtin::ByteArrayInputStream, "([B)V", l)?;
                let input = Builtin::ObjectInputStream;
                let (stream, new_stream) = constructor(id, input, "(Ljava/io/InputStream;)V", l)?;
                c.extend([StructNewDefault(bytes), LocalTee(1)]);
                field(id, CONTENT, 0, c);
                c.extend([
                    Call(new_bytes),
                    StructNewDefault(stream),
                    LocalTee(2),
                    LocalGet(1),
                    Call(new_stream),
                ]);
                if l.classes.target_release() >= 9 {
                    field(id, super::super::SIGNED_OBJECT_FILTER, 0, c);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                        If(BlockType::Empty),
                        LocalGet(2),
                        LocalGet(1),
                        Call(virtual_call(
                            input,
                            "setObjectInputFilter",
                            "(Ljava/io/ObjectInputFilter;)V",
                            l,
                        )?),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    Call(virtual_call(
                        input,
                        "readObject",
                        "()Ljava/lang/Object;",
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Bytes => {
                field(id, SIGNATURE, 0, c);
                c.push(Call(l.object_clone()));
            }
            Self::Algorithm => field(id, ALGORITHM, 0, c),
            Self::Verify => {
                nonnull(2, l, c);
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(
                        ENGINE,
                        "initVerify",
                        "(Ljava/security/PublicKey;)V",
                        l,
                    )?),
                    LocalGet(2),
                ]);
                field(id, CONTENT, 0, c);
                c.extend([
                    Call(l.object_clone()),
                    Call(virtual_call(ENGINE, "update", "([B)V", l)?),
                    LocalGet(2),
                ]);
                field(id, SIGNATURE, 0, c);
                c.extend([
                    Call(l.object_clone()),
                    Call(virtual_call(ENGINE, "verify", "([B)Z", l)?),
                ]);
            }
        }
        Ok(vec![])
    }
}
