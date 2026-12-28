import java.awt.*;
import java.awt.print.*;
import javax.print.attribute.HashPrintRequestAttributeSet;
import javax.print.attribute.standard.*;

public class AwtRasterProbe implements Printable {
    PrinterJob job;
    int calls;
    public int print(Graphics g, PageFormat page, int i) throws PrinterException {
        if (!(g instanceof Graphics2D) || ((PrinterGraphics) g).getPrinterJob() != job)
            throw new PrinterException("wrong graphics");
        if (i > 0) return NO_SUCH_PAGE;
        calls++;
        // JDK-6546715: replacing the application clip cannot enlarge the
        // printable surface, even on a landscape page.
        g.setClip(0, 0, (int) page.getWidth(), (int) page.getHeight());
        g.setColor(Color.BLUE);
        g.fillRect(0, 0, (int) page.getWidth(), (int) page.getHeight());
        g.setColor(Color.RED);
        g.fillRect(4, 5, 9, 10);
        return PAGE_EXISTS;
    }
    public static void main(String[] args) throws Exception {
        AwtRasterProbe probe = new AwtRasterProbe();
        PrinterJob job = probe.job = PrinterJob.getPrinterJob();
        if (job.getPrintService() == null) throw new AssertionError("no IPP printer");
        Paper paper = new Paper();
        paper.setSize(40, 30);
        paper.setImageableArea(2, 3, 34, 22);
        PageFormat page = new PageFormat();
        page.setPaper(paper);
        job.setJobName("render");
        job.setPrintable(probe, page);
        job.print();
        page.setOrientation(PageFormat.LANDSCAPE);
        Book book = new Book();
        book.append(probe, page);
        job.setPageable(book);
        HashPrintRequestAttributeSet attrs = new HashPrintRequestAttributeSet();
        attrs.add(new Copies(2));
        attrs.add(new JobName("custom-title", java.util.Locale.ROOT));
        attrs.add(OrientationRequested.REVERSE_LANDSCAPE);
        if (job.getPageFormat(attrs).getOrientation() != PageFormat.REVERSE_LANDSCAPE)
            throw new AssertionError("requested orientation");
        job.print(attrs);
        if (job.getCopies() != 1 || !"render".equals(job.getJobName()))
            throw new AssertionError("per-print attributes must not leak");
        if (probe.calls != 2) throw new AssertionError("callback count");
        System.out.println("rendered");
    }
}
