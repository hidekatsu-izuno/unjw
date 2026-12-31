import java.awt.Graphics;
import java.awt.Image;
import java.awt.image.BufferedImage;
import javax.swing.GrayFilter;
import javax.swing.ImageIcon;

public class SwingGray {
    static class Filter extends GrayFilter {
        Filter(boolean brighter, int percent) { super(brighter, percent); }
        boolean palette() { return canFilterIndexColorModel; }
    }
    public static void main(String[] args) {
        int[] samples = {0, 0xff000000, 0xffffffff, 0x40123456, 0xffff0000, 0xff00ff00, 0xff0000ff};
        for (int amount : new int[] {-10, 0, 50, 110, Integer.MIN_VALUE}) {
            for (boolean bright : new boolean[] {false, true}) {
                Filter filter = new Filter(bright, amount);
                System.out.println(filter.palette());
                for (int rgb : samples) {
                    System.out.println(Integer.toHexString(filter.filterRGB(1, 2, rgb)));
                }
            }
        }
        BufferedImage input = new BufferedImage(3, 1, BufferedImage.TYPE_INT_ARGB);
        input.setRGB(0, 0, 3, 1, samples, 4, 3);
        Image image = GrayFilter.createDisabledImage(input);
        ImageIcon loaded = new ImageIcon(image);
        System.out.println(loaded.getIconWidth() + "x" + loaded.getIconHeight());
        BufferedImage result = new BufferedImage(3, 1, BufferedImage.TYPE_INT_ARGB);
        Graphics g = result.getGraphics();
        g.drawImage(image, 0, 0, null);
        g.dispose();
        for (int x = 0; x < 3; x++) System.out.println(Integer.toHexString(result.getRGB(x, 0)));
    }
}
