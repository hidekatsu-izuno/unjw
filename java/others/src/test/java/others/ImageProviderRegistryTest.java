// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.imageio.*;
import javax.imageio.spi.*;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImageProviderRegistryTest {
    private final ServiceRegistry registry = new ServiceRegistry(
            List.<Class<?>>of(ImageReaderSpi.class, ImageWriterSpi.class).iterator());

    @Test void clearingOneCategoryLeavesWritersAvailableForReuse() {
        var png = ImageIO.getImageReadersByFormatName("png").next();
        var gif = ImageIO.getImageReadersByFormatName("gif").next();
        var writer = ImageIO.getImageWritersByFormatName("png").next();
        try {
            var first = png.getOriginatingProvider();
            var second = gif.getOriginatingProvider();
            var output = writer.getOriginatingProvider();
            var categories = new HashSet<Class<?>>();
            registry.getCategories().forEachRemaining(categories::add);
            assertEquals(Set.of(ImageReaderSpi.class, ImageWriterSpi.class), categories);
            registry.registerServiceProviders(List.of(first, second, output).iterator());
            ServiceRegistry.Filter ownsPng = item -> ((ImageReaderSpi) item).isOwnReader(png);
            assertTrue(ownsPng.filter(first));
            assertFalse(ownsPng.filter(second));
            var matches = registry.getServiceProviders(ImageReaderSpi.class, ownsPng, false);
            assertSame(first, matches.next());
            assertFalse(matches.hasNext());
            registry.deregisterAll(ImageReaderSpi.class);
            assertFalse(registry.contains(first));
            assertFalse(registry.contains(second));
            assertTrue(registry.contains(output));
            assertTrue(registry.registerServiceProvider(first, ImageReaderSpi.class));
            registry.deregisterAll();
            assertFalse(registry.contains(output));
            assertFalse(registry.contains(first));
        } finally {
            png.dispose();
            gif.dispose();
            writer.dispose();
        }
    }

    @Test void discoveryRejectsClassesOutsideTheImageServiceCategories() {
        assertThrows(IllegalArgumentException.class, () -> ServiceRegistry.lookupProviders(String.class));
        assertThrows(IllegalArgumentException.class,
                () -> ServiceRegistry.lookupProviders(String.class, getClass().getClassLoader()));
        var registry = IIORegistry.getDefaultInstance();
        registry.registerApplicationClasspathSpis();
        assertTrue(registry.getServiceProviders(ImageInputStreamSpi.class, true).hasNext());
    }

    private static final class Descriptor extends ImageReaderWriterSpi {
        Descriptor() { super(); }
        Descriptor(String[] names, String[] suffixes, String[] types) {
            super("sample", "1", names, suffixes, types, "sample.Codec",
                    false, null, null, null, null, true, null, null, null, null);
        }
        public String getDescription(Locale locale) { return "sample codec"; }
    }

    @Test void providerTakesASnapshotOfFormatNamesAndAliases() {
        String[] names = {"test"}, suffixes = {"t"}, types = {"image/test"};
        var provider = new Descriptor(names, suffixes, types);
        names[0] = suffixes[0] = types[0] = "changed";
        assertArrayEquals(new String[]{"test"}, provider.getFormatNames());
        assertArrayEquals(new String[]{"t"}, provider.getFileSuffixes());
        assertArrayEquals(new String[]{"image/test"}, provider.getMIMETypes());
        provider.getFormatNames()[0] = "again";
        assertEquals("test", provider.getFormatNames()[0]);
        assertTrue(provider.isStandardImageMetadataFormatSupported());
        assertFalse(provider.isStandardStreamMetadataFormatSupported());
        assertThrows(IllegalArgumentException.class, () -> new Descriptor(new String[0], suffixes, types));
        assertNull(new Descriptor().getPluginClassName());
    }

    private static class Provider extends IIOServiceProvider {
        Provider() { super(); }
        Provider(String vendor, String version) { super(vendor, version); }
        public String getDescription(Locale locale) { return "sample"; }
    }

    @Test void explicitProviderRejectsMissingIdentityAndKeepsItAcrossCallbacks() {
        assertNull(new Provider().getVendorName());
        assertThrows(IllegalArgumentException.class, () -> new Provider(null, "1"));
        assertThrows(IllegalArgumentException.class, () -> new Provider("sample", null));
        IIOServiceProvider provider = new Provider("sample", "1");
        provider.onRegistration(registry, ImageReaderSpi.class);
        provider.onDeregistration(registry, ImageReaderSpi.class);
        assertEquals("sample", provider.getVendorName());
        assertEquals("1", provider.getVersion());
    }

    private static class MemoryOutput extends ImageOutputStreamSpi {
        final List<String> events = new ArrayList<>();
        MemoryOutput() { super("sample", "1", java.io.OutputStream.class); }
        public String getDescription(Locale locale) { return "memory"; }
        public ImageOutputStream createOutputStreamInstance(Object output, boolean cache, java.io.File dir) {
            return new MemoryCacheImageOutputStream((java.io.OutputStream) output);
        }
        public void onRegistration(ServiceRegistry owner, Class<?> category) {
            super.onRegistration(owner, category);
            events.add("registered " + owner.contains(this));
        }
        public void onDeregistration(ServiceRegistry owner, Class<?> category) {
            super.onDeregistration(owner, category);
            events.add("removed " + owner.contains(this));
        }
    }

    @Test void replacingAnOutputProviderUnregistersTheOldInstanceBeforePublishingTheNewOne() throws Exception {
        var local = new ServiceRegistry(List.<Class<?>>of(ImageOutputStreamSpi.class).iterator());
        var old = new MemoryOutput();
        var current = new MemoryOutput();
        assertTrue(local.registerServiceProvider(old, ImageOutputStreamSpi.class));
        assertFalse(local.registerServiceProvider(current, ImageOutputStreamSpi.class));
        assertEquals(List.of("registered true", "removed false"), old.events);
        var selected = local.getServiceProviderByClass(MemoryOutput.class);
        assertSame(current, selected);
        var bytes = new java.io.ByteArrayOutputStream();
        try (var stream = selected.createOutputStreamInstance(bytes)) {
            stream.writeShort(0x0247);
        }
        assertArrayEquals(new byte[]{2, 71}, bytes.toByteArray());
        local.deregisterAll(ImageOutputStreamSpi.class);
        assertEquals(old.events, current.events);
    }

    private static class PngTranscoder extends ImageTranscoderSpi {
        private final ImageReader reader;
        private final ImageWriter writer;
        PngTranscoder(ImageReader reader, ImageWriter writer) {
            super();
            this.reader = reader;
            this.writer = writer;
        }
        public String getDescription(Locale locale) { return "PNG"; }
        public String getReaderServiceProviderName() { return reader.getOriginatingProvider().getClass().getName(); }
        public String getWriterServiceProviderName() { return writer.getOriginatingProvider().getClass().getName(); }
        public ImageTranscoder createTranscoderInstance() { return writer; }
    }

    @Test void matchingTranscoderConvertsPngMetadataToAnIndependentTree() throws Exception {
        var reader = ImageIO.getImageReadersByFormatName("png").next();
        var writer = ImageIO.getImageWritersByFormatName("png").next();
        var local = new ServiceRegistry(List.<Class<?>>of(ImageTranscoderSpi.class).iterator());
        try {
            local.registerServiceProvider(new PngTranscoder(reader, writer));
            ImageTranscoderSpi provider = local.getServiceProviders(ImageTranscoderSpi.class, true).next();
            assertEquals(reader.getOriginatingProvider().getClass().getName(), provider.getReaderServiceProviderName());
            assertEquals(writer.getOriginatingProvider().getClass().getName(), provider.getWriterServiceProviderName());
            ImageTranscoder converter = provider.createTranscoderInstance();
            var type = ImageTypeSpecifier.createFromBufferedImageType(java.awt.image.BufferedImage.TYPE_INT_RGB);
            var param = writer.getDefaultWriteParam();
            var original = writer.getDefaultImageMetadata(type, param);
            var result = converter.convertImageMetadata(original, type, param);
            assertNotSame(original, result);
            assertEquals(original.getNativeMetadataFormatName(), result.getNativeMetadataFormatName());
            assertNull(converter.convertStreamMetadata(original, param));
        } finally {
            local.deregisterAll();
            writer.dispose();
            reader.dispose();
        }
    }
}
