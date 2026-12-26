//! Java stream and file ownership stays in WasmGC. The Rust runtime owns
//! the immutable profile resources and returns a fresh copy for each read.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        collections,
        documents::{cast, nonnull},
    },
};
use W::*;
const PROFILE: Builtin = Builtin::Desktop(IccProfile);
const FROM_BYTES: &str = "([B)Ljava/awt/color/ICC_Profile;";
const FROM_STREAM: &str = "(Ljava/io/InputStream;)Ljava/awt/color/ICC_Profile;";
const TO_STREAM: &str = "(Ljava/io/OutputStream;)V";
pub(super) const DATA: u32 = 3;
fn number(bytes: u32, slot: u32, offset: i32, len: i32, c: &mut Vec<W<'static>>) {
    c.push(I32Const(0));
    for index in offset..offset + len {
        c.extend([
            I32Const(8),
            I32Shl,
            LocalGet(slot),
            cast(bytes),
            I32Const(index),
            ArrayGetU(bytes),
            I32Or,
        ]);
    }
}

// A loaded device profile carries its own class and PCS signatures.
// Bundled profiles use their existing compact identity-based defaults.
pub(super) fn header<R: Read + Seek>(
    class: u32, pcs: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>,
) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    rectangle::get(class, 0, DATA, c);
    c.extend([LocalTee(1), RefIsNull, If(BlockType::Empty), Else]);
    number(bytes, 1, if pcs { 20 } else { 12 }, 4, c);
    c.push(LocalSet(2));
    let signatures: &[[u8; 4]] = if pcs {
        &[*b"XYZ ", *b"Lab "]
    } else {
        &[*b"scnr", *b"mntr", *b"prtr", *b"link", *b"spac", *b"abst", *b"nmcl"]
    };
    for (kind, &sig) in signatures.iter().enumerate() {
        c.extend([
            LocalGet(2), I32Const(i32::from_be_bytes(sig)), I32Eq,
            If(BlockType::Empty), I32Const(kind as i32), Return, End,
        ]);
    }
    c.push(End);
    Ok(())
}

fn fail<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal(message, l),
        c,
    );
}

const E: BlockType = BlockType::Empty;

fn invalid<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal("Invalid ICC Profile Data", l),
        c,
    );
}

pub(super) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let bytes = l.classes.load("[B")?;
    match method {
        Method::SetData => {
            if l.classes.target_release() >= 25 {
                rectangle::get(class, 0, DATA, c);
                c.extend([RefIsNull, If(E)]);
                fail("Built-in profile cannot be modified", l, c);
                c.push(End);
            }
            c.extend([LocalGet(2), RefIsNull, If(E)]);
            fail("Invalid header data", l, c);
            c.extend([
                End,
                LocalGet(0),
                cast(class),
                LocalGet(0),
                Call(virtual_call(PROFILE, "getData", "()[B", l)?),
                cast(bytes),
                LocalGet(1),
                LocalGet(2),
                cast(bytes),
                Call(l.import(Import::ImageIccEdit)),
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            fail("Can not write tag data.", l, c);
            c.extend([
                End,
                LocalGet(2),
                StructSet {
                    struct_type_index: class,
                    field_index: DATA,
                },
            ]);
        }
        Method::WhitePoint | Method::Matrix => {
            let matrix = matches!(method, Method::Matrix);
            let tags: &[[u8; 4]] = if matrix {
                &[*b"rXYZ", *b"gXYZ", *b"bXYZ"]
            } else {
                &[*b"wtpt"]
            };
            let row = l.classes.load("[F")?;
            for (i, sig) in tags.iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    I32Const(i32::from_be_bytes(*sig)),
                    Call(virtual_call(PROFILE, "getData", "(I)[B", l)?),
                    LocalSet(i as u32 + 1),
                ]);
            }
            // XYZ values are signed 16.16. Colorants are columns of the
            // matrix, whereas the Java result is an array of rows.
            for i in 0..3 {
                for slot in 1..=tags.len() {
                    number(bytes, slot as u32, 8 + i * 4, 4, c);
                    c.extend([F32ConvertI32S, F32Const(65536f32.into()), F32Div]);
                }
                if matrix {
                    c.push(ArrayNewFixed {
                        array_type_index: row,
                        array_size: 3,
                    });
                }
            }
            c.push(ArrayNewFixed {
                array_type_index: if matrix { l.classes.load("[[F")? } else { row },
                array_size: 3,
            });
            return Ok(vec![PAYLOAD; tags.len()]);
        }
        Method::Curve(rgb, table) => {
            let data = if rgb { 2 } else { 1 };
            let count = data + 1;
            let result = data + 2;
            let i = data + 3;
            if rgb {
                c.extend([LocalGet(1), I32Const(2), I32GtU, If(E)]);
                fail("Must be Red, Green, or Blue", l, c);
                c.push(End);
            }
            c.push(LocalGet(0));
            if rgb {
                c.extend([
                    I32Const(i32::from_be_bytes(*b"rTRC")),
                    I32Const(i32::from_be_bytes(*b"gTRC")),
                    I32Const(i32::from_be_bytes(*b"bTRC")),
                    LocalGet(1),
                    I32Const(1),
                    I32Eq,
                    Select,
                    LocalGet(1),
                    I32Eqz,
                    Select,
                ]);
            } else {
                c.push(I32Const(i32::from_be_bytes(*b"kTRC")));
            }
            c.extend([
                Call(virtual_call(PROFILE, "getData", "(I)[B", l)?),
                LocalSet(data),
            ]);
            number(bytes, data, 8, 4, c);
            c.extend([
                LocalTee(count),
                I32Const(1),
                if table { I32Eq } else { I32Ne },
                If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::Desktop(ProfileDataException)),
                literal(
                    if table {
                        "TRC is not a table"
                    } else {
                        "TRC is not a gamma"
                    },
                    l,
                ),
                c,
            );
            c.push(End);
            if !table {
                number(bytes, data, 12, 2, c);
                c.extend([F32ConvertI32U, F32Const(256f32.into()), F32Div]);
                return Ok(vec![PAYLOAD, ValType::I32]);
            }
            let shorts = l.classes.load("[S")?;
            // OpenJDK reads the function number of a parametric curve as
            // part of a table length. Reject impossible lengths before allocation.
            c.extend([
                LocalGet(count), LocalGet(data), cast(bytes), ArrayLen,
                I32Const(12), I32Sub, I32Const(1), I32ShrU, I32GtU, If(E),
            ]);
            crate::wasm::bytecode::documents::throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
            c.extend([End, LocalGet(count), ArrayNewDefault(shorts), LocalSet(result)]);
            image_op::begin(i, count, c);
            c.extend([LocalGet(result), cast(shorts), LocalGet(i)]);
            for offset in [12, 13] {
                c.extend([
                    LocalGet(data),
                    cast(bytes),
                    LocalGet(i),
                    I32Const(2),
                    I32Mul,
                    I32Const(offset),
                    I32Add,
                    ArrayGetU(bytes),
                ]);
                if offset == 12 {
                    c.extend([I32Const(8), I32Shl]);
                }
            }
            c.extend([I32Or, ArraySet(shorts)]);
            image_op::end(i, c);
            c.push(LocalGet(result));
            return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, ValType::I32]);
        }
        Method::Data(tagged) => {
            identity(class, c);
            c.extend([
                I32Const(i32::from(l.classes.target_release())),
                I32Const(i32::from(!tagged)),
                if tagged { LocalGet(1) } else { I32Const(0) },
            ]);
            rectangle::get(class, 0, DATA, c);
            c.extend([
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                I32Const(0),
                ArrayNewDefault(bytes),
                Else,
            ]);
            rectangle::get(class, 0, DATA, c);
            c.extend([End, cast(bytes), Call(l.import(Import::ImageIccData))]);
        }
        Method::Version(index) => {
            c.extend([
                LocalGet(0),
                I32Const(i32::from_be_bytes(*b"head")),
                Call(virtual_call(PROFILE, "getData", "(I)[B", l)?),
                cast(bytes),
                I32Const(index),
                ArrayGetS(bytes),
            ]);
        }
        Method::LoadBytes => {
            nonnull(0, l, c);
            c.extend([
                LocalGet(0),
                cast(bytes),
                Call(l.import(Import::ImageIccIdentify)),
                LocalSet(1),
            ]);
            // A table profile uses RGB components and its own data, without
            // exposing the matrix and TRC getters of ICC_ProfileRGB.
            let table = Layout { id: -2, name: "RGB LUT", kind: 5, count: 3 };
            for layout in SPACES.iter().chain([&table]) {
                let kind = match layout.id {
                    SRGB | LINEAR_RGB => IccProfileRgb,
                    GRAY => IccProfileGray,
                    _ => IccProfile,
                };
                c.extend([
                    LocalGet(1),
                    I32Const(layout.id),
                    I32Eq,
                    If(E),
                    I32Const(if layout.id == -2 { LINEAR_RGB } else { layout.id }),
                    I32Const(layout.kind),
                    I32Const(layout.count),
                ]);
                // Copy only the validated profile length, ignoring trailing bytes.
                number(bytes, 0, 0, 4, c);
                c.extend([
                    LocalTee(1),
                    ArrayNewDefault(bytes),
                    LocalTee(2),
                    cast(bytes),
                    I32Const(0),
                    LocalGet(0),
                    cast(bytes),
                    I32Const(0),
                    LocalGet(1),
                    ArrayCopy {
                        array_type_index_dst: bytes,
                        array_type_index_src: bytes,
                    },
                    LocalGet(2),
                    RefNull(crate::wasm::bytecode::link::NULL_REF),
                    StructNew(l.builtin_instance(Builtin::Desktop(kind))),
                    Return,
                    End,
                ]);
            }
            invalid(l, c);
            return Ok(vec![ValType::I32, PAYLOAD]);
        }
        Method::Stream(true) => {
            nonnull(1, l, c);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                Call(virtual_call(PROFILE, "getData", "()[B", l)?),
                Call(virtual_call(Builtin::OutputStream, "write", "([B)V", l)?),
            ]);
        }
        Method::Stream(false) => {
            nonnull(0, l, c);
            let read = virtual_call(Builtin::InputStream, "readNBytes", "(I)[B", l)?;
            c.extend([
                LocalGet(0),
                I32Const(128),
                Call(read),
                LocalTee(1),
                cast(bytes),
                ArrayLen,
                I32Const(128),
                I32Ne,
                If(E),
            ]);
            invalid(l, c);
            c.push(End);
            // Bound the allocation before reading a user-supplied length.
            c.push(I32Const(0));
            for i in 0..4 {
                c.extend([
                    I32Const(8),
                    I32Shl,
                    LocalGet(1),
                    cast(bytes),
                    I32Const(i),
                    ArrayGetU(bytes),
                    I32Or,
                ]);
            }
            c.extend([
                LocalTee(2),
                I32Const(128),
                I32Sub,
                I32Const(16 * 1024 * 1024 - 128),
                I32GtU,
                If(E),
            ]);
            invalid(l, c);
            c.extend([
                End,
                LocalGet(2),
                ArrayNewDefault(bytes),
                LocalTee(3),
                cast(bytes),
                I32Const(0),
                LocalGet(1),
                cast(bytes),
                I32Const(0),
                I32Const(128),
                ArrayCopy {
                    array_type_index_dst: bytes,
                    array_type_index_src: bytes,
                },
                LocalGet(0),
                LocalGet(3),
                I32Const(128),
                LocalGet(2),
                I32Const(128),
                I32Sub,
                Call(virtual_call(
                    Builtin::InputStream,
                    "readNBytes",
                    "([BII)I",
                    l,
                )?),
                LocalGet(2),
                I32Const(128),
                I32Sub,
                I32Ne,
                If(E),
            ]);
            invalid(l, c);
            c.extend([
                End,
                LocalGet(3),
                Call(static_call(class, PROFILE, "getInstance", FROM_BYTES, l)?),
            ]);
            return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD]);
        }
        Method::File(write) => {
            let (name, base, slot) = if write {
                ("java/io/FileOutputStream", Builtin::OutputStream, 1)
            } else {
                ("java/io/FileInputStream", Builtin::InputStream, 0)
            };
            nonnull(slot, l, c);
            let stream = slot + 1;
            let (ty, init) = collections::constructor(
                class,
                Builtin::by_name(name).unwrap(),
                "(Ljava/lang/String;)V",
                l,
            )?;
            let close = virtual_call(base, "close", "()V", l)?;
            c.extend([
                StructNewDefault(ty),
                LocalTee(stream),
                LocalGet(slot),
                Call(init),
                Block(E),
            ]);
            exceptions::open_catch(c);
            if write {
                c.extend([
                    LocalGet(0),
                    LocalGet(stream),
                    Call(virtual_call(PROFILE, "write", TO_STREAM, l)?),
                ]);
            } else {
                c.extend([
                    LocalGet(stream),
                    Call(static_call(class, PROFILE, "getInstance", FROM_STREAM, l)?),
                    LocalSet(0),
                ]);
            }
            c.push(Br(2));
            exceptions::close_catch(c);
            c.extend([
                LocalGet(stream),
                Call(close),
                Throw(exceptions::TAG),
                End,
                LocalGet(stream),
                Call(close),
            ]);
            if !write {
                c.push(LocalGet(0));
            }
            return Ok(vec![PAYLOAD]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
