import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.TreePath;

public class SwingTreeUILegs extends BasicTreeUI {
    int h,v;
    @Override protected void paintHorizontalLine(Graphics g,JComponent t,int y,int a,int b) {
        h++;
        System.out.println("H "+y+"/"+a+"/"+b);
    }
    @Override protected void paintVerticalLine(Graphics g,JComponent t,int x,int a,int b) {
        v++;
        System.out.println("V "+x+"/"+a+"/"+b);
    }
    @Override protected int getHorizontalLegBuffer() { return 2; }
    @Override protected int getVerticalLegBuffer() { return 1; }
    public static void main(String[] args) {
        UIManager.put("Tree.paintLines",Boolean.TRUE);
        JTree tree = new JTree(new String[]{"a","b"});
        tree.setSize(200,100);
        tree.setRootVisible(true);
        tree.setShowsRootHandles(false);
        tree.setRowHeight(20);
        tree.setBorder(null);
        SwingTreeUILegs ui = new SwingTreeUILegs();
        tree.setUI(ui);
        ui.setLeftChildIndent(5);
        ui.setRightChildIndent(12);
        tree.expandRow(0);
        Graphics g = new BufferedImage(200,100,BufferedImage.TYPE_INT_RGB).getGraphics();
        TreePath path = tree.getPathForRow(1);
        Rectangle clip = new Rectangle(0,0,200,100);
        Insets inset = new Insets(0,0,0,0);
        Rectangle bounds = new Rectangle(20,20,30,20);
        ui.paintHorizontalPartOfLeg(g,clip,inset,bounds,path,1,false,false,true);
        ui.paintVerticalPartOfLeg(g,clip,inset,path.getParentPath());
        ui.paintHorizontalPartOfLeg(g,new Rectangle(0,0,200,10),inset,bounds,path,1,false,false,true);
        tree.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        ui.paintHorizontalPartOfLeg(g,clip,inset,bounds,path,1,false,false,true);
        System.out.println(ui.h+"/"+ui.v);
        g.dispose();
    }
}
