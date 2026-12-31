import java.awt.*;
import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.plaf.TabbedPaneUI;

public class SwingTabTips {
    static class View extends TabbedPaneUI {
        public int tabForCoordinate(JTabbedPane pane, int x, int y) {
            return y == 5 && x >= 0 && x < pane.getTabCount() ? x : -1;
        }
        public int getTabRunCount(JTabbedPane pane) { return 1; }
        public Rectangle getTabBounds(JTabbedPane pane, int i) { return new Rectangle(i, 5, 1, 1); }
    }
    static class Tabs extends JTabbedPane {
        public String getToolTipTextAt(int i) { return "override"; }
        public String getToolTipText() { return "pane/" + super.getToolTipText(); }
        void tip(int x, int y) {
            System.out.println(getToolTipText(new MouseEvent(this, MouseEvent.MOUSE_MOVED, 1, 0, x, y, 0, false)));
        }
    }
    public static void main(String[] args) {
        Tabs tabs = new Tabs();
        tabs.setToolTipText("default");
        tabs.addTab("A", null, new JPanel(), "first");
        tabs.addTab("B", null);
        tabs.setUI(new View());
        tabs.tip(0,5);
        tabs.tip(1,5);
        tabs.tip(1,6);
        tabs.setToolTipTextAt(1, "second");
        tabs.setEnabledAt(1, false);
        tabs.tip(1,5);
        tabs.removeTabAt(0);
        tabs.tip(0,5);
        tabs.setToolTipTextAt(0,null);
        tabs.tip(0,5);
        tabs.setUI(null);
        tabs.tip(0,5);
    }
}
