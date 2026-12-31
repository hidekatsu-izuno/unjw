import javax.swing.*;
import java.awt.*;
public class SwingTabbedPane {
    static void show(JTabbedPane pane) {
        System.out.println(pane.getTabCount() + "/" + pane.getComponentCount() + "/" + pane.getSelectedIndex());
        for (int i = 0; i < pane.getTabCount(); i++) {
            Component c = pane.getComponentAt(i);
            System.out.println(pane.getTitleAt(i) + "/" + (c == null ? "-" : c.getName() + "/" + c.isVisible()));
        }
    }
    static JPanel panel(String s) {
        JPanel p = new JPanel();
        p.setName(s);
        return p;
    }
    public static void main(String[] args) {
        JTabbedPane pane = new JTabbedPane();
        System.out.println(pane.getUIClassID() + "/" + pane.getUI().getClass().getName());
        System.out.println(pane.getTabPlacement() + "/" + pane.getTabLayoutPolicy());
        JPanel a = panel("A"), b = panel("B"), c = panel("C");
        pane.addChangeListener(e -> System.out.println("event/" + (e.getSource()==pane) + "/" + pane.getSelectedIndex()));
        pane.addTab("one", a);
        pane.addTab("two", null, b, "help");
        pane.setSelectedComponent(b);
        pane.insertTab(null, null, null, "empty", 1);
        show(pane);
        System.out.println(pane.indexOfTab((String)null) + "/" + pane.indexOfComponent(b) + "/" + pane.getToolTipTextAt(2));
        pane.add(c, 0);
        pane.setSelectedIndex(1);
        pane.removeTabAt(1);
        show(pane);
        pane.addTab("moved", c);
        pane.setComponentAt(0, a);
        show(pane);
        pane.remove(b);
        pane.removeAll();
        show(pane);
        System.out.println(a.isVisible() + "/" + b.isVisible() + "/" + c.isVisible());
    }
}
