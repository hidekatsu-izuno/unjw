//! Keep the derived-color cache scoped to a single look-and-feel object.
use super::*;
use nb::derived as dc;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    ops!(l, class, m, n, c);
    match k {
        "getDerivedColor" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("derivedColors", s::MAP);
            c.extend([RefIsNull, If(EMPTY)]);
            make!(HASH, 7);
            c.push(Drop);
            put!("derivedColors", s::MAP, LocalGet(7));
            c.extend([End, LocalGet(6), If(EMPTY)]);
            for ty in [dc::RESOURCE, dc::COLOR] {
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", dc::INIT), id, id)?
                    .context("Nimbus derived color")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(7),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    Call(init),
                    if ty == dc::RESOURCE { Else } else { End },
                ]);
            }
            get!("derivedColors", s::MAP);
            c.extend([
                LocalGet(7),
                call!(HASH, "get", READ),
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(8),
                Return,
                End,
                LocalGet(7),
                call!(dc::COLOR, "rederiveColor", "()V"),
            ]);
            get!("derivedColors", s::MAP);
            c.extend([
                LocalGet(7),
                LocalGet(7),
                call!(
                    HASH,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                LocalGet(7),
            ]);
        }
        "<init>" if n == dc::RESOURCE => {
            let id = l.classes.load(dc::COLOR)?;
            let init = l
                .construct(class, &method(dc::COLOR, k, dc::INIT), id, class)?
                .context("derived UI resource")?;
            c.extend((0..=5).map(LocalGet));
            c.push(Call(init));
        }
        "<init>" => {
            let id = l.classes.load(COLOR)?;
            let init = l
                .construct(class, &method(COLOR, k, "(I)V"), id, class)?
                .context("derived color base")?;
            c.extend([LocalGet(0), I32Const(0), Call(init)]);
            for (i, (key, sig, _)) in dc::CHANNELS.into_iter().enumerate() {
                put!(key, sig, LocalGet(1 + i as u32));
            }
        }
        "getRGB" => get!("argbValue", "I"),
        "rederiveColor" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), cast(class)]);
            get!("uiDefaultParentName", s::STR);
            c.extend([
                static_call!(
                    laf::MANAGER,
                    "getColor",
                    "(Ljava/lang/Object;)Ljava/awt/Color;"
                ),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(1),
                call!(COLOR, "getRGB", "()I"),
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
            ]);
            for (key, sig, _) in dc::CHANNELS.into_iter().skip(1) {
                get!(key, sig);
            }
            c.extend([
                Call(l.import(Import::SwingNimbusDerive)),
                store(class, slot(l, class, m, n, "argbValue", "I")?),
            ]);
        }
        "equals" => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(class)),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            if n == dc::RESOURCE {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(dc::COLOR, k, &m.descriptor), false)?
                            .0,
                    ),
                ]);
            } else {
                for (key, sig, _) in dc::CHANNELS {
                    get!(key, sig);
                    field(class, read_slot(l, class, m, n, key, sig)?, 1, &mut c);
                    match sig {
                        "I" => c.push(I32Ne),
                        "F" => c.push(static_call!("java/lang/Float", "compare", "(FF)I")),
                        _ => c.extend([call!(STRING, "equals", "(Ljava/lang/Object;)Z"), I32Eqz]),
                    }
                    c.extend([If(EMPTY), I32Const(0), Return, End]);
                }
                c.push(I32Const(1));
            }
        }
        "hashCode" if n == dc::RESOURCE => c.extend([
            LocalGet(0),
            Call(
                l.special_call(class, &method(dc::COLOR, k, &m.descriptor), false)?
                    .0,
            ),
            I32Const(7),
            I32Add,
        ]),
        "hashCode" => {
            get!("uiDefaultParentName", s::STR);
            c.push(call!(STRING, "hashCode", "()I"));
            for key in ["hOffset", "sOffset", "bOffset"] {
                c.extend([I32Const(31), I32Mul, F32ConvertI32S]);
                get!(key, "F");
                c.extend([
                    F32Add,
                    F32Const(0f32.into()),
                    F32Ne,
                    If(BlockType::Result(I)),
                ]);
                get!(key, "F");
                c.extend([
                    static_call!("java/lang/Float", "floatToIntBits", "(F)I"),
                    Else,
                    I32Const(0),
                    End,
                ]);
            }
            c.extend([I32Const(31), I32Mul]);
            get!("aOffset", "I");
            c.push(I32Add);
        }
        _ => {
            let (key, sig, _) = dc::CHANNELS
                .into_iter()
                .find(|&(_, _, getter)| getter == k)
                .context("Nimbus color getter")?;
            get!(key, sig);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
