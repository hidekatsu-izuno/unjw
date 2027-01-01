import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicInternalFrameUI;

public class SwingInternalFrameLayout {
    static class Delegate extends BasicInternalFrameUI {
        Delegate(JInternalFrame f) { super(f); }
        JComponent block(int w,int h) {
            JPanel p = new JPanel();
            p.setPreferredSize(new Dimension(w,h));
            return p;
        }
        protected JComponent createNorthPane(JInternalFrame f) { return block(10,12); }
        protected JComponent createSouthPane(JInternalFrame f) { return block(10,8); }
        protected JComponent createEastPane(JInternalFrame f) { return block(9,10); }
        protected JComponent createWestPane(JInternalFrame f) { return block(14,10); }
    }
    static void bounds(Component c) {
        System.out.println(c.getX() + "/" + c.getY() + "/" + c.getWidth() + "/" + c.getHeight());
    }
    public static void main(String[] args) {
        JInternalFrame f = new JInternalFrame("Layout");
        Delegate ui = new Delegate(f);
        f.setUI(ui);
        f.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        f.setSize(130,70);
        f.doLayout();
        bounds(ui.getNorthPane());
        bounds(ui.getSouthPane());
        bounds(ui.getWestPane());
        bounds(ui.getEastPane());
        bounds(f.getRootPane());
        Dimension min = ui.getMinimumSize(f);
        System.out.println(min.width + "/" + min.height);
    }
}
