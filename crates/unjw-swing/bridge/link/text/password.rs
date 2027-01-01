//! JPasswordField clipboard policy and pre-replacement clearing of Content.
use super::*;
use unjw_swing::api::{component::COMPONENT, laf};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let mut locals = vec![];
    let k = m.name.as_str();
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), $n == DOC)?.0)
        };
    }
    let parent = Call(
        l.special_call(class, &method(INPUT, k, &m.descriptor), false)?
            .0,
    );
    match k {
        "copy" | "cut" => {
            c.extend([
                LocalGet(0),
                literal(l, "JPasswordField.cutCopyAllowed"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                parent,
                Else,
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                    false,
                )?),
                LocalGet(0),
                call!(laf::LAF, "provideErrorFeedback", "(Ljava/awt/Component;)V"),
                End,
            ]);
        }
        "getText" => {
            c.push(LocalGet(0));
            if m.descriptor == READ {
                c.extend([LocalGet(1), LocalGet(2)]);
            }
            c.push(parent);
        }
        "updateUI" => {
            field(
                class,
                read_slot(l, class, m, PASSWORD, "echoSet", "Z")?,
                0,
                &mut c,
            );
            let synth = l.classes.load(laf::SYNTH)?;
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                I32Const(42),
                I32Const(0x2022),
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                    false,
                )?),
                RefTestNonNull(HeapType::Concrete(synth)),
                Select,
                store(class, slot(l, class, m, PASSWORD, "echo", "C")?),
                End,
                LocalGet(0),
                parent,
            ]);
        }
        "setText" => {
            let segment = l.allocate(class, SEGMENT)?;
            let init = l
                .construct(class, &method(SEGMENT, "<init>", "()V"), segment, segment)?
                .context("password clearing segment")?;
            let id = l.classes.load(BASE_DOC)?;
            let chars = l.classes.load("[C")?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32]);
            c.extend([
                Block(EMPTY),
                LocalGet(0),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(id)),
                If(EMPTY),
                LocalGet(2),
                call!(
                    BASE_DOC,
                    "getDocumentFilter",
                    unjw_swing::api::text::filter::GET_FILTER
                ),
                RefIsNull,
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(2),
                call!(DOC, "getLength", "()I"),
                LocalTee(4),
                I32Eqz,
                BrIf(0),
                l.new_object(segment),
                LocalTee(3),
                Call(init),
                LocalGet(3),
                I32Const(1),
                call!(SEGMENT, "setPartialReturn", "(Z)V"),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    EMPTY,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(5),
                LocalGet(4),
                LocalGet(3),
                call!(DOC, "getText", unjw_swing::api::text::content::READ_CHARS),
            ]);
            field(
                segment,
                read_slot(l, class, m, SEGMENT, "count", "I")?,
                3,
                &mut c,
            );
            c.extend([LocalTee(6), I32Const(0), I32LeS, BrIf(3)]);
            field(
                segment,
                read_slot(l, class, m, SEGMENT, "array", "[C")?,
                3,
                &mut c,
            );
            c.push(cast(chars));
            field(
                segment,
                read_slot(l, class, m, SEGMENT, "offset", "I")?,
                3,
                &mut c,
            );
            c.extend([
                I32Const(0),
                LocalGet(6),
                ArrayFill(chars),
                LocalGet(5),
                LocalGet(6),
                I32Add,
                LocalSet(5),
                LocalGet(4),
                LocalGet(6),
                I32Sub,
                LocalTee(4),
                I32Const(0),
                I32GtS,
                BrIf(0),
                End,
                Br(2),
                End,
                Unreachable,
                End,
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BAD)?)),
                BrIf(0),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                LocalGet(0),
                LocalGet(1),
                parent,
            ]);
        }
        _ => bail!("unknown password field method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
