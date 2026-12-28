//! Rectangle operations and the shared frame of rectangular shapes.
mod ellipse;
mod integer;
use integer::Op as Int;
mod round;

use super::*;
use crate::wasm::bytecode::documents::{cast, nonnull};

const RECT2: Builtin = Builtin::Desktop(Rectangle2D);
const PAIR: &str = "(Ljava/awt/geom/Point2D;Ljava/awt/geom/Point2D;)V";
const COMBINE: &str =
    "(Ljava/awt/geom/Rectangle2D;Ljava/awt/geom/Rectangle2D;Ljava/awt/geom/Rectangle2D;)V";

pub(in crate::wasm::bytecode) const OWNER: Builtin = Builtin::Desktop(Rectangle);
pub(in crate::wasm::bytecode) const FLOAT: Builtin = Builtin::Desktop(RectangleFloat);
pub(in crate::wasm::bytecode) const DOUBLE: Builtin = Builtin::Desktop(RectangleDouble);
pub(in crate::wasm::bytecode) const ELLIPSE_FLOAT: Builtin = Builtin::Desktop(EllipseFloat);
pub(in crate::wasm::bytecode) const ELLIPSE_DOUBLE: Builtin = Builtin::Desktop(EllipseDouble);
pub(in crate::wasm::bytecode) const ROUND_FLOAT: Builtin = Builtin::Desktop(RoundFloat);
pub(in crate::wasm::bytecode) const ROUND_DOUBLE: Builtin = Builtin::Desktop(RoundDouble);
const ROUND: Builtin = Builtin::Desktop(RoundRectangle2D);
const ROUND_SET: &str = "(DDDDDD)V";

pub(in crate::wasm::bytecode) fn round_slot(name: &str) -> Option<u32> {
    match name {
        "arcwidth" => Some(4),
        "archeight" => Some(5),
        _ => slot(name),
    }
}

pub(super) const FIELDS: &[ValType] = &[ValType::I32; 4];
pub(super) const X: u32 = 0;
pub(super) const Y: u32 = 1;
pub(super) const WIDTH: u32 = 2;
pub(super) const HEIGHT: u32 = 3;
const RECTANGLE: &str = "()Ljava/awt/Rectangle;";
pub(super) const COPY_INTO: &str = "(Ljava/awt/Rectangle;)V";
pub(super) const INTERSECTION: &str = "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;";

pub(in crate::wasm::bytecode) fn slot(name: &str) -> Option<u32> {
    ["x", "y", "width", "height"]
        .iter()
        .position(|&field| field == name)
        .map(|slot| slot as u32)
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Ellipse(ellipse::Op),
    RoundSet(bool),
    RoundQuery(bool),
    RealSet(bool),
    DefaultReal,
    IntegerFrame,
    Integer(Int),
    Edge(u32, u32),
    Frame(bool),
    SetFrom(bool),
    Combine(bool),
    Create(bool),
    Outcode,
    IntersectsLine,
    Equals,
    Hash,
    Clone,
    Region(bool),
    Points(&'static str, &'static str),
    Query(bool),
    SetRect,
    AddPoint,
    AddRect,
    RealGet(u32),
    RealCopy,
    RealBounds,
    RealEmpty,
    RealContains,
    Init(u8),
    Bounds,
    Coordinate(u32),
    Empty,
    Contains(bool),
    Intersects,
    Intersection,
    SetBounds(bool),
    Text,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode::desktop) fn] class, name, descriptor => Self;
        (RoundFloat, "<init>" | "setRoundRect", "(FFFFFF)V") => Self::RealSet(true),
        (RoundDouble, "<init>", ROUND_SET) => Self::RealSet(false),
        (RoundDouble | RoundFloat, "setRoundRect", ROUND_SET) => Self::RealSet(false),
        (RoundRectangle2D, "setRoundRect", ROUND_SET) => Self::Abstract,
        (RoundRectangle2D, "getArcWidth" | "getArcHeight", "()D") => Self::Abstract,
        (RoundDouble | RoundFloat, "getArcWidth", "()D") => Self::RealGet(4),
        (RoundDouble | RoundFloat, "getArcHeight", "()D") => Self::RealGet(5),
        (RoundRectangle2D | RoundFloat | RoundDouble, "setRoundRect", "(Ljava/awt/geom/RoundRectangle2D;)V") => Self::RoundSet(true),
        (RoundRectangle2D, "setFrame", "(DDDD)V") => Self::RoundSet(false),
        (RoundRectangle2D, "contains", "(DD)Z") => Self::RoundQuery(false),
        (RoundRectangle2D, "intersects", "(DDDD)Z") => Self::RoundQuery(true),
        (EllipseFloat, "<init>" | "setFrame", "(FFFF)V") => Self::RealSet(true),
        (EllipseDouble, "<init>", "(DDDD)V") => Self::RealSet(false),
        (EllipseDouble | EllipseFloat, "setFrame", "(DDDD)V") => Self::RealSet(false),
        (Ellipse2D, "contains", "(DD)Z") => Self::Ellipse(ellipse::Op::Point),
        (RoundRectangle2D | Ellipse2D, "contains", "(DDDD)Z") => Self::Ellipse(ellipse::Op::Contains),
        (Ellipse2D, "intersects", "(DDDD)Z") => Self::Ellipse(ellipse::Op::Intersects),
        (RoundRectangle2D | Ellipse2D, "getPathIterator", "(Ljava/awt/geom/AffineTransform;)Ljava/awt/geom/PathIterator;") => Self::Ellipse(ellipse::Op::Path),
        (RoundIterator | EllipseIterator, "getWindingRule", "()I") => Self::Ellipse(ellipse::Op::Rule),
        (RoundIterator | EllipseIterator, "isDone", "()Z") => Self::Ellipse(ellipse::Op::Done),
        (RoundIterator | EllipseIterator, "next", "()V") => Self::Ellipse(ellipse::Op::Next),
        (RoundIterator | EllipseIterator, "currentSegment", "([D)I" | "([F)I") => Self::Ellipse(ellipse::Op::Read(descriptor == "([F)I")),
        (RoundFloat | RoundDouble | EllipseFloat | EllipseDouble | RectangleFloat | RectangleDouble, "<init>", "()V") => Self::DefaultReal,
        (RectangleFloat, "<init>" | "setRect", "(FFFF)V") => Self::RealSet(true),
        (RectangleDouble, "<init>", "(DDDD)V") => Self::RealSet(false),
        (RectangleDouble | RectangleFloat, "setRect" | "setFrame", "(DDDD)V") => Self::RealSet(false),
        (Rectangle2D, "setRect", "(DDDD)V") => Self::Abstract,
        (RectangularShape, "getMinX", "()D") => Self::Edge(X, 0),
        (RectangularShape, "getMinY", "()D") => Self::Edge(Y, 0),
        (RectangularShape, "getMaxX", "()D") => Self::Edge(X, 1),
        (RectangularShape, "getMaxY", "()D") => Self::Edge(Y, 1),
        (RectangularShape, "getCenterX", "()D") => Self::Edge(X, 2),
        (RectangularShape, "getCenterY", "()D") => Self::Edge(Y, 2),
        (RectangularShape, "getFrame", "()Ljava/awt/geom/Rectangle2D;") => Self::Frame(false),
        (RectangularShape, "setFrame", "(Ljava/awt/geom/Point2D;Ljava/awt/geom/Dimension2D;)V") => Self::Points("setFrame", "(DDDD)V"),
        (RectangularShape, "setFrame", "(Ljava/awt/geom/Rectangle2D;)V") => Self::Frame(true),
        (Rectangle2D | RectangleFloat | RectangleDouble, "setRect", "(Ljava/awt/geom/Rectangle2D;)V") => Self::Frame(true),
        (RectangularShape, "setFrameFromDiagonal", "(DDDD)V") => Self::SetFrom(false),
        (RectangularShape, "setFrameFromCenter", "(DDDD)V") => Self::SetFrom(true),
        (Rectangle2D, "intersect", COMBINE) => Self::Combine(false),
        (Rectangle2D, "union", COMBINE) => Self::Combine(true),
        (Rectangle2D, "setFrame", "(DDDD)V") => Self::SetRect,
        (Rectangle2D, "createIntersection" | "createUnion", "(Ljava/awt/geom/Rectangle2D;)Ljava/awt/geom/Rectangle2D;") => Self::Abstract,
        (RectangleDouble | RectangleFloat | Rectangle, "createUnion", "(Ljava/awt/geom/Rectangle2D;)Ljava/awt/geom/Rectangle2D;") => Self::Create(true),
        (RectangleDouble | RectangleFloat | Rectangle, "createIntersection", "(Ljava/awt/geom/Rectangle2D;)Ljava/awt/geom/Rectangle2D;") => Self::Create(false),
        (RectangularShape, "clone", "()Ljava/lang/Object;") => Self::Clone,
        (RoundRectangle2D | Ellipse2D | Rectangle2D | Rectangle, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (RoundRectangle2D | Ellipse2D | Rectangle2D, "hashCode", "()I") => Self::Hash,
        (Rectangle2D, "intersectsLine", "(DDDD)Z") => Self::IntersectsLine,
        (Rectangle2D, "outcode", "(DD)I") => Self::Abstract,
        (RectangleDouble | RectangleFloat | Rectangle, "outcode", "(DD)I") => Self::Outcode,
        (Rectangle2D, "outcode", "(Ljava/awt/geom/Point2D;)I") => Self::Points("outcode", "(DD)I"),
        (Rectangle2D, "add", "(DD)V") => Self::AddPoint,
        (Rectangle2D, "add", "(Ljava/awt/geom/Point2D;)V") => Self::Points("add", "(DD)V"),
        (Rectangle2D, "add", "(Ljava/awt/geom/Rectangle2D;)V") => Self::AddRect,
        (RectangularShape, "setFrameFromCenter", PAIR) => Self::Points("setFrameFromCenter", "(DDDD)V"),
        (RectangularShape, "setFrameFromDiagonal", PAIR) => Self::Points("setFrameFromDiagonal", "(DDDD)V"),
        (RectangularShape, "contains", "(Ljava/awt/geom/Point2D;)Z") => Self::Points("contains", "(DD)Z"),
        (RectangularShape | Arc2D, "contains", "(Ljava/awt/geom/Rectangle2D;)Z") => Self::Query(true),
        (RectangularShape, "intersects", "(Ljava/awt/geom/Rectangle2D;)Z") => Self::Query(false),
        (Shape, "intersects" | "contains", "(DDDD)Z" | "(Ljava/awt/geom/Rectangle2D;)Z") => Self::Abstract,
        (Shape, "contains", "(Ljava/awt/geom/Point2D;)Z") => Self::Abstract,
        (Rectangle2D, "contains", "(DDDD)Z") => Self::Region(true),
        (Rectangle2D, "intersects", "(DDDD)Z") => Self::Region(false),
        (RectangularShape, "setFrame", "(DDDD)V") => Self::Abstract,
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "getX", "()D") => Self::RealGet(X),
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "getY", "()D") => Self::RealGet(Y),
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "getWidth", "()D") => Self::RealGet(WIDTH),
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "getHeight", "()D") => Self::RealGet(HEIGHT),
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "getBounds2D", "()Ljava/awt/geom/Rectangle2D;") => Self::RealCopy,
        (RectangularShape, "getBounds", RECTANGLE) => Self::RealBounds,
        (RoundFloat | RoundDouble | EllipseDouble | EllipseFloat | RectangleDouble | RectangleFloat, "isEmpty", "()Z") => Self::RealEmpty,
        (RectangleDouble | RectangleFloat, "contains", "(DD)Z") => Self::RealContains,
        (Rectangle, "<init>", "(Ljava/awt/Point;)V") => Self::Integer(Int::New(true,false)),
        (Rectangle, "<init>", "(Ljava/awt/Dimension;)V") => Self::Integer(Int::New(false,true)),
        (Rectangle, "<init>", "(Ljava/awt/Point;Ljava/awt/Dimension;)V") => Self::Integer(Int::New(true,true)),
        (Rectangle, "getLocation", "()Ljava/awt/Point;") => Self::Integer(Int::Get(false)),
        (Rectangle, "getSize", "()Ljava/awt/Dimension;") => Self::Integer(Int::Get(true)),
        (Rectangle, "move" | "setLocation", "(II)V") => Self::Integer(Int::Set(false,false)),
        (Rectangle, "resize" | "setSize", "(II)V") => Self::Integer(Int::Set(true,false)),
        (Rectangle, "setLocation", "(Ljava/awt/Point;)V") => Self::Integer(Int::Set(false,true)),
        (Rectangle, "setSize", "(Ljava/awt/Dimension;)V") => Self::Integer(Int::Set(true,true)),
        (Rectangle, "contains", "(Ljava/awt/Point;)Z") => Self::Integer(Int::Point(false)),
        (Rectangle, "contains", "(Ljava/awt/Rectangle;)Z") => Self::Integer(Int::Contains(true)),
        (Rectangle, "contains", "(IIII)Z") => Self::Integer(Int::Contains(false)),
        (Rectangle, "translate" | "grow", "(II)V") => Self::Integer(Int::Adjust(name=="grow")),
        (Rectangle, "union", INTERSECTION) => Self::Integer(Int::Union),
        (Rectangle, "add", "(Ljava/awt/Point;)V") => Self::Integer(Int::Point(true)),
        (Rectangle, "add", "(II)V" | COPY_INTO) => Self::Integer(Int::Add(descriptor==COPY_INTO)),
        (Rectangle, "<init>", "()V") => Self::Init(0),
        (Rectangle, "<init>", "(II)V") => Self::Init(2),
        (Rectangle, "<init>" | "reshape", "(IIII)V") => Self::Init(4),
        (Rectangle, "<init>", COPY_INTO) => Self::Init(1),
        (Rectangle, "setRect" | "setFrame", "(DDDD)V") => Self::IntegerFrame,
        (Rectangle, "setBounds", "(IIII)V") => Self::SetBounds(false),
        (Rectangle, "setBounds", COPY_INTO) => Self::SetBounds(true),
        (Shape, "getBounds", RECTANGLE) => Self::Abstract,
        (Rectangle, "getBounds", RECTANGLE) => Self::Bounds,
        (Shape | Rectangle2D, "getBounds2D", "()Ljava/awt/geom/Rectangle2D;") => Self::Abstract,
        (Rectangle, "getBounds2D", "()Ljava/awt/geom/Rectangle2D;") => Self::Bounds,
        (RectangularShape, "getX" | "getY" | "getWidth" | "getHeight", "()D") => Self::Abstract,
        (Rectangle, "getX", "()D") => Self::Coordinate(X),
        (Rectangle, "getY", "()D") => Self::Coordinate(Y),
        (Rectangle, "getWidth", "()D") => Self::Coordinate(WIDTH),
        (Rectangle, "getHeight", "()D") => Self::Coordinate(HEIGHT),
        (RectangularShape, "isEmpty", "()Z") => Self::Abstract,
        (Rectangle, "isEmpty", "()Z") => Self::Empty,
        (Rectangle, "contains" | "inside", "(II)Z") => Self::Contains(false),
        (Rectangle2D, "contains", "(DD)Z") => Self::Abstract,
        (Rectangle, "contains", "(DD)Z") => Self::Contains(true),
        (Rectangle, "intersects", "(Ljava/awt/Rectangle;)Z") => Self::Intersects,
        (Rectangle, "intersection", INTERSECTION) => Self::Intersection,
        (Rectangle | RectangleDouble | RectangleFloat, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Combine(_)) {
                STATIC
            } else if matches!(self, Self::Abstract) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let float = matches!(
            linker.classes.builtin(class),
            Some(FLOAT | ELLIPSE_FLOAT | ROUND_FLOAT)
        );
        let fields = if matches!(
            linker.classes.builtin(class),
            Some(ROUND | ROUND_FLOAT | ROUND_DOUBLE)
        ) {
            6
        } else {
            4
        };
        let coordinate = |i, code: &mut Vec<W<'static>>| {
            get(class, 0, i, code);
            if float {
                code.push(W::F64PromoteF32);
            }
        };
        match self {
            Self::RoundSet(copy) => {
                if copy {
                    nonnull(1, linker, code);
                }
                code.push(W::LocalGet(0));
                for i in 0..6 {
                    if !copy && i < 4 {
                        code.push(W::LocalGet(1 + i));
                    } else {
                        frame_value(u32::from(copy), i, linker, code)?;
                    }
                }
                code.push(W::Call(virtual_call(
                    ROUND,
                    "setRoundRect",
                    ROUND_SET,
                    linker,
                )?));
            }
            Self::RoundQuery(rect) => return round::query(rect, linker, code),
            Self::Ellipse(op) => return op.emit(class, linker, code),
            Self::Edge(axis, divisor) => {
                frame_value(0, axis, linker, code)?;
                if divisor != 0 {
                    frame_value(0, axis + 2, linker, code)?;
                    if divisor == 2 {
                        code.extend([W::F64Const(0.5.into()), W::F64Mul]);
                    }
                    code.push(W::F64Add);
                }
            }
            Self::Frame(set) => {
                if set {
                    crate::wasm::bytecode::documents::nonnull(1, linker, code);
                    code.push(W::LocalGet(0));
                }
                for i in 0..4 {
                    frame_value(u32::from(set), i, linker, code)?;
                }
                if set {
                    set_frame(linker, code)?;
                } else {
                    code.push(W::StructNew(linker.builtin_instance(DOUBLE)));
                }
            }
            Self::SetFrom(center) => {
                code.push(W::LocalGet(0));
                for axis in 1..=2 {
                    if center {
                        code.push(W::LocalGet(axis));
                    }
                    code.extend([W::LocalGet(axis + 2), W::LocalGet(axis)]);
                    if center {
                        code.extend([W::F64Sub, W::F64Abs, W::LocalTee(axis + 2), W::F64Sub]);
                    } else {
                        code.extend([W::F64Min, W::LocalTee(axis + 4)]);
                    }
                }
                for axis in 1..=2 {
                    code.push(W::LocalGet(axis + 2));
                    if center {
                        code.extend([W::F64Const(2.0.into()), W::F64Mul]);
                    } else {
                        code.extend([
                            W::LocalGet(axis),
                            W::F64Max,
                            W::LocalGet(axis + 4),
                            W::F64Sub,
                        ]);
                    }
                }
                set_frame(linker, code)?;
                return Ok(vec![ValType::F64; 2]);
            }
            Self::SetRect => {
                for slot in 0..=4 {
                    code.push(W::LocalGet(slot));
                }
                code.push(W::Call(virtual_call(RECT2, "setRect", "(DDDD)V", linker)?));
            }
            Self::Points(method, desc) => {
                let pair = desc == "(DDDD)V";
                code.push(W::LocalGet(0));
                for slot in 1..=if pair { 2 } else { 1 } {
                    nonnull(slot, linker, code);
                    let (owner, getters) = if method == "setFrame" && slot == 2 {
                        (Dimension2D, ["getWidth", "getHeight"])
                    } else {
                        (Point2D, ["getX", "getY"])
                    };
                    for name in getters {
                        code.extend([
                            W::LocalGet(slot),
                            W::Call(virtual_call(Builtin::Desktop(owner), name, "()D", linker)?),
                        ]);
                    }
                }
                let owner = if pair {
                    Builtin::Desktop(RectangularShape)
                } else if method == "contains" {
                    Builtin::Desktop(Shape)
                } else {
                    RECT2
                };
                code.push(W::Call(virtual_call(owner, method, desc, linker)?));
            }
            Self::Query(contains) => {
                nonnull(1, linker, code);
                code.push(W::LocalGet(0));
                for i in 0..4 {
                    frame_value(1, i, linker, code)?;
                }
                code.push(W::Call(virtual_call(
                    Builtin::Desktop(Shape),
                    if contains { "contains" } else { "intersects" },
                    "(DDDD)Z",
                    linker,
                )?));
            }
            Self::Region(contains) => {
                for i in 0..4 {
                    frame_value(0, i, linker, code)?;
                    code.push(W::LocalSet(5 + i));
                }
                for slot in [3, 4, 7, 8] {
                    code.extend([
                        W::LocalGet(slot),
                        W::F64Const(0.0.into()),
                        W::F64Le,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::Return,
                        W::End,
                    ]);
                }
                // Touching edges do not intersect. Containment allows coincident edges.
                for i in 0..2 {
                    code.extend([W::LocalGet(1 + i), W::LocalGet(5 + i)]);
                    if contains {
                        code.push(W::F64Ge);
                    } else {
                        code.extend([W::LocalGet(7 + i), W::F64Add, W::F64Lt]);
                    }
                    code.extend([
                        W::LocalGet(1 + i),
                        W::LocalGet(3 + i),
                        W::F64Add,
                        W::LocalGet(5 + i),
                    ]);
                    if contains {
                        code.extend([W::LocalGet(7 + i), W::F64Add, W::F64Le]);
                    } else {
                        code.push(W::F64Gt);
                    }
                    code.push(W::I32And);
                }
                code.push(W::I32And);
                return Ok(vec![ValType::F64; 4]);
            }
            Self::Clone => super::point::clone_shape(class, linker, code)?,
            Self::IntersectsLine => return intersects_line(linker, code),
            Self::Equals => {
                let comparable = if class == linker.classes.load_builtin(OWNER) {
                    linker.classes.load_builtin(RECT2)
                } else { class };
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(comparable)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                for i in 0..fields {
                    frame_value(0, i, linker, code)?;
                    frame_value(1, i, linker, code)?;
                    code.push(W::F64Eq);
                    if i != 0 {
                        code.push(W::I32And);
                    }
                }
            }
            Self::Hash => {
                let bits = static_call(
                    class,
                    Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Double),
                    "doubleToLongBits",
                    "(D)J",
                    linker,
                )?;
                for (i, multiplier) in [1, 37, 43, 47, 53, 59]
                    .into_iter()
                    .take(fields as usize)
                    .enumerate()
                {
                    frame_value(0, i as u32, linker, code)?;
                    code.push(W::Call(bits));
                    if i != 0 {
                        code.extend([W::I64Const(multiplier), W::I64Mul, W::I64Add]);
                    }
                }
                code.extend([
                    W::LocalTee(1),
                    W::I64Const(32),
                    W::I64ShrU,
                    W::LocalGet(1),
                    W::I64Xor,
                    W::I32WrapI64,
                ]);
                return Ok(vec![ValType::I64]);
            }
            Self::Outcode => {
                code.push(W::I32Const(0));
                for axis in 0..2 {
                    frame_value(0, axis, linker, code)?;
                    code.push(W::LocalSet(3));
                    frame_value(0, axis + 2, linker, code)?;
                    code.extend([
                        W::LocalTee(4),
                        W::F64Const(0.0.into()),
                        W::F64Le,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(5 << axis),
                        W::Else,
                        W::LocalGet(1 + axis),
                        W::LocalGet(3),
                        W::F64Lt,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(1 << axis),
                        W::Else,
                        W::I32Const(4 << axis),
                        W::I32Const(0),
                        W::LocalGet(1 + axis),
                        W::LocalGet(3),
                        W::LocalGet(4),
                        W::F64Add,
                        W::F64Gt,
                        W::Select,
                        W::End,
                        W::End,
                        W::I32Or,
                    ]);
                }
                return Ok(vec![ValType::F64; 2]);
            }
            Self::AddPoint => {
                negative_extent(0, linker, code)?;
                code.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::F64Const(0.0.into()),
                    W::F64Const(0.0.into()),
                    W::Call(virtual_call(RECT2, "setRect", "(DDDD)V", linker)?),
                    W::Return,
                    W::End,
                ]);
                code.push(W::LocalGet(0));
                for axis in 0..2 {
                    frame_value(0, axis, linker, code)?;
                    code.extend([W::LocalGet(1 + axis), W::F64Min, W::LocalTee(3 + axis)]);
                }
                for axis in 0..2 {
                    frame_value(0, axis, linker, code)?;
                    frame_value(0, axis + 2, linker, code)?;
                    code.extend([
                        W::F64Add,
                        W::LocalGet(1 + axis),
                        W::F64Max,
                        W::LocalGet(3 + axis),
                        W::F64Sub,
                    ]);
                }
                code.push(W::Call(virtual_call(RECT2, "setRect", "(DDDD)V", linker)?));
                return Ok(vec![ValType::F64; 2]);
            }
            Self::AddRect => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(static_call(class, RECT2, "union", COMBINE, linker)?),
                ]);
            }
            Self::Create(union) => {
                nonnull(1, linker, code);
                let double = linker.builtin_instance(DOUBLE);
                if float || linker.classes.builtin(class) == Some(OWNER) {
                    let test = if float { double } else { class };
                    code.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(HeapType::Concrete(test)),
                        W::If(BlockType::Result(PAYLOAD)),
                        W::StructNewDefault(if float { double } else { class }),
                        W::Else,
                        W::StructNewDefault(if float { class } else { double }),
                        W::End,
                    ]);
                } else {
                    code.push(W::StructNewDefault(double));
                }
                code.extend([
                    W::LocalSet(2),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(static_call(
                        class,
                        RECT2,
                        if union { "union" } else { "intersect" },
                        COMBINE,
                        linker,
                    )?),
                    W::LocalGet(2),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Combine(union) => {
                // Read all input coordinates before mutating a possibly aliased destination.
                for slot in 0..3 {
                    crate::wasm::bytecode::documents::nonnull(slot, linker, code);
                }
                if union {
                    for slot in 0..2 {
                        negative_extent(slot, linker, code)?;
                        code.extend([W::If(BlockType::Empty), W::LocalGet(2)]);
                        for i in 0..4 {
                            frame_value(1 - slot, i, linker, code)?;
                        }
                        set_frame(linker, code)?;
                        code.extend([W::Return, W::End]);
                    }
                }
                code.push(W::LocalGet(2));
                for i in 0..4 {
                    for slot in 0..2 {
                        frame_value(slot, i % 2, linker, code)?;
                        if i >= 2 {
                            frame_value(slot, i, linker, code)?;
                            code.push(W::F64Add);
                        }
                    }
                    code.push(if union == (i < 2) {
                        W::F64Min
                    } else {
                        W::F64Max
                    });
                    if i < 2 {
                        code.push(W::LocalTee(3 + i));
                    } else {
                        code.extend([W::LocalGet(1 + i), W::F64Sub]);
                    }
                }
                set_frame(linker, code)?;
                return Ok(vec![ValType::F64; 2]);
            }
            Self::IntegerFrame => {
                for axis in 0..2 {
                    let start = 1 + axis;
                    let size = start + 2;
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(start),
                        W::F64Floor,
                        W::I32TruncSatF64S,
                        W::LocalTee(5),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: axis,
                        },
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(start),
                        W::F64Const(4294967294.0.into()),
                        W::F64Gt,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(-1),
                        W::Else,
                        W::LocalGet(size),
                        W::F64Const(0.0.into()),
                        W::F64Ge,
                        W::If(BlockType::Result(ValType::F64)),
                        W::LocalGet(size),
                        W::LocalGet(start),
                        W::LocalGet(5),
                        W::F64ConvertI32S,
                        W::F64Sub,
                        W::F64Add,
                        W::F64Ceil,
                        W::Else,
                        W::LocalGet(size),
                        W::F64Floor,
                        W::End,
                        W::I32TruncSatF64S,
                        W::End,
                        W::StructSet {
                            struct_type_index: class,
                            field_index: axis + 2,
                        },
                    ]);
                }
                return Ok(vec![ValType::I32]);
            }
            Self::DefaultReal => {}
            Self::RealSet(single) => {
                for i in 0..fields {
                    code.extend([W::LocalGet(0), cast(class), W::LocalGet(i + 1)]);
                    if float && !single {
                        code.push(W::F32DemoteF64);
                    }
                    code.push(W::StructSet {
                        struct_type_index: class,
                        field_index: i,
                    });
                }
            }
            Self::RealGet(i) => coordinate(i, code),
            Self::RealCopy => {
                for i in 0..4 {
                    get(class, 0, i, code);
                }
                code.push(W::StructNew(linker.builtin_instance(if float {
                    FLOAT
                } else {
                    DOUBLE
                })));
            }
            Self::RealEmpty => {
                for i in [WIDTH, HEIGHT] {
                    coordinate(i, code);
                    code.extend([W::F64Const(0.0.into()), W::F64Le]);
                }
                code.push(W::I32Or);
            }
            Self::RealBounds => {
                let rect = linker.builtin_instance(OWNER);
                for i in [WIDTH, HEIGHT] {
                    frame_value(0, i, linker, code)?;
                    code.extend([W::LocalTee(i + 1), W::F64Const(0.0.into()), W::F64Lt]);
                }
                code.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(rect),
                    W::Return,
                    W::End,
                ]);
                for i in [X, Y] {
                    frame_value(0, i, linker, code)?;
                    code.extend([W::LocalTee(i + 1), W::F64Floor, W::I32TruncSatF64S]);
                }
                for i in [X, Y] {
                    code.extend([
                        W::LocalGet(i + 1),
                        W::LocalGet(i + 3),
                        W::F64Add,
                        W::F64Ceil,
                        W::LocalGet(i + 1),
                        W::F64Floor,
                        W::F64Sub,
                        W::I32TruncSatF64S,
                    ]);
                }
                code.push(W::StructNew(rect));
                return Ok(vec![ValType::F64; 4]);
            }
            Self::RealContains => {
                for origin in [X, Y] {
                    code.push(W::LocalGet(origin + 1));
                    coordinate(origin, code);
                    code.extend([W::F64Ge, W::LocalGet(origin + 1)]);
                    coordinate(origin, code);
                    coordinate(origin + 2, code);
                    code.extend([W::F64Add, W::F64Lt, W::I32And]);
                }
                code.push(W::I32And);
            }
            Self::Abstract => code.push(W::Unreachable),
            Self::Integer(op) => return integer::emit(op, class, linker, code),
            Self::Init(mode) => initialize(class, mode, linker, code),
            Self::Bounds => {
                for index in 0..4 {
                    get(class, 0, index, code);
                }
                code.push(W::StructNew(linker.builtin_instance(OWNER)));
            }
            Self::Coordinate(index) => {
                get(class, 0, index, code);
                code.push(W::F64ConvertI32S);
            }
            Self::Empty => empty(class, 0, code),
            Self::Contains(precise) => contains(class, precise, code),
            Self::Intersects => intersects(class, linker, code),
            Self::Intersection => return Ok(intersection(class, linker, code)),
            Self::SetBounds(object) => set_bounds(class, object, linker, code)?,
            Self::Text => text(class, linker, code)?,
        }
        Ok(Vec::new())
    }
}

pub(super) fn get(class: u32, object: u32, field_index: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(object),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]);
}

fn initialize<R: Read + Seek>(
    class: u32,
    mode: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if mode == 1 {
        require_rect(1, linker, code);
    }
    for field_index in 0..4 {
        code.extend([W::LocalGet(0), cast(class)]);
        match mode {
            1 => get(class, 1, field_index, code),
            2 if field_index >= WIDTH => code.push(W::LocalGet(field_index - 1)),
            4 => code.push(W::LocalGet(field_index + 1)),
            _ => code.push(W::I32Const(0)),
        }
        code.push(W::StructSet {
            struct_type_index: class,
            field_index,
        });
    }
}

fn require_rect<R: Read + Seek>(object: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(object), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NullPointerException),
    ));
    code.push(W::End);
}

fn set_bounds<R: Read + Seek>(
    class: u32,
    object: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(0));
    if object {
        require_rect(1, linker, code);
        for index in 0..4 {
            get(class, 1, index, code);
        }
    } else {
        code.extend((1..=4).map(W::LocalGet));
    }
    let operation = if object { "setBounds" } else { "reshape" };
    code.push(W::Call(virtual_call(OWNER, operation, "(IIII)V", linker)?));
    Ok(())
}

fn empty(class: u32, object: u32, code: &mut Vec<W<'static>>) {
    for index in [WIDTH, HEIGHT] {
        get(class, object, index, code);
        code.extend([W::I32Const(0), W::I32LeS]);
    }
    code.push(W::I32Or);
}

fn contains(class: u32, precise: bool, code: &mut Vec<W<'static>>) {
    empty(class, 0, code);
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
    for (dimension, (coordinate, origin, extent)) in
        [(1, X, WIDTH), (2, Y, HEIGHT)].into_iter().enumerate()
    {
        code.push(W::LocalGet(coordinate));
        if !precise {
            code.push(W::I64ExtendI32S);
        }
        get(class, 0, origin, code);
        code.extend(if precise {
            [W::F64ConvertI32S, W::F64Ge]
        } else {
            [W::I64ExtendI32S, W::I64GeS]
        });
        code.push(W::LocalGet(coordinate));
        if !precise {
            code.push(W::I64ExtendI32S);
        }
        bound(class, 0, origin, extent, precise, code);
        code.extend([if precise { W::F64Lt } else { W::I64LtS }, W::I32And]);
        if dimension != 0 {
            code.push(W::I32And);
        }
    }
}

fn bound(
    class: u32,
    object: u32,
    origin: u32,
    extent: u32,
    precise: bool,
    code: &mut Vec<W<'static>>,
) {
    let widen = if precise {
        W::F64ConvertI32S
    } else {
        W::I64ExtendI32S
    };
    get(class, object, origin, code);
    code.push(widen.clone());
    get(class, object, extent, code);
    code.extend([widen, if precise { W::F64Add } else { W::I64Add }]);
}

fn intersects<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    require_rect(1, linker, code);
    empty(class, 0, code);
    empty(class, 1, code);
    code.extend([
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.push(W::I32Const(1));
    for (origin, extent) in [(X, WIDTH), (Y, HEIGHT)] {
        for object in [0, 1] {
            get(class, object, origin, code);
            code.push(W::I64ExtendI32S);
            bound(class, 1 - object, origin, extent, false, code);
            code.extend([W::I64LtS, W::I32And]);
        }
    }
}

fn intersection<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const TOP_LEFT: [u32; 2] = [2, 3];
    const EXTENT: [u32; 2] = [4, 5];
    const END: u32 = 6;
    require_rect(1, linker, code);
    for ((axis, size), (start, span)) in [(X, WIDTH), (Y, HEIGHT)]
        .into_iter()
        .zip(TOP_LEFT.into_iter().zip(EXTENT))
    {
        get(class, 0, axis, code);
        code.push(W::LocalTee(start));
        get(class, 1, axis, code);
        code.extend([
            W::LocalTee(span),
            W::LocalGet(start),
            W::LocalGet(span),
            W::I32GeS,
            W::Select,
            W::LocalSet(start),
        ]);
        bound(class, 0, axis, size, false, code);
        code.push(W::LocalSet(END));
        bound(class, 1, axis, size, false, code);
        code.extend([
            W::LocalTee(END + 1),
            W::LocalGet(END),
            W::LocalGet(END + 1),
            W::LocalGet(END),
            W::I64LeS,
            W::Select,
            W::LocalGet(start),
            W::I64ExtendI32S,
            W::I64Sub,
            W::LocalSet(END),
            W::I64Const(i64::from(i32::MIN)),
            W::LocalGet(END),
            W::LocalGet(END),
            W::I64Const(i64::from(i32::MIN)),
            W::I64LtS,
            W::Select,
            W::I32WrapI64,
            W::LocalSet(span),
        ]);
    }
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
        W::LocalGet(5),
        W::StructNew(linker.builtin_instance(OWNER)),
    ]);
    vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I64,
        ValType::I64,
    ]
}

fn text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class_name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
    let (descriptor, labels) = match linker.classes.builtin(class) {
        Some(FLOAT) => ("(F)Ljava/lang/String;", ["[x=", ",y=", ",w=", ",h="]),
        Some(DOUBLE) => ("(D)Ljava/lang/String;", ["[x=", ",y=", ",w=", ",h="]),
        _ => (
            "(I)Ljava/lang/String;",
            ["[x=", ",y=", ",width=", ",height="],
        ),
    };
    let number = static_call(class, Builtin::String, "valueOf", descriptor, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_class_function()),
        W::Call(class_name),
    ]);
    for (index, prefix) in labels.into_iter().enumerate() {
        code.push(literal(prefix, linker));
        get(class, 0, index as u32, code);
        code.push(W::Call(number));
    }
    code.extend([
        literal("]", linker),
        W::Call(linker.concatenate_strings(10)),
    ]);
    Ok(())
}

// Like Rectangle, a negative extent contributes no location to a union.
// Zero extents still represent points or lines during accumulation.
fn negative_extent<R: Read + Seek>(
    slot: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for axis in 2..4 {
        frame_value(slot, axis, linker, code)?;
        code.extend([W::F64Const(0.0.into()), W::F64Lt]);
    }
    code.push(W::I32Or);
    Ok(())
}

fn frame_value<R: Read + Seek>(
    slot: u32,
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let getter = [
        "getX",
        "getY",
        "getWidth",
        "getHeight",
        "getArcWidth",
        "getArcHeight",
    ][index as usize];
    code.extend([
        W::LocalGet(slot),
        W::Call(virtual_call(
            if index >= 4 {
                ROUND
            } else {
                Builtin::Desktop(RectangularShape)
            },
            getter,
            "()D",
            linker,
        )?),
    ]);
    Ok(())
}

fn set_frame<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    code.push(W::Call(virtual_call(
        Builtin::Desktop(RectangularShape),
        "setFrame",
        "(DDDD)V",
        linker,
    )?));
    Ok(())
}

// Clip the first endpoint toward the second. A shared outside half-plane
// rejects the segment, while an endpoint on the boundary counts as inside.
fn intersects_line<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FIRST: u32 = 5;
    const LAST: u32 = 6;
    const EDGE: u32 = 7;
    let outcode = virtual_call(RECT2, "outcode", "(DD)I", l)?;
    for (point, flags) in [(3, LAST), (1, FIRST)] {
        if flags == FIRST {
            c.push(W::Loop(BlockType::Empty));
        }
        c.extend([
            W::LocalGet(0),
            W::LocalGet(point),
            W::LocalGet(point + 1),
            W::Call(outcode),
            W::LocalTee(flags),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
        ]);
    }
    c.extend([
        W::LocalGet(FIRST),
        W::LocalGet(LAST),
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(FIRST),
        W::I32Const(5),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    for axis in [X, Y] {
        if axis == Y {
            c.push(W::Else);
        }
        let a = axis + 1;
        let b = 2 - axis;
        frame_value(0, axis, l, c)?;
        c.extend([
            W::LocalSet(EDGE),
            W::LocalGet(FIRST),
            W::I32Const(4 << axis),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(EDGE),
        ]);
        frame_value(0, axis + 2, l, c)?;
        c.extend([
            W::F64Add,
            W::LocalSet(EDGE),
            W::End,
            W::LocalGet(b),
            W::LocalGet(EDGE),
            W::LocalGet(a),
            W::F64Sub,
            W::LocalGet(b + 2),
            W::LocalGet(b),
            W::F64Sub,
            W::F64Mul,
            W::LocalGet(a + 2),
            W::LocalGet(a),
            W::F64Sub,
            W::F64Div,
            W::F64Add,
            W::LocalSet(b),
            W::LocalGet(EDGE),
            W::LocalSet(a),
        ]);
    }
    c.extend([W::End, W::Br(0), W::End, W::Unreachable]);
    Ok(vec![ValType::I32, ValType::I32, ValType::F64])
}
