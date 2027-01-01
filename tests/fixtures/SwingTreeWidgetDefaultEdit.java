import java.awt.*;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeWidgetDefaultEdit {
    static class Editor extends DefaultTreeCellEditor {
        Editor(JTree tree, DefaultTreeCellRenderer label, TreeCellEditor editor) { super(tree, label, editor); }
        void inspect() {
            System.out.println((editingComponent == null) + "/" + editingContainer.getComponentCount() + "/" + lastRow);
        }
    }
    public static void main(String[] args) {
        JTree tree = new JTree();
        tree.setEditable(true);
        System.out.println(tree.getCellEditor() instanceof DefaultTreeCellEditor);
        TreePath node = tree.getPathForRow(1);
        tree.startEditingAtPath(node);
        System.out.println(tree.isEditing() + "/" + tree.getCellEditor().getCellEditorValue());
        tree.cancelEditing();
        JTextField text = new JTextField();
        Editor editor = new Editor(tree, (DefaultTreeCellRenderer)tree.getCellRenderer(), new DefaultCellEditor(text));
        editor.setBorderSelectionColor(Color.orange);
        System.out.println((editor.getBorderSelectionColor() == Color.orange) + "/" + editor.isCellEditable(null));
        tree.setCellEditor(editor);
        tree.startEditingAtPath(node);
        editor.inspect();
        text.setText("edited");
        System.out.println(tree.stopEditing() + "/" + node.getLastPathComponent());
        editor.inspect();
        tree.startEditingAtPath(node);
        editor.inspect();
        tree.cancelEditing();
        editor.inspect();
    }
}
