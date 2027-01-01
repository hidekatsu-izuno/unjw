import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeSupport extends JTree {
    static class Label extends JLabel implements TreeCellRenderer {
        public Component getTreeCellRendererComponent(JTree t, Object value, boolean selected, boolean expanded, boolean leaf, int row, boolean focus) {
            setText(value.toString());
            return this;
        }
        public String getToolTipText(MouseEvent e) { return getText()+"/"+e.getX()+"/"+e.getY(); }
    }
    SwingTreeSupport() { super(new Object[]{"first","second","third"}); }
    public static void main(String[] args) {
        SwingTreeSupport tree = new SwingTreeSupport();
        tree.setSize(250,130);
        tree.setRowHeight(16);
        tree.setVisibleRowCount(4);
        tree.setPreferredSize(new Dimension(175,90));
        tree.addPropertyChangeListener(LARGE_MODEL_PROPERTY, e -> System.out.println(e.getPropertyName()+"/"+e.getNewValue()));
        tree.setLargeModel(true);
        System.out.println(tree.isLargeModel()+"/"+tree.paramString().contains(",largeModel=true,"));
        tree.treeDidChange();
        Dimension preferred = tree.getPreferredScrollableViewportSize();
        System.out.println(preferred.width+"/"+preferred.height);
        Rectangle r = new Rectangle(0,5,120,38);
        for (int axis : new int[]{0,1}) {
            System.out.println(tree.getScrollableUnitIncrement(r,axis,1)+"/"+tree.getScrollableUnitIncrement(r,axis,-1)+"/"+tree.getScrollableBlockIncrement(r,axis,1));
        }
        tree.setCellRenderer(new Label());
        tree.setToolTipText("fallback");
        System.out.println(tree.getToolTipText(null));
        Rectangle row = tree.getRowBounds(1);
        System.out.println(tree.getToolTipText(new MouseEvent(tree, MouseEvent.MOUSE_MOVED, 0, 0, row.x+1,row.y+2,0,false)));
        tree.addTreeSelectionListener(e -> System.out.println(e.getSource()==tree));
        tree.setSelectionRow(1);
        tree.setSelectionModel(null);
        tree.setSelectionRow(2);
        System.out.println(tree.isSelectionEmpty()+"/"+(tree.getSelectionModel()==EmptySelectionModel.sharedInstance()));
        tree.setSelectionModel(new DefaultTreeSelectionModel());
        tree.setSelectionRow(0);
        System.out.println(tree.getSelectionCount());
    }
}
