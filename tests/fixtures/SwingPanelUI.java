import java.awt.*;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.basic.*;

public class SwingPanelUI extends BasicPanelUI {
    int installs;
    int removals;
    protected void installDefaults(JPanel p) { ++installs; super.installDefaults(p); }
    protected void uninstallDefaults(JPanel p) { ++removals; super.uninstallDefaults(p); }
    static class Edge extends AbstractBorder {
        public int getBaseline(Component c, int w, int h) { return h / 2; }
        public Component.BaselineResizeBehavior getBaselineResizeBehavior(Component c) {
            return Component.BaselineResizeBehavior.CENTER_OFFSET;
        }
    }
    void run() {
        JPanel panel = new JPanel();
        System.out.println((createUI(null) == panel.getUI()) + "/" + (createUI(panel) == new JPanel().getUI()));
        panel.setOpaque(false);
        panel.setUI(this);
        System.out.println(installs + "/" + panel.isOpaque() + "/" + getBaseline(panel,40,28) + "/" +
                getBaselineResizeBehavior(panel));
        Edge border = new Edge();
        panel.setBorder(border);
        System.out.println(getBaseline(panel,40,28) + "/" + getBaselineResizeBehavior(panel));
        try { getBaseline(panel,1,-1); } catch (IllegalArgumentException ex) { System.out.println("bad height"); }
        try { getBaselineResizeBehavior(null); } catch (NullPointerException ex) { System.out.println("no panel"); }
        panel.setUI(null);
        System.out.println(removals + "/" + (border == panel.getBorder()));
    }
    public static void main(String[] args) { new SwingPanelUI().run(); }
}
