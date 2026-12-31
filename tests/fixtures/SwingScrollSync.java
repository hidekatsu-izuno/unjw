import javax.swing.*;
import java.awt.*;

public class SwingScrollSync {
    static JPanel sheet() {
        JPanel p = new JPanel();
        p.setPreferredSize(new Dimension(300, 220));
        return p;
    }
    static void show(JScrollPane pane) {
        Point p = pane.getViewport().getViewPosition();
        JScrollBar v = pane.getVerticalScrollBar();
        JScrollBar h = pane.getHorizontalScrollBar();
        System.out.println(p.x + "/" + p.y + " " + h.getValue() + "/" + v.getValue()
            + " " + h.getVisibleAmount() + "/" + v.getVisibleAmount()
            + " " + h.getMaximum() + "/" + v.getMaximum());
        System.out.println(pane.getRowHeader().getViewPosition().y + "/" + pane.getColumnHeader().getViewPosition().x);
    }
    public static void main(String[] args) {
        SwingUtilities.invokeLater(() -> {
            JScrollPane pane = new JScrollPane(sheet());
            pane.setRowHeaderView(sheet());
            pane.setColumnHeaderView(sheet());
            JViewport viewport = pane.getViewport();
            viewport.setExtentSize(new Dimension(100, 85));
            viewport.setViewSize(new Dimension(300, 220));
            viewport.setViewPosition(new Point(17, 26));
            show(pane);
            pane.getVerticalScrollBar().setValue(52);
            pane.getHorizontalScrollBar().setValue(60);
            show(pane);
            JScrollBar old = pane.getVerticalScrollBar();
            pane.setVerticalScrollBar(new JScrollBar(JScrollBar.VERTICAL, 0, 85, 0, 220));
            pane.getVerticalScrollBar().setValue(13);
            old.setValue(74);
            show(pane);
            JScrollBar current = pane.getVerticalScrollBar();
            BoundedRangeModel previous = current.getModel();
            current.setModel(new DefaultBoundedRangeModel(0, 85, 0, 220));
            current.setValue(31);
            previous.setValue(50);
            show(pane);
            pane.updateUI();
            viewport.setViewPosition(new Point(20, 21));
            show(pane);
        });
    }
}
