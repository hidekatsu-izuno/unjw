//! ELContext conversion. Keep the resolution flag scoped to this call so a
//! converter can itself invoke another resolver, even on exceptional exits.
use super::*;
use crate::wasm::bytecode::{boxing::Primitive, concat::word};

const STRING: Builtin = Builtin::String;
const RESOLVER: Builtin = Builtin::Servlet(ElResolver);
const ERROR: Builtin = Builtin::Servlet(ElException);

fn target<R: Read + Seek>(ty: Builtin, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    let id = l.classes.load_builtin(ty);
    c.extend([W::LocalGet(1), W::Call(l.class_mirror(id).1), W::RefEq]);
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let resolved = virtual_call(CONTEXT, "isPropertyResolved", "()Z", l)?;
    let set = virtual_call(CONTEXT, "setPropertyResolved", "(Z)V", l)?;
    // 3 saved flag, 4 resolver/throwable, 5 result, 6 handled.
    c.extend([
        W::LocalGet(0),
        W::Call(resolved),
        W::LocalSet(3),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(set),
        W::LocalGet(0),
        W::Call(virtual_call(
            CONTEXT,
            "getELResolver",
            "()Ljakarta/el/ELResolver;",
            l,
        )?),
        W::LocalTee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            RESOLVER,
            "convertToType",
            "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalSet(5),
        W::LocalGet(0),
        W::Call(resolved),
        W::LocalSet(6),
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalSet(4),
        W::LocalGet(0),
        W::LocalGet(3),
        W::Call(set),
        W::LocalGet(4),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(0),
        W::LocalGet(3),
        W::Call(set),
        W::LocalGet(6),
        W::If(BlockType::Empty),
        W::LocalGet(5),
        W::Return,
        W::End,
    ]);
    // A resolver that handles null still wins. Only the unresolved case
    // consults the application factory, after restoring propertyResolved.
    c.extend([
        W::Call(static_call(
            class,
            Builtin::Servlet(ElManager),
            "getExpressionFactory",
            "()Ljakarta/el/ExpressionFactory;",
            l,
        )?),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Servlet(ElFactory),
            "coerceToType",
            "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?),
    ]);

    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32])
}

fn convert<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<u32> {
    static_call(
        class,
        Builtin::Servlet(ElIndex),
        "coerce",
        "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
        l,
    )
}

// EL 1.25.2. JSP expressions can call this directly without linking
// conversion for arrays, numbers and arbitrary target classes.
pub(super) fn string_argument<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(word("", l)),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Enum))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Enum,
            "name",
            "()Ljava/lang/String;",
            l,
        )?),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Object,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?),
    ]);
    Ok(())
}

// Conversion after resolver delegation. Recursing through this helper
// never re-enters an application ELResolver for each array element.
pub(super) fn fallback<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Class,
            "isInstance",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    target(STRING, l, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::Servlet(ElIndex),
            "stringArgument",
            "(Ljava/lang/Object;)Ljava/lang/String;",
            l,
        )?),
        W::Return,
        W::End,
    ]);
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::Class, "isPrimitive", "()Z", l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::End,
    ]);
    // Parsing and Enum.valueOf all throw IllegalArgumentException or a
    // subclass. Emit a single handler shared by all conversion targets.
    exceptions::open_catch(c);
    for p in Primitive::VALUES {
        target(Builtin::Wrapper(p), l, c);
        c.extend([
            W::LocalGet(1),
            W::Call(l.primitive_mirror(p).1),
            W::RefEq,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        primitive(p, class, l, c)?;
        c.push(W::End);
    }
    use crate::wasm::bytecode::crypto::Class::{BigDecimal, BigInteger};
    for (ty, name, desc) in [
        (
            BigInteger,
            "toBigInteger",
            "(Ljava/lang/Object;)Ljava/math/BigInteger;",
        ),
        (
            BigDecimal,
            "toBigDecimal",
            "(Ljava/lang/Object;)Ljava/math/BigDecimal;",
        ),
    ] {
        target(Builtin::Crypto(ty), l, c);
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(static_call(class, Builtin::Servlet(ElEval), name, desc, l)?),
            W::Return,
            W::End,
        ]);
    }
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::Class, "isEnum", "()Z", l)?),
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(STRING))),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(STRING, "isEmpty", "()Z", l)?),
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::Enum,
            "valueOf",
            "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
            l,
        )?),
        W::Return,
        W::End,
    ]);
    array(class, l, c)?;
    c.extend(exceptions::throw_new(l.exception(ERROR)));
    finish_conversion(3, l, c);
    // 2 length, 3 component type or failure, 4 destination, 5 index
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32])
}

fn array<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let array = Builtin::ReflectArray;
    let is_array = virtual_call(Builtin::Class, "isArray", "()Z", l)?;
    c.extend([
        W::LocalGet(1),
        W::Call(is_array),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::Call(is_array),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Class,
            "getComponentType",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::LocalTee(3),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            array,
            "getLength",
            "(Ljava/lang/Object;)I",
            l,
        )?),
        W::LocalTee(2),
        W::Call(static_call(
            class,
            array,
            "newInstance",
            "(Ljava/lang/Class;I)Ljava/lang/Object;",
            l,
        )?),
        W::LocalSet(4),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(5),
        W::LocalGet(2),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(4),
        W::LocalGet(5),
        W::LocalGet(0),
        W::LocalGet(5),
        W::Call(static_call(
            class,
            array,
            "get",
            "(Ljava/lang/Object;I)Ljava/lang/Object;",
            l,
        )?),
        W::LocalGet(3),
        W::Call(convert(class, l)?),
        W::Call(static_call(
            class,
            array,
            "set",
            "(Ljava/lang/Object;ILjava/lang/Object;)V",
            l,
        )?),
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(5),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(4),
        W::Return,
        W::End,
        W::End,
    ]);
    Ok(())
}

fn primitive<R: Read + Seek>(
    p: Primitive,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use Primitive::*;
    let boxed = Builtin::Wrapper(p);
    let factory = static_call(class, boxed, "valueOf", &p.factory_descriptor(), l)?;
    let is_string = HeapType::Concrete(l.classes.load_builtin(STRING));
    // An empty string and a null primitive source both mean the default value.
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(0),
        W::RefTestNonNull(is_string),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(0),
        W::Call(virtual_call(STRING, "isEmpty", "()Z", l)?),
        W::Else,
        W::I32Const(0),
        W::End,
        W::End,
        W::If(BlockType::Empty),
        W::I32Const(0),
    ]);
    Int.convert(p, c);
    c.extend([
        W::Call(factory),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(boxed))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(is_string),
        W::If(BlockType::Empty),
    ]);
    if p == Char {
        c.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(virtual_call(STRING, "charAt", "(I)C", l)?),
            W::Call(factory),
            W::Return,
        ]);
    } else {
        let descriptor = format!("(Ljava/lang/String;)L{};", p.wrapper());
        c.extend([
            W::LocalGet(0),
            W::Call(static_call(class, boxed, "valueOf", &descriptor, l)?),
            W::Return,
        ]);
    }
    c.push(W::End);
    if p != Boolean {
        let from = if p == Char { Int } else { p };
        c.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Number))),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(
                Builtin::Number,
                &format!("{}Value", from.name()),
                &format!("(){}", from.descriptor()),
                l,
            )?),
        ]);
        from.convert(p, c);
        c.extend([W::Call(factory), W::Return, W::End]);
        if p.number() {
            let character = Builtin::Wrapper(Char);
            c.extend([
                W::LocalGet(0),
                W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(character))),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(virtual_call(character, "charValue", "()C", l)?),
                W::I32Extend16S,
            ]);
            Int.convert(p, c);
            c.extend([W::Call(factory), W::Return, W::End]);
        }
    }
    c.extend(exceptions::throw_new(l.exception(ERROR)));
    Ok(())
}

fn finish_conversion<R: Read + Seek>(error: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(error),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::IllegalArgumentException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(error),
        W::RefNull(NULL_REF),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
}

// Arithmetic knows the destination type. Avoid making enum conversion and
// reflective array construction reachable through a numeric expression.
pub(super) fn large_argument<R: Read + Seek>(
    class: u32,
    ty: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::crypto::Class::{BigDecimal, BigInteger};
    let decimal = Builtin::Crypto(BigDecimal);
    let integer = Builtin::Crypto(BigInteger);
    let (id, parse) = collections::constructor(class, ty, "(Ljava/lang/String;)V", l)?;
    let desc = if ty == integer {
        "(J)Ljava/math/BigInteger;"
    } else {
        "(J)Ljava/math/BigDecimal;"
    };
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I64Const(0),
        W::Call(static_call(class, ty, "valueOf", desc, l)?),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(id)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(STRING))),
        W::If(BlockType::Empty),
        W::StructNewDefault(id),
        W::LocalTee(1),
        W::LocalGet(0),
        W::Call(virtual_call(STRING, "isEmpty", "()Z", l)?),
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("0", l)),
        W::Else,
        W::LocalGet(0),
        W::End,
        W::Call(parse),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    let character = Builtin::Wrapper(Primitive::Char);
    c.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(character))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(character, "charValue", "()C", l)?),
        W::I32Extend16S,
        W::Call(static_call(
            class,
            Builtin::Wrapper(Primitive::Short),
            "valueOf",
            "(S)Ljava/lang/Short;",
            l,
        )?),
        W::LocalSet(0),
        W::End,
    ]);
    if ty == integer {
        c.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(decimal))),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(
                decimal,
                "toBigInteger",
                "()Ljava/math/BigInteger;",
                l,
            )?),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Number))),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(Builtin::Number, "longValue", "()J", l)?),
            W::Call(static_call(
                class,
                integer,
                "valueOf",
                "(J)Ljava/math/BigInteger;",
                l,
            )?),
            W::Return,
            W::End,
        ]);
    } else {
        let (_, exact) = collections::constructor(class, decimal, "(Ljava/math/BigInteger;)V", l)?;
        let (_, double) = collections::constructor(class, decimal, "(D)V", l)?;
        c.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Number))),
            W::If(BlockType::Empty),
            W::StructNewDefault(id),
            W::LocalSet(1),
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(integer))),
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::LocalGet(0),
            W::Call(exact),
            W::Else,
            W::LocalGet(1),
            W::LocalGet(0),
            W::Call(virtual_call(Builtin::Number, "doubleValue", "()D", l)?),
            W::Call(double),
            W::End,
            W::LocalGet(1),
            W::Return,
            W::End,
        ]);
    }
    c.extend(exceptions::throw_new(l.exception(ERROR)));
    finish_conversion(1, l, c);
    Ok(vec![PAYLOAD])
}

// Typed JSP calls can convert directly to the primitive expected by the
// descriptor, without a target Class mirror or an intermediate wrapper.
pub(super) fn numeric_argument<R: Read + Seek>(
    target: Primitive,
    substring: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Primitive::*;
    let character = Builtin::Wrapper(Char);
    let from = if target == Char { Int } else { target };
    let zero = match target {
        Float => W::F32Const(0.0f32.into()),
        Double => W::F64Const(0.0f64.into()),
        Long => W::I64Const(0),
        _ => W::I32Const(0),
    };
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        zero.clone(),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Number))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Number,
            &format!("{}Value", from.name()),
            &format!("(){}", from.descriptor()),
            l,
        )?),
    ]);
    from.convert(target, c);
    c.extend([
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(character))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(character, "charValue", "()C", l)?),
    ]);
    if target != Char {
        c.push(W::I32Extend16S);
        Int.convert(target, c);
    }
    c.extend([
        W::Return,
        W::End,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(STRING))),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(STRING, "isEmpty", "()Z", l)?),
        W::If(BlockType::Empty),
        zero,
        W::Return,
        W::End,
    ]);
    if target == Char {
        c.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(virtual_call(STRING, "charAt", "(I)C", l)?),
            W::Return,
        ]);
    } else {
        // The function's invocation message occupies slot 1 when present.
        let thrown = if substring { 2 } else { 1 };
        exceptions::open_catch(c);
        let parser = match target {
            Byte => "parseByte",
            Short => "parseShort",
            Int => "parseInt",
            Long => "parseLong",
            Float => "parseFloat",
            Double => "parseDouble",
            _ => unreachable!(),
        };
        c.extend([
            W::LocalGet(0),
            W::Call(static_call(
                class,
                Builtin::Wrapper(target),
                parser,
                &format!("(Ljava/lang/String;){}", target.descriptor()),
                l,
            )?),
            W::Return,
        ]);
        exceptions::close_catch(c);
        c.extend([
            W::LocalTee(thrown),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::NumberFormatException),
            )),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(thrown),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    c.push(W::End);
    if substring {
        function_error(Some(target.name()), 1, l, c)?;
        c.push(W::Throw(exceptions::TAG));
    } else {
        let message = conversion_message(target.name(), l)?;
        exceptions::throw_new_with_detail(l.exception(ERROR), message, c);
    }
    Ok(vec![PAYLOAD])
}

// The value being converted is the first argument in both callers.
fn conversion_message<R: Read + Seek>(target: &str, l: &mut Linker<R>) -> Result<[W<'static>; 12]> {
    let concat = virtual_call(
        STRING,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    let text = l.object_to_string()?;
    Ok([
        W::Call(word("Cannot convert [", l)),
        W::LocalGet(0),
        W::Call(text),
        W::Call(concat),
        W::Call(word("] of type [", l)),
        W::Call(concat),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::Call(text),
        W::Call(concat),
        W::Call(word(&format!("] to [{}]", target), l)),
        W::Call(concat),
    ])
}

pub(in crate::wasm::bytecode::servlet) fn function_error<R: Read + Seek>(
    target: Option<&str>,
    message: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let error = l.exception(ERROR);
    let (cause, detail) = if let Some(target) = target {
        c.extend(conversion_message(target, l)?);
        c.push(W::LocalSet(0));
        (error, W::LocalGet(0))
    } else {
        (
            l.exception(Builtin::Servlet(JspTagException)),
            W::Call(word(
                r#"Don't know how to iterate over supplied "items" in &lt;forEach&gt;"#,
                l,
            )),
        )
    };
    c.extend(exceptions::new_throwable(
        cause,
        W::RefNull(NULL_REF),
        detail,
        false,
    ));
    c.push(W::LocalSet(0));
    c.extend(exceptions::new_throwable(
        error,
        W::LocalGet(0),
        W::LocalGet(message),
        true,
    ));
    Ok(())
}
