// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.imageio.*;
import javax.imageio.spi.*;
import javax.imageio.stream.*;
import java.awt.image.BufferedImage;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class ImageStreamStorageTest {
    @TempDir Path directory;

    @Test void cachedOutputCommitsOnlyTheFlushedPrefix() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (var out = new FileCacheImageOutputStream(bytes, directory.toFile())) {
            assertTrue(out.isCached());
            assertTrue(out.isCachedFile());
            assertFalse(out.isCachedMemory());
            out.write(0xff);
            out.write(new byte[]{5, 6, 7, 8}, 1, 2);
            assertEquals(3, out.length());
            out.seek(0);
            assertEquals(255, out.read());
            byte[] pair = new byte[2];
            assertEquals(2, out.read(pair, 0, 2));
            assertArrayEquals(new byte[]{6, 7}, pair);
            out.flushBefore(2);
            assertArrayEquals(new byte[]{-1, 6}, bytes.toByteArray());
            assertThrows(IndexOutOfBoundsException.class, () -> out.seek(1));
            out.seek(2);
            out.write(9);
        }
        assertArrayEquals(new byte[]{-1, 6, 9}, bytes.toByteArray());
        try (var in = new FileCacheImageInputStream(new ByteArrayInputStream(bytes.toByteArray()), directory.toFile())) {
            assertTrue(in.isCached());
            assertTrue(in.isCachedFile());
            assertFalse(in.isCachedMemory());
            assertEquals(255, in.read());
            var range = new byte[4];
            assertEquals(2, in.read(range, 1, 3));
            assertArrayEquals(new byte[]{0, 6, 9, 0}, range);
            assertEquals(-1, in.read());
        }
        try (var entries = Files.list(directory)) {
            assertEquals(0, entries.count());
        }
    }

    @Test void randomAccessStreamsOwnTheirFilesAndPreserveUnsignedBytes() throws Exception {
        var path = directory.resolve("image.bin").toFile();
        var file = new RandomAccessFile(path, "rw");
        var out = new FileImageOutputStream(file);
        try {
            out.write(255);
            out.write(128);
            out.write(1);
            out.seek(0);
            assertEquals(255, out.read());
            var range = new byte[2];
            assertEquals(2, out.read(range, 0, 2));
            assertArrayEquals(new byte[]{-128, 1}, range);
        } finally {
            out.close();
        }
        assertThrows(IOException.class, file::getFilePointer);
        var source = new RandomAccessFile(path, "r");
        var in = new FileImageInputStream(source);
        try {
            assertEquals(3, in.length());
            in.seek(1);
            assertEquals(128, in.read());
            assertThrows(IndexOutOfBoundsException.class, () -> in.seek(-1));
            var last = new byte[3];
            assertEquals(1, in.read(last, 1, 2));
            assertArrayEquals(new byte[]{0, 1, 0}, last);
            assertEquals(-1, in.read());
        } finally {
            in.close();
        }
        assertThrows(IOException.class, source::getFilePointer);
    }

    @Test void byteBufferCanBeReusedForAShorterRead() throws Exception {
        var buffer = new IIOByteBuffer(null, 0, 0);
        var data = new byte[]{1, 2, 3};
        buffer.setData(data);
        buffer.setOffset(1);
        buffer.setLength(2);
        assertArrayEquals(new byte[]{2, 3}, Arrays.copyOfRange(buffer.getData(), buffer.getOffset(),
                buffer.getOffset() + buffer.getLength()));
        var stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(new byte[]{42}));
        try {
            stream.readBytes(buffer, 2);
            assertEquals(1, buffer.getLength());
            assertEquals(42, buffer.getData()[buffer.getOffset()]);
        } finally {
            stream.close();
        }
        assertThrows(IOException.class, stream::read);
        var bytes = new ByteArrayOutputStream();
        var out = new MemoryCacheImageOutputStream(bytes);
        out.write(42);
        out.close();
        assertArrayEquals(new byte[]{42}, bytes.toByteArray());
        assertThrows(IOException.class, () -> out.write(7));
    }

    private <T> T provider(Class<T> type, ServiceRegistry.Filter filter) {
        return IIORegistry.getDefaultInstance().getServiceProviders(type, filter, true).next();
    }

    @Test void streamProvidersHonorCacheSelection() throws Exception {
        var bytes = new ByteArrayOutputStream();
        var output = provider(ImageOutputStreamSpi.class,
                p -> ((ImageOutputStreamSpi) p).getOutputClass() == OutputStream.class);
        var input = provider(ImageInputStreamSpi.class,
                p -> ((ImageInputStreamSpi) p).getInputClass() == InputStream.class);
        assertTrue(output.canUseCacheFile());
        assertFalse(output.needsCacheFile());
        assertFalse(input.needsCacheFile());
        try (var out = output.createOutputStreamInstance(bytes, false, directory.toFile())) {
            assertTrue(out.isCachedMemory());
            out.writeInt(12345);
        }
        try (var in = input.createInputStreamInstance(new ByteArrayInputStream(bytes.toByteArray()),
                true, directory.toFile())) {
            assertTrue(in.isCachedFile());
            assertEquals(12345, in.readInt());
        }
        assertThrows(IllegalArgumentException.class, () -> output.createOutputStreamInstance("bad"));
    }

    @Test void pngFactoriesProduceIndependentCodecsThatRoundTripAlpha() throws Exception {
        var pixels = new BufferedImage(2, 1, BufferedImage.TYPE_INT_ARGB);
        pixels.setRGB(1, 0, 0x76543210);
        ServiceRegistry.Filter png = p -> Arrays.asList(((ImageReaderWriterSpi) p).getFormatNames()).contains("png");
        var writers = provider(ImageWriterSpi.class, png);
        var readers = provider(ImageReaderSpi.class, png);
        assertTrue(writers.canEncodeImage(pixels));
        var writer = writers.createWriterInstance();
        var reader = readers.createReaderInstance();
        var otherWriter = writers.createWriterInstance(null);
        var otherReader = readers.createReaderInstance(null);
        try {
            assertNotSame(otherWriter, writer);
            assertNotSame(otherReader, reader);
            var bytes = new ByteArrayOutputStream();
            try (var output = new MemoryCacheImageOutputStream(bytes)) {
                writer.setOutput(output);
                writer.write(pixels);
                assertNull(otherWriter.getOutput());
            }
            try (var input = new MemoryCacheImageInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                reader.setInput(input);
                IIOParam param = reader.getDefaultReadParam();
                param.setDestinationType(ImageTypeSpecifier.createFromBufferedImageType(BufferedImage.TYPE_INT_ARGB));
                var decoded = reader.read(0, (ImageReadParam) param);
                assertEquals(0x76543210, decoded.getRGB(1, 0));
                assertNull(otherReader.getInput());
                var image = new IIOImage(decoded.getRaster(), List.of(pixels), null);
                assertEquals(1, image.getNumThumbnails());
                assertSame(pixels, image.getThumbnail(0));
            }
        } finally {
            otherReader.dispose();
            otherWriter.dispose();
            reader.dispose();
            writer.dispose();
        }
    }

    @Test void closingCacheStreamsReleasesFilesAndRejectsFurtherAccess() throws IOException {
        var bytes = new ByteArrayOutputStream();
        var out = new FileCacheImageOutputStream(bytes, directory.toFile());
        try {
            out.writeInt(0x10203040);
            assertEquals(0, bytes.size());
        } finally {
            out.close();
        }
        assertEquals(4, bytes.size());
        assertThrows(IOException.class, out::getStreamPosition);
        var in = new FileCacheImageInputStream(new ByteArrayInputStream(bytes.toByteArray()), directory.toFile());
        try {
            assertEquals(0x10203040, in.readInt());
        } finally {
            in.close();
        }
        assertThrows(IOException.class, in::getStreamPosition);
        try (var entries = Files.list(directory)) {
            assertEquals(0, entries.count());
        }
    }
}
