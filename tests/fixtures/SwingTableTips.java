import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableTips extends JLabel implements TableCellRenderer {
    public Component getTableCellRendererComponent(JTable table, Object value, boolean selected,
            boolean focused, int row, int column) {
        System.out.println(row + "/" + column + "/" + selected);
        return this;
    }
    public String getToolTipText(MouseEvent e) {
        if (e.getX() == 0) return null;
        return (e.getSource() == this) + "/" + e.getX() + "/" + e.getY() + "/"
            + e.getXOnScreen() + "/" + e.getYOnScreen() + "/" + e.getClickCount() + "/" + e.getButton();
    }
    static void tip(JTable t, int x, int y) {
        MouseEvent e = new MouseEvent(t, MouseEvent.MOUSE_MOVED, 12L, 0, x, y, 200, 300, 2, false, 0);
        System.out.println(t.getToolTipText(e));
    }
    public static void main(String[] args) {
        JTable t = new JTable(2, 2);
        t.setToolTipText("default");
        t.setDefaultRenderer(Object.class, new SwingTableTips());
        t.setRowHeight(20);
        t.setIntercellSpacing(new Dimension(4, 4));
        tip(t, 89, 27);
        tip(t, 2, 10);
        tip(t, 300, 2);
        tip(t, 13, 70);
    }
}
