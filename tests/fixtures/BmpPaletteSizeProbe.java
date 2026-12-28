import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import javax.imageio.ImageIO;

public class BmpPaletteSizeProbe {
    private static void check(int count) throws Exception {
        // Four pixels, four bits per index, one padded scanline.
        int offset = 54 + count * 4;
        ByteBuffer bmp = ByteBuffer.allocate(offset + 4).order(ByteOrder.LITTLE_ENDIAN);
        bmp.putShort((short) 0x4d42).putInt(bmp.capacity()).putInt(0).putInt(offset);
        bmp.putInt(40).putInt(4).putInt(1).putShort((short) 1).putShort((short) 4);
        bmp.putInt(0).putInt(4).putInt(0).putInt(0).putInt(count).putInt(0);
        for (int i = 0; i < count; i++) bmp.putInt(i * 0x110000);
        bmp.put((byte) 0x01).put((byte) 0x23);
        BufferedImage image = ImageIO.read(new ByteArrayInputStream(bmp.array()));
        ByteArrayOutputStream stream = new ByteArrayOutputStream();
        if (!ImageIO.write(image, "bmp", stream)) throw new AssertionError();
        byte[] output = stream.toByteArray();
        ByteBuffer header = ByteBuffer.wrap(output).order(ByteOrder.LITTLE_ENDIAN);
        int used = header.getInt(46);
        if ((used == 0 ? 1 << header.getShort(28) : used) != count
                || header.getInt(10) != offset) throw new AssertionError("palette size " + used);
        BufferedImage decoded = ImageIO.read(new ByteArrayInputStream(output));
        for (int x = 0; x < 4; x++) {
            if (image.getRGB(x, 0) != decoded.getRGB(x, 0)) throw new AssertionError(x);
        }
    }

    public static void main(String[] args) throws Exception {
        check(4);
        check(16);
    }
}
