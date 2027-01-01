import java.awt.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableHeader {
    static class Header extends JTableHeader {
        int changes;
        public void resizeAndRepaint() { changes++; }
        public void init() { initializeLocalVars(); }
    }
    static void positions(JTableHeader h) {
        for (int i = -1; i <= 3; i++) {
            Rectangle r = h.getHeaderRect(i);
            System.out.println(i + "/" + r.x + "/" + r.y + "/" + r.width + "/" + r.height);
            System.out.println(h.columnAtPoint(new Point(r.x, -1)) + "/" +
                    h.columnAtPoint(new Point(r.x + r.width - 1, 12)));
        }
    }
    public static void main(String[] args) throws Exception {
        JTable table = new JTable(1, 3);
        JTableHeader original = table.getTableHeader();
        System.out.println((original.getTable() == table) + "/" + (original.getColumnModel() == table.getColumnModel()));
        Header h = new Header();
        System.out.println(h.getUIClassID() + "/" + h.getUI().getClass().getName());
        System.out.println(h.isOpaque() + "/" + h.getReorderingAllowed() + "/" +
                h.getResizingAllowed() + "/" + h.getUpdateTableInRealTime());
        System.out.println(h.getColumnModel().getColumnCount() + "/" + (h.getDefaultRenderer() instanceof JLabel));
        h.addPropertyChangeListener(e -> {
            String key = e.getPropertyName();
            if (key.equals("table") || key.equals("columnModel") || key.equals("reorderingAllowed")
                    || key.equals("resizingAllowed") || key.equals("updateTableInRealTime")) {
                System.out.println(key + "/" + (e.getOldValue() == null) + "/" + (e.getNewValue() == null));
            }
        });
        table.setTableHeader(h);
        table.setTableHeader(h);
        System.out.println((original.getTable() == null) + "/" + (h.getTable() == table) + "/" +
                (h.getColumnModel() == table.getColumnModel()));
        TableColumnModel prior = h.getColumnModel();
        DefaultTableColumnModel columns = new DefaultTableColumnModel();
        table.setColumnModel(columns);
        System.out.println(h.getColumnModel() == columns);
        h.changes = 0;
        prior.addColumn(new TableColumn());
        h.setColumnModel(columns);
        System.out.println(h.changes);
        for (int i = 0; i < 3; i++) columns.addColumn(new TableColumn(i, 25 + i * 10));
        columns.setColumnMargin(3);
        System.out.println(h.changes);
        h.setReorderingAllowed(false);
        h.setReorderingAllowed(false);
        h.setResizingAllowed(false);
        h.setUpdateTableInRealTime(false);
        h.setDraggedColumn(columns.getColumn(1));
        h.setDraggedDistance(-9);
        h.setResizingColumn(columns.getColumn(0));
        System.out.println((h.getDraggedColumn() == columns.getColumn(1)) + "/" + h.getDraggedDistance()
                + "/" + (h.getResizingColumn() == columns.getColumn(0)) + "/" + h.getUpdateTableInRealTime());
        table.setSize(180, 80);
        h.setSize(200, 18);
        positions(h);
        h.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        positions(h);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        table.setAutoResizeMode(-1);
        System.out.println(table.getAutoResizeMode());
        positions(h);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_LAST_COLUMN);
        System.out.println(h.getResizingColumn() == columns.getColumn(2));
        try { h.setColumnModel(null); } catch (IllegalArgumentException ex) { System.out.println("null model"); }
        table.setTableHeader(null);
        System.out.println((h.getTable() == null) + "/" + (table.getTableHeader() == null));
        h.init();
        System.out.println((h.getDraggedColumn() == null) + "/" + h.getDraggedDistance() + "/" +
                (h.getResizingColumn() == null) + "/" + h.getUpdateTableInRealTime());
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        h.updateUI();
        System.out.println(h.getUI().getClass().getName());
    }
}
