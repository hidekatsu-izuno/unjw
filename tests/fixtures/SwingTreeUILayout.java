import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;

public class SwingTreeUILayout extends BasicTreeUI {
    public static void main(String[] args) {
        JTree tree = new JTree(new String[] {"a","b"});
        SwingTreeUILayout ui = new SwingTreeUILayout();
        System.out.println(ui.getRowHeight()+"/"+ui.isEditable()+"/"+ui.isRootVisible());
        tree.setRootVisible(true);
        tree.setShowsRootHandles(false);
        tree.setRowHeight(25);
        tree.setUI(ui);
        tree.setCellRenderer((t,v,s,e,l,r,f) -> {
            JLabel label = new JLabel();
            label.setPreferredSize(new Dimension(21+r,l ? 19:17));
            return label;
        });
        ui.setLeftChildIndent(4);
        ui.setRightChildIndent(6);
        tree.expandRow(0);
        System.out.println(ui.getModel()==tree.getModel());
        System.out.println(ui.getCellRenderer()==tree.getCellRenderer());
        System.out.println(ui.getLastChildPath(tree.getPathForRow(0)).equals(tree.getPathForRow(2)));
        System.out.println(ui.isLeaf(0)+"/"+ui.isLeaf(1)+"/"+ui.isLeaf(-2));
        Rectangle r = new Rectangle(9,8,7,6);
        AbstractLayoutCache.NodeDimensions dim = ui.createNodeDimensions();
        System.out.println(r==dim.getNodeDimensions(tree.getPathForRow(1).getLastPathComponent(), 1, 1, false, r));
        System.out.println(r.x+"/"+r.y+"/"+r.width+"/"+r.height);
        ui.ensureRowsAreVisible(0,2);
        tree.setLargeModel(true);
        System.out.println(ui.createLayoutCache() instanceof FixedHeightLayoutCache);
        tree.setRowHeight(0);
        System.out.println(ui.createLayoutCache() instanceof VariableHeightLayoutCache);
    }
}
