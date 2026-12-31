// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.awt.image.*;
import java.awt.color.*;
import java.awt.Rectangle;
import java.awt.Point;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class RasterDataTest {

    @Test
    void checkBufferedImage() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        BufferedImage value = image;
        assertEquals(6, value.getWidth(null));
        assertEquals(4, value.getHeight(null));
        assertNull(value.getSources());
        assertEquals(0, value.getMinX());
        assertEquals(0, value.getMinY());
        assertEquals(1, value.getNumXTiles());
        assertEquals(1, value.getNumYTiles());
        assertEquals(0, value.getMinTileX());
        assertEquals(0, value.getMinTileY());
        assertEquals(6, value.getTileWidth());
        assertEquals(4, value.getTileHeight());
        assertEquals(0, value.getTileGridXOffset());
        assertEquals(0, value.getTileGridYOffset());
        assertEquals(2, value.getData(new Rectangle(1,1,2,2)).getWidth());
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.isTileWritable(1, 1));
        assertEquals(true, value.hasTileWriters());
        assertEquals(6, value.getWritableTile(1, 1).getWidth());
    }

    @Test
    void checkColorModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        ColorModel value = image.getColorModel();
        assertEquals(0, value.getRed(1));
        assertEquals(0, value.getGreen(1));
        assertEquals(1, value.getBlue(1));
        assertEquals(0, value.getAlpha(1));
    }

    @Test
    void checkComponentColorModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        ComponentColorModel value = (ComponentColorModel) new BufferedImage(2, 2, BufferedImage.TYPE_4BYTE_ABGR).getColorModel();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getRed(1));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getGreen(1));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getBlue(1));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAlpha(1));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getRGB(1));
        assertEquals(2, value.getGreen(new byte[]{1,2,3,4}));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getComponents(1, new int[32], 1));
        assertEquals("[[0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getComponents(new byte[]{1,2,3,4}, new int[32], 1)}));
        assertEquals("[[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getUnnormalizedComponents(new float[32], 1, new int[32], 1)}));
        assertEquals("[[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{value.getNormalizedComponents(new int[32], 1, new float[32], 1)}));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getDataElement(new int[32], 1));
        assertEquals("[[0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getDataElements(new int[32], 1, new byte[]{1,2,3,4})}));
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getDataElement(new float[32], 1));
        assertEquals(6, value.getAlphaRaster(image.getRaster()).getWidth());
        assertEquals(false, value.equals(new byte[]{1,2,3,4}));
    }

    @Test
    void checkComponentSampleModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        ComponentSampleModel value = new ComponentSampleModel(DataBuffer.TYPE_INT, 2, 2, 1, 2, new int[]{0});
        assertThrows(java.lang.ClassCastException.class, () -> value.getDataElements(1, 1, new byte[]{1,2,3,4}, image.getRaster().getDataBuffer()));
        assertEquals("[[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getPixel(1, 1, new int[32], image.getRaster().getDataBuffer())}));
        assertEquals("[[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getPixels(1, 1, 1, 1, new int[32], image.getRaster().getDataBuffer())}));
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.getSample(1, 1, 1, image.getRaster().getDataBuffer()));
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.getSamples(1, 1, 1, 1, 1, new int[32], image.getRaster().getDataBuffer()));
    }

    @Test
    void checkDataBuffer() throws Exception {
        DataBuffer value = new DataBufferInt(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals(9.0f, value.getElemFloat(1, 1));
        assertEquals(7.0d, value.getElemDouble(1));
    }

    @Test
    void checkDataBuffersetElemFloat26135() throws Exception {
        DataBuffer value = new DataBufferInt(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemFloat(1, 1, 2.5f);
        assertEquals(2, value.getElem(1, 1));
    }

    @Test
    void checkDataBuffersetElemDouble26138() throws Exception {
        DataBuffer value = new DataBufferInt(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemDouble(1, 2.5d);
        assertEquals(2, value.getElem(1));
    }

    @Test
    void checkDataBufferByte() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferByte(2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferByte(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferByte(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferByte(new byte[][]{{1,2,3},{4,5,6}}, 2).getSize());
    }

    @Test
    void checkDataBufferByte8() throws Exception {
        DataBufferByte value = new DataBufferByte(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals(7, value.getElem(1));
        assertEquals(9, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferBytesetElem26152() throws Exception {
        DataBufferByte value = new DataBufferByte(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 55);
        assertEquals(55, value.getElem(1));
    }

    @Test
    void checkDataBufferBytesetElem26153() throws Exception {
        DataBufferByte value = new DataBufferByte(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferDouble() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferDouble(2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferDouble(new double[32], 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferDouble(new double[][]{{1,2,3},{4,5,6}}, 2, new int[]{0,0}).getSize());
    }

    @Test
    void checkDataBufferDouble12() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals("[[0.0, 9.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{value.getData(1)}));
        assertEquals("[[[0.0, 7.0, 0.0, 0.0, 0.0], [0.0, 9.0, 0.0, 0.0, 0.0]]]", java.util.Arrays.deepToString(new Object[]{value.getBankData()}));
        assertEquals(7, value.getElem(1));
        assertEquals(9, value.getElem(1, 1));
        assertEquals(9.0f, value.getElemFloat(1, 1));
        assertEquals(9.0d, value.getElemDouble(1, 1));
    }

    @Test
    void checkDataBufferDoublesetElem26166() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 55);
        assertEquals(55, value.getElem(1));
    }

    @Test
    void checkDataBufferDoublesetElem26167() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferDoublesetElemFloat26170() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemFloat(1, 2.5f);
        assertEquals(2, value.getElem(1));
    }

    @Test
    void checkDataBufferDoublesetElemFloat26171() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemFloat(1, 1, 2.5f);
        assertEquals(2, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferDoublesetElemDouble26175() throws Exception {
        DataBufferDouble value = new DataBufferDouble(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemDouble(1, 1, 2.5d);
        assertEquals(2, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferFloat() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferFloat(2).getSize());
        assertEquals(2, new java.awt.image.DataBufferFloat(new float[32], 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferFloat(new float[32], 2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferFloat(new float[][]{{1,2,3},{4,5,6}}, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferFloat(new float[][]{{1,2,3},{4,5,6}}, 2, new int[]{0,0}).getSize());
    }

    @Test
    void checkDataBufferFloat19() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals("[[0.0, 7.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{value.getData()}));
        assertEquals("[[0.0, 9.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{value.getData(1)}));
        assertEquals("[[[0.0, 7.0, 0.0, 0.0, 0.0], [0.0, 9.0, 0.0, 0.0, 0.0]]]", java.util.Arrays.deepToString(new Object[]{value.getBankData()}));
        assertEquals(7, value.getElem(1));
        assertEquals(9, value.getElem(1, 1));
        assertEquals(7.0f, value.getElemFloat(1));
        assertEquals(9.0f, value.getElemFloat(1, 1));
        assertEquals(7.0d, value.getElemDouble(1));
        assertEquals(9.0d, value.getElemDouble(1, 1));
    }

    @Test
    void checkDataBufferFloatsetElem26188() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 55);
        assertEquals(55, value.getElem(1));
    }

    @Test
    void checkDataBufferFloatsetElem26189() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferFloatsetElemFloat26192() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemFloat(1, 2.5f);
        assertEquals(2, value.getElem(1));
    }

    @Test
    void checkDataBufferFloatsetElemFloat26193() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemFloat(1, 1, 2.5f);
        assertEquals(2, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferFloatsetElemDouble26196() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemDouble(1, 2.5d);
        assertEquals(2, value.getElem(1));
    }

    @Test
    void checkDataBufferFloatsetElemDouble26197() throws Exception {
        DataBufferFloat value = new DataBufferFloat(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElemDouble(1, 1, 2.5d);
        assertEquals(2, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferInt() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferInt(new int[]{0,0}, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferInt(new int[][]{{1,2,3},{4,5,6}}, 2).getSize());
    }

    @Test
    void checkDataBufferInt27() throws Exception {
        DataBufferInt value = new DataBufferInt(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals(9, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferIntsetElem26211() throws Exception {
        DataBufferInt value = new DataBufferInt(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferShort() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferShort(2).getSize());
        assertEquals(2, new java.awt.image.DataBufferShort(2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferShort(new short[]{(short) 2, (short) 2, (short) 2}, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferShort(new short[]{(short) 2, (short) 2, (short) 2}, 2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferShort(new short[][]{{1,2,3},{4,5,6}}, 2, new int[]{0,0}).getSize());
    }

    @Test
    void checkDataBufferShort30() throws Exception {
        DataBufferShort value = new DataBufferShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals("[[0, 7, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getData()}));
        assertEquals("[[0, 9, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getData(1)}));
        assertEquals("[[[0, 7, 0, 0, 0], [0, 9, 0, 0, 0]]]", java.util.Arrays.deepToString(new Object[]{value.getBankData()}));
        assertEquals(7, value.getElem(1));
        assertEquals(9, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferShortsetElem26224() throws Exception {
        DataBufferShort value = new DataBufferShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 55);
        assertEquals(55, value.getElem(1));
    }

    @Test
    void checkDataBufferShortsetElem26225() throws Exception {
        DataBufferShort value = new DataBufferShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferUShort() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        assertEquals(2, new java.awt.image.DataBufferUShort(new short[]{(short) 2, (short) 2, (short) 2}, 2).getSize());
        assertThrows(java.lang.IllegalArgumentException.class, () -> new java.awt.image.DataBufferUShort(new short[]{(short) 2, (short) 2, (short) 2}, 2, 2).getSize());
        assertEquals(2, new java.awt.image.DataBufferUShort(new short[][]{{1,2,3},{4,5,6}}, 2).getSize());
    }

    @Test
    void checkDataBufferUShort34() throws Exception {
        DataBufferUShort value = new DataBufferUShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
        assertEquals("[[0, 7, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getData()}));
        assertEquals("[[0, 9, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getData(1)}));
        assertEquals(7, value.getElem(1));
        assertEquals(9, value.getElem(1, 1));
    }

    @Test
    void checkDataBufferUShortsetElem26238() throws Exception {
        DataBufferUShort value = new DataBufferUShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 55);
        assertEquals(55, value.getElem(1));
    }

    @Test
    void checkDataBufferUShortsetElem26239() throws Exception {
        DataBufferUShort value = new DataBufferUShort(5, 2);
        value.setElem(1, 7);
        value.setElem(1, 1, 9);
            value.setElem(1, 1, 55);
        assertEquals(55, value.getElem(1, 1));
    }

    @Test
    void checkDirectColorModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        DirectColorModel value = (DirectColorModel) image.getColorModel();
        assertEquals(0, value.getRed(1));
        assertEquals(0, value.getGreen(1));
        assertEquals(1, value.getBlue(1));
        assertThrows(java.lang.ClassCastException.class, () -> value.getRed(new byte[]{1,2,3,4}));
        assertThrows(java.lang.ClassCastException.class, () -> value.getGreen(new byte[]{1,2,3,4}));
        assertThrows(java.lang.ClassCastException.class, () -> value.getBlue(new byte[]{1,2,3,4}));
        assertEquals("[[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getComponents(1, new int[32], 1)}));
    }

    @Test
    void checkIndexColorModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        IndexColorModel value = (IndexColorModel) new BufferedImage(2, 2, BufferedImage.TYPE_BYTE_INDEXED).getColorModel();
        assertEquals("[[0, 0, 0, 51, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getComponents(new byte[]{1,2,3,4}, new int[32], 1)}));
    }

    @Test
    void checkMultiPixelPackedSampleModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        MultiPixelPackedSampleModel value = new MultiPixelPackedSampleModel(DataBuffer.TYPE_BYTE, 2, 2, 1);
        assertEquals(1, value.getNumDataElements());
        assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{value.getSampleSize()}));
        assertEquals(1, value.getSampleSize(1));
        assertEquals(0, value.getTransferType());
        assertEquals("[[0, 2, 3, 4]]", java.util.Arrays.deepToString(new Object[]{value.getDataElements(1, 1, new byte[]{1,2,3,4}, image.getRaster().getDataBuffer())}));
        assertEquals("[[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getPixel(1, 1, new int[32], image.getRaster().getDataBuffer())}));
    }

    @Test
    void checkRenderedImage() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        RenderedImage value = image;
        assertEquals(0, value.getMinTileX());
        assertEquals(0, value.getMinTileY());
        assertEquals(0, value.getTileGridXOffset());
        assertEquals(0, value.getTileGridYOffset());
    }

    @Test
    void checkSinglePixelPackedSampleModel() throws Exception {
        BufferedImage image = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(1, 1, 0xff224466);
        SinglePixelPackedSampleModel value = (SinglePixelPackedSampleModel) image.getSampleModel();
        assertEquals(1, value.getNumDataElements());
        assertEquals(24, value.createDataBuffer().getSize());
        assertEquals(8, value.getSampleSize(1));
        assertThrows(java.lang.ClassCastException.class, () -> value.getDataElements(1, 1, new byte[]{1,2,3,4}, image.getRaster().getDataBuffer()));
        assertEquals("[[34, 68, 102, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getPixel(1, 1, new int[32], image.getRaster().getDataBuffer())}));
        assertEquals("[[34, 68, 102, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getPixels(1, 1, 1, 1, new int[32], image.getRaster().getDataBuffer())}));
        assertEquals(68, value.getSample(1, 1, 1, image.getRaster().getDataBuffer()));
        assertEquals("[[68, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getSamples(1, 1, 1, 1, 1, new int[32], image.getRaster().getDataBuffer())}));
    }
}
