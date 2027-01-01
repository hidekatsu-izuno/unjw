import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingBasicMenus extends BasicMenuItemUI {
    static class Menu extends BasicMenuUI {
        void inspect(JMenu m) {
            System.out.println(getPropertyPrefix() + "/" + m.getDelay() + "/" + (menuKeyListener != null)
                    + "/" + (changeListener == null) + "/" + (menuListener == null));
            System.out.println((getMinimumSize(m) == null) + "/" + (getMaximumSize(m) == null));
        }
    }
    StringBuilder log = new StringBuilder();
    protected void installDefaults() { log.append("D"); super.installDefaults(); }
    protected void installComponents(JMenuItem item) { log.append("C"); super.installComponents(item); }
    protected void installListeners() { log.append("L"); super.installListeners(); }
    protected void installKeyboardActions() { log.append("K"); super.installKeyboardActions(); }
    protected Dimension getPreferredMenuItemSize(JComponent item, Icon check, Icon arrow, int gap) {
        return new Dimension(gap, gap + 1);
    }
    void run() {
        JMenuItem item = new JMenuItem("Open");
        item.setUI(this);
        System.out.println(log + "/" + getPropertyPrefix() + "/" + (menuItem == item));
        System.out.println((mouseInputListener != null) + "/" + (menuDragMouseListener != null) +
                "/" + (menuKeyListener == null) + "/" + (propertyChangeListener != null));
        System.out.println(getPreferredSize(item).width + "/" + (getMinimumSize(item) == null) + "/" +
                (getMaximumSize(item) == null) + "/" + getPath().length);
        item.setIconTextGap(10);
        System.out.println(getPreferredSize(item).height);
        KeyStroke key = KeyStroke.getKeyStroke(KeyEvent.VK_O, InputEvent.CTRL_DOWN_MASK);
        item.setAccelerator(key);
        System.out.println(item.getInputMap(JComponent.WHEN_IN_FOCUSED_WINDOW).get(key));
        item.setAccelerator(null);
        System.out.println(item.getInputMap(JComponent.WHEN_IN_FOCUSED_WINDOW).get(key));
        item.setUI(null);
        System.out.println((menuItem == null) + "/" + (mouseInputListener == null) + "/" +
                (propertyChangeListener == null) + "/" + (menuDragMouseListener == null));
        JMenu m = new JMenu("File");
        Menu menu = new Menu();
        m.setUI(menu);
        menu.inspect(m);
        System.out.println((BasicMenuUI.createUI(m) != BasicMenuUI.createUI(m)) + "/" +
                (BasicCheckBoxMenuItemUI.createUI(item) instanceof BasicCheckBoxMenuItemUI) + "/" +
                (BasicRadioButtonMenuItemUI.createUI(item) instanceof BasicRadioButtonMenuItemUI));
    }
    public static void main(String[] args) { new SwingBasicMenus().run(); }
}
