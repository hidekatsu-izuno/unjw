import java.awt.Component;
import java.awt.Container;
import javax.swing.InternalFrameFocusTraversalPolicy;
import javax.swing.JInternalFrame;
import javax.swing.JPanel;

public class SwingFrameFocus {
    static class Policy extends InternalFrameFocusTraversalPolicy {
        final Component initial;
        Policy(Component component) { initial = component; }
        public Component getInitialComponent(JInternalFrame frame) { return initial; }
        public Component getDefaultComponent(Container root) { return null; }
        public Component getFirstComponent(Container root) { return null; }
        public Component getLastComponent(Container root) { return null; }
        public Component getComponentAfter(Container root, Component child) { return null; }
        public Component getComponentBefore(Container root, Component child) { return null; }
    }
    public static void main(String[] args) {
        JInternalFrame frame = new JInternalFrame("focus");
        frame.setFocusCycleRoot(false);
        System.out.println(frame.isFocusCycleRoot() + "/" + frame.getFocusCycleRootAncestor());
        System.out.println((frame.getRootPane().getParent() == frame) + "/" +
            (frame.getContentPane() == frame.getRootPane().getContentPane()));
        JPanel content = new JPanel(), first = new JPanel();
        content.add(first);
        frame.setContentPane(content);
        frame.setFocusTraversalPolicy(new Policy(first));
        System.out.println((frame.getContentPane() == content) + "/" + (frame.getFocusOwner() == null)
                + "/" + (frame.getMostRecentFocusOwner() == first));
        frame.restoreSubcomponentFocus();
        frame.setFocusTraversalPolicy(new Policy(content));
        System.out.println(frame.getMostRecentFocusOwner() == first);
    }
}
