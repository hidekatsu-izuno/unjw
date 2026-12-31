// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.*;
import java.awt.geom.*;
import java.awt.image.*;
import java.awt.image.renderable.*;
import java.util.Vector;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImagePipelineTest {
    private final BufferedImage image = new BufferedImage(4, 3, BufferedImage.TYPE_BYTE_GRAY);
    private final WritableRaster raster = image.getRaster();
    private final Point pixel = new Point(2, 1);

    @Test
    void operationsAllocateCompatibleDestinationsAndPreserveCoordinates() {
        var scale = new AffineTransformOp(AffineTransform.getScaleInstance(2, 3), AffineTransformOp.TYPE_NEAREST_NEIGHBOR);
        assertEquals(new Rectangle(8, 9), scale.getBounds2D(raster));
        assertEquals(new Rectangle(8, 9), scale.createCompatibleDestRaster(raster).getBounds());
        var kernel = new Kernel(1, 1, new float[]{1});
        var convolution = new ConvolveOp(kernel);
        assertEquals(raster.getBounds(), convolution.createCompatibleDestRaster(raster).getBounds());
        assertEquals(raster.getBounds(), convolution.getBounds2D(image));
        assertEquals(raster.getBounds(), convolution.getBounds2D(raster));
        assertEquals(pixel, convolution.getPoint2D(pixel, null));
        var rescale = new RescaleOp(2, 1, null);
        assertEquals(raster.getBounds(), rescale.getBounds2D(image));
        assertEquals(raster.getBounds(), rescale.getBounds2D(raster));
        assertEquals(raster.getBounds(), rescale.createCompatibleDestRaster(raster).getBounds());
        assertEquals(image.getColorModel(), rescale.createCompatibleDestImage(image, null).getColorModel());
        raster.setSample(2, 1, 0, 20);
        assertEquals(41, rescale.filter(raster, null).getSample(2, 1, 0));
    }

    @Test
    void lookupAndBandOperationsTransformActualSamples() {
        var table = new ShortLookupTable(1, new short[]{11, 12, 13});
        assertArrayEquals(new short[]{11, 12, 13}, table.getTable()[0]);
        assertArrayEquals(new int[]{13, 11}, table.lookupPixel(new int[]{3, 1}, null));
        var lookup = new LookupOp(table, null);
        assertEquals(raster.getBounds(), lookup.getBounds2D(image));
        assertEquals(raster.getBounds(), lookup.getBounds2D(raster));
        assertEquals(raster.getBounds(), lookup.createCompatibleDestRaster(raster).getBounds());
        var target = lookup.createCompatibleDestImage(image, null);
        assertEquals(16, target.getColorModel().getPixelSize());
        assertSame(image.getColorModel().getColorSpace(), target.getColorModel().getColorSpace());
        assertEquals(pixel, lookup.getPoint2D(pixel, null));
        var mix = new BandCombineOp(new float[][]{{2, 5}}, null);
        assertEquals(raster.getBounds(), mix.getBounds2D(raster));
        assertEquals(pixel, mix.getPoint2D(pixel, null));
        assertNull(mix.getRenderingHints());
        raster.setSample(1, 2, 0, 10);
        var output = mix.createCompatibleDestRaster(raster);
        assertSame(output, mix.filter(raster, output));
        assertEquals(25, output.getSample(1, 2, 0));
        assertEquals(10, raster.getSample(1, 2, 0));
    }

    @Test
    void packedSamplesKeepNeighboringBitsIntact() {
        var packed = new MultiPixelPackedSampleModel(DataBuffer.TYPE_BYTE, 4, 2, 2);
        var data = packed.createDataBuffer();
        packed.setDataElements(0, 0, new byte[]{3}, data);
        packed.setPixel(1, 0, new int[]{2}, data);
        assertEquals(0xe0, data.getElem(0));
        assertEquals(packed.hashCode(), new MultiPixelPackedSampleModel(DataBuffer.TYPE_BYTE, 4, 2, 2).hashCode());
        int[] masks = {0xff00, 0xff};
        var single = new SinglePixelPackedSampleModel(DataBuffer.TYPE_INT, 2, 2, masks);
        var pixels = single.createDataBuffer();
        single.setDataElements(0, 0, new int[]{0x1020}, pixels);
        single.setPixel(1, 0, new int[]{3, 4}, pixels);
        single.setPixels(0, 1, 2, 1, new int[]{1, 2, 3, 4}, pixels);
        single.setSample(0, 1, 1, 7, pixels);
        single.setSamples(0, 0, 2, 1, 0, new int[]{8, 9}, pixels);
        assertArrayEquals(new int[]{0x820, 0x904, 0x107, 0x304}, ((DataBufferInt) pixels).getData());
        assertEquals(single.hashCode(), new SinglePixelPackedSampleModel(DataBuffer.TYPE_INT, 2, 2, masks).hashCode());
    }

    @Test
    void interleavedAndBandedModelsStoreTheSamePixelInDifferentLayouts() {
        var banded = new BandedSampleModel(DataBuffer.TYPE_INT, 2, 1, 2);
        var banks = banded.createDataBuffer();
        banded.setDataElements(0, 0, new int[]{1, 2}, banks);
        banded.setPixel(1, 0, new int[]{3, 4}, banks);
        banded.setSample(0, 0, 0, 7, banks);
        banded.setSample(1, 0, 1, 8.25d, banks);
        assertArrayEquals(new int[]{7, 3}, ((DataBufferInt) banks).getData(0));
        assertArrayEquals(new int[]{2, 8}, ((DataBufferInt) banks).getData(1));
        assertEquals(banded.hashCode(), new BandedSampleModel(DataBuffer.TYPE_INT, 2, 1, 2).hashCode());
        ComponentSampleModel model = new PixelInterleavedSampleModel(DataBuffer.TYPE_BYTE, 2, 1, 2, 4, new int[]{0, 1});
        var bytes = model.createDataBuffer();
        model.setPixels(0, 0, 2, 1, new int[]{1, 2, 3, 4}, bytes);
        model.setDataElements(0, 0, new byte[]{6, 2}, bytes);
        model.setSample(0, 0, 0, 7, bytes);
        model.setSample(1, 0, 1, 8.25d, bytes);
        model.setSamples(0, 0, 2, 1, 1, new int[]{2, 8}, bytes);
        assertArrayEquals(new byte[]{7, 2, 3, 8}, ((DataBufferByte) bytes).getData());
        assertArrayEquals(banded.getPixels(0, 0, 2, 1, (int[]) null, banks),
                model.getPixels(0, 0, 2, 1, (int[]) null, bytes));
    }

    @Test
    void imageDataIsCopiedAndResolutionVariantsKeepTheirOrder() {
        var output = new BufferedImage(4, 3, BufferedImage.TYPE_BYTE_GRAY);
        raster.setSample(0, 0, 0, 5);
        output.setData(raster);
        raster.setSample(0, 0, 0, 9);
        assertEquals(5, output.getRaster().getSample(0, 0, 0));
        assertArrayEquals(new Point[]{new Point(0, 0)}, output.getWritableTileIndices());
        assertSame(output.getRaster(), output.getWritableTile(0, 0));
        output.releaseWritableTile(0, 0);
        var larger = new BufferedImage(8, 6, BufferedImage.TYPE_BYTE_GRAY);
        var variants = new BaseMultiResolutionImage(image, larger);
        assertEquals(java.util.List.of(image, larger), variants.getResolutionVariants());
        assertSame(larger, variants.getResolutionVariant(5, 3));
    }

    @Test
    void renderContextCopiesTransformsAndHonorsOperationOrder() {
        var scale = AffineTransform.getScaleInstance(2, 2);
        var shift = AffineTransform.getTranslateInstance(3, 0);
        var context = new RenderContext(scale);
        var region = new Rectangle(4, 3);
        var hints = new RenderingHints(RenderingHints.KEY_RENDERING, RenderingHints.VALUE_RENDER_QUALITY);
        context.setAreaOfInterest(region);
        context.setRenderingHints(hints);
        assertEquals(region, context.getAreaOfInterest());
        assertEquals(hints, context.getRenderingHints());
        context.setTransform(scale);
        scale.setToIdentity();
        context.preConcetenateTransform(shift);
        assertEquals(5, context.getTransform().transform(new Point(1, 0), null).getX());
        context.concetenateTransform(shift);
        assertEquals(11, context.getTransform().transform(new Point(1, 0), null).getX());
        assertEquals(region, new RenderContext(shift, region).getAreaOfInterest());
        assertEquals(hints, new RenderContext(shift, hints).getRenderingHints());
    }

    @Test
    void parameterIndexControlsReplacementAndBoxing() {
        var sources = new Vector<Object>();
        sources.add(image);
        ParameterBlock params = new ParameterBlock(sources);
        assertSame(image, params.getSource(0));
        params.setParameters(new Vector<>());
        params.set("sample", 0).set((byte) 2, 1).set('C', 2).set((short) 4, 3)
                .set(5L, 4).set(6.5f, 5).set(7.5d, 6);
        assertEquals("sample", params.getObjectParameter(0));
        assertEquals(java.util.List.of("sample", (byte) 2, 'C', (short) 4, 5L, 6.5f, 7.5d), params.getParameters());
        var other = new ParameterBlock();
        other.setSources(sources);
        assertSame(image, other.getSource(0));
    }
}
