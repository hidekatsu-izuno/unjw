//! Graphics2D image sources and transforms. Temporary drawing contexts
//! preserve the original clip, composite and transform across callbacks.
use super::*;
use crate::wasm::bytecode::{
    NIL, collections,
    documents::{cast, nonnull},
    renderable::Class as Render,
};
use W::*;

pub(super) const AFFINE_IMAGE: &str =
    "(Ljava/awt/Image;Ljava/awt/geom/AffineTransform;Ljava/awt/image/ImageObserver;)Z";
pub(super) const FILTER_IMAGE: &str =
    "(Ljava/awt/image/BufferedImage;Ljava/awt/image/BufferedImageOp;II)V";
pub(super) const RENDER_IMAGE: &str =
    "(Ljava/awt/image/RenderedImage;Ljava/awt/geom/AffineTransform;)V";
pub(super) const RENDERABLE_IMAGE: &str =
    "(Ljava/awt/image/renderable/RenderableImage;Ljava/awt/geom/AffineTransform;)V";
const DRAW: &str = "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z";
const MATRIX: &str = "(Ljava/awt/geom/AffineTransform;)V";
const GET_MATRIX: &str = "()Ljava/awt/geom/AffineTransform;";
const G2: Builtin = Builtin::Desktop(Graphics2D);
const TX: Builtin = Builtin::Desktop(AffineTransform);
const IMAGE: Builtin = Builtin::Desktop(BufferedImage);
const RENDERED: Builtin = Builtin::Desktop(RenderedImage);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Affine,
    Filter,
    Rendered,
    Renderable,
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty)]);
        if matches!(self, Self::Affine) {
            c.push(I32Const(1));
        }
        c.extend([Return, End]);
        match self {
            Self::Renderable => return renderable(class, l, c),
            Self::Filter => return filter(class, l, c),
            _ => {}
        }
        // Use a copy so both normal and exceptional exits leave the caller unchanged.
        c.extend([
            LocalGet(0),
            Call(virtual_call(GRAPHICS, "create", CREATE, l)?),
            LocalSet(0),
            LocalGet(2),
            RefIsNull,
            I32Eqz,
            If(BlockType::Empty),
            LocalGet(0),
            LocalGet(2),
            Call(virtual_call(G2, "transform", MATRIX, l)?),
            End,
        ]);
        match self {
            Self::Affine => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(3),
                    Call(virtual_call(GRAPHICS, "drawImage", DRAW, l)?),
                ]);
                Ok(vec![])
            }
            Self::Rendered => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(IMAGE))),
                    I32Eqz,
                    If(BlockType::Empty),
                ]);
                snapshot(class, l, c)?;
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(6),
                    LocalGet(7),
                    NIL,
                    Call(virtual_call(GRAPHICS, "drawImage", DRAW, l)?),
                    Drop,
                ]);
                Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
            }
            _ => unreachable!(),
        }
    }
}

fn filter<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let op = Builtin::Desktop(AffineTransformOp);
    // An affine operation transforms into the destination, including negative
    // coordinates that would be clipped in a zero-based intermediate image.
    c.extend([
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(op))),
        If(BlockType::Empty),
        LocalGet(0),
        Call(virtual_call(GRAPHICS, "create", CREATE, l)?),
        LocalTee(0),
        LocalGet(3),
        LocalGet(4),
        Call(virtual_call(GRAPHICS, "translate", "(II)V", l)?),
        LocalGet(0),
        cast(class),
    ]);
    get(class, OPTIONS, c);
    c.extend([I32Const(!24),I32And,LocalGet(2),Call(virtual_call(op,"getInterpolationType","()I",l)?),I32Const(1),I32Sub,I32Const(8),I32Mul,I32Or,StructSet{struct_type_index:class,field_index:OPTIONS},
        LocalGet(0),LocalGet(1),LocalGet(2),Call(virtual_call(op,"getTransform",GET_MATRIX,l)?),NIL,Call(virtual_call(G2,"drawImage",AFFINE_IMAGE,l)?),Drop,Return,End,
        LocalGet(2),RefIsNull,I32Eqz,If(BlockType::Empty),
        LocalGet(2),LocalGet(1),NIL,Call(virtual_call(Builtin::Desktop(BufferedImageOp),"filter","(Ljava/awt/image/BufferedImage;Ljava/awt/image/BufferedImage;)Ljava/awt/image/BufferedImage;",l)?),LocalSet(1),End,
        LocalGet(0),LocalGet(1),LocalGet(3),LocalGet(4),NIL,Call(virtual_call(GRAPHICS,"drawImage",DRAW,l)?),Drop]);
    Ok(vec![])
}

// General RenderedImages can have a non-zero raster origin. Preserve that
// offset for drawing while giving the BufferedImage a zero-based raster.
fn snapshot<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let raster = Builtin::Desktop(Raster);
    let writable = Builtin::Desktop(WritableRaster);
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            RENDERED,
            "getData",
            "()Ljava/awt/image/Raster;",
            l,
        )?),
        LocalSet(3),
    ]);
    nonnull(3, l, c);
    for (i, name) in [(6, "getMinX"), (7, "getMinY")] {
        c.extend([
            LocalGet(3),
            Call(virtual_call(raster, name, "()I", l)?),
            LocalSet(i),
        ]);
    }
    c.extend([
        LocalGet(3),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(writable))),
        If(BlockType::Empty),
        LocalGet(3),
        I32Const(0),
        I32Const(0),
        Call(virtual_call(
            writable,
            "createWritableTranslatedChild",
            "(II)Ljava/awt/image/WritableRaster;",
            l,
        )?),
        LocalSet(4),
        Else,
        LocalGet(3),
        Call(virtual_call(
            raster,
            "createCompatibleWritableRaster",
            "()Ljava/awt/image/WritableRaster;",
            l,
        )?),
        LocalTee(4),
        I32Const(0),
        LocalGet(6),
        I32Sub,
        I32Const(0),
        LocalGet(7),
        I32Sub,
        LocalGet(3),
        Call(virtual_call(
            writable,
            "setRect",
            "(IILjava/awt/image/Raster;)V",
            l,
        )?),
        End,
        LocalGet(1),
        Call(virtual_call(
            RENDERED,
            "getColorModel",
            "()Ljava/awt/image/ColorModel;",
            l,
        )?),
        LocalSet(5),
    ]);
    nonnull(5, l, c);
    let (image, init) = collections::constructor(
        class,
        IMAGE,
        "(Ljava/awt/image/ColorModel;Ljava/awt/image/WritableRaster;ZLjava/util/Hashtable;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(image),
        LocalTee(1),
        LocalGet(5),
        LocalGet(4),
        LocalGet(5),
        Call(virtual_call(
            Builtin::Desktop(ColorModel),
            "isAlphaPremultiplied",
            "()Z",
            l,
        )?),
        NIL,
        Call(init),
    ]);
    Ok(())
}

fn renderable<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(2, l, c);
    let (context, init) =
        collections::constructor(class, Builtin::Renderable(Render::Context), MATRIX, l)?;
    // Ask the producer for device-space pixels, then cancel the graphics
    // transform when drawing those pixels. A singular transform has no inverse.
    // RenderContext maps image -> user -> device, including when the
    // graphics transform is singular. Never mutate the caller's transform.
    transform::copy(class, false, l, c);
    c.extend([
        LocalSet(3),
        LocalGet(2),
        Call(virtual_call(TX, "clone", "()Ljava/lang/Object;", l)?),
        LocalTee(4),
        LocalGet(3),
        Call(virtual_call(TX, "preConcatenate", MATRIX, l)?),
        LocalGet(3),
        Call(virtual_call(TX, "getDeterminant", "()D", l)?),
        F64Abs,
        F64Const(f64::MIN_POSITIVE.into()),
        F64Lt,
        If(BlockType::Empty),
    ]);
    affine::identity(l, c);
    c.extend([
        LocalSet(3),
        Else,
        LocalGet(3),
        Call(virtual_call(TX, "createInverse", GET_MATRIX, l)?),
        LocalSet(3),
        End,
        StructNewDefault(context),
        LocalTee(5),
        LocalGet(4),
        Call(init),
        LocalGet(0),
        LocalGet(1),
        LocalGet(5),
        Call(virtual_call(
            Builtin::Renderable(Render::Image),
            "createRendering",
            "(Ljava/awt/image/renderable/RenderContext;)Ljava/awt/image/RenderedImage;",
            l,
        )?),
        LocalGet(3),
        Call(virtual_call(G2, "drawRenderedImage", RENDER_IMAGE, l)?),
    ]);
    Ok(vec![PAYLOAD; 3])
}
