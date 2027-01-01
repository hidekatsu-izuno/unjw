//! Request application-supplied schemas without retaining a guest callback
//! across parser operations or sharing a cursor between compilations.
use super::*;

// Each entry point reuses its input scratch locals after the document
// has been read. The Validator must retain its Result and source handle.
const FACTORY: [u32; 6] = [5, 8, 10, 11, 12, 2];
const VALIDATOR: [u32; 6] = [6, 5, stax::TREE, 18, 19, 17];

fn request<R: Read + Seek>(
    state: u32,
    temp: u32,
    key: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalGet(state), W::RefAsNonNull, W::I32Const(key)]);
    if key == 3 {
        transform::chars(temp, false, l, c)?;
    } else {
        c.extend([W::I32Const(0), W::ArrayNewDefault(l.classes.load("[C")?)]);
    }
    c.extend([
        W::Call(l.import(Import::XmlSchemaRequest)),
        W::LocalTee(temp),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NONE,
        W::Else,
        W::LocalGet(temp),
        W::StructNew(l.runtime_string()),
        W::End,
    ]);
    Ok(())
}

pub(super) fn add<R: Read + Seek>(
    class: u32,
    dynamic: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    resolve(class, dynamic, false, l, c)
}

// Handler arguments remain live through the output callback.
pub(super) fn resolve<R: Read + Seek>(
    class: u32,
    dynamic: bool,
    handler: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let [pending, state, source, system, input, temp] = if handler {
        [9, 6, 8, 11, 12, 14]
    } else if dynamic {
        VALIDATOR
    } else {
        FACTORY
    };
    if dynamic {
        field(class, 1, 0, c);
        if handler {
            c.push(W::LocalSet(state));
            streams::handle(instance(SchemaEventSink, l), 5, c);
            c.push(W::LocalSet(source));
            field(class, 11, 0, c);
            c.extend([
                W::LocalTee(input),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                NONE,
                W::Else,
                W::LocalGet(input),
                W::Call(virtual_call(
                    Builtin::Document(SaxLocator),
                    "getSystemId",
                    "()Ljava/lang/String;",
                    l,
                )?),
                W::End,
                W::LocalSet(system),
            ]);
        } else {
            c.extend([
                W::LocalSet(state),
                W::LocalGet(SOURCE_HANDLE),
                W::LocalSet(source),
                W::LocalGet(4),
                W::LocalSet(system),
            ]);
        }
    }
    let initial = if !dynamic {
        0
    } else if l.classes.target_release() == 8 {
        3
    } else {
        5
    };
    if handler {
        field(class, handler::GRAMMAR, 0, c);
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(initial),
            W::Else,
        ]);
        field(class, handler::GRAMMAR, 0, c);
        c.extend([W::LocalSet(state), W::I32Const(8), W::End]);
    } else {
        c.push(W::I32Const(initial));
    }
    c.extend([
        W::LocalSet(pending),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(state),
        W::LocalGet(source),
    ]);
    transform::chars(system, true, l, c)?;
    c.extend([
        W::LocalGet(pending),
        W::Call(l.import(Import::XmlSchemaStage)),
        W::LocalSet(pending),
        W::LocalTee(state),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    report(class, 0, None, l, c)?;
    c.extend([W::End, W::LocalGet(pending), W::I32Eqz, W::BrIf(1)]);
    field(class, if dynamic { 2 } else { 1 }, 0, c);
    c.extend([
        W::LocalTee(input),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(input),
        literal(XSD, l),
    ]);
    request(state, temp, 0, l, c)?;
    c.push(NONE);
    request(state, temp, 1, l, c)?;
    request(state, temp, 2, l, c)?;
    c.extend([
        resolve_resource(l)?,
        W::LocalSet(input),
        W::End,
        W::LocalGet(input),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    // Only an unresolved reference reaches the automatic access check.
    // The host returns a logical URI, never the contents of a host file.
    c.push(W::Block(BlockType::Result(PAYLOAD)));
    field(class, if dynamic { 6 } else { 5 }, 0, c);
    c.extend([
        W::BrOnNonNull(0),
        literal("all", l),
        W::End,
        W::LocalSet(temp),
    ]);
    request(state, temp, 3, l, c)?;
    c.extend([W::LocalTee(system), W::RefIsNull, W::If(BlockType::Empty)]);
    if dynamic {
        // The host distinguishes a required schema from a lax wildcard.
        // Resume the request loop without parsing a null LSInput.
        c.extend([
            W::I32Const(7),
            W::LocalSet(pending),
            W::RefNull(RefType::EXTERNREF.heap_type),
            W::LocalSet(source),
            NONE,
            W::LocalSet(system),
            W::Br(2),
        ]);
    } else {
        report(class, 0, None, l, c)?;
    }
    c.extend([
        W::End,
        W::LocalGet(system),
        W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
        W::If(BlockType::Empty),
    ]);
    report(class, 0, None, l, c)?;
    c.extend([
        W::End,
        NONE,
        NONE,
        NONE,
        W::LocalGet(system),
        NONE,
        NONE,
        NONE,
        W::I32Const(0),
        W::StructNew(instance(InputImpl, l)),
        W::LocalSet(input),
        W::End,
        W::LocalGet(input),
        W::Call(virtual_call(
            Builtin::Document(LSInput),
            "getSystemId",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(system),
    ]);
    // Use the ordinary LS parser for the LSInput's character stream, byte
    // stream, encoding and string data. Resolver exceptions propagate as-is.
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend([
        W::StructNewDefault(instance(DomProvider, l)),
        W::I32Const(1),
        NONE,
        W::Call(virtual_call(
            Builtin::Document(DOMImplementationLS),
            "createLSParser",
            "(SLjava/lang/String;)Lorg/w3c/dom/ls/LSParser;",
            l,
        )?),
        W::LocalGet(input),
        W::Call(virtual_call(
            Builtin::Document(LSParser),
            "parse",
            "(Lorg/w3c/dom/ls/LSInput;)Lorg/w3c/dom/Document;",
            l,
        )?),
        W::LocalSet(temp),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(temp),
        W::RefTestNonNull(HeapType::Concrete(
            l.exception(Builtin::Document(LSException)),
        )),
        W::If(BlockType::Empty),
    ]);
    report(class, 0, None, l, c)?;
    c.extend([W::End, W::LocalGet(temp), W::Throw(exceptions::TAG), W::End]);
    streams::handle(instance(DocumentImpl, l), temp, c);
    c.extend([W::LocalSet(source), W::Br(0), W::End, W::End]);
    if dynamic {
        c.push(W::LocalGet(state));
        if handler {
            streams::handle(instance(SchemaEventSink, l), 5, c);
        } else {
            c.push(W::RefNull(RefType::EXTERNREF.heap_type));
        }
        c.extend([
            NONE,
            W::I32Const(2),
            W::Call(l.import(Import::XmlSchemaStage)),
            W::Drop,
            W::LocalTee(state),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        report(class, 0, None, l, c)?;
        c.extend([W::End, W::LocalGet(state)]);
    }
    Ok(())
}
