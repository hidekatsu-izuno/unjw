import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.metal.MetalTreeUI;
import javax.swing.tree.*;
public class SwingMetalTreeLines extends MetalTreeUI {
    protected void decodeLineStyle(Object style) {
        System.out.println("style "+style);
        super.decodeLineStyle(style);
    }
    protected void paintHorizontalSeparators(Graphics g,JComponent c) {
        System.out.println("horizontal");
        super.paintHorizontalSeparators(g,c);
    }
    void draw() {
        BufferedImage img = new BufferedImage(200,100,BufferedImage.TYPE_INT_RGB);
        Graphics g = img.getGraphics();
        g.setClip(0,0,200,100);
        paint(g,tree);
        g.dispose();
    }
    public static void main(String[] args) {
        DefaultMutableTreeNode root = new DefaultMutableTreeNode("R");
        root.add(new DefaultMutableTreeNode("a"));
        root.add(new DefaultMutableTreeNode("b"));
        JTree t = new JTree(root);
        t.setSize(200,100);
        t.setRowHeight(20);
        t.setShowsRootHandles(true);
        t.putClientProperty("JTree.lineStyle","None");
        SwingMetalTreeLines ui = new SwingMetalTreeLines();
        t.setUI(ui);
        System.out.println(ui.getHorizontalLegBuffer());
        System.out.println(ui.isLocationInExpandControl(1,1,15,0));
        ui.draw();
        t.putClientProperty("JTree.lineStyle","Horizontal");
        ui.draw();
        t.putClientProperty("JTree.lineStyle","unrecognized");
        ui.draw();
        t.putClientProperty("JTree.lineStyle",null);
        ui.draw();
        t.setUI(null);
        t.putClientProperty("JTree.lineStyle","None");
    }
}
