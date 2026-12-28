import java.awt.Graphics2D;
import java.awt.image.BufferedImage;

public final class GraphicsImageProbe {
    static void sample(BufferedImage image) {
        int hash = 1;
        for (int y = 0; y < image.getHeight(); y++) {
            for (int x = 0; x < image.getWidth(); x++) {
                hash = 31 * hash + image.getRGB(x, y);
            }
        }
        System.out.println(hash);
    }
    public static void main(String[] args) {
        BufferedImage source = new BufferedImage(3, 2, BufferedImage.TYPE_INT_ARGB);
        source.setRGB(0, 0, 3, 2, new int[] {0xff0000ff, 0x80ff0000, 0,
            0xff00ff00, 0xff2377fa, 0xffffffff}, 0, 3);
        BufferedImage image = new BufferedImage(12, 10, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        System.out.println(g.drawImage(source, 1, 2, null));
        sample(image);
        g.translate(1, 1);
        g.setClip(1, 1, 7, 5);
        System.out.println(g.drawImage(source, 0, 0, 9, 6, null));
        sample(image);
        g.setClip(null);
        g.drawImage(source, 9, 8, -6, -4, null);
        sample(image);
        g.drawImage(image.getSubimage(2, 1, 7, 4), 2, 1, null);
        sample(image);
        System.out.println(g.drawImage(null, 0, 0, null));
        g.dispose();
        BufferedImage indexed = new BufferedImage(5, 4, BufferedImage.TYPE_BYTE_INDEXED);
        Graphics2D palette = indexed.createGraphics();
        // ImageRangeProbe checks exact white separately (JDK-8155814).
        source.setRGB(2, 1, 0xffeeeeee);
        palette.drawImage(source, 1, 1, null);
        palette.dispose();
        sample(indexed);
        for (int kind = 1; kind <= 7; kind++) {
            for (int dy = 0; dy <= 1; dy++) {
                BufferedImage shared = new BufferedImage(5, 3, kind);
                for (int x = 0; x < 5; x++) {
                    for (int y = 0; y < 3; y++) {
                        shared.setRGB(x, y, 0xff000000 | ((x + y * 5 + 1) * 0x10101));
                    }
                }
                Graphics2D view = shared.createGraphics();
                view.drawImage(shared.getSubimage(0, 0, 4, 2), 1, dy, null);
                view.dispose();
                sample(shared);
            }
        }
    }
}
