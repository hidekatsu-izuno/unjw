//! Non-solid paints share one context per draw. The rasterizer supplies device
//! coordinates and coverage, while the PaintContext supplies the source color.
use super::*;
use crate::wasm::bytecode::documents::field;

const CONTEXT: Builtin = Builtin::Desktop(PaintContext);

pub(super) struct Pattern {
    target: u32,
    direct: u32,
    ctx: u32,
    model: u32,
    row: u32,
    element: u32,
    index: u32,
    count: u32,
}

impl Pattern {
    pub(super) const LOCALS: [ValType; 7] = [
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ];

    pub(super) fn begin<R: Read + Seek>(
        class: u32,
        method: Method,
        target: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Self> {
        let image = linker.classes.load_builtin(Builtin::Desktop(BufferedImage));
        let [ctx, model, row, element, index, count] = [9, 10, 11, 12, 13, 14].map(|o| target + o);
        get(class, PATTERN, code);
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        get(class, PATTERN, code);
        let cm = "()Ljava/awt/image/ColorModel;";
        code.extend([
            W::LocalGet(target),
            W::Call(virtual_call(
                Builtin::Desktop(BufferedImage),
                "getColorModel",
                cm,
                linker,
            )?),
        ]);
        for user in [false, true] {
            if user
                && matches!(
                    method,
                    Method::Fill(_) | Method::Outline | Method::Oval(_) | Method::Curve(_)
                )
            {
                code.extend((1..=4).map(W::LocalGet));
            } else {
                code.extend([W::I32Const(0), W::I32Const(0)]);
                field(image, 0, target, code);
                field(image, 1, target, code);
            }
            code.push(W::StructNew(linker.builtin_instance(rectangle::OWNER)));
        }
        transform::copy(class, false, linker, code);
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(
                Builtin::Desktop(Graphics2D),
                "getRenderingHints",
                "()Ljava/awt/RenderingHints;",
                linker,
            )?),
            W::Call(virtual_call(
                Builtin::Desktop(Paint),
                "createContext",
                PAINT_CONTEXT,
                linker,
            )?),
            W::LocalTee(ctx),
            W::Call(virtual_call(CONTEXT, "getColorModel", cm, linker)?),
            W::LocalSet(model),
        ]);
        let direct = target + 15;
        raw_copy(class, target, model, linker, code)?;
        code.extend([W::LocalSet(direct), W::End]);

        Ok(Self {
            target, direct, ctx,
            model,
            row,
            element,
            index,
            count,
        })
    }

    pub(super) fn begin_span<R: Read + Seek>(
        &self,
        x: u32,
        y: u32,
        len: u32,
        rgb: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let Self {
            target, direct, ctx,
            model,
            row,
            element,
            index,
            count,
        } = *self;
        // Sample one raster per coverage span. Solid colors keep the bulk draw.
        code.extend([
            W::LocalGet(ctx),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(ctx),
            W::LocalGet(x),
            W::LocalGet(y),
            W::LocalGet(len),
            W::I32Const(1),
            W::Call(virtual_call(
                CONTEXT,
                "getRaster",
                "(IIII)Ljava/awt/image/Raster;",
                linker,
            )?),
            W::LocalSet(row),
            W::LocalGet(len),
            W::LocalSet(count),
            W::I32Const(1),
            W::LocalSet(len),
            W::I32Const(0),
            W::LocalSet(index),
            W::End,
            W::Loop(BlockType::Empty),
            W::Block(BlockType::Empty),
            W::LocalGet(ctx),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(row),
            W::LocalGet(index),
            W::I32Const(0),
            W::LocalGet(element),
            W::Call(virtual_call(
                Builtin::Desktop(Raster),
                "getDataElements",
                "(IILjava/lang/Object;)Ljava/lang/Object;",
                linker,
            )?),
            W::LocalSet(element),
            W::LocalGet(direct), W::LocalGet(target + 8), W::I32Const(255), W::I32Eq, W::I32And,
            W::If(BlockType::Empty),
        ]);
        raster(target, linker, code)?;
        code.extend([
            W::LocalGet(x), W::LocalGet(y), W::LocalGet(element),
            W::Call(virtual_call(Builtin::Desktop(WritableRaster), "setDataElements",
                "(IILjava/lang/Object;)V", linker)?),
            W::Br(2), W::End,
            W::LocalGet(model), W::LocalGet(element),
            W::Call(virtual_call(
                Builtin::Desktop(ColorModel),
                "getRGB",
                "(Ljava/lang/Object;)I",
                linker,
            )?),
            W::LocalSet(rgb),
            W::End,
        ]);

        Ok(())
    }

    pub(super) fn end_span(&self, x: u32, code: &mut Vec<W<'static>>) {
        let Self { index, count, .. } = *self;
        code.extend([
            W::End,
            W::LocalGet(x),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(x),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(index),
            W::LocalGet(count),
            W::I32LtS,
            W::BrIf(0),
            W::End,
        ]);
    }

    pub(super) fn dispose<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let ctx = self.ctx;
        code.extend([
            W::LocalGet(ctx),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(ctx),
            W::Call(virtual_call(CONTEXT, "dispose", "()V", linker)?),
            W::End,
        ]);

        Ok(())
    }
}

// Converting opaque CMYK samples to sRGB and back discards the black
// channel. Identical models can transfer the original elements directly
// when neither blending nor clipping changes the result.
pub(super) fn raw_copy<R: Read + Seek>(
    class: u32, target: u32, model: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<()> {
    use W::*;
    let image = Builtin::Desktop(BufferedImage);
    get(class, CLIP, code);
    code.push(RefIsNull);
    get(class, MODE, code);
    code.push(I32Eqz);
    for rule in [2, 3] {
        get(class, MODE, code);
        code.extend([I32Const((rule << 16) | 0xff00), I32Eq, I32Or]);
    }
    code.extend([I32And, LocalGet(target), Call(virtual_call(image, "getColorModel",
        "()Ljava/awt/image/ColorModel;", linker)?), LocalGet(model), RefEq, I32And,
        If(BlockType::Result(ValType::I32)), LocalGet(model),
        Call(virtual_call(Builtin::Desktop(ColorModel), "getNumColorComponents", "()I", linker)?),
        I32Const(4), I32Eq, LocalGet(model),
        Call(virtual_call(Builtin::Desktop(ColorModel), "hasAlpha", "()Z", linker)?),
        I32Eqz, I32And, Else, I32Const(0), End]);
    Ok(())
}

pub(super) fn raster<R: Read + Seek>(owner: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    code.extend([W::LocalGet(owner), W::Call(virtual_call(Builtin::Desktop(BufferedImage),
        "getRaster", "()Ljava/awt/image/WritableRaster;", linker)?)]);
    Ok(())
}
