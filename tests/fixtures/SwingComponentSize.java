import java.awt.Dimension;
import java.awt.Component.BaselineResizeBehavior;
import javax.swing.*;
import javax.swing.plaf.PanelUI;

public class SwingComponentSize {
    static class Custom extends PanelUI {
        int calls;
        public Dimension getPreferredSize(JComponent c) {
            calls++;
            return new Dimension(30, 11);
        }
        public Dimension getMinimumSize(JComponent c) { return new Dimension(8, 2); }
        public Dimension getMaximumSize(JComponent c) { return new Dimension(70, 90); }
        public boolean contains(JComponent c, int x, int y) { return x == 19 && y == 42; }
        public int getBaseline(JComponent c, int w, int h) { return h - 3; }
        public BaselineResizeBehavior getBaselineResizeBehavior(JComponent c) {
            return BaselineResizeBehavior.CONSTANT_DESCENT;
        }
    }
    public static void main(String[] args) {
        Custom ui = new Custom();
        JPanel p = new JPanel();
        p.setUI(ui);
        p.setPreferredSize(new Dimension(21, 13));
        System.out.println(p.getPreferredSize().width + "/" + ui.calls);
        p.setPreferredSize(null);
        System.out.println(p.getPreferredSize().width + "/" + ui.calls);
        System.out.println(p.getMinimumSize().height + "/" + p.getMaximumSize().height);
        System.out.println(p.contains(19, 42) + "/" + p.contains(0, 0));
        System.out.println(p.getBaseline(20, 15) + "/" + p.getBaselineResizeBehavior().name());
        try { p.getBaseline(-1, 10); }
        catch (IllegalArgumentException ex) { System.out.println("negative"); }
        p.setUI(null);
        p.setSize(5, 6);
        System.out.println(p.contains(0, 0) + "/" + p.contains(5, 6));
        System.out.println(p.getBaseline(20, 15) + "/" + p.getBaselineResizeBehavior().name());
    }
}
