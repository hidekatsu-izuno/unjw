import java.awt.Container;
import java.awt.Font;
import java.awt.FontMetrics;
import java.awt.Rectangle;
import javax.swing.JTextArea;
import javax.swing.text.*;

public class SwingWrappedView {
    static class Wrap extends WrappedPlainView {
        final JTextArea host;
        Wrap(Element e, boolean words, JTextArea host) {
            super(e, words);
            this.host = host;
        }
        public Container getContainer() { return host; }
        void load() { loadChildren(null); }
        int tab() { return getTabSize(); }
        int split(int end) { return calculateBreakPosition(0, end); }
        boolean buffer() { return getLineBuffer() == getLineBuffer(); }
    }

    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.putProperty(PlainDocument.tabSizeAttribute, Integer.valueOf(3));
        doc.insertString(0, "a aaaaa\nzzz", null);
        JTextArea host = new JTextArea();
        host.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 14));
        FontMetrics fm = host.getFontMetrics(host.getFont());
        int width = fm.stringWidth("a aaa");
        for (boolean words : new boolean[]{false,true}) {
            Wrap v = new Wrap(doc.getDefaultRootElement(), words, host);
            System.out.println(v.getAxis() + "/" + v.getViewCount() + "/" + v.tab() + "/" + v.buffer());
            v.load();
            v.setSize(width, 240);
            System.out.println(v.getViewCount() + "/" + v.getView(0).getStartOffset()
                + "/" + v.getView(1).getEndOffset() + "/" + (v.getView(0).getParent() == v));
            System.out.println(v.split(7) + "/" + (v.nextTabStop(0, 0) > 0)
                + "/" + (v.getPreferredSpan(View.Y_AXIS) > fm.getHeight()));
            View line = v.getView(0);
            Rectangle bounds = new Rectangle(5, 7, width, 240);
            int split = v.split(7);
            Rectangle caret = line.modelToView(split, bounds, Position.Bias.Forward).getBounds();
            Position.Bias[] bias = new Position.Bias[1];
            System.out.println((caret.x == 5) + "/" + (caret.y == 7 + fm.getHeight())
                + "/" + line.viewToModel(caret.x, caret.y, bounds, bias) + "/" + (bias[0] == Position.Bias.Forward));
        }
    }
}
