import java.awt.color.ColorSpace;
import java.awt.image.BufferedImage;
import java.awt.image.ColorConvertOp;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import javax.imageio.ImageIO;

public class ImageColorWriteProbe {
    // JDK-6508138, JDK-6508143 and JDK-6508158
    public static void main(String[] args) throws Exception {
        for (int space : new int[]{ColorSpace.CS_PYCC, ColorSpace.CS_LINEAR_RGB}) {
            for (boolean alpha : new boolean[]{false, true}) {
                BufferedImage src = new BufferedImage(16, 16,
                        alpha ? BufferedImage.TYPE_INT_ARGB : BufferedImage.TYPE_INT_RGB);
                for (int y = 0; y < 16; y++)
                    for (int x = 0; x < 16; x++)
                        src.setRGB(x, y, alpha ? 0x80d02672 : 0xffd02672);
                BufferedImage image = new ColorConvertOp(ColorSpace.getInstance(space), null).filter(src, null);
                check(image, "png");
                if (!alpha) check(image, "bmp");
            }
        }
    }

    private static void check(BufferedImage image, String format) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        if (!ImageIO.write(image, format, bytes)) throw new AssertionError(format);
        BufferedImage decoded = ImageIO.read(new ByteArrayInputStream(bytes.toByteArray()));
        int expected = image.getRGB(5, 5);
        int actual = decoded.getRGB(5, 5);
        if (actual != expected)
            throw new AssertionError(format + " " + Integer.toHexString(actual)
                    + " expected " + Integer.toHexString(expected));
    }
}
