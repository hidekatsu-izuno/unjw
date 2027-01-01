import java.awt.Component;
import java.awt.Container;
import java.awt.DefaultFocusTraversalPolicy;
import java.awt.FocusTraversalPolicy;
import java.awt.KeyboardFocusManager;
import javax.swing.DefaultFocusManager;
import javax.swing.FocusManager;

public class SwingFocusManager {
    static class Policy extends FocusTraversalPolicy {
        Component a, b;
        Policy(Component x, Component y) { a = x; b = y; }
        public Component getDefaultComponent(Container c) { return a; }
        public Component getFirstComponent(Container c) { return a; }
        public Component getLastComponent(Container c) { return b; }
        public Component getComponentAfter(Container c, Component current) { return b; }
        public Component getComponentBefore(Container c, Component current) { return a; }
    }
    public static void main(String[] args) {
        KeyboardFocusManager original = KeyboardFocusManager.getCurrentKeyboardFocusManager();
        FocusManager wrapped = FocusManager.getCurrentManager();
        System.out.println(FocusManager.FOCUS_MANAGER_CLASS_PROPERTY + "/" + FocusManager.isFocusManagerEnabled());
        System.out.println((wrapped instanceof DefaultFocusManager) + "/" +
            (wrapped.getDefaultFocusTraversalPolicy() == original.getDefaultFocusTraversalPolicy()));
        DefaultFocusManager manager = new DefaultFocusManager();
        FocusManager.setCurrentManager(manager);
        System.out.println((FocusManager.getCurrentManager() == manager) + "/" +
            (KeyboardFocusManager.getCurrentKeyboardFocusManager() == manager));
        Container root = new Container();
        Component a = new Container(), b = new Container();
        root.add(a);
        root.add(b);
        a.setBounds(4, 10, 10, 10);
        b.setBounds(2, 14, 10, 10);
        System.out.println(manager.compareTabOrder(a,b) + "/" + manager.compareTabOrder(b,a));
        b.setBounds(2, 20, 10, 10);
        System.out.println(manager.compareTabOrder(a,b) + "/" + manager.compareTabOrder(a,a));
        System.out.println(manager.getFirstComponent(root) == null);
        root.setFocusCycleRoot(true);
        root.setFocusTraversalPolicy(new Policy(a,b));
        System.out.println((manager.getFirstComponent(root) == a) + "/" + (manager.getLastComponent(root) == b));
        System.out.println((manager.getComponentAfter(root,a) == b) + "/" + (manager.getComponentBefore(root,b) == a));
        FocusManager.setCurrentManager(wrapped);
        System.out.println(KeyboardFocusManager.getCurrentKeyboardFocusManager() == original);
        FocusManager.disableSwingFocusManager();
        System.out.println(FocusManager.isFocusManagerEnabled() + "/" +
            (original.getDefaultFocusTraversalPolicy() instanceof DefaultFocusTraversalPolicy));
        FocusManager.disableSwingFocusManager();
    }
}
