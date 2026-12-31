//! Image I/O metadata trees and format declarations shared with DOM clients.
mod api;
mod format;
mod metadata;
mod node;
use super::{
    Body,
    collections::{self, Class as Coll},
    concat, desktop,
    documents::{self, cast, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, MethodRef, PROTECTED, PUBLIC};
use Builtin::ImageMeta as B;
use Class::*;
use anyhow::Result;
pub(super) use api::method_exceptions;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};
const I: ValType = ValType::I32;
const R: ValType = PAYLOAD;
const E: BlockType = BlockType::Empty;
const BR: BlockType = BlockType::Result(R);
const LIST: Builtin = Builtin::Collections(Coll::ArrayList);
const COLLECTION: Builtin = Builtin::Collections(Coll::Collection);
const SIZE: &str = "()I";
const TEXT: &str = "()Ljava/lang/String;";
const GET: &str = "(I)Ljava/lang/Object;";
const ADD: &str = "(Ljava/lang/Object;)Z";
const BAD: Builtin = Builtin::IllegalArgumentException;
const STD: &str = "javax_imageio_1.0";
use crate::wasm::bytecode::{Code, NIL};
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Metadata,
    Controller,
    InvalidTree,
    Format,
    FormatImpl,
    Node,
    Attr,
    NodeList,
    Attributes,
    Standard,
    ElementSpec,
    ValueSpec,
    WbmpFormat,
    BmpFormat,
    GifImageFormat,
    GifStreamFormat,
    PngFormat,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        Metadata,
        Controller,
        InvalidTree,
        Format,
        FormatImpl,
        Node,
        Attr,
        NodeList,
        Attributes,
        Standard,
        ElementSpec,
        ValueSpec,
        WbmpFormat,
        BmpFormat,
        GifImageFormat,
        GifStreamFormat,
        PngFormat,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            Metadata => "javax/imageio/metadata/IIOMetadata",
            Controller => "javax/imageio/metadata/IIOMetadataController",
            InvalidTree => "javax/imageio/metadata/IIOInvalidTreeException",
            Format => "javax/imageio/metadata/IIOMetadataFormat",
            FormatImpl => "javax/imageio/metadata/IIOMetadataFormatImpl",
            Node => "javax/imageio/metadata/IIOMetadataNode",
            Attr => "javax/imageio/metadata/IIOAttr",
            NodeList => "javax/imageio/metadata/IIONodeList",
            Attributes => "javax/imageio/metadata/IIONamedNodeMap",
            PngFormat => "com/sun/imageio/plugins/png/PNGMetadataFormat",
            GifImageFormat => "com/sun/imageio/plugins/gif/GIFImageMetadataFormat",
            GifStreamFormat => "com/sun/imageio/plugins/gif/GIFStreamMetadataFormat",
            BmpFormat => "com/sun/imageio/plugins/bmp/BMPMetadataFormat",
            WbmpFormat => "com/sun/imageio/plugins/wbmp/WBMPMetadataFormat",
            Standard => "com/sun/imageio/plugins/common/StandardMetadataFormat",
            ElementSpec => "unjw/internal/ImageElementSpec",
            ValueSpec => "unjw/internal/ImageValueSpec",
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Metadata | FormatImpl => PUBLIC | ABSTRACT,
            Controller | Format => PUBLIC | ABSTRACT | INTERFACE,
            InvalidTree | Node | WbmpFormat | BmpFormat | GifImageFormat | GifStreamFormat
            | PngFormat => PUBLIC,
            _ => FINAL,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            InvalidTree => Builtin::Desktop(desktop::Class::ImageIoException),
            Attr => B(Node),
            Standard | WbmpFormat | BmpFormat | GifImageFormat | GifStreamFormat | PngFormat => {
                B(FormatImpl)
            }
            _ => Builtin::Object,
        }
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        use documents::Class as D;
        match self {
            Node => vec![
                Builtin::Document(D::Element),
                Builtin::Document(D::NodeList),
            ],
            Attr => vec![Builtin::Document(D::Attr)],
            Attributes => vec![Builtin::Document(D::NamedNodeMap)],
            NodeList => vec![Builtin::Document(D::NodeList)],
            FormatImpl => vec![B(Format)],
            _ => vec![],
        }
    }
    pub(super) fn instance_fields(self) -> &'static [(u16, &'static str, &'static str)] {
        match self {
            InvalidTree => &[(PROTECTED, "offendingNode", "Lorg/w3c/dom/Node;")],
            Metadata => &[
                (PROTECTED, "standardFormatSupported", "Z"),
                (PROTECTED, "nativeMetadataFormatName", "Ljava/lang/String;"),
                (
                    PROTECTED,
                    "nativeMetadataFormatClassName",
                    "Ljava/lang/String;",
                ),
                (PROTECTED, "extraMetadataFormatNames", "[Ljava/lang/String;"),
                (
                    PROTECTED,
                    "extraMetadataFormatClassNames",
                    "[Ljava/lang/String;",
                ),
                (
                    PROTECTED,
                    "defaultController",
                    "Ljavax/imageio/metadata/IIOMetadataController;",
                ),
                (
                    PROTECTED,
                    "controller",
                    "Ljavax/imageio/metadata/IIOMetadataController;",
                ),
            ],
            _ => &[],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Metadata => &[I, R, R, R, R, R, R],
            InvalidTree | NodeList | Attributes => &[R],
            Node => &[R; 7],
            FormatImpl => &[R; 3],
            ElementSpec => &[I, I, I, R, R, R, R],
            ValueSpec => &[I, I, I, R, R, R, R, I, I, R, R],
            _ => &[],
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, &'static str, &'static str, u16);
impl Method {
    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        api::entries(class).iter().map(|&(n, d, _)| (n, d))
    }
    pub(super) fn find(class: Class, name: &str, d: &str) -> Option<Self> {
        let &(n, d, access) = api::entries(class)
            .iter()
            .find(|&&(n, desc, _)| n == name && desc == d)?;
        Some(Self(class, n, d, access))
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        self.3
    }
    pub(super) fn emit<Rd: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<Rd>,
        mut code: Code,
    ) -> Result<Body> {
        let locals = match self.0 {
            _ if self.3 & ABSTRACT != 0 => {
                code.push(W::Unreachable);
                vec![]
            }
            Metadata | InvalidTree => metadata::emit(self, class, l, &mut code)?,
            Node | Attr | Attributes | NodeList => node::emit(self, class, l, &mut code)?,
            FormatImpl | Standard | WbmpFormat | BmpFormat | GifImageFormat | GifStreamFormat
            | PngFormat => format::emit(self, class, l, &mut code)?,
            _ => unreachable!(),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}
fn lit<T: Read + Seek>(s: &str, l: &mut Linker<T>) -> W<'static> {
    W::Call(concat::word(s, l))
}
fn call<T: Read + Seek>(b: Builtin, n: &str, d: &str, l: &mut Linker<T>) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(b, n, d, l)?))
}
fn get(class: u32, index: u32, c: &mut Code) {
    field(class, index, 0, c)
}
fn write(class: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn set(class: u32, index: u32, value: W<'static>, c: &mut Code) {
    c.extend([W::LocalGet(0), cast(class), value, write(class, index)])
}
fn create<T: Read + Seek>(
    class: u32,
    b: Builtin,
    local: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    let (ty, init) = collections::constructor(class, b, "()V", l)?;
    c.extend([W::StructNewDefault(ty), W::LocalTee(local), W::Call(init)]);
    Ok(())
}
fn check<T: Read + Seek>(message: &str, l: &mut Linker<T>, c: &mut Code) {
    c.push(W::If(E));
    exceptions::throw_new_with_message(l.exception(BAD), lit(message, l), c);
    c.push(W::End)
}
fn next(i: u32, c: &mut Code) {
    c.extend([
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(i),
        W::Br(0),
        W::End,
        W::End,
    ])
}
fn to_strings<T: Read + Seek>(l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    let arr = l.classes.load("[Ljava/lang/String;")?;
    c.extend([
        W::I32Const(0),
        W::ArrayNewDefault(arr),
        call(
            COLLECTION,
            "toArray",
            "([Ljava/lang/Object;)[Ljava/lang/Object;",
            l,
        )?,
    ]);
    Ok(())
}

const NATIVE_FORMATS: &[(&str, Class)] = &[
    ("javax_imageio_wbmp_1.0", WbmpFormat),
    ("javax_imageio_bmp_1.0", BmpFormat),
    ("javax_imageio_gif_image_1.0", GifImageFormat),
    ("javax_imageio_gif_stream_1.0", GifStreamFormat),
    ("javax_imageio_png_1.0", PngFormat),
];

pub(super) fn native_class<T: Read + Seek>(name: &str, l: &mut Linker<T>) -> W<'static> {
    NATIVE_FORMATS
        .iter()
        .find(|(root, _)| *root == name)
        .map_or(NIL, |(_, kind)| lit(&kind.name().replace('/', "."), l))
}

// SPI providers and IIOMetadata must return the same per-format singleton.
// Test the constant as receiver since a provider may have no native class.
pub(super) fn native_format<T: Read + Seek>(
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
    load_name: impl Fn(&mut Code),
) -> Result<()> {
    for &(_, kind) in NATIVE_FORMATS {
        c.push(lit(&kind.name().replace('/', "."), l));
        load_name(c);
        c.extend([
            W::Call(l.string_equals()),
            W::If(E),
            W::Call(static_call(
                class,
                B(kind),
                "getInstance",
                "()Ljavax/imageio/metadata/IIOMetadataFormat;",
                l,
            )?),
            W::Return,
            W::End,
        ]);
    }
    Ok(())
}
