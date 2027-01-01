import java.awt.Graphics;
import java.awt.image.BufferedImage;
import java.awt.print.*;
import java.text.MessageFormat;
import javax.swing.*;
import javax.print.PrintService;
import javax.print.attribute.PrintRequestAttributeSet;

public class SwingTablePrint extends JTable {
    SwingTablePrint() {
        super(5, 3);
        setSize(225, 100);
        setRowHeight(20);
        getTableHeader().setSize(225, 16);
    }
    public boolean print(PrintMode mode, MessageFormat header, MessageFormat footer, boolean dialog,
                         PrintRequestAttributeSet set, boolean interactive, PrintService service) throws PrinterException {
        System.out.println(mode + "/" + dialog + "/" + interactive);
        if (dialog || interactive) return super.print(mode, header, footer, dialog, set, interactive, service);
        return true;
    }
    public static void main(String[] args) throws Exception {
        SwingTablePrint t = new SwingTablePrint();
        System.out.println(t.print());
        try { t.print(PrintMode.NORMAL, null, null, true, null, false); }
        catch (java.awt.HeadlessException e) { System.out.println("dialog"); }
        try { t.print(PrintMode.NORMAL, null, null, false, null, true); }
        catch (java.awt.HeadlessException e) { System.out.println("interactive"); }
        Paper paper = new Paper();
        paper.setSize(250, 180);
        paper.setImageableArea(4, 8, 155, 76);
        PageFormat page = new PageFormat();
        page.setPaper(paper);
        Graphics g = new BufferedImage(250, 180, BufferedImage.TYPE_INT_RGB).createGraphics();
        for (PrintMode mode : PrintMode.values()) {
            Printable printable = t.getPrintable(mode, null, null);
            for (int i = 0; i < 5; i++) System.out.println(mode + "/" + i + "/" + printable.print(g, page, i));
        }
        Printable p = t.getPrintable(PrintMode.FIT_WIDTH, new MessageFormat("Page {0}"), null);
        System.out.println(p.print(g, page, 0));
        paper.setImageableArea(0, 0, 0, 50);
        page.setPaper(paper);
        try { p.print(g, page, 1); }
        catch (PrinterException e) { System.out.println(e.getMessage()); }
        g.dispose();
    }
}
