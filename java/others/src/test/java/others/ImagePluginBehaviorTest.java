// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.Rectangle;
import java.io.*;
import java.util.Locale;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.spi.*;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImagePluginBehaviorTest {
    private static class InputProvider extends ImageInputStreamSpi {
        InputProvider() {
            super();
            vendorName = "memory";
            version = "2";
            inputClass = byte[].class;
        }
        public String getDescription(Locale locale) { return "Array input"; }
        public ImageInputStream createInputStreamInstance(Object source, boolean cache, File dir) {
            if (!getInputClass().isInstance(source)) throw new IllegalArgumentException();
            return new MemoryCacheImageInputStream(new ByteArrayInputStream((byte[]) source));
        }
    }

    private static class OutputProvider extends ImageOutputStreamSpi {
        OutputProvider() {
            super();
            outputClass = OutputStream.class;
        }
        public String getDescription(Locale locale) { return "Memory output"; }
        public ImageOutputStream createOutputStreamInstance(Object dest, boolean cache, File dir) {
            if (!getOutputClass().isInstance(dest)) throw new IllegalArgumentException();
            return new MemoryCacheImageOutputStream((OutputStream) dest);
        }
    }

    @Test void streamProvidersRejectReversedEndpointsAndTransferBytes() throws IOException {
        var src = new InputProvider();
        var dest = new OutputProvider();
        assertEquals("memory", src.getVendorName());
        assertEquals("2", src.getVersion());
        var bytes = new ByteArrayOutputStream();
        byte[] data = {3, 5, 8, 13};
        assertThrows(IllegalArgumentException.class, () -> src.createInputStreamInstance(bytes));
        assertThrows(IllegalArgumentException.class, () -> dest.createOutputStreamInstance(data));
        try (var in = src.createInputStreamInstance(data); var out = dest.createOutputStreamInstance(bytes)) {
            out.writeInt(in.readInt());
        }
        assertArrayEquals(data, bytes.toByteArray());
    }

    private static class PngReader extends ImageReaderSpi {
        PngReader() {
            super();
            inputTypes = new Class<?>[]{ImageInputStream.class};
            writerSpiNames = new String[]{PngWriter.class.getName()};
        }
        public String getDescription(Locale locale) { return "PNG reader"; }
        public ImageReader createReaderInstance(Object extension) {
            return ImageIO.getImageReadersByFormatName("png").next();
        }
        public boolean canDecodeInput(Object source) throws IOException {
            if (!getInputTypes()[0].isInstance(source)) return false;
            var reader = createReaderInstance();
            try {
                return reader.getOriginatingProvider().canDecodeInput(source);
            } finally {
                reader.dispose();
            }
        }
    }

    private static class PngWriter extends ImageWriterSpi {
        PngWriter() {
            super();
            outputTypes = new Class<?>[]{ImageOutputStream.class};
            readerSpiNames = new String[]{PngReader.class.getName()};
        }
        public String getDescription(Locale locale) { return "PNG writer"; }
        public ImageWriter createWriterInstance(Object extension) {
            return ImageIO.getImageWritersByFormatName("png").next();
        }
        public boolean canEncodeImage(ImageTypeSpecifier type) {
            var writer = createWriterInstance(null);
            try {
                return writer.getOriginatingProvider().canEncodeImage(type);
            } finally {
                writer.dispose();
            }
        }
    }

    @Test void providerSnapshotsProtectPairingAndPngHeaderProbing() throws IOException {
        var read = new PngReader();
        var write = new PngWriter();
        read.getImageWriterSpiNames()[0] = "broken";
        write.getImageReaderSpiNames()[0] = "broken";
        read.getInputTypes()[0] = String.class;
        write.getOutputTypes()[0] = String.class;
        assertEquals(write.getClass().getName(), read.getImageWriterSpiNames()[0]);
        assertEquals(read.getClass().getName(), write.getImageReaderSpiNames()[0]);
        var bytes = new ByteArrayOutputStream();
        var writer = write.createWriterInstance();
        var reader = read.createReaderInstance();
        try {
            var image = new java.awt.image.BufferedImage(2, 1, java.awt.image.BufferedImage.TYPE_INT_RGB);
            image.setRGB(1, 0, 0xff003355);
            assertTrue(write.canEncodeImage(image));
            try (var out = new OutputProvider().createOutputStreamInstance(bytes)) {
                assertTrue(write.getOutputTypes()[0].isInstance(out));
                writer.setOutput(out);
                var generic = new ImageWriteParam() {};
                assertThrows(UnsupportedOperationException.class, generic::getCompressionMode);
                var param = writer.getDefaultWriteParam();
                param.setSourceRegion(new Rectangle(1, 0, 1, 1));
                writer.write(null, new IIOImage(image, null, null), param);
            }
            try (var in = new InputProvider().createInputStreamInstance(bytes.toByteArray())) {
                assertTrue(read.canDecodeInput(in));
                assertEquals(0, in.getStreamPosition());
                reader.setInput(in);
                var result = reader.read(0);
                assertEquals(1, result.getWidth());
                assertEquals(0xff003355, result.getRGB(0, 0));
            }
        } finally {
            reader.dispose();
            writer.dispose();
        }
    }

    @Test void invalidCropRetainsLastValidRegionAndExposesTheOffendingNode() {
        var param = new IIOParam() {};
        var original = new Rectangle(1, 2, 6, 7);
        param.setSourceRegion(original);
        param.setSourceSubsampling(3, 3, 2, 1);
        var node = new IIOMetadataNode("crop");
        class InvalidCrop extends IIOInvalidTreeException {
            InvalidCrop(Throwable cause) { super("Invalid crop", cause, node); }
            void mark() { ((IIOMetadataNode) offendingNode).setAttribute("invalid", "true"); }
        }
        var reason = assertThrows(IllegalStateException.class,
                () -> param.setSourceRegion(new Rectangle(0, 0, 2, 2)));
        var error = new InvalidCrop(reason);
        error.mark();
        assertSame(reason, error.getCause());
        assertSame(node, error.getOffendingNode());
        assertEquals("true", node.getAttribute("invalid"));
        assertEquals(original, param.getSourceRegion());
    }
}
