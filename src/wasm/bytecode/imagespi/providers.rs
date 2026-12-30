use super::*;
fn copy<R: Read + Seek>(
    array: &str,
    source: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ty = l.classes.load(array)?;
    c.extend([
        W::LocalGet(source),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NIL,
        W::Else,
        W::LocalGet(source),
        cast(ty),
        W::ArrayLen,
        W::ArrayNewDefault(ty),
        W::LocalTee(tmp),
        cast(ty),
        W::I32Const(0),
        W::LocalGet(source),
        cast(ty),
        W::I32Const(0),
        W::LocalGet(source),
        cast(ty),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_dst: ty,
            array_type_index_src: ty,
        },
        W::LocalGet(tmp),
        W::End,
    ]);
    Ok(())
}
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(k, n, d, _) = m;
    if streams::source(k).is_some() {
        return streams::provider(m, class, l, c);
    }
    let mut locals = vec![];
    match n {
        "<init>" if d == "()V" => {}
        "<init>" => {
            for p in 1..=2 {
                required(p, l, c);
                store(class, p - 1, p, c)
            }
            match k {
                ImageInputStreamSpi | ImageOutputStreamSpi => {
                    required(3, l, c);
                    store(class, 2, 3, c)
                }
                ImageReaderWriterSpi | ImageReaderSpi | ImageWriterSpi => {
                    let child = k != ImageReaderWriterSpi;
                    let tmp = if child { 19 } else { 17 };
                    locals.push(PAYLOAD);
                    required(6, l, c);
                    for p in 3..tmp {
                        let i = match (child, p) {
                            (true, 7 | 8) => p + 9,
                            (true, 9..) => p - 3,
                            _ => p - 1,
                        };
                        let array = match i {
                            2 | 3 | 4 | 9 | 10 | 14 | 15 | 17 => Some("[Ljava/lang/String;"),
                            16 => Some("[Ljava/lang/Class;"),
                            _ => None,
                        };
                        if let Some(a) = array {
                            if matches!(i, 2 | 16) {
                                required(p, l, c);
                                c.extend([
                                    W::LocalGet(p),
                                    cast(l.classes.load(a)?),
                                    W::ArrayLen,
                                    W::I32Eqz,
                                ]);
                                reject(BAD, l, c);
                            } else {
                                c.extend([
                                    W::LocalGet(p),
                                    W::RefIsNull,
                                    W::I32Eqz,
                                    W::If(BlockType::Empty),
                                    W::LocalGet(p),
                                    cast(l.classes.load(a)?),
                                    W::ArrayLen,
                                    W::I32Eqz,
                                    W::If(BlockType::Empty),
                                    NIL,
                                    W::LocalSet(p),
                                    W::End,
                                    W::End,
                                ]);
                            }
                            c.extend([W::LocalGet(0), cast(class)]);
                            copy(a, p, tmp, l, c)?;
                            c.push(W::StructSet {
                                struct_type_index: class,
                                field_index: i,
                            });
                        } else {
                            store(class, i, p, c)
                        }
                    }
                }
                _ => {}
            }
        }
        "onRegistration" | "onDeregistration" => {}
        "canUseCacheFile" | "needsCacheFile" => c.push(W::I32Const(0)),
        "isFormatLossless" => c.push(W::I32Const(1)),
        "createInputStreamInstance" | "createOutputStreamInstance"
            if d.starts_with("(Ljava/lang/Object;)") =>
        {
            let sig = d.replace("Object;)", "Object;ZLjava/io/File;)");
            c.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::I32Const(1),
                NIL,
                call(io(k), n, &sig, l)?,
            ])
        }
        "createReaderInstance" | "createWriterInstance" if d.starts_with("()") => {
            c.extend([
                W::LocalGet(0),
                NIL,
                call(io(k), n, &d.replace("()", "(Ljava/lang/Object;)"), l)?,
            ]);
        }
        "isOwnReader" | "isOwnWriter" => {
            required(1, l, c);
            field(class, 5, 0, c);
            c.extend([
                W::LocalGet(1),
                W::Call(l.object_class_function()),
                call(Builtin::Class, "getName", "()Ljava/lang/String;", l)?,
                W::Call(l.string_equals()),
            ]);
        }
        "getStreamMetadataFormat" | "getImageMetadataFormat" => {
            required(1, l, c);
            if n == "getImageMetadataFormat" {
                c.push(W::Call(concat::word("com.sun.imageio.plugins.wbmp.WBMPMetadataFormat", l)));
                field(class, 13, 0, c);
                c.extend([
                    W::Call(l.string_equals()),
                    W::LocalGet(1),
                ]);
                field(class, 12, 0, c);
                c.extend([
                    W::Call(l.string_equals()),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::Call(static_call(
                        class,
                        api("com/sun/imageio/plugins/wbmp/WBMPMetadataFormat"),
                        "getInstance",
                        "()Ljavax/imageio/metadata/IIOMetadataFormat;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
            }
            field(
                class,
                if n == "getStreamMetadataFormat" {
                    6
                } else {
                    11
                },
                0,
                c,
            );
            c.extend([
                W::LocalGet(1),
                W::Call(concat::word("javax_imageio_1.0", l)),
                W::Call(l.string_equals()),
                W::I32And,
                W::I32Eqz,
            ]);
            reject(BAD, l, c);
            c.push(W::Call(static_call(
                class,
                api("javax/imageio/metadata/IIOMetadataFormatImpl"),
                "getStandardFormatInstance",
                "()Ljavax/imageio/metadata/IIOMetadataFormat;",
                l,
            )?))
        }
        _ => {
            let slot = match n {
                "getVendorName" => 0,
                "getVersion" => 1,
                "getInputClass" | "getOutputClass" | "getFormatNames" => 2,
                "getFileSuffixes" => 3,
                "getMIMETypes" => 4,
                "getPluginClassName" => 5,
                "isStandardStreamMetadataFormatSupported" => 6,
                "getNativeStreamMetadataFormatName" => 7,
                "getExtraStreamMetadataFormatNames" => 9,
                "isStandardImageMetadataFormatSupported" => 11,
                "getNativeImageMetadataFormatName" => 12,
                "getExtraImageMetadataFormatNames" => 14,
                "getInputTypes" | "getOutputTypes" => 16,
                "getImageWriterSpiNames" | "getImageReaderSpiNames" => 17,
                _ => {
                    throw(Builtin::UnsupportedOperationException, l, c);
                    return Ok(locals);
                }
            };
            field(class, slot, 0, c);
            if d.starts_with("()[") {
                c.push(W::LocalSet(1));
                locals.extend([PAYLOAD, PAYLOAD]);
                copy(&d[2..], 1, 2, l, c)?;
            }
        }
    }
    Ok(locals)
}
