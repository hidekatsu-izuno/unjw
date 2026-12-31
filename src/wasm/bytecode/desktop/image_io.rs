//! ImageIO stream adapters over WasmGC BufferedImage and the preopened filesystem.
pub(super) mod lookup;
mod pairs;
mod png_metadata;
mod wbmp_metadata;
mod gif_metadata;
mod tiff_stream;
use tiff_stream::CONVERT as CONVERT_STREAM;
mod provider;
mod reader;
use provider::{FROM_IMAGE, Spec, WRITERS};
mod writer;
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        documents::{cast, read_stream, throw},
        filesystem::path,
        link::NULL_REF,
        standard,
    },
};
use wasm_encoder::RefType;
use writer::{ENCODE, LOOKUP, WRITE};

const FILES: Builtin = Builtin::NioPath(path::Class::Files);
const IMAGE: Builtin = Builtin::Desktop(BufferedImage);
const IO_ERROR: Builtin = Builtin::Desktop(ImageIoException);
const READ_FILE: &str = "(Ljava/io/File;)Ljava/awt/image/BufferedImage;";
const WRITE_FILE: &str = "(Ljava/awt/image/RenderedImage;Ljava/lang/String;Ljava/io/File;)Z";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Names(&'static [&'static str], bool),
    Scan,
    Pair(bool),
    Transcoders,
    TranscoderIter(bool),
    RemoveProvider,
    CreateStream(bool),
    UseCache(bool),
    CacheDirectory(bool),
    Read(bool),
    ReadImageStream,
    WriteImageStream,
    Lookup(&'static str, bool),
    Reader(reader::Op),
    PngTree,
    PngReset,
    WbmpTree,
    GifTree,
    TiffStreamTree,
    TiffStreamReset,
    TiffStreamMerge,
    WriterStream(bool),
    StreamMetadata,
    ReadOnlyMetadata,
    MetadataFlag(bool),
    View(reader::lazy::Op),
    Open,
    Spec(Spec),
    Factory(provider::factories::Op),
    WriterParams,
    WriterMetadata,
    Iter(bool, bool),
    WriterWrite,
    Encode,
    Url,
    Write(bool),
    Error(bool),
}

// List only installed codecs. Aliases match the JDK's registered spellings.
// A fresh array is returned even if the caller modified the previous one.
const NAMES: &[&str] = &[
    "BMP", "bmp", "jpeg", "JPEG", "jpg", "JPG", "png", "PNG", "WBMP", "wbmp", "GIF", "gif",
];
const SUFFIXES: &[&str] = &["bmp", "jpeg", "jpg", "png", "wbmp", "gif"];
const MIME: &[&str] = &[
    "image/bmp",
    "image/jpeg",
    "image/png",
    "image/x-png",
    "image/vnd.wap.wbmp",
    "image/gif",
];

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ImageIo, "getReaderFormatNames" | "getWriterFormatNames", "()[Ljava/lang/String;") => Self::Names(NAMES,name.starts_with("getReader")),
        (ImageIo, "getReaderMIMETypes" | "getWriterMIMETypes", "()[Ljava/lang/String;") => Self::Names(MIME,name.starts_with("getReader")),
        (ImageIo, "getReaderFileSuffixes" | "getWriterFileSuffixes", "()[Ljava/lang/String;") => Self::Names(SUFFIXES,name.starts_with("getReader")),
        (ImageTypeSpecifier,"createPacked","(Ljava/awt/color/ColorSpace;IIIIIZ)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Packed),
        (ImageTypeSpecifier,"createInterleaved","(Ljava/awt/color/ColorSpace;[IIZZ)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Interleaved),
        (ImageTypeSpecifier,"createIndexed","([B[B[B[BII)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Indexed),
        (ImageTypeSpecifier,"createGrayscale","(IIZZ)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Grayscale(true)),
        (ImageTypeSpecifier,"createGrayscale","(IIZ)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Grayscale(false)),
        (ImageTypeSpecifier,"createBanded","(Ljava/awt/color/ColorSpace;[I[IIZZ)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Factory(provider::factories::Op::Banded),
        (ImageTypeSpecifier,"<init>","(Ljava/awt/image/ColorModel;Ljava/awt/image/SampleModel;)V")=>Self::Spec(Spec::Models),
        (ImageTypeSpecifier,"getSampleModel","()Ljava/awt/image/SampleModel;")=>Self::Spec(Spec::Sample),
        (ImageTypeSpecifier,"getSampleModel","(II)Ljava/awt/image/SampleModel;")=>Self::Spec(Spec::Resize),
        (ImageTypeSpecifier,"equals","(Ljava/lang/Object;)Z")=>Self::Spec(Spec::Equals),
        (ImageTypeSpecifier,"hashCode","()I")=>Self::Spec(Spec::Hash),
        (ImageTypeSpecifier,"createFromRenderedImage",FROM_IMAGE)=>Self::Spec(Spec::From),
        (ImageTypeSpecifier,"createFromBufferedImageType","(I)Ljavax/imageio/ImageTypeSpecifier;")=>Self::Spec(Spec::FromKind),
        (ImageTypeSpecifier,"<init>","(Ljava/awt/image/RenderedImage;)V")=>Self::Spec(Spec::Init),
        (ImageTypeSpecifier,"getBufferedImageType","()I")=>Self::Spec(Spec::Kind),
        (ImageTypeSpecifier,"getColorModel","()Ljava/awt/image/ColorModel;")=>Self::Spec(Spec::Model),
        (ImageTypeSpecifier,"getNumBands","()I")=>Self::Spec(Spec::Bands),
        (ImageTypeSpecifier,"getNumComponents","()I")=>Self::Spec(Spec::Components),
        (ImageTypeSpecifier,"getBitsPerBand","(I)I")=>Self::Spec(Spec::Bits),
        (ImageTypeSpecifier,"createBufferedImage","(II)Ljava/awt/image/BufferedImage;")=>Self::Spec(Spec::Create),
        (ImageIo,"getImageReader","(Ljavax/imageio/ImageWriter;)Ljavax/imageio/ImageReader;")=>Self::Pair(true),
        (ImageIo,"getImageWriter","(Ljavax/imageio/ImageReader;)Ljavax/imageio/ImageWriter;")=>Self::Pair(false),
        (ImageIo,"getImageTranscoders","(Ljavax/imageio/ImageReader;Ljavax/imageio/ImageWriter;)Ljava/util/Iterator;")=>Self::Transcoders,
        (TranscoderIterator | ReaderIterator | WriterIterator,"remove","()V")=>Self::RemoveProvider,
        (TranscoderIterator,"hasNext","()Z")=>Self::TranscoderIter(false),
        (TranscoderIterator,"next","()Ljava/lang/Object;")=>Self::TranscoderIter(true),
        (ImageIo,"getImageWriters",WRITERS)=>Self::Lookup("canEncodeImage",false),
        (ImageIo,"getImageWritersByFormatName",LOOKUP)=>Self::Lookup("getFormatNames",false),
        (ImageIo,"getImageWritersByMIMEType",LOOKUP)=>Self::Lookup("getMIMETypes",false),
        (ImageIo,"getImageWritersBySuffix",LOOKUP)=>Self::Lookup("getFileSuffixes",false),
        (ImageIo,"getImageReaders","(Ljava/lang/Object;)Ljava/util/Iterator;")=>Self::Lookup("canDecodeInput",true),
        (ImageIo,"getImageReadersByFormatName",LOOKUP)=>Self::Lookup("getFormatNames",true),
        (ImageIo,"getImageReadersByMIMEType",LOOKUP)=>Self::Lookup("getMIMETypes",true),
        (ImageIo,"getImageReadersBySuffix",LOOKUP)=>Self::Lookup("getFileSuffixes",true),
        (WriterIterator | ReaderIterator,"hasNext","()Z")=>Self::Iter(false,class==ReaderIterator),
        (WriterIterator | ReaderIterator,"next","()Ljava/lang/Object;")=>Self::Iter(true,class==ReaderIterator),
        (CodecReader,"open","(Ljavax/imageio/ImageReader;)V")=>Self::Open,
        (CodecReader,"getFormatName","()Ljava/lang/String;")=>Self::Reader(reader::Op::Name),
        (CodecReader,"readTile","(III)Ljava/awt/image/BufferedImage;")=>Self::Reader(reader::Op::ReadTile),
        (CodecReader,"getTileWidth","(I)I")=>Self::Reader(reader::Op::Tile(2)),
        (CodecReader,"getTileHeight","(I)I")=>Self::Reader(reader::Op::Tile(3)),
        (CodecReader,"isImageTiled","(I)Z")=>Self::Reader(reader::Op::Tile(4)),
        (TiffRenderedImage,"getWidth","()I")=>Self::View(reader::lazy::Op::Dimension(3)),
        (TiffRenderedImage,"getHeight","()I")=>Self::View(reader::lazy::Op::Dimension(4)),
        (TiffRenderedImage,"getTileWidth","()I")=>Self::View(reader::lazy::Op::Dimension(5)),
        (TiffRenderedImage,"getTileHeight","()I")=>Self::View(reader::lazy::Op::Dimension(6)),
        (TiffRenderedImage,"getNumXTiles"|"getNumYTiles","()I")=>Self::View(reader::lazy::Op::Count(name == "getNumYTiles")),
        (TiffRenderedImage,"getMinX"|"getMinY"|"getMinTileX"|"getMinTileY"|"getTileGridXOffset"|"getTileGridYOffset","()I")=>Self::View(reader::lazy::Op::Zero),
        (TiffRenderedImage,"getSampleModel","()Ljava/awt/image/SampleModel;")=>Self::View(reader::lazy::Op::Model(false)),
        (TiffRenderedImage,"getColorModel","()Ljava/awt/image/ColorModel;")=>Self::View(reader::lazy::Op::Model(true)),
        (TiffRenderedImage,"getTile","(II)Ljava/awt/image/Raster;")=>Self::View(reader::lazy::Op::Tile),
        (TiffRenderedImage,"getData","()Ljava/awt/image/Raster;")=>Self::View(reader::lazy::Op::All),
        (TiffRenderedImage,"getData","(Ljava/awt/Rectangle;)Ljava/awt/image/Raster;")=>Self::View(reader::lazy::Op::Region),
        (CodecReader,"getImageMetadata","(I)Ljavax/imageio/metadata/IIOMetadata;")=>Self::Reader(reader::Op::Metadata),
        (CodecReader,"getStreamMetadata","()Ljavax/imageio/metadata/IIOMetadata;")=>Self::StreamMetadata,
        (PngMetadata,"getAsTree","(Ljava/lang/String;)Lorg/w3c/dom/Node;")=>Self::PngTree,
        (PngMetadata | TiffStreamMetadata,"isReadOnly","()Z")=>Self::MetadataFlag(false),
        (TiffStreamMetadata,"getAsTree","(Ljava/lang/String;)Lorg/w3c/dom/Node;")=>Self::TiffStreamTree,
        (TiffStreamMetadata,"mergeTree","(Ljava/lang/String;Lorg/w3c/dom/Node;)V")=>Self::TiffStreamMerge,
        (TiffStreamMetadata,"reset","()V")=>Self::TiffStreamReset,
        (CodecWriter,"getDefaultStreamMetadata","(Ljavax/imageio/ImageWriteParam;)Ljavax/imageio/metadata/IIOMetadata;")=>Self::WriterStream(false),
        (CodecWriter,"convertStreamMetadata",CONVERT_STREAM)=>Self::WriterStream(true),
        (GifStreamMetadata | GifImageMetadata,"getAsTree","(Ljava/lang/String;)Lorg/w3c/dom/Node;")=>Self::GifTree,
        (WbmpMetadata,"getAsTree","(Ljava/lang/String;)Lorg/w3c/dom/Node;")=>Self::WbmpTree,
        (WbmpMetadata | GifImageMetadata | GifStreamMetadata,"isReadOnly","()Z")=>Self::MetadataFlag(true),
        (WbmpMetadata | GifImageMetadata | GifStreamMetadata,"reset","()V")=>Self::ReadOnlyMetadata,
        (WbmpMetadata | GifImageMetadata | GifStreamMetadata,"setFromTree" | "mergeTree","(Ljava/lang/String;Lorg/w3c/dom/Node;)V")=>Self::ReadOnlyMetadata,
        (PngMetadata,"reset","()V")=>Self::PngReset,
        (CodecReader,"getWidth","(I)I")=>Self::Reader(reader::Op::Dimension(14)),
        (CodecReader,"getHeight","(I)I")=>Self::Reader(reader::Op::Dimension(15)),
        (CodecReader,"getNumImages","(Z)I")=>Self::Reader(reader::Op::Count),
        (CodecReader,"getDefaultReadParam","()Ljavax/imageio/ImageReadParam;")=>Self::Reader(reader::Op::Params),
        (CodecReader,"readAsRenderedImage","(ILjavax/imageio/ImageReadParam;)Ljava/awt/image/RenderedImage;")=>Self::Reader(reader::Op::Rendered),
        (CodecReader,"read","(ILjavax/imageio/ImageReadParam;)Ljava/awt/image/BufferedImage;")=>Self::Reader(reader::Op::Read),
        (CodecWriter,"getDefaultImageMetadata","(Ljavax/imageio/ImageTypeSpecifier;Ljavax/imageio/ImageWriteParam;)Ljavax/imageio/metadata/IIOMetadata;")=>Self::WriterMetadata,
        (CodecWriter,"getDefaultWriteParam","()Ljavax/imageio/ImageWriteParam;")=>Self::WriterParams,
        (CodecWriter,"write",WRITE)=>Self::WriterWrite,
        (CodecWriter,"encode",ENCODE)=>Self::Encode,
        (ImageIo, "scanForPlugins", "()V") => Self::Scan,
        (ImageIo, "createImageInputStream", "(Ljava/lang/Object;)Ljavax/imageio/stream/ImageInputStream;") => Self::CreateStream(true),
        (ImageIo, "createImageOutputStream", "(Ljava/lang/Object;)Ljavax/imageio/stream/ImageOutputStream;") => Self::CreateStream(false),
        (ImageIo, "getUseCache", "()Z") => Self::UseCache(false),
        (ImageIo, "setUseCache", "(Z)V") => Self::UseCache(true),
        (ImageIo, "getCacheDirectory", "()Ljava/io/File;") => Self::CacheDirectory(false),
        (ImageIo, "setCacheDirectory", "(Ljava/io/File;)V") => Self::CacheDirectory(true),
        (ImageIo, "read", "(Ljavax/imageio/stream/ImageInputStream;)Ljava/awt/image/BufferedImage;") => Self::ReadImageStream,
        (ImageIo, "write", "(Ljava/awt/image/RenderedImage;Ljava/lang/String;Ljavax/imageio/stream/ImageOutputStream;)Z") => Self::WriteImageStream,
        (ImageIo, "read", READ_FILE | "(Ljava/io/InputStream;)Ljava/awt/image/BufferedImage;") => Self::Read(descriptor == READ_FILE),
        (ImageIo, "read", "(Ljava/net/URL;)Ljava/awt/image/BufferedImage;") => Self::Url,
        (ImageIo, "write", WRITE_FILE | "(Ljava/awt/image/RenderedImage;Ljava/lang/String;Ljava/io/OutputStream;)Z") => Self::Write(descriptor == WRITE_FILE),
        (ImageIoException, "<init>", "(Ljava/lang/String;)V" | "(Ljava/lang/String;Ljava/lang/Throwable;)V") => Self::Error(descriptor.contains("Throwable")),
    }
    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Spec(Spec::From | Spec::FromKind)) {
            return PUBLIC | STATIC;
        }
        if matches!(
            self,
            Self::Spec(_)
                | Self::Error(_)
                | Self::Iter(..)
                | Self::TranscoderIter(_)
                | Self::RemoveProvider
                | Self::Reader(_)
                | Self::PngTree | Self::WbmpTree | Self::GifTree | Self::StreamMetadata | Self::ReadOnlyMetadata | Self::MetadataFlag(_) | Self::PngReset
                | Self::View(_)
                | Self::WriterWrite
                | Self::TiffStreamTree | Self::TiffStreamMerge | Self::TiffStreamReset | Self::WriterStream(_)
                | Self::WriterMetadata
                | Self::WriterParams
        ) {
            PUBLIC
        } else {
            PUBLIC | STATIC
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Scan => super::super::imagespi::scan(class, linker, code),
            Self::Names(names, reader) => {
                let getter = if names == NAMES {
                    "getFormatNames"
                } else if names == MIME {
                    "getMIMETypes"
                } else {
                    "getFileSuffixes"
                };
                let locals = super::super::imagespi::names(class, reader, getter, linker, code)?;
                if !locals.is_empty() {
                    return Ok(locals);
                }
                let tiff: &[&str] = if linker.classes.target_release() < 9 {
                    &[]
                } else if names == NAMES {
                    &["TIFF", "TIF", "tiff", "tif"]
                } else if names == MIME {
                    &["image/tiff"]
                } else {
                    &["tif", "tiff"]
                };
                for name in names.iter().chain(tiff) {
                    code.push(literal(name, linker));
                }
                code.push(W::ArrayNewFixed {
                    array_type_index: linker.classes.load("[Ljava/lang/String;")?,
                    array_size: (names.len() + tiff.len()) as u32,
                });
                Ok(vec![])
            }
            Self::CreateStream(input) => {
                super::super::imagespi::create_stream(class, input, linker, code)
            }
            Self::UseCache(set) => {
                let (disabled, _) = linker.image_io_cache();
                if set {
                    code.extend([W::LocalGet(0), W::I32Eqz, W::GlobalSet(disabled)]);
                } else {
                    code.extend([W::GlobalGet(disabled), W::I32Eqz]);
                }
                Ok(vec![])
            }
            Self::CacheDirectory(set) => {
                let (_, directory) = linker.image_io_cache();
                if set {
                    code.extend([
                        W::LocalGet(0),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                    ]);
                    require_directory(linker, code)?;
                    code.push(W::End);
                    linker.publish_shared_object(0, code);
                    code.extend([
                        W::LocalGet(0),
                        W::RefCastNullable(HeapType::Concrete(
                            linker.classes.load_builtin(Builtin::File),
                        )),
                        W::GlobalSet(directory),
                    ]);
                } else {
                    code.push(W::GlobalGet(directory));
                }
                Ok(vec![])
            }
            Self::Read(file) => read(class, file, false, linker, code),
            Self::ReadImageStream => read(class, false, true, linker, code),
            Self::Factory(op) => provider::factories::emit(op, class, linker, code),
            Self::Spec(op) => provider::spec(op, class, linker, code),
            Self::Pair(read) => pairs::pair(class, read, linker, code),
            Self::Transcoders => pairs::transcoders(class, linker, code),
            Self::RemoveProvider => {
                throw(Builtin::UnsupportedOperationException, linker, code);
                Ok(vec![])
            }
            Self::TranscoderIter(next) => pairs::iter(class, next, linker, code),
            Self::Lookup(by, read) => lookup::lookup(class, by, read, linker, code),
            Self::View(op) => reader::lazy::emit(op, class, linker, code),
            Self::Reader(op) => reader::emit(op, class, linker, code),
            Self::PngTree => png_metadata::tree(class, linker, code),
            Self::PngReset => {
                for slot in 7..=11 {
                    super::super::threads::store(class, 0, slot, W::I32Const(0), code);
                }
                super::super::threads::store(class, 0, 12, W::RefNull(NULL_REF), code);
                super::super::threads::store(class, 0, 13, W::RefNull(RefType::EXTERNREF.heap_type), code);
                for slot in 14..=16 {
                    super::super::threads::store(class, 0, slot, W::I32Const(0), code);
                }
                Ok(vec![])
            }
            Self::GifTree => gif_metadata::tree(class, linker, code),
            Self::TiffStreamTree => tiff_stream::tree(class, linker, code),
            Self::TiffStreamMerge => tiff_stream::merge(class, linker, code),
            Self::TiffStreamReset => {
                super::super::threads::store(class, 0, 7, W::I32Const(0), code);
                Ok(vec![])
            }
            Self::WriterStream(convert) => tiff_stream::writer(class, convert, linker, code),
            Self::StreamMetadata => {
                tiff_stream::read(class, linker, code)?;
                gif_metadata::snapshot(true, class, linker, code)?;
                code.push(W::RefNull(NULL_REF));
                Ok(vec![ValType::I32])
            }
            Self::WbmpTree => wbmp_metadata::tree(class, linker, code),
            Self::ReadOnlyMetadata => {
                throw(Builtin::IllegalStateException, linker, code);
                Ok(vec![])
            }
            Self::MetadataFlag(read_only) => {
                code.push(W::I32Const(i32::from(read_only)));
                Ok(vec![])
            }
            Self::Open => reader::open(class, linker, code),
            Self::Iter(next, read) => lookup::iter(class, next, read, linker, code),
            Self::WriterMetadata => wbmp_metadata::defaults(class, linker, code),
            Self::WriterParams => writer::params(class, linker, code),
            Self::WriterWrite => writer::write(class, linker, code),
            Self::Encode => write(class, false, true, true, linker, code),
            Self::WriteImageStream => write(class, false, true, false, linker, code),
            Self::Url => read_url(class, linker, code),
            Self::Write(file) => write(class, file, false, false, linker, code),
            Self::Error(cause) => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: DETAIL_FIELD,
                    },
                ]);
                if cause {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(2),
                        exceptions::set_cause(class),
                    ]);
                }
                Ok(vec![])
            }
        }
    }
}

fn require<R: Read + Seek>(
    slot: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        literal(message, linker),
        code,
    );
    code.push(W::End);
}

fn to_path<R: Read + Seek>(
    file: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(file),
        W::Call(virtual_call(
            Builtin::File,
            "toPath",
            "()Ljava/nio/file/Path;",
            linker,
        )?),
    ]);
    Ok(())
}

fn require_directory<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::Call(virtual_call(Builtin::File, "isDirectory", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        literal("Not a directory!", linker),
        code,
    );
    code.push(W::End);
    Ok(())
}

// Codec buffers stay in memory when the application has no explicit cache
// directory. Temporary files must live under a guest filesystem preopen.
fn begin_cache<R: Read + Seek>(
    class: u32,
    file: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (disabled, directory) = linker.image_io_cache();
    code.extend([
        W::GlobalGet(disabled),
        W::GlobalGet(directory),
        W::RefIsNull,
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::GlobalGet(directory),
    ]);
    require_directory(linker, code)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        literal("imageio", linker),
        literal(".tmp", linker),
        W::GlobalGet(directory),
        W::Call(static_call(
            class,
            Builtin::File,
            "createTempFile",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/io/File;)Ljava/io/File;",
            linker,
        )?),
        W::LocalSet(file),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(file),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(Builtin::IOException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(file),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(IO_ERROR),
        W::LocalGet(file),
        literal("Can't create cache file!", linker),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    Ok(())
}

fn end_cache<R: Read + Seek>(
    file: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let delete = virtual_call(Builtin::File, "delete", "()Z", linker)?;
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend([
        W::LocalGet(file),
        W::Call(delete),
        W::Drop,
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(file),
        W::Call(delete),
        W::Drop,
        W::Else,
    ]);
    Ok(())
}

// Spool the stream into the already-created temporary file. Do not unlink
// and reopen it via Files.copy(REPLACE_EXISTING).
fn spool<R: Read + Seek>(
    class: u32,
    file: u32,
    output: u32,
    bytes: u32,
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    to_path(file, linker, code)?;
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(linker.classes.load("[Ljava/nio/file/OpenOption;")?),
        W::Call(static_call(
            class,
            FILES,
            "newOutputStream",
            "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/OutputStream;",
            linker,
        )?),
        W::LocalSet(output),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    let close = virtual_call(Builtin::OutputStream, "close", "()V", linker)?;
    const SIZE: i32 = 16 * 1024;
    code.extend([
        W::I32Const(SIZE),
        W::ArrayNewDefault(linker.classes.load("[B")?),
        W::LocalSet(bytes),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(bytes),
        W::I32Const(0),
        W::I32Const(SIZE),
        W::Call(virtual_call(
            Builtin::InputStream,
            "read",
            "([BII)I",
            linker,
        )?),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(1),
        W::LocalGet(output),
        W::LocalGet(bytes),
        W::I32Const(0),
        W::LocalGet(count),
        W::Call(virtual_call(
            Builtin::OutputStream,
            "write",
            "([BII)V",
            linker,
        )?),
        W::Br(0),
        W::End,
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalGet(output),
        W::Call(close),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(output),
        W::Call(close),
    ]);
    Ok(())
}

fn read<R: Read + Seek>(
    class: u32,
    file: bool,
    stream: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const DATA: u32 = 1;
    const BUFFER: u32 = 2;
    const WIDTH: u32 = 3;
    const HEIGHT: u32 = 4;
    const KIND: u32 = 5;
    const CACHE: u32 = 6;
    const SINK: u32 = 7;
    require(0, "input == null!", linker, code);
    if linker.image_codec_reachable(true) {
        return provider::read(class, stream, linker, code);
    }
    let input = Builtin::ImageStream(super::super::imagestream::Class::ImageInputStream);
    if stream {
        // Probe only the signature. Unknown input remains open at the
        // caller's original byte and bit position, including nested marks.
        lookup::sniff(input, [DATA, WIDTH, HEIGHT], linker, code)?;
        code.extend([
            W::LocalGet(WIDTH),
            W::I32Const(i32::from(linker.classes.target_release() < 9)),
            W::I32LeU,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        // Once selected, a reader owns the stream even if reading fails.
        let close = virtual_call(input, "close", "()V", linker)?;
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        super::super::documents::read_stream_from(0, DATA, input, linker, code)?;
        code.extend([W::Drop, W::Br(2)]);
        exceptions::close_catch(code);
        code.extend([
            W::LocalGet(0),
            W::Call(close),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    } else {
        if file {
            code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(Builtin::File, "canRead", "()Z", linker)?),
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            exceptions::throw_new_with_message(
                linker.exception(IO_ERROR),
                literal("Can't read input file!", linker),
                code,
            );
            code.push(W::End);
        } else {
            begin_cache(class, CACHE, linker, code)?;
            spool(class, CACHE, SINK, DATA, WIDTH, linker, code)?;
        }
        let bytes = linker.classes.load("[B")?;
        to_path(if file { 0 } else { CACHE }, linker, code)?;
        code.extend([
            W::Call(static_call(
                class,
                FILES,
                "readAllBytes",
                "(Ljava/nio/file/Path;)[B",
                linker,
            )?),
            W::LocalSet(DATA),
            W::I32Const(0),
            W::Call(linker.import(Import::DocumentBuffer)),
            W::LocalTee(BUFFER),
            W::RefAsNonNull,
            W::LocalGet(DATA),
            cast(bytes),
            W::LocalGet(DATA),
            cast(bytes),
            W::ArrayLen,
            W::Call(linker.import(Import::DocumentAppend)),
        ]);
        if !file {
            end_cache(CACHE, linker, code)?;
            read_stream(0, DATA, false, linker, code)?;
            code.extend([W::Drop, W::End]);
        }
    }
    code.extend([
        W::LocalGet(BUFFER),
        W::RefAsNonNull,
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(0),
        W::ArrayNewDefault(linker.classes.load("[I")?),
        W::Call(linker.import(Import::ImageDecode)),
        W::LocalSet(SINK),
        W::LocalSet(KIND),
        W::LocalSet(HEIGHT),
        W::LocalSet(WIDTH),
        W::LocalSet(DATA),
    ]);
    if stream {
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(input, "close", "()V", linker)?),
        ]);
    }
    check_profile(KIND, linker, code);
    // ImageIO.read wraps the reader's ICC component mismatch in IIOException
    // on recent JDKs. Older releases propagate IllegalArgumentException.
    if linker.classes.target_release() < 17 {
        code.extend([
            W::LocalGet(KIND),
            W::I32Const(crate::wasm::archive_runtime::image_storage::PROFILE_CONVERSION_ERROR),
            W::I32Eq, W::If(BlockType::Empty),
        ]);
        throw(Builtin::Desktop(CmmException), linker, code);
        code.extend([
            W::End,
            W::LocalGet(KIND),
            W::I32Const(-2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, linker, code);
    code.extend([
        W::End,
        W::LocalGet(KIND),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    reader::bands::new_image([WIDTH, HEIGHT, KIND, DATA, SINK, DATA, BUFFER], linker, code)?;
    Ok(vec![
        PAYLOAD,
        ValType::Ref(RefType::EXTERNREF),
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}

// Attach external JPEG tables only for a JPEG parameter with tables set.
// Other codecs keep the original, fixed-size options array.
fn jpeg_options<R: Read + Seek>(
    writing: bool,
    scratch: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::image_params::{BASE, READ, WRITE};
    use crate::wasm::bytecode::documents::field;
    let param = if writing { 3 } else { 2 };
    let first = (BASE.len() + if writing { WRITE.len() } else { READ.len() }) as u32;
    let class = l.classes.load_builtin(Builtin::Desktop(if writing {
        JPEGImageWriteParam
    } else {
        JPEGImageReadParam
    }));
    let array = l.classes.load("[I")?;
    b.extend([
        W::LocalSet(scratch),
        W::LocalGet(param),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    field(class, first, param, b);
    b.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(scratch),
        cast(array),
    ]);
    for i in 0..3 {
        field(class, first + i, param, b);
        let desc = if i == 0 {
            "[Ljavax/imageio/plugins/jpeg/JPEGQTable;"
        } else {
            "[Ljavax/imageio/plugins/jpeg/JPEGHuffmanTable;"
        };
        b.push(cast(l.classes.load(desc)?));
    }
    b.extend([
        W::Call(l.import(Import::ImageJpegOptions)),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, l, b);
    b.extend([W::End, W::End, W::End, W::LocalGet(scratch), cast(array)]);
    Ok(())
}

fn check_profile<R: Read + Seek>(status: u32, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    b.extend([
        W::LocalGet(status),
        W::I32Const(crate::wasm::archive_runtime::image_storage::PROFILE_EOF),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::EOFException, l, b);
    b.push(W::End);
}

fn write<R: Read + Seek>(
    class: u32,
    file: bool,
    stream: bool,
    options: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let width = if options { 7 } else { 3 };
    let height = width + 1;
    let out = width + 2;
    let status = width + 3;
    let cache = width + 4;
    require(2, "output == null!", linker, code);
    require(0, "image == null!", linker, code);
    require(1, "formatName == null!", linker, code);
    if !options && linker.image_codec_reachable(false) {
        return provider::write(class, stream, linker, code);
    }
    let image = linker.classes.load_builtin(IMAGE);
    let custom = linker.custom_rendered_image();
    let origin = (options && custom).then_some(cache + 1);
    let text = cache + if origin.is_some() { 3 } else { 1 };
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(image)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if custom {
        writer::rendered::view(out, origin, linker, code)?;
    } else {
        code.extend([W::I32Const(0), W::Return]);
    }
    code.push(W::End);
    let named = |names: &[&str], l: &mut Linker<R>, b: &mut Vec<W<'static>>| {
        for (i, format) in names.iter().enumerate() {
            b.extend([
                W::LocalGet(1),
                literal(format, l),
                W::Call(l.string_equals()),
            ]);
            if i > 0 {
                b.push(W::I32Or);
            }
        }
    };
    // Check the original depth before getRGB can turn a rejected image
    // into an apparently writable 8-bit one. GIF performs palette conversion.
    use crate::wasm::archive_runtime::image_storage::RGB16;
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(RGB16), W::I32Sub, W::I32Const(2), W::I32LtU,
        W::If(BlockType::Empty),
    ]);
    named(&["bmp", "BMP"], linker, code);
    if options {
        code.push(W::LocalTee(status));
    }
    named(&["jpeg", "jpg", "JPEG", "JPG"], linker, code);
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    if options {
        writer::reject_wide(image, out, status, width, height, linker, code)?;
    } else {
        code.extend([W::I32Const(0), W::Return]);
    }
    code.push(W::End);
    if options {
        named(&["wbmp", "WBMP"], linker, code);
        code.push(W::If(BlockType::Empty));
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    code.push(W::End);
    for (slot, method) in [(width, "getWidth"), (height, "getHeight")] {
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(IMAGE, method, "()I", linker)?),
            W::LocalSet(slot),
        ]);
    }
    // Both encoders consume the same options. Reuse the output local until
    // the host replaces it with the encoded byte array.
    let ints = HeapType::Concrete(linker.classes.load("[I")?);
    if options {
        let png = linker.classes.load_builtin(Builtin::Desktop(PngMetadata));
        code.extend([W::LocalGet(4), W::RefTestNonNull(HeapType::Concrete(png)), W::If(BlockType::Empty)]);
        field(png, 13, 4, code);
        code.extend([W::LocalSet(text), W::End]);
        writer::gif::output_metadata(text, linker, code);
        writer::options(out, status, cache, linker, code)?;
        code.push(W::LocalSet(out));
        if let Some(origin) = origin {
            writer::rendered::region(out, origin, linker, code)?;
        }
    }
    let emit_options = |code: &mut Vec<W<'static>>| {
        code.extend([W::LocalGet(out), W::RefCastNullable(ints)]);
    };
    // getRGB handles translated subimages, packed formats and premultiplication.
    let rgb = virtual_call(IMAGE, "getRGB", "(IIII[III)[I", linker)?;
    let read_rgb = |b: &mut Vec<W<'static>>| {
        b.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::I32Const(0),
            W::LocalGet(width),
            W::LocalGet(height),
            W::RefNull(NULL_REF),
            W::I32Const(0),
            W::LocalGet(width),
            W::Call(rgb),
        ]);
    };
    // A custom ComponentSampleModel can use forward RGB offsets,
    // padding or separate banks. Its backing words are not packed BGR.
    // getType also checks the SampleModel's band mapping, which may
    // differ from the image's original storage even for a packed raster.
    let image_type = virtual_call(IMAGE, "getType", "()I", linker)?;
    use crate::wasm::bytecode::documents::field;
    let chars = linker.classes.load("[C")?;
    let name = standard::text(1, linker.runtime_string(), chars);
    code.push(W::Block(BlockType::Empty));
    // Untagged RGB encodings must not store Photo YCC or linear RGB
    // components as sRGB. Use getRGB for the whole image unless the caller
    // explicitly selected raster bands (JDK-6508138, JDK-6508158).
    let converted = text + u32::from(options);
    let components = converted + 1;
    let raster = virtual_call(IMAGE, "getRaster", "()Ljava/awt/image/WritableRaster;", linker)?;
    let elements = virtual_call(Builtin::Desktop(Raster), "getDataElements",
        "(IIIILjava/lang/Object;)Ljava/lang/Object;", linker)?;
    let transfer_elements = |code: &mut Vec<W<'static>>| {
        code.extend([
            W::LocalGet(0), W::Call(raster),
            W::I32Const(0), W::I32Const(0), W::LocalGet(width), W::LocalGet(height),
            W::RefNull(NULL_REF), W::Call(elements),
        ]);
    };
    let model = Builtin::Desktop(ColorModel);
    let get_model = virtual_call(IMAGE, "getColorModel", "()Ljava/awt/image/ColorModel;", linker)?;
    code.extend([W::LocalGet(0), W::Call(image_type), W::I32Eqz]);
    if options {
        code.extend([W::LocalGet(status), W::I32Eqz, W::I32And]);
    }
    code.push(W::If(BlockType::Empty));
    named(&["png", "PNG", "bmp", "BMP", "jpg", "JPG", "jpeg", "JPEG"], linker, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(get_model),
        W::Call(virtual_call(model, "getColorSpace", "()Ljava/awt/color/ColorSpace;", linker)?),
        cast(linker.classes.load_builtin(color_space::SPACE)),
        W::StructGet {
            struct_type_index: linker.classes.load_builtin(color_space::SPACE),
            field_index: 0,
        },
        W::LocalTee(converted),
        W::I32Const(color_space::PHOTO_YCC),
        W::I32Eq,
        W::LocalGet(converted),
        W::I32Const(color_space::LINEAR_RGB),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(0),
        W::Call(get_model),
        W::Call(virtual_call(model, "hasAlpha", "()Z", linker)?),
        W::I32Const(1),
        W::I32Add, // TYPE_INT_RGB or TYPE_INT_ARGB
        W::Else,
        W::I32Const(0),
        W::End,
        W::LocalSet(converted),
        W::End,
        W::End,
        W::LocalGet(converted),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(status),
        W::Else,
    ]);
    field(image, 2, 0, code);
    code.extend([W::I32Const(10), W::I32GeU]);
    if options {
        // write_bands leaves a flag in the status local until the host call.
        code.extend([W::LocalGet(status), W::I32Or]);
    }
    // Reuse status for the logical component layout (5 RGB, 6 RGBA,
    // 7 associated RGBA, 10/11 byte/short gray), or zero for the normal packed path.
    use crate::wasm::archive_runtime::image_storage::{PNG_COMPONENTS, RGB8, XYZ_ALPHA8};
    field(image, 2, 0, code);
    code.extend([
        W::LocalTee(status),
        W::I32Const(5), W::I32Sub, W::I32Const(3), W::I32LtU,
        W::LocalGet(status), W::I32Const(10), W::I32Sub, W::I32Const(2), W::I32LtU, W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(status), W::I32Const(0),
        W::LocalGet(0), W::Call(image_type), W::I32Eqz,
    ]);
    field(image, 3, 0, code);
    code.extend([
        W::RefTestNonNull(ints), W::I32Eqz, W::I32Or, W::Select,
        W::Else, W::I32Const(0), W::End,
        W::LocalTee(components), W::LocalTee(status), W::I32Or,
        W::If(BlockType::Empty),
    ]);
    code.extend(name.clone());
    code.extend([
        W::ArrayLen,
        W::I32Const(3),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    for (i, ch) in b"png".iter().enumerate() {
        code.extend(name.clone());
        code.extend([
            W::I32Const(i as i32),
            W::ArrayGetU(chars),
            W::I32Const(32),
            W::I32Or,
            W::I32Const(i32::from(*ch)),
            W::I32Eq,
        ]);
        if i > 0 {
            code.push(W::I32And);
        }
    }
    code.push(W::If(BlockType::Empty));
    if !options {
        // Keep the convenience path in sync with PNG writer SPI selection.
        field(image, 2, 0, code);
        code.extend([
            W::I32Const(crate::wasm::archive_runtime::image_storage::CMYK8),
            W::I32Eq, W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End,
        ]);
    }
    // Linear RGB and XYZ keep association in the ColorModel. The
    // packed fast path already supplies straight samples in logical order.
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(RGB8), W::I32Sub, W::I32Const(XYZ_ALPHA8 - RGB8), W::I32LeU,
        W::If(BlockType::Empty),
        W::LocalGet(0), W::Call(virtual_call(IMAGE, "isAlphaPremultiplied", "()Z", linker)?),
        W::If(BlockType::Empty), W::I32Const(7), W::LocalSet(status), W::Else,
    ]);
    field(image, 3, 0, code);
    code.extend([
        W::RefTestNonNull(ints), W::I32Eqz, W::If(BlockType::Empty),
    ]);
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(RGB8), W::I32Sub, W::I32Const(1), W::I32And,
        W::I32Const(5), W::I32Add, W::LocalSet(status),
        W::End, W::End, W::End,
    ]);
    // The array parameter accepts byte[], short[] and int[]. For
    // custom rasters transfer elements in band order before unpremultiplying.
    code.extend([
        W::LocalGet(status), W::If(BlockType::Result(PAYLOAD)),
    ]);
    transfer_elements(code);
    code.push(W::Else);
    field(image, 3, 0, code);
    code.extend([
        W::End, W::RefCastNonNull(RefType::ARRAYREF.heap_type),
        W::LocalGet(width), W::LocalGet(height),
    ]);
    code.extend([W::I32Const(PNG_COMPONENTS), W::LocalGet(status), W::I32Or]);
    field(image, 2, 0, code);
    code.extend([
        W::LocalGet(status), W::Select,
        W::LocalGet(width),
    ]);
    field(image, 4, 0, code);
    code.extend([W::LocalGet(status), W::Select, W::I32Const(0)]);
    field(image, 5, 0, code);
    code.extend([W::LocalGet(status), W::Select]);
    emit_options(code);
    code.extend([
        W::I32Const(0), W::ArrayNewDefault(linker.classes.load("[B")?),
    ]);
    image::color_model::indexed::image_table(image, linker, code)?;
    if options {
        code.extend([W::LocalGet(text), W::Call(linker.import(Import::ImagePngSamplesText))]);
    } else {
        code.push(W::Call(linker.import(Import::ImagePngSamples)));
    }
    code.extend([W::LocalSet(status), W::LocalSet(out)]);
    if options {
        code.extend([
            W::LocalGet(status),
            W::I32Const(-2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::ArrayIndexOutOfBoundsException, linker, code);
        code.extend([
            W::End,
            W::LocalGet(status),
            W::I32Const(-3),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::RuntimeException),
            literal("Number of bands not 1-4!", linker),
            code,
        );
        code.push(W::End);
    }
    code.extend([W::Br(4), W::End, W::End, W::End]);
    use crate::wasm::archive_runtime::image_storage::{GRAY_INDEXED, GRAY4};
    // Read JPEG and TIFF raster samples directly. getRGB would apply a
    // transfer curve to gray, lose 16-bit precision and unpremultiply colors.
    let array = linker.classes.load("[I")?;
    let color = |b: &mut Vec<W<'static>>| {
        field(image, 2, 0, b);
        b.extend([W::I32Const(1), W::I32Sub, W::I32Const(7), W::I32LtU]);
    };
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(10),
        W::I32LtU,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    named(&["jpeg", "jpg", "JPEG", "JPG"], linker, code);
    code.extend([W::Else, W::I32Const(0), W::End, W::LocalSet(status)]);
    if linker.classes.target_release() >= 9 {
        field(image, 2, 0, code);
        code.extend([
            W::I32Const(10),
            W::I32Sub,
            W::I32Const(GRAY4 - 10),
            W::I32LeU,
        ]);
        field(image, 2, 0, code);
        code.extend([W::I32Const(GRAY_INDEXED), W::I32Eq, W::I32Or]);
        // TIFF accepts the original unsigned shorts. Going through
        // BufferedImage.getRGB would reduce each channel to eight bits.
        field(image, 2, 0, code);
        code.extend([
            W::I32Const(crate::wasm::archive_runtime::image_storage::GRAY_AUX8),
            W::I32Sub, W::I32Const(6), W::I32LtU, W::I32Or,
        ]);
        field(image, 2, 0, code);
        code.extend([
            W::I32Const(crate::wasm::archive_runtime::image_storage::GRAY_ALPHA8),
            W::I32Sub, W::I32Const(2), W::I32LtU, W::I32Or,
        ]);
        if options {
            color(code);
            code.extend([
                W::LocalGet(out),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(0),
                W::Else,
                W::LocalGet(out),
                cast(array),
                W::ArrayLen,
                W::I32Const(17),
                W::I32GtU,
                W::End,
                W::I32And,
                W::I32Or,
            ]);
        }
        // Custom TIFF components must preserve premultiplication even
        // without a source-band selection.
        code.extend([W::LocalGet(components), W::I32Or, W::If(BlockType::Empty)]);
        named(&["tiff", "tif", "TIFF", "TIF"], linker, code);
        code.extend([
            W::If(BlockType::Empty),
            W::I32Const(2),
            W::LocalSet(status),
            W::End,
            W::End,
        ]);
    }
    // BMP can pack opaque RGB, gray and indexed samples directly.
    named(&["bmp", "BMP"], linker, code);
    code.push(W::If(BlockType::Empty));
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(crate::wasm::archive_runtime::image_storage::GRAY_ALPHA8),
        W::I32Sub,
        W::I32Const(2),
        W::I32GeU,
        W::If(BlockType::Empty),
        W::I32Const(4),
        W::LocalSet(status),
        W::End,
        W::End,
    ]);
    // Indexed and byte-gray GIFs already contain one sample per pixel.
    field(image, 2, 0, code);
    code.extend([W::I32Const(GRAY_INDEXED), W::I32Eq]);
    field(image, 2, 0, code);
    code.extend([
        W::I32Const(12),
        W::I32Sub,
        W::I32Const(GRAY4 - 12),
        W::I32LeU,
        W::I32Or,
    ]);
    field(image, 2, 0, code);
    code.extend([W::I32Const(10), W::I32Eq, W::I32Or, W::If(BlockType::Empty)]);
    named(&["gif", "GIF"], linker, code);
    code.extend([
        W::If(BlockType::Empty),
        W::I32Const(3),
        W::LocalSet(status),
        W::End,
        W::End,
    ]);
    code.push(W::End); // raw sample selection
    code.extend([
        W::LocalGet(status),
        W::If(BlockType::Empty),
        W::LocalGet(out),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    for value in [
        1,
        0,
        0,
        0,
        0,
        i32::MAX,
        i32::MAX,
        1,
        1,
        0,
        0,
        75,
        0,
        0,
        0,
        0,
        3,
    ] {
        code.push(W::I32Const(value));
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 17,
        },
        W::LocalSet(out),
        // With a synthetic options array keep the default GIF interlace policy.
        W::LocalGet(status),
        W::I32Const(3),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(out),
        cast(array),
        W::I32Const(13),
        W::I32Const(3),
        W::ArraySet(array),
        W::End,
        W::End,
    ]);
    // JPEG, BMP and GIF have no tiles. TIFF does not use BMP orientation or progressive
    // passes. Reuse the corresponding pair of slots for stride and base.
    for (index, slot) in [(1, 4), (2, 5)] {
        code.extend([
            W::LocalGet(out),
            cast(array),
            W::I32Const(index),
            W::I32Const(index + 11),
            W::LocalGet(status),
            W::I32Const(2),
            W::I32Ne,
            W::Select,
        ]);
        // getDataElements returns a dense, zero-based raster.
        code.push(if slot == 4 { W::LocalGet(width) } else { W::I32Const(0) });
        field(image, slot, 0, code);
        code.extend([W::LocalGet(components), W::Select, W::ArraySet(array)]);
    }
    code.extend([W::Else, W::I32Const(0), W::LocalSet(components), W::End]);
    code.extend(name);
    code.extend([W::LocalGet(status), W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(components), W::If(BlockType::Result(PAYLOAD))]);
    transfer_elements(code);
    code.push(W::Else);
    field(image, 3, 0, code);
    code.extend([W::End, W::Else]);
    read_rgb(code);
    code.extend([
        W::End,
        W::RefCastNonNull(RefType::ARRAYREF.heap_type),
        W::LocalGet(width),
        W::LocalGet(height),
        W::LocalGet(components),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(components), W::I32Const(PNG_COMPONENTS), W::I32Or,
        W::Else,
        W::LocalGet(status),
        W::I32Const(2),
        W::I32GeU,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(image, 2, 0, code);
    code.extend([
        W::Else,
        W::LocalGet(converted),
        W::LocalGet(0),
        W::Call(image_type),
        W::LocalGet(converted),
        W::Select,
        W::End, W::End,
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
    emit_options(code);
    // The byte-array argument provides the result type and may carry the
    // caller's tables. The runtime reads it without retaining or mutating it.
    let bytes = linker.classes.load("[B")?;
    if options {
        code.extend([
            W::LocalGet(4),
            W::RefTestNonNull(HeapType::Concrete(bytes)),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(4),
            W::Else,
            W::I32Const(0),
            W::ArrayNewDefault(bytes),
            W::End,
            cast(bytes),
        ]);
    } else {
        code.extend([W::I32Const(0), W::ArrayNewDefault(bytes)]);
    }
    image::color_model::indexed::image_table(image, linker, code)?;
    if options {
        code.extend([W::LocalGet(text), W::Call(linker.import(Import::ImageEncodeText))]);
    } else {
        code.push(W::Call(linker.import(Import::ImageEncode)));
    }
    code.extend([W::LocalSet(status), W::LocalSet(out)]);
    if options {
        code.extend([
            W::LocalGet(status),
            W::I32Const(-2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::ArrayIndexOutOfBoundsException, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::End,
        W::LocalGet(status),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, linker, code);
    code.extend([
        W::End,
        W::LocalGet(status),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    if stream {
        let output = Builtin::ImageStream(super::super::imagestream::Class::ImageOutputStream);
        let flush = virtual_call(output, "flush", "()V", linker)?;
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        // The encoder has finished using width and status. Track the GIF
        // section across the catch without calling back into a failing stream.
        writer::gif::write_stream(output, out, width, height, status, linker, code)?;
        code.push(W::Br(2));
        exceptions::close_catch(code);
        code.push(W::LocalSet(cache));
        // ImageIO.write flushes caller-owned streams even on failure.
        // For an explicit ImageWriter the caller manages the stream.
        if !options {
            code.extend([W::LocalGet(2), W::Call(flush)]);
        }
        code.extend([
            W::LocalGet(cache),
            W::RefTestNonNull(HeapType::Concrete(
                linker.classes.load_builtin(Builtin::IOException),
            )),
            W::If(BlockType::Empty),
        ]);
        writer::gif::wrap_failure(status, cache, linker, code);
        code.extend([
            W::LocalGet(1),
            literal("png", linker),
            W::Call(virtual_call(
                Builtin::String,
                "equalsIgnoreCase",
                "(Ljava/lang/String;)Z",
                linker,
            )?),
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::new_throwable(
            linker.exception(IO_ERROR),
            W::LocalGet(cache),
            literal("I/O error writing PNG file!", linker),
            true,
        ));
        code.extend([W::Throw(exceptions::TAG), W::End]);
        code.extend([
            W::End,
            W::LocalGet(cache),
            W::Throw(exceptions::TAG),
            W::End,
            W::LocalGet(2),
            W::Call(flush),
        ]);
    } else {
        if !file {
            begin_cache(class, cache, linker, code)?;
        }
        to_path(if file { 2 } else { cache }, linker, code)?;
        code.extend([
            W::LocalGet(out),
            W::I32Const(0),
            W::ArrayNewDefault(linker.classes.load("[Ljava/nio/file/OpenOption;")?),
            W::Call(static_call(
                class,
                FILES,
                "write",
                "(Ljava/nio/file/Path;[B[Ljava/nio/file/OpenOption;)Ljava/nio/file/Path;",
                linker,
            )?),
            W::Drop,
        ]);
        if !file {
            // The complete encoded image is still live. Keep the cache file
            // visible during the callback without reopening and reading it.
            code.extend([
                W::LocalGet(2),
                W::LocalGet(out),
                W::I32Const(0),
                W::LocalGet(out),
                cast(linker.classes.load("[B")?),
                W::ArrayLen,
                W::Call(virtual_call(
                    Builtin::OutputStream,
                    "write",
                    "([BII)V",
                    linker,
                )?),
            ]);
            end_cache(cache, linker, code)?;
            code.extend([
                W::LocalGet(2),
                W::LocalGet(out),
                W::Call(virtual_call(
                    Builtin::OutputStream,
                    "write",
                    "([B)V",
                    linker,
                )?),
                W::End,
                W::LocalGet(2),
                W::Call(virtual_call(Builtin::OutputStream, "flush", "()V", linker)?),
            ]);
        }
    }
    code.push(W::I32Const(1));
    let mut locals = vec![ValType::I32, ValType::I32, PAYLOAD, ValType::I32, PAYLOAD];
    if origin.is_some() {
        locals.extend([ValType::I32; 2]);
    }
    if options {
        locals.push(ValType::Ref(RefType::EXTERNREF));
    }
    locals.extend([ValType::I32; 2]);
    Ok(locals)
}

// An input stream supplied by the caller remains open. A URL stream belongs
// to ImageIO and must also be closed when the decoder rejects the input.
fn read_url<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INPUT: u32 = 1;
    const TEMP: u32 = 2;
    require(0, "input == null!", linker, code);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Url,
            "openStream",
            "()Ljava/io/InputStream;",
            linker,
        )?),
        W::LocalSet(INPUT),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(TEMP),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(Builtin::IOException),
        )),
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(IO_ERROR),
        W::LocalGet(TEMP),
        literal("Can't get input stream from URL!", linker),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(TEMP),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    let read = static_call(
        class,
        Builtin::Desktop(ImageIo),
        "read",
        "(Ljava/io/InputStream;)Ljava/awt/image/BufferedImage;",
        linker,
    )?;
    let close = virtual_call(Builtin::InputStream, "close", "()V", linker)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(INPUT),
        W::Call(read),
        W::LocalSet(TEMP),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalGet(INPUT),
        W::Call(close),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(INPUT),
        W::Call(close),
        W::LocalGet(TEMP),
    ]);
    Ok(vec![PAYLOAD; 2])
}
