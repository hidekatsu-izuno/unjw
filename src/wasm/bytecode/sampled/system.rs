#[path = "targets.rs"]
mod targets;
use super::*;
const X: ValType = ValType::Ref(wasm_encoder::RefType::EXTERNREF);
const IN: Builtin = Builtin::InputStream;
fn all<T: Read + Seek>(input: u32, base: u32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    super::super::documents::read_stream(input, base, false, l, c)?;
    c.extend([
        W::LocalGet(base),
        cast(l.classes.load("[B")?),
        W::Call(l.import(Import::StreamBufferBytes)),
        W::LocalSet(base),
    ]);
    Ok(())
}
pub(super) fn emit<T: Read + Seek>(
    k: Class,
    n: &str,
    d: &str,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if k == PcmCodec {
        return pcm_codec(class, n, d, l, c);
    }
    if k != AudioSystem {
        return spi(k, n, d, l, c);
    }
    let locals = vec![];
    match n {
        "getMixerInfo" | "getSourceLineInfo" | "getTargetLineInfo" => {
            let array = l.classes.load(d.split_once(')').unwrap().1)?;
            c.extend([W::I32Const(0), W::ArrayNewDefault(array)]);
        }
        "isLineSupported" => c.push(W::I32Const(0)),
        "getLine" | "getClip" | "getMixer" | "getSourceDataLine" | "getTargetDataLine" => {
            throw(Builtin::IllegalArgumentException, l, c)
        }
        "getAudioFileTypes" | "isFileTypeSupported" => {
            let query = n == "isFileTypeSupported";
            let stream = d.contains("AudioInputStream");
            if query {
                nonnull(0, l, c);
            }
            let array = l
                .classes
                .load("[Ljavax/sound/sampled/AudioFileFormat$Type;")?;
            if stream {
                let s = query as u32;
                nonnull(s, l, c);
                c.extend([
                    W::LocalGet(s),
                    call(
                        B(AudioInputStream),
                        "getFormat",
                        "()Ljavax/sound/sampled/AudioFormat;",
                        l,
                    )?,
                    call(
                        B(AudioFormat),
                        "getEncoding",
                        "()Ljavax/sound/sampled/AudioFormat$Encoding;",
                        l,
                    )?,
                    W::LocalSet(s),
                ]);
                for (i, e) in ENCODINGS.iter().enumerate() {
                    constant(ENC, e, l, c);
                    c.extend([W::LocalGet(s), call(B(ENC), "equals", EQ, l)?]);
                    if i != 0 {
                        c.push(W::I32Or);
                    }
                }
                c.extend([W::I32Eqz, W::If(E), W::I32Const(0)]);
                if !query {
                    c.push(W::ArrayNewDefault(array));
                }
                c.extend([W::Return, W::End]);
                constant(ENC, "PCM_FLOAT", l, c);
                c.extend([W::LocalGet(s), call(B(ENC), "equals", EQ, l)?, W::If(E)]);
                types(query, 2, array, l, c)?;
                c.extend([W::Return, W::End]);
            }
            types(query, 3, array, l, c)?;
        }
        "write" => return write(d, l, c),
        "getAudioFileFormat" | "getAudioInputStream" if d.starts_with("(Ljava/") => {
            return read(n, d, l, c);
        }
        "getAudioInputStream" | "isConversionSupported" => return super::convert::emit(n, d, l, c),
        "getTargetEncodings" | "getTargetFormats" => return targets::emit(n, d, l, c),
        _ => unreachable!(),
    }
    Ok(locals)
}
fn types<T: Read + Seek>(
    query: bool,
    count: usize,
    array: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    for (i, name) in TYPES[..count].iter().enumerate() {
        constant(FT, name, l, c);
        if query {
            c.extend([W::LocalGet(0), call(B(FT), "equals", EQ, l)?]);
            if i != 0 {
                c.push(W::I32Or);
            }
        }
    }
    if !query {
        c.push(W::ArrayNewFixed {
            array_type_index: array,
            array_size: count as u32,
        });
    }
    Ok(())
}
fn choose<T: Read + Seek>(
    k: Class,
    names: &[&str],
    local: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    for (i, name) in names.iter().enumerate() {
        constant(k, name, l, c);
        c.extend([
            W::LocalGet(local),
            call(B(k), "equals", EQ, l)?,
            W::If(BlockType::Result(I)),
            W::I32Const(i as i32 + 1),
            W::Else,
        ]);
    }
    c.push(W::I32Const(0));
    for _ in names {
        c.push(W::End);
    }
    Ok(())
}
fn select<T: Read + Seek>(k: Class, names: &[&str], local: u32, l: &mut Linker<T>, c: &mut Code) {
    for (i, name) in names.iter().enumerate() {
        c.extend([
            W::LocalGet(local),
            W::I32Const(i as i32 + 1),
            W::I32Eq,
            W::If(BlockType::Result(R)),
        ]);
        constant(k, name, l, c);
        c.push(W::Else);
    }
    c.push(NIL);
    for _ in names {
        c.push(W::End);
    }
}
fn write<T: Read + Seek>(d: &str, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    for i in 0..3 {
        nonnull(i, l, c);
    }
    let format = l.classes.load_builtin(B(AudioFormat));
    let file = d.contains("Ljava/io/File;");
    let bytes = l.classes.load("[B")?;
    c.extend([
        W::LocalGet(0),
        call(
            B(AudioInputStream),
            "getFormat",
            "()Ljavax/sound/sampled/AudioFormat;",
            l,
        )?,
        W::LocalSet(6),
    ]);
    field(format, 0, 6, c);
    c.push(W::LocalSet(7));
    all(0, 3, l, c)?;
    c.extend([W::LocalGet(3), cast(bytes)]);
    choose(FT, &TYPES, 1, l, c)?;
    choose(ENC, &ENCODINGS, 7, l, c)?;
    field(format, 1, 6, c);
    c.push(W::I32TruncSatF32S);
    for i in [2, 3, 6] {
        field(format, i, 6, c);
    }
    c.extend([
        W::Call(l.import(Import::SampledEncode)),
        W::LocalTee(3),
        W::RefIsNull,
        W::If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(W::End);
    if file {
        let ty = contract("java/io/FileOutputStream");
        let id = l.builtin_instance(ty);
        c.extend([
            W::StructNewDefault(id),
            W::LocalTee(6),
            W::LocalGet(2),
            ctor(ty, id, "(Ljava/io/File;)V", l)?,
            W::LocalGet(6),
            W::LocalSet(2),
        ]);
    }
    let out = contract("java/io/OutputStream");
    c.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        call(out, "write", "([B)V", l)?,
    ]);
    if file {
        c.extend([W::LocalGet(2), call(out, "close", "()V", l)?]);
    }
    c.extend([W::LocalGet(3), cast(bytes), W::ArrayLen]);
    Ok(vec![R, X, I, R, R])
}
fn read<T: Read + Seek>(n: &str, d: &str, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull(0, l, c);
    let info = n == "getAudioFileFormat";
    let direct = d.starts_with("(Ljava/io/InputStream;");
    let fmt = l.builtin_instance(B(AudioFormat));
    let bytes = l.classes.load("[B")?;
    if direct {
        c.extend([
            W::LocalGet(0),
            call(IN, "markSupported", "()Z", l)?,
            W::LocalTee(14),
            W::If(E),
            W::LocalGet(0),
            W::I32Const(i32::MAX),
            call(IN, "mark", "(I)V", l)?,
            W::End,
        ]);
    } else if d.starts_with("(Ljava/net/URL;") {
        c.extend([
            W::LocalGet(0),
            call(
                contract("java/net/URL"),
                "openStream",
                "()Ljava/io/InputStream;",
                l,
            )?,
            W::LocalSet(0),
        ]);
    } else {
        let ty = contract("java/io/FileInputStream");
        let id = l.builtin_instance(ty);
        c.extend([
            W::StructNewDefault(id),
            W::LocalTee(12),
            W::LocalGet(0),
            ctor(ty, id, "(Ljava/io/File;)V", l)?,
            W::LocalGet(12),
            W::LocalSet(0),
        ]);
    }
    all(0, 1, l, c)?;
    if direct {
        c.extend([
            W::LocalGet(14),
            W::If(E),
            W::LocalGet(0),
            call(IN, "reset", "()V", l)?,
            W::End,
        ]);
    } else {
        c.extend([W::LocalGet(0), call(IN, "close", "()V", l)?]);
    }
    c.extend([
        W::LocalGet(1),
        cast(bytes),
        W::Call(l.import(Import::SampledInspect)),
    ]);
    for i in (4..=11).rev() {
        c.push(W::LocalSet(i));
    }
    c.extend([W::LocalGet(4), W::I32Eqz, W::If(E)]);
    throw(B(UnsupportedAudioFileException), l, c);
    c.push(W::End);
    select(ENC, &ENCODINGS, 5, l, c);
    c.extend([
        W::LocalGet(6),
        W::F32ConvertI32S,
        W::LocalGet(7),
        W::LocalGet(8),
        W::LocalGet(7),
        W::I32Const(7),
        W::I32Add,
        W::I32Const(8),
        W::I32DivU,
        W::LocalGet(8),
        W::I32Mul,
        W::LocalGet(6),
        W::F32ConvertI32S,
        W::LocalGet(4),
        W::I32Const(1),
        W::I32Ne,
        NIL,
        W::StructNew(fmt),
        W::LocalSet(12),
    ]);
    if info {
        select(FT, &TYPES, 4, l, c);
        c.extend([
            W::LocalGet(11),
            W::LocalGet(12),
            W::LocalGet(10),
            NIL,
            W::StructNew(l.builtin_instance(B(AudioFileFormat))),
        ]);
    } else {
        let ty = Builtin::ByteArrayInputStream;
        let id = l.builtin_instance(ty);
        c.extend([
            W::LocalGet(14),
            W::I32Eqz,
            W::If(E),
            W::StructNewDefault(id),
            W::LocalTee(0),
            W::LocalGet(1),
            ctor(ty, id, "([B)V", l)?,
            W::End,
            W::LocalGet(0),
            W::LocalGet(9),
            W::I64ExtendI32U,
            call(IN, "skip", "(J)J", l)?,
            W::Drop,
        ]);
        let audio = l.builtin_instance(B(AudioInputStream));
        c.extend([
            W::StructNewDefault(audio),
            W::LocalTee(13),
            W::LocalGet(0),
            W::LocalGet(12),
            W::LocalGet(10),
            W::I64ExtendI32U,
            ctor(
                B(AudioInputStream),
                audio,
                "(Ljava/io/InputStream;Ljavax/sound/sampled/AudioFormat;J)V",
                l,
            )?,
            W::LocalGet(13),
        ]);
    }
    Ok(vec![R, X, I, I, I, I, I, I, I, I, I, R, R, I])
}
fn pcm_codec<T: Read + Seek>(
    class: u32,
    n: &str,
    d: &str,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match n {
        "<init>" => {}
        "getSourceEncodings" | "getTargetEncodings" if d.starts_with("()") => {
            for encoding in &ENCODINGS[..2] {
                constant(ENC, encoding, l, c);
            }
            c.push(W::ArrayNewFixed {
                array_type_index: l.classes.load("[Ljavax/sound/sampled/AudioFormat$Encoding;")?,
                array_size: 2,
            });
        }
        "getTargetEncodings" | "getTargetFormats" => return targets::pcm(n, d, l, c),
        "getAudioInputStream" => {
            // AudioSystem also handles other providers. Check the PCM codec's
            // formats before passing a request to the common stream adapter.
            nonnull(1, l, c);
            nonnull(2, l, c);
            let format = d.starts_with("(Ljavax/sound/sampled/AudioFormat;");
            c.extend([
                W::LocalGet(2),
                call(B(AudioInputStream), "getFormat", "()Ljavax/sound/sampled/AudioFormat;", l)?,
                W::LocalTee(3),
            ]);
            if format {
                c.extend([W::LocalGet(1), call(B(AudioFormat), "matches", MATCH, l)?]);
            } else {
                c.extend([
                    call(B(AudioFormat), "getEncoding", "()Ljavax/sound/sampled/AudioFormat$Encoding;", l)?,
                    W::LocalGet(1), call(B(ENC), "equals", EQ, l)?,
                ]);
            }
            let support = if format {
                "(Ljavax/sound/sampled/AudioFormat;Ljavax/sound/sampled/AudioFormat;)Z"
            } else {
                "(Ljavax/sound/sampled/AudioFormat$Encoding;Ljavax/sound/sampled/AudioFormat;)Z"
            };
            c.extend([
                W::If(E), W::LocalGet(2), W::Return, W::End,
                W::LocalGet(0), W::LocalGet(1), W::LocalGet(3),
                call(B(FormatConversionProvider), "isConversionSupported", support, l)?,
                W::I32Eqz, W::If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.extend([
                W::End, W::LocalGet(1), W::LocalGet(2),
                W::Call(static_call(class, B(AudioSystem), n, d, l)?),
            ]);
            return Ok(vec![R]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}

fn spi<T: Read + Seek>(
    k: Class,
    n: &str,
    d: &str,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if n == "<init>" {
        return Ok(vec![]);
    }
    let (method, desc) = match n {
        "isFileTypeSupported" if d.contains("AudioInputStream") => (
            "getAudioFileTypes",
            "(Ljavax/sound/sampled/AudioInputStream;)[Ljavax/sound/sampled/AudioFileFormat$Type;",
        ),
        "isFileTypeSupported" => (
            "getAudioFileTypes",
            "()[Ljavax/sound/sampled/AudioFileFormat$Type;",
        ),
        "isSourceEncodingSupported" => (
            "getSourceEncodings",
            "()[Ljavax/sound/sampled/AudioFormat$Encoding;",
        ),
        "isTargetEncodingSupported" => (
            "getTargetEncodings",
            "()[Ljavax/sound/sampled/AudioFormat$Encoding;",
        ),
        "isConversionSupported" if d.starts_with("(Ljavax/sound/sampled/AudioFormat;") => (
            "getTargetFormats",
            "(Ljavax/sound/sampled/AudioFormat$Encoding;Ljavax/sound/sampled/AudioFormat;)[Ljavax/sound/sampled/AudioFormat;",
        ),
        "isConversionSupported" => (
            "getTargetEncodings",
            "(Ljavax/sound/sampled/AudioFormat;)[Ljavax/sound/sampled/AudioFormat$Encoding;",
        ),
        _ => ("getMixerInfo", "()[Ljavax/sound/sampled/Mixer$Info;"),
    };
    let arr = l.classes.load(desc.split_once(')').unwrap().1)?;
    let format = method == "getTargetFormats";
    let idx = if desc.starts_with("()") { 2 } else { 3 };
    c.push(W::LocalGet(0));
    if format {
        c.extend([
            W::LocalGet(1),
            call(
                B(AudioFormat),
                "getEncoding",
                "()Ljavax/sound/sampled/AudioFormat$Encoding;",
                l,
            )?,
        ]);
    }
    if idx == 3 {
        c.push(W::LocalGet(2));
    }
    c.extend([
        call(B(k), method, desc, l)?,
        W::LocalSet(idx),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(idx + 1),
        W::LocalGet(idx),
        cast(arr),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(idx),
        cast(arr),
        W::LocalGet(idx + 1),
        W::ArrayGet(arr),
        if format {
            call(B(AudioFormat), "matches", MATCH, l)?
        } else {
            call(Builtin::Object, "equals", EQ, l)?
        },
        W::If(E),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(idx + 1),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(idx + 1),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![R, I])
}
