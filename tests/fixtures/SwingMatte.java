import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;

public class SwingMatte {
    static class Tile implements Icon {
        int draws;
        public int getIconWidth() { return 3; }
        public int getIconHeight() { return 4; }
        public void paintIcon(Component c, Graphics g, int x, int y) {
            draws++;
            g.setColor(Color.BLUE);
            g.fillRect(x, y, 3, 4);
        }
    }
    public static void main(String[] args) {
        BufferedImage image = new BufferedImage(36, 36, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.GREEN);
        MatteBorder color = BorderFactory.createMatteBorder(1, 2, 3, 4, Color.RED);
        color.paintBorder(null, g, 1, 1, 31, 30);
        System.out.println(color.isBorderOpaque() + "/" + (color.getMatteColor() == Color.RED) + "/" + color.getBorderInsets().bottom);
        System.out.println(g.getColor().getRGB() + "/" + image.getRGB(6, 1) + "/" + image.getRGB(5, 7));
        Tile tile = new Tile();
        MatteBorder edge = new BorderUIResource.MatteBorderUIResource(tile);
        Insets dims = edge.getBorderInsets();
        System.out.println((edge.getTileIcon() == tile) + "/" + edge.isBorderOpaque() + "/" + dims.top + "/" + dims.left);
        edge.paintBorder(null, g, 3, 2, 20, 17);
        System.out.println(tile.draws + "/" + image.getRGB(3, 2) + "/" + image.getRGB(11, 10));
        System.out.println(new MatteBorder(new Insets(1, 2, 3, 4), tile).getBorderInsets(null).right);
        g.dispose();
    }
}
