//! Device-space clips and user-space shape snapshots.
mod cursor;
pub(in crate::wasm::bytecode::desktop) mod flatten;

use super::*;
use crate::wasm::archive_runtime::Import;
use wasm_encoder::RefType;
pub(in crate::wasm::bytecode::desktop) const HANDLE: u32 = 4;
pub(in crate::wasm::bytecode::desktop) const COMPLEX: u32 = 5;

const FLAT: &str = "(Ljava/awt/geom/AffineTransform;D)Ljava/awt/geom/PathIterator;";
const ITERATE: &str = "(Ljava/awt/geom/AffineTransform;)Ljava/awt/geom/PathIterator;";
const SNAPSHOT: &str = "(Ljava/awt/Shape;)Ljava/awt/Shape;";
const RECT: &str = "()Ljava/awt/Rectangle;";
const INTO: &str = "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Flatten(flatten::Op),
    Viewport,
    Current(bool),
    Alias,
    Hit(bool),
    Bounds,
    PreciseBounds,
    Snapshot,
    Iterator(bool, bool),
    Rule,
    Done,
    Next,
    Read(bool),
    Contains,
    Transformed,
    Into,
    Resize(bool),
    Shape(bool),
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode::desktop) fn] class, name, descriptor => Self;
        (AffineTransform,"createTransformedShape","(Ljava/awt/Shape;)Ljava/awt/Shape;")=>Self::Transformed,
        (Shape,"getPathIterator",ITERATE | FLAT)=>Self::Abstract,
        (Rectangle2D,"getPathIterator",ITERATE)=>Self::Iterator(true,false),
        (Rectangle2D,"getPathIterator",FLAT)=>Self::Iterator(true,true),
        (ClipShape,"getPathIterator",ITERATE)=>Self::Iterator(false,false),
        (ClipShape,"getPathIterator",FLAT)=>Self::Iterator(false,true),
        (RectangularShape | Path2D | Area,"getPathIterator",FLAT)=>Self::Flatten(flatten::Op::Shape),
        (FlatteningPathIterator,"<init>","(Ljava/awt/geom/PathIterator;D)V")=>Self::Flatten(flatten::Op::New(false)),
        (FlatteningPathIterator,"<init>","(Ljava/awt/geom/PathIterator;DI)V")=>Self::Flatten(flatten::Op::New(true)),
        (FlatteningPathIterator,"getWindingRule","()I")=>Self::Flatten(flatten::Op::Rule),
        (FlatteningPathIterator,"getFlatness","()D")=>Self::Flatten(flatten::Op::Flatness),
        (FlatteningPathIterator,"getRecursionLimit","()I")=>Self::Flatten(flatten::Op::Limit),
        (FlatteningPathIterator,"next","()V")=>Self::Flatten(flatten::Op::Next),
        (FlatteningPathIterator,"isDone","()Z")=>Self::Flatten(flatten::Op::Done),
        (FlatteningPathIterator,"currentSegment","([D)I" | "([F)I")=>Self::Flatten(flatten::Op::Read(descriptor=="([F)I")),
        (PathCursor,"getWindingRule","()I")=>Self::Rule,
        (PathCursor,"isDone","()Z")=>Self::Done,
        (PathCursor,"next","()V")=>Self::Next,
        (PathCursor,"currentSegment","([D)I")=>Self::Read(false),
        (PathCursor,"currentSegment","([F)I")=>Self::Read(true),
        (PathIterator,"getWindingRule","()I")=>Self::Abstract,
        (PathIterator,"isDone","()Z")=>Self::Abstract,
        (PathIterator,"next","()V")=>Self::Abstract,
        (PathIterator,"currentSegment","([D)I" | "([F)I")=>Self::Abstract,
        (ClipShape,"snapshot",SNAPSHOT)=>Self::Snapshot,
        (Shape,"contains","(DD)Z")=>Self::Abstract,
        (ClipShape,"contains","(DD)Z")=>Self::Contains,
        (ClipShape,"getBounds",RECT)=>Self::Bounds,
        (ClipShape,"getBounds2D","()Ljava/awt/geom/Rectangle2D;")=>Self::PreciseBounds,
        (Graphics,"getClipRect",RECT)=>Self::Alias,
        (Graphics,"hitClip","(IIII)Z")=>Self::Hit(false),
        (SunGraphics2D,"hitClip","(IIII)Z")=>Self::Hit(true),
        (Graphics, "create", "(IIII)Ljava/awt/Graphics;") => Self::Viewport,
        (Graphics, "getClip", "()Ljava/awt/Shape;") => Self::Abstract,
        (Graphics, "getClipBounds", RECT) => Self::Abstract,
        (SunGraphics2D, "getClipBounds", RECT) => Self::Current(false),
        (SunGraphics2D, "getClip", "()Ljava/awt/Shape;") => Self::Current(true),
        (Graphics | SunGraphics2D, "getClipBounds", INTO) => Self::Into,
        (Graphics, "setClip" | "clipRect", "(IIII)V") => Self::Abstract,
        (SunGraphics2D, "setClip", "(IIII)V") => Self::Resize(false),
        (SunGraphics2D, "clipRect", "(IIII)V") => Self::Resize(true),
        (Graphics, "setClip", "(Ljava/awt/Shape;)V") => Self::Abstract,
        (SunGraphics2D, "setClip", "(Ljava/awt/Shape;)V") => Self::Shape(false),
        (Graphics2D,"clip","(Ljava/awt/Shape;)V")=>Self::Abstract,
        (SunGraphics2D,"clip","(Ljava/awt/Shape;)V")=>Self::Shape(true),
    }

    pub(in crate::wasm::bytecode::desktop) fn access(self) -> u16 {
        if matches!(self, Self::Snapshot) {
            return PUBLIC | STATIC;
        }
        PUBLIC
            | if matches!(self, Self::Abstract) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(in crate::wasm::bytecode::desktop) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Flatten(op) => return op.emit(class, linker, code),
            Self::Alias => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(GRAPHICS, "getClipBounds", RECT, linker)?),
            ]),
            Self::Hit(surface) => return hit(class, surface, linker, code),
            Self::Viewport => return viewport(linker, code),
            Self::Current(shape) => return Ok(current(class, shape, linker, code)),
            Self::Iterator(rect, flat) => cursor::create(class, rect, flat, linker, code)?,
            Self::Rule => rectangle::get(class, 0, 1, code),
            Self::Done => cursor::done(class, code),
            Self::Next => cursor::next(class, code),
            Self::Read(float) => return cursor::read(class, float, linker, code),
            Self::Snapshot => return snapshot(linker, code),
            Self::PreciseBounds => {
                rectangle::get(class, 0, HANDLE, code);
                code.extend([
                    W::RefAsNonNull,
                    W::Call(linker.import(Import::GraphicsPreciseBounds)),
                    W::StructNew(linker.builtin_instance(rectangle::DOUBLE)),
                ]);
            }
            Self::Bounds => {
                for i in 0..4 {
                    rectangle::get(class, 0, i, code)
                }
                code.push(W::StructNew(linker.builtin_instance(rectangle::OWNER)));
            }
            Self::Transformed => return transformed(class, linker, code),
            Self::Contains => {
                rectangle::get(class, 0, HANDLE, code);
                code.extend([
                    W::RefAsNonNull,
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(linker.import(Import::GraphicsContains)),
                ]);
            }
            Self::Into => return into(linker, code),
            Self::Resize(intersect) => return resize(class, intersect, linker, code),
            Self::Shape(intersect) => shape(class, intersect, linker, code)?,
        }
        Ok(Vec::new())
    }
}

fn viewport<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let create = virtual_call(GRAPHICS, "create", CREATE, linker)?;
    let translate = virtual_call(GRAPHICS, "translate", "(II)V", linker)?;
    let clip = virtual_call(GRAPHICS, "clipRect", "(IIII)V", linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(create),
        W::LocalTee(5),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(5),
        W::Return,
        W::End,
        W::LocalGet(5),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(translate),
        W::LocalGet(5),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(3),
        W::LocalGet(4),
        W::Call(clip),
        W::LocalGet(5),
    ]);
    Ok(vec![PAYLOAD])
}

fn current<R: Read + Seek>(
    class: u32,
    shape: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let rect = linker.builtin_instance(rectangle::OWNER);
    get(class, CLIP, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    let clip = linker.classes.load_builtin(Builtin::Desktop(DeviceClip));
    if shape {
        // Preserve the actual path when the returned shape is passed back to setClip.
        rectangle::get(clip, 1, COMPLEX, code);
        get(class, RASTER_TRANSFORM, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32Or,
            W::If(BlockType::Empty),
            W::RefNull(RefType::EXTERNREF.heap_type),
        ]);
        rectangle::get(clip, 1, HANDLE, code);
        code.push(W::RefAsNonNull);
        transform(class, code);
        code.extend([
            W::I32Const(1),
            W::Call(linker.import(Import::GraphicsClipPath)),
            W::StructNew(linker.builtin_instance(Builtin::Desktop(ClipShape))),
            W::Return,
            W::End,
        ]);
    }
    rectangle::get(clip, 1, HANDLE, code);
    code.push(W::RefAsNonNull);
    transform(class, code);
    code.extend([
        W::Call(linker.import(Import::GraphicsClipBounds)),
        W::StructNew(rect),
    ]);
    vec![PAYLOAD]
}

fn into<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let get_clip = virtual_call(GRAPHICS, "getClipBounds", RECT, linker)?;
    let set_bounds = virtual_call(rectangle::OWNER, "setBounds", rectangle::COPY_INTO, linker)?;
    code.extend([W::LocalGet(0), W::Call(get_clip), W::LocalSet(2)]);
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    let error = linker.exception(Builtin::NullPointerException);
    code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(error, literal("null rectangle parameter", linker), code);
    code.push(W::End);
    let release = linker.classes.target_release();
    if release >= 17 {
        let parameter = if release == 17 { "<parameter1>" } else { "r" };
        let message = format!(
            r#"Cannot invoke "java.awt.Rectangle.setBounds(java.awt.Rectangle)" because "{parameter}" is null"#
        );
        exceptions::throw_new_with_message(error, literal(&message, linker), code);
    } else {
        code.extend(exceptions::throw_new(error));
    }
    code.extend([
        W::End,
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(set_bounds),
        W::End,
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD])
}

fn resize<R: Read + Seek>(
    class: u32,
    intersect: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    update(class, intersect, false, linker, code)?;
    Ok(vec![])
}

fn shape<R: Read + Seek>(
    class: u32,
    intersect: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    if !intersect {
        set(class, CLIP, [W::LocalGet(1)], code);
    }
    code.extend([W::Return, W::End]);
    update(class, intersect, true, linker, code)
}

fn transform(class: u32, code: &mut Vec<W<'static>>) {
    for i in [RASTER_TRANSFORM, TRANSLATE_X, TRANSLATE_Y] {
        get(class, i, code)
    }
}

fn update<R: Read + Seek>(
    class: u32,
    intersect: bool,
    object: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let clip = linker.builtin_instance(Builtin::Desktop(DeviceClip));
    let rect = linker.classes.load_builtin(rectangle::OWNER);
    let mut value = Vec::new();
    if intersect {
        get(class, CLIP, &mut value);
        value.extend([
            W::RefIsNull,
            W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
            W::RefNull(RefType::EXTERNREF.heap_type),
            W::Else,
        ]);
        get(class, CLIP, &mut value);
        value.extend([
            W::RefCastNonNull(HeapType::Concrete(clip)),
            W::StructGet {
                struct_type_index: clip,
                field_index: HANDLE,
            },
            W::End,
        ]);
    } else {
        value.push(W::RefNull(RefType::EXTERNREF.heap_type))
    }
    let old = std::mem::take(&mut value);
    if object {
        let path = linker.classes.load_builtin(Builtin::Desktop(ClipShape));

        value.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(rect)),
            W::I32Eqz,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        value.extend(old.iter().cloned());
        path_handle(path, linker, &mut value)?;
        transform(class, &mut value);
        value.extend([
            W::I32Const(0),
            W::Call(linker.import(Import::GraphicsClipPath)),
            W::StructNew(clip),
            W::Else,
        ]);
    }
    // Java 8 encloses transformed rectangles, including integer ones.
    // Retain the integer path when no raster transform is present.
    let legacy = linker.classes.target_release() == 8;
    if legacy {
        get(class, RASTER_TRANSFORM, &mut value);
        value.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Result(PAYLOAD))]);
        value.extend(old.iter().cloned());
        for i in 0..4 {
            if object {
                rectangle::get(rect, 1, i, &mut value)
            } else {
                value.push(W::LocalGet(i + 1))
            }
            value.push(W::F64ConvertI32S);
        }
        value.extend([
            W::I32Const(1),
            W::Call(linker.import(Import::GraphicsRectanglePath)),
        ]);
        transform(class, &mut value);
        value.extend([
            W::I32Const(0),
            W::Call(linker.import(Import::GraphicsClipPath)),
            W::StructNew(clip),
            W::Else,
        ]);
    }
    value.extend(old);
    transform(class, &mut value);
    for i in 0..4 {
        if object {
            rectangle::get(rect, 1, i, &mut value)
        } else {
            value.push(W::LocalGet(i + 1))
        }
    }
    value.extend([
        W::Call(linker.import(Import::GraphicsClip)),
        W::StructNew(clip),
    ]);
    if legacy {
        value.push(W::End);
    }
    if object {
        value.push(W::End)
    }
    set(class, CLIP, value, code);
    Ok(())
}

// Leave a non-null host path on the stack. Integer rectangles stay on
// their existing direct drawing and clipping paths.
pub(super) fn path_handle<R: Read + Seek>(
    path: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let rect = linker.classes.load_builtin(Builtin::Desktop(Rectangle2D));
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(path)),
        W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
    ]);
    rectangle::get(path, 1, HANDLE, code);
    code.extend([
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(rect)),
        W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
    ]);
    for name in ["getX", "getY", "getWidth", "getHeight"] {
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Desktop(RectangularShape),
                name,
                "()D",
                linker,
            )?),
        ]);
    }
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release() == 8)),
        W::Call(linker.import(Import::GraphicsRectanglePath)),
        W::Else,
        W::LocalGet(1),
        W::Call(static_call(
            path,
            Builtin::Desktop(ClipShape),
            "snapshot",
            SNAPSHOT,
            linker,
        )?),
        W::RefCastNonNull(HeapType::Concrete(path)),
        W::StructGet {
            struct_type_index: path,
            field_index: HANDLE,
        },
        W::End,
        W::End,
        W::RefAsNonNull,
    ]);
    Ok(())
}

fn transformed<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let path = linker.builtin_instance(Builtin::Desktop(ClipShape));
    let rect = linker.classes.load_builtin(rectangle::OWNER);
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    for i in 0..6 {
        rectangle::get(class, 0, i, code)
    }
    code.extend([
        W::Call(linker.import(Import::GraphicsTransform)),
        W::LocalSet(4),
        W::LocalSet(3),
        W::LocalSet(2),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(rect)),
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(RefType::EXTERNREF.heap_type),
    ]);
    path_handle(path, linker, code)?;
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
        W::I32Const(0),
        W::Call(linker.import(Import::GraphicsClipPath)),
        W::StructNew(path),
        W::Else,
    ]);

    code.extend([
        W::RefNull(RefType::EXTERNREF.heap_type),
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
    ]);
    for i in 0..4 {
        rectangle::get(rect, 1, i, code)
    }
    code.extend([
        W::Call(linker.import(Import::GraphicsClip)),
        W::StructNew(path),
        W::End,
    ]);
    Ok(vec![
        ValType::Ref(RefType::EXTERNREF),
        ValType::I32,
        ValType::I32,
    ])
}

// SunGraphics2D uses a conservative bounds test against the drawable
// surface, even when the actual clip is a polygon.
fn hit<R: Read + Seek>(
    class: u32,
    surface: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let rect = linker.builtin_instance(rectangle::OWNER);
    let intersects = virtual_call(
        rectangle::OWNER,
        "intersects",
        "(Ljava/awt/Rectangle;)Z",
        linker,
    )?;
    if !surface {
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(GRAPHICS, "getClipBounds", RECT, linker)?),
            W::LocalTee(5),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(5),
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::LocalGet(4),
            W::StructNew(rect),
            W::Call(intersects),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    get(class, TARGET, code);
    code.extend([
        W::LocalTee(5),
        W::RefIsNull,
        W::LocalGet(3),
        W::I32Const(0),
        W::I32LeS,
        W::I32Or,
        W::LocalGet(4),
        W::I32Const(0),
        W::I32LeS,
        W::I32Or,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    let image = linker.classes.load_builtin(Builtin::Desktop(BufferedImage));
    code.extend([W::I32Const(0), W::I32Const(0)]);
    for axis in 0..2 {
        rectangle::get(image, 5, axis, code)
    }
    code.extend([W::StructNew(rect), W::LocalSet(5)]);
    get(class, CLIP, code);
    code.extend([
        W::LocalTee(6),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(5),
        W::LocalGet(6),
        W::Call(virtual_call(
            rectangle::OWNER,
            "intersection",
            rectangle::INTERSECTION,
            linker,
        )?),
        W::LocalSet(5),
        W::End,
        W::LocalGet(5),
    ]);
    get(class, RASTER_TRANSFORM, code);
    code.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
    for (local, offset) in [(1, TRANSLATE_X), (2, TRANSLATE_Y)] {
        code.push(W::LocalGet(local));
        get(class, offset, code);
        code.push(W::I32Add);
    }
    code.extend([W::LocalGet(3), W::LocalGet(4), W::StructNew(rect), W::Else]);
    get(class, RASTER_TRANSFORM, code);
    code.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
        W::Call(linker.import(Import::GraphicsBounds)),
        W::StructNew(rect),
        W::End,
        W::Call(intersects),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD])
}

// Invoke Java's iterator once and reuse the coordinate buffer for every
// segment. All subsequent rendering and transforms operate on this snapshot.
fn snapshot<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iterator = Builtin::Desktop(PathIterator);
    let coords = linker.classes.load("[D")?;
    let (cursor, buffer, builder) = (1, 2, 3);
    code.extend([
        W::LocalGet(0),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::Call(virtual_call(
            Builtin::Desktop(Shape),
            "getPathIterator",
            ITERATE,
            linker,
        )?),
        W::LocalTee(cursor),
        W::Call(virtual_call(iterator, "getWindingRule", "()I", linker)?),
        W::I32Const(i32::from(linker.classes.target_release() >= 21)),
        W::Call(linker.import(Import::GraphicsBeginPath)),
        W::LocalSet(builder),
        W::I32Const(6),
        W::ArrayNewDefault(coords),
        W::LocalSet(buffer),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(virtual_call(iterator, "isDone", "()Z", linker)?),
        W::BrIf(1),
        W::LocalGet(builder),
        W::RefAsNonNull,
        W::LocalGet(cursor),
        W::LocalGet(buffer),
        W::Call(virtual_call(iterator, "currentSegment", "([D)I", linker)?),
    ]);
    for i in 0..6 {
        code.extend([
            W::LocalGet(buffer),
            W::RefCastNonNull(HeapType::Concrete(coords)),
            W::I32Const(i),
            W::ArrayGet(coords),
        ]);
    }
    code.extend([
        W::Call(linker.import(Import::GraphicsAddSegment)),
        W::LocalGet(cursor),
        W::Call(virtual_call(iterator, "next", "()V", linker)?),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(builder),
        W::RefAsNonNull,
        W::Call(linker.import(Import::GraphicsFinishPath)),
        // A flattened shape can be the only allocation of ClipShape.
        // Register it for virtual getPathIterator dispatch.
        W::StructNew(linker.builtin_instance(Builtin::Desktop(ClipShape))),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::Ref(RefType::EXTERNREF)])
}
