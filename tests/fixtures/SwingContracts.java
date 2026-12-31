import javax.swing.SpinnerModel;
import javax.swing.event.ChangeEvent;
import javax.swing.event.ChangeListener;
import javax.swing.text.TabableView;
import javax.swing.text.TabExpander;

public class SwingContracts {
    static class Counter implements SpinnerModel {
        private Integer value = 4;
        private ChangeListener listener;
        public Object getValue() { return value; }
        public Object getNextValue() { return value + 1; }
        public Object getPreviousValue() { return value - 1; }
        public void setValue(Object next) {
            value = (Integer) next;
            if (listener != null) listener.stateChanged(new ChangeEvent(this));
        }
        public void addChangeListener(ChangeListener l) { listener = l; }
        public void removeChangeListener(ChangeListener l) {
            if (listener == l) listener = null;
        }
    }

    static class Tabs implements TabableView, TabExpander {
        public float getPartialSpan(int p0, int p1) { return (p1 - p0) * 5; }
        public float getTabbedSpan(float x, TabExpander e) { return e.nextTabStop(x, 2) - x; }
        public float nextTabStop(float x, int pos) { return 16 + pos * 8; }
    }

    public static void main(String[] args) {
        SpinnerModel m = new Counter();
        ChangeListener listener = new ChangeListener() {
            public void stateChanged(ChangeEvent event) {
                SpinnerModel model = (SpinnerModel) event.getSource();
                System.out.println(model.getValue());
            }
        };
        m.addChangeListener(listener);
        m.setValue(m.getNextValue());
        m.removeChangeListener(listener);
        m.setValue(m.getPreviousValue());
        System.out.println(m.getValue());
        TabableView view = new Tabs();
        System.out.println(view.getTabbedSpan(view.getPartialSpan(1, 4), (TabExpander) view));
    }
}
