import java.awt.*;
import javax.swing.*;

public class SwingTabLayout {
    static void rect(Rectangle r) {
        System.out.println(r.x + "," + r.y + "/" + r.width + "x" + r.height);
    }
    public static void main(String[] args) {
        JTabbedPane pane = new JTabbedPane();
        pane.setFont(new Font("Dialog", Font.PLAIN, 12));
        for (int i=0; i<3; i++) {
            JPanel panel = new JPanel();
            panel.setPreferredSize(new Dimension(60, 40));
            pane.addTab("Tab", panel);
            JLabel header = new JLabel("x");
            header.setPreferredSize(new Dimension(19, 15));
            pane.setTabComponentAt(i,header);
        }
        for (int placement : new int[]{1,2,3,4}) {
            pane.setTabPlacement(placement);
            pane.setSize(106, 80);
            pane.doLayout();
            System.out.println(pane.getTabRunCount());
            for (int i=0; i<3; i++) {
                Rectangle r = pane.getBoundsAt(i);
                rect(r);
                System.out.println(pane.indexAtLocation(r.x+3, r.y+2));
            }
            rect(pane.getComponentAt(0).getBounds());
        }
    }
}
