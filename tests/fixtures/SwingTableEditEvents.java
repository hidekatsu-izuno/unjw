import javax.swing.*;
import javax.swing.table.*;

public class SwingTableEditEvents {
    static class Editor extends DefaultCellEditor {
        boolean allow;
        Editor() { super(new JTextField()); }
        public boolean stopCellEditing() {
            System.out.println("stop/" + allow);
            return allow && super.stopCellEditing();
        }
        public void cancelCellEditing() {
            System.out.println("cancel");
            super.cancelCellEditing();
        }
    }
    static class Numbers extends DefaultTableModel {
        Numbers() { super(1, 2); }
        public Class<?> getColumnClass(int column) {
            return column == 0 ? Integer.class : Boolean.class;
        }
    }
    public static void main(String[] args) {
        DefaultTableModel model = new DefaultTableModel(3, 2);
        JTable table = new JTable(model);
        Editor editor = new Editor();
        table.setDefaultEditor(Object.class, editor);
        table.setRowHeight(1, 27);
        System.out.println(table.getDefaultEditor(String.class) == editor);
        System.out.println(table.editCellAt(1, 0));
        ((JTextField)table.getEditorComponent()).setText("kept");
        System.out.println(table.editCellAt(0, 1) + "/" + table.getEditingRow());
        model.insertRow(0, new Object[]{"inserted", null});
        System.out.println(table.getEditingRow() + "/" + table.getRowHeight(2));
        editor.allow = true;
        System.out.println(table.editCellAt(3, 0) + "/" + model.getValueAt(2, 0));
        model.removeRow(0);
        System.out.println(table.getEditingRow() + "/" + table.getRowHeight(1));
        model.removeRow(2);
        System.out.println(table.isEditing() + "/" + editor.getCellEditorListeners().length);
        table.editCellAt(0, 0);
        table.setEnabled(false);
        System.out.println(table.getCellEditor() == null);
        table.setEnabled(true);
        table.editCellAt(0, 0);
        table.removeEditor();
        System.out.println(table.isEditing() + "/" + editor.getCellEditorListeners().length);

        JTable numbers = new JTable(new Numbers());
        numbers.setValueAt(Integer.valueOf(10), 0, 0);
        System.out.println(numbers.editCellAt(0, 0));
        JTextField field = (JTextField)numbers.getEditorComponent();
        field.setText("bad");
        System.out.println(numbers.getCellEditor().stopCellEditing() + "/" + numbers.isEditing());
        field.setText("42");
        System.out.println(numbers.getCellEditor().stopCellEditing() + "/" + numbers.getValueAt(0, 0));
        System.out.println(numbers.getValueAt(0, 0) instanceof Integer);
        numbers.editCellAt(0, 1);
        ((JCheckBox)numbers.getEditorComponent()).doClick(0);
        System.out.println(numbers.getValueAt(0, 1) + "/" + numbers.isEditing());
    }
}
