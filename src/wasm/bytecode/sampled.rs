//! Headless sampled sound. Device discovery reflects an empty mixer registry;
//! format handling and file conversion work independently of a playback device.
mod api;
mod convert;
mod format;
mod lines;
mod stream;
mod system;
use super::{
    Body,
    concat::word,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
};
use crate::{
    java::classfile::{ABSTRACT, MethodRef, PROTECTED},
    wasm::archive_runtime::Import,
};
use Builtin::Sampled as B;
use Class::*;
use anyhow::{Context, Result};
pub(super) use api::{Class, object_constants};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
use crate::wasm::bytecode::{Code, NIL};
type Entry = (&'static str, &'static str, u16, &'static [&'static str]);
const I: ValType = ValType::I32;
const J: ValType = ValType::I64;
const F: ValType = ValType::F32;
const R: ValType = PAYLOAD;
const E: BlockType = BlockType::Empty;
const TEXT: &str = "()Ljava/lang/String;";
const EQ: &str = "(Ljava/lang/Object;)Z";
const READ: &str = "([BII)I";
const MATCH: &str = "(Ljavax/sound/sampled/AudioFormat;)Z";
const ENC: Class = AudioFormatEncoding;
const FT: Class = AudioFileFormatType;
const ENCODINGS: [&str; 5] = ["PCM_SIGNED", "PCM_UNSIGNED", "PCM_FLOAT", "ALAW", "ULAW"];
const TYPES: [&str; 3] = ["WAVE", "AU", "AIFF"];
fn contract(name: &str) -> Builtin {
    Builtin::by_name(name).expect("sampled audio dependency")
}
impl Class {
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            AudioFormat => &[R, F, I, I, I, F, I, R],
            AudioFileFormat => &[R, I, R, I, R],
            // Format, frame length, frame size, position, input, marked position, partial frame, marked partial frame, capture line, PCM adapter flags.
            // The general PCM adapter additionally caches both sample codes, the source
            // frame size and the input/output channel counts.
            // Resampling uses a pitch plus a block, index and length for the current and marked positions.
            AudioInputStream => &[
                R, J, I, J, R, J, R, R, R, I, I, I, I, I, I, F, R, F, I, R, F, I,
            ],
            AudioFormatEncoding | Control | ControlType | LineInfo | LineEventType
            | CompoundControl => &[R],
            AudioFileFormatType | EnumControl => &[R, R],
            DataLineInfo => &[R, I, I],
            MixerInfo => &[R; 4],
            PortInfo => &[R, I],
            LineEvent => &[R, J],
            BooleanControl => &[I, R, R],
            FloatControl => &[F, F, F, I, F, R, R, R, R],
            ReverbType => &[R, I, F, I, F, I],
            _ => &[],
        }
    }
    pub(super) fn instance_fields(self) -> &'static [(u16, &'static str, &'static str)] {
        match self {
            AudioFormat => &[
                (
                    PROTECTED,
                    "encoding",
                    "Ljavax/sound/sampled/AudioFormat$Encoding;",
                ),
                (PROTECTED, "sampleRate", "F"),
                (PROTECTED, "sampleSizeInBits", "I"),
                (PROTECTED, "channels", "I"),
                (PROTECTED, "frameSize", "I"),
                (PROTECTED, "frameRate", "F"),
                (PROTECTED, "bigEndian", "Z"),
            ],
            AudioInputStream => &[
                (PROTECTED, "format", "Ljavax/sound/sampled/AudioFormat;"),
                (PROTECTED, "frameLength", "J"),
                (PROTECTED, "frameSize", "I"),
                (PROTECTED, "framePos", "J"),
            ],
            _ => &[],
        }
    }
}
pub(super) fn method_exceptions(owner: &str, n: &str, d: &str) -> &'static [&'static str] {
    Class::ALL
        .iter()
        .find(|k| k.name() == owner)
        .and_then(|k| Method::find(*k, n, d))
        .map_or(&[], |m| m.1.3)
}
pub(super) fn emit_constant<T: Read + Seek>(
    k: Class,
    n: &str,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    let id = l.builtin_instance(B(k));
    match k {
        AudioFileFormatType => {
            let (name, ext) = match n {
                "WAVE" => ("WAVE", "wav"),
                "AU" => ("AU", "au"),
                "AIFF" => ("AIFF", "aif"),
                "AIFC" => ("AIFF-C", "aifc"),
                _ => ("SND", "snd"),
            };
            c.extend([lit(name, l), lit(ext, l)]);
        }
        PortInfo => {
            let port = l.classes.load_builtin(B(Port));
            c.extend([
                W::Call(l.class_mirror(port).1),
                lit(n, l),
                W::I32Const(matches!(n, "MICROPHONE" | "LINE_IN" | "COMPACT_DISC") as i32),
            ]);
        }
        _ => {
            let s = match n {
                "OPEN" => "Open",
                "CLOSE" => "Close",
                "START" => "Start",
                "STOP" => "Stop",
                "MUTE" => "Mute",
                "APPLY_REVERB" => "Apply Reverb",
                "REVERB" => "Reverb",
                "MASTER_GAIN" => "Master Gain",
                "AUX_SEND" => "AUX Send",
                "AUX_RETURN" => "AUX Return",
                "REVERB_SEND" => "Reverb Send",
                "REVERB_RETURN" => "Reverb Return",
                "VOLUME" => "Volume",
                "PAN" => "Pan",
                "BALANCE" => "Balance",
                "SAMPLE_RATE" => "Sample Rate",
                _ => n,
            };
            c.push(lit(s, l));
        }
    }
    c.push(W::StructNew(id));
    Ok(())
}
fn constant<T: Read + Seek>(k: Class, n: &str, l: &mut Linker<T>, c: &mut Code) {
    let id = l.classes.load_builtin(B(k));
    c.extend([
        W::Call(l.initialize(id)),
        W::GlobalGet(l.object_constant(B(k), n).index),
    ]);
}
fn lit<T: Read + Seek>(s: &str, l: &mut Linker<T>) -> W<'static> {
    W::Call(word(s, l))
}
fn call<T: Read + Seek>(k: Builtin, n: &str, d: &str, l: &mut Linker<T>) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(k, n, d, l)?))
}
fn put(class: u32, i: u32, v: W<'static>, c: &mut Code) {
    c.extend([W::LocalGet(0), cast(class), v, store(class, i)]);
}
fn store(class: u32, i: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: i,
    }
}
fn put_args(class: u32, indices: &[u32], c: &mut Code) {
    for (i, &arg) in indices.iter().enumerate() {
        put(class, i as u32, W::LocalGet(arg), c);
    }
}
fn ctor<T: Read + Seek>(
    owner: Builtin,
    receiver: u32,
    d: &str,
    l: &mut Linker<T>,
) -> Result<W<'static>> {
    let id = l.classes.load_builtin(owner);
    Ok(W::Call(
        l.construct(
            receiver,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: d.into(),
            },
            id,
            receiver,
        )?
        .context("sampled sound constructor")?,
    ))
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, Entry);
impl Method {
    pub(super) fn signatures(k: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        k.api().iter().map(|e| (e.0, e.1))
    }
    pub(super) fn find(k: Class, n: &str, d: &str) -> Option<Self> {
        Some(Self(k, *k.api().iter().find(|e| e.0 == n && e.1 == d)?))
    }
    pub(super) fn access(self) -> u16 {
        self.1.2
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn emit<T: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<T>,
        mut code: Code,
    ) -> Result<Body> {
        let Self(k, (n, d, a, _)) = self;
        let c = &mut code;
        let mut locals = vec![];
        match k {
            _ if a & ABSTRACT != 0 => c.push(W::Unreachable),
            LineUnavailableException | UnsupportedAudioFileException | AudioPermission => {
                c.push(W::LocalGet(0));
                for i in 1..=d.matches(';').count() {
                    c.push(W::LocalGet(i as u32));
                }
                c.push(ctor(k.parent(), class, d, l)?);
            }
            AudioFormatEncoding | AudioFileFormatType | AudioFormat | AudioFileFormat => {
                locals = format::emit(k, n, d, class, l, c)?
            }
            AudioInputStream => locals = stream::emit(n, d, class, l, c)?,
            AudioSystem
            | PcmCodec
            | MixerProvider
            | AudioFileReader
            | AudioFileWriter
            | FormatConversionProvider => locals = system::emit(k, n, d, class, l, c)?,
            _ => locals = lines::emit(k, n, d, class, l, c)?,
        }
        c.push(W::End);
        Ok(Body::new(locals, code))
    }
}
