import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeWidgetEdit {
    static class Editor extends DefaultCellEditor {
        boolean veto;
        Editor(JTextField text) { super(text); }
        public boolean stopCellEditing() {
            System.out.println("stop/" + veto);
            return !veto && super.stopCellEditing();
        }
        public void cancelCellEditing() { System.out.println("cancel"); super.cancelCellEditing(); }
    }
    static class Model extends DefaultTreeModel {
        Model(TreeNode node) { super(node); }
        public void valueForPathChanged(TreePath path, Object value) {
            System.out.println("commit/" + path.getLastPathComponent() + "/" + value);
            super.valueForPathChanged(path, value);
        }
    }
    static void report(JTree tree, TreePath path) {
        System.out.println(tree.isEditing() + "/" + path.equals(tree.getEditingPath()) + "/" + tree.isPathSelected(path) + "/" + path.getLastPathComponent());
    }
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("r");
        root.add(new DefaultMutableTreeNode("first"));
        root.add(new DefaultMutableTreeNode("second"));
        JTree tree = new JTree(new Model(root));
        JTextField text = new JTextField();
        Editor editor = new Editor(text);
        tree.setCellEditor(editor);
        TreePath first = tree.getPathForRow(1);
        TreePath second = tree.getPathForRow(2);
        tree.startEditingAtPath(first);
        report(tree, first);
        tree.setEditable(true);
        tree.startEditingAtPath(first);
        report(tree, first);
        text.setText("new");
        System.out.println(tree.stopEditing());
        report(tree,first);
        tree.startEditingAtPath(second);
        text.setText("discard");
        tree.cancelEditing();
        report(tree,second);
        tree.setInvokesStopCellEditing(true);
        tree.startEditingAtPath(first);
        editor.veto = true;
        tree.startEditingAtPath(second);
        report(tree, first);
        editor.veto = false;
        text.setText("again");
        text.postActionEvent();
        report(tree,first);
        System.out.println(tree.stopEditing());
    }
}
