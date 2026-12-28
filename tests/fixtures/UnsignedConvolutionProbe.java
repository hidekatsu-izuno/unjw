import java.awt.image.BufferedImage;
import java.awt.image.ConvolveOp;
import java.awt.image.Kernel;
import java.awt.image.Raster;

public class UnsignedConvolutionProbe {
    // JDK-4943139
    public static void main(String[] args) {
        BufferedImage gray = new BufferedImage(5, 5, BufferedImage.TYPE_USHORT_GRAY);
        for (int level : new int[]{32767, 32768, 40001, 50000, 65534, 65535}) {
            for (int y = 0; y < 5; y++)
                for (int x = 2; x < 5; x++)
                    gray.getRaster().setSample(x, y, 0, level);
            ConvolveOp blur = new ConvolveOp(new Kernel(3, 1, new float[]{0.25f, 0.5f, 0.25f}));
            check(blur, gray, level / 4, 3 * level / 4, level);
            for (float factor : new float[]{0.5f, -1f, 2f}) {
                ConvolveOp scale = new ConvolveOp(new Kernel(3, 3,
                        new float[]{0, 0, 0, 0, factor, 0, 0, 0, 0}));
                int expected = Math.min(65535, Math.max(0, (int)(level * factor)));
                check(scale, gray, 0, expected, expected);
            }
        }
    }

    private static void check(ConvolveOp op, BufferedImage src, int... expected) {
        for (Raster r : new Raster[]{op.filter(src, null).getRaster(), op.filter(src.getRaster(), null)}) {
            for (int i = 0; i < expected.length; i++) {
                int actual = r.getSample(i + 1, 2, 0);
                if (actual != expected[i])
                    throw new AssertionError(i + " expected " + expected[i] + " got " + actual);
            }
        }
    }
}
