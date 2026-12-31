import java.awt.Insets;
import java.awt.Rectangle;
import javax.swing.JPanel;
import javax.swing.border.EmptyBorder;

public class SwingVisible {
    static void report(Rectangle r) {
        System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);
    }
    static void report(Insets i) {
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right);
    }
    public static void main(String[] args) {
        JPanel root = new JPanel(null);
        JPanel child = new JPanel(null);
        JPanel leaf = new JPanel(null);
        root.setBounds(30, 40, 70, 50);
        child.setBounds(-10, 8, 100, 55);
        leaf.setBounds(2, -3, 23, 44);
        root.add(child);
        child.add(leaf);
        report(root.getVisibleRect());
        report(child.getVisibleRect());
        report(leaf.getVisibleRect());
        leaf.setLocation(110, 50);
        Rectangle output = new Rectangle(9, 9, 9, 9);
        leaf.computeVisibleRect(output);
        report(output);
        Insets insets = new Insets(9, 9, 9, 9);
        System.out.println(leaf.getInsets(insets) == insets);
        report(insets);
        leaf.setBorder(new EmptyBorder(2, 3, 4, 5));
        System.out.println(leaf.getInsets(insets) == insets);
        report(insets);
        report(leaf.getInsets());
        report(leaf.getInsets(null));
    }
}
