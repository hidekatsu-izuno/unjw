//! PNG header metadata. Snapshot bounded color information without retaining pixels.
//! Each tree is detached, so changes to a returned node cannot change the reader.
use super::*;
use crate::wasm::archive_runtime::image_storage::{PNG_PIXELS_X, PNG_PIXELS_Y};
use crate::wasm::bytecode::{boxing::Primitive, collections, documents::field};
const NATIVE: &str = "javax_imageio_png_1.0";
const STANDARD: &str = "javax_imageio_1.0";
const META: Builtin = Builtin::Desktop(PngMetadata);
const ROOT: u32 = 2;
const GROUP: u32 = 3;
const ITEM: u32 = 4;
const DEPTH: u32 = 5;
const COLOR: u32 = 6;
const PASSES: u32 = 7;
const CHANNELS: u32 = 8;
const UNIT: u32 = 9;
const TABLE: u32 = 10;
const COLORS: u32 = 11;
const TRANSPARENCY: u32 = 12;
const INDEX: u32 = 13;
const ARGB: u32 = 14;
const ENTRY: u32 = 15;
const INDEX_ALPHA: u32 = 16;
const FIRST_ATTR: u32 = 17;

pub(super) fn wrap<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // In ignoreMetadata mode only indexed PNGs take the full header path.
    // Java 11 and newer still read a gray or RGB transparency key.
    field(class, 3, 0, b);
    b.extend([
        W::LocalGet(1),
        W::I32Const(0xff00),
        W::I32And,
        W::I32Const(3 << 8),
        W::I32Ne,
        W::I32And,
        W::LocalTee(3),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I32Const(0x00ffffff),
        W::I32And,
        W::LocalSet(1),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::I32Const(1),
        literal(NATIVE, l),
        literal("com.sun.imageio.plugins.png.PNGMetadataFormat", l),
    ]);
    for _ in 0..4 {
        b.push(W::RefNull(NULL_REF));
    }
    field(class, 14, 0, b);
    field(class, 15, 0, b);
    b.push(W::LocalGet(1));
    for axis in [PNG_PIXELS_X, PNG_PIXELS_Y] {
        b.extend([
            W::LocalGet(1),
            W::I32Const(24),
            W::I32ShrU,
            W::If(BlockType::Result(ValType::I32)),
        ]);
        field(class, 13, 0, b);
        b.extend([
            W::RefAsNonNull,
            W::I32Const(0),
            W::I32Const(axis),
            W::Call(l.import(Import::ImageReaderFrame)),
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
    }
    if l.classes.target_release() == 8 {
        b.extend([
            W::LocalGet(3),
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
        ]);
    }
    field(class, 13, 0, b);
    b.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::ArrayNewDefault(l.classes.load("[I")?),
        W::Call(l.import(Import::ImagePngColors)),
    ]);
    if l.classes.target_release() == 8 {
        b.push(W::End);
    }
    field(class, 13, 0, b);
    b.push(W::RefAsNonNull);
    field(class, 3, 0, b);
    b.extend([
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(Import::ImagePngTextOpen)),
        W::LocalSet(4),
        W::LocalSet(3),
        W::LocalTee(1),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, l, b);
    b.extend([
        W::End,
        W::LocalGet(1),
        W::LocalGet(3),
        W::LocalGet(4),
        W::StructNew(l.builtin_instance(META)),
        W::LocalTee(2),
        W::StructSet {
            struct_type_index: class,
            field_index: 17,
        },
        W::LocalGet(2),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32])
}

pub(super) fn tree<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let node = Builtin::by_name("javax/imageio/metadata/IIOMetadataNode").unwrap();
    let (ty, init) = collections::constructor(class, node, "(Ljava/lang/String;)V", l)?;
    let append = virtual_call(
        node,
        "appendChild",
        "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
        l,
    )?;
    let attr = virtual_call(
        node,
        "setAttribute",
        "(Ljava/lang/String;Ljava/lang/String;)V",
        l,
    )?;
    let number = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        l,
    )?;
    let create = |slot, label| {
        [
            W::StructNewDefault(ty),
            W::LocalTee(slot),
            label,
            W::Call(init),
        ]
    };
    let attach = |parent, child| {
        [
            W::LocalGet(parent),
            W::LocalGet(child),
            W::Call(append),
            W::Drop,
        ]
    };
    let condition = |local, value| [W::LocalGet(local), W::I32Const(value), W::I32Eq];
    let string_if = BlockType::Result(PAYLOAD);
    let equals = l.string_equals();
    field(class, 9, 0, b);
    b.extend([
        W::I32Const(255),
        W::I32And,
        W::Call(number),
        W::LocalSet(DEPTH),
    ]);
    field(class, 9, 0, b);
    b.extend([
        W::I32Const(8),
        W::I32ShrU,
        W::I32Const(255),
        W::I32And,
        W::LocalSet(COLOR),
    ]);
    field(class, 9, 0, b);
    b.extend([
        W::I32Const(16),
        W::I32ShrU,
        W::I32Const(1),
        W::I32And,
        W::LocalSet(PASSES),
    ]);
    field(class, 9, 0, b);
    b.extend([W::I32Const(24), W::I32ShrU, W::LocalSet(UNIT)]);
    let array = l.classes.load("[I")?;
    let sample = |index| {
        [
            W::LocalGet(TABLE),
            cast(array),
            W::I32Const(index),
            W::ArrayGet(array),
            W::Call(number),
        ]
    };
    field(class, 12, 0, b);
    b.extend([
        W::LocalTee(TABLE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TABLE),
        cast(array),
        W::ArrayLen,
        W::I32Const(4),
        W::I32Sub,
        W::LocalSet(COLORS),
        W::LocalGet(TABLE),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalTee(TRANSPARENCY),
        W::I32Const(0),
        W::I32GtU,
    ]);
    b.extend(condition(COLOR, 3));
    b.extend([W::I32And, W::LocalSet(INDEX_ALPHA), W::End]);

    // PLTE and the standard Palette include padding. Only the original
    // tRNS bytes belong in tRNS_Palette, even if the rest are opaque.
    let palette = |label, entry, parent, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        let alpha_only = label == "tRNS_Palette";
        let count = if alpha_only { TRANSPARENCY } else { COLORS };
        b.extend([W::LocalGet(count), W::If(BlockType::Empty)]);
        b.extend(create(ITEM, literal(label, l)));
        b.extend(attach(parent, ITEM));
        b.extend([
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Loop(BlockType::Empty),
            W::LocalGet(TABLE),
            cast(array),
            W::LocalGet(INDEX),
            W::I32Const(4),
            W::I32Add,
            W::ArrayGet(array),
            W::LocalSet(ARGB),
        ]);
        b.extend(create(ENTRY, literal(entry, l)));
        b.extend([
            W::LocalGet(ENTRY),
            literal("index", l),
            W::LocalGet(INDEX),
            W::Call(number),
            W::Call(attr),
        ]);
        for (key, shift) in [("red", 16), ("green", 8), ("blue", 0), ("alpha", 24)] {
            if (alpha_only && shift != 24) || (label == "PLTE" && shift == 24) {
                continue;
            }
            let optional = label == "Palette" && shift == 24;
            if optional {
                b.extend([W::LocalGet(INDEX_ALPHA), W::If(BlockType::Empty)]);
            }
            b.extend([
                W::LocalGet(ENTRY),
                literal(key, l),
                W::LocalGet(ARGB),
                W::I32Const(shift),
                W::I32ShrU,
                W::I32Const(255),
                W::I32And,
                W::Call(number),
                W::Call(attr),
            ]);
            if optional {
                b.push(W::End);
            }
        }
        b.extend(attach(ITEM, ENTRY));
        b.extend([
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(INDEX),
            W::LocalGet(count),
            W::I32LtU,
            W::BrIf(0),
            W::End,
            W::End,
        ]);
    };
    let chars = l.classes.load("[C")?;
    let text = |kind: u32, native: bool, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        let (name, tag) = [
            ("tEXt", "tEXtEntry"),
            ("iTXt", "iTXtEntry"),
            ("zTXt", "zTXtEntry"),
        ][kind as usize];
        field(class, 14 + kind, 0, b);
        b.push(W::If(BlockType::Empty));
        if native {
            b.extend(create(GROUP, literal(name, l)));
            b.extend(attach(ROOT, GROUP));
        }
        b.extend([
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Loop(BlockType::Empty),
        ]);
        b.extend(create(
            ITEM,
            literal(if native { tag } else { "TextEntry" }, l),
        ));
        // Positive columns are supplied by the shared host text decoder.
        let attrs: &[(&str, i32)] = match (native, kind) {
            (true, 0) => &[("keyword", 0), ("value", 1)],
            (true, 1) => &[
                ("keyword", 0),
                ("compressionFlag", 4),
                ("compressionMethod", -1),
                ("languageTag", 2),
                ("translatedKeyword", 3),
                ("text", 1),
            ],
            (true, _) => &[("keyword", 0), ("compressionMethod", -2), ("text", 1)],
            (false, 0) => &[
                ("keyword", 0),
                ("value", 1),
                ("encoding", -3),
                ("compression", -4),
            ],
            (false, 1) => &[
                ("keyword", 0),
                ("value", 1),
                ("language", 2),
                ("compression", 5),
            ],
            (false, _) => &[("keyword", 0), ("value", 1), ("compression", -5)],
        };
        for &(key, column) in attrs {
            b.extend([W::LocalGet(ITEM), literal(key, l)]);
            if column < 0 {
                b.push(literal(
                    ["0", "deflate", "ISO-8859-1", "none", "zip"][(-column - 1) as usize],
                    l,
                ));
            } else {
                field(class, 13, 0, b);
                b.extend([
                    W::RefAsNonNull,
                    W::I32Const(kind as i32),
                    W::LocalGet(INDEX),
                    W::I32Const(column),
                ]);
                // Reuse the format name's char array as a type witness.
                b.extend(standard::text(1, l.runtime_string(), chars));
                b.extend([
                    W::Call(l.import(Import::ImagePngTextValue)),
                    W::StructNew(l.runtime_string()),
                ]);
            }
            b.push(W::Call(attr));
        }
        b.extend(attach(GROUP, ITEM));
        b.extend([
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(INDEX),
        ]);
        field(class, 14 + kind, 0, b);
        b.extend([W::I32LtU, W::BrIf(0), W::End, W::End]);
    };
    use crate::wasm::archive_runtime::image_storage::png_fields;
    let load_fields = |kind: i32, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        field(class, 13, 0, b);
        b.extend([
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(0),
            W::Else,
        ]);
        field(class, 13, 0, b);
        b.extend([
            W::RefAsNonNull,
            W::I32Const(kind),
            W::Call(l.import(Import::ImagePngFields)),
        ]);
        for i in (0..8).rev() {
            b.push(W::LocalSet(FIRST_ATTR + i));
        }
        b.extend([W::End, W::If(BlockType::Empty)]);
    };
    let background = |native: bool, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        load_fields(png_fields::BACKGROUND, l, b);
        if native {
            b.extend(create(GROUP, literal("bKGD", l)));
            b.extend(attach(ROOT, GROUP));
        }
        let rgb = &["red", "green", "blue"][..];
        let nodes: &[(i32, &str, &[&str])] = if native {
            &[
                (0, "bKGD_Grayscale", &["gray"]),
                (2, "bKGD_RGB", rgb),
                (3, "bKGD_Palette", &["index"]),
            ]
        } else {
            &[
                (3, "BackgroundIndex", &["value"]),
                (-1, "BackgroundColor", rgb),
            ]
        };
        for &(kind, tag, names) in nodes {
            // The standard tree exposes gray and RGB through the same node.
            b.extend(condition(FIRST_ATTR + 3, if kind < 0 { 3 } else { kind }));
            if kind < 0 {
                b.push(W::I32Eqz);
            }
            b.push(W::If(BlockType::Empty));
            b.extend(create(ITEM, literal(tag, l)));
            for (i, name) in names.iter().enumerate() {
                b.extend([
                    W::LocalGet(ITEM),
                    literal(name, l),
                    W::LocalGet(FIRST_ATTR + i as u32),
                    W::Call(number),
                    W::Call(attr),
                ]);
            }
            b.extend(attach(GROUP, ITEM));
            b.push(W::End);
        }
        b.push(W::End);
    };
    let dates = |native: bool, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        field(class, 13, 0, b);
        b.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        if !native {
            b.extend([W::RefNull(NULL_REF), W::LocalSet(GROUP)]);
        }
        for creation in [false, true] {
            if creation && (native || l.classes.target_release() < 11) {
                continue;
            }
            load_fields(
                if creation {
                    png_fields::CREATED
                } else {
                    png_fields::MODIFIED
                },
                l,
                b,
            );
            if !native {
                b.extend([W::LocalGet(GROUP), W::RefIsNull, W::If(BlockType::Empty)]);
                b.extend(create(GROUP, literal("Document", l)));
                b.extend(attach(ROOT, GROUP));
                b.push(W::End);
            }
            let tag = if native {
                "tIME"
            } else if creation {
                "ImageCreationTime"
            } else {
                "ImageModificationTime"
            };
            b.extend(create(ITEM, literal(tag, l)));
            for (i, name) in ["year", "month", "day", "hour", "minute", "second"]
                .iter()
                .enumerate()
            {
                b.extend([
                    W::LocalGet(ITEM),
                    literal(name, l),
                    W::LocalGet(FIRST_ATTR + i as u32),
                    W::Call(number),
                    W::Call(attr),
                ]);
            }
            b.extend(attach(if native { ROOT } else { GROUP }, ITEM));
            b.push(W::End);
        }
        b.push(W::End);
    };
    b.extend(create(ROOT, W::LocalGet(1)));
    b.extend([
        literal(NATIVE, l),
        W::LocalGet(1),
        W::Call(equals),
        W::If(BlockType::Empty),
    ]);
    field(class, 9, 0, b);
    b.push(W::If(BlockType::Empty));
    b.extend(create(ITEM, literal("IHDR", l)));
    for (key, slot) in [("width", 7), ("height", 8)] {
        b.extend([W::LocalGet(ITEM), literal(key, l)]);
        field(class, slot, 0, b);
        b.extend([W::Call(number), W::Call(attr)]);
    }
    b.extend([
        W::LocalGet(ITEM),
        literal("bitDepth", l),
        W::LocalGet(DEPTH),
        W::Call(attr),
        W::LocalGet(ITEM),
        literal("colorType", l),
    ]);
    for (value, label) in [
        (0, "Grayscale"),
        (2, "RGB"),
        (3, "Palette"),
        (4, "GrayAlpha"),
    ] {
        b.extend(condition(COLOR, value));
        b.extend([W::If(string_if), literal(label, l), W::Else]);
    }
    b.push(literal("RGBAlpha", l));
    b.extend([W::End, W::End, W::End, W::End, W::Call(attr)]);
    for (key, value) in [
        ("compressionMethod", "deflate"),
        ("filterMethod", "adaptive"),
    ] {
        b.extend([
            W::LocalGet(ITEM),
            literal(key, l),
            literal(value, l),
            W::Call(attr),
        ]);
    }
    b.extend([
        W::LocalGet(ITEM),
        literal("interlaceMethod", l),
        W::LocalGet(PASSES),
        W::If(string_if),
        literal("adam7", l),
        W::Else,
        literal("none", l),
        W::End,
        W::Call(attr),
    ]);
    b.extend(attach(ROOT, ITEM));
    b.push(W::End);
    palette("PLTE", "PLTEEntry", ROOT, l, b);
    background(true, l, b);
    for (kind, tag, names) in [
        (
            png_fields::CHROMATICITY,
            "cHRM",
            &[
                "whitePointX",
                "whitePointY",
                "redX",
                "redY",
                "greenX",
                "greenY",
                "blueX",
                "blueY",
            ][..],
        ),
        (png_fields::GAMMA, "gAMA", &["value"][..]),
    ] {
        load_fields(kind, l, b);
        b.extend(create(ITEM, literal(tag, l)));
        for (i, name) in names.iter().enumerate() {
            b.extend([
                W::LocalGet(ITEM),
                literal(name, l),
                W::LocalGet(FIRST_ATTR + i as u32),
                W::Call(number),
                W::Call(attr),
            ]);
        }
        b.extend(attach(ROOT, ITEM));
        b.push(W::End);
    }
    let packet_name = |kind, key, index, l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        b.extend([W::LocalGet(ITEM), literal(key, l)]);
        field(class, 13, 0, b);
        b.extend([W::RefAsNonNull, W::I32Const(kind), index, W::I32Const(0)]);
        b.extend(standard::text(1, l.runtime_string(), chars));
        b.extend([
            W::Call(l.import(Import::ImagePngTextValue)),
            W::StructNew(l.runtime_string()),
            W::Call(attr),
        ]);
    };
    let palette_entries = |first: i32,
                           count_slot: u32,
                           entry: &str,
                           keys: &[&str],
                           l: &mut Linker<R>,
                           b: &mut Vec<W<'static>>| {
        let count = FIRST_ATTR + 7;
        b.extend([
            W::LocalGet(count_slot),
            W::LocalTee(count),
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Loop(BlockType::Empty),
        ]);
        field(class, 13, 0, b);
        b.extend([
            W::RefAsNonNull,
            W::I32Const(first),
            W::LocalGet(INDEX),
            if first < 0 { W::I32Sub } else { W::I32Add },
            W::Call(l.import(Import::ImagePngFields)),
        ]);
        let fields = keys.len() - 1;
        for _ in fields..8 {
            b.push(W::Drop);
        }
        for i in (0..fields).rev() {
            b.push(W::LocalSet(FIRST_ATTR + i as u32));
        }
        // The entry count came from this immutable, validated packet.
        b.push(W::Drop);
        b.extend(create(ENTRY, literal(entry, l)));
        for (i, key) in keys.iter().enumerate() {
            let slot = if i == 0 {
                INDEX
            } else {
                FIRST_ATTR + i as u32 - 1
            };
            b.extend([
                W::LocalGet(ENTRY),
                literal(key, l),
                W::LocalGet(slot),
                W::Call(number),
                W::Call(attr),
            ]);
        }
        b.extend(attach(ITEM, ENTRY));
        b.extend([
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(INDEX),
            W::LocalGet(count),
            W::I32LtU,
            W::BrIf(0),
            W::End,
            W::End,
            W::End,
        ]);
    };
    load_fields(png_fields::HISTOGRAM, l, b);
    b.extend(create(ITEM, literal("hIST", l)));
    b.extend(attach(ROOT, ITEM));
    palette_entries(
        png_fields::FIRST_HISTOGRAM_ENTRY,
        FIRST_ATTR,
        "hISTEntry",
        &["index", "value"],
        l,
        b,
    );
    load_fields(png_fields::PROFILE, l, b);
    b.extend(create(ITEM, literal("iCCP", l)));
    packet_name(png_fields::PROFILE, "profileName", W::I32Const(0), l, b);
    b.extend([
        W::LocalGet(ITEM),
        literal("compressionMethod", l),
        literal("deflate", l),
        W::Call(attr),
        W::LocalGet(ITEM),
    ]);
    let packet_value = |kind, index, l: &mut Linker<R>, b: &mut Vec<W<'static>>| -> Result<()> {
        field(class, 13, 0, b);
        b.extend([
            W::RefAsNonNull,
            W::I32Const(kind),
            index,
            W::I32Const(1),
            W::I32Const(0),
            W::ArrayNewDefault(l.classes.load("[B")?),
            W::Call(l.import(Import::ImagePngTextValue)),
            W::Call(virtual_call(
                node,
                "setUserObject",
                "(Ljava/lang/Object;)V",
                l,
            )?),
        ]);
        Ok(())
    };
    packet_value(png_fields::PROFILE, W::I32Const(0), l, b)?;
    b.extend(attach(ROOT, ITEM));
    b.push(W::End);
    text(1, true, l, b);
    b.extend([W::LocalGet(UNIT), W::If(BlockType::Empty)]);
    b.extend(create(ITEM, literal("pHYs", l)));
    for (key, slot) in [("pixelsPerUnitXAxis", 10), ("pixelsPerUnitYAxis", 11)] {
        b.extend([W::LocalGet(ITEM), literal(key, l)]);
        field(class, slot, 0, b);
        b.extend([W::Call(number), W::Call(attr)]);
    }
    b.extend([W::LocalGet(ITEM), literal("unitSpecifier", l)]);
    b.extend(condition(UNIT, 2));
    b.extend([
        W::If(string_if),
        literal("meter", l),
        W::Else,
        literal("unknown", l),
        W::End,
        W::Call(attr),
    ]);
    b.extend(attach(ROOT, ITEM));
    b.push(W::End);
    load_fields(png_fields::SIGNIFICANT_BITS, l, b);
    b.extend(create(GROUP, literal("sBIT", l)));
    b.extend(attach(ROOT, GROUP));
    for (color, name, components) in [
        (0, "sBIT_Grayscale", &["gray"][..]),
        (2, "sBIT_RGB", &["red", "green", "blue"][..]),
        (3, "sBIT_Palette", &["red", "green", "blue"][..]),
        (4, "sBIT_GrayAlpha", &["gray", "alpha"][..]),
        (6, "sBIT_RGBAlpha", &["red", "green", "blue", "alpha"][..]),
    ] {
        b.extend(condition(COLOR, color));
        b.push(W::If(BlockType::Empty));
        b.extend(create(ITEM, literal(name, l)));
        for (i, component) in components.iter().enumerate() {
            b.extend([
                W::LocalGet(ITEM),
                literal(component, l),
                W::LocalGet(FIRST_ATTR + i as u32),
                W::Call(number),
                W::Call(attr),
            ]);
        }
        b.extend(attach(GROUP, ITEM));
        b.push(W::End);
    }
    b.push(W::End);
    load_fields(png_fields::SUGGESTED, l, b);
    b.extend(create(ITEM, literal("sPLT", l)));
    b.extend(attach(ROOT, ITEM));
    packet_name(png_fields::SUGGESTED, "name", W::I32Const(0), l, b);
    b.extend([
        W::LocalGet(ITEM),
        literal("sampleDepth", l),
        W::LocalGet(FIRST_ATTR),
        W::Call(number),
        W::Call(attr),
    ]);
    palette_entries(
        png_fields::FIRST_SUGGESTED_ENTRY,
        FIRST_ATTR + 1,
        "sPLTEntry",
        &["index", "red", "green", "blue", "alpha", "frequency"],
        l,
        b,
    );
    load_fields(png_fields::INTENT, l, b);
    b.extend(create(ITEM, literal("sRGB", l)));
    b.extend([W::LocalGet(ITEM), literal("renderingIntent", l)]);
    for (value, name) in ["Perceptual", "Relative colorimetric", "Saturation"]
        .iter()
        .enumerate()
    {
        b.extend(condition(FIRST_ATTR, value as i32));
        b.extend([W::If(string_if), literal(name, l), W::Else]);
    }
    b.extend([
        literal("Absolute colorimetric", l),
        W::End,
        W::End,
        W::End,
        W::Call(attr),
    ]);
    b.extend(attach(ROOT, ITEM));
    b.push(W::End);
    text(0, true, l, b);
    dates(true, l, b);
    b.extend([W::LocalGet(TRANSPARENCY), W::If(BlockType::Empty)]);
    b.extend(create(GROUP, literal("tRNS", l)));
    b.extend(attach(ROOT, GROUP));
    b.extend([W::LocalGet(INDEX_ALPHA), W::If(BlockType::Empty)]);
    palette("tRNS_Palette", "tRNS_PaletteEntry", GROUP, l, b);
    b.push(W::Else);
    for (color, label, attrs) in [
        (0, "tRNS_Grayscale", &["gray"][..]),
        (2, "tRNS_RGB", &["red", "green", "blue"][..]),
    ] {
        b.extend(condition(COLOR, color));
        b.push(W::If(BlockType::Empty));
        b.extend(create(ITEM, literal(label, l)));
        for (i, &name) in attrs.iter().enumerate() {
            b.extend([W::LocalGet(ITEM), literal(name, l)]);
            b.extend(sample(i as i32 + 1));
            b.push(W::Call(attr));
        }
        b.extend(attach(GROUP, ITEM));
        b.push(W::End);
    }
    b.extend([W::End, W::End]);
    text(2, true, l, b);
    load_fields(png_fields::UNKNOWN, l, b);
    b.extend(create(GROUP, literal("UnknownChunks", l)));
    b.extend(attach(ROOT, GROUP));
    b.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Loop(BlockType::Empty),
    ]);
    b.extend(create(ITEM, literal("UnknownChunk", l)));
    packet_name(png_fields::UNKNOWN, "type", W::LocalGet(INDEX), l, b);
    b.push(W::LocalGet(ITEM));
    packet_value(png_fields::UNKNOWN, W::LocalGet(INDEX), l, b)?;
    b.extend(attach(GROUP, ITEM));
    b.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(FIRST_ATTR),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::End,
    ]);
    b.extend([
        W::LocalGet(ROOT),
        W::Return,
        W::End,
        literal(STANDARD, l),
        W::LocalGet(1),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, l, b);
    b.push(W::End);
    // PNG color type 4 adds alpha to gray, 6 adds alpha to RGB.
    b.extend([
        W::LocalGet(COLOR),
        W::I32Const(2),
        W::I32And,
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(COLOR),
        W::I32Const(2),
        W::I32ShrU,
        W::I32Add,
        W::LocalGet(INDEX_ALPHA),
        W::I32Add,
        W::LocalSet(CHANNELS),
    ]);
    let float = static_call(
        class,
        Builtin::Wrapper(Primitive::Float),
        "toString",
        "(F)Ljava/lang/String;",
        l,
    )?;
    for (group, items) in [
        (
            "Chroma",
            &[
                ("ColorSpaceType", ""),
                ("NumChannels", ""),
                ("BlackIsZero", "TRUE"),
            ][..],
        ),
        (
            "Compression",
            &[
                ("CompressionTypeName", "deflate"),
                ("Lossless", "TRUE"),
                ("NumProgressiveScans", ""),
            ],
        ),
        (
            "Data",
            &[
                ("PlanarConfiguration", "PixelInterleaved"),
                ("SampleFormat", ""),
                ("BitsPerSample", ""),
            ],
        ),
        (
            "Dimension",
            &[
                ("PixelAspectRatio", "1.0"),
                ("ImageOrientation", "Normal"),
                ("HorizontalPixelSize", ""),
                ("VerticalPixelSize", ""),
            ],
        ),
        ("Transparency", &[("Alpha", "")]),
    ] {
        if group == "Transparency" {
            dates(false, l, b);
            field(class, 14, 0, b);
            field(class, 15, 0, b);
            field(class, 16, 0, b);
            b.extend([W::I32Or, W::I32Or, W::If(BlockType::Empty)]);
            b.extend(create(GROUP, literal("Text", l)));
            b.extend(attach(ROOT, GROUP));
            for kind in 0..3 {
                text(kind, false, l, b);
            }
            b.push(W::End);
        }
        b.extend(create(GROUP, literal(group, l)));
        b.extend(attach(ROOT, GROUP));
        for &(tag, value) in items {
            if tag == "BlackIsZero" {
                load_fields(png_fields::GAMMA, l, b);
                b.extend(create(ITEM, literal("Gamma", l)));
                b.extend([
                    W::LocalGet(ITEM),
                    literal("value", l),
                    W::LocalGet(FIRST_ATTR),
                    W::F32ConvertI32S,
                    W::F32Const(1e-5f32.into()),
                    W::F32Mul,
                    W::Call(float),
                    W::Call(attr),
                ]);
                b.extend(attach(GROUP, ITEM));
                b.push(W::End);
            }
            let metric = matches!(tag, "HorizontalPixelSize" | "VerticalPixelSize");
            if metric {
                b.extend(condition(UNIT, 2));
                b.push(W::If(BlockType::Empty));
            }
            b.extend(create(ITEM, literal(tag, l)));
            b.extend(attach(GROUP, ITEM));
            b.extend([
                W::LocalGet(ITEM),
                literal(
                    if tag == "ColorSpaceType" {
                        "name"
                    } else {
                        "value"
                    },
                    l,
                ),
            ]);
            match tag {
                "ColorSpaceType" => b.extend([
                    W::LocalGet(COLOR),
                    W::I32Const(2),
                    W::I32And,
                    W::If(string_if),
                    literal("RGB", l),
                    W::Else,
                    literal("GRAY", l),
                    W::End,
                ]),
                "PixelAspectRatio" => {
                    b.extend([W::LocalGet(UNIT), W::If(string_if)]);
                    for slot in [10, 11] {
                        field(class, slot, 0, b);
                        b.push(W::F32ConvertI32S);
                    }
                    b.extend([
                        W::F32Div,
                        W::Call(float),
                        W::Else,
                        literal(value, l),
                        W::End,
                    ]);
                }
                "HorizontalPixelSize" | "VerticalPixelSize" => {
                    b.push(W::F32Const(1000.0.into()));
                    field(
                        class,
                        if tag == "HorizontalPixelSize" { 10 } else { 11 },
                        0,
                        b,
                    );
                    b.extend([W::F32ConvertI32S, W::F32Div, W::Call(float)]);
                }
                "NumChannels" => b.extend([W::LocalGet(CHANNELS), W::Call(number)]),
                "NumProgressiveScans" => b.extend([
                    W::LocalGet(PASSES),
                    W::If(string_if),
                    literal("7", l),
                    W::Else,
                    literal("1", l),
                    W::End,
                ]),
                "SampleFormat" => {
                    b.extend(condition(COLOR, 3));
                    b.extend([
                        W::If(string_if),
                        literal("Index", l),
                        W::Else,
                        literal("UnsignedIntegral", l),
                        W::End,
                    ]);
                }
                "BitsPerSample" => {
                    for n in 1..=4 {
                        if n < 4 {
                            b.extend(condition(CHANNELS, n));
                            if n == 1 {
                                // An indexed pixel stores a single sample, even
                                // when the palette expands to RGB or RGBA.
                                b.extend(condition(COLOR, 3));
                                b.push(W::I32Or);
                            }
                            b.push(W::If(string_if));
                        }
                        b.push(W::LocalGet(DEPTH));
                        for _ in 1..n {
                            b.extend([literal(" ", l), W::LocalGet(DEPTH)]);
                        }
                        if n > 1 {
                            b.push(W::Call(l.concatenate_strings((2 * n - 1) as _)));
                        }
                        if n < 4 {
                            b.push(W::Else);
                        }
                    }
                    b.extend([W::End, W::End, W::End]);
                }
                "Alpha" => b.extend([
                    W::LocalGet(COLOR),
                    W::I32Const(4),
                    W::I32And,
                    W::LocalGet(INDEX_ALPHA),
                    W::I32Or,
                    W::If(string_if),
                    literal("nonpremultiplied", l),
                    W::Else,
                    literal("none", l),
                    W::End,
                ]),
                _ => b.push(literal(value, l)),
            }
            b.push(W::Call(attr));
            if metric {
                b.push(W::End);
            }
        }
        match group {
            "Data" => {
                load_fields(png_fields::SIGNIFICANT_BITS, l, b);
                b.extend(create(ITEM, literal("SignificantBitsPerSample", l)));
                b.extend(attach(GROUP, ITEM));
                // Indexed samples describe the three palette components even
                // when the color table also carries a transparency key.
                b.extend([
                    W::LocalGet(ITEM),
                    literal("value", l),
                    W::LocalGet(FIRST_ATTR),
                    W::Call(number),
                ]);
                for i in 1..4 {
                    b.extend([
                        W::LocalGet(FIRST_ATTR + 4),
                        W::I32Const(i),
                        W::I32GtU,
                        W::If(string_if),
                        literal(" ", l),
                        W::LocalGet(FIRST_ATTR + i as u32),
                        W::Call(number),
                        W::Call(l.concatenate_strings(2)),
                        W::Else,
                        literal("", l),
                        W::End,
                    ]);
                }
                b.extend([W::Call(l.concatenate_strings(4)), W::Call(attr), W::End]);
            }
            "Chroma" => {
                palette("Palette", "PaletteEntry", GROUP, l, b);
                background(false, l, b);
            }
            "Transparency" => {
                b.extend([W::LocalGet(TRANSPARENCY), W::If(BlockType::Empty)]);
                b.extend(create(ITEM, literal("TransparentColor", l)));
                b.extend(attach(GROUP, ITEM));
                // OpenJDK emits an empty TransparentColor for indexed alpha.
                b.extend([
                    W::LocalGet(INDEX_ALPHA),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(ITEM),
                    literal("value", l),
                ]);
                b.extend(condition(COLOR, 2));
                b.push(W::If(string_if));
                b.extend(sample(1));
                b.push(literal(" ", l));
                b.extend(sample(2));
                b.push(literal(" ", l));
                b.extend(sample(3));
                b.extend([W::Call(l.concatenate_strings(5)), W::Else]);
                b.extend(sample(1));
                b.extend([W::End, W::Call(attr), W::End, W::End]);
            }
            _ => {}
        }
    }
    b.push(W::LocalGet(ROOT));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        // Fixed-width PNG attributes returned in a single host call.
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}
