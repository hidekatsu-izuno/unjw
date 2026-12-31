// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import java.io.*;
import java.util.Iterator;
import java.util.Locale;
import java.util.Set;
import javax.imageio.*;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PngCodecTest {
    private final BufferedImage image = new BufferedImage(4, 3, BufferedImage.TYPE_INT_ARGB);

    private byte[] encoded() throws IOException {
        image.setRGB(2, 1, 0x80402010);
        var bytes = new ByteArrayOutputStream();
        var writer = ImageIO.getImageWritersByFormatName("png").next();
        try (var output = new MemoryCacheImageOutputStream(bytes)) {
            writer.setOutput(output);
            writer.abort();
            writer.write(image);
        } finally {
            writer.dispose();
        }
        return bytes.toByteArray();
    }

    @Test
    void readAllHonorsSourceRegionAndPreservesAlpha() throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (var input = new MemoryCacheImageInputStream(new ByteArrayInputStream(encoded()))) {
            reader.setInput(input);
            assertNull(reader.getAvailableLocales());
            assertThrows(IllegalArgumentException.class, () -> reader.setLocale(Locale.US));
            reader.setLocale(null);
            assertNull(reader.getLocale());
            assertTrue(reader.getImageTypes(0).hasNext());
            assertEquals(0, reader.getTileGridXOffset(0));
            assertEquals(0, reader.getTileGridYOffset(0));
            assertEquals(0, reader.getNumThumbnails(0));
            assertThrows(UnsupportedOperationException.class, () -> reader.getThumbnailWidth(0, 0));
            assertThrows(UnsupportedOperationException.class, () -> reader.getThumbnailHeight(0, 0));
            assertThrows(UnsupportedOperationException.class, () -> reader.readRaster(0, null));
            assertThrows(UnsupportedOperationException.class, () -> reader.readTileRaster(0, 0, 0));
            ImageReadParam param = reader.getDefaultReadParam();
            param.setSourceRegion(new Rectangle(1, 1, 2, 1));
            var select = reader.readAll(0, param);
            var pixels = (BufferedImage) select.getRenderedImage();
            assertEquals(2, pixels.getWidth());
            assertEquals(1, pixels.getHeight());
            assertEquals(0x80402010, pixels.getRGB(1, 0));
        } finally {
            reader.dispose();
        }
    }

    @Test
    void pngStreamContainsOneImageWithNativeMetadata() throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (var input = new MemoryCacheImageInputStream(new ByteArrayInputStream(encoded()))) {
            reader.setInput(input);
            String format = "javax_imageio_png_1.0";
            assertNull(reader.getStreamMetadata(format, Set.of("IHDR")));
            var metadata = reader.getImageMetadata(0, format, Set.of("IHDR"));
            assertEquals(format, metadata.getNativeMetadataFormatName());
            Iterator<IIOImage> images = reader.readAll(null);
            assertTrue(images.hasNext());
            assertEquals(4, images.next().getRenderedImage().getWidth());
            assertFalse(images.hasNext());
        } finally {
            reader.dispose();
        }
    }

    @Test
    void pngDoesNotSupportInPlaceEdits() throws Exception {
        ImageWriter writer = ImageIO.getImageWritersByFormatName("png").next();
        try (var output = new MemoryCacheImageOutputStream(new ByteArrayOutputStream())) {
            writer.setOutput(output);
            var type = ImageTypeSpecifier.createFromRenderedImage(image);
            var param = writer.getDefaultWriteParam();
            var metadata = writer.getDefaultImageMetadata(type, param);
            assertNull(writer.getAvailableLocales());
            assertThrows(IllegalArgumentException.class, () -> writer.setLocale(Locale.US));
            writer.setLocale(null);
            assertNull(writer.getLocale());
            assertNotNull(writer.convertImageMetadata(metadata, type, param));
            assertNull(writer.convertStreamMetadata(metadata, param));
            assertEquals(0, writer.getNumThumbnailsSupported(type, param, null, metadata));
            assertNull(writer.getPreferredThumbnailSizes(type, param, null, metadata));
            assertThrows(UnsupportedOperationException.class, () -> writer.replaceStreamMetadata(metadata));
            assertThrows(UnsupportedOperationException.class, () -> writer.replaceImageMetadata(0, metadata));
            assertThrows(UnsupportedOperationException.class, () -> writer.writeInsert(0, new IIOImage(image, null, metadata), param));
            assertThrows(UnsupportedOperationException.class, () -> writer.removeImage(0));
            assertThrows(UnsupportedOperationException.class,
                    () -> writer.prepareWriteEmpty(null, type, 4, 3, metadata, null, param));
            assertThrows(IllegalStateException.class, writer::endWriteEmpty);
            assertThrows(UnsupportedOperationException.class,
                    () -> writer.prepareInsertEmpty(0, type, 4, 3, metadata, null, param));
            assertThrows(UnsupportedOperationException.class, writer::endInsertEmpty);
            assertThrows(UnsupportedOperationException.class, () -> writer.prepareReplacePixels(0, new Rectangle(2, 2)));
            assertThrows(UnsupportedOperationException.class, () -> writer.replacePixels(image, param));
            assertThrows(UnsupportedOperationException.class, () -> writer.replacePixels(image.getRaster(), param));
            assertThrows(UnsupportedOperationException.class, writer::endReplacePixels);
        } finally {
            writer.dispose();
        }
    }
}
