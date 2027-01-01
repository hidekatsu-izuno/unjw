//! Gather actual component measurements, including custom arrow sizes,
//! and publish bounds in Swing order through the protected thumb setter.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let vertical = m.name == "layoutVScrollbar";
    let axis = if vertical { "height" } else { "width" };
    let a = l.classes.load("[I")?;
    let rect = l.classes.load(RECT)?;
    let dim = l.classes.load(DIM)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, u::BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! start {
        ($i:expr) => {
            c.extend([LocalGet(2), cast(a), I32Const($i)])
        };
    }
    c.extend([
        I32Const(18),
        l.new_array(a),
        LocalSet(2),
        LocalGet(1),
        RefNull(NULL_REF),
        Call(l.call(
            class,
            &method(
                UTILITIES,
                "calculateInnerArea",
                "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
            ),
            false,
        )?),
        LocalSet(3),
    ]);
    for (i, k) in ["x", "y", "width", "height"].into_iter().enumerate() {
        start!(i as i32);
        field(rect, read_slot(l, class, m, RECT, k, "I")?, 3, &mut c);
        c.push(ArraySet(a));
    }
    start!(4);
    c.extend([I32Const(i32::from(vertical)), ArraySet(a)]);
    start!(5);
    c.extend([
        LocalGet(1),
        call!(
            AWT,
            "getComponentOrientation",
            "()Ljava/awt/ComponentOrientation;"
        ),
        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
        I32Eqz,
        ArraySet(a),
    ]);
    for (i, prop) in [
        (6, "ScrollBar.squareButtons"),
        (13, "ScrollBar.alwaysShowThumb"),
    ] {
        start!(i);
        c.extend([
            Call(l.string_literal(&prop.encode_utf16().collect::<Vec<_>>()).1),
            Call(l.call(
                class,
                &method(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                false,
            )?),
            ArraySet(a),
        ]);
    }
    for (i, key) in [
        (7, "decrButton"),
        (8, "incrButton"),
        (11, "getMinimumThumbSize"),
        (12, "getMaximumThumbSize"),
    ] {
        start!(i);
        if i < 9 {
            get!(key, u::ARROW);
            c.push(call!(AWT, "getPreferredSize", u::SIZE));
        } else {
            c.extend([LocalGet(0), call!(u::BASIC, key, u::SIZE)]);
        }
        c.extend([
            LocalTee(3),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(if i == 12 { 4096 } else { 8 }),
            Else,
        ]);
        field(dim, read_slot(l, class, m, DIM, axis, "I")?, 3, &mut c);
        c.extend([End, ArraySet(a)]);
    }
    for (i, key) in [(9, "decrGap"), (10, "incrGap")] {
        start!(i);
        get!(key, "I");
        c.push(ArraySet(a));
    }
    for (i, key) in ["getMinimum", "getMaximum", "getValue", "getVisibleAmount"]
        .into_iter()
        .enumerate()
    {
        start!(14 + i as i32);
        c.extend([LocalGet(1), call!(BAR, key, "()I"), ArraySet(a)]);
    }
    c.extend([
        LocalGet(2),
        cast(a),
        Call(l.import(Import::SwingScrollGeometry)),
    ]);
    for (i, key) in ["decrButton", "incrButton", "trackRect", "thumbRect"]
        .into_iter()
        .enumerate()
    {
        if i < 2 {
            get!(key, u::ARROW);
        } else if i == 2 {
            get!(key, u::RECT);
        } else {
            c.push(LocalGet(0));
        }
        for n in 0..4 {
            start!(i as i32 * 4 + n);
            c.push(ArrayGet(a));
        }
        c.push(match i {
            0 | 1 => call!(AWT, "setBounds", u::AREA),
            2 => call!(RECT, "setBounds", u::AREA),
            _ => call!(u::BASIC, "setThumbBounds", u::AREA),
        });
    }
    c.push(End);
    Ok(Body::new([PAYLOAD; 2], c))
}
