import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;

public class SwingTreeUIEditor extends BasicTreeUI {
    static class Editor extends AbstractCellEditor implements TreeCellEditor {
        int stops,cancels;
        public Object getCellEditorValue() { return "changed"; }
        public java.awt.Component getTreeCellEditorComponent(JTree t, Object v, boolean s,
                boolean exp, boolean leaf, int row) { return new JLabel("editing"); }
        public boolean stopCellEditing() { stops++; return super.stopCellEditing(); }
        public void cancelCellEditing() { cancels++; super.cancelCellEditing(); }
    }
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("old");
        JTree tree = new JTree(root);
        SwingTreeUIEditor ui = new SwingTreeUIEditor();
        tree.setUI(ui);
        tree.setSize(200,200);
        tree.setEditable(true);
        Editor editor = new Editor();
        tree.setCellEditor(editor);
        ui.updateRenderer();
        System.out.println((ui.getCellEditor()==editor)+"/"+(ui.currentCellRenderer==tree.getCellRenderer()));
        TreePath path = tree.getPathForRow(0);
        tree.startEditingAtPath(path);
        System.out.println((ui.editingComponent!=null)+"/"+ui.editingRow+"/"+path.equals(ui.editingPath));
        ui.completeEditing();
        System.out.println(tree.isEditing()+"/"+editor.cancels+"/"+root);
        tree.startEditingAtPath(path);
        ui.new CellEditorHandler().editingStopped(null);
        System.out.println(tree.isEditing()+"/"+root);
        tree.startEditingAtPath(path);
        tree.setInvokesStopCellEditing(true);
        ui.completeEditing();
        System.out.println(editor.stops+"/"+tree.isEditing());
    }
}
