import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingMenuColumns extends BasicMenuItemUI {
    private int x;
    protected void paintText(Graphics g, JMenuItem item, Rectangle bounds, String text) {
        x = bounds.x;
    }
    void run() {
        JPopupMenu popup = new JPopupMenu();
        JMenuItem shortLabel = new JMenuItem("A");
        JMenuItem longLabel = new JMenuItem("Longer menu label");
        popup.add(shortLabel);
        popup.add(longLabel);
        shortLabel.setUI(this);
        longLabel.setUI(new BasicMenuItemUI());
        Font font = new Font("Dialog", Font.PLAIN, 12);
        shortLabel.setFont(font);
        longLabel.setFont(font);
        shortLabel.setBorder(null);
        longLabel.setBorder(null);
        longLabel.setIcon(new Icon() {
            public int getIconWidth() { return 21; }
            public int getIconHeight() { return 8; }
            public void paintIcon(Component c, Graphics g, int x, int y) {}
        });
        int initial = getPreferredSize(shortLabel).width;
        int wide = longLabel.getUI().getPreferredSize(longLabel).width;
        int updated = getPreferredSize(shortLabel).width;
        System.out.println((wide > initial) + "/" + (wide == updated) + "/" + (wide % 2));
        shortLabel.setSize(360, 32);
        Graphics g = new BufferedImage(360, 32, BufferedImage.TYPE_INT_RGB).getGraphics();
        shortLabel.setComponentOrientation(ComponentOrientation.LEFT_TO_RIGHT);
        paint(g, shortLabel);
        int left = x;
        shortLabel.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        paint(g, shortLabel);
        System.out.println((left >= 21) + "/" + (left < 180) + "/" + (x > 180) + "/" + (x < 360));
        g.dispose();
    }
    public static void main(String[] args) { new SwingMenuColumns().run(); }
}
