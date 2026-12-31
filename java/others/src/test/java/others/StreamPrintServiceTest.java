// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.ByteArrayOutputStream;
import java.io.StringReader;
import java.util.Arrays;
import java.util.Locale;
import javax.print.*;
import javax.print.attribute.*;
import javax.print.attribute.standard.*;
import javax.print.event.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class StreamPrintServiceTest {
    private static StreamPrintServiceFactory postscript() {
        var factories = StreamPrintServiceFactory.lookupStreamPrintServiceFactories(
                DocFlavor.SERVICE_FORMATTED.PRINTABLE, "application/postscript");
        assertTrue(factories.length > 0);
        return factories[0];
    }

    @Test
    void factoryAndServiceAgreeAboutOutputAndSupportedInputs() {
        var factory = postscript();
        var output = new ByteArrayOutputStream();
        StreamPrintService stream = factory.getPrintService(output);
        try {
            assertFalse(stream.isDisposed());
            assertEquals("application/postscript", factory.getOutputFormat());
            assertEquals(factory.getOutputFormat(), stream.getOutputFormat());
            assertSame(output, stream.getOutputStream());
            PrintService service = stream;
            assertFalse(service.getName().isBlank());
            assertTrue(service.equals(stream));
            assertEquals(stream.hashCode(), service.hashCode());
            assertArrayEquals(factory.getSupportedDocFlavors(), service.getSupportedDocFlavors());
            assertTrue(service.isDocFlavorSupported(DocFlavor.SERVICE_FORMATTED.PRINTABLE));
            assertFalse(service.isDocFlavorSupported(new DocFlavor.INPUT_STREAM("application/x-unknown")));
            assertEquals(ColorSupported.SUPPORTED, service.getAttribute(ColorSupported.class));
            assertEquals(ColorSupported.SUPPORTED, service.getAttributes().get(ColorSupported.class));
            assertNull(service.getServiceUIFactory());
        } finally {
            stream.dispose();
        }
        assertTrue(stream.isDisposed());
        assertEquals(0, output.size());
    }

    @Test
    void supportedCopiesPassAttributeValidation() {
        StreamPrintService stream = postscript().getPrintService(new ByteArrayOutputStream());
        try {
            PrintService service = stream;
            assertTrue(Arrays.asList(service.getSupportedAttributeCategories()).contains(Copies.class));
            assertTrue(service.isAttributeCategorySupported(Copies.class));
            assertEquals(new Copies(1), service.getDefaultAttributeValue(Copies.class));
            var flavor = DocFlavor.SERVICE_FORMATTED.PRINTABLE;
            var allowed = assertInstanceOf(CopiesSupported.class,
                    service.getSupportedAttributeValues(Copies.class, flavor, null));
            assertTrue(allowed.contains(2));
            assertTrue(service.isAttributeValueSupported(new Copies(2), flavor, null));
            assertNull(service.getUnsupportedAttributes(flavor, new HashPrintRequestAttributeSet(new Copies(2))));
            assertThrows(IllegalArgumentException.class,
                    () -> service.getUnsupportedAttributes(new DocFlavor.URL("application/x-unknown"), null));
        } finally {
            stream.dispose();
        }
    }

    @Test
    void documentTextAndMetadataMatchTheRepresentation() throws Exception {
        char[] payload = "test".toCharArray();
        var name = new DocumentName("title", Locale.ROOT);
        SimpleDoc doc = new SimpleDoc(payload, new DocFlavor.CHAR_ARRAY("text/plain"), new HashDocAttributeSet(name));
        assertSame(payload, doc.getPrintData());
        assertEquals(name, doc.getAttributes().get(DocumentName.class));
        assertThrows(UnmodifiableSetException.class, () -> doc.getAttributes().clear());
        try (var reader = doc.getReaderForText()) {
            assertEquals('t', reader.read());
            assertEquals('e', doc.getReaderForText().read());
        }
        var input = new StringReader("data");
        assertSame(input, new SimpleDoc(input, new DocFlavor.READER("text/plain"), null).getReaderForText());
    }

    @Test
    void eventViewsRetainThePrintJobAndService() {
        var stream = postscript().getPrintService(new ByteArrayOutputStream());
        try {
            PrintService service = stream;
            DocPrintJob job = service.createPrintJob();
            PrintJobEvent notification = new PrintJobEvent(job, PrintJobEvent.JOB_COMPLETE);
            assertEquals(PrintJobEvent.JOB_COMPLETE, notification.getPrintEventType());
            assertSame(job, notification.getPrintJob());
            PrintEvent event = new PrintEvent(job);
            assertSame(job, event.getSource());
            assertTrue(event.toString().contains(job.toString()));
            var attributes = new HashPrintJobAttributeSet(JobState.COMPLETED);
            var state = new PrintJobAttributeEvent(job, attributes);
            assertSame(job, state.getPrintJob());
            assertEquals(JobState.COMPLETED, state.getAttributes().get(JobState.class));
            var update = new PrintServiceAttributeEvent(service, service.getAttributes());
            assertSame(service, update.getPrintService());
            assertEquals(service.getAttributes(), update.getAttributes());
        } finally {
            stream.dispose();
        }
    }
}
