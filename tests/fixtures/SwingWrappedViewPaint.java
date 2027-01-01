import java.awt.Container;
import java.awt.Font;
import java.awt.FontMetrics;
import java.awt.Rectangle;
import javax.swing.JTextArea;
import javax.swing.text.*;

public class SwingWrappedViewPaint {
    static class Wrap extends WrappedPlainView {
        final JTextArea host;
        Wrap(Element e, boolean words, JTextArea host) {
            super(e, words);
            this.host = host;
        }
        public Container getContainer() { return host; }
        void load() { loadChildren(null); }
        int selected;
        int normal;
        protected int drawSelectedText(java.awt.Graphics g, int x, int y, int p0, int p1)
                throws BadLocationException {
            selected += p1 - p0;
            return super.drawSelectedText(g, x, y, p0, p1);
        }
        protected int drawUnselectedText(java.awt.Graphics g, int x, int y, int p0, int p1)
                throws BadLocationException {
            normal += p1 - p0;
            return super.drawUnselectedText(g, x, y, p0, p1);
        }
    }

    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.putProperty(PlainDocument.tabSizeAttribute, Integer.valueOf(3));
        doc.insertString(0, "a aaaaa\nzzz", null);
        JTextArea host = new JTextArea();
        host.setDisabledTextColor(java.awt.Color.BLUE);
        host.setSelectedTextColor(java.awt.Color.GREEN);
        System.out.println((host.getDisabledTextColor() == java.awt.Color.BLUE)
                + "/" + (host.getSelectedTextColor() == java.awt.Color.GREEN));
        host.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 14));
        host.setDocument(doc);
        host.select(0, 2);
        host.getCaret().setSelectionVisible(true);
        FontMetrics fm = host.getFontMetrics(host.getFont());
        int width = fm.stringWidth("a aaa");
        for (boolean words : new boolean[]{false,true}) {
            Wrap v = new Wrap(doc.getDefaultRootElement(), words, host);
            v.load();
            v.setSize(width, 240);
            Rectangle bounds = new Rectangle(5, 7, width, 240);
            java.awt.Graphics g = new java.awt.image.BufferedImage(200,260,2).getGraphics();
            g.setClip(0,0,200,260);
            v.paint(g, bounds);
            g.dispose();
            System.out.println(v.selected + "/" + v.normal);
        }
    }
}
