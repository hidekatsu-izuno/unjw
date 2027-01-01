import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.nimbus.*;

public class SwingNimbusPainter extends AbstractRegionPainter {
    final PaintContext context = new PaintContext(new Insets(2, 4, 3, 1), new Dimension(15, 10), false);
    protected PaintContext getPaintContext() { return context; }
    protected Object[] getExtendedCacheKeys(JComponent component) { return new Object[]{component.getName()}; }
    protected void doPaint(Graphics2D g, JComponent component, int width, int height, Object[] keys) {
        System.out.println(width + "/" + height + "/" + keys[0]);
        for (float x : new float[] {0, .5f, 1, 1.5f, 2, 2.5f, 3}) {
            System.out.println(decodeX(x) + "/" + decodeY(x) + "/" +
                    decodeAnchorX(x, .5f) + "/" + decodeAnchorY(x, -.5f));
        }
        try {
            decodeX(-.1f);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
        Color bg = getComponentColor(component, "background", Color.RED, 0, 0, 0);
        System.out.println(bg == component.getBackground());
        g.setColor(decodeColor(bg, Color.WHITE, .5f));
        g.fillRect(0,0,width,height);
        float[] stops = {0,1};
        Color[] colors = {Color.RED, Color.BLUE};
        System.out.println(decodeGradient(1,1,1,1,stops,colors).getEndPoint().getY() > 1);
        System.out.println(decodeRadialGradient(1,1,0,stops,colors).getRadius() > 0);
    }
    public static void main(String[] args) {
        JPanel panel = new JPanel();
        panel.setName("panel");
        panel.setBackground(Color.BLUE);
        BufferedImage image = new BufferedImage(25, 20, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setColor(Color.RED);
        Painter<JComponent> painter = new SwingNimbusPainter();
        painter.paint(g, panel, 0, 20);
        painter.paint(g, panel, 25, 20);
        System.out.println((g.getColor() == Color.RED) + "/" + image.getRGB(5,5));
        g.dispose();
    }
}
