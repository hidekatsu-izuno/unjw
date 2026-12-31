import javax.swing.*;
import java.awt.*;

@SuppressWarnings("deprecation")
public class SwingFocusTargets {
    static class View extends JComponent {
        int requests;
        public void requestFocus() { requests++; }
        boolean temporary() { return requestFocusInWindow(true); }
    }
    static class Policy extends FocusTraversalPolicy {
        Component target;
        public Component getComponentAfter(Container c, Component v) { return target; }
        public Component getComponentBefore(Container c, Component v) { return target; }
        public Component getFirstComponent(Container c) { return target; }
        public Component getLastComponent(Container c) { return target; }
        public Component getDefaultComponent(Container c) { return target; }
    }
    public static void main(String[] args) {
        View root = new View(), child = new View();
        root.add(child);
        System.out.println(child.requestDefaultFocus());
        child.setNextFocusableComponent(root);
        System.out.println(child.getNextFocusableComponent() == root);
        child.setNextFocusableComponent(null);
        System.out.println(child.getNextFocusableComponent() == null);
        root.setFocusCycleRoot(true);
        Policy policy = new Policy();
        root.setFocusTraversalPolicy(policy);
        System.out.println(root.requestDefaultFocus());
        policy.target = child;
        System.out.println(root.requestDefaultFocus() + "/" + child.requestDefaultFocus() + "/" + child.requests);
        System.out.println(child.requestFocus(true) + "/" + child.temporary());
    }
}
