import java.awt.*;
import javax.swing.*;
import static javax.swing.ScrollPaneConstants.*;

public class SwingScrollPane {
    static class Sheet extends JPanel implements Scrollable {
        public Dimension getPreferredScrollableViewportSize() { return new Dimension(120, 75); }
        public boolean getScrollableTracksViewportWidth() { return false; }
        public boolean getScrollableTracksViewportHeight() { return false; }
        public int getScrollableUnitIncrement(Rectangle r, int o, int d) { return 10 + 3 * o + d; }
        public int getScrollableBlockIncrement(Rectangle r, int o, int d) { return 50 + 3 * o + d; }
    }
    public static void main(String[] args) {
        Sheet sheet = new Sheet();
        JScrollPane pane = new JScrollPane(sheet);
        System.out.println(pane.getUIClassID() + "/" + pane.getUI().getClass().getName());
        System.out.println((pane.getViewport().getView() == sheet) + "/" + pane.isValidateRoot() + "/" + pane.isOpaque());
        System.out.println(pane.getVerticalScrollBarPolicy() + "/" + pane.getHorizontalScrollBarPolicy());
        System.out.println(pane.getLayout().getClass().getName());
        JScrollBar v = pane.getVerticalScrollBar(), h = pane.getHorizontalScrollBar();
        System.out.println(v.getUnitIncrement(-1) + "/" + h.getBlockIncrement(1));
        System.out.println(v.getClientProperty("JScrollBar.fastWheelScrolling"));
        v.setUnitIncrement(9);
        h.setBlockIncrement(41);
        System.out.println(v.getUnitIncrement(-1) + "/" + h.getBlockIncrement(1));
        System.out.println(v.getClientProperty("JScrollBar.fastWheelScrolling"));
        pane.addPropertyChangeListener(e -> {
            String key = e.getPropertyName();
            if (key.endsWith("Policy") || key.equals("wheelScrollingEnabled") || key.endsWith("_CORNER"))
                System.out.println(key);
        });
        pane.setWheelScrollingEnabled(false);
        pane.setHorizontalScrollBarPolicy(HORIZONTAL_SCROLLBAR_ALWAYS);
        pane.setVerticalScrollBarPolicy(VERTICAL_SCROLLBAR_NEVER);
        System.out.println(pane.isWheelScrollingEnabled());
        JPanel footer = new JPanel();
        pane.setCorner(LOWER_LEADING_CORNER, footer);
        System.out.println(pane.getCorner(LOWER_LEFT_CORNER) == footer);
        pane.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println(pane.getCorner(LOWER_TRAILING_CORNER) == footer);
        pane.setCorner(LOWER_TRAILING_CORNER, null);
        System.out.println(footer.getParent() == null);
        JPanel title = new JPanel();
        pane.setColumnHeaderView(title);
        pane.setRowHeaderView(new JPanel());
        System.out.println(pane.getColumnHeader().getView() == title);
        ScrollPaneLayout layout = (ScrollPaneLayout)pane.getLayout();
        System.out.println(layout.getRowHeader() == pane.getRowHeader());
        pane.setRowHeader(null);
        System.out.println(layout.getRowHeader() == null);
        JViewport old = pane.getViewport();
        pane.setViewport(new JViewport());
        System.out.println((old.getParent() == null) + "/" + (layout.getViewport() == pane.getViewport()));
        try { pane.setLayout(new FlowLayout()); } catch (ClassCastException ex) { System.out.println(ex.getMessage()); }
        try { pane.setVerticalScrollBarPolicy(19); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        try { pane.setCorner("other", title); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
    }
}
