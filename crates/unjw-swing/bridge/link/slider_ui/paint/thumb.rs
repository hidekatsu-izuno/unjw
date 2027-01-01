//! Device-independent BasicSliderUI thumb paths, including the left-facing
//! vertical shape for right-to-left components.
use super::*;
const POLYGON: &str = "java/awt/Polygon";
const BLACK: &str = "java/awt/Color";
#[derive(Clone, Copy)]
enum Coord {
    Fixed(i32),
    Width(i32),
    Height(i32),
    Half(i32),
    Base(i32),
}
use Coord::{Base as B, Fixed as F, Half as M, Height as Y, Width as X};
fn coordinate(c: &mut Vec<W<'static>>, v: Coord) {
    let (index, offset) = match v {
        F(x) => {
            c.push(I32Const(x));
            return;
        }
        X(d) => (7, d),
        Y(d) => (8, d),
        M(d) => (10, d),
        B(d) => (11, d),
    };
    c.push(LocalGet(index));
    if offset != 0 {
        c.extend([I32Const(offset), I32Add]);
    }
}
pub(super) fn draw<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (slider, tmp, width, height, vertical, half, base, clip) = (2, 4, 7, 8, 9, 10, 11, 14);
    let polygon = l.allocate(class, POLYGON)?;
    let init = l
        .construct(class, &method(POLYGON, "<init>", "()V"), polygon, polygon)?
        .context("thumb polygon")?;
    let black = super::super::super::sorter::enum_field(l, class, m, BLACK, "BLACK")?;
    let color = l.classes.load(BLACK)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! shape {($key:expr,$($v:expr),+)=>{{
c.push(LocalGet(1));$(coordinate(c,$v);)+c.push(call!(G,$key,BOX));
}};}
    macro_rules! line {($($v:expr),+)=>{shape!("drawLine",$($v),+)};}
    macro_rules! fill {($($v:expr),+)=>{shape!("fillRect",$($v),+)};}
    macro_rules! arrow {($($x:expr,$y:expr);+)=>{{
c.extend([l.new_object(polygon),LocalTee(tmp),Call(init)]);
$(c.push(LocalGet(tmp));coordinate(c,$x);coordinate(c,$y);c.push(call!(POLYGON,"addPoint",T));)+
c.extend([LocalGet(1),LocalGet(tmp),call!(G,"fillPolygon","(Ljava/awt/Polygon;)V")]);
}};}
    macro_rules! shade {
        ($key:expr) => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(UI, $key, u::GET_COLOR),
                call!(G, "setColor", COLOR),
            ])
        };
    }
    macro_rules! black {
        () => {
            c.extend([
                Call(l.initialize(color)),
                LocalGet(1),
                GlobalGet(black),
                call!(G, "setColor", COLOR),
            ])
        };
    }
    c.extend([
        LocalGet(1),
        call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
        LocalSet(clip),
        LocalGet(1),
        I32Const(0),
        I32Const(0),
        LocalGet(width),
        LocalGet(height),
        call!(G, "clipRect", BOX),
        LocalGet(1),
        LocalGet(slider),
        call!(AWT, "getBackground", u::GET_COLOR),
        LocalSet(tmp),
        LocalGet(slider),
        call!(AWT, "isEnabled", "()Z"),
        If(BlockType::Result(PAYLOAD)),
        LocalGet(tmp),
        Else,
        LocalGet(tmp),
        call!(BLACK, "darker", u::GET_COLOR),
        End,
        call!(G, "setColor", COLOR),
        LocalGet(slider),
        lit(l, "Slider.paintThumbArrowShape"),
        call!(JC, "getClientProperty", GET),
        LocalTee(tmp),
        RefIsNull,
        If(BlockType::Result(I)),
        LocalGet(slider),
        call!(S, "getPaintTicks", "()Z"),
        Else,
        LocalGet(tmp),
        call!(BOOL, "booleanValue", "()Z"),
        End,
        I32Eqz,
        If(E),
    ]);
    fill!(F(0), F(0), X(0), Y(0));
    black!();
    line!(F(0), Y(-1), X(-1), Y(-1));
    line!(X(-1), F(0), X(-1), Y(-1));
    shade!("getHighlightColor");
    line!(F(0), F(0), F(0), Y(-2));
    line!(F(1), F(0), X(-2), F(0));
    shade!("getShadowColor");
    line!(F(1), Y(-2), X(-2), Y(-2));
    line!(X(-2), F(1), X(-2), Y(-3));
    c.extend([
        Else,
        LocalGet(height),
        LocalGet(width),
        LocalGet(vertical),
        Select,
        I32Const(2),
        I32DivS,
        LocalSet(half),
        LocalGet(width),
        LocalGet(height),
        LocalGet(vertical),
        Select,
        LocalGet(half),
        I32Sub,
        LocalSet(base),
        LocalGet(vertical),
        I32Eqz,
        If(E),
    ]);
    fill!(F(1), F(1), X(-3), B(-1));
    arrow!(F(1),B(0);M(-1),Y(-1);X(-2),B(-1));
    shade!("getHighlightColor");
    line!(F(0), F(0), X(-2), F(0));
    line!(F(0), F(1), F(0), B(-1));
    line!(F(0), B(0), M(-1), Y(-1));
    black!();
    line!(X(-1), F(0), X(-1), B(-2));
    // Both bottom diagonals terminate at width - 1 - half.
    for shadow in [false, true] {
        if shadow {
            shade!("getShadowColor");
            line!(X(-2), F(1), X(-2), B(-2));
        }
        c.push(LocalGet(1));
        coordinate(c, X(if shadow { -2 } else { -1 }));
        coordinate(c, B(-1));
        coordinate(c, X(-1));
        c.extend([LocalGet(half), I32Sub]);
        coordinate(c, Y(if shadow { -2 } else { -1 }));
        c.push(call!(G, "drawLine", BOX));
    }
    c.extend([
        Else,
        LocalGet(slider),
        call!(AWT, "getComponentOrientation", GET_ORIENT),
        call!(ORIENT, "isLeftToRight", "()Z"),
        If(E),
    ]);
    fill!(F(1), F(1), B(-1), Y(-3));
    arrow!(B(-1),F(0);X(-1),M(0);B(-1),Y(-2));
    shade!("getHighlightColor");
    line!(F(0), F(0), F(0), Y(-2));
    line!(F(1), F(0), B(-1), F(0));
    line!(B(-1), F(0), X(-1), M(0));
    for shadow in [false, true] {
        let (x, y) = if shadow {
            shade!("getShadowColor");
            (1, -2)
        } else {
            black!();
            (0, -1)
        };
        line!(F(x), Y(y), B(-2), Y(y));
        c.push(LocalGet(1));
        coordinate(c, B(-1));
        coordinate(c, Y(y));
        coordinate(c, X(y));
        coordinate(c, Y(-1));
        c.extend([LocalGet(half), I32Sub, call!(G, "drawLine", BOX)]);
    }
    c.push(Else);
    fill!(F(5), F(1), B(-1), Y(-3));
    arrow!(M(0),F(0);F(0),M(0);M(0),Y(-2));
    shade!("getHighlightColor");
    line!(M(-1), F(0), X(-2), F(0));
    line!(F(0), M(0), M(0), F(0));
    black!();
    c.extend([
        LocalGet(1),
        I32Const(0),
        LocalGet(height),
        I32Const(1),
        I32Sub,
        LocalGet(half),
        I32Sub,
        LocalGet(half),
        LocalGet(height),
        I32Const(1),
        I32Sub,
        call!(G, "drawLine", BOX),
    ]);
    line!(M(0), Y(-1), X(-1), Y(-1));
    shade!("getShadowColor");
    line!(M(0), Y(-2), X(-2), Y(-2));
    line!(X(-1), F(1), X(-1), Y(-2));
    c.extend([
        End,
        End,
        End,
        LocalGet(1),
        LocalGet(clip),
        call!(G, "setClip", "(Ljava/awt/Shape;)V"),
    ]);
    Ok(())
}
