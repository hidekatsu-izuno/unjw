import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.plaf.basic.*;

public class SwingBasicPopup extends BasicPopupMenuUI {
    protected void installListeners() {
        super.installListeners();
        System.out.println("installed/" + popupMenu.getMenuKeyListeners().length
            + "/" + popupMenu.getPopupMenuListeners().length);
    }
    protected void uninstallListeners() {
        super.uninstallListeners();
        System.out.println("uninstalled/" + popupMenu.getMenuKeyListeners().length
            + "/" + popupMenu.getPopupMenuListeners().length);
    }
    void run() {
        JPopupMenu p = new JPopupMenu();
        p.setUI(this);
        System.out.println((popupMenu == p) + "/" + (p.getLayout() instanceof DefaultMenuLayout)
            + "/" + (createUI(p) != createUI(p)));
        JMenuItem item = new JMenuItem("Open");
        item.setMnemonic(KeyEvent.VK_O);
        item.addActionListener(e -> System.out.println("open"));
        p.add(item);
        MenuSelectionManager manager = MenuSelectionManager.defaultManager();
        MenuKeyEvent key = new MenuKeyEvent(p, KeyEvent.KEY_PRESSED, 5L, 0, KeyEvent.VK_O,
            'o', new MenuElement[]{p}, manager);
        for (MenuKeyListener listener : p.getMenuKeyListeners()) listener.menuKeyPressed(key);
        System.out.println(key.isConsumed());
        p.setUI(null);
        System.out.println(popupMenu == null);
    }
    public static void main(String[] args) { new SwingBasicPopup().run(); }
}
