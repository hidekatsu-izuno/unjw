//! Toolbar layout in major/minor axis coordinates. Visible glue receives
//! spare space and other children shrink proportionally down to minimum.
use super::*;
use unjw_swing::api::{component::SEPARATOR, size::FILLER};
const DIM: &str = "java/awt/Dimension";
const INS: &str = "java/awt/Insets";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    if k == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, sc::LAYOUT, "owner", sc::OWNER)?),
        ]);
    }
    if matches!(k, "<init>" | "addLayoutComponent" | "removeLayoutComponent") {
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let layout = k == "layoutContainer";
    let (owner, ctx, icon, ins, child, pref, min, spans, capacity) = (2, 3, 4, 5, 6, 7, 8, 9, 10);
    locals.extend([PAYLOAD; 9]);
    let (
        vertical,
        rtl,
        handle,
        major,
        minor,
        index,
        count,
        span,
        cross,
        glue,
        room,
        x,
        y,
        base,
        thickness,
        remaining,
        shrink,
    ) = (
        11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
    );
    locals.extend([I; 15]);
    locals.extend([ValType::I64; 2]);
    let arr = l.classes.load("[I")?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! read {
        ($o:expr,$i:expr,$name:expr) => {
            field(
                l.classes.load($o)?,
                read_slot(l, class, m, $o, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! axis {
        ($o:expr,$i:expr,$h:expr,$v:expr) => {{
            read!($o, $i, $v);
            read!($o, $i, $h);
            c.extend([LocalGet(vertical), Select]);
        }};
    }
    macro_rules! pick {
        ($a:expr,$b:expr) => {
            c.extend([LocalGet($b), LocalGet($a), LocalGet(vertical), Select])
        };
    }
    macro_rules! begin {
        () => {
            c.extend([
                I32Const(0),
                LocalSet(index),
                Block(E),
                Loop(E),
                LocalGet(index),
                LocalGet(count),
                I32GeS,
                BrIf(1),
                LocalGet(1),
                LocalGet(index),
                call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                LocalTee(child),
                call!(AWT, "isVisible", "()Z"),
                If(E),
            ])
        };
    }
    macro_rules! end {
        () => {
            c.extend([
                End,
                LocalGet(index),
                I32Const(1),
                I32Add,
                LocalSet(index),
                Br(0),
                End,
                End,
            ])
        };
    }
    macro_rules! write {
        ($a:expr,$v:expr) => {
            c.extend([LocalGet($a), cast(arr), LocalGet(index), $v, ArraySet(arr)])
        };
    }
    macro_rules! value {
        ($a:expr) => {
            c.extend([LocalGet($a), cast(arr), LocalGet(index), ArrayGet(arr)])
        };
    }
    field(
        class,
        read_slot(l, class, m, sc::LAYOUT, "owner", sc::OWNER)?,
        0,
        &mut c,
    );
    c.extend([
        LocalTee(owner),
        LocalGet(1),
        call!(TOOL, "getContext", t::GET_CONTEXT),
        LocalSet(ctx),
        LocalGet(1),
        call!(JC, "getInsets", "()Ljava/awt/Insets;"),
        LocalSet(ins),
        LocalGet(1),
        call!(BAR, "getOrientation", "()I"),
        LocalSet(vertical),
        LocalGet(1),
        call!(CONT, "getComponentCount", "()I"),
        LocalSet(count),
        LocalGet(1),
        call!(BAR, "isFloatable", "()Z"),
        If(E),
    ]);
    field(
        l.classes.load(TOOL)?,
        read_slot(l, class, m, TOOL, "handleIcon", ICON_TYPE)?,
        owner,
        &mut c,
    );
    c.extend([
        LocalTee(icon),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(vertical),
        If(BlockType::Result(I)),
        LocalGet(icon),
        LocalGet(ctx),
        stat!(sy::GRAPHICS, "getIconHeight", sy::graphics::ICON_SIZE),
        Else,
        LocalGet(icon),
        LocalGet(ctx),
        stat!(sy::GRAPHICS, "getIconWidth", sy::graphics::ICON_SIZE),
        End,
        LocalSet(handle),
        End,
        End,
    ]);
    if layout {
        for a in [spans, capacity] {
            c.extend([LocalGet(count), l.new_array(arr), LocalSet(a)]);
        }
        c.extend([
            LocalGet(1),
            call!(
                AWT,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            I32Eqz,
            LocalGet(vertical),
            I32Eqz,
            I32And,
            LocalSet(rtl),
            LocalGet(1),
            call!(AWT, "getWidth", "()I"),
            LocalSet(major),
            LocalGet(1),
            call!(AWT, "getHeight", "()I"),
            LocalSet(minor),
        ]);
        field(
            l.classes.load(TOOL)?,
            read_slot(l, class, m, TOOL, "contentRect", sc::RECT)?,
            owner,
            &mut c,
        );
        c.extend([
            LocalGet(handle),
            I32Const(0),
            LocalGet(vertical),
            LocalGet(rtl),
            I32Or,
            I32Eqz,
            Select,
            I32Const(0),
            LocalGet(handle),
            LocalGet(vertical),
            Select,
            LocalGet(major),
            I32Const(0),
            LocalGet(handle),
            LocalGet(vertical),
            Select,
            I32Sub,
            LocalGet(minor),
            LocalGet(handle),
            I32Const(0),
            LocalGet(vertical),
            Select,
            I32Sub,
            call!(RECT, "setBounds", "(IIII)V"),
        ]);
        pick!(major, minor);
        c.extend([LocalGet(handle), I32Sub]);
        axis!(INS, ins, "left", "top");
        c.push(I32Sub);
        axis!(INS, ins, "right", "bottom");
        c.extend([I32Sub, I64ExtendI32S, LocalSet(remaining)]);
        axis!(INS, ins, "top", "left");
        c.push(LocalSet(base));
        pick!(minor, major);
        c.extend([LocalGet(base), I32Sub]);
        axis!(INS, ins, "bottom", "right");
        c.extend([I32Sub, LocalSet(thickness)]);
        c.extend([
            LocalGet(rtl),
            If(BlockType::Result(I)),
            LocalGet(major),
            LocalGet(handle),
            I32Sub,
        ]);
        read!(INS, ins, "right");
        c.extend([I32Sub, Else, LocalGet(handle)]);
        axis!(INS, ins, "left", "top");
        c.extend([I32Add, End, LocalSet(x)]);
    } else {
        c.extend([LocalGet(handle), LocalSet(major)]);
    }
    begin!();
    c.extend([
        LocalGet(child),
        call!(
            AWT,
            if k == "minimumLayoutSize" {
                "getMinimumSize"
            } else {
                "getPreferredSize"
            },
            tb::SIZE
        ),
        LocalSet(pref),
    ]);
    axis!(DIM, pref, "width", "height");
    c.push(LocalSet(span));
    if !layout {
        axis!(DIM, pref, "height", "width");
        c.extend([
            LocalSet(cross),
            LocalGet(cross),
            LocalGet(minor),
            I32GtS,
            If(E),
            LocalGet(cross),
            LocalSet(minor),
            End,
            LocalGet(major),
            LocalGet(span),
            I32Add,
            LocalSet(major),
        ]);
        end!();
        let id = l.allocate(class, DIM)?;
        let ctor = l
            .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
            .context("toolbar size")?;
        c.extend([l.new_object(id), LocalTee(pref)]);
        pick!(major, minor);
        read!(INS, ins, "left");
        read!(INS, ins, "right");
        c.extend([I32Add, I32Add]);
        pick!(minor, major);
        read!(INS, ins, "top");
        read!(INS, ins, "bottom");
        c.extend([I32Add, I32Add, Call(ctor), LocalGet(pref), End]);
        return Ok(Body::new(locals, c));
    }
    write!(spans, LocalGet(span));
    c.extend([
        LocalGet(remaining),
        LocalGet(span),
        I64ExtendI32S,
        I64Sub,
        LocalSet(remaining),
        LocalGet(child),
        RefTestNonNull(HeapType::Concrete(l.classes.load(FILLER)?)),
        LocalGet(span),
        I32Eqz,
        I32And,
        If(E),
        LocalGet(child),
        call!(AWT, "getMinimumSize", tb::SIZE),
        LocalSet(min),
    ]);
    read!(DIM, pref, "width");
    read!(DIM, pref, "height");
    c.push(I32Or);
    read!(DIM, min, "width");
    c.push(I32Or);
    read!(DIM, min, "height");
    c.extend([
        I32Or,
        I32Eqz,
        If(E),
        LocalGet(glue),
        I32Const(1),
        I32Add,
        LocalSet(glue),
    ]);
    write!(capacity, I32Const(-1));
    c.extend([End, End]);
    end!();
    c.extend([LocalGet(remaining), I64Const(0), I64LtS, If(E)]);
    begin!();
    value!(spans);
    c.extend([
        LocalTee(span),
        I32Const(0),
        I32GtS,
        If(E),
        LocalGet(child),
        call!(AWT, "getMinimumSize", tb::SIZE),
        LocalSet(min),
        LocalGet(span),
    ]);
    axis!(DIM, min, "width", "height");
    c.extend([I32Sub, LocalTee(room), I32Const(0), I32GtS, If(E)]);
    write!(capacity, LocalGet(room));
    c.extend([
        LocalGet(shrink),
        LocalGet(room),
        I64ExtendI32S,
        I64Add,
        LocalSet(shrink),
        End,
        End,
    ]);
    end!();
    c.extend([
        I64Const(0),
        LocalGet(remaining),
        I64Sub,
        LocalTee(remaining),
        LocalGet(shrink),
        I64GtS,
        If(E),
        LocalGet(shrink),
        LocalSet(remaining),
        End,
        I32Const(0),
        LocalSet(glue),
        Else,
        LocalGet(glue),
        If(E),
        LocalGet(remaining),
        LocalGet(glue),
        I64ExtendI32S,
        I64DivS,
        I32WrapI64,
        LocalSet(glue),
        End,
        I64Const(0),
        LocalSet(remaining),
        End,
    ]);
    begin!();
    value!(spans);
    c.push(LocalSet(span));
    value!(capacity);
    c.extend([
        LocalTee(room),
        I32Const(0),
        I32LtS,
        If(E),
        LocalGet(glue),
        LocalSet(span),
        Else,
        LocalGet(remaining),
        I64Const(0),
        I64GtS,
        If(E),
        LocalGet(remaining),
        LocalGet(room),
        I64ExtendI32S,
        I64Mul,
        LocalGet(shrink),
        I64DivS,
        I32WrapI64,
        LocalSet(y),
        LocalGet(span),
        LocalGet(y),
        I32Sub,
        LocalSet(span),
        LocalGet(remaining),
        LocalGet(y),
        I64ExtendI32S,
        I64Sub,
        LocalSet(remaining),
        LocalGet(shrink),
        LocalGet(room),
        I64ExtendI32S,
        I64Sub,
        LocalSet(shrink),
        End,
        End,
        LocalGet(child),
        call!(AWT, "getPreferredSize", tb::SIZE),
        LocalSet(pref),
    ]);
    axis!(DIM, pref, "height", "width");
    c.extend([
        LocalTee(cross),
        LocalGet(thickness),
        I32GeS,
        LocalGet(child),
        RefTestNonNull(HeapType::Concrete(l.classes.load(SEPARATOR)?)),
        I32Or,
        If(E),
        LocalGet(base),
        LocalSet(y),
        LocalGet(thickness),
        LocalSet(cross),
        Else,
        LocalGet(base),
        LocalGet(thickness),
        I32Const(2),
        I32DivS,
        I32Add,
        LocalGet(cross),
        I32Const(2),
        I32DivS,
        I32Sub,
        LocalSet(y),
        End,
        LocalGet(rtl),
        If(E),
        LocalGet(x),
        LocalGet(span),
        I32Sub,
        LocalSet(x),
        End,
        LocalGet(child),
    ]);
    pick!(x, y);
    pick!(y, x);
    pick!(span, cross);
    pick!(cross, span);
    c.extend([
        call!(AWT, "setBounds", "(IIII)V"),
        LocalGet(rtl),
        I32Eqz,
        If(E),
        LocalGet(x),
        LocalGet(span),
        I32Add,
        LocalSet(x),
        End,
    ]);
    end!();
    c.push(End);
    Ok(Body::new(locals, c))
}
