//! Effective JAXP external access properties for a TransformerFactory.
//! A null field denotes the platform default. An empty string denies access.
use super::*;

pub(super) const STYLESHEET: u32 = 4;
const DTD: u32 = 5;
const PROPERTIES: [(u32, &str); 2] = [
    (
        STYLESHEET,
        "http://javax.xml.XMLConstants/property/accessExternalStylesheet",
    ),
    (
        DTD,
        "http://javax.xml.XMLConstants/property/accessExternalDTD",
    ),
];

pub(super) fn factory<R: Read + Seek>(
    class: u32,
    named: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use super::super::jaxp::{self, Factory};
    let secure_default = linker.classes.target_release() >= 25;
    code.extend([NONE, NONE, W::I32Const(i32::from(secure_default)), NONE]);
    let kind = match named {
        1 => Factory::DefaultTransform,
        2 => Factory::NamedTransform,
        _ => Factory::Transform,
    };
    jaxp::defaults(class, kind, if named == 2 { 2 } else { 0 }, linker, code)?;
    code.push(W::StructNew(instance(TransformFactoryImpl, linker)));
    Ok(vec![PAYLOAD, PAYLOAD])
}

pub(super) use super::super::jaxp::secure;

pub(super) fn attribute<R: Read + Seek>(
    class: u32,
    write: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let equals = linker.string_equals();
    for (slot, name) in PROPERTIES {
        code.extend([
            W::LocalGet(1),
            literal(name, linker),
            W::Call(equals),
            W::If(BlockType::Empty),
        ]);
        if write {
            let string = linker.classes.load_builtin(Builtin::String);
            code.extend([
                W::LocalGet(2),
                W::RefTestNonNull(HeapType::Concrete(string)),
                W::I32Eqz,
            ]);
            reject(Builtin::ClassCastException, linker, code);
            set(class, slot, 0, 2, code);
        } else {
            field(class, slot, 0, code);
            code.extend([
                W::LocalTee(2),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                literal("all", linker),
                W::Else,
                W::LocalGet(2),
                W::End,
            ]);
        }
        code.extend([W::Return, W::End]);
    }
}

const SOURCE: u32 = 3;
const PLAN: u32 = 17;
const HREF: u32 = 18;
const BASE: u32 = 19;

fn system_id<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Document(TransformSource),
            "getSystemId",
            GET_STRING,
            l,
        )?),
        W::LocalSet(BASE),
    ]);
    chars(BASE, true, l, c)
}

fn request<R: Read + Seek>(
    op: i32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalGet(PLAN), W::RefAsNonNull, W::I32Const(op)]);
    template("[C", l, c)?;
    c.extend([
        W::Call(l.import(Import::XmlStylesheetRequest)),
        W::LocalSet(local),
    ]);
    wrap_string(local, l, c);
    c.push(W::LocalSet(local));
    Ok(())
}

// The guest owns resolver callbacks and all I/O. Only the fallback URI is
// checked against ACCESS_EXTERNAL_STYLESHEET, before opening a stream.
pub(super) fn compile<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalGet(SOURCE), W::RefAsNonNull]);
    system_id(l, c)?;
    field(class, STYLESHEET, 0, c);
    c.push(W::LocalSet(BASE));
    chars(BASE, true, l, c)?;
    c.extend([
        W::Call(l.import(Import::XmlStylesheetPrepare)),
        W::LocalSet(PLAN),
        W::LocalSet(SOURCE),
        W::LocalGet(PLAN),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    request(0, HREF, l, c)?;
    c.extend([W::LocalGet(HREF), W::RefIsNull, W::BrIf(1)]);
    supply(class, 0, CONFIGURATION, l, c)?;
    c.extend([W::Br(0), W::End, W::End, W::Br(2)]);
    exceptions::close_catch(c);
    c.push(W::LocalSet(BASE));
    let error = l.exception(CONFIGURATION);
    c.extend([
        W::LocalGet(BASE),
        NONE,
        W::LocalGet(BASE),
        W::Call(l.object_to_string()?),
        W::I32Const(exceptions::CAUSE_LOCKED),
        NONE,
        NONE,
        W::StructNew(error),
    ]);
    c.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(PLAN),
        W::RefAsNonNull,
        W::Call(l.import(Import::XmlStylesheetFinish)),
        W::LocalSet(SOURCE),
        W::End,
        W::LocalGet(SOURCE),
        W::RefIsNull,
    ]);
    reject(CONFIGURATION, l, c);
    Ok(())
}

fn supply<R: Read + Seek>(
    class: u32,
    resolver: u32,
    error: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([NONE, W::LocalSet(1)]);
    field(class, resolver, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    request(1, BASE, l, c)?;
    field(class, resolver, 0, c);
    c.extend([
        W::LocalGet(HREF),
        W::LocalGet(BASE),
        W::Call(virtual_call(
            Builtin::Document(UriResolver),
            "resolve",
            "(Ljava/lang/String;Ljava/lang/String;)Ljavax/xml/transform/Source;",
            l,
        )?),
        W::LocalSet(1),
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    request(2, BASE, l, c)?;
    c.extend([W::LocalGet(BASE), W::RefIsNull]);
    reject(error, l, c);
    c.extend([
        NONE,
        NONE,
        W::LocalGet(BASE),
        NONE,
        NONE,
        W::StructNew(instance(StreamSource, l)),
        W::LocalSet(1),
        W::End,
    ]);
    source_tree::<3, 4, _>(None, error, l, c)?;
    c.extend([W::LocalGet(SOURCE), W::RefIsNull]);
    reject(error, l, c);
    c.extend([
        W::LocalGet(PLAN),
        W::RefAsNonNull,
        W::LocalGet(SOURCE),
        W::RefAsNonNull,
    ]);
    system_id(l, c)?;
    c.extend([W::Call(l.import(Import::XmlStylesheetSupply)), W::I32Eqz]);
    reject(error, l, c);

    Ok(())
}

pub(super) fn evaluate<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(SOURCE),
        W::LocalSet(20),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    field(class, SHEET, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(SOURCE),
        W::RefAsNonNull,
        W::Call(crate::wasm::bytecode::instant::static_call(
            class,
            Builtin::Collections(crate::wasm::bytecode::collections::Class::Locale),
            "getDefault",
            "()Ljava/util/Locale;",
            linker,
        )?),
        cast(linker.classes.load_builtin(Builtin::Collections(
            crate::wasm::bytecode::collections::Class::Locale,
        ))),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::LocalGet(PLAN),
        W::Call(linker.import(Import::XmlStylesheetEvaluate)),
        // The caller resets the input mode after a stylesheet succeeds.
        W::LocalSet(4),
        W::LocalSet(PLAN),
        W::LocalSet(SOURCE),
        W::LocalGet(4),
        W::I32Const(tr::NUMBER_VERIFY),
        W::I32Eq,
    ]);
    reject(Builtin::VerifyError, linker, code);
    code.extend([
        W::LocalGet(4),
        W::I32Const(tr::NUMBER_BOUNDS),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::StructNewDefault(linker.exception(Builtin::ArrayIndexOutOfBoundsException)),
        NONE,
        NONE,
        W::I32Const(exceptions::CAUSE_LOCKED),
        NONE,
        NONE,
        W::StructNew(linker.exception(TRANSFORM)),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(PLAN),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    request(0, HREF, linker, code)?;
    supply(class, RESOLVER, TRANSFORM, linker, code)?;
    code.extend([
        W::LocalGet(20),
        W::LocalSet(SOURCE),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(SOURCE),
        W::RefIsNull,
    ]);

    Ok(())
}
