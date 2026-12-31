import javax.swing.*;
import javax.swing.plaf.*;

public class SwingMapUI {
    static class View extends JComponent {}
    public static void main(String[] args) {
        View view = new View();
        System.out.println(SwingUtilities.getUIInputMap(view, 0) == null);
        InputMap local = view.getInputMap();
        InputMap user = new InputMap();
        InputMap installed = new InputMap();
        local.setParent(user);
        SwingUtilities.replaceUIInputMap(view, 0, installed);
        System.out.println(local.getParent() == user && user.getParent() == installed);
        System.out.println(SwingUtilities.getUIInputMap(view, 0) == installed);
        user.setParent(installed);
        System.out.println(SwingUtilities.getUIInputMap(view, 0) == null);
        InputMap resource = new InputMapUIResource();
        installed.setParent(resource);
        System.out.println(SwingUtilities.getUIInputMap(view, 0) == resource);
        SwingUtilities.replaceUIInputMap(view, 0, null);
        System.out.println(installed.getParent() == null);
        SwingUtilities.replaceUIInputMap(view, 2, new ComponentInputMapUIResource(view));
        System.out.println(SwingUtilities.getUIInputMap(view, 2) instanceof ComponentInputMap);
        ActionMap root = view.getActionMap();
        ActionMap parent = new ActionMap();
        root.setParent(parent);
        ActionMap theme = new ActionMapUIResource();
        SwingUtilities.replaceUIActionMap(view, theme);
        System.out.println(SwingUtilities.getUIActionMap(view) == theme);
        ActionMap custom = new ActionMap();
        SwingUtilities.replaceUIActionMap(view, custom);
        System.out.println(parent.getParent() == custom);
        SwingUtilities.replaceUIActionMap(view, null);
        System.out.println(root.getParent() == parent && parent.getParent() == null);
        view.setActionMap(null);
        SwingUtilities.replaceUIActionMap(view, custom);
        System.out.println(view.getActionMap() == null);
    }
}
