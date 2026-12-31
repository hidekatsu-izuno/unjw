//! Interpolate a replacement template supplied by an application. Read only
//! the input, never the value or attribute strings appended to the output.
use super::*;
#[path = "dynamic_integer.rs"]
mod integer;
const INDEX: u32 = TMP + 1;
const LIMIT: u32 = TMP + 2;
const OP: u32 = TMP + 3;
const DIGIT: u32 = TMP + 4;
const RHS: u32 = TMP + 5;
const LHS: u32 = TMP + 6;

const INPUT: u32 = 1;
const ID: u32 = 4;
const OUT: u32 = EL_RIGHT;
const KEY: u32 = EL_RIGHT - 1;
const TRIMMED: u32 = EL_RIGHT - 2;
const POS: u32 = EL_RIGHT + 1;
const LEN: u32 = POS + 1;
const CH: u32 = POS + 2;
const EL: u32 = POS + 3;
const END: u32 = POS + 4;
const CTX: u32 = END + 1;
const TOKEN: u32 = END + 2;
const TMP: u32 = END + 3;
pub(super) const LOCALS: [ValType; 8] = [
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
type Attributes = BTreeMap<(String, String, Option<Attribute>, Option<Bound>), Vec<i32>>;

// Run before bundle substitution and evaluation. No property access or
// conversion of the validated value may occur for unbalanced input.
// POS and EL are still zero at entry and are reset for the substitution loop.
pub(super) fn check_template<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let index = virtual_call(Builtin::String, "indexOf", "(I)I", l)?;
    c.extend([
        W::LocalGet(INPUT),
        W::I32Const(b'{' as i32),
        W::Call(index),
        W::LocalGet(INPUT),
        W::I32Const(b'\\' as i32),
        W::Call(index),
        W::I32And,
        W::I32Const(0),
        W::I32LtS,
        W::If(EMPTY),
        W::LocalGet(INPUT),
        W::Return,
        W::End,
    ]);
    let char_at = virtual_call(Builtin::String, "charAt", "(I)C", l)?;
    c.extend([
        W::LocalGet(INPUT),
        W::Call(virtual_call(Builtin::String, "length", "()I", l)?),
        W::LocalSet(LEN),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(POS),
        W::LocalGet(LEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(INPUT),
        W::LocalGet(POS),
        W::Call(char_at),
        W::LocalSet(CH),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(CH),
        W::I32Const(b'\\' as i32),
        W::I32Eq,
        W::I32Add,
        W::LocalSet(POS),
        W::LocalGet(EL),
        W::LocalGet(CH),
        W::I32Const(b'{' as i32),
        W::I32Eq,
        W::I32Add,
        W::LocalGet(CH),
        W::I32Const(b'}' as i32),
        W::I32Eq,
        W::I32Sub,
        W::LocalTee(EL),
        W::I32Const(0),
        W::I32GeS,
        W::BrIf(0),
        W::End,
        W::End,
        W::LocalGet(EL),
        W::If(EMPTY),
        W::LocalGet(INPUT),
        W::Return,
        W::End,
        W::I32Const(0),
        W::LocalSet(POS),
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    attributes: Attributes,
    mode: Mode,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let expressions = mode != Mode::Violation;
    let (builder, init) = collections::constructor(class, Builtin::StringBuilder, "()V", l)?;
    let char_at = virtual_call(Builtin::String, "charAt", "(I)C", l)?;
    let slice = virtual_call(Builtin::String, "substring", "(II)Ljava/lang/String;", l)?;
    let append = virtual_call(
        Builtin::StringBuilder,
        "append",
        "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
        l,
    )?;
    let append_char = virtual_call(
        Builtin::StringBuilder,
        "append",
        "(C)Ljava/lang/StringBuilder;",
        l,
    )?;
    let next = [
        W::LocalGet(INPUT),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::Call(char_at),
    ];
    c.extend([
        W::LocalGet(INPUT),
        W::Call(virtual_call(Builtin::String, "length", "()I", l)?),
        W::LocalSet(LEN),
        W::StructNewDefault(builder),
        W::LocalTee(OUT),
        W::Call(init),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(POS),
        W::LocalGet(LEN),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(INPUT),
        W::LocalGet(POS),
        W::Call(char_at),
        W::LocalSet(CH),
        W::I32Const(0),
        W::LocalSet(EL),
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(LEN),
        W::I32LtU,
        W::If(EMPTY),
        W::LocalGet(CH),
        W::I32Const(b'\\' as i32),
        W::I32Eq,
        W::If(EMPTY),
    ]);
    c.extend(next.clone());
    c.push(W::LocalSet(END));
    for (i, escape) in b"\\${}".iter().enumerate() {
        c.extend([W::LocalGet(END), W::I32Const(*escape as i32), W::I32Eq]);
        if i > 0 {
            c.push(W::I32Or);
        }
    }
    c.extend([
        W::If(EMPTY),
        W::LocalGet(OUT),
        W::LocalGet(END),
        W::Call(append_char),
        W::Drop,
        W::LocalGet(POS),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(POS),
        W::Br(3),
        W::End,
        W::End,
    ]);
    if expressions {
        c.extend([
            W::LocalGet(CH),
            W::I32Const(b'$' as i32),
            W::I32Eq,
            W::If(EMPTY),
        ]);
        c.extend(next);
        c.extend([W::I32Const(b'{' as i32), W::I32Eq, W::LocalSet(EL), W::End]);
    }
    c.extend([
        W::End,
        W::LocalGet(CH),
        W::I32Const(b'{' as i32),
        W::I32Eq,
        W::LocalGet(EL),
        W::I32Or,
        W::If(EMPTY),
        W::LocalGet(INPUT),
        W::I32Const(b'}' as i32),
        W::LocalGet(POS),
        W::Call(virtual_call(Builtin::String, "indexOf", "(II)I", l)?),
        W::LocalTee(END),
        W::I32Const(0),
        W::I32LtS,
        W::If(EMPTY),
        // No closing brace remains. Avoid rescanning an unterminated suffix.
        W::LocalGet(OUT),
        W::LocalGet(INPUT),
        W::LocalGet(POS),
        W::LocalGet(LEN),
        W::Call(slice),
        W::Call(append),
        W::Drop,
        W::Br(3),
        W::End,
        W::LocalGet(INPUT),
        W::LocalGet(POS),
        W::LocalGet(EL),
        W::I32Add,
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(END),
        W::Call(slice),
    ]);
    if expressions {
        c.extend([
            W::LocalTee(KEY),
            W::Call(virtual_call(Builtin::String, "trim", STRING, l)?),
            W::LocalSet(TRIMMED),
        ]);
    } else {
        c.push(W::LocalSet(KEY));
    }
    c.extend([
        W::LocalGet(END),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(END),
        W::LocalGet(OUT),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for ((name, value, _, bound), ids) in &attributes {
        for (i, id) in ids.iter().copied().enumerate() {
            c.extend([W::LocalGet(ID), W::I32Const(id), W::I32Eq]);
            if i > 0 {
                c.push(W::I32Or);
            }
        }
        let key = concat::word(name, l);
        c.extend([
            W::If(EMPTY),
            // Attribute interpolation runs first, so ${min} retains '$'.
            W::LocalGet(KEY),
            W::Call(key),
            W::Call(l.string_equals()),
            W::If(EMPTY),
        ]);
        if !expressions {
            if let Some(bound) = bound {
                bound.text(l, c)?;
            } else {
                c.push(W::Call(concat::word(value, l)));
            }
            c.extend([W::Br(2), W::End, W::End]);
            continue;
        }
        c.extend([W::LocalGet(EL), W::If(BlockType::Result(PAYLOAD))]);
        if let Some(bound) = bound {
            c.push(W::Call(concat::word("$", l)));
            bound.text(l, c)?;
            c.push(W::Call(virtual_call(
                Builtin::String,
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;",
                l,
            )?));
            c.push(W::Else);
            bound.text(l, c)?;
        } else {
            c.extend([
                W::Call(concat::word(&format!("${value}"), l)),
                W::Else,
                W::Call(concat::word(value, l)),
            ]);
        }
        c.extend([
            W::End,
            W::Br(2),
            W::End,
            W::LocalGet(EL),
            W::LocalGet(TRIMMED),
            W::Call(key),
            W::Call(l.string_equals()),
            W::I32And,
            W::If(EMPTY),
        ]);
        if let Some(bound) = bound {
            bound.text(l, c)?;
        } else {
            c.push(W::Call(concat::word(value, l)));
        }
        c.extend([W::Br(2), W::End, W::End]);
    }
    if expressions {
        c.extend([
            W::LocalGet(EL),
            W::LocalGet(TRIMMED),
            W::Call(concat::word("validatedValue", l)),
            W::Call(l.string_equals()),
            W::I32And,
            W::If(EMPTY),
            W::LocalGet(CURRENT),
        ]);
        super::super::interpolation::coerce_text(CURRENT, l, c)?;
        c.extend([W::Br(1), W::End]);
    }
    if mode == Mode::Forwarded {
        integer::emit(class, l, c)?;
    }
    // Forwarded XML messages retain unrecognized expressions verbatim.
    // Only an explicitly delegated template uses the general EL context.
    if mode == Mode::Delegate {
        c.extend([
            W::LocalGet(INPUT),
            W::LocalGet(POS),
            W::LocalGet(END),
            W::Call(slice),
            W::LocalSet(TOKEN),
            W::LocalGet(EL),
            W::If(EMPTY),
        ]);
        expression(class, attributes, l, c)?;
        c.extend([W::End, W::LocalGet(TOKEN)]);
    } else {
        c.extend([
            W::LocalGet(INPUT),
            W::LocalGet(POS),
            W::LocalGet(END),
            W::Call(slice),
        ]);
    }
    c.extend([
        W::End,
        W::Call(append),
        W::Drop,
        W::LocalGet(END),
        W::LocalSet(POS),
        W::Else,
        W::LocalGet(OUT),
        W::LocalGet(CH),
        W::Call(append_char),
        W::Drop,
        W::LocalGet(POS),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(POS),
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(OUT),
        W::Call(virtual_call(Builtin::StringBuilder, "toString", STRING, l)?),
        W::Return,
    ]);
    Ok(())
}

// Build a private context lazily for the first nontrivial expression. In
// particular, a missing validatedValue is a binding to null, not an unknown name.
fn expression<R: Read + Seek>(
    class: u32,
    attributes: Attributes,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use crate::wasm::bytecode::servlet::{Class::*, message_context};
    use Builtin::Servlet as S;
    let put = virtual_call(
        J(C::Map),
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    c.extend([W::LocalGet(CTX), W::RefIsNull, W::If(EMPTY)]);
    message_context(class, CTX, TMP, 3, l, c)?;
    for ((name, value, kind, bound), ids) in attributes {
        for (i, id) in ids.into_iter().enumerate() {
            c.extend([W::LocalGet(ID), W::I32Const(id), W::I32Eq]);
            if i > 0 {
                c.push(W::I32Or);
            }
        }
        c.extend([
            W::If(EMPTY),
            W::LocalGet(TMP),
            W::Call(concat::word(&name, l)),
        ]);
        if let Some(bound) = bound {
            bound.boxed(l, c)?;
        } else if let Some(attribute) = kind {
            let (constant, ty) = attribute.constant();
            c.extend([
                constant,
                W::Call(static_call(
                    class,
                    Builtin::Wrapper(ty),
                    "valueOf",
                    &ty.factory_descriptor(),
                    l,
                )?),
            ]);
        } else {
            c.push(W::Call(concat::word(&value, l)));
        }
        c.extend([W::Call(put), W::Drop, W::End]);
    }
    c.extend([
        W::LocalGet(TMP),
        W::Call(concat::word("validatedValue", l)),
        W::LocalGet(CURRENT),
        W::Call(put),
        W::Drop,
        W::End,
    ]);
    // Failed terms retain the original spelling. Do not swallow application Errors.
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(TOKEN),
        W::I32Const(0),
        W::LocalGet(TOKEN),
        W::Call(virtual_call(Builtin::String, "length", "()I", l)?),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
        W::StructNew(l.builtin_instance(S(ElParser))),
        W::I32Const(1),
        W::Call(virtual_call(
            S(ElParser),
            "parseTemplate",
            "(Z)Lunjw/internal/ElNode;",
            l,
        )?),
        W::LocalGet(CTX),
        W::Call(static_call(
            class,
            S(ElEval),
            "evalMessage",
            "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalTee(TMP),
    ]);
    super::super::interpolation::coerce_text(TMP, l, c)?;
    c.push(W::Br(3));
    exceptions::close_catch(c);
    c.push(W::LocalTee(TMP));
    let runtime = l.classes.load_builtin(Builtin::RuntimeException);
    l.type_test(runtime, c);
    c.extend([
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(TMP),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}
