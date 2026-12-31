import java.awt.*;
import javax.swing.*;
import javax.swing.text.*;
public class SwingTextViewport {
    static class Area extends JTextArea {
        protected int getRowHeight() { return 14; }
        protected int getColumnWidth() { return 7; }
        protected Document createDefaultModel() {
            PlainDocument doc = new PlainDocument();
            doc.putProperty("mark", "custom");
            return doc;
        }
    }
    static void size(Dimension d) { System.out.println(d.width + "/" + d.height); }
    static void scroll(Scrollable text) {
        Rectangle r = new Rectangle(11, 12, 170, 65);
        for (int axis : new int[]{0,1}) {
            System.out.println(text.getScrollableUnitIncrement(r,axis,-1) + "/"
                + text.getScrollableBlockIncrement(r,axis,1));
        }
        try { text.getScrollableUnitIncrement(r,2,1); }
        catch (IllegalArgumentException ok) { System.out.println("bad orientation"); }
    }
    public static void main(String[] args) {
        Area area = new Area();
        System.out.println(area.getDocument().getProperty("mark"));
        area.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        area.setPreferredSize(new Dimension(200,20));
        area.setRows(4);
        area.setColumns(9);
        size(area.getPreferredSize());
        size(area.getPreferredScrollableViewportSize());
        scroll(area);
        scroll(new JTextField());
        System.out.println(area.getScrollableTracksViewportWidth());
        area.setLineWrap(true);
        System.out.println(area.getScrollableTracksViewportWidth());
        area.setLineWrap(false);
        JViewport view = new JViewport();
        view.setView(area);
        view.setSize(220,42);
        System.out.println(area.getScrollableTracksViewportWidth()+"/"+area.getScrollableTracksViewportHeight());
        area.setTabSize(7);
        area.setDocument(new PlainDocument());
        System.out.println(area.getTabSize());
    }
}
