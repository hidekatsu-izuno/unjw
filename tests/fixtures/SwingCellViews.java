import java.awt.*;
import javax.swing.*;
import javax.swing.tree.*;
import javax.swing.table.*;

public class SwingCellViews implements TableCellRenderer {
    JLabel label = new JLabel("test");
    public Component getTableCellRendererComponent(JTable table, Object value, boolean selected, boolean focus, int row, int col) {
        System.out.println(selected + "/" + focus + "/" + row + "/" + col);
        label.setBackground(Color.red);
        return selected ? label : null;
    }
    public static void main(String[] args) {
        JTable table = new JTable(2, 2);
        table.setValueAt("one", 1, 0);
        System.out.println(table.getRowCount() + "/" + table.getColumnCount() + "/" + table.getColumnName(1) + "/" + table.getValueAt(1, 0));
        table.getColumnModel().moveColumn(0, 1);
        System.out.println(table.getValueAt(1, 1) + "/" + table.getColumnName(0) + "/" + table.isCellEditable(1, 1));
        SwingCellViews renderer = new SwingCellViews();
        table.setDefaultRenderer(Object.class, renderer);
        JCheckBox box = new JCheckBox();
        DefaultCellEditor check = new DefaultCellEditor(box);
        System.out.println(check.getTableCellEditorComponent(table, "true", true, 1, 0) == box);
        System.out.println(box.isSelected() + "/" + box.isOpaque() + "/" + (box.getBackground() == Color.red));
        check.getTableCellEditorComponent(table, null, false, 0, 0);
        System.out.println(box.isSelected() + "/" + box.isOpaque());
        JTree tree = new JTree();
        TreeModel model = tree.getModel();
        Object root = model.getRoot();
        System.out.println(root + "/" + model.getChildCount(root) + "/" + model.getChild(model.getChild(root, 2), 3));
        DefaultCellEditor editor = new DefaultCellEditor(new JTextField());
        editor.getTreeCellEditorComponent(tree, root, true, true, false, 0);
        System.out.println(editor.getCellEditorValue());
        editor.getTreeCellEditorComponent(tree, null, false, false, true, 1);
        System.out.println("empty/" + editor.getCellEditorValue());
    }
}
