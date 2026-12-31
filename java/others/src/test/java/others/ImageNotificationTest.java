// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.Point;
import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
import javax.imageio.*;
import javax.imageio.event.*;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImageNotificationTest {
    private static final ImageTypeSpecifier GRAY = ImageTypeSpecifier.createFromBufferedImageType(BufferedImage.TYPE_BYTE_GRAY);

    private static <T> T listener(Class<T> type, Object source, List<String> events) {
        return type.cast(Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[]{type}, (proxy, method, args) -> {
            if (method.getName().equals("equals")) return proxy == args[0];
            assertSame(source, args[0]);
            events.add(method.getName());
            InvocationEvidence.record(method);
            return null;
        }));
    }

    private static class Reader extends ImageReader {
        Reader() { super(null); }
        public int getNumImages(boolean allowSearch) { return 1; }
        public int getWidth(int index) { return 8; }
        public int getHeight(int index) { return 6; }
        public Iterator<ImageTypeSpecifier> getImageTypes(int index) { return List.of(GRAY).iterator(); }
        public IIOMetadata getStreamMetadata() { return null; }
        public IIOMetadata getImageMetadata(int index) { return null; }
        public BufferedImage read(int index, ImageReadParam param) throws IOException {
            return getDestination(param, getImageTypes(index), getWidth(index), getHeight(index));
        }

        void warn(String key) { processWarningOccurred(Messages.class.getName(), key); }

        void checkInput(Object stream) {
            setInput(stream, true, true);
            assertSame(stream, input);
            assertTrue(seekForwardOnly);
            assertTrue(ignoreMetadata);
            assertEquals(0, minIndex);
            assertNull(originatingProvider);
            availableLocales = new Locale[]{Locale.JAPAN};
            setLocale(Locale.JAPAN);
            assertEquals(Locale.JAPAN, locale);
            abort();
            assertTrue(abortRequested());
            clearAbortRequest();
            assertFalse(abortRequested());
        }

        void checkRegions(ImageReadParam param) throws IOException {
            assertEquals(new Rectangle(1, 1, 6, 4), getSourceRegion(param, 8, 6));
            BufferedImage target = read(0, param);
            assertEquals(5, target.getWidth());
            assertEquals(3, target.getHeight());
            var source = new Rectangle();
            var dest = new Rectangle();
            computeRegions(param, 8, 6, target, source, dest);
            assertEquals(new Rectangle(1, 1, 6, 4), source);
            assertEquals(new Rectangle(2, 1, 3, 2), dest);
            param.setSourceBands(new int[]{1});
            assertThrows(IllegalArgumentException.class, () -> checkReadParamBandSettings(param, 1, 1));
        }

        void broadcast(BufferedImage image) {
            processSequenceStarted(0);
            processImageStarted(0);
            processImageProgress(25);
            processThumbnailStarted(0, 0);
            processThumbnailProgress(75);
            processPassStarted(image, 0, 0, 1, 0, 0, 1, 1, new int[]{0});
            processImageUpdate(image, 0, 0, 2, 2, 1, 1, new int[]{0});
            processPassComplete(image);
            processThumbnailPassStarted(image, 0, 0, 1, 0, 0, 1, 1, new int[]{0});
            processThumbnailUpdate(image, 0, 0, 2, 2, 1, 1, new int[]{0});
            processThumbnailPassComplete(image);
            processThumbnailComplete();
            processWarningOccurred("sample");
            processImageComplete();
            processSequenceComplete();
            processImageStarted(1);
            processReadAborted();
        }

        void checkEvents() {
            var events = new ArrayList<String>();
            var update = listener(IIOReadUpdateListener.class, this, events);
            var progress = listener(IIOReadProgressListener.class, this, events);
            var warning = listener(IIOReadWarningListener.class, this, events);
            addIIOReadUpdateListener(update);
            addIIOReadWarningListener(warning);
            addIIOReadProgressListener(progress);
            assertSame(update, updateListeners.getFirst());
            assertSame(progress, progressListeners.getFirst());
            assertSame(warning, warningListeners.getFirst());
            assertEquals(locale, warningLocales.getFirst());
            var image = GRAY.createBufferedImage(2, 2);
            broadcast(image);
            assertEquals(List.of("sequenceStarted", "imageStarted", "imageProgress",
                    "thumbnailStarted", "thumbnailProgress", "passStarted", "imageUpdate", "passComplete",
                    "thumbnailPassStarted", "thumbnailUpdate", "thumbnailPassComplete",
                    "thumbnailComplete", "warningOccurred", "imageComplete", "sequenceComplete",
                    "imageStarted", "readAborted"), events);
            events.clear();
            removeIIOReadUpdateListener(update);
            removeIIOReadWarningListener(warning);
            removeIIOReadProgressListener(progress);
            broadcast(image);
            assertTrue(events.isEmpty());
            addIIOReadUpdateListener(update);
            addIIOReadWarningListener(warning);
            addIIOReadProgressListener(progress);
            removeAllIIOReadUpdateListeners();
            removeAllIIOReadWarningListeners();
            removeAllIIOReadProgressListeners();
            broadcast(image);
            assertTrue(events.isEmpty());
        }
    }

    private static class Writer extends ImageWriter {
        Writer() { super(null); }
        public IIOMetadata getDefaultStreamMetadata(ImageWriteParam param) { return null; }
        public IIOMetadata getDefaultImageMetadata(ImageTypeSpecifier type, ImageWriteParam param) { return null; }
        public IIOMetadata convertStreamMetadata(IIOMetadata source, ImageWriteParam param) { return null; }
        public IIOMetadata convertImageMetadata(IIOMetadata source, ImageTypeSpecifier type, ImageWriteParam param) { return null; }
        public void write(IIOMetadata stream, IIOImage image, ImageWriteParam param) {
            throw new UnsupportedOperationException();
        }

        void warn(String key) { processWarningOccurred(3, Messages.class.getName(), key); }

        void checkOutput(Object stream) {
            setOutput(stream);
            assertSame(stream, output);
            assertNull(originatingProvider);
            availableLocales = new Locale[]{Locale.US};
            setLocale(Locale.US);
            assertEquals(Locale.US, locale);
            abort();
            assertTrue(abortRequested());
            clearAbortRequest();
            assertFalse(abortRequested());
        }

        void broadcast() {
            processImageStarted(0);
            processImageProgress(100);
            processImageComplete();
            processImageStarted(1);
            processThumbnailStarted(1, 0);
            processThumbnailProgress(50);
            processThumbnailComplete();
            processWarningOccurred(1, "sample");
            processWriteAborted();
        }

        void checkEvents() {
            var events = new ArrayList<String>();
            var progress = listener(IIOWriteProgressListener.class, this, events);
            var warning = listener(IIOWriteWarningListener.class, this, events);
            addIIOWriteProgressListener(progress);
            addIIOWriteWarningListener(warning);
            assertSame(progress, progressListeners.getFirst());
            assertSame(warning, warningListeners.getFirst());
            assertEquals(locale, warningLocales.getFirst());
            broadcast();
            assertEquals(List.of("imageStarted", "imageProgress", "imageComplete", "imageStarted",
                    "thumbnailStarted", "thumbnailProgress", "thumbnailComplete",
                    "warningOccurred", "writeAborted"), events);
            events.clear();
            removeIIOWriteProgressListener(progress);
            removeIIOWriteWarningListener(warning);
            broadcast();
            assertTrue(events.isEmpty());
            addIIOWriteProgressListener(progress);
            addIIOWriteWarningListener(warning);
            removeAllIIOWriteProgressListeners();
            removeAllIIOWriteWarningListeners();
            broadcast();
            assertTrue(events.isEmpty());
        }
    }

    @Test
    void subSamplingAndDestinationOffsetDetermineTheAllocatedSize() throws IOException {
        ImageReadParam param = new ImageReadParam();
        param.setSourceRegion(new Rectangle(1, 1, 6, 4));
        param.setSourceSubsampling(2, 2, 0, 0);
        param.setDestinationOffset(new Point(2, 1));
        new Reader().checkRegions(param);
    }

    @Test
    void removedReadListenersReceiveNoFurtherUpdates() throws IOException {
        var reader = new Reader();
        try (var input = new MemoryCacheImageInputStream(new ByteArrayInputStream(new byte[0]))) {
            reader.checkInput(input);
            reader.checkEvents();
        } finally {
            reader.dispose();
        }
    }

    @Test
    void removedWriteListenersReceiveNoFurtherUpdates() throws IOException {
        var writer = new Writer();
        try (var output = new MemoryCacheImageOutputStream(new ByteArrayOutputStream())) {
            writer.checkOutput(output);
            writer.checkEvents();
        } finally {
            writer.dispose();
        }
    }

    public static class Messages extends ListResourceBundle {
        protected Object[][] getContents() {
            return new Object[][]{{"short", "Incomplete image"}};
        }
    }

    @Test void warningKeysResolveBeforeDeliveryAndUnknownKeysDoNotNotify() {
        var reader = new Reader();
        var writer = new Writer();
        var warnings = new ArrayList<String>();
        reader.addIIOReadWarningListener((source, message) -> warnings.add(message));
        writer.addIIOWriteWarningListener((source, index, message) -> warnings.add(index + " " + message));
        reader.warn("short");
        writer.warn("short");
        assertThrows(IllegalArgumentException.class, () -> reader.warn("missing"));
        assertThrows(IllegalArgumentException.class, () -> writer.warn("missing"));
        assertEquals(List.of("Incomplete image", "3 Incomplete image"), warnings);
    }
}
