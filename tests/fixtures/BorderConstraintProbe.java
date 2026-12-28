import java.awt.BorderLayout;
import java.awt.Panel;

public class BorderConstraintProbe {
    // JDK-6349028
    @SuppressWarnings("deprecation")
    public static void main(String[] args) {
        BorderLayout layout = new BorderLayout();
        Panel panel = new Panel(layout);
        Panel item = new Panel();
        panel.add(item);
        layout.addLayoutComponent(BorderLayout.NORTH, item);
        if (layout.getLayoutComponent(BorderLayout.CENTER) != null ||
                layout.getLayoutComponent(BorderLayout.NORTH) != item)
            throw new AssertionError("duplicate center");
        layout.addLayoutComponent(item, BorderLayout.LINE_END);
        if (layout.getLayoutComponent(BorderLayout.NORTH) != null ||
                !BorderLayout.LINE_END.equals(layout.getConstraints(item)))
            throw new AssertionError("relative constraint");
        try {
            layout.addLayoutComponent("invalid", item);
            throw new AssertionError("invalid accepted");
        } catch (IllegalArgumentException expected) {}
        if (layout.getLayoutComponent(BorderLayout.LINE_END) != item)
            throw new AssertionError("lost constraint");
        panel.remove(item);
        if (layout.getConstraints(item) != null) throw new AssertionError("not removed");
    }
}
