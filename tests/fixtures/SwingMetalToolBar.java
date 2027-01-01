import java.awt.*;
import java.awt.event.*;
import java.awt.image.BufferedImage;
import java.util.Arrays;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.metal.*;

public class SwingMetalToolBar extends MetalToolBarUI {
    Point offset;
    protected void setDragOffset(Point p) { offset = p; }
    void run() {
        JToolBar bar = new JToolBar();
        bar.setUI(this);
        System.out.println((contListener == null) + "/" + (rolloverListener == null) + "/" +
                (dockingListener instanceof MetalDockingListener) + "/" + isRolloverBorders());
        try { update(null,bar); } catch (NullPointerException ex) { System.out.println(ex.getMessage()); }
        bar.setSize(100,20);
        bar.setPreferredSize(new Dimension(100,20));
        dockingListener.mousePressed(new MouseEvent(bar, MouseEvent.MOUSE_PRESSED, 1L, 0, 40,5,1,false));
        System.out.println(offset == null);
        dockingListener.mousePressed(new MouseEvent(bar, MouseEvent.MOUSE_PRESSED, 2L, 0, 5,5,1,false));
        System.out.println(offset.x + "/" + offset.y);
        JRootPane root = new JRootPane();
        JPanel panel = new JPanel(null);
        root.setContentPane(panel);
        JMenuBar menu = new JMenuBar();
        menu.setUI(new MetalMenuBarUI());
        panel.add(menu);
        panel.add(bar);
        menu.setOpaque(true);
        bar.setOpaque(true);
        menu.setBackground(new ColorUIResource(Color.WHITE));
        bar.setBackground(new ColorUIResource(Color.WHITE));
        menu.setBounds(0,0,100,20);
        bar.setBounds(0,20,100,20);
        Object old = UIManager.put("MenuBar.gradient",Arrays.asList(.25f,.5f,Color.RED,Color.CYAN,Color.BLUE));
        try {
            BufferedImage image = new BufferedImage(100,20,BufferedImage.TYPE_INT_RGB);
            Graphics g = image.getGraphics();
            update(g,bar);
            System.out.println(image.getRGB(10,2) == Color.CYAN.getRGB());
            menu.getUI().update(g,menu);
            System.out.println(image.getRGB(10,17) == Color.CYAN.getRGB());
            menu.setUI(null);
            update(g,bar);
            System.out.println(image.getRGB(10,2) != Color.CYAN.getRGB());
            g.dispose();
        } finally {
            UIManager.put("MenuBar.gradient",old);
        }
    }
    public static void main(String[] args) { new SwingMetalToolBar().run(); }
}
