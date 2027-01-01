import java.awt.*;
import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableEdit {
    static void show(JTable table) {
        Component c = table.getEditorComponent();
        System.out.println(table.isEditing() + "/" + table.getEditingRow() + "/" +
                table.getEditingColumn() + "/" + (table.getCellEditor() != null) + "/" +
                (c == null || c.getParent() == table));
    }
    static void rect(JTable table, int row, int column, boolean spacing) {
        Rectangle r = table.getCellRect(row, column, spacing);
        System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);
    }
    public static void main(String[] args) {
        JTable table = new JTable(3, 2);
        table.setSize(200, 100);
        table.setRowHeight(18);
        table.setRowHeight(1, 24);
        table.setIntercellSpacing(new Dimension(3, 5));
        System.out.println(table.getIntercellSpacing().width + "/" + table.getRowMargin());
        rect(table, 1, 1, true);
        rect(table, 1, 1, false);
        rect(table, 2, 0, false);
        rect(table, 3, 1, false);
        rect(table, -1, -1, true);
        table.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        rect(table, 0, 0, true);
        System.out.println(table.columnAtPoint(new Point(190, 3)) + "/" + table.rowAtPoint(new Point(40, 41)));
        table.setComponentOrientation(ComponentOrientation.LEFT_TO_RIGHT);
        show(table);
        System.out.println(table.editCellAt(-1, 0) + "/" + table.editCellAt(2, 2));
        table.setValueAt("original", 1, 1);
        System.out.println(table.editCellAt(1, 1));
        show(table);
        JTextField field = (JTextField)table.getEditorComponent();
        System.out.println(field.getText() + "/" + field.getWidth() + "/" + field.getHeight());
        field.setText("saved");
        System.out.println(table.getCellEditor().stopCellEditing());
        show(table);
        System.out.println(table.getValueAt(1, 1));
        table.editCellAt(1, 1);
        ((JTextField)table.getEditorComponent()).setText("ignored");
        table.getCellEditor().cancelCellEditing();
        System.out.println(table.getValueAt(1, 1));
        show(table);
        DefaultCellEditor check = new DefaultCellEditor(new JCheckBox());
        table.getColumnModel().getColumn(0).setCellEditor(check);
        System.out.println(table.getCellEditor(0, 0) == check);
        System.out.println(table.editCellAt(0, 0, new MouseEvent(table, MouseEvent.MOUSE_PRESSED, 0, 0, 0, 0, 1, false)));
        System.out.println(table.editCellAt(0, 0, new MouseEvent(table, MouseEvent.MOUSE_PRESSED, 0, 0, 5, 5, 1, false)));
        ((JCheckBox)table.getEditorComponent()).doClick(0);
        System.out.println(table.getValueAt(0, 0) + "/" + check.getCellEditorListeners().length);
        show(table);
        table.setDefaultEditor(Object.class, null);
        System.out.println(table.editCellAt(0, 1));
    }
}
