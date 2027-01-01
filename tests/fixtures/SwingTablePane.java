import javax.swing.*;
import javax.swing.border.*;

public class SwingTablePane extends JTable {
    public static void main(String[] args) {
        SwingTablePane t = new SwingTablePane();
        t.configureEnclosingScrollPane();
        JScrollPane pane = JTable.createScrollPaneForTable(t);
        System.out.println(pane.getViewport().getView() == t);
        JLabel corner = new JLabel();
        Border custom = new EmptyBorder(1,2,3,4);
        pane.setBorder(custom);
        pane.setCorner(JScrollPane.UPPER_TRAILING_CORNER, corner);
        t.configureEnclosingScrollPane();
        System.out.println(pane.getColumnHeader().getView() == t.getTableHeader());
        System.out.println(pane.getBorder() == custom);
        t.unconfigureEnclosingScrollPane();
        System.out.println(pane.getColumnHeader().getView() == null);
        System.out.println(pane.getCorner(JScrollPane.UPPER_TRAILING_CORNER) == corner);
        pane.setRowHeaderView(t);
        t.configureEnclosingScrollPane();
        System.out.println(pane.getColumnHeader().getView() == null);
    }
}
