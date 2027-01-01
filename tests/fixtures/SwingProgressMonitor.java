import java.awt.HeadlessException;
import java.io.*;
import javax.accessibility.*;
import javax.swing.*;

public class SwingProgressMonitor {
    static class Watch extends ProgressMonitor {
        int closes;
        Watch() { super(null, "copy", null, 10, 20); }
        public void close() { closes++; super.close(); }
    }
    public static void main(String[] args) throws Exception {
        Watch p = new Watch();
        System.out.println(p.getMinimum() + "/" + p.getMaximum() + "/" + p.getNote()
            + "/" + p.getMillisToDecideToPopup() + "/" + p.getMillisToPopup());
        p.setMinimum(-1);
        p.setMaximum(10);
        p.setNote("copying");
        p.setMillisToDecideToPopup(Integer.MAX_VALUE);
        p.setProgress(2);
        p.setProgress(10);
        System.out.println(p.getMinimum() + "/" + p.getMaximum() + "/" + p.getNote()
            + "/" + p.closes + "/" + p.isCanceled());
        AccessibleContext a = p.getAccessibleContext();
        a.setAccessibleName("status");
        System.out.println((a == p.getAccessibleContext()) + "/" + a.getAccessibleName()
            + "/" + (a.getAccessibleRole() == AccessibleRole.PROGRESS_MONITOR)
            + "/" + a.getAccessibleIndexInParent() + "/" + a.getAccessibleChildrenCount()
            + "/" + ((AccessibleText)a).getCharCount());
        p.setMillisToDecideToPopup(0);
        p.setMillisToPopup(0);
        try { p.setProgress(3); } catch (HeadlessException e) { System.out.println("popup"); }
        ProgressMonitorInputStream s = new ProgressMonitorInputStream(null, "bytes",
                new ByteArrayInputStream(new byte[]{1,2,3,4,5,6,7}));
        ProgressMonitor m = s.getProgressMonitor();
        m.setMillisToDecideToPopup(Integer.MAX_VALUE);
        byte[] b = new byte[2];
        System.out.println(m.getMaximum() + "/" + s.read() + "/" + s.read(b) + "/" + b[1]);
        s.mark(4);
        System.out.println(s.skip(1) + "/" + s.read(b,1,1) + "/" + b[1] + "/" + s.available());
        s.reset();
        System.out.println(s.read() + "/" + s.skip(3) + "/" + s.read() + "/" + (m == s.getProgressMonitor()));
        s.close();
        InputStream unknown = new InputStream() {
            public int available() throws IOException { throw new IOException(); }
            public int read() { return -1; }
        };
        try (ProgressMonitorInputStream u = new ProgressMonitorInputStream(null, "unknown", unknown)) {
            System.out.println(u.getProgressMonitor().getMaximum() + "/" + u.read());
        }
    }
}
