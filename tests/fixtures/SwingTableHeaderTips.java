import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableHeaderTips extends JLabel implements TableCellRenderer {
    private final String title;
    SwingTableHeaderTips(String name) { title = name; }
    public Component getTableCellRendererComponent(JTable table, Object value, boolean selected,
            boolean focused, int row, int column) {
        System.out.println(title + "/" + value + "/" + selected + "/" + focused + "/" + row + "/" + column);
        return this;
    }
    public String getToolTipText(MouseEvent e) {
        if (e.getY() < 0) return null;
        return (e.getSource() == this) + "/" + title + "/" + e.getX() + "/" + e.getY()
            + "/" + e.getClickCount() + "/" + e.getButton();
    }
    static void tip(JTableHeader h, int x, int y) {
        MouseEvent e = new MouseEvent(h, MouseEvent.MOUSE_MOVED, 12L, 0, x, y, 2, false);
        System.out.println(h.getToolTipText(e));
    }
    public static void main(String[] args) {
        JTableHeader h = new JTableHeader();
        h.setSize(180, 24);
        h.setToolTipText("fallback");
        h.setDefaultRenderer(new SwingTableHeaderTips("default"));
        TableColumn first = new TableColumn(0, 30);
        first.setHeaderValue("one");
        TableColumn second = new TableColumn(1, 50);
        second.setHeaderValue("two");
        second.setHeaderRenderer(new SwingTableHeaderTips("local"));
        h.getColumnModel().addColumn(first);
        h.getColumnModel().addColumn(second);
        tip(h, 0, 10);
        tip(h, 38, 5);
        tip(h, 45, -1);
        tip(h, 82, 6);
        h.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        tip(h, 140, 4);
    }
}
