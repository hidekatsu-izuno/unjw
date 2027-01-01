import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.metal.*;

public class SwingMetalScrollButtons extends MetalScrollBarUI {
    void print() {
        Dimension a = increaseButton.getPreferredSize();
        Dimension b = decreaseButton.getPreferredSize();
        System.out.println(isFreeStanding + "/" + scrollBarWidth + "/" +
            increaseButton.getButtonWidth() + "/" + a.width + "/" + a.height +
            "/" + b.width + "/" + b.height + "/" + getMinimumThumbSize().width);
    }
    public static void main(String[] args) {
        for (int dir : new int[] {1, 3, 5, 7}) {
            MetalScrollButton b = new MetalScrollButton(dir, 19, true);
            Dimension d = b.getPreferredSize();
            b.setFreeStanding(false);
            Dimension m = b.getMinimumSize();
            System.out.println(dir + "/" + d.width + "/" + d.height + "/" + m.width + "/" + m.height);
        }
        JScrollBar bar = new JScrollBar();
        SwingMetalScrollButtons ui = new SwingMetalScrollButtons();
        bar.setUI(ui);
        ui.print();
        bar.putClientProperty(FREE_STANDING_PROP, Boolean.FALSE);
        ui.print();
        bar.putClientProperty(FREE_STANDING_PROP, Boolean.TRUE);
        ui.print();
    }
}
