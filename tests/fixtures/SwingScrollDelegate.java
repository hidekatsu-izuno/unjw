import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicScrollPaneUI;
public class SwingScrollDelegate extends BasicScrollPaneUI {
    int sets, clears, changes, wheel;
    protected void installDefaults(JScrollPane p) { sets++; super.installDefaults(p); }
    protected void uninstallDefaults(JScrollPane p) { clears++; super.uninstallDefaults(p); }
    protected void updateScrollBarDisplayPolicy(java.beans.PropertyChangeEvent e) {
        changes++;
        super.updateScrollBarDisplayPolicy(e);
    }
    protected MouseWheelListener createMouseWheelListener() {
        wheel++;
        return super.createMouseWheelListener();
    }
    static void position(JScrollPane p) {
        Point pt = p.getViewport().getViewPosition();
        System.out.println(pt.x + "/" + pt.y);
    }
    void click(JScrollPane p, int mods, int type, int count, int turns) {
        MouseWheelEvent event = new MouseWheelEvent(p, MouseEvent.MOUSE_WHEEL,
            50, mods, 1, 1, 0, false, type, count, turns);
        for (MouseWheelListener listener : p.getMouseWheelListeners())
            listener.mouseWheelMoved(event);
        System.out.println(event.isConsumed());
        position(p);
    }
    public static void main(String[] args) {
        JPanel view = new JPanel();
        view.setPreferredSize(new Dimension(300, 400));
        JScrollPane p = new JScrollPane(view);
        SwingScrollDelegate ui = new SwingScrollDelegate();
        p.setUI(ui);
        p.setVerticalScrollBarPolicy(JScrollPane.VERTICAL_SCROLLBAR_ALWAYS);
        p.setHorizontalScrollBarPolicy(JScrollPane.HORIZONTAL_SCROLLBAR_ALWAYS);
        System.out.println(ui.sets + "/" + ui.changes + "/" + ui.wheel);
        p.getViewport().setExtentSize(new Dimension(64, 90));
        p.getViewport().setViewSize(new Dimension(300, 400));
        p.getVerticalScrollBar().setVisible(true);
        p.getHorizontalScrollBar().setVisible(true);
        p.getVerticalScrollBar().setUnitIncrement(5);
        p.getHorizontalScrollBar().setUnitIncrement(7);
        p.getVerticalScrollBar().setBlockIncrement(40);
        ui.click(p, 0, MouseWheelEvent.WHEEL_UNIT_SCROLL, 3, 1);
        ui.click(p, InputEvent.SHIFT_DOWN_MASK, MouseWheelEvent.WHEEL_UNIT_SCROLL, 3, 1);
        ui.click(p, 0, MouseWheelEvent.WHEEL_BLOCK_SCROLL, 1, 1);
        p.setWheelScrollingEnabled(false);
        ui.click(p, 0, MouseWheelEvent.WHEEL_UNIT_SCROLL, 2, -1);
        for (String key : new String[]{"scrollHome","unitScrollRight","scrollDown","scrollEnd"}) {
            p.getActionMap().get(key).actionPerformed(new ActionEvent(p, 1, key));
            position(p);
        }
        System.out.println(ui.getMaximumSize(p).width + "/" + ui.getBaseline(p, 50, 50));
        p.setUI(null);
        System.out.println(ui.clears + "/" + p.getMouseWheelListeners().length);
    }
}
