import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.image.BufferedImage;

// JDK-8155814, JDK-4790286, JDK-6666106
public class ImageRangeProbe {
    static BufferedImage text(int shift) {
        BufferedImage image = new BufferedImage(128, 64, BufferedImage.TYPE_INT_RGB);
        Graphics2D g = image.createGraphics();
        g.translate(0, 80 - shift);
        g.drawString("A String", 10, shift - 40);
        g.dispose();
        return image;
    }

    public static void main(String[] args) {
        BufferedImage src = new BufferedImage(8, 8, BufferedImage.TYPE_INT_RGB);
        Graphics2D g = src.createGraphics();
        g.setColor(Color.WHITE);
        g.fillRect(0, 0, 8, 8);
        g.dispose();
        for (int mode = 0; mode < 3; mode++) {
            BufferedImage dst = new BufferedImage(8, 8,
                    mode == 0 ? BufferedImage.TYPE_BYTE_INDEXED : BufferedImage.TYPE_INT_RGB);
            g = dst.createGraphics();
            if (mode == 0) g.drawImage(src, 0, 0, null);
            else {
                int lo = Integer.MIN_VALUE, hi = Integer.MAX_VALUE;
                g.drawImage(src, mode == 1 ? lo : hi, hi, mode == 1 ? hi : lo, lo, 0, 0, 8, 8, null);
            }
            g.dispose();
            for (int x = 0; x < 8; x++) for (int y = 0; y < 8; y++)
                if (dst.getRGB(x, y) != -1) throw new AssertionError("white " + mode);
        }
        BufferedImage normal = text(0), moved = text(151000000);
        int ink = 0;
        for (int y = 0; y < 64; y++) for (int x = 0; x < 128; x++) {
            if (normal.getRGB(x, y) != moved.getRGB(x, y)) throw new AssertionError("translated text");
            if (normal.getRGB(x, y) != 0xff000000) ink++;
        }
        if (ink == 0) throw new AssertionError("missing text");
    }
}
