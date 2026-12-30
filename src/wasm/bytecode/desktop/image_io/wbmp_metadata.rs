//! WBMP type 0 has no optional chunks. Keep only a detached size snapshot.
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive,
    collections,
    documents::{field, nonnull},
};

const NATIVE: &str = "javax_imageio_wbmp_1.0";
const STANDARD: &str = "javax_imageio_1.0";
const ROOT: u32 = 2;
const GROUP: u32 = 3;
const ITEM: u32 = 4;

pub(super) fn snapshot<R: Read + Seek>(reader: u32, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.extend([W::LocalGet(0), cast(reader)]);
    make(Some(reader), l, b);
    b.extend([
        W::LocalTee(2),
        W::StructSet {
            struct_type_index: reader,
            field_index: 17,
        },
        W::LocalGet(2),
    ]);
}

pub(super) fn defaults<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, 8, 0, b);
    b.extend([
        literal("wbmp", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    make(None, l, b);
    b.extend([W::Else, W::RefNull(NULL_REF), W::End]);
    Ok(vec![])
}

fn make<R: Read + Seek>(reader: Option<u32>, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.extend([
        W::I32Const(1),
        literal(NATIVE, l),
        literal("com.sun.imageio.plugins.wbmp.WBMPMetadataFormat", l),
    ]);
    b.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 4));
    if let Some(reader) = reader {
        field(reader, 14, 0, b);
        field(reader, 15, 0, b);
    } else {
        b.extend([W::I32Const(0), W::I32Const(0)]);
    }
    b.push(W::StructNew(
        l.builtin_instance(Builtin::Desktop(WbmpMetadata)),
    ));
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
    let attribute = virtual_call(
        node,
        "setAttribute",
        "(Ljava/lang/String;Ljava/lang/String;)V",
        l,
    )?;
    let user = virtual_call(node, "setUserObject", "(Ljava/lang/Object;)V", l)?;
    let value = virtual_call(node, "setNodeValue", "(Ljava/lang/String;)V", l)?;
    let int = Builtin::Wrapper(Primitive::Int);
    let boxed = static_call(class, int, "valueOf", "(I)Ljava/lang/Integer;", l)?;
    let number = static_call(class, int, "toString", "(I)Ljava/lang/String;", l)?;
    let create = |slot, name| {
        [
            W::StructNewDefault(ty),
            W::LocalTee(slot),
            name,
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
    nonnull(1, l, b);
    b.extend([
        W::LocalGet(1),
        literal(NATIVE, l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    b.extend(create(ROOT, literal(NATIVE, l)));
    for (label, slot) in [("WBMPType", None), ("Width", Some(7)), ("Height", Some(8))] {
        b.extend(create(ITEM, literal(label, l)));
        for (convert, setter) in [(boxed, user), (number, value)] {
            b.push(W::LocalGet(ITEM));
            if let Some(index) = slot {
                field(class, index, 0, b);
            } else {
                b.push(W::I32Const(0));
            }
            b.extend([W::Call(convert), W::Call(setter)]);
        }
        b.extend(attach(ROOT, ITEM));
    }
    b.extend([
        W::Else,
        W::LocalGet(1),
        literal(STANDARD, l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, l, b);
    b.push(W::End);
    b.extend(create(ROOT, literal(STANDARD, l)));
    for (group, label, text) in [
        ("Chroma", "BlackIsZero", "TRUE"),
        ("Dimension", "ImageOrientation", "Normal"),
    ] {
        b.extend(create(GROUP, literal(group, l)));
        b.extend(create(ITEM, literal(label, l)));
        b.extend([
            W::LocalGet(ITEM),
            literal("value", l),
            literal(text, l),
            W::Call(attribute),
        ]);
        b.extend(attach(GROUP, ITEM));
        b.extend(attach(ROOT, GROUP));
    }
    b.extend([W::End, W::LocalGet(ROOT)]);
    Ok(vec![PAYLOAD; 3])
}
