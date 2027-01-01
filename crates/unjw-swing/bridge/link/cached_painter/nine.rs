//! Pass a full region mask and paint mode to the same nine-slice engine used by Synth.
use super::*;
const INS: &str = "java/awt/Insets";
const DRAW_RECT: &str = "(Ljava/awt/Image;IIIIIIIILjava/awt/image/ImageObserver;)Z";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    ops!(l, class, m, n, c);
    let args = l.classes.load(cp::ARGS)?;
    if k != "validImage" {
        nonnull(0, l, &mut c);
    }
    match k {
        "validImage" => {
            c.extend([
                LocalGet(0),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                RefNull(NULL_REF),
                call!(IMAGE, "getWidth", DIM),
                I32Const(0),
                I32LeS,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                RefNull(NULL_REF),
                call!(IMAGE, "getHeight", DIM),
                I32Const(0),
                I32GtS,
            ]);
        }
        "<init>" => {
            let ty = l.classes.load(cp::PAINTER)?;
            let init = l
                .construct(class, &method(cp::PAINTER, k, "(I)V"), ty, class)?
                .context("cached painter superclass")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
        }
        "paint" => {
            c.extend([LocalGet(7), RefIsNull, If(EMPTY), Return, End]);
            c.extend((0..=11).map(LocalGet));
            c.extend([
                static_call!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                ArrayNewFixed {
                    array_type_index: args,
                    array_size: 5,
                },
                Call(
                    l.special_call(class, &method(cp::PAINTER, "paint", cp::PAINT), false)?
                        .0,
                ),
            ]);
        }
        "paintToImage" => {
            locals.push(ValType::I32);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(6),
                cast(args),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                I32Const(0),
                I32Const(0),
                LocalGet(4),
                LocalGet(5),
            ]);
            for i in 0..5 {
                c.extend([
                    LocalGet(6),
                    cast(args),
                    LocalGet(7),
                    I32Const(i),
                    I32Add,
                    ArrayGet(args),
                ]);
            }
            c.extend([
                call!("java/lang/Integer", "intValue", "()I"),
                call!(n, "paint9", cp::DRAW9),
                LocalGet(7),
                I32Const(5),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
            ]);
        }
        "paint9" => {
            locals.push(PAYLOAD);
            let arr = l.classes.load("[I")?;
            let ins = l.classes.load(INS)?;
            c.extend([
                LocalGet(6),
                static_call!(n, "validImage", cp::VALID),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                I32Const(15),
                l.new_array(arr),
                LocalSet(11),
            ]);
            for (idx, key) in [(0, "top"), (1, "left"), (2, "bottom"), (3, "right")] {
                let slot = read_slot(l, class, m, INS, key, "I")?;
                for (input, offset) in [(7, 0), (8, 4)] {
                    c.extend([
                        LocalGet(input),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(11),
                        cast(arr),
                        I32Const(idx + offset),
                    ]);
                    field(ins, slot, input, &mut c);
                    c.extend([ArraySet(arr), End]);
                }
            }
            c.extend([
                LocalGet(11),
                cast(arr),
                I32Const(8),
                I32Const(1 << 16),
                LocalGet(9),
                call!("java/lang/Enum", "ordinal", "()I"),
                I32Const(10),
                I32Shl,
                I32Or,
                LocalGet(10),
                I32Const(1023),
                I32And,
                I32Or,
                ArraySet(arr),
            ]);
            for i in 9..15 {
                c.extend([LocalGet(11), cast(arr), I32Const(i)]);
                if i < 13 {
                    c.push(LocalGet((i - 7) as u32));
                } else {
                    c.extend([
                        LocalGet(6),
                        RefNull(NULL_REF),
                        call!(IMAGE, if i == 13 { "getWidth" } else { "getHeight" }, DIM),
                    ]);
                }
                c.push(ArraySet(arr));
            }
            c.extend([
                LocalGet(11),
                cast(arr),
                LocalGet(1),
                LocalGet(6),
                RefFunc(
                    l.virtual_call(class, &method(GRAPHICS, "drawImage", DRAW_RECT), false)?
                        .0,
                ),
                Call(l.import(Import::SwingSynthImage)),
            ]);
        }
        _ => bail!("unknown nine-slice hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
