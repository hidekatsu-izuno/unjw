import java.awt.*;
import javax.swing.*;

public class SwingViewportLayout {
    static class View extends JPanel implements Scrollable {
        public Dimension getPreferredScrollableViewportSize() { return new Dimension(55, 33); }
        public int getScrollableUnitIncrement(Rectangle r, int o, int d) { return 5; }
        public int getScrollableBlockIncrement(Rectangle r, int o, int d) { return 10; }
        public boolean getScrollableTracksViewportWidth() { return false; }
        public boolean getScrollableTracksViewportHeight() { return true; }
    }
    static void print(Dimension d) { System.out.println(d.width + "/" + d.height); }
    static void layout(JViewport v, JPanel p) {
        p.setPreferredSize(new Dimension(40, 75));
        v.setView(p);
        LayoutManager lm = v.getLayout();
        print(lm.minimumLayoutSize(v));
        print(lm.preferredLayoutSize(v));
        v.setViewPosition(new Point(10, 4));
        lm.layoutContainer(v);
        print(v.getViewSize());
        System.out.println(p.getX() + "/" + p.getY());
    }
    public static void main(String[] args) {
        JPanel root = new JPanel();
        JViewport v = new JViewport();
        root.add(v);
        v.setSize(80, 60);
        print(v.getLayout().preferredLayoutSize(v));
        layout(v, new JPanel());
        layout(v, new View());
        root.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        layout(v, new View());
    }
}
