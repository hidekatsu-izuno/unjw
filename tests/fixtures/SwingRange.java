import javax.swing.DefaultBoundedRangeModel;

public class SwingRange {
    static final class Range extends DefaultBoundedRangeModel {
        int calls;
        @Override protected void fireStateChanged() {
            calls++;
            super.fireStateChanged();
        }
    }

    public static void main(String[] args) {
        Range range = new Range();
        range.addChangeListener(event -> {
            if (event.getSource() != range) throw new AssertionError();
            System.out.println(range.getValue() + "/" + range.getExtent() + "/"
                    + range.getMinimum() + "/" + range.getMaximum() + "/" + range.getValueIsAdjusting());
        });
        range.setRangeProperties(30, 999, 40, 10, true);
        range.setRangeProperties(30, 999, 40, 10, true);
        range.setRangeProperties(Integer.MAX_VALUE - 2, Integer.MAX_VALUE, 0, Integer.MAX_VALUE, false);
        range.setRangeProperties(Integer.MIN_VALUE, Integer.MAX_VALUE, 0, Integer.MAX_VALUE, true);
        range.setRangeProperties(-12, -8, 0, 10, false);
        range.setValueIsAdjusting(true);
        range.setValueIsAdjusting(true);
        System.out.println("notifications=" + range.calls);
    }
}
