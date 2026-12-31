// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.Rectangle;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.imageio.*;
import javax.imageio.spi.*;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"deprecation", "removal"})
class ImageResourceTest {
    static class Region extends IIOParam {
        Region() { super(); }
    }

    static class Writer extends ImageWriteParam {
        Writer() { super(); }
    }

    @Test void regionAndSubsamplingMustRetainAtLeastOnePixel() {
        for (IIOParam param : List.of(new Region(), new Writer())) {
            assertNull(param.getSourceRegion());
            assertEquals(1, param.getSourceXSubsampling());
            param.setSourceSubsampling(4, 2, 3, 1);
            assertThrows(IllegalStateException.class, () -> param.setSourceRegion(new Rectangle(3, 2)));
            assertNull(param.getSourceRegion());
            param.setSourceRegion(new Rectangle(4, 2));
            assertEquals(new Rectangle(4, 2), param.getSourceRegion());
        }
        var writer = new Writer();
        assertFalse(writer.canWriteCompressed());
        assertThrows(UnsupportedOperationException.class, () -> writer.setCompressionMode(ImageWriteParam.MODE_EXPLICIT));
    }

    static class Provider extends ImageInputStreamSpi {
        final List<ServiceRegistry> registrations = new ArrayList<>();
        Provider() { super("fixture", "1", byte[].class); }
        public String getDescription(Locale locale) { return "byte array"; }
        public ImageInputStream createInputStreamInstance(Object input, boolean cache, File dir) {
            return new MemoryCacheImageInputStream(new ByteArrayInputStream((byte[]) input));
        }
        public void onRegistration(ServiceRegistry registry, Class<?> category) {
            InvocationEvidence.callback();
            assertEquals(ImageInputStreamSpi.class, category);
            registrations.add(registry);
        }
        public void onDeregistration(ServiceRegistry registry, Class<?> category) {
            InvocationEvidence.callback();
            assertEquals(ImageInputStreamSpi.class, category);
            assertTrue(registrations.remove(registry));
        }
    }

    @Test void registryCleanupDeregistersOnlyItsOwnProviders() throws Throwable {
        var categories = List.<Class<?>>of(ImageInputStreamSpi.class);
        var first = new ServiceRegistry(categories.iterator());
        var second = new ServiceRegistry(categories.iterator());
        var provider = new Provider();
        first.registerServiceProvider(provider);
        second.registerServiceProvider(provider);
        assertEquals(List.of(first, second), provider.registrations);
        first.finalize();
        assertFalse(first.contains(provider));
        assertEquals(List.of(second), provider.registrations);
        try (var input = second.getServiceProviderByClass(Provider.class).createInputStreamInstance(new byte[]{42})) {
            assertEquals(42, input.read());
        }
        second.deregisterAll();
        assertTrue(provider.registrations.isEmpty());
    }

    static class Empty extends ImageInputStreamImpl {
        int closes;
        public int read() throws IOException { checkClosed(); return -1; }
        public int read(byte[] bytes, int offset, int length) throws IOException { checkClosed(); return -1; }
        public void close() throws IOException { closes++; super.close(); }
        void cleanup() throws Throwable { super.finalize(); }
    }

    @Test void baseCleanupClosesAnOpenStreamOnlyOnce() throws Throwable {
        var input = new Empty();
        assertEquals(-1, input.read());
        input.cleanup();
        assertThrows(IOException.class, input::read);
        input.cleanup();
        assertEquals(1, input.closes);
    }

    static class FileInput extends FileImageInputStream {
        FileInput(File file) throws IOException { super(file); }
        void cleanup() throws Throwable { super.finalize(); }
    }

    static class FileOutput extends FileImageOutputStream {
        FileOutput(File file) throws IOException { super(file); }
        void cleanup() throws Throwable { super.finalize(); }
    }

    static class MemoryInput extends MemoryCacheImageInputStream {
        MemoryInput(InputStream source) { super(source); }
        void cleanup() throws Throwable { super.finalize(); }
    }

    static class CacheInput extends FileCacheImageInputStream {
        CacheInput(InputStream source, File cache) throws IOException { super(source, cache); }
        void cleanup() throws Throwable { super.finalize(); }
    }

    // OpenJDK 25 uses a separate disposer for these four concrete implementations.
    @Test void concreteCleanupHooksLeaveLiveStreamsUsableUntilClose(@TempDir Path dir) throws Throwable {
        var file = dir.resolve("pixels").toFile();
        try (var output = new FileOutput(file)) {
            output.writeByte(1);
            output.cleanup();
            output.writeByte(2);
        }
        byte[] bytes = Files.readAllBytes(file.toPath());
        assertArrayEquals(new byte[]{1, 2}, bytes);
        try (var input = new FileInput(file);
             var memory = new MemoryInput(new ByteArrayInputStream(bytes));
             var cache = new CacheInput(new ByteArrayInputStream(bytes), dir.toFile())) {
            for (var stream : List.of(input, memory, cache)) assertEquals(1, stream.read());
            input.cleanup();
            memory.cleanup();
            cache.cleanup();
            for (var stream : List.of(input, memory, cache)) {
                assertEquals(2, stream.read());
                stream.seek(0);
                assertEquals(258, stream.readUnsignedShort());
            }
        }
        try (var files = Files.list(dir)) {
            assertEquals(List.of(file.toPath()), files.toList());
        }
    }
}
