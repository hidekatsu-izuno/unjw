// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.print.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.print.*;
import javax.print.attribute.*;
import javax.print.event.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintBookTest {
    private static final DocFlavor PAGE = DocFlavor.SERVICE_FORMATTED.PRINTABLE;
    private static final DocFlavor BOOK = DocFlavor.SERVICE_FORMATTED.PAGEABLE;
    private static final String FORMAT = "application/postscript";

    private record Pages(Doc getDoc, MultiDoc next) implements MultiDoc {}

    private static StreamPrintService service(OutputStream output) {
        var factories = PrinterJob.lookupStreamPrintServices(FORMAT);
        assertTrue(factories.length > 0);
        return factories[0].getPrintService(output);
    }

    // The JDK stream provider accepts a Pageable. Adapt the linked documents to a
    // single Book so their page order and job boundaries are visible in PostScript.
    private static class Batch implements MultiDocPrintJob {
        final DocPrintJob delegate;
        Batch(PrintService service) { delegate = service.createPrintJob(); }
        public void print(MultiDoc pages, PrintRequestAttributeSet attributes) throws PrintException {
            var book = new Book();
            try {
                while (pages != null) {
                    var doc = pages.getDoc();
                    if (!PAGE.equals(doc.getDocFlavor())) throw new PrintException("Expected a printable page");
                    book.append((Printable) doc.getPrintData(), new PageFormat());
                    pages = pages.next();
                }
            } catch (IOException e) { throw new PrintException(e); }
            print(new SimpleDoc(book, BOOK, null), attributes);
        }
        public void print(Doc doc, PrintRequestAttributeSet attrs) throws PrintException { delegate.print(doc, attrs); }
        public PrintService getPrintService() { return delegate.getPrintService(); }
        public PrintJobAttributeSet getAttributes() { return delegate.getAttributes(); }
        public void addPrintJobListener(PrintJobListener listener) { delegate.addPrintJobListener(listener); }
        public void removePrintJobListener(PrintJobListener listener) { delegate.removePrintJobListener(listener); }
        public void addPrintJobAttributeListener(PrintJobAttributeListener listener, PrintJobAttributeSet attrs) {
            delegate.addPrintJobAttributeListener(listener, attrs);
        }
        public void removePrintJobAttributeListener(PrintJobAttributeListener listener) {
            delegate.removePrintJobAttributeListener(listener);
        }
    }

    private static final class BookPrinter extends StreamPrintService implements MultiDocPrintService {
        private final StreamPrintService printer;
        BookPrinter(OutputStream output) { super(output); printer = service(output); }
        public String getName() { return printer.getName(); }
        public String getOutputFormat() { return printer.getOutputFormat(); }
        public MultiDocPrintJob createMultiDocPrintJob() { return new Batch(printer); }
        public DocPrintJob createPrintJob() { return printer.createPrintJob(); }
        public void addPrintServiceAttributeListener(PrintServiceAttributeListener l) { printer.addPrintServiceAttributeListener(l); }
        public void removePrintServiceAttributeListener(PrintServiceAttributeListener l) { printer.removePrintServiceAttributeListener(l); }
        public PrintServiceAttributeSet getAttributes() { return printer.getAttributes(); }
        public <T extends PrintServiceAttribute> T getAttribute(Class<T> type) { return printer.getAttribute(type); }
        public DocFlavor[] getSupportedDocFlavors() { return printer.getSupportedDocFlavors(); }
        public boolean isDocFlavorSupported(DocFlavor f) { return printer.isDocFlavorSupported(f); }
        public Class<?>[] getSupportedAttributeCategories() { return printer.getSupportedAttributeCategories(); }
        public boolean isAttributeCategorySupported(Class<? extends Attribute> type) {
            return printer.isAttributeCategorySupported(type);
        }
        public Object getDefaultAttributeValue(Class<? extends Attribute> type) { return printer.getDefaultAttributeValue(type); }
        public Object getSupportedAttributeValues(Class<? extends Attribute> type, DocFlavor f, AttributeSet attrs) {
            return printer.getSupportedAttributeValues(type, f, attrs);
        }
        public boolean isAttributeValueSupported(Attribute a, DocFlavor f, AttributeSet attrs) {
            return printer.isAttributeValueSupported(a, f, attrs);
        }
        public AttributeSet getUnsupportedAttributes(DocFlavor f, AttributeSet attrs) {
            return printer.getUnsupportedAttributes(f, attrs);
        }
        public ServiceUIFactory getServiceUIFactory() { return printer.getServiceUIFactory(); }
        @Override public void dispose() { printer.dispose(); super.dispose(); }
    }

    private static class Local extends PrintServiceLookup {
        private final BookPrinter printer;
        Local(BookPrinter printer) { super(); this.printer = printer; }
        public PrintService getDefaultPrintService() { return printer; }
        public PrintService[] getPrintServices() { return new PrintService[]{printer}; }
        public PrintService[] getPrintServices(DocFlavor f, AttributeSet attrs) {
            return printer.isDocFlavorSupported(f) && printer.getUnsupportedAttributes(f, attrs) == null
                    ? getPrintServices() : new PrintService[0];
        }
        public MultiDocPrintService[] getMultiDocPrintServices(DocFlavor[] flavors, AttributeSet attrs) {
            for (var flavor : flavors) {
                if (!PAGE.equals(flavor) || getPrintServices(flavor, attrs).length == 0)
                    return new MultiDocPrintService[0];
            }
            return new MultiDocPrintService[]{printer};
        }
    }

    private static Doc page(int expected, Set<Integer> visited) {
        Printable printable = (graphics, format, index) -> {
            assertEquals(expected, index);
            visited.add(index);
            graphics.drawLine(80, 80, 120, 100 + index);
            return Printable.PAGE_EXISTS;
        };
        return new SimpleDoc(printable, PAGE, null);
    }

    @Test void batchPrintsBothDocumentsInOneStreamInPageOrder() throws Exception {
        var output = new ByteArrayOutputStream();
        var printer = new BookPrinter(output);
        try {
            PrintServiceLookup lookup = new Local(printer);
            assertSame(printer, lookup.getDefaultPrintService());
            assertArrayEquals(lookup.getPrintServices(), lookup.getPrintServices(BOOK, null));
            assertEquals(0, lookup.getMultiDocPrintServices(new DocFlavor[]{PAGE, DocFlavor.STRING.TEXT_PLAIN}, null).length);
            var selected = lookup.getMultiDocPrintServices(new DocFlavor[]{PAGE, PAGE}, null);
            var order = new LinkedHashSet<Integer>();
            MultiDoc pages = new Pages(page(0, order), new Pages(page(1, order), null));
            selected[0].createMultiDocPrintJob().print(pages, null);
            assertEquals(List.of(0, 1), List.copyOf(order));
            var text = output.toString(StandardCharsets.ISO_8859_1);
            assertEquals(1, text.lines().filter(s -> s.startsWith("%!PS-Adobe")).count());
            assertEquals(2, text.lines().filter(s -> s.startsWith("%%Page:")).count());
            assertSame(output, printer.getOutputStream());
        } finally { printer.dispose(); }
        assertTrue(printer.isDisposed());
    }

    @Test void replacingAnAbsentPageLeavesTheBookUnmodified() {
        Book book = new Book();
        var format = new PageFormat();
        Printable blank = (graphics, layout, index) -> Printable.PAGE_EXISTS;
        book.append(blank, format);
        var replacement = new PageFormat();
        replacement.setOrientation(PageFormat.LANDSCAPE);
        assertThrows(IndexOutOfBoundsException.class, () -> book.setPage(1, blank, replacement));
        assertEquals(1, book.getNumberOfPages());
        assertSame(format, book.getPageFormat(0));
        book.setPage(0, blank, replacement);
        assertEquals(PageFormat.LANDSCAPE, book.getPageFormat(0).getOrientation());
    }

    @Test void printerValidatesTheImageableAreaWithoutMutatingTheOriginalPaper() throws Exception {
        var sink = service(new ByteArrayOutputStream());
        try {
            PrinterJob job = PrinterJob.getPrinterJob();
            job.setPrintService(sink);
            var format = job.defaultPage(new PageFormat());
            Paper paper = (Paper) format.getPaper().clone();
            paper.setImageableArea(-15, -10, paper.getWidth() + 40, paper.getHeight() + 10);
            format.setPaper(paper);
            var validated = job.validatePage(format);
            assertTrue(validated.getImageableWidth() <= validated.getWidth());
            assertTrue(validated.getImageableHeight() <= validated.getHeight());
            assertEquals(-15, format.getImageableX());
            assertEquals(System.getProperty("user.name"), job.getUserName());
            job.setPrintable((g, page, index) -> Printable.NO_SUCH_PAGE);
            job.print();
        } finally { sink.dispose(); }
    }
}
