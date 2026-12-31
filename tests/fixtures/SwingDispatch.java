import java.awt.Dimension;
import java.awt.Graphics;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.multi.*;

public class SwingDispatch {
    static final StringBuilder calls = new StringBuilder();
    static class Panels extends MultiPanelUI {
        void add(PanelUI ui) { uis.addElement(ui); }
    }
    static class Panel extends PanelUI {
        final int id;
        Panel(int id) { this.id = id; }
        public void installUI(JComponent c) { calls.append("I").append(id); }
        public void uninstallUI(JComponent c) { calls.append("U").append(id); }
        public void paint(Graphics g, JComponent c) { calls.append("P").append(id); }
        public boolean contains(JComponent c, int x, int y) {
            calls.append("C").append(id);
            return id == x && y == 4;
        }
        public Dimension getPreferredSize(JComponent c) {
            calls.append("S").append(id);
            return new Dimension(id, 3);
        }
    }
    static class Combos extends MultiComboBoxUI {
        void add(ComboBoxUI ui) { uis.addElement(ui); }
    }
    static class Combo extends ComboBoxUI {
        final int id;
        Combo(int id) { this.id = id; }
        public void setPopupVisible(JComboBox c, boolean visible) {
            calls.append(visible).append(id);
        }
        public boolean isPopupVisible(JComboBox c) { calls.append("V").append(id); return id == 1; }
        public boolean isFocusTraversable(JComboBox c) { calls.append("F").append(id); return id == 2; }
    }
    public static void main(String[] args) {
        JPanel p = new JPanel(false);
        Panels panels = new Panels();
        panels.installUI(p);
        panels.add(new Panel(1));
        panels.add(new Panel(2));
        panels.installUI(p);
        panels.paint(null, p);
        System.out.println(panels.contains(p, 1, 4));
        System.out.println(panels.contains(p, 2, 4));
        System.out.println(panels.getPreferredSize(p).width);
        System.out.println(panels.getMinimumSize(p).width);
        System.out.println(panels.getMaximumSize(p).width);
        panels.uninstallUI(p);
        System.out.println(calls.toString());
        calls.setLength(0);
        Combos combos = new Combos();
        combos.add(new Combo(1));
        combos.add(new Combo(2));
        combos.setPopupVisible(null, true);
        System.out.println(combos.isPopupVisible(null));
        System.out.println(combos.isFocusTraversable(null));
        System.out.println(calls.toString());
    }
}
