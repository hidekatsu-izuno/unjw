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
            var supported = InvocationEvidence.observed(SupportedValuesAttribute.class, allowed);
            assertEquals(CopiesSupported.class, supported.getCategory());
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
            var states = new java.util.ArrayList<Attribute>();
            PrintJobAttributeListener jobs = change -> states.add(change.getAttributes().get(JobState.class));
            jobs.attributeUpdate(state);
            assertSame(job, state.getPrintJob());
            assertEquals(JobState.COMPLETED, state.getAttributes().get(JobState.class));
            var update = new PrintServiceAttributeEvent(service, service.getAttributes());
            PrintServiceAttributeListener devices = change -> states.add(change.getAttributes().get(ColorSupported.class));
            devices.attributeUpdate(update);
            assertEquals(java.util.List.of(JobState.COMPLETED, ColorSupported.SUPPORTED), states);
            assertSame(service, update.getPrintService());
            assertEquals(service.getAttributes(), update.getAttributes());
        } finally {
            stream.dispose();
        }
    }

    private static final class Listener extends PrintJobAdapter {
        final java.util.List<Integer> events = new java.util.ArrayList<>();
        Listener() { super(); }
        @Override public void printJobCompleted(PrintJobEvent event) {
            super.printJobCompleted(event);
            events.add(event.getPrintEventType());
        }
        @Override public void printJobFailed(PrintJobEvent event) {
            super.printJobFailed(event);
            events.add(event.getPrintEventType());
        }
        @Override public void printJobCanceled(PrintJobEvent event) {
            super.printJobCanceled(event);
            events.add(event.getPrintEventType());
        }
        @Override public void printDataTransferCompleted(PrintJobEvent event) {
            super.printDataTransferCompleted(event);
            events.add(event.getPrintEventType());
        }
        @Override public void printJobNoMoreEvents(PrintJobEvent event) {
            super.printJobNoMoreEvents(event);
            events.add(event.getPrintEventType());
        }
        @Override public void printJobRequiresAttention(PrintJobEvent event) {
            super.printJobRequiresAttention(event);
            events.add(event.getPrintEventType());
        }
    }

    @Test void adapterKeepsTheOrderOfTransferAttentionAndTerminalEvents() {
        var stream = postscript().getPrintService(new ByteArrayOutputStream());
        try {
            for (int terminal : new int[]{PrintJobEvent.JOB_CANCELED, PrintJobEvent.JOB_COMPLETE, PrintJobEvent.JOB_FAILED}) {
                var job = stream.createPrintJob();
                var recorder = new Listener();
                PrintJobListener listener = recorder;
                listener.printDataTransferCompleted(new PrintJobEvent(job, PrintJobEvent.DATA_TRANSFER_COMPLETE));
                listener.printJobRequiresAttention(new PrintJobEvent(job, PrintJobEvent.REQUIRES_ATTENTION));
                var outcome = new PrintJobEvent(job, terminal);
                switch (terminal) {
                    case PrintJobEvent.JOB_CANCELED -> listener.printJobCanceled(outcome);
                    case PrintJobEvent.JOB_COMPLETE -> listener.printJobCompleted(outcome);
                    case PrintJobEvent.JOB_FAILED -> listener.printJobFailed(outcome);
                }
                listener.printJobNoMoreEvents(new PrintJobEvent(job, PrintJobEvent.NO_MORE_EVENTS));
                assertEquals(java.util.List.of(PrintJobEvent.DATA_TRANSFER_COMPLETE, PrintJobEvent.REQUIRES_ATTENTION,
                        terminal, PrintJobEvent.NO_MORE_EVENTS), recorder.events);
            }
        } finally { stream.dispose(); }
    }

    @Test void printableWritesOnePostscriptPageAndNotifiesOnlyRegisteredListeners() throws Exception {
        var bytes = new ByteArrayOutputStream();
        var stream = postscript().getPrintService(bytes);
        try {
            PrintService service = stream;
            PrintServiceAttributeListener serviceListener = event -> fail("service attributes unchanged");
            service.addPrintServiceAttributeListener(serviceListener);
            DocPrintJob job = service.createPrintJob();
            var active = new Listener();
            var detached = new Listener();
            job.addPrintJobListener(active);
            job.addPrintJobListener(detached);
            job.removePrintJobListener(detached);
            PrintJobAttributeListener changes = event -> fail("listener removed before submission");
            job.addPrintJobAttributeListener(changes, new HashPrintJobAttributeSet(JobState.PENDING));
            job.removePrintJobAttributeListener(changes);
            java.awt.print.Printable page = (graphics, format, index) -> {
                if (index > 0) return java.awt.print.Printable.NO_SUCH_PAGE;
                graphics.drawRect(80, 80, 12, 18);
                return java.awt.print.Printable.PAGE_EXISTS;
            };
            Doc doc = new SimpleDoc(page, DocFlavor.SERVICE_FORMATTED.PRINTABLE, null);
            var request = new HashPrintRequestAttributeSet(new JobName("test-page", Locale.ROOT));
            job.print(doc, request);
            String postscript = bytes.toString(java.nio.charset.StandardCharsets.ISO_8859_1);
            assertTrue(postscript.startsWith("%!PS-Adobe"));
            assertEquals(1, postscript.lines().filter(line -> line.startsWith("%%Page:")).count());
            assertEquals(request.get(JobName.class), job.getAttributes().get(JobName.class));
            assertTrue(active.events.contains(PrintJobEvent.JOB_COMPLETE));
            assertTrue(detached.events.isEmpty());
            service.removePrintServiceAttributeListener(serviceListener);
            assertThrows(PrintException.class, () -> job.print(doc, request));
        } finally { stream.dispose(); }
    }

    @Test void unsupportedFlavorAndPrematureCancelDoNotEmitPostscript() {
        var bytes = new ByteArrayOutputStream();
        var stream = postscript().getPrintService(bytes);
        try {
            var job = stream.createPrintJob();
            var cancellable = assertInstanceOf(CancelablePrintJob.class, job);
            assertThrows(PrintException.class, cancellable::cancel);
            var listener = new Listener();
            job.addPrintJobListener(listener);
            var flavor = new DocFlavor.BYTE_ARRAY("application/x-unknown");
            var doc = new SimpleDoc(new byte[]{1, 2}, flavor, null);
            var error = assertThrows(PrintException.class, () -> job.print(doc, null));
            assertArrayEquals(new DocFlavor[]{flavor}, assertInstanceOf(FlavorException.class, error).getUnsupportedFlavors());
            assertTrue(listener.events.contains(PrintJobEvent.JOB_FAILED));
            assertEquals(0, bytes.size());
        } finally { stream.dispose(); }
    }

    @Test void strictFidelityReportsTheUnsupportedCategory() {
        var output = new ByteArrayOutputStream();
        var stream = postscript().getPrintService(output);
        try {
            var attributes = new HashPrintRequestAttributeSet(Fidelity.FIDELITY_TRUE);
            attributes.add(new JobPriority(79));
            var flavor = DocFlavor.SERVICE_FORMATTED.PRINTABLE;
            assertNotNull(stream.getUnsupportedAttributes(flavor, attributes).get(JobPriority.class));
            java.awt.print.Printable empty = (g, f, i) -> java.awt.print.Printable.NO_SUCH_PAGE;
            var doc = new SimpleDoc(empty, flavor, null);
            var error = assertThrows(PrintException.class, () -> stream.createPrintJob().print(doc, attributes));
            var unsupported = assertInstanceOf(AttributeException.class, error);
            assertArrayEquals(new Class<?>[]{JobPriority.class}, unsupported.getUnsupportedAttributes());
            assertNull(unsupported.getUnsupportedValues());
            assertEquals(0, output.size());
        } finally { stream.dispose(); }
    }
}
