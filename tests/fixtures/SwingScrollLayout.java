import java.awt.*;
import javax.swing.*;
import static javax.swing.ScrollPaneConstants.*;

public class SwingScrollLayout {
    static JPanel panel(int w, int h) {
        JPanel p = new JPanel();
        p.setPreferredSize(new Dimension(w, h));
        return p;
    }
    static void size(Dimension d) { System.out.println(d.width + "/" + d.height); }
    static void show(Rectangle r) { System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height); }
    static void layout(boolean rtl) {
        JScrollPane pane = new JScrollPane(panel(142, 125));
        pane.setBorder(BorderFactory.createEmptyBorder(1, 2, 3, 4));
        pane.setViewportBorder(BorderFactory.createEmptyBorder(3, 2, 4, 1));
        pane.setRowHeaderView(panel(20, 40));
        pane.setColumnHeaderView(panel(35, 15));
        pane.getViewport().setPreferredSize(new Dimension(100, 90));
        pane.getViewport().setMinimumSize(new Dimension(8, 6));
        pane.getRowHeader().setMinimumSize(new Dimension(9, 8));
        pane.getColumnHeader().setMinimumSize(new Dimension(7, 5));
        pane.getVerticalScrollBar().setPreferredSize(new Dimension(12, 20));
        pane.getHorizontalScrollBar().setPreferredSize(new Dimension(20, 10));
        pane.getVerticalScrollBar().setMinimumSize(new Dimension(6, 10));
        pane.getHorizontalScrollBar().setMinimumSize(new Dimension(10, 7));
        pane.setCorner(UPPER_LEFT_CORNER, panel(3, 3));
        pane.setCorner(LOWER_RIGHT_CORNER, panel(4, 4));
        pane.setSize(180, 130);
        if (rtl) pane.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        LayoutManager lm = pane.getLayout();
        size(lm.minimumLayoutSize(pane));
        size(lm.preferredLayoutSize(pane));
        lm.layoutContainer(pane);
        show(pane.getViewportBorderBounds());
        show(pane.getViewport().getBounds());
        show(pane.getVerticalScrollBar().getBounds());
        show(pane.getHorizontalScrollBar().getBounds());
        show(pane.getCorner(UPPER_LEFT_CORNER).getBounds());
        show(pane.getCorner(LOWER_RIGHT_CORNER).getBounds());
        pane.setVerticalScrollBarPolicy(VERTICAL_SCROLLBAR_NEVER);
        lm.layoutContainer(pane);
        System.out.println(pane.getVerticalScrollBar().isVisible() + "/" + pane.getHorizontalScrollBar().isVisible());
    }
    public static void main(String[] args) { layout(false); layout(true); }
}
