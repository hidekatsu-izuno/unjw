import java.awt.Graphics;
import java.awt.HeadlessException;
import java.awt.image.BufferedImage;
import java.awt.print.*;
import javax.swing.*;
import javax.swing.internal.PrintingStatus;
import javax.swing.internal.text.*;
import javax.swing.internal.text.html.FrameEditorPaneTag;
import javax.swing.undo.AbstractUndoableEdit;

public class SwingPrintSupport {
    static class Page implements Printable {
        public int print(Graphics g, PageFormat format, int page) {
            System.out.println("delegate " + page);
            return NO_SUCH_PAGE;
        }
    }
    static class Frame extends JEditorPane implements FrameEditorPaneTag {}
    static class Edit extends AbstractUndoableEdit implements UndoableEditLockSupport {
        public void lockEdit() {}
        public void unlockEdit() {}
    }
    public static void main(String[] args) throws Exception {
        JTextArea text = new JTextArea("one\ntwo");
        PrintingStatus status = PrintingStatus.createPrintingStatus(text, null);
        System.out.println(status.isAborted());
        try { status.createNotificationPrintable(null); }
        catch (NullPointerException expected) { System.out.println("null"); }
        try { status.showModal(false); }
        catch (HeadlessException expected) { System.out.println("headless"); }
        status.dispose();
        Graphics g = new BufferedImage(200, 200, BufferedImage.TYPE_INT_RGB).createGraphics();
        PageFormat page = new PageFormat();
        Printable proxy = status.createNotificationPrintable(new Page());
        System.out.println(proxy.print(g, page, 4));
        CountingPrintable p = (CountingPrintable)TextComponentPrintable.getPrintable(text, null, null);
        System.out.println(p.getNumberOfPages());
        System.out.println(p.print(g, page, 0) + "/" + p.getNumberOfPages());
        System.out.println(p.print(g, page, 4) + "/" + p.getNumberOfPages());
        g.dispose();
        System.out.println(new Frame() instanceof FrameEditorPaneTag);
        System.out.println(new Edit() instanceof UndoableEditLockSupport);
    }
}
