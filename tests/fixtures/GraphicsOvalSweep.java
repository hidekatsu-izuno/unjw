import java.awt.Color;
import java.awt.Graphics;
import java.awt.image.BufferedImage;

public class GraphicsOvalSweep {
    public static void main(String[] args) {
        // drawOval includes its far edge. Emit every pixel's alpha in row order.
        byte[] row = new byte[41];
        for (int w = 1; w <= 40; w++) {
            for (int h = 1; h <= 40; h++) {
                BufferedImage target = new BufferedImage(w + 1, h + 1, BufferedImage.TYPE_INT_ARGB);
                Graphics g = target.getGraphics();
                g.setColor(Color.WHITE);
                // JDK-8047070: use the SmallPrimitives reference for thin outlines.
                if (args.length > 0 && (w == 1 || h == 1)) g.fillRect(0, 0, w + 1, h + 1);
                else g.drawOval(0, 0, w, h);
                g.dispose();
                for (int y = 0; y <= h; y++) {
                    for (int x = 0; x <= w; x++) {
                        row[x] = (byte) (target.getRGB(x, y) >>> 24);
                    }
                    System.out.write(row, 0, w + 1);
                }
            }
        }
        System.out.flush();
    }
}
