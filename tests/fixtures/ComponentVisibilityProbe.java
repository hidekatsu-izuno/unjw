import java.awt.Panel;

// JDK-6228085
public class ComponentVisibilityProbe extends Panel {
    boolean shown;

    public boolean isVisible() {
        return shown && super.isVisible();
    }

    public static void main(String[] args) {
        Panel parent = new Panel(null);
        parent.setSize(100, 100);
        ComponentVisibilityProbe upper = new ComponentVisibilityProbe();
        Panel lower = new Panel(null);
        upper.setBounds(10, 10, 50, 50);
        lower.setBounds(10, 10, 50, 50);
        parent.add(upper);
        parent.add(lower);
        if (parent.findComponentAt(20, 20) != lower || parent.getComponentAt(20, 20) != lower)
            throw new AssertionError("invisible overlay intercepted pointer");
        upper.shown = true;
        if (parent.findComponentAt(20, 20) != upper || parent.getComponentAt(20, 20) != upper)
            throw new AssertionError("visible overlay ignored");
    }
}
