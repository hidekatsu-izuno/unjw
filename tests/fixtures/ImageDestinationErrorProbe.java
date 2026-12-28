import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import javax.imageio.*;
import javax.imageio.stream.ImageInputStream;

// JDK-8154352. Incompatible images fail at read time, before pixel transfer.
public class ImageDestinationErrorProbe {
    static void check(int source, int target) throws Exception {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        ImageIO.write(new BufferedImage(2, 2, source), "png", out);
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(out.toByteArray()))) {
            reader.setInput(in);
            ImageReadParam param = reader.getDefaultReadParam();
            BufferedImage wrong = new BufferedImage(2, 2, target);
            wrong.setRGB(0, 0, -1);
            param.setDestination(wrong);
            try {
                reader.read(0, param);
                throw new AssertionError("incompatible destination " + target);
            } catch (IIOException expected) {
                if (wrong.getRGB(0, 0) != -1) throw new AssertionError("partial write");
            }
            BufferedImage valid = new BufferedImage(2, 2, source);
            param.setDestination(valid);
            if (reader.read(0, param) != valid) throw new AssertionError("destination replaced");
        } finally {
            reader.dispose();
        }
    }

    public static void main(String[] args) throws Exception {
        check(BufferedImage.TYPE_INT_RGB, BufferedImage.TYPE_BYTE_GRAY);
        check(BufferedImage.TYPE_INT_ARGB, BufferedImage.TYPE_INT_RGB);
        check(BufferedImage.TYPE_BYTE_GRAY, BufferedImage.TYPE_INT_RGB);
    }
}
