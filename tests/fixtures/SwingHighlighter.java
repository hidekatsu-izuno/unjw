import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.text.*;

public class SwingHighlighter {
    static class Painter extends LayeredHighlighter.LayerPainter {
        String name;
        Painter(String name) { this.name = name; }
        public void paint(Graphics g, int a, int b, Shape s, JTextComponent c) {
            System.out.println(name + "/normal/" + a + "-" + b + "/" + s.getBounds().width);
        }
        public Shape paintLayer(Graphics g, int a, int b, Shape s, JTextComponent c, View v) {
            System.out.println(name + "/layer/" + a + "-" + b + "/" + s.getBounds().width);
            return s;
        }
    }
    static class Row extends View {
        Row(Element e) { super(e); }
        public float getPreferredSpan(int axis) { return 20; }
        public void paint(Graphics g, Shape bounds) {}
        public Shape modelToView(int pos, Shape bounds, Position.Bias bias) throws BadLocationException {
            if (pos < 0) throw new BadLocationException("outside", pos);
            return new Rectangle(3 * pos, 1, 0, 6);
        }
        public int viewToModel(float x, float y, Shape bounds, Position.Bias[] bias) { return 0; }
    }
    static void dump(Highlighter h) {
        String result = "";
        for (Highlighter.Highlight tag : h.getHighlights()) {
            result += " " + tag.getStartOffset() + "-" + tag.getEndOffset();
        }
        System.out.println(h.getHighlights().length + result);
    }
    public static void main(String[] args) throws Exception {
        JTextArea area = new JTextArea("abcdefgh");
        area.setSize(80, 50);
        area.setBorder(BorderFactory.createEmptyBorder(1, 2, 3, 4));
        System.out.println(area.getHighlighter() instanceof UIResource);
        DefaultHighlighter h = new DefaultHighlighter();
        area.setHighlighter(h);
        System.out.println((area.getHighlighter() == h) + "/" + h.getDrawsLayeredHighlights());
        System.out.println(((DefaultHighlighter.DefaultHighlightPainter)DefaultHighlighter.DefaultPainter).getColor() == null);
        System.out.println(new DefaultHighlighter.DefaultHighlightPainter(Color.BLUE).getColor() == Color.BLUE);
        View row = new Row(area.getDocument().getDefaultRootElement());
        java.awt.image.BufferedImage image = new java.awt.image.BufferedImage(40, 10, java.awt.image.BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        area.setSelectionColor(Color.BLUE);
        Rectangle alloc = new Rectangle(0, 0, 40, 10);
        Rectangle r = DefaultHighlighter.DefaultPainter.paintLayer(g, 1, 4, alloc, area, row).getBounds();
        System.out.println(r.x + "/" + r.width + "/" + (image.getRGB(4, 2) == Color.BLUE.getRGB()));
        System.out.println(DefaultHighlighter.DefaultPainter.paintLayer(g, -1, 2, alloc, area, row) == null);
        g.dispose();
        Painter p = new Painter("first");
        Object a = h.addHighlight(1, 4, p);
        Object b = h.addHighlight(3, 7, new Painter("second"));
        h.setDrawsLayeredHighlights(false);
        Object c = h.addHighlight(0, 2, new Painter("third"));
        h.setDrawsLayeredHighlights(true);
        Highlighter.Highlight[] snapshot = h.getHighlights();
        System.out.println((snapshot[0] == a) + "/" + (snapshot[0].getPainter() == p) + "/" + (snapshot != h.getHighlights()));
        dump(h);
        h.paint(null);
        h.paintLayeredHighlights(null, 2, 6, new Rectangle(1, 2, 40, 10), area, null);
        area.getDocument().insertString(2, "XYZ", null);
        dump(h);
        area.getDocument().remove(1, 3);
        dump(h);
        h.changeHighlight(a, 2, 2);
        h.changeHighlight(c, 0, 4);
        h.removeHighlight(b);
        dump(h);
        try { h.addHighlight(-1, 3, p); } catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        try { h.changeHighlight(a, 3, 2); } catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        area.setHighlighter(null);
        dump(h);
        area.setHighlighter(h);
        dump(h);
        Object tag = h.addHighlight(4, 5, DefaultHighlighter.DefaultPainter);
        h.removeAllHighlights();
        System.out.println((tag != null) + "/" + (h.getHighlights() == h.getHighlights()));
    }
}
