import javax.swing.SpinnerNumberModel;
import javax.swing.event.ChangeListener;
import javax.swing.event.ChangeEvent;

public class SwingNumericSpinner {
    static class Limit implements Comparable<Object> {
        final int number;
        Limit(int number) { this.number = number; }
        public int compareTo(Object o) {
            System.out.println("bound " + number + " / " + o);
            return Integer.compare(number, ((Number)o).intValue());
        }
    }

    static void show(SpinnerNumberModel n) {
        Object next = n.getNextValue();
        System.out.println(n.getPreviousValue() + ":" + n.getNumber() + ":" + next);
        if (next != null) System.out.println(next.getClass().getName());
    }

    public static void main(String[] args) {
        SpinnerNumberModel m = new SpinnerNumberModel();
        show(m);
        m.addChangeListener(new ChangeListener() {
            public void stateChanged(ChangeEvent e) {
                SpinnerNumberModel n = (SpinnerNumberModel)e.getSource();
                System.out.println(n.getMinimum() + ":" + n.getValue() + ":" +
                                   n.getMaximum() + ":" + n.getStepSize());
            }
        });
        m.setValue(3);
        m.setMinimum(2);
        m.setMaximum(5);
        m.setStepSize(2);
        m.setValue(3);
        m.setStepSize(2);
        show(m);
        m.setValue(7);
        show(m);
        m.setMinimum(null);
        m.setMaximum(null);
        m.setValue(Long.MAX_VALUE);
        show(m);
        show(new SpinnerNumberModel(6, 0, 6, 2));
        show(new SpinnerNumberModel(0.5, 0.25, 1.0, 0.25));
        show(new SpinnerNumberModel((Number)Byte.valueOf((byte)127), null, null, 1));
        show(new SpinnerNumberModel((Number)Short.valueOf((short)-32768), null, null, 1));
        show(new SpinnerNumberModel((Number)Float.valueOf(3.5f), null, null, 0.5d));
        show(new SpinnerNumberModel((Number)Integer.valueOf(3), new Limit(0), new Limit(4), 2));
        try { m.setValue("bad"); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { m.setStepSize(null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerNumberModel(42, 0, 11, 3); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerNumberModel(null, null, null, 1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
