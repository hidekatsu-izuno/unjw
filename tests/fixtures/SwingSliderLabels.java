import java.util.Dictionary;
import java.util.Hashtable;
import javax.swing.*;
import javax.swing.plaf.UIResource;

public class SwingSliderLabels {
    static class Slider extends JSlider {
        Slider() { super(1, 10, 3); }
        void refresh() { updateLabelUIs(); }
    }
    static void labels(Slider s) {
        Dictionary<?, ?> d = s.getLabelTable();
        String result = "";
        for (int i = -2; i <= 14; i++) {
            JLabel item = (JLabel)d.get(i);
            if (item != null) result += i + "=" + item.getText() + (item instanceof UIResource ? "*" : "") + " ";
        }
        System.out.println(result);
    }
    public static void main(String[] args) {
        Slider s = new Slider();
        s.setMajorTickSpacing(3);
        System.out.println(s.getLabelTable() == null);
        s.setPaintLabels(true);
        labels(s);
        JLabel first = (JLabel)s.getLabelTable().get(1);
        System.out.println(first.getName() + " " + first.getHorizontalAlignment());
        Hashtable<Integer,JComponent> d = s.createStandardLabels(3);
        JLabel custom = new JLabel("custom");
        d.put(4, custom);
        s.setLabelTable(d);
        s.setMinimum(-2);
        labels(s);
        s.setMaximum(7);
        labels(s);
        System.out.println(s.getLabelTable() == d && d.get(4) == custom);
        s.setLabelTable(s.createStandardLabels(2, 3));
        s.setMinimum(-1);
        s.setMaximum(13);
        labels(s);
        s.setFont(new java.awt.Font("Dialog", 0, 16));
        s.refresh();
        System.out.println(((JLabel)s.getLabelTable().get(3)).getFont().getSize());
        try { s.createStandardLabels(0); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { s.createStandardLabels(1, 15); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        s.setLabelTable(null);
        System.out.println(s.getLabelTable() == null);
    }
}
