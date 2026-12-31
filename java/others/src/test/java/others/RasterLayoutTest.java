// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.color.*;
import java.awt.image.*;
import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RasterLayoutTest {
    static class Banks extends DataBuffer {
        final int[][] data;
        Banks(int length) { super(TYPE_INT, length); data = new int[1][length]; }
        Banks(int length, int count) { super(TYPE_INT, length, count); data = new int[count][length]; }
        Banks(int length, int count, int pad) {
            super(TYPE_INT, length, count, pad);
            data = new int[count][length + pad];
        }
        public void setElem(int bank, int index, int value) { data[bank][index + offsets[bank]] = value; }
        public int getElem(int bank, int index) { return data[bank][index + offsets[bank]]; }
    }

    @Test void bankOffsetsApplyOnceAndRasterWritesKeepPaddingIntact() {
        var single = new Banks(6);
        single.setElemDouble(2, 6.75);
        assertEquals(6, single.getElem(0, 2));
        for (var buffer : new Banks[]{new Banks(6, 2), new Banks(6, 2, 3)}) {
            var model = new BandedSampleModel(DataBuffer.TYPE_INT, 3, 2, 2);
            var raster = Raster.createWritableRaster(model, buffer, new Point(4, 5));
            raster.setPixel(5, 6, new int[]{33, 44});
            assertEquals(33, buffer.getElem(4));
            assertEquals(44, buffer.getElem(1, 4));
            assertEquals(44, buffer.data[1][4 + buffer.getOffset()]);
            assertEquals(0, buffer.data[1][0]);
            var offsets = buffer.getOffsets();
            offsets[0]++;
            assertEquals(33, buffer.getElem(4));
        }
    }

    @Test void compatibleDestinationKeepsTranslatedOriginAndConvertsThreeBandsToOne() {
        var rgb = (ICC_ColorSpace) ColorSpace.getInstance(ColorSpace.CS_sRGB);
        var xyz = (ICC_ColorSpace) ColorSpace.getInstance(ColorSpace.CS_CIEXYZ);
        assertEquals(0, rgb.getMinValue(0));
        assertEquals(1, rgb.getMaxValue(2));
        assertEquals(65535f / 32768, xyz.getMaxValue(0));
        assertThrows(IllegalArgumentException.class, () -> rgb.getMinValue(-1));
        assertThrows(IllegalArgumentException.class, () -> xyz.getMaxValue(3));
        var conversion = new ColorConvertOp(rgb, ColorSpace.getInstance(ColorSpace.CS_GRAY), null);
        var source = Raster.createInterleavedRaster(DataBuffer.TYPE_BYTE, 2, 1, 3, new Point(5, 6));
        source.setPixel(6, 6, new int[]{255, 255, 255});
        var dest = conversion.createCompatibleDestRaster(source);
        assertEquals(source.getBounds(), dest.getBounds());
        assertEquals(1, dest.getNumBands());
        assertSame(dest, conversion.filter(source, dest));
        assertEquals(0, dest.getSample(5, 6, 0));
        assertEquals(255, dest.getSample(6, 6, 0));
        assertThrows(IllegalArgumentException.class, () -> new ColorConvertOp(null).createCompatibleDestRaster(source));
    }

    @Test void equivalentComponentModelsAndSampleLayoutsWorkAsMapKeys() {
        var space = ColorSpace.getInstance(ColorSpace.CS_sRGB);
        var model = new ComponentColorModel(space, false, false, Transparency.OPAQUE, DataBuffer.TYPE_BYTE);
        var same = new ComponentColorModel(space, new int[]{8, 8, 8}, false, false,
                Transparency.OPAQUE, DataBuffer.TYPE_BYTE);
        assertEquals(model, same);
        assertEquals(model.hashCode(), same.hashCode());
        var pixel = new PixelInterleavedSampleModel(DataBuffer.TYPE_BYTE, 4, 2, 3, 12, new int[]{0, 1, 2});
        var copy = new PixelInterleavedSampleModel(DataBuffer.TYPE_BYTE, 4, 2, 3, 12, new int[]{0, 1, 2});
        assertEquals(pixel.hashCode(), copy.hashCode());
        assertSame(model, java.util.Map.of(pixel, model).get(copy));
        assertTrue(model.isCompatibleSampleModel(pixel));
        var packed = (DirectColorModel) ColorModel.getRGBdefault();
        assertTrue(packed.toString().contains("rmask=ff0000"));
        assertTrue(packed.toString().contains("amask=ff000000"));
        byte[] ramp = {0, -1};
        var index = new IndexColorModel(1, 2, ramp, ramp, ramp, 1);
        assertTrue(index.toString().contains("transIndex   = 1"));
        assertEquals(0, index.getAlpha(1));
        assertEquals(255, index.getAlpha(0));
    }

    @Test void bufferedImageHasOnePermanentlyWritableTile() {
        var image = new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB);
        var changes = new ArrayList<Boolean>();
        TileObserver observer = (source, x, y, active) -> {
            assertSame(image, source);
            assertEquals(0, x);
            assertEquals(0, y);
            changes.add(active);
        };
        image.addTileObserver(observer);
        try {
            assertTrue(image.isTileWritable(0, 0));
            var tile = image.getWritableTile(0, 0);
            tile.setPixel(1, 1, new int[]{255, 0, 0});
            image.releaseWritableTile(0, 0);
            assertTrue(image.isTileWritable(0, 0));
            assertEquals(Color.RED.getRGB(), image.getRGB(1, 1));
            assertTrue(changes.isEmpty());
        } finally {
            image.removeTileObserver(observer);
        }
        observer.tileUpdate(image, 0, 0, true);
        observer.tileUpdate(image, 0, 0, false);
        assertEquals(List.of(true, false), changes);
    }
}
