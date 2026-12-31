import javax.swing.*;
import javax.swing.SpringLayout.Constraints;
import java.awt.Dimension;
import static javax.swing.SpringLayout.*;

public class SwingConstraints {
    static class Row extends JPanel {
        public int getBaseline(int w, int h) { return h - 3; }
        public BaselineResizeBehavior getBaselineResizeBehavior() {
            return BaselineResizeBehavior.CONSTANT_DESCENT;
        }
    }
    static int value(Spring s) { return s == null ? -999 : s.getValue(); }
    static void print(Constraints c) {
        for (String key : new String[]{WEST, NORTH, WIDTH, HEIGHT, EAST, SOUTH,
                                       HORIZONTAL_CENTER, VERTICAL_CENTER, "unknown"}) {
            Spring first = c.getConstraint(new String(key));
            System.out.println(key + " " + value(first) + " " + (first == c.getConstraint(key)));
        }
    }
    public static void main(String[] args) {
        Constraints c = new Constraints();
        print(c);
        c = new Constraints(Spring.constant(3), Spring.constant(4), Spring.constant(15), Spring.constant(20));
        print(c);
        c.setConstraint(EAST, Spring.constant(30));
        c.setConstraint(VERTICAL_CENTER, Spring.constant(25));
        print(c);
        c.setConstraint(HORIZONTAL_CENTER, Spring.constant(20));
        c.setConstraint(SOUTH, Spring.constant(32));
        print(c);
        c.setConstraint(EAST, null);
        c.setX(Spring.constant(6));
        c.setConstraint("unknown", Spring.constant(9));
        print(c);
        Row row = new Row();
        row.setBounds(9, 11, 22, 24);
        row.setPreferredSize(new Dimension(21, 19));
        c = new Constraints(row);
        print(c);
        System.out.println(value(c.getConstraint(BASELINE)));
        c.setConstraint(BASELINE, Spring.constant(32));
        System.out.println(value(c.getY()));
        c.setY(Spring.constant(7));
        System.out.println(value(c.getHeight()));
    }
}
