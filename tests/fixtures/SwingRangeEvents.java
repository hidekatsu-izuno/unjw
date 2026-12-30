import javax.swing.BoundedRangeModel;
import javax.swing.DefaultBoundedRangeModel;
import javax.swing.event.ChangeListener;

public class SwingRangeEvents {
    public static void main(String[] args) {
        try {
            new DefaultBoundedRangeModel(Integer.MAX_VALUE, 1, 0, Integer.MAX_VALUE);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {
            System.out.println("invalid range");
        }
        BoundedRangeModel m = new DefaultBoundedRangeModel(5, 2, 0, 10);
        ChangeListener a = e -> System.out.println("a " + m.getValue() + " " + m.getExtent());
        ChangeListener b = e -> System.out.println("b " + m.getMinimum() + " " + m.getMaximum());
        m.addChangeListener(a);
        m.addChangeListener(b);
        m.addChangeListener(a);
        m.setValue(15);
        m.removeChangeListener(a);
        m.setExtent(1);
        m.removeChangeListener(a);
        m.setMinimum(12);
        m.setMaximum(-4);
        m.removeChangeListener(b);
        m.setValueIsAdjusting(true);
        System.out.println(m.getValueIsAdjusting());
    }
}
