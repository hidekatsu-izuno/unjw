import javax.swing.*;
import javax.accessibility.AccessibleRole;
import java.awt.*;

@SuppressWarnings("deprecation")
public class SwingViewport extends JViewport {
    void blit(int dx, int dy) {
        Point from = new Point(1, 2), to = new Point(3, 4);
        Dimension size = new Dimension(5, 6);
        Rectangle r = new Rectangle(7, 8, 9, 10);
        boolean ok = computeBlit(dx, dy, from, to, size, r);
        System.out.println(ok + " " + from.x + "/" + from.y + "/" + to.x + "/" + to.y
            + " " + size.width + "/" + size.height + " " + r.x + "/" + r.y + "/" + r.width + "/" + r.height);
    }
    void state() {
        Rectangle r = getViewRect();
        Dimension d = getViewSize();
        System.out.println(getComponentCount() + " " + r.x + "/" + r.y + "/" + r.width + "/" + r.height
            + " " + d.width + "/" + d.height + " " + isViewSizeSet + "/" + scrollUnderway);
    }
    public static void main(String[] args) {
        SwingUtilities.invokeLater(SwingViewport::exercise);
    }
    static void exercise() {
        SwingViewport v = new SwingViewport();
        System.out.println(v.getUIClassID() + "/" + v.getUI().getClass().getName());
        System.out.println(v.getAccessibleContext().getAccessibleRole() == AccessibleRole.VIEWPORT);
        System.out.println(v.getInheritsPopupMenu() + "/" + v.isOptimizedDrawingEnabled());
        v.state();
        v.addChangeListener(e -> System.out.println("change " + (e.getSource() == v)));
        v.setExtentSize(new Dimension(60, 40));
        v.state();
        JPanel p = new JPanel();
        p.setPreferredSize(new Dimension(110, 90));
        v.add(p);
        v.state();
        v.doLayout();
        v.state();
        v.setViewPosition(new Point(20, 10));
        v.state();
        v.scrollRectToVisible(new Rectangle(66, 60, 10, 20));
        v.state();
        v.setViewSize(new Dimension(81, 55));
        v.state();
        v.blit(0, 0);
        v.blit(0, 5);
        v.blit(-10, 0);
        v.blit(1, 1);
        v.blit(0, 40);
        v.setScrollMode(SIMPLE_SCROLL_MODE);
        v.setBackingStoreEnabled(true);
        System.out.println(v.backingStore + "/" + v.getScrollMode() + "/" + v.isPaintingOrigin());
        v.setBackingStoreEnabled(false);
        System.out.println(v.getScrollMode() + "/" + v.isBackingStoreEnabled());
        Insets insets = new Insets(1, 2, 3, 4);
        System.out.println((v.getInsets(insets) == insets) + "/" + insets.bottom);
        try { v.setBorder(BorderFactory.createEmptyBorder()); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        SwingUtilities.invokeLater(() -> {
            System.out.println("after resize");
            v.setView(null);
            v.state();
        });
    }
}
