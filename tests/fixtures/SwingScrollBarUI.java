import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingScrollBarUI extends BasicScrollBarUI {
    protected JButton createIncreaseButton(int direction) {
        JButton b = super.createIncreaseButton(direction);
        b.setPreferredSize(new Dimension(13, 17));
        return b;
    }
    protected JButton createDecreaseButton(int direction) {
        JButton b = super.createDecreaseButton(direction);
        b.setPreferredSize(new Dimension(11, 9));
        return b;
    }
    void bounds(Rectangle r) {
        System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);
    }
    void showLayout() {
        scrollbar.doLayout();
        bounds(decrButton.getBounds());
        bounds(incrButton.getBounds());
        bounds(getTrackBounds());
        bounds(getThumbBounds());
    }
    void invoke(String key) {
        Action a = scrollbar.getActionMap().get(key);
        a.actionPerformed(new ActionEvent(scrollbar, ActionEvent.ACTION_PERFORMED, key));
        System.out.println(key + "/" + scrollbar.getValue());
    }
    void run() {
        System.out.println((scrollbar.getLayout() == this) + "/" + scrollbar.getComponentCount()
            + "/" + scrollTimer.getDelay() + "/" + scrollTimer.getInitialDelay());
        showLayout();
        scrollbar.setUnitIncrement(3);
        scrollbar.setBlockIncrement(19);
        invoke("positiveUnitIncrement");
        invoke("negativeBlockIncrement");
        invoke("minScroll");
        invoke("maxScroll");
        scrollByUnit(-1);
        scrollByBlock(-1);
        System.out.println(scrollbar.getValue());
        scrollbar.setOrientation(JScrollBar.HORIZONTAL);
        scrollbar.setSize(160, 16);
        scrollbar.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        showLayout();
        System.out.println(((BasicArrowButton) incrButton).getDirection());
        scrollbar.setModel(new DefaultBoundedRangeModel(25, 25, 0, 100));
        showLayout();
        scrollbar.setValue(50);
        bounds(getThumbBounds());
        setThumbRollover(true);
        System.out.println(isThumbRollover());
        scrollbar.setUI(null);
        System.out.println(scrollbar == null);
    }
    public static void main(String[] args) {
        JScrollBar b = new JScrollBar(JScrollBar.VERTICAL, 25, 20, 0, 100);
        b.setSize(16, 160);
        SwingScrollBarUI ui = new SwingScrollBarUI();
        b.setUI(ui);
        ui.run();
        System.out.println(b.getComponentCount() + "/" + (b.getLayout() == null));
    }
}
