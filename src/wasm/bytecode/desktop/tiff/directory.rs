//! Tag set lists, directory fields ordered by tag number and nested IFDs.
use super::*;
pub(in crate::wasm::bytecode::desktop) mod metadata;
use metadata::PARSE;
mod standard;
use crate::java::classfile::{BRIDGE, SYNTHETIC};

const READ_SETS: u32 = (image_params::BASE.len() + image_params::READ.len()) as u32;
const LIST: Builtin = Builtin::Collections(C::ArrayList);
const FIELD: Builtin = Builtin::Desktop(TiffField);
const DIR: Builtin = Builtin::Desktop(TiffDirectory);
const SET_ARRAY: &str = "[Ljavax/imageio/plugins/tiff/TIFFTagSet;";
const FIELD_ARRAY: &str = "[Ljavax/imageio/plugins/tiff/TIFFField;";
const DIRECTORY_CTOR: &str =
    "([Ljavax/imageio/plugins/tiff/TIFFTagSet;Ljavax/imageio/plugins/tiff/TIFFTag;)V";
const INSERT: &str = "(Ljavax/imageio/plugins/tiff/TIFFField;)V";
const OBJECT_BOOL: &str = "(Ljava/lang/Object;)Z";
const SETS: &str = "()[Ljavax/imageio/plugins/tiff/TIFFTagSet;";
const FIELDS: &str = "()[Ljavax/imageio/plugins/tiff/TIFFField;";
const COPY_DIR: &str = "()Ljavax/imageio/plugins/tiff/TIFFDirectory;";
const COPY_FIELD: &str = "()Ljavax/imageio/plugins/tiff/TIFFField;";
const BRIDGE_COPY: &str = "()Ljava/lang/Object;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    InitRead,
    ToMetadata,
    FromMetadata,
    Tree,
    Reset,
    Merge,
    ParseIfd,
    MergeStandard,
    ReadOnly,
    Standard(&'static str),
    Read(u32),
    Unknown,
    Modify(bool, bool),
    InitDir,
    Snapshot(bool),
    Find,
    Size,
    Contains,
    Insert,
    Get,
    Remove,
    Clear,
    Pointer,
    HasDirectory,
    Copy(bool, bool),
}
impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode::desktop) fn] class, name, descriptor => Self;
        (TiffReadParam, "<init>", "()V") => Self::InitRead,
        (TiffReadParam, "addAllowedTagSet", "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V") => Self::Modify(true, true),
        (TiffReadParam, "removeAllowedTagSet", "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V") => Self::Modify(true, false),
        (TiffReadParam, "getAllowedTagSets", "()Ljava/util/List;") => Self::Read(READ_SETS),
        (TiffReadParam, "setReadUnknownTags", "(Z)V") => Self::Unknown,
        (TiffReadParam, "getReadUnknownTags", "()Z") => Self::Read(READ_SETS + 1),
        (TiffDirectory, "getAsMetadata", "()Ljavax/imageio/metadata/IIOMetadata;") => Self::ToMetadata,
        (TiffDirectory, "createFromMetadata", "(Ljavax/imageio/metadata/IIOMetadata;)Ljavax/imageio/plugins/tiff/TIFFDirectory;") => Self::FromMetadata,
        (TiffMetadata, "getStandardChromaNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Chroma"),
        (TiffMetadata, "getStandardCompressionNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Compression"),
        (TiffMetadata, "getStandardDataNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Data"),
        (TiffMetadata, "getStandardDimensionNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Dimension"),
        (TiffMetadata, "getStandardDocumentNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Document"),
        (TiffMetadata, "getStandardTransparencyNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Transparency"),
        (TiffMetadata, "getStandardTextNode", "()Ljavax/imageio/metadata/IIOMetadataNode;") => Self::Standard("Text"),
        (TiffMetadata, "getAsTree", "(Ljava/lang/String;)Lorg/w3c/dom/Node;") => Self::Tree,
        (TiffMetadata, "reset", "()V") => Self::Reset,
        (TiffMetadata, "isReadOnly", "()Z") => Self::ReadOnly,
        (TiffMetadata, "mergeStandardTree", "(Lorg/w3c/dom/Node;)V") => Self::MergeStandard,
        (TiffMetadata, "parseIFD", PARSE) => Self::ParseIfd,
        (TiffMetadata, "mergeTree", "(Ljava/lang/String;Lorg/w3c/dom/Node;)V") => Self::Merge,
        (TiffDirectory, "<init>", DIRECTORY_CTOR) => Self::InitDir,
        (TiffDirectory, "getTagSets", SETS) => Self::Snapshot(false),
        (TiffDirectory, "addTagSet", "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V") => Self::Modify(false, true),
        (TiffDirectory, "removeTagSet", "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V") => Self::Modify(false, false),
        (TiffDirectory, "getParentTag", "()Ljavax/imageio/plugins/tiff/TIFFTag;") => Self::Read(1),
        (TiffDirectory, "getTag", "(I)Ljavax/imageio/plugins/tiff/TIFFTag;") => Self::Find,
        (TiffDirectory, "getNumTIFFFields", "()I") => Self::Size,
        (TiffDirectory, "containsTIFFField", "(I)Z") => Self::Contains,
        (TiffDirectory, "addTIFFField", INSERT) => Self::Insert,
        (TiffDirectory, "getTIFFField", "(I)Ljavax/imageio/plugins/tiff/TIFFField;") => Self::Get,
        (TiffDirectory, "removeTIFFField", "(I)V") => Self::Remove,
        (TiffDirectory, "getTIFFFields", FIELDS) => Self::Snapshot(true),
        (TiffDirectory, "removeTIFFFields", "()V") => Self::Clear,
        (TiffDirectory, "clone", COPY_DIR) => Self::Copy(true, false),
        (TiffDirectory, "clone", BRIDGE_COPY) => Self::Copy(true, true),
        (TiffField, "<init>", "(Ljavax/imageio/plugins/tiff/TIFFTag;IJLjavax/imageio/plugins/tiff/TIFFDirectory;)V") => Self::Pointer,
        (TiffField, "hasDirectory", "()Z") => Self::HasDirectory,
        (TiffField, "getDirectory", COPY_DIR) => Self::Read(5),
        (TiffField, "clone", COPY_FIELD) => Self::Copy(false, false),
        (TiffField, "clone", BRIDGE_COPY) => Self::Copy(false, true),
    }
    pub(in crate::wasm::bytecode::desktop) fn access(self) -> u16 {
        if matches!(self, Self::FromMetadata | Self::ParseIfd) {
            PUBLIC | STATIC
        } else if matches!(self, Self::Copy(_, true)) {
            PUBLIC | BRIDGE | SYNTHETIC
        } else {
            PUBLIC
        }
    }
    pub(in crate::wasm::bytecode::desktop) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use self::Method::*;
        match self {
            Standard(section) => return standard::emit(section, class, l, c),
            ReadOnly => c.push(W::I32Const(0)),
            Tree => return node::tree(class, l, c),
            MergeStandard => return metadata::standard_input::emit(class, l, c),
            Reset | Merge | FromMetadata | ParseIfd => return metadata::emit(self, class, l, c),
            InitRead => {
                let (_, init) =
                    collections::constructor(class, Builtin::Desktop(ImageReadParam), "()V", l)?;
                c.extend([W::LocalGet(0), W::Call(init)]);
                new_list(class, READ_SETS, 1, l, c)?;
                let add = virtual_call(LIST, "add", OBJECT_BOOL, l)?;
                for set in [
                    BaselineTiffTagSet,
                    FaxTiffTagSet,
                    ExifParentTiffTagSet,
                    GeoTiffTagSet,
                ] {
                    let sig = format!("()L{};", set.name());
                    c.extend([
                        W::LocalGet(1),
                        W::Call(static_call(
                            class,
                            Builtin::Desktop(set),
                            "getInstance",
                            &sig,
                            l,
                        )?),
                        W::Call(add),
                        W::Drop,
                    ]);
                }
                return Ok(vec![PAYLOAD]);
            }
            Read(i) => field(class, i, 0, c),
            Unknown => c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                put(class, READ_SETS + 1),
            ]),
            Modify(param, add) => {
                let index = if param {
                    nonnull_with(1, BAD, l, c);
                    READ_SETS
                } else {
                    nonnull(1, l, c);
                    0
                };
                if add {
                    field(class, index, 0, c);
                    c.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(LIST, "contains", OBJECT_BOOL, l)?),
                        W::If(BlockType::Empty),
                        W::Return,
                        W::End,
                    ]);
                }
                field(class, index, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        LIST,
                        if add { "add" } else { "remove" },
                        OBJECT_BOOL,
                        l,
                    )?),
                    W::Drop,
                ]);
            }
            InitDir => {
                nonnull(1, l, c);
                new_list(class, 0, 3, l, c)?;
                let array = l.classes.load(SET_ARRAY)?;
                array_loop(array, 1, 4, c);
                c.extend([
                    W::LocalGet(3),
                    W::LocalGet(1),
                    cast(array),
                    W::LocalGet(4),
                    W::ArrayGet(array),
                    W::Call(virtual_call(LIST, "add", OBJECT_BOOL, l)?),
                    W::Drop,
                ]);
                advance(4, c);
                c.extend([W::LocalGet(0), cast(class), W::LocalGet(2), put(class, 1)]);
                new_map(class, 0, 2, 3, l, c)?;
                return Ok(vec![PAYLOAD, ValType::I32]);
            }
            Snapshot(fields) => {
                let array = l
                    .classes
                    .load(if fields { FIELD_ARRAY } else { SET_ARRAY })?;
                field(class, if fields { 2 } else { 0 }, 0, c);
                if fields {
                    c.push(W::Call(virtual_call(
                        TREE,
                        "values",
                        "()Ljava/util/Collection;",
                        l,
                    )?));
                }
                c.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(array),
                    W::Call(virtual_call(
                        Builtin::Collections(C::Collection),
                        "toArray",
                        "([Ljava/lang/Object;)[Ljava/lang/Object;",
                        l,
                    )?),
                ]);
            }
            Find => {
                field(class, 0, 0, c);
                iterate(C::List, 2, l, c)?;
                c.extend([
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Builtin::Collections(C::Iterator),
                        "next",
                        "()Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(3),
                ]);
                nonnull(3, l, c);
                c.extend([
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        SET,
                        "getTag",
                        "(I)Ljavax/imageio/plugins/tiff/TIFFTag;",
                        l,
                    )?),
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::BrIf(0),
                    W::LocalGet(3),
                    W::Return,
                    W::End,
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
                return Ok(vec![PAYLOAD, PAYLOAD]);
            }
            Size | Clear => {
                field(class, 2, 0, c);
                let (name, sig) = if matches!(self, Size) {
                    ("size", "()I")
                } else {
                    ("clear", "()V")
                };
                c.push(W::Call(virtual_call(TREE, name, sig, l)?));
            }
            Contains | Remove | Get => {
                field(class, 2, 0, c);
                let (name, sig) = match self {
                    Contains => ("containsKey", OBJECT_BOOL),
                    Remove => ("remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    _ => ("get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                };
                c.extend([
                    W::LocalGet(1),
                    boxed(class, l)?,
                    W::Call(virtual_call(TREE, name, sig, l)?),
                ]);
                if matches!(self, Remove) {
                    c.push(W::Drop);
                }
            }
            Insert => {
                nonnull(1, l, c);
                field(class, 2, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(FIELD, "getTagNumber", "()I", l)?),
                    boxed(class, l)?,
                    W::LocalGet(1),
                    W::Call(virtual_call(TREE, "put", PUT, l)?),
                    W::Drop,
                ]);
            }
            HasDirectory => {
                field(class, 5, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz]);
            }
            Pointer => {
                nonnull(1, l, c);
                check_type(2, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(TAG, "isDataTypeOK", "(I)Z", l)?),
                    W::I32Eqz,
                    W::LocalGet(2),
                    W::I32Const(4),
                    W::I32Ne,
                    W::LocalGet(2),
                    W::I32Const(13),
                    W::I32Ne,
                    W::I32And,
                    W::I32Or,
                    W::LocalGet(3),
                    W::I64Const(0),
                    W::I64LeS,
                    W::I32Or,
                ]);
                reject(l, c);
                nonnull(4, l, c);
                for (i, value) in [
                    (0, W::LocalGet(1)),
                    (1, W::LocalGet(2)),
                    (2, W::I32Const(1)),
                    (5, W::LocalGet(4)),
                ] {
                    c.extend([W::LocalGet(0), cast(class), value, put(class, i)]);
                }
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(3),
                    W::ArrayNewFixed {
                        array_type_index: l.classes.load("[J")?,
                        array_size: 1,
                    },
                    put(class, 3),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::Call(virtual_call(TAG, "getNumber", "()I", l)?),
                    put(class, 4),
                ]);
            }
            Copy(dir, true) => {
                let (owner, sig) = if dir {
                    (DIR, COPY_DIR)
                } else {
                    (FIELD, COPY_FIELD)
                };
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(owner, "clone", sig, l)?),
                ]);
            }
            Copy(true, false) | ToMetadata => {
                let (dir, init) = collections::constructor(class, DIR, DIRECTORY_CTOR, l)?;
                let array = l.classes.load(FIELD_ARRAY)?;
                c.extend([
                    W::StructNewDefault(dir),
                    W::LocalTee(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(DIR, "getTagSets", SETS, l)?),
                ]);
                field(class, 1, 0, c);
                c.extend([
                    W::Call(init),
                    W::LocalGet(0),
                    W::Call(virtual_call(DIR, "getTIFFFields", FIELDS, l)?),
                    W::LocalSet(2),
                ]);
                array_loop(array, 2, 3, c);
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    cast(array),
                    W::LocalGet(3),
                    W::ArrayGet(array),
                ]);
                // A metadata snapshot owns its directory but shares ordinary
                // fields with the caller. clone() deep-copies the values.
                if matches!(self, Copy(..)) {
                    c.push(W::Call(virtual_call(FIELD, "clone", COPY_FIELD, l)?));
                }
                c.push(W::Call(virtual_call(DIR, "addTIFFField", INSERT, l)?));
                advance(3, c);
                if matches!(self, ToMetadata) {
                    metadata::wrap(1, l, c);
                } else {
                    c.push(W::LocalGet(1));
                }
                return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
            }
            Copy(false, false) => {
                c.extend([W::StructNewDefault(class), W::LocalSet(1)]);
                for i in [0, 1, 2, 4] {
                    c.extend([W::LocalGet(1), cast(class)]);
                    field(class, i, 0, c);
                    c.push(put(class, i));
                }
                field(class, 3, 0, c);
                c.push(W::LocalSet(2));
                for desc in [
                    "[B",
                    "[Ljava/lang/String;",
                    "[C",
                    "[J",
                    "[[J",
                    "[S",
                    "[I",
                    "[[I",
                    "[F",
                    "[D",
                ] {
                    let array = l.classes.load(desc)?;
                    c.extend([
                        W::LocalGet(2),
                        W::RefTestNonNull(HeapType::Concrete(array)),
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        cast(class),
                        W::LocalGet(2),
                        cast(array),
                        W::ArrayLen,
                        W::ArrayNewDefault(array),
                        W::LocalTee(3),
                        put(class, 3),
                        W::LocalGet(3),
                        cast(array),
                        W::I32Const(0),
                        W::LocalGet(2),
                        cast(array),
                        W::I32Const(0),
                        W::LocalGet(2),
                        cast(array),
                        W::ArrayLen,
                        W::ArrayCopy {
                            array_type_index_dst: array,
                            array_type_index_src: array,
                        },
                        W::End,
                    ]);
                }
                field(class, 5, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    cast(class),
                    W::LocalGet(2),
                    W::Call(virtual_call(DIR, "clone", COPY_DIR, l)?),
                    put(class, 5),
                    W::End,
                    W::LocalGet(1),
                ]);
                return Ok(vec![PAYLOAD; 3]);
            }
        }
        Ok(vec![])
    }
}
fn new_list<R: Read + Seek>(
    class: u32,
    index: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (list, init) = collections::constructor(class, LIST, "()V", l)?;
    c.extend([
        W::StructNewDefault(list),
        W::LocalTee(temp),
        W::Call(init),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(temp),
        put(class, index),
    ]);
    Ok(())
}
fn array_loop(array: u32, local: u32, i: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(i),
        W::LocalGet(local),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
}
fn advance(i: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(i),
        W::Br(0),
        W::End,
        W::End,
    ]);
}
