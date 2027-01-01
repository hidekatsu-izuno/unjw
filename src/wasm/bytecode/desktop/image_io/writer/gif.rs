//! Pass immutable GIF reader headers directly to the encoder. Only custom
//! metadata needs a guest DOM traversal to merge native and standard fields.
use super::*;
use crate::wasm::bytecode::exceptions;

const NATIVE: &str = "javax_imageio_gif_image_1.0";
const STREAM_NATIVE: &str = "javax_imageio_gif_stream_1.0";
const STANDARD: &str = "javax_imageio_1.0";
const STRING: &str = "()Ljava/lang/String;";
const NODE: &str = "()Lorg/w3c/dom/Node;";

// Locals of CodecWriter.write. Slot 5 carries codec-specific metadata.
const META: u32 = 4;
pub(super) const MODE: u32 = 6;
const ITEM: u32 = 7;
const FORMAT: u32 = 8;
const INDEX: u32 = 9;
const DEPTH: u32 = 10;
const COUNT: u32 = 11;
const CHILD: u32 = 12;
const PARENT: u32 = 13;
const GROUP: u32 = 14;
const STATE: u32 = 15;
const STREAM: u32 = 16;

pub(super) fn hint<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    let meta = Builtin::by_name("javax/imageio/metadata/IIOMetadata").unwrap();
    let node = Builtin::by_name("org/w3c/dom/Node").unwrap();

    let stream = l.builtin_instance(Builtin::Desktop(GifStreamMetadata));
    let strings = l.classes.load("[Ljava/lang/String;")?;
    let name = virtual_call(node, "getNodeName", STRING, l)?;
    let first = virtual_call(node, "getFirstChild", NODE, l)?;
    let next = virtual_call(node, "getNextSibling", NODE, l)?;
    let attributes = virtual_call(node, "getAttributes", "()Lorg/w3c/dom/NamedNodeMap;", l)?;
    b.extend([
        W::I32Const(3),
        W::LocalSet(MODE),
        W::Block(BlockType::Empty),
    ]);
    field(class, 8, 0, b);
    b.extend([
        literal("gif", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // GIF writes one palette index. Only the identity selection is valid.
    field(
        l.classes.load_builtin(Builtin::Desktop(ImageWriteParam)),
        5,
        3,
        b,
    );
    let ints = l.classes.load("[I")?;
    b.extend([
        W::LocalTee(ITEM),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ITEM),
        cast(ints),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(ITEM),
        cast(ints),
        W::I32Const(0),
        W::ArrayGet(ints),
        W::Else,
        W::I32Const(1),
        W::End,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal("Cannot sub-band image!", l),
        b,
    );
    b.extend([
        W::End,
        W::End,
        W::End,
        // Merge a custom stream first, then the frame, using one DOM walker.
        // Immutable stream snapshots already have a host header in field 7.
        W::LocalGet(1),
        W::RefIsNull,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stream)),
        W::I32Or,
        W::I32Eqz,
        W::LocalSet(STREAM),
        W::Loop(BlockType::Empty),
        W::LocalGet(STREAM),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalSet(META),
        literal(STREAM_NATIVE, l),
        W::LocalSet(FORMAT),
        W::Else,
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::ImageSpi(Spi::IIOImage),
            "getMetadata",
            "()Ljavax/imageio/metadata/IIOMetadata;",
            l,
        )?),
        W::LocalTee(META),
        W::RefIsNull,
        W::BrIf(2),
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            WRITER,
            "getDefaultWriteParam",
            "()Ljavax/imageio/ImageWriteParam;",
            l,
        )?),
        W::LocalSet(3),
        W::End,
    ]);
    // Avoid building and scanning a DOM for immutable reader metadata.
    let gif = l.classes.load_builtin(Builtin::Desktop(GifImageMetadata));
    b.extend([
        W::LocalGet(META),
        W::RefTestNonNull(HeapType::Concrete(gif)),
        W::If(BlockType::Empty),
        W::LocalGet(META),
        W::LocalSet(5),
    ]);
    field(gif, 8, META, b);
    b.extend([
        W::LocalSet(MODE),
        W::Br(3),
        W::End,
        literal(NATIVE, l),
        W::LocalSet(FORMAT),
        W::End,
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::RefNull(RefType::EXTERNREF.heap_type),
        W::LocalSet(STATE),
        W::Block(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::LocalGet(FORMAT),
        W::LocalGet(META),
        W::Call(virtual_call(
            meta,
            "getNativeMetadataFormatName",
            STRING,
            l,
        )?),
        W::Call(l.string_equals()),
        W::BrIf(0),
        W::LocalGet(META),
        W::Call(virtual_call(
            meta,
            "getExtraMetadataFormatNames",
            "()[Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(ITEM),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(ITEM),
        cast(strings),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(FORMAT),
        W::LocalGet(ITEM),
        cast(strings),
        W::LocalGet(INDEX),
        W::ArrayGet(strings),
        W::Call(l.string_equals()),
        W::BrIf(3),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::LocalGet(META),
        W::Call(virtual_call(
            meta,
            "isStandardMetadataFormatSupported",
            "()Z",
            l,
        )?),
        W::I32Eqz,
        W::BrIf(1),
        literal(STANDARD, l),
        W::LocalSet(FORMAT),
        W::End,
        W::LocalGet(META),
        W::LocalGet(FORMAT),
        W::Call(virtual_call(
            meta,
            "getAsTree",
            "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::LocalTee(ITEM),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(FORMAT),
        W::LocalGet(ITEM),
        W::Call(name),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(FORMAT),
        literal(STANDARD, l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::LocalGet(STREAM),
        W::I32Const(1),
        W::I32Shl,
        W::I32Or,
        W::I32Const(l.classes.target_release() as i32),
        W::Call(l.import(Import::ImageGifStart)),
        W::LocalSet(STATE),
        W::LocalGet(ITEM),
        W::Call(first),
        W::LocalSet(META),
        W::I32Const(1),
        W::LocalSet(DEPTH),
    ]);
    // The GIF native and standard trees have at most three relevant levels.
    // Traverse iteratively so neither guest nor host recurses on application nodes.
    let map = Builtin::by_name("org/w3c/dom/NamedNodeMap").unwrap();
    let length = virtual_call(map, "getLength", "()I", l)?;
    let item = virtual_call(map, "item", "(I)Lorg/w3c/dom/Node;", l)?;
    let value = virtual_call(node, "getNodeValue", STRING, l)?;
    let metadata_node = Builtin::by_name("javax/imageio/metadata/IIOMetadataNode").unwrap();
    let ty = l.classes.load_builtin(metadata_node);
    let user = virtual_call(metadata_node, "getUserObject", "()Ljava/lang/Object;", l)?;
    let bytes = l.classes.load("[B")?;
    b.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(META),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(DEPTH),
        W::I32Const(1),
        W::I32Eq,
        W::BrIf(2),
        W::LocalGet(DEPTH),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(DEPTH),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(PARENT),
        W::Else,
        W::LocalGet(GROUP),
        W::End,
        W::Call(next),
        W::LocalSet(META),
        W::Br(1),
        W::End,
        W::LocalGet(META),
        W::Call(attributes),
        W::LocalTee(ITEM),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(ITEM),
        W::Call(length),
        W::End,
        // No GIF element has more than nine attributes. Reject impossible
        // array sizes before computing the name/value pair count.
        W::LocalTee(COUNT),
        W::I32Const(i32::MAX / 2),
        W::I32GtU,
        W::BrIf(1),
        W::LocalGet(COUNT),
        W::I32Const(2),
        W::I32Mul,
        W::I32Const(1),
        W::I32Add,
        W::ArrayNewDefault(strings),
        W::LocalTee(FORMAT),
        cast(strings),
        W::I32Const(0),
        W::LocalGet(META),
        W::Call(name),
        W::ArraySet(strings),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ITEM),
        W::LocalGet(INDEX),
        W::Call(item),
        W::LocalTee(CHILD),
        W::RefIsNull,
        W::BrIf(3),
    ]);
    for (offset, getter) in [(1, name), (2, value)] {
        b.extend([
            W::LocalGet(FORMAT),
            cast(strings),
            W::LocalGet(INDEX),
            W::I32Const(2),
            W::I32Mul,
            W::I32Const(offset),
            W::I32Add,
            W::LocalGet(CHILD),
            W::Call(getter),
            W::ArraySet(strings),
        ]);
    }
    b.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(STATE),
        W::RefAsNonNull,
        W::LocalGet(DEPTH),
        W::LocalGet(FORMAT),
        cast(strings),
        W::LocalGet(FORMAT),
        cast(strings),
        W::I32Const(0),
        W::ArrayGet(strings),
        literal("ApplicationExtension", l),
        W::Call(l.string_equals()),
        W::LocalGet(META),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::I32And,
        W::If(BlockType::Result(ValType::Ref(RefType::ARRAYREF))),
        W::LocalGet(META),
        W::Call(user),
        W::LocalTee(CHILD),
        W::RefTestNonNull(HeapType::Concrete(bytes)),
        W::If(BlockType::Result(ValType::Ref(RefType::ARRAYREF))),
        W::LocalGet(CHILD),
        cast(bytes),
        W::Else,
        W::RefNull(RefType::ARRAYREF.heap_type),
        W::End,
        W::Else,
        W::RefNull(RefType::ARRAYREF.heap_type),
        W::End,
        W::Call(l.import(Import::ImageGifMerge)),
        W::LocalTee(INDEX),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(DEPTH),
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(META),
        W::LocalSet(PARENT),
        W::Else,
        W::LocalGet(META),
        W::LocalSet(GROUP),
        W::End,
        W::LocalGet(DEPTH),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(DEPTH),
        W::LocalGet(META),
        W::Call(first),
        W::LocalSet(META),
        W::Else,
        W::LocalGet(INDEX),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(META),
        W::Else,
        W::LocalGet(META),
        W::Call(next),
        W::LocalSet(META),
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::End,
        // Skip an unrecognized stream format, keeping the normal defaults.
        W::LocalGet(STREAM),
        W::LocalGet(STATE),
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(STREAM),
        W::Br(1),
        W::End,
        W::LocalGet(STATE),
        W::Call(l.import(Import::ImageGifFinish)),
        W::LocalSet(INDEX),
        W::LocalSet(STATE),
        W::LocalGet(INDEX),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_detail(
        l.exception(Builtin::IOException),
        [
            literal("Bad palette length: ", l),
            W::I32Const(0),
            W::LocalGet(INDEX),
            W::I32Sub,
            W::Call(static_call(
                class,
                Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Int),
                "toString",
                "(I)Ljava/lang/String;",
                l,
            )?),
            literal("!", l),
            W::Call(l.concatenate_strings(3)),
        ],
        b,
    );
    b.extend([
        W::End,
        W::LocalGet(STREAM),
        W::If(BlockType::Empty),
        W::StructNewDefault(stream),
        W::LocalTee(1),
        cast(stream),
        W::LocalGet(STATE),
        W::StructSet {
            struct_type_index: stream,
            field_index: 7,
        },
        W::I32Const(0),
        W::LocalSet(STREAM),
        W::Br(1),
        W::End,
        W::StructNewDefault(l.builtin_instance(Builtin::Desktop(GifImageMetadata))),
        W::LocalTee(5),
        cast(gif),
        W::LocalGet(STATE),
        W::LocalGet(INDEX),
        W::LocalSet(MODE),
        W::StructSet {
            struct_type_index: gif,
            field_index: 7,
        },
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::desktop::image_io) fn output_metadata<R: Read + Seek>(
    target: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) {
    let stream = l.classes.load_builtin(Builtin::Desktop(GifStreamMetadata));
    let image = l.classes.load_builtin(Builtin::Desktop(GifImageMetadata));
    b.extend([
        W::LocalGet(1),
        literal("gif", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(6),
        W::RefTestNonNull(HeapType::Concrete(stream)),
        W::LocalGet(4),
        W::RefTestNonNull(HeapType::Concrete(image)),
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    for (slot, ty) in [(6, stream), (4, image)] {
        b.extend([
            W::LocalGet(slot),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
        ]);
        field(ty, 7, slot, b);
        b.extend([W::Else, W::RefNull(RefType::EXTERNREF.heap_type), W::End]);
    }
    b.extend([
        W::Call(l.import(Import::ImageGifOutput)),
        W::LocalSet(target),
        W::End,
        W::End,
    ]);
}

// Extension sections use their GIF label byte.
const HEADER: i32 = 256;
const DESCRIPTOR: i32 = 257;

// Only the GIF header, extension and descriptor have section-specific
// exceptions. Payload failures propagate the stream's original exception.
pub(in crate::wasm::bytecode::desktop::image_io) fn write_stream<R: Read + Seek>(
    output: Builtin,
    bytes: u32,
    offset: u32,
    end: u32,
    section: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = l.classes.load("[B")?;
    let write = virtual_call(output, "write", "([BII)V", l)?;
    b.extend([
        W::I32Const(0),
        W::LocalSet(section),
        W::LocalGet(1),
        literal("gif", l),
        W::Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(offset),
    ]);
    // The encoder has already checked the structure. Keep each section
    // separate so an IOException identifies the extension being written.
    let byte = |slot, delta| {
        [
            W::LocalGet(bytes),
            cast(array),
            W::LocalGet(slot),
            W::I32Const(delta),
            W::I32Add,
            W::ArrayGetU(array),
        ]
    };
    let emit = |b: &mut Vec<W<'static>>| {
        b.extend([
            W::LocalGet(2),
            W::LocalGet(bytes),
            W::LocalGet(offset),
            W::LocalGet(end),
            W::LocalGet(offset),
            W::I32Sub,
            W::Call(write),
            W::LocalGet(end),
            W::LocalSet(offset),
        ]);
    };
    let with_palette = |len, flags, b: &mut Vec<W<'static>>| {
        b.extend([
            W::LocalGet(offset),
            W::I32Const(len),
            W::I32Add,
            W::LocalSet(end),
        ]);
        b.extend(byte(offset, flags));
        b.extend([
            W::I32Const(128),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(end),
            W::I32Const(6),
        ]);
        b.extend(byte(offset, flags));
        b.extend([
            W::I32Const(7),
            W::I32And,
            W::I32Shl,
            W::I32Add,
            W::LocalSet(end),
            W::End,
        ]);
    };
    b.extend([W::I32Const(HEADER), W::LocalSet(section)]);
    with_palette(13, 10, b);
    emit(b);
    b.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    b.extend(byte(offset, 0));
    b.extend([W::I32Const(0x21), W::I32Ne, W::BrIf(1)]);
    b.extend(byte(offset, 1));
    b.extend([
        W::LocalSet(section),
        W::LocalGet(offset),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(end),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    b.extend(byte(end, 0));
    b.extend([W::I32Eqz, W::BrIf(1), W::LocalGet(end)]);
    b.extend(byte(end, 0));
    b.extend([
        W::I32Add,
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(end),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(end),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(end),
    ]);
    emit(b);
    b.extend([W::Br(0), W::End, W::End]);
    b.extend([W::I32Const(DESCRIPTOR), W::LocalSet(section)]);
    with_palette(10, 9, b);
    emit(b);
    b.extend([
        W::I32Const(0),
        W::LocalSet(section),
        W::LocalGet(2),
        W::LocalGet(bytes),
        W::LocalGet(offset),
        W::LocalGet(bytes),
        cast(array),
        W::ArrayLen,
        W::LocalGet(offset),
        W::I32Sub,
        W::Call(write),
        W::Else,
        W::LocalGet(2),
        W::LocalGet(bytes),
        W::Call(virtual_call(output, "write", "([B)V", l)?),
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::desktop::image_io) fn wrap_failure<R: Read + Seek>(
    section: u32,
    cause: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) {
    for (part, message) in [
        (HEADER, "I/O error writing header!"),
        (0xf9, "I/O error writing Graphic Control Extension!"),
        (0x01, "I/O error writing Plain Text Extension!"),
        (0xff, "I/O error writing Application Extension!"),
        (0xfe, "I/O error writing Comment Extension!"),
        (DESCRIPTOR, "I/O error writing Image Descriptor!"),
    ] {
        b.extend([
            W::LocalGet(section),
            W::I32Const(part),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        b.extend(exceptions::new_throwable(
            l.exception(IO_ERROR),
            W::LocalGet(cause),
            literal(message, l),
            true,
        ));
        b.extend([W::Throw(exceptions::TAG), W::End]);
    }
}
