//! Java BreakIterator declarations and cursors over Rust boundary tables.

use super::*;

use super::super::{boxing::Primitive, collections};
use crate::wasm::archive_runtime::break_iterator as abi;
use character_iterator::TEXT_ARG;

const STATE: u32 = 0;
const TEXT: u32 = 1;
const LOCATION: u32 = 2;
const KIND: u32 = 3;
const POS: u32 = 4;
const OFFSET: u32 = 5;
// Rule-based iterators use this slot to track StringCharacterIterator.setText.
const SCANNED_REVISION: u32 = 5;

pub(super) const FIELDS: &[ValType] = &[
    EXTERN,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];
const FACTORY: &str = "()Ljava/text/BreakIterator;";
const LOCAL_FACTORY: &str = "(Ljava/util/Locale;)Ljava/text/BreakIterator;";
const GET_ITERATOR: &str = "()Ljava/text/CharacterIterator;";
const SET_ITERATOR: &str = "(Ljava/text/CharacterIterator;)V";
const LOCALES: &str = "()[Ljava/util/Locale;";
const INT: &str = "()I";
const STEP: &str = "(I)I";
const BOUNDARY: &str = "(I)Z";
const CLONE: &str = "()Ljava/lang/Object;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
const SET_INDEX: &str = "(I)C";
const LOCALE_CLASS: Builtin = Builtin::Collections(collections::Class::Locale);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Init,
    Clone(bool),
    Factory(i32, bool),
    Available,
    DefaultBoundary,
    DefaultPreceding,
    StringText,
    SetText,
    LiveMove,
    GetText,
    Current,
    Locate(i32),
    Step(Option<i32>),
    Equals,
    Hash,
    Description,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (BreakIterator, "<init>", "()V") => Self::Init,
        (BreakIterator, "clone", CLONE) => Self::Clone(false),
        (BreakIterator, "getCharacterInstance", FACTORY | LOCAL_FACTORY) => Self::Factory(abi::CHARACTER, descriptor == LOCAL_FACTORY),
        (BreakIterator, "getWordInstance", FACTORY | LOCAL_FACTORY) => Self::Factory(abi::WORD, descriptor == LOCAL_FACTORY),
        (BreakIterator, "getLineInstance", FACTORY | LOCAL_FACTORY) => Self::Factory(abi::LINE, descriptor == LOCAL_FACTORY),
        (BreakIterator, "getSentenceInstance", FACTORY | LOCAL_FACTORY) => Self::Factory(abi::SENTENCE, descriptor == LOCAL_FACTORY),
        (BreakIterator, "getAvailableLocales", LOCALES) => Self::Available,
        (BreakIterator, "first" | "last" | "current" | "next" | "previous", INT) => Self::Abstract,
        (BreakIterator, "next" | "following", STEP) => Self::Abstract,
        (BreakIterator, "getText", GET_ITERATOR) => Self::Abstract,
        (BreakIterator, "setText", SET_ITERATOR) => Self::Abstract,
        (BreakIterator, "setText", TEXT_ARG) => Self::StringText,
        (BreakIterator, "preceding", STEP) => Self::DefaultPreceding,
        (BreakIterator, "isBoundary", BOUNDARY) => Self::DefaultBoundary,
        (RuleBreakIterator | GraphemeBreakIterator, "first", INT) => Self::Locate(abi::FIRST),
        (RuleBreakIterator | GraphemeBreakIterator, "last", INT) => Self::Locate(abi::LAST),
        (RuleBreakIterator | GraphemeBreakIterator, "current", INT) => Self::Current,
        (RuleBreakIterator | GraphemeBreakIterator, "next", INT) => Self::Step(Some(1)),
        (RuleBreakIterator | GraphemeBreakIterator, "previous", INT) => Self::Step(Some(-1)),
        (RuleBreakIterator | GraphemeBreakIterator, "next", STEP) => Self::Step(None),
        (RuleBreakIterator | GraphemeBreakIterator, "following", STEP) => Self::Locate(abi::FOLLOWING),
        (RuleBreakIterator | GraphemeBreakIterator, "preceding", STEP) => Self::Locate(abi::PRECEDING),
        (RuleBreakIterator | GraphemeBreakIterator, "isBoundary", BOUNDARY) => Self::Locate(abi::BOUNDARY),
        (RuleBreakIterator | GraphemeBreakIterator, "getText", GET_ITERATOR) => Self::GetText,
        (RuleBreakIterator | GraphemeBreakIterator, "setText", SET_ITERATOR) => Self::SetText,
        (RuleBreakIterator, "moveLive", "(II)I") => Self::LiveMove,
        (RuleBreakIterator, "clone", CLONE) => Self::Clone(true),
        (RuleBreakIterator | GraphemeBreakIterator, "equals", EQUALS) => Self::Equals,
        (RuleBreakIterator | GraphemeBreakIterator, "hashCode", INT) => Self::Hash,
        (RuleBreakIterator, "toString", STRING) => Self::Description,
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Init => PROTECTED,
            Self::LiveMove => 0,
            Self::Factory(_, _) => PUBLIC | STATIC,
            Self::Available => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let grapheme = linker.classes.builtin(class) == Some(GraphemeBreakIterator.builtin());
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Init => {}
            Self::Clone(deep) => return clone(class, deep, linker, code),
            Self::Factory(kind, locale) => return factory(class, kind, locale, linker, code),
            Self::Available => {
                return super::spi::available(Some(BreakIteratorProvider), linker, code);
            }
            Self::DefaultBoundary => return default_boundary(linker, code),
            Self::DefaultPreceding => return default_preceding(linker, code),
            Self::StringText => {
                string_text(class, linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::GetText => read(class, 0, TEXT, code),
            Self::LiveMove => return live_move(class, linker, code),
            Self::SetText => return set_text(class, grapheme, linker, code),
            Self::Current => {
                if grapheme {
                    code.extend([W::LocalGet(0), cast(class)]);
                    read(class, 0, POS, code);
                    code.push(write(class, OFFSET));
                }
                position(class, grapheme, linker, code)?;
            }
            Self::Locate(operation) => {
                return locate(class, grapheme, operation, None, linker, code);
            }
            Self::Step(amount) => return locate(class, grapheme, abi::STEP, amount, linker, code),
            Self::Equals => equal(class, grapheme, linker, code)?,
            Self::Hash => hash(class, grapheme, linker, code)?,
            Self::Description => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                read(class, 0, STATE, code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(0),
                    W::ArrayNewDefault(chars),
                    W::Call(linker.import(Import::BreakDescription)),
                    cast(chars),
                    W::StructNew(string),
                ]);
            }
        }
        Ok(Vec::new())
    }
}

fn factory<R: Read + Seek>(
    class: u32,
    kind: i32,
    has_locale: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LOCALE_LOCAL: u32 = 0;
    const RESULT: u32 = 1;
    if has_locale {
        nonnull(0, linker, code);
    } else {
        let default = linker.call(
            class,
            &MethodRef {
                class: LOCALE_CLASS.name().into(),
                name: "getDefault".into(),
                descriptor: LOCALE.into(),
            },
            false,
        )?;
        code.extend([W::Call(default), W::LocalSet(LOCALE_LOCAL)]);
    }
    let grapheme = kind == abi::CHARACTER && linker.classes.target_release() >= 21;
    let implementation = linker.builtin_instance(
        if grapheme {
            GraphemeBreakIterator
        } else {
            RuleBreakIterator
        }
        .builtin(),
    );
    if matches!(kind, abi::WORD | abi::LINE) {
        let thai = linker.builtin_instance(DictionaryBreakIterator.builtin());
        let locale = linker.classes.load_builtin(LOCALE_CLASS);
        let is_thai = virtual_call(Builtin::String, "equals", EQUALS, linker)?;
        read(locale, LOCALE_LOCAL, 0, code);
        code.extend([
            W::Call(concat::word("th", linker)),
            W::Call(is_thai),
            W::If(BlockType::Result(PAYLOAD)),
            W::StructNewDefault(thai),
            W::Else,
            W::StructNewDefault(implementation),
            W::End,
        ]);
    } else {
        code.push(W::StructNewDefault(implementation));
    }
    code.push(W::LocalSet(RESULT));
    put(
        implementation,
        RESULT,
        LOCATION,
        W::LocalGet(LOCALE_LOCAL),
        code,
    );
    put(implementation, RESULT, KIND, W::I32Const(kind), code);
    let set = virtual_call(BreakIterator.builtin(), "setText", TEXT_ARG, linker)?;
    code.extend([
        W::LocalGet(RESULT),
        W::Call(concat::word("", linker)),
        W::Call(set),
        W::LocalGet(RESULT),
    ]);
    Ok(vec![PAYLOAD; if has_locale { 1 } else { 2 }])
}

pub(in crate::wasm::bytecode) fn locales_array<R: Read + Seek>(
    import: Import,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let locale = linker.builtin_instance(LOCALE_CLASS);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let array = linker.classes.load("[Ljava/util/Locale;")?;
    code.extend([
        W::StructNewDefault(locale),
        W::StructNewDefault(string),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(import)),
        cast(array),
    ]);
    Ok(())
}

fn string_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let iterator = linker.builtin_instance(StringCharacterIterator.builtin());
    let init = constructor(
        class,
        StringCharacterIterator.builtin(),
        iterator,
        TEXT_ARG,
        linker,
    )?;
    let set = virtual_call(BreakIterator.builtin(), "setText", SET_ITERATOR, linker)?;
    code.extend([
        W::LocalGet(0),
        W::StructNewDefault(iterator),
        W::LocalTee(2),
        W::LocalGet(1),
        W::Call(init),
        W::LocalGet(2),
        W::Call(set),
    ]);
    Ok(())
}

fn set_text<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CHARS: u32 = 2;
    const BEGIN: u32 = 3;
    const END: u32 = 4;
    const INDEX: u32 = 5;
    const FROM: u32 = 6;
    const TO: u32 = 7;
    let ci = CharacterIterator.builtin();
    let get_begin = virtual_call(ci, "getBeginIndex", INT, linker)?;
    let get_end = virtual_call(ci, "getEndIndex", INT, linker)?;
    let set_index = virtual_call(ci, "setIndex", SET_INDEX, linker)?;
    let current = virtual_call(ci, "current", "()C", linker)?;
    let chars = linker.classes.load("[C")?;
    let string_iterator = linker
        .classes
        .load_builtin(StringCharacterIterator.builtin());
    let string = linker.classes.load_builtin(Builtin::String);
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(get_begin),
        W::LocalSet(BEGIN),
        W::LocalGet(1),
        W::Call(get_end),
        W::LocalSet(END),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(string_iterator)),
        W::If(BlockType::Empty),
    ]);
    read(string_iterator, 1, character_iterator::TEXT, code);
    code.extend([
        cast(string),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::LocalSet(CHARS),
        W::LocalGet(BEGIN),
        W::LocalSet(FROM),
        W::LocalGet(END),
        W::LocalSet(TO),
    ]);
    if grapheme {
        code.extend([
            W::LocalGet(BEGIN),
            W::LocalGet(END),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::LocalGet(END),
            W::I32Const(1),
            W::I32Sub,
            W::Call(set_index),
            W::Drop,
            W::End,
        ]);
    }
    if !grapheme {
        code.extend([W::LocalGet(0), cast(class)]);
        read(string_iterator, 1, character_iterator::REVISION, code);
        code.push(write(class, SCANNED_REVISION));
    }
    code.push(W::Else);
    if !grapheme {
        // Nonconforming iterators may throw or silently clamp the end position.
        // Probe once. Keep a separate cursor only if the probe fails.
        let get_index = virtual_call(ci, "getIndex", INT, linker)?;
        let safe = linker.builtin_instance(SafeCharacterIterator.builtin());
        code.extend([W::Block(BlockType::Empty), W::Block(BlockType::Empty)]);
        exceptions::open_catch(code);
        code.extend([
            W::LocalGet(1),
            W::LocalGet(END),
            W::Call(set_index),
            W::Drop,
            W::LocalGet(1),
            W::Call(get_index),
            W::LocalGet(END),
            W::I32Eq,
            W::BrIf(3),
            W::Br(2),
        ]);
        exceptions::close_catch(code);
        code.push(W::LocalTee(CHARS));
        let illegal = linker
            .classes
            .load_builtin(Builtin::IllegalArgumentException);
        linker.type_test(illegal, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(CHARS),
            W::Throw(TAG),
            W::End,
            W::End,
            W::LocalGet(1),
            W::LocalGet(BEGIN),
            W::LocalGet(END),
            W::LocalGet(BEGIN),
            W::StructNew(safe),
            W::LocalSet(1),
            W::End,
        ]);
    }
    if grapheme {
        code.extend([
            W::LocalGet(END),
            W::LocalGet(BEGIN),
            W::I32Sub,
            W::LocalTee(TO),
            W::ArrayNewDefault(chars),
            W::LocalSet(CHARS),
            W::LocalGet(BEGIN),
            W::LocalSet(INDEX),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(INDEX),
            W::LocalGet(END),
            W::I32GeS,
            W::BrIf(1),
            W::LocalGet(1),
            W::LocalGet(INDEX),
            W::Call(set_index),
            W::Drop,
            W::LocalGet(CHARS),
            cast(chars),
            W::LocalGet(INDEX),
            W::LocalGet(BEGIN),
            W::I32Sub,
            W::LocalGet(1),
            W::Call(current),
            W::ArraySet(chars),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(INDEX),
            W::Br(0),
            W::End,
            W::End,
        ]);
    } else {
        // Only the checksum is needed at installation. Read mutable input
        // lazily, including when the caller has supplied a safe wrapper.
        code.extend([
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::LocalSet(CHARS),
        ]);
    }
    code.push(W::End);
    code.extend([W::LocalGet(0), cast(class), W::LocalGet(CHARS), cast(chars)]);
    read(class, 0, LOCATION, code);
    let locale = linker.classes.load_builtin(LOCALE_CLASS);
    code.push(cast(locale));
    read(class, 0, KIND, code);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::LocalGet(FROM),
        W::LocalGet(TO),
        W::LocalGet(BEGIN),
        W::Call(linker.import(Import::BreakScan)),
        write(class, STATE),
    ]);
    put(class, 0, TEXT, W::LocalGet(1), code);
    put(class, 0, POS, W::LocalGet(BEGIN), code);
    if grapheme {
        let get_index = virtual_call(ci, "getIndex", INT, linker)?;
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(1),
            W::Call(get_index),
            write(class, OFFSET),
        ]);
    } else {
        let first = virtual_call(ci, "first", "()C", linker)?;
        code.extend([W::LocalGet(1), W::Call(first), W::Drop]);
    }
    Ok([PAYLOAD].into_iter().chain([ValType::I32; 5]).collect())
}

fn position<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if grapheme {
        read(class, 0, POS, code);
    } else {
        let index = virtual_call(CharacterIterator.builtin(), "getIndex", INT, linker)?;
        read(class, 0, TEXT, code);
        code.push(W::Call(index));
    }
    Ok(())
}

fn locate<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    operation: i32,
    constant: Option<i32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let has_input = constant.is_none() && !matches!(operation, abi::FIRST | abi::LAST);
    let checks_offset = matches!(operation, abi::FOLLOWING | abi::PRECEDING | abi::BOUNDARY);
    let prior = if has_input { 2 } else { 1 };
    let (result, next) = (prior + 1, prior + 2);
    if operation == abi::STEP && has_input {
        code.extend([W::LocalGet(1), W::I32Eqz, W::If(BlockType::Empty)]);
        if grapheme {
            read(class, 0, OFFSET, code);
        } else {
            position(class, grapheme, linker, code)?;
        }
        code.extend([W::Return, W::End]);
    }
    if !grapheme {
        // A caller may retain the original iterator or mutate it through getText().
        // Rebuild the boundaries only after replacement and preserve its cursor.
        let string_iterator = linker
            .classes
            .load_builtin(StringCharacterIterator.builtin());
        let set = virtual_call(BreakIterator.builtin(), "setText", SET_ITERATOR, linker)?;
        let set_index = virtual_call(CharacterIterator.builtin(), "setIndex", SET_INDEX, linker)?;
        read(class, 0, TEXT, code);
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(string_iterator)),
            W::If(BlockType::Empty),
        ]);
        read(class, 0, TEXT, code);
        code.extend([
            cast(string_iterator),
            W::StructGet {
                struct_type_index: string_iterator,
                field_index: character_iterator::REVISION,
            },
        ]);
        read(class, 0, SCANNED_REVISION, code);
        code.extend([W::I32Ne, W::If(BlockType::Empty)]);
        position(class, false, linker, code)?;
        code.extend([W::LocalSet(prior), W::LocalGet(0)]);
        read(class, 0, TEXT, code);
        code.push(W::Call(set));
        read(class, 0, TEXT, code);
        code.extend([
            W::LocalGet(prior),
            W::Call(set_index),
            W::Drop,
            W::End,
            W::Else,
            W::LocalGet(0),
            W::I32Const(operation),
            if has_input {
                W::LocalGet(1)
            } else {
                W::I32Const(constant.unwrap_or(0))
            },
        ]);
        let target = MethodRef {
            class: RuleBreakIterator.builtin().name().into(),
            name: "moveLive".into(),
            descriptor: "(II)I".into(),
        };
        code.extend([
            W::Call(linker.virtual_call(class, &target, false)?.0),
            W::Return,
            W::End,
        ]);
    }
    read(class, 0, STATE, code);
    code.extend([W::RefAsNonNull, W::I32Const(operation)]);
    position(class, grapheme, linker, code)?;
    code.extend([
        W::LocalTee(prior),
        if has_input {
            W::LocalGet(1)
        } else {
            W::I32Const(constant.unwrap_or(0))
        },
        W::Call(linker.import(Import::BreakMove)),
        W::LocalSet(next),
        W::LocalSet(result),
    ]);
    if checks_offset {
        code.extend([
            W::LocalGet(result),
            W::I32Const(abi::INVALID),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        invalid_offset(class, grapheme, next + 1, linker, code)?;
        code.push(W::End);
    }
    if grapheme {
        if operation != abi::BOUNDARY {
            put(class, 0, POS, W::LocalGet(next), code);
            put(class, 0, OFFSET, W::LocalGet(next), code);
        }
    } else {
        code.extend([
            W::LocalGet(next),
            W::LocalGet(prior),
            W::I32Ne,
            W::If(BlockType::Empty),
        ]);
        read(class, 0, TEXT, code);
        let set_index = virtual_call(CharacterIterator.builtin(), "setIndex", SET_INDEX, linker)?;
        code.extend([W::LocalGet(next), W::Call(set_index), W::Drop, W::End]);
    }
    code.push(W::LocalGet(result));
    let mut locals = vec![ValType::I32; 3];
    if grapheme && checks_offset {
        locals.push(PAYLOAD);
    }
    Ok(locals)
}

fn invalid_offset<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let message = if grapheme {
        let decimal = linker.call(
            class,
            &MethodRef {
                class: Builtin::Wrapper(Primitive::Int).name().into(),
                name: "toString".into(),
                descriptor: "(I)Ljava/lang/String;".into(),
            },
            false,
        )?;
        code.extend([
            W::Call(concat::word("offset is out of bounds: ", linker)),
            W::LocalGet(1),
            W::Call(decimal),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(local),
        ]);
        W::LocalGet(local)
    } else {
        W::Call(concat::word("offset out of bounds", linker))
    };
    throw_message(Builtin::IllegalArgumentException, message, linker, code);
    Ok(())
}

fn default_boundary<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let following = virtual_call(BreakIterator.builtin(), "following", STEP, linker)?;
    code.extend([
        W::LocalGet(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Sub,
        W::Call(following),
        W::LocalTee(2),
        W::I32Const(abi::DONE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    code.extend([W::End, W::LocalGet(2), W::LocalGet(1), W::I32Eq]);
    Ok(vec![ValType::I32])
}

fn default_preceding<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let following = virtual_call(BreakIterator.builtin(), "following", STEP, linker)?;
    let previous = virtual_call(BreakIterator.builtin(), "previous", INT, linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(following),
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        W::I32Const(abi::DONE),
        W::I32Eq,
        W::BrIf(1),
        W::LocalGet(2),
        W::LocalGet(1),
        W::I32LtS,
        W::BrIf(1),
        W::LocalGet(0),
        W::Call(previous),
        W::LocalSet(2),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![ValType::I32])
}

fn clone<R: Read + Seek>(
    class: u32,
    deep: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([W::LocalGet(0), W::Call(linker.object_clone())]);
    if deep {
        code.extend([W::LocalTee(1), cast(class)]);
        read(class, 0, TEXT, code);
        let clone = virtual_call(CharacterIterator.builtin(), "clone", CLONE, linker)?;
        code.extend([W::Call(clone), write(class, TEXT), W::LocalGet(1)]);
        return Ok(vec![PAYLOAD]);
    }
    Ok(Vec::new())
}

fn equal<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    if grapheme {
        for field in [POS, OFFSET] {
            read(class, 0, field, code);
            read(class, 1, field, code);
            code.extend([
                W::I32Ne,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
        }
    }
    read(class, 0, STATE, code);
    code.push(W::RefAsNonNull);
    read(class, 1, STATE, code);
    code.extend([
        W::RefAsNonNull,
        W::Call(linker.import(Import::BreakEqual)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    read(class, 0, TEXT, code);
    read(class, 1, TEXT, code);
    code.push(W::Call(virtual_call(
        Builtin::Object,
        "equals",
        EQUALS,
        linker,
    )?));
    Ok(())
}

fn hash<R: Read + Seek>(
    class: u32,
    grapheme: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if grapheme {
        read(class, 0, TEXT, code);
        let hash = virtual_call(Builtin::Object, "hashCode", INT, linker)?;
        code.extend([
            W::Call(hash),
            W::I32Const(31),
            W::I32Add,
            W::I32Const(31),
            W::I32Mul,
        ]);
        read(class, 0, OFFSET, code);
        code.extend([W::I32Add, W::I32Const(31), W::I32Mul]);
    }
    read(class, 0, STATE, code);
    code.extend([
        W::RefAsNonNull,
        W::Call(linker.import(Import::BreakChecksum)),
        W::I32WrapI64,
    ]);
    if grapheme {
        code.extend([W::I32Add, W::I32Const(31), W::I32Mul]);
        read(class, 0, STATE, code);
        code.extend([W::RefAsNonNull, W::I32Const(abi::RANK)]);
        read(class, 0, POS, code);
        code.extend([
            W::I32Const(0),
            W::Call(linker.import(Import::BreakMove)),
            W::Drop,
            W::I32Add,
        ]);
    }
    Ok(())
}

// The host returns (result, cursor, start, length). A nonzero length
// requests more input. Save the original cursor until the move is resolved.
fn live_move<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 3;
    const BUFFER: u32 = 4;
    const BEGIN: u32 = 5;
    const END: u32 = 6;
    const PRIOR: u32 = 7;
    const FROM: u32 = 8;
    const LEN: u32 = 9;
    const INDEX: u32 = 10;
    const RESULT: u32 = 11;
    const NEXT: u32 = 12;
    let ci = CharacterIterator.builtin();
    let chars = l.classes.load("[C")?;
    let locale = l.classes.load_builtin(LOCALE_CLASS);
    let set = virtual_call(ci, "setIndex", SET_INDEX, l)?;
    read(class, 0, TEXT, c);
    c.push(W::LocalSet(SOURCE));
    for (method, slot) in [
        ("getBeginIndex", BEGIN),
        ("getEndIndex", END),
        ("getIndex", PRIOR),
    ] {
        c.extend([
            W::LocalGet(SOURCE),
            W::Call(virtual_call(ci, method, INT, l)?),
            W::LocalSet(slot),
        ]);
    }
    c.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(LEN),
        W::ArrayNewDefault(chars),
        W::LocalSet(BUFFER),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(BUFFER),
        cast(chars),
        W::LocalGet(INDEX),
        W::LocalGet(SOURCE),
        W::LocalGet(FROM),
        W::LocalGet(INDEX),
        W::I32Add,
        W::Call(set),
        W::ArraySet(chars),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(BUFFER),
        cast(chars),
    ]);
    read(class, 0, LOCATION, c);
    c.push(cast(locale));
    read(class, 0, KIND, c);
    c.extend([
        W::I32Const(l.classes.target_release().into()),
        W::LocalGet(BEGIN),
        W::LocalGet(END),
        W::LocalGet(PRIOR),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(FROM),
        W::Call(l.import(Import::BreakWindow)),
        W::LocalSet(LEN),
        W::LocalSet(FROM),
        W::LocalSet(NEXT),
        W::LocalSet(RESULT),
        W::LocalGet(LEN),
        W::BrIf(0),
        W::End,
        W::End,
        W::LocalGet(RESULT),
        W::I32Const(abi::INVALID),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    invalid_offset(class, false, 0, l, c)?;
    c.extend([
        W::End,
        W::LocalGet(SOURCE),
        W::LocalGet(NEXT),
        W::Call(set),
        W::Drop,
        W::LocalGet(RESULT),
    ]);
    Ok([PAYLOAD, PAYLOAD]
        .into_iter()
        .chain([ValType::I32; 8])
        .collect())
}
