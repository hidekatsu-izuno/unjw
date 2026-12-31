import java.awt.Dimension;
import javax.swing.JPanel;
import javax.swing.Spring;

public class SwingSpring {
    static class Custom extends Spring {
        int value = 11;
        public int getMinimumValue() { return 1; }
        public int getPreferredValue() { return 11; }
        public int getMaximumValue() { return 15; }
        public int getValue() { return value; }
        public void setValue(int n) { value = n; System.out.println("set " + n); }
    }

    static void show(Spring s) {
        System.out.println(s.getMinimumValue() + "/" + s.getPreferredValue()
            + "/" + s.getMaximumValue() + "/" + s.getValue());
    }

    public static void main(String[] args) {
        Spring a = Spring.constant(2, 8, 30);
        Spring b = Spring.constant(3, 12, 18);
        Spring sum = Spring.sum(a, b);
        System.out.println(sum.toString());
        show(sum);
        for (int n : new int[]{3, -10, 44, 60, Spring.UNSET, Spring.UNSET}) {
            sum.setValue(n);
            System.out.println(a.getValue() + "/" + b.getValue() + "/" + sum.getValue());
        }
        Spring max = Spring.max(a, b);
        show(max);
        max.setValue(17);
        show(a);
        show(b);
        show(Spring.minus(a));
        Spring scale = Spring.scale(a, -1.5f);
        show(scale);
        scale.setValue(10);
        show(a);
        Spring.scale(a, 0).setValue(1);
        show(a);
        show(Spring.sum(Spring.constant(Integer.MAX_VALUE), Spring.constant(2)));
        Spring custom = Spring.sum(new Custom(), b);
        custom.setValue(12);
        custom.setValue(Spring.UNSET);
        custom.setValue(Spring.UNSET);
        JPanel p = new JPanel();
        p.setMinimumSize(new Dimension(4, 6));
        p.setPreferredSize(new Dimension(15, 16));
        p.setMaximumSize(new Dimension(50000, 17));
        Spring w = Spring.width(p);
        Spring h = Spring.height(p);
        show(w);
        show(h);
        p.setPreferredSize(new Dimension(30, 32));
        show(w);
        show(h);
        try { Spring.width(null); } catch (NullPointerException ex) { System.out.println(ex.getMessage()); }
        try { Spring.scale(null, 1); } catch (NullPointerException ex) { System.out.println(ex.getMessage()); }
    }
}
