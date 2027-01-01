import java.awt.*;
import javax.swing.*;

public class SwingTableScroll {
    static void increments(Scrollable table, Rectangle visible) {
        for (int axis = 0; axis < 2; axis++) {
            for (int direction = -1; direction <= 1; direction += 2) {
                int unit = table.getScrollableUnitIncrement(visible, axis, direction);
                int block = table.getScrollableBlockIncrement(visible, axis, direction);
                System.out.println(axis + "/" + direction + "/" + unit + "/" + block);
            }
        }
    }
    public static void main(String[] args) {
        JTable table = new JTable(12, 4);
        table.setSize(300, 200);
        table.setRowHeight(16);
        Dimension size = table.getPreferredScrollableViewportSize();
        System.out.println(size.width + "/" + size.height);
        Dimension custom = new Dimension(80, 70);
        table.setPreferredScrollableViewportSize(custom);
        System.out.println(table.getPreferredScrollableViewportSize() == custom);
        System.out.println(table.getScrollableTracksViewportWidth() + "/" + table.getScrollableTracksViewportHeight());
        table.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        table.setFillsViewportHeight(true);
        System.out.println(table.getScrollableTracksViewportWidth() + "/" + table.getScrollableTracksViewportHeight());
        increments(table, new Rectangle(75, 32, 100, 45));
        table.setRowHeight(3, 29);
        increments(table, new Rectangle(90, 38, 110, 50));
        table.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        increments(table, new Rectangle(100, 38, 110, 50));
        JTable empty = new JTable(0, 0);
        empty.setRowHeight(16);
        increments(empty, new Rectangle(0, 0, 100, 45));
        JViewport viewport = new JViewport();
        viewport.setSize(400, 400);
        viewport.setView(table);
        System.out.println(table.getScrollableTracksViewportHeight());
        viewport.setSize(200, 100);
        System.out.println(table.getScrollableTracksViewportHeight());
    }
}
