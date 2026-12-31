import javax.swing.*;
import java.awt.event.*;

public class SwingScrollBar {
    static class ScrollBar extends JScrollBar {
        ScrollBar() { super(HORIZONTAL, 20, 0, 5, 55); }
        void fire() { fireAdjustmentValueChanged(601, AdjustmentEvent.BLOCK_INCREMENT, 91); }
    }
    public static void main(String[] args) {
        JScrollBar defaults = new JScrollBar();
        System.out.println(defaults.getUIClassID() + "/" + (defaults.getUI() != null) + "/" + defaults.getOrientation());
        System.out.println(defaults.getUnitIncrement() + "/" + defaults.getBlockIncrement() + "/" + defaults.getVisibleAmount());
        ScrollBar bar = new ScrollBar();
        System.out.println(bar.getBlockIncrement(-1) + "/" + bar.getValue() + "/" + bar.getMinimum() + "/" + bar.getMaximum());
        bar.setUnitIncrement(3);
        bar.setBlockIncrement(9);
        System.out.println(bar.getUnitIncrement(1) + "/" + bar.getBlockIncrement());
        AdjustmentListener first = e -> System.out.println("first/" + (e.getAdjustable() == bar) + "/" + e.getValue() + "/" + e.getValueIsAdjusting());
        bar.addAdjustmentListener(first);
        bar.addAdjustmentListener(e -> System.out.println("second/" + e.getID() + "/" + e.getAdjustmentType()));
        bar.setValueIsAdjusting(true);
        bar.setValues(44, 8, 0, 50);
        bar.fire();
        bar.removeAdjustmentListener(first);
        System.out.println(bar.getAdjustmentListeners().length);
        BoundedRangeModel old = bar.getModel();
        bar.setModel(new DefaultBoundedRangeModel(6, 3, 0, 12));
        old.setValue(17);
        bar.setValue(100);
        System.out.println(bar.getValue() + "/" + bar.getVisibleAmount());
    }
}
