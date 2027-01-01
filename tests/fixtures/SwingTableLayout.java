import java.awt.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableLayout {
    static void dimensions(Dimension size) {
        System.out.println(size.width + "/" + size.height);
    }
    static void columns(JTable table) {
        TableColumnModel model = table.getColumnModel();
        for (int i = 0; i < model.getColumnCount(); i++) {
            TableColumn c = model.getColumn(i);
            System.out.println(i + "/" + c.getWidth() + "/" + c.getPreferredWidth());
        }
    }
    public static void main(String[] args) {
        JTable table = new JTable(4, 3);
        table.setRowHeight(16);
        table.setRowHeight(2, 21);
        TableColumnModel model = table.getColumnModel();
        for (int i = 0; i < 3; i++) {
            TableColumn c = model.getColumn(i);
            c.setMinWidth(10 + i);
            c.setMaxWidth(140 + i * 30);
            c.setPreferredWidth(40 + i * 20);
        }
        dimensions(table.getMinimumSize());
        dimensions(table.getPreferredSize());
        dimensions(table.getMaximumSize());
        table.setSize(120, 120);
        table.doLayout();
        columns(table);
        table.setSize(253, 120);
        table.sizeColumnsToFit(-1);
        columns(table);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_NEXT_COLUMN);
        TableColumn first = model.getColumn(0);
        first.setWidth(88);
        table.sizeColumnsToFit(0);
        columns(table);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        first.setWidth(46);
        table.sizeColumnsToFit(0);
        columns(table);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_ALL_COLUMNS);
        table.getTableHeader().setResizingColumn(first);
        table.setSize(170, 120);
        table.doLayout();
        columns(table);
        table.getTableHeader().setResizingColumn(null);
        table.setPreferredSize(new Dimension(99, 80));
        dimensions(table.getPreferredSize());
        table.setPreferredSize(null);
        dimensions(table.getPreferredSize());
        table.editCellAt(1, 1);
        table.setSize(230, 120);
        table.doLayout();
        Component editor = table.getEditorComponent();
        System.out.println(table.isEditing() + "/" + editor.getX() + "/" + editor.getWidth());
        table.removeEditor();
    }
}
