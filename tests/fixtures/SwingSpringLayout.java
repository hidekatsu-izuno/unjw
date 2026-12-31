import java.awt.Dimension;
import javax.swing.*;
import javax.swing.SpringLayout.Constraints;
import static javax.swing.SpringLayout.*;

public class SwingSpringLayout {
    static JPanel panel(String name, int w, int h) {
        JPanel p = new JPanel();
        p.setName(name);
        p.setMinimumSize(new Dimension(w - 1, h - 2));
        p.setPreferredSize(new Dimension(w, h));
        p.setMaximumSize(new Dimension(w + 3, h + 4));
        return p;
    }
    static void print(JPanel child) {
        System.out.println(child.getName() + " " + child.getX() + "/" + child.getY()
                           + "/" + child.getWidth() + "/" + child.getHeight());
    }
    static void size(Dimension d) { System.out.println(d.width + "/" + d.height); }
    public static void main(String[] args) {
        SpringLayout layout = new SpringLayout();
        JPanel root = new JPanel(layout);
        root.setBorder(BorderFactory.createEmptyBorder(1, 2, 3, 4));
        JPanel left = panel("left", 25, 17);
        JPanel right = panel("right", 42, 24);
        root.add(left);
        root.add(right);
        layout.putConstraint(WEST, left, 5, WEST, root);
        layout.putConstraint(NORTH, left, 6, NORTH, root);
        layout.putConstraint(WEST, right, Spring.constant(10), EAST, left);
        layout.putConstraint(NORTH, right, 0, NORTH, left);
        layout.putConstraint(EAST, root, 7, EAST, right);
        layout.putConstraint(SOUTH, root, 10, SOUTH, right);
        size(layout.minimumLayoutSize(root));
        size(layout.preferredLayoutSize(root));
        size(layout.maximumLayoutSize(root));
        Spring link = layout.getConstraint(EAST, left);
        System.out.println(link.toString());
        System.out.println(link.getPreferredValue());
        layout.getConstraints(left).setWidth(Spring.constant(30));
        System.out.println(link.getPreferredValue());
        root.setSize(180, 90);
        root.doLayout();
        print(left);
        print(right);
        root.setSize(220, 120);
        layout.layoutContainer(root);
        print(left);
        print(right);
        System.out.println(layout.getLayoutAlignmentX(root) + "/" + layout.getLayoutAlignmentY(root));
        Constraints saved = layout.getConstraints(left);
        layout.removeLayoutComponent(left);
        System.out.println(saved == layout.getConstraints(left));
        JPanel other = panel("third", 12, 12);
        other.putClientProperty(SpringLayout.class, saved);
        System.out.println(saved == layout.getConstraints(other));
        Constraints fixed = new Constraints(Spring.constant(3), Spring.constant(4));
        layout.addLayoutComponent(other, fixed);
        System.out.println((layout.getConstraints(other) == fixed) + "/" + fixed.getWidth().getValue());
    }
}
