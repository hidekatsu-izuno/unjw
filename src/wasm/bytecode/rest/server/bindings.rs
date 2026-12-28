//! Materialize the binding plan once, before the listener is opened.
use super::*;
const PARAM: &str = "java/lang/reflect/Parameter";
const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const ITER: &str = "java/util/Iterator";
const ENTRY: &str = "java/util/Map$Entry";
pub(super) const EXT: ValType = ValType::Ref(wasm_encoder::RefType::EXTERNREF);
pub(super) fn register<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    c.extend([
        LocalGet(14),
        v(
            METHOD,
            "getParameters",
            "()[Ljava/lang/reflect/Parameter;",
            l,
        )?,
        LocalTee(18),
        cast(params),
        ArrayLen,
        I32Const(5),
        I32Mul,
        I32Const(1),
        I32Add,
        ArrayNewDefault(objects),
        LocalTee(20),
        cast(objects),
        I32Const(0),
        LocalGet(15),
        ArraySet(objects),
        I32Const(0),
        LocalSet(21),
        Block(E),
        Loop(E),
        LocalGet(21),
        LocalGet(18),
        cast(params),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(18),
        cast(params),
        LocalGet(21),
        ArrayGet(params),
        LocalSet(19),
    ]);
    for (index, kind) in ["", "PathParam", "QueryParam", "HeaderParam", "DefaultValue"]
        .iter()
        .enumerate()
    {
        c.extend([
            LocalGet(20),
            cast(objects),
            LocalGet(21),
            I32Const(5),
            I32Mul,
            I32Const(index as i32 + 1),
            I32Add,
        ]);
        if kind.is_empty() {
            c.extend([
                LocalGet(19),
                v(PARAM, "getType", "()Ljava/lang/Class;", l)?,
                v(CLASS, "getName", STR, l)?,
            ]);
        } else {
            let ty = format!("jakarta/ws/rs/{kind}");
            annotation(19, PARAM, &ty, l, c)?;
            c.extend([
                LocalTee(23),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                NULL,
                Else,
                LocalGet(23),
                v(&ty, "value", STR, l)?,
                End,
            ]);
        }
        c.push(ArraySet(objects));
    }
    c.extend([
        LocalGet(21),
        I32Const(1),
        I32Add,
        LocalSet(21),
        Br(0),
        End,
        End,
        LocalGet(17),
        LocalGet(20),
        cast(objects),
        I32Const(l.classes.target_release().into()),
        Call(l.import(Import::RestRegister)),
        LocalTee(17),
        RefIsNull,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
pub(super) fn arguments<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    c.extend([
        LocalGet(3),
        v(METHOD, "getParameterCount", "()I", l)?,
        ArrayNewDefault(objects),
        LocalSet(7),
        Block(E),
        Loop(E),
        LocalGet(8),
        LocalGet(7),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(6),
        RefAsNonNull,
        LocalGet(8),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestArgument)),
        LocalSet(10),
        LocalSet(9),
        LocalGet(10),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(9),
        I32Const(1),
        I32Ne,
        If(E),
        LocalGet(10),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(10),
    ]);
    for (kind, ty) in [
        (2, "Integer"),
        (3, "Long"),
        (4, "Boolean"),
        (5, "Short"),
        (6, "Byte"),
        (7, "Float"),
        (8, "Double"),
    ] {
        c.extend([
            LocalGet(9),
            I32Const(kind),
            I32Eq,
            If(E),
            LocalGet(10),
            Call(static_call(
                id,
                builtin(&format!("java/lang/{ty}")),
                "valueOf",
                &format!("(Ljava/lang/String;)Ljava/lang/{ty};"),
                l,
            )?),
            LocalSet(10),
            End,
        ]);
    }
    c.extend([
        End,
        LocalGet(7),
        cast(objects),
        LocalGet(8),
        LocalGet(10),
        ArraySet(objects),
        End,
        LocalGet(8),
        I32Const(1),
        I32Add,
        LocalSet(8),
        Br(0),
        End,
        End,
    ]);
    Ok(())
}
fn iterate<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(slot),
        Block(E),
        Loop(E),
        LocalGet(slot),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(slot),
        v(ITER, "next", OBJ, l)?,
    ]);
    Ok(())
}
fn header<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let chars = l.classes.load("[C")?;
    c.extend([LocalGet(6), RefAsNonNull]);
    for slot in [12, 13] {
        field(l.runtime_string(), 0, slot, c);
        c.push(cast(chars));
    }
    c.extend([Call(l.import(Import::RestHeader)), I32Eqz, If(E)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
pub(super) fn response<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    let resp = l.classes.load_builtin(builtin(RESPONSE));
    c.extend([I32Const(200), LocalSet(9), LocalGet(5)]);
    l.type_test(resp, c);
    c.extend([
        If(E),
        LocalGet(5),
        LocalTee(11),
        v(RESPONSE, "getStatus", "()I", l)?,
        LocalSet(9),
        LocalGet(11),
        v(
            RESPONSE,
            "getStringHeaders",
            "()Ljakarta/ws/rs/core/MultivaluedMap;",
            l,
        )?,
        v("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    iterate(7, l, c)?;
    c.extend([
        LocalTee(10),
        v(ENTRY, "getKey", OBJ, l)?,
        LocalSet(12),
        LocalGet(10),
        v(ENTRY, "getValue", OBJ, l)?,
    ]);
    iterate(14, l, c)?;
    c.push(LocalSet(13));
    header(l, c)?;
    c.extend([
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        LocalGet(11),
        v(RESPONSE, "getEntity", OBJ, l)?,
        LocalSet(5),
        End,
        LocalGet(5),
        RefIsNull,
        If(E),
        I32Const(0),
        ArrayNewDefault(bytes),
        LocalSet(5),
        Else,
        LocalGet(5),
    ]);
    l.type_test(bytes, c);
    c.extend([
        If(E),
        LocalGet(11),
        RefIsNull,
        If(E),
        lit("Content-Type", l),
        LocalSet(12),
        lit("application/octet-stream", l),
        LocalSet(13),
    ]);
    header(l, c)?;
    c.extend([
        End,
        Else,
        LocalGet(5),
        Call(l.object_to_string()?),
        LocalGet(11),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        lit("UTF-8", l),
        Else,
        LocalGet(11),
        v(
            RESPONSE,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        LocalTee(12),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        lit("UTF-8", l),
        Else,
    ]);
    part::charset(12, l, c)?;
    c.extend([
        End,
        End,
        v(STRING, "getBytes", "(Ljava/lang/String;)[B", l)?,
        LocalSet(5),
        End,
        End,
        LocalGet(11),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(11),
        v(RESPONSE, "close", "()V", l)?,
        End,
        LocalGet(6),
        RefAsNonNull,
        LocalGet(9),
        LocalGet(5),
        cast(bytes),
        Call(l.import(Import::RestReply)),
        Return,
    ]);
    Ok(())
}
