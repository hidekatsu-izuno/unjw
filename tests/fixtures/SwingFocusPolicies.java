import java.awt.Component;
import java.awt.Container;
import java.util.Comparator;
import javax.swing.InternalFrameFocusTraversalPolicy;
import javax.swing.JInternalFrame;
import javax.swing.LayoutFocusTraversalPolicy;
import javax.swing.SortingFocusTraversalPolicy;

public class SwingFocusPolicies {
    static class Root extends Container {
        public boolean isShowing() { return true; }
        public boolean isDisplayable() { return true; }
    }
    static class Item extends Component {
        Item(int x) {
            setBounds(x, 0, 5, 5);
            setFocusable(true);
        }
        public boolean isDisplayable() { return true; }
    }
    static class Ordered extends SortingFocusTraversalPolicy {
        Ordered() {
            setComparator(new Comparator<Component>() {
                public int compare(Component a, Component b) { return a.getX() - b.getX(); }
            });
        }
        boolean allowed(Component component) { return accept(component); }
        int order(Component a, Component b) { return getComparator().compare(a, b); }
    }
    static class Initial extends InternalFrameFocusTraversalPolicy {
        Component initial;
        Initial(Component a) { initial = a; }
        public Component getComponentAfter(Container p, Component c) { return null; }
        public Component getComponentBefore(Container p, Component c) { return null; }
        public Component getDefaultComponent(Container p) { return initial; }
        public Component getFirstComponent(Container p) { return null; }
        public Component getLastComponent(Container p) { return null; }
    }
    static class Layout extends LayoutFocusTraversalPolicy {
        boolean allowed(Component component) { return accept(component); }
    }
    static void print(Component c) {
        System.out.println(c == null ? -1 : c.getX());
    }
    public static void main(String[] args) {
        Ordered policy = new Ordered();
        Root root = new Root();
        root.setFocusable(false);
        root.setFocusCycleRoot(true);
        root.setFocusTraversalPolicy(policy);
        Item a = new Item(30), b = new Item(10), c = new Item(20);
        root.add(a);
        root.add(b);
        root.add(c);
        System.out.println(policy.getImplicitDownCycleTraversal() + "/" + policy.order(b, a));
        policy.setImplicitDownCycleTraversal(false);
        System.out.println(policy.getImplicitDownCycleTraversal() + "/" + policy.allowed(a));
        print(policy.getFirstComponent(root));
        print(policy.getDefaultComponent(root));
        print(policy.getLastComponent(root));
        print(policy.getComponentAfter(root, b));
        print(policy.getComponentBefore(root, c));
        print(policy.getComponentAfter(root, a));
        print(policy.getComponentBefore(root, b));
        c.setEnabled(false);
        print(policy.getComponentAfter(root, b));
        print(new Initial(a).getInitialComponent((JInternalFrame)null));
        Layout layout = new Layout();
        System.out.println(layout.allowed(a) + "/" + layout.allowed(c));
        print(layout.getFirstComponent(new Container()));
        try { policy.getFirstComponent(null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { layout.getComponentAfter(null, a); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        root.setFocusCycleRoot(false);
        try { policy.getComponentBefore(root, a); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        root.setFocusTraversalPolicyProvider(true);
        print(policy.getComponentAfter(root, a));
        print(policy.getComponentBefore(root, b));
    }
}
