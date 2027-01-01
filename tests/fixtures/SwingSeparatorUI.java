import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.DimensionUIResource;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;

public class SwingSeparatorUI extends BasicSeparatorUI {
    String events = "";
    protected void installDefaults(JSeparator c) { events += "d"; super.installDefaults(c); }
    protected void uninstallDefaults(JSeparator c) { events += "D"; super.uninstallDefaults(c); }
    protected void installListeners(JSeparator c) { events += "l"; }
    protected void uninstallListeners(JSeparator c) { events += "L"; }
    static void size(Dimension d) { System.out.println(d.width + "/" + d.height); }
    void run() {
        JSeparator s = new JSeparator();
        s.setUI(this);
        size(getPreferredSize(s));
        System.out.println((getMinimumSize(s) == null) + "/" + s.isOpaque());
        s.setOrientation(JSeparator.VERTICAL);
        size(getPreferredSize(s));
        s.setSize(12,12);
        s.setForeground(Color.RED);
        s.setBackground(Color.BLUE);
        BufferedImage image = new BufferedImage(12,12,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        paint(g,s);
        System.out.println((image.getRGB(0,4) == Color.RED.getRGB()) + "/" + (image.getRGB(1,4) == Color.BLUE.getRGB()));
        BasicPopupMenuSeparatorUI popup = new BasicPopupMenuSeparatorUI();
        size(popup.getPreferredSize(s));
        popup.paint(g,s);
        System.out.println((image.getRGB(4,0) == Color.RED.getRGB()) + "/" + (image.getRGB(4,1) == Color.BLUE.getRGB()));
        g.dispose();
        s.setUI(new MetalSeparatorUI());
        System.out.println(events);
        Object saved = UIManager.put("ToolBar.separatorSize",new DimensionUIResource(7,11));
        try {
            JToolBar.Separator bar = new JToolBar.Separator();
            size(bar.getPreferredSize());
            bar.setSeparatorSize(new Dimension(5,9));
            bar.setUI(new BasicToolBarSeparatorUI());
            size(bar.getUI().getPreferredSize(bar));
            System.out.println(bar.getSeparatorSize() != bar.getUI().getPreferredSize(bar));
        } finally {
            UIManager.put("ToolBar.separatorSize",saved);
        }
    }
    public static void main(String[] args) { new SwingSeparatorUI().run(); }
}
