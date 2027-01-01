//! The desktop manager locates the lowest available row of icons. Frames
//! occupying the desktop also reserve the bounds of their hidden icons.
use super::*;
const RECTANGLE: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! val {
        ($ty:expr,$key:expr,$index:expr) => {
            field(
                l.classes.load($ty)?,
                read_slot(l, class, m, $ty, $key, "I")?,
                $index,
                &mut c,
            )
        };
    }
    match k {
        "setPreviousBounds" => c.extend([
            LocalGet(1),
            LocalGet(2),
            call!(FRAME, "setNormalBounds", "(Ljava/awt/Rectangle;)V"),
        ]),
        "getPreviousBounds" => c.extend([LocalGet(1), call!(FRAME, "getNormalBounds", BOUNDS)]),
        "setWasIcon" | "wasIcon" => {
            let prop = Call(
                l.string_literal(&"wasIconOnce".encode_utf16().collect::<Vec<_>>())
                    .1,
            );
            if k == "setWasIcon" {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    prop,
                    LocalGet(2),
                    call!(
                        COMPONENT,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    prop,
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
                ]);
            }
        }
        "getBoundsForIconOf" => {
            // icon, size, parent, parent bounds, children, candidate, other; x, y, i
            locals.extend([PAYLOAD; 7]);
            locals.extend([ValType::I32; 3]);
            let r = l.allocate(class, RECTANGLE)?;
            let ctor = l
                .construct(class, &method(RECTANGLE, "<init>", "(IIII)V"), r, r)?
                .context("icon rectangle")?;
            let array = l.classes.load("[Ljava/awt/Component;")?;
            c.extend([
                LocalGet(1),
                call!(FRAME, "getDesktopIcon", GET_ICON),
                LocalTee(2),
                call!(ICON, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(3),
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
                LocalTee(4),
                RefIsNull,
                If(E),
                LocalGet(2),
                call!(COMP, "getParent", PARENT),
                LocalSet(4),
                End,
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                call!(COMP, "getBounds", BOUNDS),
                LocalSet(5),
                LocalGet(4),
                call!(CONT, "getComponents", "()[Ljava/awt/Component;"),
                LocalSet(6),
            ]);
            val!(RECTANGLE, "height", 5);
            val!(DIM, "height", 3);
            c.extend([
                I32Sub,
                LocalSet(10),
                End,
                Loop(E),
                l.new_object(r),
                LocalTee(7),
                LocalGet(9),
                LocalGet(10),
            ]);
            val!(DIM, "width", 3);
            val!(DIM, "height", 3);
            c.extend([
                Call(ctor),
                LocalGet(4),
                RefIsNull,
                If(E),
                LocalGet(7),
                Return,
                End,
                I32Const(0),
                LocalSet(11),
                Block(E),
                Loop(E),
                LocalGet(11),
                LocalGet(6),
                cast(array),
                ArrayLen,
                I32GeU,
                If(E),
                LocalGet(7),
                Return,
                End,
                LocalGet(6),
                cast(array),
                LocalGet(11),
                ArrayGet(array),
                LocalSet(8),
                LocalGet(11),
                I32Const(1),
                I32Add,
                LocalSet(11),
                LocalGet(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(FRAME)?)),
                If(E),
                LocalGet(8),
                call!(FRAME, "getDesktopIcon", GET_ICON),
                LocalSet(8),
                End,
                LocalGet(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(ICON)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(8),
                LocalGet(2),
                RefEq,
                BrIf(0),
                LocalGet(7),
                LocalGet(8),
                call!(COMP, "getBounds", BOUNDS),
                call!(RECTANGLE, "intersects", "(Ljava/awt/Rectangle;)Z"),
                BrIf(1),
                Br(0),
                End,
                End,
                LocalGet(9),
                LocalGet(8),
                call!(COMP, "getWidth", "()I"),
                I32Add,
                LocalTee(9),
            ]);
            val!(DIM, "width", 3);
            c.push(I32Add);
            val!(RECTANGLE, "width", 5);
            c.extend([I32GtS, If(E), I32Const(0), LocalSet(9), LocalGet(10)]);
            val!(DIM, "height", 3);
            c.extend([I32Sub, LocalSet(10), End, Br(0), End, Unreachable]);
        }
        _ => bail!("unknown icon placement method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
