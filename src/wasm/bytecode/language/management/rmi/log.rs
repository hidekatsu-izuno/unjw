//! LogStream buffers raw bytes in its PrintStream delegate until LF.
//! Only the prefix uses the default charset. Never decode the payload.
use super::*;
use crate::java::classfile::SYNCHRONIZED;
use crate::wasm::bytecode::{
    arrays, collections, monitor::Operation as Lock, print_stream, resource::output,
};
use wasm_encoder::HeapType;

const OWNER: Builtin = builtin(LogStream);
const BUFFER: Builtin = Builtin::Document(documents::Class::ByteArrayOutput);
const MAP: Builtin = Builtin::Collections(collections::Class::HashMap);
pub(super) const FIRST_FIELD: u32 =
    (output::FILTER_FIELDS.len() + print_stream::FIELDS.len()) as u32;
pub(super) const NAME: u32 = FIRST_FIELD;
const DEST: u32 = NAME + 1;
const BYTES: u32 = NAME + 2;
const STREAM: &str = "(Ljava/io/OutputStream;)V";
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Named,
    Default(bool),
    Output(bool),
    Parse,
    Byte,
    Range,
}

impl Op {
    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Named | Self::Parse => STATIC,
                Self::Default(_) => STATIC | SYNCHRONIZED,
                Self::Output(_) => SYNCHRONIZED,
                _ => 0,
            }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Parse => return parse(class, l, c),
            Self::Byte => return byte(class, l, c),
            Self::Range => range(OWNER, l, c)?,
            Self::Output(false) => field(class, DEST, 0, c),
            Self::Output(true) => {
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, DEST),
                ]);
                nonnull(1, l, c);
            }
            Self::Default(_) | Self::Named => {
                let default = l.object_constant(OWNER, "defaultStream").index;
                let known = l.object_constant(OWNER, "known").index;
                let (init, err) = l.standard_error();
                let (map, new) = collections::constructor(class, MAP, EMPTY, l)?;
                // A null default is legal and differs from an uninitialized class.
                c.extend([
                    W::GlobalGet(known),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Call(init),
                    W::GlobalGet(err),
                    W::GlobalSet(default),
                    W::StructNewDefault(map),
                    W::GlobalSet(known),
                    W::GlobalGet(known),
                    W::Call(new),
                    W::End,
                ]);
                match self {
                    Self::Default(true) => c.extend([W::LocalGet(0), W::GlobalSet(default)]),
                    Self::Default(false) => c.push(W::GlobalGet(default)),
                    _ => return named(class, default, known, l, c),
                }
            }
        }
        Ok(vec![])
    }
}
fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}

fn named<R: Read + Seek>(
    class: u32,
    default: u32,
    known: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (buffer, init) = collections::constructor(class, BUFFER, EMPTY, l)?;
    let (_, open) = collections::constructor(class, Builtin::PrintStream, STREAM, l)?;
    let exit = l.monitor(Lock::Exit);
    c.extend([
        W::GlobalGet(known),
        W::Call(l.monitor(Lock::Enter)),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::GlobalGet(known),
        W::LocalGet(0),
        W::Call(virtual_call(
            MAP,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(l.builtin_instance(OWNER)),
        W::LocalSet(1),
        W::StructNewDefault(buffer),
        W::LocalTee(2),
        W::Call(init),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(open),
        W::LocalGet(1),
        cast(class),
        W::LocalGet(0),
        set(class, NAME),
        W::LocalGet(1),
        cast(class),
        W::LocalGet(2),
        set(class, BYTES),
        W::LocalGet(1),
        W::GlobalGet(default),
        W::Call(virtual_call(OWNER, "setOutputStream", STREAM, l)?),
        W::GlobalGet(known),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::Drop,
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::GlobalGet(known),
        W::Call(exit),
        W::Throw(exceptions::TAG),
        W::End,
        W::GlobalGet(known),
        W::Call(exit),
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn parse<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let parse = l.call(
        class,
        &MethodRef {
            class: "java/lang/Integer".into(),
            name: "parseInt".into(),
            descriptor: "(Ljava/lang/String;)I".into(),
        },
        false,
    )?;
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(-1),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(virtual_call(Builtin::String, "length", "()I", l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(-1),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(c);
    c.extend([W::LocalGet(0), W::Call(parse), W::Return]);
    exceptions::close_catch(c);
    let root = l.object_constant(Builtin::Collections(collections::Class::Locale), "ROOT");
    c.extend([
        W::LocalTee(1),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::NumberFormatException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(0),
        W::Call(l.initialize(root.owner)),
        W::GlobalGet(root.index),
        W::Call(virtual_call(
            Builtin::String,
            "toUpperCase",
            "(Ljava/util/Locale;)Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(1),
    ]);
    let prefix = virtual_call(Builtin::String, "startsWith", "(Ljava/lang/String;)Z", l)?;
    for (name, n) in [("SILENT", 0), ("BRIEF", 10), ("VERBOSE", 20)] {
        c.extend([
            W::Call(word(name, l)),
            W::LocalGet(1),
            W::Call(prefix),
            W::If(BlockType::Empty),
            W::I32Const(n),
            W::Return,
            W::End,
        ]);
    }
    c.push(W::I32Const(-1));
    Ok(vec![PAYLOAD])
}

pub(super) fn range<R: Read + Seek>(
    owner: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let bounds = l.exception(Builtin::ArrayIndexOutOfBoundsException);
    let bytes = l.classes.load("[B")?;
    c.extend([
        W::LocalGet(3),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(bounds));
    c.extend([
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    nonnull(1, l, c);
    arrays::check_index(1, 2, bounds, c);
    c.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        cast(bytes),
        W::LocalGet(2),
        W::ArrayGetS(bytes),
        W::Call(virtual_call(owner, "write", "(I)V", l)?),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(2),
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(3),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn byte<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (write, _) = l.special_call(
        class,
        &MethodRef {
            class: Builtin::PrintStream.name().into(),
            name: "write".into(),
            descriptor: "(I)V".into(),
        },
        false,
    )?;
    let enter = l.monitor(Lock::Enter);
    let exit = l.monitor(Lock::Exit);
    c.extend([
        W::LocalGet(1),
        W::I32Const(10),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(write),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(enter),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(c);
    field(class, DEST, 0, c);
    c.push(W::LocalSet(2));
    nonnull(2, l, c);
    c.extend([W::LocalGet(2), W::Call(enter), W::Block(BlockType::Empty)]);
    exceptions::open_catch(c);
    let (date, init) = collections::constructor(class, Builtin::Date, EMPTY, l)?;
    c.extend([
        W::StructNewDefault(date),
        W::LocalTee(3),
        W::Call(init),
        W::LocalGet(3),
        W::Call(virtual_call(Builtin::Date, "toString", STR, l)?),
        W::Call(word(":", l)),
    ]);
    field(class, NAME, 0, c);
    c.extend([
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("null", l)),
        W::Else,
        W::LocalGet(3),
        W::End,
        W::Call(word(":", l)),
        W::Call(l.current_thread()),
        W::Call(virtual_call(Builtin::Thread, "getName", STR, l)?),
        W::Call(word(":", l)),
        W::Call(l.concatenate_strings(6)),
        W::Call(virtual_call(Builtin::String, "getBytes", "()[B", l)?),
        W::LocalSet(3),
    ]);
    let flush = virtual_call(Builtin::OutputStream, "flush", EMPTY, l)?;
    let bytes = l.classes.load("[B")?;
    c.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::I32Const(0),
        W::LocalGet(3),
        cast(bytes),
        W::ArrayLen,
        W::Call(virtual_call(Builtin::OutputStream, "write", "([BII)V", l)?),
        W::LocalGet(2),
        W::Call(flush),
    ]);
    field(class, BYTES, 0, c);
    c.extend([
        W::LocalGet(2),
        W::Call(virtual_call(BUFFER, "writeTo", STREAM, l)?),
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::OutputStream, "write", "(I)V", l)?),
        W::LocalGet(2),
        W::Call(flush),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([W::LocalSet(4), W::End]);
    // Discard the completed line even when the target threw. Only IOException
    // becomes the sticky PrintStream error bit.
    field(class, BYTES, 0, c);
    c.extend([
        W::Call(virtual_call(BUFFER, "reset", EMPTY, l)?),
        W::LocalGet(2),
        W::Call(exit),
        W::LocalGet(4),
        W::RefIsNull,
        W::BrIf(2),
        W::LocalGet(4),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::IOException),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(
            l.virtual_call(
                class,
                &MethodRef {
                    class: OWNER.name().into(),
                    name: "setError".into(),
                    descriptor: EMPTY.into(),
                },
                false,
            )?
            .0,
        ),
        W::Br(3),
        W::End,
        W::LocalGet(4),
        W::Throw(exceptions::TAG),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalGet(0),
        W::Call(exit),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(0),
        W::Call(exit),
    ]);
    Ok(vec![PAYLOAD; 3])
}
