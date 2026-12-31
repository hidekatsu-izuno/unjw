//! Stream metadata is shared until setInput/reset. Each image request has
//! its own snapshot, and each getAsTree call builds independent Java nodes.
use super::*;
use crate::wasm::bytecode::{
    collections,
    documents::{field, nonnull},
    threads::store,
};
const EXT: ValType = ValType::Ref(RefType::EXTERNREF);
const INT: ValType = ValType::I32;

pub(super) fn snapshot<R: Read + Seek>(
    stream: bool,
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, 12, 0, b);
    b.extend([
        literal("gif", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    let (metadata, name, factory) = if stream {
        field(class, 17, 0, b);
        b.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        field(class, 17, 0, b);
        b.extend([W::Return, W::End]);
        (
            GifStreamMetadata,
            "javax_imageio_gif_stream_1.0",
            "com.sun.imageio.plugins.gif.GIFStreamMetadataFormat",
        )
    } else {
        b.push(W::LocalGet(1));
        field(class, 4, 0, b);
        b.extend([W::I32LtS, W::If(BlockType::Empty)]);
        throw(
            Builtin::by_name("java/lang/IndexOutOfBoundsException").unwrap(),
            l,
            b,
        );
        b.push(W::End);
        (
            GifImageMetadata,
            "javax_imageio_gif_image_1.0",
            "com.sun.imageio.plugins.gif.GIFImageMetadataFormat",
        )
    };
    b.extend([
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::Desktop(CodecReader),
            "open",
            "(Ljavax/imageio/ImageReader;)V",
            l,
        )?),
    ]);
    if !stream {
        field(class, 2, 0, b);
        b.push(W::If(BlockType::Empty));
        store(class, 0, 4, W::LocalGet(1), b);
        b.push(W::End);
    }
    let status = if stream { 1 } else { 3 };
    if stream {
        b.extend([W::LocalGet(0), cast(class)]);
    }
    b.extend([W::I32Const(1), literal(name, l), literal(factory, l)]);
    b.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 4));
    field(class, 13, 0, b);
    b.extend([
        W::RefAsNonNull,
        if stream {
            W::I32Const(-1)
        } else {
            W::LocalGet(1)
        },
    ]);
    if l.classes.target_release() == 17 {
        b.push(W::I32Const(0));
    } else {
        field(class, 3, 0, b);
    }
    b.extend([
        W::Call(l.import(Import::ImageGifHeader)),
        W::LocalSet(status),
    ]);
    reader::check_result(status, l, b);
    if !stream {
        // On success the status carries the interlace bit for ImageWriter.
        b.push(W::LocalGet(status));
    }
    b.push(W::StructNew(l.builtin_instance(Builtin::Desktop(metadata))));
    if stream {
        b.push(W::StructSet {
            struct_type_index: class,
            field_index: 17,
        });
        field(class, 17, 0, b);
    }
    b.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn tree<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ROOT: u32 = 2;
    const CURRENT: u32 = 3;
    const CHILD: u32 = 4;
    const NAME: u32 = 5;
    const VALUE: u32 = 6;
    const BYTES: u32 = 7;
    const TREE: u32 = 8;
    const COUNT: u32 = 9;
    const INDEX: u32 = 10;
    const OP: u32 = 11;
    let node = Builtin::by_name("javax/imageio/metadata/IIOMetadataNode").unwrap();
    let (ty, init) = collections::constructor(class, node, "(Ljava/lang/String;)V", l)?;
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let string = l.runtime_string();
    nonnull(1, l, b);
    b.extend([
        W::LocalGet(1),
        literal("javax_imageio_1.0", l),
        W::Call(l.string_equals()),
        W::LocalTee(OP),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    field(class, 1, 0, b);
    b.extend([
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, l, b);
    b.extend([W::End, W::End]);
    field(class, 7, 0, b);
    b.extend([
        W::RefAsNonNull,
        W::LocalGet(OP),
        W::Call(l.import(Import::ImageGifTree)),
        W::LocalSet(COUNT),
        W::LocalSet(TREE),
        W::StructNewDefault(ty),
        W::LocalTee(ROOT),
        W::LocalTee(CURRENT),
        W::LocalGet(1),
        W::Call(init),
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::LocalSet(BYTES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(TREE),
        W::RefAsNonNull,
        W::LocalGet(INDEX),
    ]);
    b.extend(standard::text(1, string, chars));
    b.extend([
        W::LocalGet(BYTES),
        cast(bytes),
        W::Call(l.import(Import::ImageMetadataStep)),
        W::LocalSet(VALUE),
        W::LocalSet(NAME),
        W::LocalSet(OP),
        W::LocalGet(OP),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::StructNewDefault(ty),
        W::LocalTee(CHILD),
        W::LocalGet(NAME),
        cast(chars),
        W::StructNew(string),
        W::Call(init),
        W::LocalGet(CURRENT),
        W::LocalGet(CHILD),
        W::Call(virtual_call(
            node,
            "appendChild",
            "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::LocalSet(CURRENT),
        W::Else,
        W::LocalGet(OP),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(CURRENT),
        W::LocalGet(NAME),
        cast(chars),
        W::StructNew(string),
        W::LocalGet(VALUE),
        cast(chars),
        W::StructNew(string),
        W::Call(virtual_call(
            node,
            "setAttribute",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            l,
        )?),
        W::Else,
        W::LocalGet(OP),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(CURRENT),
        W::LocalGet(NAME),
        W::Call(virtual_call(
            node,
            "setUserObject",
            "(Ljava/lang/Object;)V",
            l,
        )?),
        W::Else,
        W::LocalGet(CURRENT),
        W::Call(virtual_call(
            node,
            "getParentNode",
            "()Lorg/w3c/dom/Node;",
            l,
        )?),
        W::LocalSet(CURRENT),
        W::End,
        W::End,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(ROOT),
    ]);
    Ok(vec![
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, EXT, INT, INT, INT,
    ])
}
