import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingBasicMenuBar extends BasicMenuBarUI {
    void run() {
        JMenuBar bar = new JMenuBar();
        JMenu one = new JMenu("one");
        JMenu two = new JMenu("two");
        bar.add(one);
        bar.setUI(this);
        bar.add(two);
        System.out.println((bar == menuBar) + "/" + (changeListener != null) + "/" +
                (containerListener != null) + "/" + (bar.getLayout() instanceof DefaultMenuLayout));
        System.out.println((getMinimumSize(bar) == null) + "/" + (getMaximumSize(bar) == null));
        two.setSelected(true);
        System.out.println(bar.getSelectionModel().getSelectedIndex());
        two.setSelected(false);
        one.setSelected(true);
        System.out.println(bar.getSelectionModel().getSelectedIndex());
        one.setSelected(false);
        Action takeFocus = bar.getActionMap().get("takeFocus");
        takeFocus.actionPerformed(new ActionEvent(bar, ActionEvent.ACTION_PERFORMED, "focus"));
        MenuSelectionManager manager = MenuSelectionManager.defaultManager();
        MenuElement[] path = manager.getSelectedPath();
        System.out.println(path.length + "/" + (path[0] == bar) + "/" + (path[1] == one) + "/" +
                (path[2] == one.getPopupMenu()));
        manager.clearSelectedPath();
        bar.setUI(null);
        System.out.println((menuBar == null) + "/" + (changeListener == null) + "/" +
                (containerListener == null) + "/" + (bar.getActionMap().get("takeFocus") == null));
    }
    public static void main(String[] args) { new SwingBasicMenuBar().run(); }
}
