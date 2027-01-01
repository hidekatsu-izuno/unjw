import java.awt.*;
import java.awt.event.*;
import java.util.Hashtable;
import javax.swing.*;
import javax.swing.plaf.basic.BasicSliderUI;

public class SwingBasicSlider extends BasicSliderUI {
    SwingBasicSlider(JSlider s) { super(s); }
    static String box(Rectangle r) {
        return r.x + "/" + r.y + "/" + r.width + "/" + r.height;
    }
    static String size(Dimension d) { return d.width + "x" + d.height; }
    void report() {
        calculateGeometry();
        System.out.println(box(trackRect) + " " + box(thumbRect) + " " + box(tickRect));
        System.out.println(size(getMinimumSize(slider)) + " " + size(getPreferredSize(slider))
            + " " + size(getMaximumSize(slider)));
        boolean vertical = slider.getOrientation() == JSlider.VERTICAL;
        for (int value : new int[]{-10, 0, 45, 90}) {
            int pos = vertical ? yPositionForValue(value) : xPositionForValue(value);
            System.out.println(value + " -> " + pos + " -> " +
                (vertical ? valueForYPosition(pos) : valueForXPosition(pos)));
        }
    }
    static class Label extends JLabel {
        final int width;
        Label(int w) { width = w; }
        public Dimension getPreferredSize() { return new Dimension(width, 17); }
        public int getBaseline(int w, int h) { return 12; }
    }
    public static void main(String[] args) {
        JSlider s = new JSlider(-10, 90, 10);
        s.setSize(203, 70);
        SwingBasicSlider ui = new SwingBasicSlider(s);
        s.setUI(ui);
        ui.report();
        s.setMinorTickSpacing(10);
        s.setPaintTicks(true);
        s.setSnapToTicks(true);
        s.setValue(46);
        System.out.println(s.getValue());
        ui.scrollByUnit(-1);
        System.out.println(s.getValue());
        Hashtable<Integer,JComponent> labels = new Hashtable<>();
        labels.put(90, new Label(11));
        labels.put(-10, new Label(23));
        labels.put(50, new Label(49));
        s.setLabelTable(labels);
        s.setPaintLabels(true);
        System.out.println(ui.getLowestValue() + "/" + ui.getHighestValue() + "/"
            + ui.getWidthOfWidestLabel() + "/" + ui.labelsHaveSameBaselines());
        ui.report();
        s.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        ui.report();
        s.setSize(80, 203);
        s.setOrientation(JSlider.VERTICAL);
        s.setInverted(true);
        ui.report();
        s.setModel(new DefaultBoundedRangeModel(40, 0, 0, 90));
        s.setSnapToTicks(false);
        for (String key : new String[]{"positiveUnitIncrement", "negativeBlockIncrement", "minScroll", "maxScroll"}) {
            Action a = s.getActionMap().get(key);
            a.actionPerformed(new ActionEvent(s, 0, key));
            System.out.println(key + "/" + s.getValue());
        }
    }
}
