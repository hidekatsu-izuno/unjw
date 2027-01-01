import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.tree.*;

public class SwingTreeEditorTimer extends DefaultTreeCellEditor {
    SwingTreeEditorTimer(JTree tree, DefaultTreeCellRenderer r) { super(tree, r); }
    void runChecks() {
        startEditingTimer();
        System.out.println(timer.getDelay()+"/"+timer.isRepeats()+"/"+timer.isRunning());
        tree.setSelectionRow(0);
        System.out.println(timer.isRunning()+"/"+(lastPath!=null));
        startEditingTimer();
        setTree(null);
        System.out.println(timer.isRunning());
    }
    public static void main(String[] args) {
        JTree t = new JTree();
        DefaultTreeCellRenderer r = new DefaultTreeCellRenderer();
        r.setClosedIcon(null);
        r.setOpenIcon(null);
        r.setLeafIcon(null);
        SwingTreeEditorTimer e = new SwingTreeEditorTimer(t,r);
        e.runChecks();
        e.setBorderSelectionColor(Color.red);
        Component c = e.getTreeCellEditorComponent(t, "a", true, false, true, 0);
        c.setSize(40,20);
        BufferedImage image = new BufferedImage(40,20,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        c.paint(g);
        g.dispose();
        System.out.println(image.getRGB(39,19)==Color.red.getRGB());
    }
}
