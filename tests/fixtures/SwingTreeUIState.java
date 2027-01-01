import javax.swing.*;
import javax.swing.tree.*;
import javax.swing.plaf.basic.BasicTreeUI;

public class SwingTreeUIState extends BasicTreeUI {
    int updates;
    protected void updateCachedPreferredSize() { updates++; super.updateCachedPreferredSize(); }
    protected void prepareForUIInstall() { super.prepareForUIInstall(); System.out.println("prepare "+(treeModel==tree.getModel())); }
    protected void completeUIInstall() { super.completeUIInstall(); System.out.println("ready "+(nodeDimensions!=null)); }
    protected void prepareForUIUninstall() { super.prepareForUIUninstall(); System.out.println("before "+(tree!=null)); }
    protected void completeUIUninstall() { super.completeUIUninstall(); System.out.println("after "+(treeState==null)); }
    void dump() {
        System.out.println(treeState.getRowCount()+"/"+treeState.isRootVisible()+"/"+(treeState.getModel()==getModel())+"/"+(getSelectionModel()==tree.getSelectionModel()));
    }
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("root");
        DefaultMutableTreeNode a = new DefaultMutableTreeNode("a");
        root.add(a); a.add(new DefaultMutableTreeNode("b"));
        DefaultTreeModel m = new DefaultTreeModel(root);
        JTree tree = new JTree(m);
        SwingTreeUIState ui = new SwingTreeUIState();
        tree.setUI(ui);
        ui.dump();
        tree.expandRow(1);
        ui.dump();
        tree.collapseRow(1);
        ui.dump();
        tree.setRootVisible(false);
        tree.setSelectionModel(new DefaultTreeSelectionModel());
        tree.setRowHeight(23);
        tree.setLargeModel(true);
        System.out.println(ui.treeState instanceof FixedHeightLayoutCache);
        ui.dump();
        m.insertNodeInto(new DefaultMutableTreeNode("c"),root,1);
        ui.dump();
        tree.setRowHeight(0);
        System.out.println(ui.treeState instanceof VariableHeightLayoutCache);
        ui.updateSize();
        ui.updates=0;
        ui.getPreferredSize(tree);
        ui.getPreferredSize(tree);
        System.out.println(ui.validCachedPreferredSize+"/"+ui.updates);
        tree.setUI(null);
    }
}
