// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.image.*;
import java.util.Hashtable;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImageFilterBehaviorTest {
    private static final int RED = 0xffff0000;
    private static final int BLUE = 0xff0000ff;
    private static final ColorModel RGB = ColorModel.getRGBdefault();
    private static final IndexColorModel INDEXED = new IndexColorModel(8, 2,
            new byte[]{-1, 0}, new byte[]{0, 0}, new byte[]{0, -1});

    private PixelGrabber receiver(int[] pixels) {
        return new PixelGrabber(new MemoryImageSource(pixels.length, 1, pixels, 0, pixels.length),
                0, 0, pixels.length, 1, pixels, 0, pixels.length);
    }

    @Test void cropUsesSourceStrideAndOffsetsForBothPixelRepresentations() {
        int[] result = new int[2];
        var target = receiver(result);
        var filter = (CropImageFilter) new CropImageFilter(1, 1, 2, 1).getFilterInstance(target);
        filter.setDimensions(4, 2);
        var properties = new Hashtable<String, Object>();
        properties.put("name", "original");
        filter.setProperties(properties);
        assertFalse(properties.containsKey("croprect"));
        filter.setPixels(0, 0, 4, 2, RGB, new int[]{0, 0, 0, 0, 0, 0, RED, BLUE, 0}, 1, 4);
        assertArrayEquals(new int[]{RED, BLUE}, result);
        filter.setPixels(0, 1, 4, 1, INDEXED, new byte[]{0, 1, 0, 0}, 0, 4);
        assertArrayEquals(new int[]{BLUE, RED}, result);
        target.imageComplete(ImageConsumer.STATICIMAGEDONE);
        assertTrue((target.getStatus() & ImageObserver.ALLBITS) != 0);
    }

    @Test void averagingTwoOpaquePixelsPreservesAlphaAndRoundsChannels() {
        int[] pixels = new int[1];
        var filter = (AreaAveragingScaleFilter) new AreaAveragingScaleFilter(1, 1)
                .getFilterInstance(receiver(pixels));
        filter.setDimensions(2, 1);
        filter.setHints(ImageConsumer.TOPDOWNLEFTRIGHT | ImageConsumer.COMPLETESCANLINES);
        filter.setPixels(0, 0, 2, 1, RGB, new int[]{RED, BLUE}, 0, 2);
        assertEquals(0xff800080, pixels[0]);
        filter.setPixels(0, 0, 2, 1, INDEXED, new byte[]{1, 1}, 0, 2);
        assertEquals(BLUE, pixels[0]);
    }

    private static class Swap extends RGBImageFilter {
        Swap() { super(); canFilterIndexColorModel = true; }
        public int filterRGB(int x, int y, int rgb) {
            return (rgb & 0xff00ff00) | ((rgb & 255) << 16) | ((rgb >>> 16) & 255);
        }
    }

    @Test void indexedAndDirectRgbFiltersProduceSameColors() {
        int[] result = new int[2];
        RGBImageFilter filter = (RGBImageFilter) new Swap().getFilterInstance(receiver(result));
        assertEquals(BLUE, filter.filterRGB(0, 0, RED));
        var mapped = filter.filterIndexColorModel(INDEXED);
        assertEquals(RED, mapped.getRGB(1));
        assertEquals(BLUE, INDEXED.getRGB(1));
        filter.setColorModel(INDEXED);
        filter.setPixels(0, 0, 2, 1, INDEXED, new byte[]{0, 1}, 0, 2);
        assertArrayEquals(new int[]{BLUE, RED}, result);
        filter.setPixels(0, 0, 2, 1, RGB, new int[]{BLUE, RED}, 0, 2);
        assertArrayEquals(new int[]{RED, BLUE}, result);
    }

    @Test void bufferedFilterAppliesTransformOnlyWhenFrameCompletes() {
        var operation = new RescaleOp(0.5f, 0, null);
        int[] result = new int[2];
        var filter = (BufferedImageFilter) new BufferedImageFilter(operation).getFilterInstance(receiver(result));
        filter.setDimensions(2, 1);
        filter.setColorModel(RGB);
        filter.setPixels(0, 0, 1, 1, RGB, new int[]{RED}, 0, 1);
        filter.setPixels(1, 0, 1, 1, INDEXED, new byte[]{1}, 0, 1);
        assertArrayEquals(new int[]{0, 0}, result);
        filter.imageComplete(ImageConsumer.STATICIMAGEDONE);
        assertArrayEquals(new int[]{0xff7f0000, 0xff00007f}, result);
    }

    @Test void clonedPassThroughFilterForwardsByteRowsToOriginalConsumer() {
        int[] result = new int[2];
        var filter = new ImageFilter().getFilterInstance(receiver(result));
        ImageConsumer copy = (ImageFilter) filter.clone();
        assertNotSame(copy, filter);
        copy.setDimensions(2, 1);
        copy.setProperties(new Hashtable<>());
        copy.setColorModel(INDEXED);
        copy.setHints(ImageConsumer.TOPDOWNLEFTRIGHT);
        copy.setPixels(0, 0, 2, 1, INDEXED, new byte[]{1, 0}, 0, 2);
        assertArrayEquals(new int[]{BLUE, RED}, result);
    }

    @Test void alphaRasterSharesStorageWithPackedArgbImage() {
        var image = new BufferedImage(1, 1, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(0, 0, RED);
        PackedColorModel model = (PackedColorModel) image.getColorModel();
        var alpha = model.getAlphaRaster(image.getRaster());
        alpha.setSample(0, 0, 0, 64);
        assertEquals(0x40ff0000, image.getRGB(0, 0));
        assertTrue(model.equals(RGB));
        assertEquals(RGB.hashCode(), model.hashCode());
        assertFalse(model.equals(INDEXED));
    }

    @Test void resendingUsesTheFilterAsConsumerAndKeepsSourcePropertiesUnchanged() {
        int[] result = new int[2];
        class Capture extends PixelGrabber {
            Hashtable<?, ?> metadata;
            Capture() { super(new MemoryImageSource(2, 1, result, 0, 2), 0, 0, 2, 1, result, 0, 2); }
            public void setProperties(Hashtable<?, ?> props) { metadata = props; }
        }
        var destination = new Capture();
        ImageFilter filter = new Swap().getFilterInstance(destination);
        var properties = new Hashtable<String, String>();
        properties.put("filters", "first:");
        filter.setProperties(properties);
        assertEquals("first:", properties.get("filters"));
        assertEquals("first:" + filter, destination.metadata.get("filters"));
        ImageProducer source = new MemoryImageSource(2, 1, new int[]{RED, BLUE}, 0, 2) {
            public void requestTopDownLeftRightResend(ImageConsumer consumer) {
                assertSame(filter, consumer);
                consumer.setColorModel(RGB);
                consumer.setPixels(0, 0, 2, 1, RGB, new int[]{RED, BLUE}, 0, 2);
            }
        };
        filter.resendTopDownLeftRight(source);
        assertArrayEquals(new int[]{BLUE, RED}, result);
        source.requestTopDownLeftRightResend(filter);
        assertArrayEquals(new int[]{BLUE, RED}, result);
    }
}
