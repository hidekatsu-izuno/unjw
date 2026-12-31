// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.image.BufferedImage;
import java.awt.print.*;
import java.io.*;
import java.net.URI;
import javax.print.*;
import javax.print.attribute.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintSetupTest {
    static class Preview extends PrintJob {
        final BufferedImage page = new BufferedImage(100, 50, BufferedImage.TYPE_INT_RGB);
        boolean closed;
        Preview() { super(); }
        public Graphics getGraphics() { return closed ? null : page.createGraphics(); }
        public Dimension getPageDimension() { return new Dimension(page.getWidth(), page.getHeight()); }
        public int getPageResolution() { return 72; }
        public boolean lastPageFirst() { return false; }
        public void end() { closed = true; }
    }

    @Test void printerSelectionIsCopiedAndEndStopsPageAllocation() {
        var options = new JobAttributes();
        options.setPrinter("local-preview");
        var copy = new JobAttributes(options);
        options.setPrinter("other");
        assertEquals("local-preview", copy.getPrinter());
        assertTrue(copy.toString().contains(",printer=local-preview,"));
        var preview = new Preview();
        PrintJob job = preview;
        Graphics g = job.getGraphics();
        try {
            g.setColor(Color.GREEN);
            g.fillRect(0, 0, 100, 50);
        } finally { g.dispose(); }
        job.end();
        assertNull(job.getGraphics());
        assertEquals(Color.GREEN.getRGB(), preview.page.getRGB(99, 49));
    }

    static class CancelDialogs extends PrinterJob {
        final PrinterJob delegate = PrinterJob.getPrinterJob();
        int requests;
        PageFormat last;
        CancelDialogs() { super(); }
        public boolean printDialog() { requests++; return false; }
        public PageFormat pageDialog(PageFormat page) { last = page; return page; }
        public void setPrintable(Printable task) { delegate.setPrintable(task); }
        public void setPrintable(Printable task, PageFormat page) { delegate.setPrintable(task, page); }
        public void setPageable(Pageable book) { delegate.setPageable(book); }
        public PageFormat defaultPage(PageFormat page) { return delegate.defaultPage(page); }
        public PageFormat validatePage(PageFormat page) { return delegate.validatePage(page); }
        public void print() { fail("unexpected print request"); }
        public void setCopies(int copies) { delegate.setCopies(copies); }
        public int getCopies() { return delegate.getCopies(); }
        public String getUserName() { return delegate.getUserName(); }
        public void setJobName(String name) { delegate.setJobName(name); }
        public String getJobName() { return delegate.getJobName(); }
        public void cancel() { delegate.cancel(); }
        public boolean isCancelled() { return delegate.isCancelled(); }
    }

    @Test void attributeOverloadsValidateBeforeOpeningAndPreserveCancellation() {
        for (var service : PrinterJob.lookupPrintServices())
            assertTrue(service.isDocFlavorSupported(DocFlavor.SERVICE_FORMATTED.PAGEABLE));
        var dialogs = new CancelDialogs();
        PrinterJob job = dialogs;
        assertThrows(NullPointerException.class, () -> job.printDialog(null));
        assertThrows(NullPointerException.class, () -> job.pageDialog((PrintRequestAttributeSet) null));
        assertNull(dialogs.last);
        var attributes = new HashPrintRequestAttributeSet();
        assertFalse(job.printDialog(attributes));
        assertEquals(1, dialogs.requests);
        PageFormat result = job.pageDialog(attributes);
        assertSame(dialogs.last, result);
        assertEquals(job.defaultPage().getWidth(), result.getWidth());
        var custom = new PageFormat();
        custom.setOrientation(PageFormat.LANDSCAPE);
        assertSame(custom, job.pageDialog(custom));
        assertTrue(attributes.isEmpty());
    }

    static class UnsupportedDestination extends PrintException implements URIException {
        final URI uri;
        UnsupportedDestination(URI uri) { this.uri = uri; }
        public URI getUnsupportedURI() { return uri; }
        public int getReason() { return URISchemeNotSupported; }
    }

    static class LocalOutput extends StreamPrintServiceFactory {
        final StreamPrintServiceFactory provider;
        LocalOutput() { super(); provider = PrinterJob.lookupStreamPrintServices("application/postscript")[0]; }
        public String getOutputFormat() { return provider.getOutputFormat(); }
        public DocFlavor[] getSupportedDocFlavors() { return provider.getSupportedDocFlavors(); }
        public StreamPrintService getPrintService(OutputStream out) { return provider.getPrintService(out); }
        StreamPrintService open(URI uri, OutputStream out) throws PrintException {
            if (!"memory".equals(uri.getScheme())) throw new UnsupportedDestination(uri);
            return getPrintService(out);
        }
    }

    @Test void rejectedDestinationCanBeRetriedInMemory() throws Exception {
        var local = new LocalOutput();
        var out = new ByteArrayOutputStream();
        var destination = new javax.print.attribute.standard.Destination(URI.create("fixture:/archive"));
        var error = assertThrows(PrintException.class, () -> local.open(destination.getURI(), out));
        var problem = assertInstanceOf(URIException.class, error);
        assertEquals(URIException.URISchemeNotSupported, problem.getReason());
        assertEquals(destination.getURI(), problem.getUnsupportedURI());
        var stream = local.open(new URI("memory", null, problem.getUnsupportedURI().getPath(), null), out);
        try {
            assertSame(out, stream.getOutputStream());
            assertEquals(local.getOutputFormat(), stream.getOutputFormat());
            assertArrayEquals(local.getSupportedDocFlavors(), stream.getSupportedDocFlavors());
        } finally { stream.dispose(); }
    }

    static class AboutPanel extends ServiceUIFactory {
        AboutPanel() { super(); }
        public String[] getUIClassNamesForRole(int role) {
            return role == ABOUT_UIROLE ? new String[]{PANEL_UI} : null;
        }
        public Object getUI(int role, String type) {
            return role == ABOUT_UIROLE && PANEL_UI.equals(type) ? new Panel() : null;
        }
    }

    static class PreviewUI extends ServiceUI {
        PreviewUI() { super(); }
        Panel panel(ServiceUIFactory factory, int role) {
            String[] types = factory.getUIClassNamesForRole(role);
            if (types == null) return null;
            for (var type : types) if (factory.getUI(role, type) instanceof Panel panel) return panel;
            return null;
        }
    }

    @Test void panelLookupHonorsRoleAndPresentationType() {
        ServiceUIFactory factory = new AboutPanel();
        var preview = new PreviewUI();
        assertNull(preview.panel(factory, ServiceUIFactory.ADMIN_UIROLE));
        assertNull(factory.getUI(ServiceUIFactory.ABOUT_UIROLE, ServiceUIFactory.DIALOG_UI));
        var panel = preview.panel(factory, ServiceUIFactory.ABOUT_UIROLE);
        panel.add(new Canvas());
        assertEquals(1, panel.getComponentCount());
    }
}
