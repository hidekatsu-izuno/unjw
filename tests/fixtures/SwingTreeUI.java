import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.TreeUI;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.plaf.metal.MetalTreeUI;
import javax.swing.plaf.synth.SynthTreeUI;
import javax.swing.tree.TreePath;

public class SwingTreeUI {
    static class Delegate extends TreeUI {
        TreePath value = new TreePath("app");
        TreePath editing;
        public void installUI(JComponent c) { System.out.println("install/" + (c instanceof JTree)); }
        public void uninstallUI(JComponent c) { System.out.println("uninstall/" + (c instanceof JTree)); }
        public Rectangle getPathBounds(JTree tree, TreePath path) {
            return value.equals(path) ? new Rectangle(7, 8, 24, 14) : null;
        }
        public TreePath getPathForRow(JTree tree, int row) { return row == 0 ? value : null; }
        public int getRowForPath(JTree tree, TreePath path) { return value.equals(path) ? 0 : -1; }
        public int getRowCount(JTree tree) { return 1; }
        public TreePath getClosestPathForLocation(JTree tree, int x, int y) { return value; }
        public boolean isEditing(JTree tree) { return editing != null; }
        public void cancelEditing(JTree tree) { editing = null; }
        public boolean stopEditing(JTree tree) { editing = null; return true; }
        public TreePath getEditingPath(JTree tree) { return editing; }
        public void startEditingAtPath(JTree tree, TreePath path) { editing = path; }
    }
    public static void main(String[] args) throws Exception {
        JTree tree = new JTree();
        System.out.println((tree.getUI() instanceof MetalTreeUI) + "/" + tree.getUI().getRowCount(tree));
        Delegate delegate = new Delegate();
        tree.setUI(delegate);
        tree.setUI(delegate);
        TreePath path = tree.getPathForRow(0);
        Rectangle r = tree.getRowBounds(0);
        System.out.println(tree.getRowCount() + "/" + path + "/" + tree.getRowForPath(path)
                + "/" + r.x + "/" + r.y + "/" + tree.getClosestRowForLocation(500,500));
        System.out.println(tree.getPathForLocation(7,8) + "/" + tree.getPathForLocation(31,8));
        tree.startEditingAtPath(path);
        System.out.println(tree.isEditing() + "/" + tree.getEditingPath() + "/" + tree.stopEditing());
        tree.startEditingAtPath(path);
        tree.cancelEditing();
        System.out.println(tree.isEditing());
        tree.setUI(null);
        System.out.println(tree.getRowCount() + "/" + tree.getPathForRow(0) + "/" + tree.getRowForPath(path));
        tree.updateUI();
        System.out.println((tree.getUI() instanceof BasicTreeUI) + "/" + tree.getRowCount());
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        tree.updateUI();
        System.out.println((tree.getUI() instanceof SynthTreeUI) + "/" + tree.getRowCount());
    }
}
