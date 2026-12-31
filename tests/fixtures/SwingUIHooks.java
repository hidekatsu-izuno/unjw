import javax.swing.*;
import javax.swing.plaf.*;
public class SwingUIHooks {
    static class Panel extends PanelUI {
        final String name;
        Panel(String name) { this.name = name; }
        public void installUI(JComponent c) {
            System.out.println("install " + name + " " + (((JPanel)c).getUI() == this));
        }
        public void uninstallUI(JComponent c) {
            System.out.println("uninstall " + name + " " + (((JPanel)c).getUI() == this));
        }
    }
    public static void main(String[] args) {
        JPanel parent = new JPanel();
        JPanel middle = new JPanel();
        JLabel label = new JLabel("item");
        JButton button = new JButton("Go");
        Panel first = new Panel("first");
        parent.setUI(first);
        parent.setUI(first);
        parent.setUI(new Panel("second"));
        parent.setUI(null);
        label.setUI(null);
        button.setUI(null);
        System.out.println((parent.getUI() == null) + " " + (label.getUI() == null) + " " + (button.getUI() == null));
        label.updateUI();
        button.updateUI();
        System.out.println((label.getUI() != null) + " " + (button.getUI() != null));
        parent.add(middle);
        middle.add(label);
        JPopupMenu menu = new JPopupMenu();
        parent.setComponentPopupMenu(menu);
        System.out.println(label.getInheritsPopupMenu() + " " + (label.getComponentPopupMenu() == null));
        label.setInheritsPopupMenu(true);
        System.out.println(label.getComponentPopupMenu() == null);
        middle.setInheritsPopupMenu(true);
        System.out.println(label.getComponentPopupMenu() == menu);
        JPopupMenu local = new JPopupMenu();
        label.setComponentPopupMenu(local);
        System.out.println(label.getComponentPopupMenu() == local);
        label.setComponentPopupMenu(null);
        System.out.println(label.getComponentPopupMenu() == menu);
    }
}
