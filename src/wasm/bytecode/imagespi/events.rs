//! Listener callbacks execute on the codec caller's thread.
use super::*;
fn argc(d: &str) -> u32 {
    let mut rest = &d[1..];
    let mut n = 0;
    while !rest.starts_with(')') {
        rest = rest.trim_start_matches('[');
        rest = if rest.starts_with('L') {
            rest.split_once(';').unwrap().1
        } else {
            &rest[1..]
        };
        n += 1;
    }
    n
}
fn image<R: Read + Seek>(
    class: u32,
    n: &str,
    d: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    match n {
        "<init>" => {
            required(1, l, c);
            store(
                class,
                d.starts_with("(Ljava/awt/image/Raster;") as u32,
                1,
                c,
            );
            store(class, 2, 2, c);
            store(class, 3, 3, c)
        }
        "getRenderedImage" => field(class, 0, 0, c),
        "getRaster" => field(class, 1, 0, c),
        "hasRaster" => {
            field(class, 1, 0, c);
            c.extend([W::RefIsNull, W::I32Eqz])
        }
        "setRaster" | "setRenderedImage" => {
            let slot = (n == "setRaster") as u32;
            required(1, l, c);
            store(class, slot, 1, c);
            threads::store(class, 0, 1 - slot, NIL, c)
        }
        "getThumbnails" => field(class, 2, 0, c),
        "getMetadata" => field(class, 3, 0, c),
        "setThumbnails" => store(class, 2, 1, c),
        "setMetadata" => store(class, 3, 1, c),
        "getNumThumbnails" => {
            field(class, 2, 0, c);
            c.extend([
                W::RefIsNull,
                W::If(BlockType::Result(INT)),
                W::I32Const(0),
                W::Else,
            ]);
            field(class, 2, 0, c);
            c.extend([call(api("java/util/List"), "size", "()I", l)?, W::End]);
        }
        "getThumbnail" => {
            field(class, 2, 0, c);
            c.push(W::RefIsNull);
            reject(api("java/lang/IndexOutOfBoundsException"), l, c);
            field(class, 2, 0, c);
            c.extend([W::LocalGet(1), call(api("java/util/List"), "get", AT, l)?]);
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(())
}
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(owner, n, d, _) = m;
    if owner == IIOImage {
        image(class, n, d, l, c)?;
        return Ok(vec![]);
    }
    let read = owner == ImageReader;
    if read && matches!(n, "getImageMetadata" | "getStreamMetadata") && d.contains("Ljava/util/Set;") {
        return select_metadata(n == "getImageMetadata", l, c);
    }
    if read && matches!(n, "setInput" | "reset" | "dispose") {
        use wasm_encoder::{HeapType, RefType};
        let codec = l.classes.load_builtin(Builtin::Desktop(
            crate::wasm::bytecode::desktop::Class::CodecReader,
        ));
        c.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(codec)),
            W::If(BlockType::Empty),
        ]);
        if n == "setInput" {
            let input = l
                .classes
                .load_builtin(api("javax/imageio/stream/ImageInputStream"));
            c.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Call(l.class_mirror(input).1),
                W::LocalGet(1),
                call(Builtin::Class, "isInstance", HAS, l)?,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            throw(BAD, l, c);
            c.extend([W::End, W::End]);
        }
        threads::store(codec, 0, 16, W::I32Const(0), c);
        threads::store(codec, 0, 17, NIL, c);
        threads::store(codec, 0, 13, W::RefNull(RefType::EXTERNREF.heap_type), c);
        c.push(W::End);
    }
    let abort = if read { 11 } else { 7 };
    let warning = if read { 7 } else { 4 };
    let locale = if read { 6 } else { 3 };
    let count = argc(d);
    let tmp = count + 1;
    let mut locals = vec![];
    match n {
        "<init>" => store(class, 0, 1, c),
        "getOriginatingProvider" => {
            // Revisit earlier ImageIO lookups so built-in codecs also have
            // an originating SPI when the application observes it.
            registry::registry_slot(l);
            field(class, 0, 0, c);
        }
        "getInput" | "getOutput" => field(class, 1, 0, c),
        "isSeekForwardOnly" => field(class, 2, 0, c),
        "isIgnoringMetadata" => field(class, 3, 0, c),
        "getMinIndex" => field(class, 4, 0, c),
        "getLocale" => field(class, locale, 0, c),
        "getAvailableLocales" => field(class, locale - 1, 0, c),
        "setLocale" => store(class, locale, 1, c),
        "setInput" | "setOutput" => {
            store(class, 1, 1, c);
            if read {
                // ImageReader only initializes the flags and minIndex when
                // installing a non-null input. reset() detaches the stream.
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                for slot in 2..=4 {
                    threads::store(
                        class,
                        0,
                        slot,
                        if slot <= count {
                            W::LocalGet(slot)
                        } else {
                            W::I32Const(0)
                        },
                        c,
                    )
                }
                c.push(W::End);
            }
        }
        "abort" | "clearAbortRequest" => {
            threads::store(class, 0, abort, W::I32Const((n == "abort") as i32), c)
        }
        "abortRequested" => field(class, abort, 0, c),
        "dispose" => {}
        "reset" => {
            for i in 1..=abort {
                if read && (2..=4).contains(&i) {
                    continue;
                }
                threads::store(
                    class,
                    0,
                    i,
                    if i == abort { W::I32Const(0) } else { NIL },
                    c,
                )
            }
        }
        "getDefaultReadParam" | "getDefaultWriteParam" => {
            let k = api(if read {
                "javax/imageio/ImageReadParam"
            } else {
                "javax/imageio/ImageWriteParam"
            });
            create(class, k, 1, l, c)?;
            c.push(W::LocalGet(1));
            locals.push(PAYLOAD);
        }
        "canReadRaster"
        | "isRandomAccessEasy"
        | "readerSupportsThumbnails"
        | "isImageTiled"
        | "canReadRasterData"
        | "canWriteRasters"
        | "canWriteSequence"
        | "getNumThumbnails"
        | "getTileGridXOffset"
        | "getTileGridYOffset" => c.push(W::I32Const(0)),
        "canInsertImage"
        | "canRemoveImage"
        | "canReplacePixels"
        | "canReplaceImageMetadata"
        | "canReplaceStreamMetadata"
        | "canWriteEmpty"
        | "canInsertEmpty" => {
            field(class, 1, 0, c);
            c.push(W::RefIsNull);
            reject(Builtin::IllegalStateException, l, c);
            c.push(W::I32Const(0));
        }
        "hasThumbnails" => c.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            call(io(owner), "getNumThumbnails", "(I)I", l)?,
            W::I32Const(0),
            W::I32GtS,
        ]),
        "getAspectRatio" => {
            for method in ["getWidth", "getHeight"] {
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    call(io(owner), method, "(I)I", l)?,
                    W::F32ConvertI32S,
                ]);
            }
            c.push(W::F32Div);
        }
        "getTileWidth" | "getTileHeight" => c.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            call(
                io(owner),
                if n == "getTileWidth" {
                    "getWidth"
                } else {
                    "getHeight"
                },
                "(I)I",
                l,
            )?,
        ]),
        "write" if count == 1 => {
            // The two convenience overloads pass null metadata and parameters.
            // Only the RenderedImage overload needs to allocate an IIOImage.
            if d.starts_with("(Ljava/awt/image/RenderedImage;") {
                let (ty, init) = collections::constructor(
                    class,
                    io(IIOImage),
                    "(Ljava/awt/image/RenderedImage;Ljava/util/List;Ljavax/imageio/metadata/IIOMetadata;)V",
                    l,
                )?;
                c.extend([
                    W::StructNewDefault(ty),
                    W::LocalTee(tmp),
                    W::LocalGet(1),
                    NIL,
                    NIL,
                    W::Call(init),
                    W::LocalGet(tmp),
                    W::LocalSet(1),
                ]);
                locals.push(PAYLOAD);
            }
            c.extend([
                W::LocalGet(0), NIL, W::LocalGet(1), NIL,
                call(io(ImageWriter),"write","(Ljavax/imageio/metadata/IIOMetadata;Ljavax/imageio/IIOImage;Ljavax/imageio/ImageWriteParam;)V",l)?,
            ]);
        }
        "read" | "readAsRenderedImage" if count == 1 || n == "readAsRenderedImage" => c.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            if count == 1 { NIL } else { W::LocalGet(2) },
            call(
                io(owner),
                "read",
                "(ILjavax/imageio/ImageReadParam;)Ljava/awt/image/BufferedImage;",
                l,
            )?,
        ]),
        "getFormatName" => {
            field(class, 0, 0, c);
            c.extend([
                call(
                    io(ImageReaderWriterSpi),
                    "getFormatNames",
                    "()[Ljava/lang/String;",
                    l,
                )?,
                cast(l.classes.load("[Ljava/lang/String;")?),
                W::I32Const(0),
                W::ArrayGet(l.classes.load("[Ljava/lang/String;")?),
            ]);
        }
        _ if n.contains("Listener") || n.starts_with("process") => {
            let update = n.contains("Pass") || n.contains("Update");
            let (slot, k) = if n.contains("Warning") {
                (
                    warning,
                    if read {
                        IIOReadWarningListener
                    } else {
                        IIOWriteWarningListener
                    },
                )
            } else if update {
                (10, IIOReadUpdateListener)
            } else {
                (
                    warning + 2,
                    if read {
                        IIOReadProgressListener
                    } else {
                        IIOWriteProgressListener
                    },
                )
            };
            if n.starts_with("removeAll") {
                threads::store(class, 0, slot, NIL, c);
            } else if let Some(event) = n.strip_prefix("process") {
                let name = event[..1].to_ascii_lowercase() + &event[1..];
                let (_, sig, _, _) = k
                    .entries()
                    .iter()
                    .find(|e| e.0 == name)
                    .expect("ImageIO listener method");
                let args = argc(sig) - 1;
                if args != count {
                    throw(Builtin::UnsupportedOperationException, l, c);
                    return Ok(locals);
                }
                if slot == warning {
                    required(count, l, c)
                }
                field(class, slot, 0, c);
                c.extend([
                    W::LocalTee(tmp),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::LocalGet(tmp),
                    call(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
                    W::LocalSet(tmp),
                ]);
                let array = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(tmp + 1),
                    W::LocalGet(tmp),
                    cast(array),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(tmp),
                    cast(array),
                    W::LocalGet(tmp + 1),
                    W::ArrayGet(array),
                    W::LocalGet(0),
                ]);
                c.extend((1..=count).map(W::LocalGet));
                c.extend([
                    call(io(k), &name, sig, l)?,
                    W::LocalGet(tmp + 1),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(tmp + 1),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
                locals.extend([PAYLOAD, INT]);
            } else {
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                field(class, slot, 0, c);
                c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                if n.starts_with("add") {
                    create(class, LIST, tmp, l, c)?;
                    store(class, slot, tmp, c);
                    locals.push(PAYLOAD);
                } else {
                    c.push(W::Return);
                }
                c.push(W::End);
                field(class, slot, 0, c);
                c.extend([
                    W::LocalGet(1),
                    call(
                        LIST,
                        if n.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        HAS,
                        l,
                    )?,
                    W::Drop,
                ]);
            }
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(locals)
}

// ImageReader's default overload validates nodeNames but returns the full
// metadata object. Query formats in order so custom readers can short-circuit.
fn select_metadata<R: Read + Seek>(
    image: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let format = if image { 2 } else { 1 };
    let meta = format + 2;
    let names = meta + 1;
    let index = names + 1;
    required(format, l, c);
    required(format + 1, l, c);
    c.push(W::LocalGet(0));
    let reader = io(ImageReader);
    if image {
        c.push(W::LocalGet(1));
        c.push(call(reader, "getImageMetadata", "(I)Ljavax/imageio/metadata/IIOMetadata;", l)?);
    } else {
        c.push(call(reader, "getStreamMetadata", "()Ljavax/imageio/metadata/IIOMetadata;", l)?);
    }
    let ty = api("javax/imageio/metadata/IIOMetadata");
    let array = l.classes.load("[Ljava/lang/String;")?;
    c.extend([
        W::LocalTee(meta),
        W::RefIsNull,
        W::If(BlockType::Empty),
        NIL,
        W::Return,
        W::End,
        W::LocalGet(meta),
        call(ty, "isStandardMetadataFormatSupported", "()Z", l)?,
        W::LocalGet(format),
        W::Call(concat::word("javax_imageio_1.0", l)),
        W::Call(l.string_equals()),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(meta),
        W::Return,
        W::End,
        W::LocalGet(format),
        W::LocalGet(meta),
        call(ty, "getNativeMetadataFormatName", "()Ljava/lang/String;", l)?,
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(meta),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
        W::LocalGet(meta),
        call(ty, "getExtraMetadataFormatNames", "()[Ljava/lang/String;", l)?,
        W::LocalTee(names),
        W::RefIsNull,
        W::BrIf(0),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(names),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(format),
        W::LocalGet(names),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(meta),
        W::Return,
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        NIL,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, INT])
}
