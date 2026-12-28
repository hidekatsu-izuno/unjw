//! Serial JDBC arrays, object references and structured attributes.
use super::*;

pub(super) fn common<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let o = m.owner;
    let array = match o {
        SerialBlob => Some("[B"),
        SerialClob => Some("[C"),
        SerialArray | SerialStruct => Some(OBJECTS),
        _ => None,
    };
    let named = matches!(o, SerialArray | SerialStruct | SerialRef);
    let lob = matches!(o, SerialBlob | SerialClob);
    let mut locals = vec![];
    match m.name {
        "clone" => {
            if let Some(desc) = array {
                field(class, 0, 0, c);
                c.push(W::LocalSet(1));
                crypto::clone_array(l.classes.load(desc)?, 1, 2, 3, true, c);
                c.push(W::LocalGet(2));
                locals = vec![PAYLOAD, PAYLOAD, INT];
            } else {
                field(class, 0, 0, c)
            }
            if named {
                field(class, 1, 0, c)
            }
            if lob || o == SerialRef {
                c.push(NIL)
            }
            if lob || o == SerialArray {
                field(class, 2, 0, c);
                field(class, 3, 0, c)
            }
            c.push(W::StructNew(l.builtin_instance(Builtin::RowSerial(o))))
        }
        "equals" => {
            c.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(class)),
                W::If(BlockType::Result(INT)),
            ]);
            let equals = static_call(
                class,
                Builtin::Objects,
                "equals",
                "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                l,
            )?;
            field(class, 0, 0, c);
            field(class, 0, 1, c);
            let cmp = if let Some(a) = array {
                static_call(class, ARRAYS, "equals", &format!("({a}{a})Z"), l)?
            } else {
                equals
            };
            c.push(W::Call(cmp));
            if named {
                field(class, 1, 0, c);
                field(class, 1, 1, c);
                c.extend([W::Call(equals), W::I32And]);
            }
            if lob || o == SerialArray {
                field(class, 2, 0, c);
                field(class, 2, 1, c);
                c.extend([W::I32Eq, W::I32And]);
            }
            c.extend([W::Else, W::I32Const(0), W::End])
        }
        "hashCode" => {
            field(class, 0, 0, c);
            if let Some(a) = array {
                c.push(W::Call(static_call(
                    class,
                    ARRAYS,
                    "hashCode",
                    &format!("({a})I"),
                    l,
                )?))
            } else {
                c.push(call(Builtin::Object, "hashCode", "()I", l)?)
            }
            c.extend([W::I32Const(31), W::I32Add]);
            let fields: &[u32] = match o {
                SerialArray => &[3, 2],
                SerialBlob | SerialClob => &[2, 3],
                _ => &[],
            };
            for &i in fields {
                c.extend([W::I32Const(31), W::I32Mul]);
                field(class, i, 0, c);
                c.push(W::I32Add)
            }
            if o == SerialStruct {
                c.extend([W::I32Const(31), W::I32Mul])
            }
            if named {
                c.extend([W::I32Const(31), W::I32Mul]);
                field(class, 1, 0, c);
                c.extend([call(Builtin::Object, "hashCode", "()I", l)?, W::I32Add])
            }
        }
        _ => unreachable!(),
    }
    Ok(locals)
}

pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method { owner, name, desc } = m;
    let mut locals = vec![];
    match (owner, name) {
        (SerialJavaObject, "<init>") => {
            nonnull(1, l, c);
            let fields = l.classes.load("[Ljava/lang/reflect/Field;")?;
            c.extend([
                W::LocalGet(1),
                call(Builtin::Object, "getClass", "()Ljava/lang/Class;", l)?,
                call(
                    Builtin::Class,
                    "getFields",
                    "()[Ljava/lang/reflect/Field;",
                    l,
                )?,
                W::LocalSet(2),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(3),
                W::LocalGet(2),
                cast(fields),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(2),
                cast(fields),
                W::LocalGet(3),
                W::ArrayGet(fields),
                call(jdbc("java/lang/reflect/Field"), "getModifiers", "()I", l)?,
                W::I32Const(8),
                W::I32And,
            ]);
            fail(ERROR, l, c);
            c.extend([
                W::LocalGet(3),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(3),
                W::Br(0),
                W::End,
                W::End,
            ]);
            set(class, 0, 1, c);
            locals = vec![PAYLOAD, INT]
        }
        (SerialJavaObject, "getFields") => {
            field(class, 0, 0, c);
            c.extend([
                call(Builtin::Object, "getClass", "()Ljava/lang/Class;", l)?,
                call(
                    Builtin::Class,
                    "getFields",
                    "()[Ljava/lang/reflect/Field;",
                    l,
                )?,
            ])
        }
        (SerialJavaObject, "getObject") => field(class, 0, 0, c),
        (SerialDatalink, "<init>") => {
            require(1, ERROR, l, c);
            set(class, 0, 1, c)
        }
        (SerialDatalink, "getDatalink") => {
            let url = jdbc("java/net/URL");
            let (ty, ctor) = init(url, "(Ljava/lang/String;)V", l)?;
            c.extend([W::StructNewDefault(ty), W::LocalTee(1)]);
            field(class, 0, 0, c);
            c.extend([
                call(url, "toString", "()Ljava/lang/String;", l)?,
                W::Call(ctor),
                W::LocalGet(1),
            ]);
            locals = vec![PAYLOAD]
        }
        (SerialRef, "<init>") => {
            require(1, SQL, l, c);
            set(class, 0, 1, c);
            set(class, 2, 1, c);
            c.extend([
                W::LocalGet(1),
                call(
                    owner.contract().unwrap(),
                    "getBaseTypeName",
                    "()Ljava/lang/String;",
                    l,
                )?,
                W::LocalSet(2),
            ]);
            require(2, SQL, l, c);
            set(class, 1, 2, c);
            locals = vec![PAYLOAD]
        }
        (SerialRef, "getBaseTypeName") | (SerialStruct, "getSQLTypeName") => field(class, 1, 0, c),
        (SerialRef, "setObject") => {
            field(class, 2, 0, c);
            c.extend([
                W::LocalGet(1),
                call(owner.contract().unwrap(), name, desc, l)?,
            ]);
            set(class, 0, 1, c)
        }
        (SerialRef, "getObject") => {
            // The map associates SQL type names with Java classes. Only
            // the backing Ref can apply it while resolving the SQL value.
            let mapped = desc.contains("Map;");
            if mapped {
                nonnull(1, l, c);
            }
            field(class, 2, 0, c);
            c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            field(class, 2, 0, c);
            if mapped {
                c.push(W::LocalGet(1));
            }
            c.extend([
                call(owner.contract().unwrap(), name, desc, l)?,
                W::Return,
                W::End,
            ]);
            // A detached copy retains only its stored value.
            field(class, 0, 0, c);
            c.push(W::RefIsNull);
            fail(ERROR, l, c);
            field(class, 0, 0, c);
        }
        (SerialStruct, "<init>") => {
            nonnull(1, l, c);
            let sql_data = desc.starts_with("(Ljava/sql/SQLData;");
            let obj = jdbc(if sql_data {
                "java/sql/SQLData"
            } else {
                "java/sql/Struct"
            });
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                call(obj, "getSQLTypeName", "()Ljava/lang/String;", l)?,
                store(class, 1),
            ]);
            if sql_data {
                let (v, initv) = init(VECTOR, "()V", l)?;
                let (out, inito) = init(
                    Builtin::RowSerial(SQLOutputImpl),
                    "(Ljava/util/Vector;Ljava/util/Map;)V",
                    l,
                )?;
                c.extend([
                    W::StructNewDefault(v),
                    W::LocalTee(3),
                    W::Call(initv),
                    W::StructNewDefault(out),
                    W::LocalTee(4),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::Call(inito),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    call(obj, "writeSQL", "(Ljava/sql/SQLOutput;)V", l)?,
                    W::LocalGet(3),
                    call(VECTOR, "toArray", "()[Ljava/lang/Object;", l)?,
                    W::LocalSet(3),
                ]);
                locals = vec![PAYLOAD; 2]
            } else {
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    call(
                        obj,
                        "getAttributes",
                        "(Ljava/util/Map;)[Ljava/lang/Object;",
                        l,
                    )?,
                    W::LocalSet(3),
                ]);
                let a = l.classes.load(OBJECTS)?;
                crypto::clone_array(a, 3, 6, 4, false, c);
                c.extend([W::LocalGet(6), W::LocalSet(3)]);
                detach(class, true, true, 3, l, c)?;
                locals = vec![PAYLOAD, INT, INT, PAYLOAD, PAYLOAD]
            }
            set(class, 0, 3, c)
        }
        (SerialStruct, "getAttributes") => {
            let b = if desc.contains("Map;") { 2 } else { 1 };
            field(class, 0, 0, c);
            c.push(W::LocalSet(b));
            crypto::clone_array(l.classes.load(OBJECTS)?, b, b + 1, b + 2, true, c);
            c.push(W::LocalGet(b + 1));
            locals = vec![PAYLOAD, PAYLOAD, INT]
        }
        (SerialArray, _) => return array(m, class, l, c),
        _ => unreachable!("rowset value {name}"),
    }
    Ok(locals)
}

fn array<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let a = l.classes.load(OBJECTS)?;
    let obj = SerialArray.contract().unwrap();
    let mapped = m.desc.contains("Map;");
    match m.name {
        "<init>" => {
            let b = if mapped { 3 } else { 2 };
            require(1, SQL, l, c);
            if mapped {
                require(2, SQL, l, c)
            }
            c.extend([
                W::LocalGet(1),
                call(obj, "getArray", "()Ljava/lang/Object;", l)?,
                W::LocalSet(b),
            ]);
            require(b, SQL, l, c);
            if mapped {
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    call(obj, "getArray", "(Ljava/util/Map;)Ljava/lang/Object;", l)?,
                    W::LocalSet(b),
                ]);
                require(b, SQL, l, c)
            }
            c.push(W::LocalGet(b));
            l.checked_cast(a, b, c);
            c.push(W::Drop);
            crypto::clone_array(a, b, b + 1, b + 2, false, c);
            set(class, 0, b + 1, c);
            set(class, 3, b + 2, c);
            for (i, n, d) in [
                (1, "getBaseTypeName", "()Ljava/lang/String;"),
                (2, "getBaseType", "()I"),
            ] {
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    call(obj, n, d, l)?,
                    store(class, i),
                ]);
            }
            detach(class, false, mapped, b + 1, l, c)?;
            return Ok(vec![PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, PAYLOAD]);
        }
        "free" => {
            for i in [0, 1] {
                c.extend([W::LocalGet(0), cast(class), NIL, store(class, i)])
            }
        }
        "getResultSet" => {
            c.extend([
                W::StructNewDefault(l.exception(ERROR)),
                W::StructNewDefault(l.exception(Builtin::UnsupportedOperationException)),
                call(
                    Builtin::Throwable,
                    "initCause",
                    "(Ljava/lang/Throwable;)Ljava/lang/Throwable;",
                    l,
                )?,
                W::Throw(super::super::exceptions::TAG),
            ]);
        }
        name => {
            field(class, 0, 0, c);
            c.push(W::RefIsNull);
            fail(ERROR, l, c);
            if name == "getArray" {
                let slice = m.desc.starts_with("(J");
                let b = if slice { 3 } else { 1 } + u32::from(mapped);
                field(class, 0, 0, c);
                c.push(W::LocalSet(b));
                if slice {
                    c.extend([W::LocalGet(2), W::I32Const(0), W::I32LtS]);
                    fail(Builtin::NegativeArraySizeException, l, c);
                    c.extend([
                        W::LocalGet(1),
                        W::I32WrapI64,
                        W::LocalGet(b),
                        cast(a),
                        W::ArrayLen,
                        W::I32GtU,
                        W::LocalGet(2),
                        W::LocalGet(b),
                        cast(a),
                        W::ArrayLen,
                        W::LocalGet(1),
                        W::I32WrapI64,
                        W::I32Sub,
                        W::I32GtU,
                        W::I32Or,
                    ]);
                    fail(Builtin::ArrayIndexOutOfBoundsException, l, c);
                    c.extend([
                        W::LocalGet(2),
                        W::ArrayNewDefault(a),
                        W::LocalTee(b + 1),
                        cast(a),
                        W::I32Const(0),
                        W::LocalGet(b),
                        cast(a),
                        W::LocalGet(1),
                        W::I32WrapI64,
                        W::LocalGet(2),
                        copy(a),
                    ]);
                } else {
                    crypto::clone_array(a, b, b + 1, b + 2, false, c)
                }
                c.push(W::LocalGet(b + 1));
                return Ok(vec![PAYLOAD, PAYLOAD, INT]);
            }
            field(class, if name == "getBaseType" { 2 } else { 1 }, 0, c)
        }
    }
    Ok(vec![])
}

// SQL arrays have a declared base type. Struct attributes are heterogeneous,
// so dispatch on each attribute's JDBC interface, preserving SQL NULLs.
fn detach<R: Read + Seek>(
    class: u32,
    is_struct: bool,
    mapped: bool,
    values: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let a = l.classes.load(OBJECTS)?;
    let index = values + 2;
    let value = index + 1;
    let copy = value + 1;
    c.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(values),
        cast(a),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(values),
        cast(a),
        W::LocalGet(index),
        W::ArrayGet(a),
        W::LocalSet(value),
        W::Block(BlockType::Empty),
    ]);
    for (sql_type, kind, name, needs_map) in [
        (2002, SerialStruct, "java/sql/Struct", true),
        (0, SerialStruct, "java/sql/SQLData", true),
        (2004, SerialBlob, "java/sql/Blob", false),
        (2005, SerialClob, "java/sql/Clob", false),
        (2006, SerialRef, "java/sql/Ref", false),
        (2003, SerialArray, "java/sql/Array", true),
        (70, SerialDatalink, "java/net/URL", false),
        (2000, SerialJavaObject, "java/lang/Object", false),
    ] {
        if (is_struct && matches!(kind, SerialDatalink | SerialJavaObject))
            || (!is_struct && (sql_type == 0 || kind == SerialRef || (needs_map && !mapped)))
        {
            continue;
        }
        let ty = l.classes.load_builtin(jdbc(name));
        if is_struct {
            c.push(W::LocalGet(value));
            l.type_test(ty, c)
        } else {
            field(class, 2, 0, c);
            c.extend([W::I32Const(sql_type), W::I32Eq])
        }
        let desc = format!(
            "(L{name};{})V",
            if needs_map { "Ljava/util/Map;" } else { "" }
        );
        let (wrapper, ctor) = init(Builtin::RowSerial(kind), &desc, l)?;
        c.extend([
            W::If(BlockType::Empty),
            W::StructNewDefault(wrapper),
            W::LocalTee(copy),
            W::LocalGet(value),
        ]);
        if !is_struct {
            l.checked_cast(ty, value, c)
        }
        if needs_map {
            c.push(W::LocalGet(2))
        }
        c.extend([
            W::Call(ctor),
            W::LocalGet(values),
            cast(a),
            W::LocalGet(index),
            W::LocalGet(copy),
            W::ArraySet(a),
            W::Br(1),
            W::End,
        ]);
    }
    c.extend([
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}
