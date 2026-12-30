//! Built-in codecs participate in the same ordering graph as application SPIs.
//! Each format needs its own Java class because registration replaces by class.
use super::*;
use crate::wasm::bytecode::desktop::{self, Class as Desktop};

pub(in crate::wasm::bytecode) struct Format {
    pub key: &'static str,
    providers: [&'static str; 2],
    pub names: &'static [&'static str],
    pub suffixes: &'static [&'static str],
    pub mime: &'static [&'static str],
}

impl Format {
    pub fn provider(&self, read: bool) -> &'static str {
        self.providers[usize::from(!read)]
    }
}

macro_rules! codec {
    ($key:literal, $prefix:literal, $names:expr, $suffixes:expr, $mime:expr) => {
        Format {
            key: $key,
            providers: [
                concat!(
                    "com/sun/imageio/plugins/",
                    $key,
                    "/",
                    $prefix,
                    "ImageReaderSpi"
                ),
                concat!(
                    "com/sun/imageio/plugins/",
                    $key,
                    "/",
                    $prefix,
                    "ImageWriterSpi"
                ),
            ],
            names: $names,
            suffixes: $suffixes,
            mime: $mime,
        }
    };
}

// Index + 1 matches ImageSniff.
pub(in crate::wasm::bytecode) const FORMATS: &[Format] = &[
    codec!(
        "tiff",
        "TIFF",
        &["tif", "TIF", "tiff", "TIFF"],
        &["tif", "tiff"],
        &["image/tiff"]
    ),
    codec!(
        "png",
        "PNG",
        &["png", "PNG"],
        &["png"],
        &["image/png", "image/x-png"]
    ),
    codec!("gif", "GIF", &["gif", "GIF"], &["gif"], &["image/gif"]),
    codec!("bmp", "BMP", &["bmp", "BMP"], &["bmp"], &["image/bmp"]),
    codec!(
        "jpeg",
        "JPEG",
        &["JPEG", "jpeg", "JPG", "jpg"],
        &["jpg", "jpeg"],
        &["image/jpeg"]
    ),
    codec!(
        "wbmp",
        "WBMP",
        &["wbmp", "WBMP"],
        &["wbmp"],
        &["image/vnd.wap.wbmp"]
    ),
];

pub(super) fn entries(read: bool) -> &'static [Entry] {
    if read {
        &[
            (
                "getDescription",
                "(Ljava/util/Locale;)Ljava/lang/String;",
                1,
                &[],
            ),
            (
                "canDecodeInput",
                "(Ljava/lang/Object;)Z",
                1,
                &["java/io/IOException"],
            ),
            (
                "createReaderInstance",
                "(Ljava/lang/Object;)Ljavax/imageio/ImageReader;",
                1,
                &["java/io/IOException"],
            ),
            ("isOwnReader", "(Ljavax/imageio/ImageReader;)Z", 1, &[]),
        ]
    } else {
        &[
            (
                "getDescription",
                "(Ljava/util/Locale;)Ljava/lang/String;",
                1,
                &[],
            ),
            (
                "canEncodeImage",
                "(Ljavax/imageio/ImageTypeSpecifier;)Z",
                1,
                &[],
            ),
            (
                "createWriterInstance",
                "(Ljava/lang/Object;)Ljavax/imageio/ImageWriter;",
                1,
                &["java/io/IOException"],
            ),
            ("isOwnWriter", "(Ljavax/imageio/ImageWriter;)Z", 1, &[]),
            ("isFormatLossless", "()Z", 1, &[]),
        ]
    }
}

fn strings<R: Read + Seek>(values: &[&str], l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    for value in values {
        c.push(W::Call(concat::word(value, l)));
    }
    c.push(W::ArrayNewFixed {
        array_type_index: l.classes.load("[Ljava/lang/String;")?,
        array_size: values.len() as u32,
    });
    Ok(())
}

pub(super) fn install<R: Read + Seek>(
    category: Class,
    list: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if !matches!(category, ImageReaderSpi | ImageWriterSpi) {
        return Ok(());
    }
    let read = category == ImageReaderSpi;
    let stream = api(if read {
        "javax/imageio/stream/ImageInputStream"
    } else {
        "javax/imageio/stream/ImageOutputStream"
    });
    let ty = l.classes.load_builtin(stream);
    for (id, f) in FORMATS.iter().enumerate() {
        let class = CodecSpi(id as u8, read);
        if class.since() > l.classes.target_release() {
            continue;
        }
        c.extend([
            W::LocalGet(list),
            W::Call(concat::word("unjw", l)),
            W::Call(concat::word("1.0", l)),
        ]);
        strings(f.names, l, c)?;
        strings(f.suffixes, l, c)?;
        strings(f.mime, l, c)?;
        c.push(W::Call(concat::word(
            if read {
                "unjw.internal.CodecReader"
            } else {
                "unjw.internal.CodecWriter"
            },
            l,
        )));
        for stream in [true, false] {
            let standard = if stream {
                matches!(f.key, "gif" | "jpeg" | "wbmp")
            } else {
                read || f.key != "tiff"
            };
            let native = match (f.key, stream) {
                ("gif" | "jpeg" | "tiff", _) => {
                    let part = if stream { "stream" } else { "image" };
                    Some(format!("javax_imageio_{}_{part}_1.0", f.key))
                }
                ("wbmp", false) if !read => None,
                (_, false) => Some(format!("javax_imageio_{}_1.0", f.key)),
                _ => None,
            };
            c.extend([
                W::I32Const(standard as i32),
                native.map_or(NIL, |value| W::Call(concat::word(&value, l))),
                if read && !stream && f.key == "wbmp" {
                    W::Call(concat::word("com.sun.imageio.plugins.wbmp.WBMPMetadataFormat", l))
                } else {
                    NIL
                },
                NIL,
                NIL,
            ]);
        }
        c.extend([
            W::Call(l.class_mirror(ty).1),
            W::ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/lang/Class;")?,
                array_size: 1,
            },
        ]);
        strings(&[&f.provider(!read).replace('/', ".")], l, c)?;
        c.extend([
            W::StructNew(l.builtin_instance(io(class))),
            call(LIST, "add", HAS, l)?,
            W::Drop,
        ]);
    }
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    id: u8,
    read: bool,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let f = &FORMATS[id as usize];
    let codec = Builtin::Desktop(if read {
        Desktop::CodecReader
    } else {
        Desktop::CodecWriter
    });
    let slot = if read { 12 } else { 8 };
    match name {
        "getDescription" => {
            let role = match (matches!(f.key, "bmp" | "jpeg" | "wbmp"), read) {
                (true, true) => "Image Reader",
                (true, false) => "Image Writer",
                (false, true) => "image reader",
                (false, false) => "image writer",
            };
            let description = format!("Standard {} {role}", f.key.to_ascii_uppercase());
            c.push(W::Call(concat::word(&description, l)));
        }
        "isFormatLossless" => c.push(W::I32Const(i32::from(f.key != "jpeg"))),
        "canEncodeImage" => {
            c.push(W::I32Const(1));
            return desktop::can_encode(f.key, 1, l, c);
        }
        "canDecodeInput" => {
            let input = api("javax/imageio/stream/ImageInputStream");
            let ty = l.classes.load_builtin(input);
            c.extend([
                W::Call(l.class_mirror(ty).1),
                W::LocalGet(1),
                call(Builtin::Class, "isInstance", HAS, l)?,
                W::If(BlockType::Result(INT)),
                W::LocalGet(1),
                W::LocalSet(0),
            ]);
            desktop::sniff(input, [2, 3, 4], l, c)?;
            c.extend([
                W::LocalGet(3),
                W::I32Const(i32::from(id) + 1),
                W::I32Eq,
                W::Else,
                W::I32Const(0),
                W::End,
            ]);
            return Ok(vec![PAYLOAD, INT, INT]);
        }
        "createReaderInstance" | "createWriterInstance" => {
            let ty = l.builtin_instance(codec);
            c.extend([W::StructNewDefault(ty), W::LocalSet(2)]);
            threads::store(ty, 2, 0, W::LocalGet(0), c);
            threads::store(ty, 2, slot, W::Call(concat::word(f.key, l)), c);
            c.push(W::LocalGet(2));
            return Ok(vec![PAYLOAD]);
        }
        "isOwnReader" | "isOwnWriter" => {
            required(1, l, c);
            let ty = l.classes.load_builtin(codec);
            c.push(W::LocalGet(1));
            l.type_test(ty, c);
            c.push(W::If(BlockType::Result(INT)));
            field(ty, slot, 1, c);
            c.extend([
                W::Call(concat::word(f.key, l)),
                W::Call(l.string_equals()),
                W::Else,
                W::I32Const(0),
                W::End,
            ]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
