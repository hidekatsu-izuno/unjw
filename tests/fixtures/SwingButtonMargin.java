import java.awt.Insets;
import javax.swing.*;
import javax.swing.plaf.*;

public class SwingButtonMargin {
    static void show(AbstractButton b) {
        Insets m = b.getMargin();
        System.out.println(m.top + "/" + m.left + "/" + m.bottom + "/" + m.right + "/" + (m instanceof UIResource));
    }
    public static void main(String[] args) {
        JButton b = new JButton("Run");
        show(b);
        show(new JToggleButton());
        show(new JCheckBox());
        show(new JRadioButton());
        b.addPropertyChangeListener("margin", e -> System.out.println("margin changed"));
        Insets user = new Insets(1, 2, 3, 4);
        b.setMargin(user);
        b.getMargin().top = 8;
        show(b);
        b.setMargin(new Insets(1, 2, 3, 4));
        b.setMargin(null);
        show(b);
        b.setMargin(new InsetsUIResource(5, 6, 7, 8));
        b.setMargin(user);
        b.setMargin(null);
        show(b);
    }
}
