//! TIFF stream metadata is independent of individual image directories.
use super::*;
use crate::wasm::archive_runtime::image_storage::TIFF_LITTLE_ENDIAN;
use crate::wasm::bytecode::{
    collections,
    documents::{field, nonnull},
    exceptions,
    threads::store,
};

const FORMAT: &str = "javax_imageio_tiff_stream_1.0";
const BIG: &str = "BIG_ENDIAN";
const LITTLE: &str = "LITTLE_ENDIAN";
const TY: Builtin = Builtin::Desktop(TiffStreamMetadata);
const NODE: &str = "()Lorg/w3c/dom/Node;";
const STRING: &str = "()Ljava/lang/String;";
const MERGE: &str = "(Ljava/lang/String;Lorg/w3c/dom/Node;)V";

fn start<R: Read + Seek>(l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.extend([
        W::I32Const(0),
        literal(FORMAT, l),
        literal("javax.imageio.plugins.tiff.TIFFStreamMetadataFormat", l),
    ]);
    b.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 4));
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    if l.classes.target_release() < 9 {
        return Ok(());
    }
    field(class, 12, 0, b);
    b.extend([
        literal("tiff", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    field(class, 17, 0, b);
    b.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::Desktop(CodecReader),
            "open",
            "(Ljavax/imageio/ImageReader;)V",
            l,
        )?),
        W::LocalGet(0),
        cast(class),
    ]);
    start(l, b);
    field(class, 13, 0, b);
    b.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::I32Const(TIFF_LITTLE_ENDIAN),
        W::Call(l.import(Import::ImageReaderFrame)),
        W::LocalTee(1),
    ]);
    reader::check_result(1, l, b);
    b.extend([
        W::StructNew(l.builtin_instance(TY)),
        W::StructSet {
            struct_type_index: class,
            field_index: 17,
        },
        W::End,
    ]);
    field(class, 17, 0, b);
    b.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn tree<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let node = Builtin::by_name("javax/imageio/metadata/IIOMetadataNode").unwrap();
    let (ty, init) = collections::constructor(class, node, "(Ljava/lang/String;)V", l)?;
    for (slot, name) in [(2, FORMAT), (3, "ByteOrder")] {
        b.extend([
            W::StructNewDefault(ty),
            W::LocalTee(slot),
            literal(name, l),
            W::Call(init),
        ]);
    }
    b.extend([W::LocalGet(3), literal("value", l)]);
    field(class, 7, 0, b);
    b.extend([
        W::If(BlockType::Result(PAYLOAD)),
        literal(LITTLE, l),
        W::Else,
        literal(BIG, l),
        W::End,
        W::Call(virtual_call(
            node,
            "setAttribute",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            l,
        )?),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(virtual_call(
            node,
            "appendChild",
            "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::Drop,
        W::LocalGet(2),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD])
}

pub(super) fn merge<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let node = Builtin::by_name("org/w3c/dom/Node").unwrap();
    let map = Builtin::by_name("org/w3c/dom/NamedNodeMap").unwrap();
    let name = virtual_call(node, "getNodeName", STRING, l)?;
    nonnull(1, l, b);
    b.extend([
        W::LocalGet(1),
        literal(FORMAT, l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal("Not a recognized format!", l),
        b,
    );
    b.push(W::End);
    b.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::NullPointerException),
        literal("root == null!", l),
        b,
    );
    b.push(W::End);
    let invalid = |slot,
                   msg: &'static str,
                   l: &mut Linker<R>,
                   b: &mut Vec<W<'static>>|
     -> Result<()> {
        b.push(W::If(BlockType::Empty));
        super::super::tiff::directory::metadata::tree_error(class, slot, 5, literal(msg, l), l, b)?;
        b.push(W::End);
        Ok(())
    };
    b.extend([
        W::LocalGet(2),
        W::Call(name.clone()),
        literal(FORMAT, l),
        W::Call(l.string_equals()),
        W::I32Eqz,
    ]);
    invalid(2, "Root must be javax_imageio_tiff_stream_1.0", l, b)?;
    b.extend([
        W::LocalGet(2),
        W::Call(virtual_call(node, "getFirstChild", NODE, l)?),
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(3),
        W::Call(name),
        literal("ByteOrder", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::End,
    ]);
    invalid(3, "Root must have \"ByteOrder\" child", l, b)?;
    b.extend([
        W::LocalGet(3),
        W::Call(virtual_call(
            node,
            "getAttributes",
            "()Lorg/w3c/dom/NamedNodeMap;",
            l,
        )?),
        literal("value", l),
        W::Call(virtual_call(
            map,
            "getNamedItem",
            "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::LocalSet(4),
    ]);
    nonnull(4, l, b);
    b.extend([
        W::LocalGet(4),
        W::Call(virtual_call(node, "getNodeValue", STRING, l)?),
        W::LocalTee(4),
        W::RefIsNull,
    ]);
    invalid(3, "ByteOrder node must have a \"value\" attribute", l, b)?;
    b.extend([
        W::LocalGet(4),
        literal(LITTLE, l),
        W::Call(l.string_equals()),
        W::LocalTee(6),
        W::LocalGet(4),
        literal(BIG, l),
        W::Call(l.string_equals()),
        W::I32Or,
        W::I32Eqz,
    ]);
    invalid(3, "Incorrect value for ByteOrder \"value\" attribute", l, b)?;
    store(class, 0, 7, W::LocalGet(6), b);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) const CONVERT: &str = "(Ljavax/imageio/metadata/IIOMetadata;Ljavax/imageio/ImageWriteParam;)Ljavax/imageio/metadata/IIOMetadata;";

pub(super) fn writer<R: Read + Seek>(
    class: u32,
    convert: bool,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if l.classes.target_release() < 9 {
        b.push(W::RefNull(NULL_REF));
        return Ok(vec![]);
    }
    field(class, 8, 0, b);
    b.extend([
        literal("tiff", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    if !convert {
        start(l, b);
        b.extend([W::I32Const(0), W::StructNew(l.builtin_instance(TY))]);
        return Ok(vec![]);
    }
    b.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::NullPointerException),
        literal("inData == null!", l),
        b,
    );
    b.push(W::End);
    let ty = l.classes.load_builtin(TY);
    b.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::If(BlockType::Empty),
    ]);
    start(l, b);
    field(ty, 7, 1, b);
    b.extend([W::StructNew(l.builtin_instance(TY)), W::Return, W::End]);
    let meta = Builtin::by_name("javax/imageio/metadata/IIOMetadata").unwrap();
    let names = l.classes.load("[Ljava/lang/String;")?;
    b.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            meta,
            "getMetadataFormatNames",
            "()[Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(3),
    ]);
    nonnull(3, l, b);
    b.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(4),
        W::LocalGet(3),
        cast(names),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        literal(FORMAT, l),
        W::LocalGet(3),
        cast(names),
        W::LocalGet(4),
        W::ArrayGet(names),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    start(l, b);
    b.extend([
        W::I32Const(0),
        W::StructNew(l.builtin_instance(TY)),
        W::LocalSet(5),
    ]);
    exceptions::open_catch(b);
    b.extend([
        W::LocalGet(5),
        literal(FORMAT, l),
        W::LocalGet(1),
        literal(FORMAT, l),
        W::Call(virtual_call(
            meta,
            "getAsTree",
            "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::Call(virtual_call(TY, "mergeTree", MERGE, l)?),
        W::LocalGet(5),
        W::Return,
    ]);
    exceptions::close_catch(b);
    let bad = l
        .classes
        .load_builtin(Builtin::by_name("javax/imageio/metadata/IIOInvalidTreeException").unwrap());
    b.extend([
        W::LocalTee(5),
        W::RefTestNonNull(HeapType::Concrete(bad)),
        W::BrIf(2),
        W::LocalGet(5),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(4),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(4),
        W::Br(0),
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

// Convert a foreign tree once, before extracting the byte order. With no
// stream metadata the encoder still uses the allocation-free default.
pub(super) fn prepare<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    if l.classes.target_release() < 9 {
        return Ok(());
    }
    let writer = Builtin::Desktop(CodecWriter);
    let ty = l.classes.load_builtin(TY);
    field(class, 8, 0, b);
    b.extend([
        literal("tiff", l),
        W::Call(l.string_equals()),
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(3),
        W::Call(virtual_call(writer, "convertStreamMetadata", CONVERT, l)?),
        W::LocalSet(1),
        W::End,
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            writer,
            "getDefaultWriteParam",
            "()Ljavax/imageio/ImageWriteParam;",
            l,
        )?),
        W::LocalSet(3),
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn option<R: Read + Seek>(l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    let ty = l.classes.load_builtin(TY);
    b.extend([
        W::LocalGet(6),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
    ]);
    field(ty, 7, 6, b);
    b.extend([W::I32Sub, W::Else, W::I32Const(0), W::End]);
}
