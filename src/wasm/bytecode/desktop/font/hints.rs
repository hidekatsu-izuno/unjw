//! RenderingHints constants, grouped by the key accepted by each value.
use super::*;
use crate::wasm::bytecode::boxing::Primitive;

macro_rules! constants {
    ($(($field:literal,$key:literal,$description:literal)),* $(,)?) => {
        pub(super) const NAMES:&[&str]=&[$($field),*];
        const DATA:&[(i32,&str)]=&[$(($key,$description)),*];
    };
}
constants! {
    ("VALUE_TEXT_ANTIALIAS_DEFAULT", 2, "Default antialiasing text mode"),
    ("VALUE_TEXT_ANTIALIAS_OFF", 2, "Nonantialiased text mode"),
    ("VALUE_TEXT_ANTIALIAS_ON", 2, "Antialiased text mode"),
    ("VALUE_TEXT_ANTIALIAS_GASP", 2, "gasp antialiasing text mode"),
    ("VALUE_TEXT_ANTIALIAS_LCD_HRGB", 2, "LCD HRGB antialiasing text mode"),
    ("VALUE_TEXT_ANTIALIAS_LCD_HBGR", 2, "LCD HBGR antialiasing text mode"),
    ("VALUE_TEXT_ANTIALIAS_LCD_VRGB", 2, "LCD VRGB antialiasing text mode"),
    ("VALUE_TEXT_ANTIALIAS_LCD_VBGR", 2, "LCD VBGR antialiasing text mode"),
    ("VALUE_FRACTIONALMETRICS_DEFAULT", 3, "Default fractional text metrics mode"),
    ("VALUE_FRACTIONALMETRICS_OFF", 3, "Integer text metrics mode"),
    ("VALUE_FRACTIONALMETRICS_ON", 3, "Fractional text metrics mode"),
    ("VALUE_ANTIALIAS_DEFAULT", 1, "Default antialiasing rendering mode"),
    ("VALUE_ANTIALIAS_ON", 1, "Antialiased rendering mode"),
    ("VALUE_ANTIALIAS_OFF", 1, "Nonantialiased rendering mode"),
    ("KEY_ANTIALIASING", 1, "Global antialiasing enable key"),
    ("KEY_RENDERING", 0, "Global rendering quality key"),
    ("VALUE_RENDER_SPEED", 0, "Fastest rendering methods"),
    ("VALUE_RENDER_QUALITY", 0, "Highest quality rendering methods"),
    ("VALUE_RENDER_DEFAULT", 0, "Default rendering methods"),
    ("KEY_DITHERING", 4, "Dithering quality key"),
    ("VALUE_DITHER_DISABLE", 4, "Nondithered rendering mode"),
    ("VALUE_DITHER_ENABLE", 4, "Dithered rendering mode"),
    ("VALUE_DITHER_DEFAULT", 4, "Default dithering mode"),
    ("KEY_TEXT_ANTIALIASING", 2, "Text-specific antialiasing enable key"),
    ("KEY_TEXT_LCD_CONTRAST", 100, "Text-specific LCD contrast key"),
    ("KEY_FRACTIONALMETRICS", 3, "Fractional metrics enable key"),
    ("KEY_INTERPOLATION", 5, "Image interpolation method key"),
    ("VALUE_INTERPOLATION_NEAREST_NEIGHBOR", 5, "Nearest Neighbor image interpolation mode"),
    ("VALUE_INTERPOLATION_BILINEAR", 5, "Bilinear image interpolation mode"),
    ("VALUE_INTERPOLATION_BICUBIC", 5, "Bicubic image interpolation mode"),
    ("KEY_ALPHA_INTERPOLATION", 6, "Alpha blending interpolation method key"),
    ("VALUE_ALPHA_INTERPOLATION_SPEED", 6, "Fastest alpha blending methods"),
    ("VALUE_ALPHA_INTERPOLATION_QUALITY", 6, "Highest quality alpha blending methods"),
    ("VALUE_ALPHA_INTERPOLATION_DEFAULT", 6, "Default alpha blending methods"),
    ("KEY_COLOR_RENDERING", 7, "Color rendering quality key"),
    ("VALUE_COLOR_RENDER_SPEED", 7, "Fastest color rendering mode"),
    ("VALUE_COLOR_RENDER_QUALITY", 7, "Highest quality color rendering mode"),
    ("VALUE_COLOR_RENDER_DEFAULT", 7, "Default color rendering mode"),
    ("KEY_STROKE_CONTROL", 8, "Stroke normalization control key"),
    ("VALUE_STROKE_DEFAULT", 8, "Default stroke normalization"),
    ("VALUE_STROKE_NORMALIZE", 8, "Normalize strokes for consistent rendering"),
    ("VALUE_STROKE_PURE", 8, "Pure stroke conversion for accurate paths"),
    ("KEY_RESOLUTION_VARIANT", 9, "Global image resolution variant key"),
    ("VALUE_RESOLUTION_VARIANT_DEFAULT", 9, "Choose image resolutions based on a defaultheuristic"),
    ("VALUE_RESOLUTION_VARIANT_BASE", 9, "Use only the standard resolution of an image"),
    ("VALUE_RESOLUTION_VARIANT_SIZE_FIT", 9, "Choose image resolutions based on the DPIof the screen and transformin the Graphics2D context"),
    ("VALUE_RESOLUTION_VARIANT_DPI_FIT", 9, "Choose image resolutions based only on the DPI of the screen"),
}

pub(in crate::wasm::bytecode) fn names(release: u16) -> &'static [&'static str] {
    if release == 8 {
        &NAMES[..NAMES.len() - 5]
    } else {
        NAMES
    }
}

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    ordinal: usize,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (id, description) = DATA[ordinal];
    let owner = if NAMES[ordinal].starts_with("KEY_") {
        SunHintKey
    } else {
        SunHintValue
    };
    code.extend([
        W::I32Const(id),
        literal(description, linker),
        W::StructNew(linker.builtin_instance(Builtin::Desktop(owner))),
    ]);
}

pub(super) fn compatible<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let value = linker.builtin_instance(Builtin::Desktop(SunHintValue));
    let integer = Builtin::Wrapper(Primitive::Int);
    let boxed = linker.builtin_instance(integer);
    field(class, 0, 0, code);
    code.extend([
        W::I32Const(100),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(boxed)),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(1),
        W::Call(virtual_call(integer, "intValue", "()I", linker)?),
        W::I32Const(100),
        W::I32Sub,
        W::I32Const(150),
        W::I32LeU,
        W::Else,
        W::I32Const(0),
        W::End,
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(value)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(value, 0, 1, code);
    field(class, 0, 0, code);
    code.extend([W::I32Eq, W::Else, W::I32Const(0), W::End, W::End]);
    Ok(())
}

use crate::wasm::bytecode::collections::{self, Class as Collection};

const HASH_MAP: Builtin = Builtin::Collections(Collection::HashMap);
const MAP: Builtin = Builtin::Collections(Collection::Map);
const KEY: Builtin = Builtin::Desktop(HintKey);
const HAS: &str = "(Ljava/lang/Object;)Z";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const PUT_ALL: &str = "(Ljava/util/Map;)V";
const ENTRY_SET: &str = "()Ljava/util/Set;";
const OBJECT: &str = "()Ljava/lang/Object;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum MapOp {
    Init(bool),
    Read(&'static str, &'static str),
    Query(&'static str),
    Put,
    PutAll,
    Add,
    Entries,
    Equals,
    Clone,
}

impl MapOp {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(pair) => {
                // OpenJDK initializes the backing HashMap directly. Only
                // public put and putAll of ordinary Maps validate values.
                let tmp = if pair { 3 } else { 2 };
                let (map, init) = collections::constructor(class, HASH_MAP, "()V", linker)?;
                code.extend([
                    W::StructNewDefault(map),
                    W::LocalTee(tmp),
                    W::Call(init),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(tmp),
                ]);
                set(class, 0, code);
                if pair {
                    code.extend([
                        W::LocalGet(tmp),
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(virtual_call(HASH_MAP, "put", PUT, linker)?),
                        W::Drop,
                    ]);
                } else {
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(tmp),
                        W::LocalGet(1),
                        W::Call(virtual_call(HASH_MAP, "putAll", PUT_ALL, linker)?),
                        W::End,
                    ]);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Read(name, signature) => {
                field(class, 0, 0, code);
                code.push(W::Call(virtual_call(HASH_MAP, name, signature, linker)?));
            }
            Self::Query(name) => {
                if name != "containsValue" {
                    check_key(linker, code);
                }
                let descriptor = if name.starts_with("contains") {
                    HAS
                } else {
                    GET
                };
                field(class, 0, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(HASH_MAP, name, descriptor, linker)?),
                ]);
            }
            Self::Put => {
                check_key(linker, code);
                nonnull(1, linker, code);
                let check = virtual_call(KEY, "isCompatibleValue", HAS, linker)?;
                let stringify = static_call(
                    class,
                    Builtin::String,
                    "valueOf",
                    "(Ljava/lang/Object;)Ljava/lang/String;",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(check),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(stringify),
                    literal(" incompatible with ", linker),
                    W::LocalGet(1),
                    W::Call(stringify),
                    W::Call(linker.concatenate_strings(3)),
                    W::LocalSet(3),
                ]);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalArgumentException),
                    W::LocalGet(3),
                    code,
                );
                code.push(W::End);
                field(class, 0, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(HASH_MAP, "put", PUT, linker)?),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Add => {
                nonnull(1, linker, code);
                field(class, 0, 0, code);
                field(class, 0, 1, code);
                code.push(W::Call(virtual_call(HASH_MAP, "putAll", PUT_ALL, linker)?));
            }
            Self::PutAll => {
                nonnull(1, linker, code);
                // Iterate in source order. A failing key leaves earlier entries
                // in the destination. A RenderingHints source is trusted.
                let iter = Builtin::Collections(Collection::Iterator);
                let entry = Builtin::Collections(Collection::MapEntry);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(MAP, "entrySet", ENTRY_SET, linker)?),
                    W::Call(virtual_call(
                        Builtin::Collections(Collection::Set),
                        "iterator",
                        "()Ljava/util/Iterator;",
                        linker,
                    )?),
                    W::LocalSet(2),
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                field(class, 0, 0, code);
                code.extend([
                    W::Else,
                    W::LocalGet(0),
                    W::End,
                    W::LocalSet(3),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(virtual_call(iter, "hasNext", "()Z", linker)?),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(iter, "next", OBJECT, linker)?),
                    W::LocalSet(4),
                ]);
                nonnull(4, linker, code);
                let entry_type = linker.classes.load_builtin(entry);
                code.push(W::LocalGet(4));
                linker.type_test(entry_type, code);
                code.push(W::I32Eqz);
                fail(Builtin::ClassCastException, linker, code);
                code.extend([
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(virtual_call(entry, "getKey", OBJECT, linker)?),
                    W::LocalGet(4),
                    W::Call(virtual_call(entry, "getValue", OBJECT, linker)?),
                    W::Call(virtual_call(MAP, "put", PUT, linker)?),
                    W::Drop,
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
                return Ok(vec![PAYLOAD; 3]);
            }
            Self::Entries => {
                field(class, 0, 0, code);
                code.extend([
                    W::Call(static_call(
                        class,
                        Builtin::Collections(Collection::Collections),
                        "unmodifiableMap",
                        "(Ljava/util/Map;)Ljava/util/Map;",
                        linker,
                    )?),
                    W::Call(virtual_call(MAP, "entrySet", ENTRY_SET, linker)?),
                ]);
            }
            Self::Equals => {
                // Subclasses can expose entries held outside the private backing map.
                field(class, 0, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(HASH_MAP, "equals", HAS, linker)?),
                ]);
            }
            Self::Clone => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.object_clone()),
                    W::LocalTee(1),
                    cast(class),
                ]);
                field(class, 0, 0, code);
                code.push(W::Call(virtual_call(HASH_MAP, "clone", OBJECT, linker)?));
                set(class, 0, code);
                code.push(W::LocalGet(1));
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(Vec::new())
    }
}

fn check_key<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let key = linker.classes.load_builtin(KEY);
    code.extend([
        W::LocalGet(1),
        W::RefTestNullable(HeapType::Concrete(key)),
        W::I32Eqz,
    ]);
    fail(Builtin::ClassCastException, linker, code);
}

pub(super) fn register<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mirror = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
    let name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
    let hash = static_call(
        class,
        Builtin::System,
        "identityHashCode",
        "(Ljava/lang/Object;)I",
        linker,
    )?;
    let hex = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toHexString",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    code.extend([W::LocalGet(0), cast(class), W::LocalGet(1)]);
    set(class, 0, code);
    code.extend([
        W::LocalGet(0),
        W::Call(mirror),
        W::LocalTee(2),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(linker.import(Import::FontRegisterHint)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(name),
        literal("@", linker),
        W::LocalGet(2),
        W::Call(hash),
        W::Call(hex),
        literal(":", linker),
        W::LocalGet(1),
        W::Call(hex),
        literal(" already registered", linker),
        W::Call(linker.concatenate_strings(6)),
        W::LocalSet(2),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(2),
        code,
    );
    code.push(W::End);
    Ok(vec![PAYLOAD])
}
