import java.awt.Component;
import java.awt.Graphics;
import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import javax.swing.Icon;
import javax.swing.JLabel;
import javax.swing.JTabbedPane;
import javax.swing.plaf.metal.MetalTabbedPaneUI;

public class SwingTabPaint extends MetalTabbedPaneUI {
    static class Marker implements Icon {
        int paints;
        public int getIconWidth() { return 5; }
        public int getIconHeight() { return 6; }
        public void paintIcon(Component c, Graphics g, int x, int y) {
            paints++;
            g.fillRect(x,y,5,6);
        }
    }
    protected void paintTab(Graphics g, int side, Rectangle[] r, int i, Rectangle icon, Rectangle text) {
        System.out.println("tab " + i);
        super.paintTab(g, side, r, i, icon, text);
    }
    protected void paintTopTabBorder(int i, Graphics g, int x, int y, int w, int h,
                                    int bottom, int right, boolean selected) {
        System.out.println("edge " + selected + "/" + (x+w-1 == right && y+h-1 == bottom));
        super.paintTopTabBorder(i,g,x,y,w,h,bottom,right,selected);
    }
    protected void paintContentBorder(Graphics g, int side, int selected) {
        System.out.println("body " + selected);
        super.paintContentBorder(g, side, selected);
    }
    public static void main(String[] args) {
        Marker icon = new Marker();
        SwingTabPaint ui = new SwingTabPaint();
        JTabbedPane tabs = new JTabbedPane();
        tabs.setUI(ui);
        tabs.addTab("One", icon, new JLabel());
        tabs.addTab("Two", new JLabel());
        tabs.addTab("Three", new JLabel());
        tabs.setSelectedIndex(1);
        tabs.setSize(310,120);
        tabs.doLayout();
        BufferedImage image = new BufferedImage(310,120,BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setClip(0,0,310,120);
        ui.paint(g,tabs);
        g.dispose();
        System.out.println(icon.paints + "/" + (image.getRGB(12,10) != 0));
    }
}
