//! XML properties over the application's Java input and output streams.

mod output;

use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        arrays::ARRAY_HEAP,
        documents::{self, nonnull},
        exceptions::io,
        monitor, standard,
    },
};

pub(super) const INVALID: Builtin = Builtin::IoException(io::Class::InvalidPropertiesFormat);
const UNSUPPORTED: Builtin = Builtin::Document(documents::Class::UnsupportedEncoding);
const CHARSET: Builtin = Builtin::Document(documents::Class::Charset);
const STRING: &str = "()Ljava/lang/String;";

pub(super) fn load<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PAIRS: u32 = 2;
    const FAILURE: u32 = 3;
    const MESSAGE: u32 = 4;
    const STATUS: u32 = 5;
    const INDEX: u32 = 6;
    const CLOSE_FAILURE: u32 = 7;
    const CAUSE: u32 = 8;
    let release = linker.classes.target_release();
    let builtin = Builtin::Document(documents::Class::SaxContext);
    let context = linker.builtin_instance(builtin);
    let read = linker.call(
        context,
        &MethodRef {
            class: builtin.name().into(),
            name: "read".into(),
            descriptor:
                "(Lunjw/internal/FastSaxContext;Ljava/lang/Object;I)Ljava/lang/Throwable;".into(),
        },
        false,
    )?;
    let bytes = linker.classes.load("[B")?;
    let chars = linker.classes.load("[C")?;
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let string = linker.runtime_string();
    let close = virtual_call(Builtin::InputStream, "close", "()V", linker)?;
    nonnull(1, linker, code);
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::LocalGet(1),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::StructNew(context),
        W::RefFunc(read),
        W::I32Const(4096),
        W::ArrayNewDefault(bytes),
        W::StructNewDefault(string),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(0),
        W::ArrayNewDefault(objects),
        W::I32Const(i32::from(release)),
        W::Call(linker.import(Import::PropertyXmlLoad)),
        W::LocalSet(STATUS),
        W::LocalSet(MESSAGE),
        W::LocalSet(FAILURE),
        W::LocalSet(PAIRS),
    ]);
    if release > 8 {
        // The parser closes its input even when an overridden setProperty throws.
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        apply_pairs(class, objects, PAIRS, INDEX, linker, code)?;
        code.push(W::Br(2));
        exceptions::close_catch(code);
        code.extend([W::LocalSet(FAILURE), W::End]);
    }
    // The XML reader closes on completion. Properties closes once more on success.
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(1),
        W::Call(close),
        W::RefNull(NULL_REF),
        W::Br(1),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(CLOSE_FAILURE),
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FAILURE),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(STATUS),
        W::I32Eqz,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(MESSAGE),
        W::StructNew(string),
        W::LocalSet(MESSAGE),
        W::LocalGet(STATUS),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(linker.exception(UNSUPPORTED), W::LocalGet(MESSAGE), code);
    code.push(W::End);
    let sax = linker.exception(Builtin::Document(documents::Class::SaxParsingError));
    let cause = exceptions::new_throwable(sax, W::RefNull(NULL_REF), W::LocalGet(MESSAGE), true);
    code.extend(cause[..5].iter().cloned());
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
        W::StructNew(sax),
        W::LocalSet(CAUSE),
    ]);
    let prefix = if release == 8 {
        "org.xml.sax.SAXParseException; "
    } else {
        "jdk.internal.org.xml.sax.SAXParseException; "
    };
    code.extend([
        W::Call(concat::word(prefix, linker)),
        W::LocalGet(MESSAGE),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(MESSAGE),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(INVALID),
        W::LocalGet(CAUSE),
        W::LocalGet(MESSAGE),
        true,
    ));
    code.extend([W::Throw(exceptions::TAG), W::End]);
    if release == 8 {
        code.extend([
            W::LocalGet(CLOSE_FAILURE),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(close),
            W::LocalGet(CLOSE_FAILURE),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        apply_pairs(class, objects, PAIRS, INDEX, linker, code)?;
    } else {
        let io = linker.classes.load_builtin(Builtin::IOException);
        code.extend([
            W::LocalGet(CLOSE_FAILURE),
            W::RefIsNull,
            W::I32Eqz,
            W::LocalGet(CLOSE_FAILURE),
            W::RefTestNonNull(HeapType::Concrete(io)),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(CLOSE_FAILURE),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    code.extend([W::LocalGet(1), W::Call(close)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn apply_pairs<R: Read + Seek>(
    class: u32,
    array: u32,
    pairs: u32,
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let insert = virtual_method(class, Properties, "setProperty", SET_PROPERTY, linker)?;
    code.extend([
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(pairs),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(0),
        W::LocalGet(pairs),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalGet(pairs),
        cast(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(array),
        W::Call(insert),
        W::Drop,
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Encoding {
    Default,
    Name,
    Charset,
}

const STORE_BY_NAME: &str = "(Ljava/io/OutputStream;Ljava/lang/String;Ljava/lang/String;)V";
const STORE_BY_CHARSET: &str =
    "(Ljava/io/OutputStream;Ljava/lang/String;Ljava/nio/charset/Charset;)V";

pub(super) fn store<R: Read + Seek>(
    class: u32,
    encoding: Encoding,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let release = linker.classes.target_release();
    if matches!(encoding, Encoding::Default) {
        return store_default(class, release, linker, code);
    }
    if matches!(encoding, Encoding::Name) && release > 8 {
        return store_by_name(class, linker, code);
    }
    let base = 4;
    let label = base;
    let list = base + 1;
    let iter = base + 2;
    let entry = base + 3;
    let key = base + 4;
    let value = base + 5;
    let pairs = base + 6;
    let failure = base + 7;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    if matches!(encoding, Encoding::Charset) {
        for (local, argument) in [(1, "OutputStream"), (3, "Charset")] {
            code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
            let message = concat::word(argument, linker);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::NullPointerException),
                W::Call(message),
                code,
            );
            code.push(W::End);
        }
        code.extend([
            W::LocalGet(3),
            W::Call(virtual_call(CHARSET, "name", STRING, linker)?),
        ]);
    } else {
        nonnull(1, linker, code);
        nonnull(3, linker, code);
        code.push(W::LocalGet(3));
    }
    code.push(W::LocalSet(label));
    code.extend(standard::text(label, string, chars));
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::TextCharsetName)),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(linker.exception(UNSUPPORTED), W::LocalGet(label), code);
    code.push(W::End);
    let enter = linker.monitor(monitor::Operation::Enter);
    let exit = linker.monitor(monitor::Operation::Exit);
    let (list_class, init) = constructor(class, Builtin::Collections(ArrayList), "()V", linker)?;
    let add = virtual_method(class, ArrayList, "add", HAS, linker)?;
    let entries = virtual_method(class, Properties, "entrySet", SET_VIEW, linker)?;
    let iterator = virtual_method(class, Set, "iterator", ITERATOR, linker)?;
    let has_next = virtual_method(class, Iterator, "hasNext", HAS_NEXT, linker)?;
    let next = virtual_method(class, Iterator, "next", NEXT, linker)?;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    code.extend([W::LocalGet(0), W::Call(enter), W::Block(BlockType::Empty)]);
    exceptions::open_catch(code);
    code.extend([
        W::StructNewDefault(list_class),
        W::LocalTee(list),
        W::Call(init),
        W::LocalGet(0),
        W::Call(entries),
        W::Call(iterator),
        W::LocalSet(iter),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iter),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(iter),
        W::Call(next),
        W::LocalSet(entry),
    ]);
    for (getter, target) in [("getKey", key), ("getValue", value)] {
        code.extend([
            W::LocalGet(entry),
            W::Call(virtual_method(class, MapEntry, getter, NEXT, linker)?),
            W::LocalTee(target),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        if release <= 11 {
            code.push(W::Br(1));
        } else {
            let message = concat::word("Keys and values in Properties must be Strings", linker);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::ClassCastException),
                W::Call(message),
                code,
            );
        }
        code.push(W::End);
    }
    for target in [key, value] {
        code.extend([
            W::LocalGet(list),
            W::LocalGet(target),
            W::Call(add),
            W::Drop,
        ]);
    }
    let to_array = virtual_method(class, ArrayList, "toArray", "()[Ljava/lang/Object;", linker)?;
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(list),
        W::Call(to_array),
        W::LocalSet(pairs),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(failure),
        W::LocalGet(0),
        W::Call(exit),
        W::LocalGet(failure),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    code.extend([
        W::LocalGet(0),
        W::Call(exit),
        W::LocalGet(pairs),
        cast(array),
    ]);
    for slot in [2, label] {
        code.extend([
            W::LocalGet(slot),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::Ref(wasm_encoder::RefType {
                nullable: true,
                heap_type: ARRAY_HEAP,
            }))),
            W::RefNull(ARRAY_HEAP),
            W::Else,
        ]);
        code.extend(standard::text(slot, string, chars));
        code.push(W::End);
    }
    let bytes = linker.classes.load("[B")?;
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::I32Const(i32::from(release)),
        W::Call(linker.import(Import::PropertyXmlStore)),
        W::LocalTee(pairs),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(linker.exception(UNSUPPORTED), W::LocalGet(label), code);
    code.push(W::End);
    // PropertyXmlStore returns an empty array for text forbidden in XML 1.0.
    code.extend([
        W::LocalGet(pairs),
        cast(bytes),
        W::ArrayLen,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let message = concat::word("Invalid XML 1.0 character in properties", linker);
    exceptions::throw_new_with_message(linker.exception(Builtin::IOException), W::Call(message), code);
    code.push(W::End);
    output::write(class, bytes, pairs, label, failure, linker, code)?;
    let mut locals = vec![PAYLOAD; 8];
    locals.extend_from_slice(output::LOCALS);
    Ok(locals)
}

fn store_default<R: Read + Seek>(
    class: u32,
    release: u16,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend((0..=2).map(W::LocalGet));
    let descriptor = if release == 8 {
        code.push(W::Call(concat::word("UTF-8", linker)));
        STORE_BY_NAME
    } else {
        let utf8 = linker.object_constant(
            Builtin::Document(documents::Class::StandardCharsets),
            "UTF_8",
        );
        code.extend([
            W::Call(linker.initialize(utf8.owner)),
            W::GlobalGet(utf8.index),
        ]);
        STORE_BY_CHARSET
    };
    code.push(W::Call(virtual_method(
        class,
        Properties,
        "storeToXML",
        descriptor,
        linker,
    )?));
    Ok(vec![])
}

fn store_by_name<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FAILURE: u32 = 4;
    nonnull(1, linker, code);
    nonnull(3, linker, code);
    let charset = linker.call(
        class,
        &MethodRef {
            class: CHARSET.name().into(),
            name: "forName".into(),
            descriptor: "(Ljava/lang/String;)Ljava/nio/charset/Charset;".into(),
        },
        false,
    )?;
    exceptions::open_catch(code);
    code.extend((0..=3).map(W::LocalGet));
    code.extend([
        W::Call(charset),
        W::Call(virtual_method(
            class,
            Properties,
            "storeToXML",
            STORE_BY_CHARSET,
            linker,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(FAILURE));
    let invalid = linker.exception(Builtin::IllegalCharsetNameException);
    let unsupported = linker.exception(Builtin::UnsupportedCharsetException);
    code.extend([
        W::LocalGet(FAILURE),
        W::RefTestNonNull(HeapType::Concrete(invalid)),
        W::LocalGet(FAILURE),
        W::RefTestNonNull(HeapType::Concrete(unsupported)),
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(linker.exception(UNSUPPORTED), W::LocalGet(3), code);
    code.extend([W::End, W::LocalGet(FAILURE), W::Throw(exceptions::TAG)]);
    Ok(vec![PAYLOAD])
}
