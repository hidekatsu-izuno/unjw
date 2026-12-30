import java.awt.Rectangle;
import java.awt.Transparency;
import java.awt.color.ColorSpace;
import java.awt.image.*;
import java.io.File;
import javax.imageio.*;
import javax.imageio.stream.ImageOutputStream;

// Compare actual raster samples, including a translated child and nontrivial strides.
public class ImageComponentTransferProbe {
    static int value(int mode, int band, int x, int y) {
        int base = mode == 1 ? 34821 : 32;
        int offset = mode == 1 ? 4099 : 3;
        return base + 45 * band + x * offset + y;
    }

    static BufferedImage source(int mode, int layout) {
        boolean gray = mode < 2, alpha = mode >= 3, pre = mode == 4;
        int type = mode == 1 ? DataBuffer.TYPE_USHORT : DataBuffer.TYPE_BYTE;
        int n = gray ? 1 : alpha ? 4 : 3;
        ColorModel cm = new ComponentColorModel(ColorSpace.getInstance(
                gray ? ColorSpace.CS_GRAY : ColorSpace.CS_sRGB), alpha, pre,
                alpha ? Transparency.TRANSLUCENT : Transparency.OPAQUE, type);
        int[] offsets = gray ? new int[]{1} : alpha ? new int[]{2,0,4,1} : new int[]{2,0,4};
        WritableRaster raster;
        if (layout == 0) raster = Raster.createInterleavedRaster(type, 10, 7, 63, 6, offsets, null);
        else if (layout == 1) raster = Raster.createBandedRaster(type, 10, 7, n, null);
        else raster = cm.createCompatibleWritableRaster(10, 7);
        BufferedImage image = new BufferedImage(cm, raster, pre, null).getSubimage(2, 1, 7, 5);
        for (int y = 0; y < 5; y++)
            for (int x = 0; x < 7; x++)
                for (int b = 0; b < n; b++)
                    image.getRaster().setSample(x, y, b, value(mode, b, x, y));
        return image;
    }

    static void write(File file, String format, BufferedImage image, int variant) throws Exception {
        if (variant == 0) {
            if (!ImageIO.write(image, format, file)) throw new AssertionError("no writer " + file);
            return;
        }
        ImageWriter writer = ImageIO.getImageWritersByFormatName(format).next();
        try (ImageOutputStream out = ImageIO.createImageOutputStream(file)) {
            writer.setOutput(out);
            ImageWriteParam p = writer.getDefaultWriteParam();
            p.setSourceRegion(new Rectangle(1, 1, 6, 4));
            p.setSourceSubsampling(2, 2, 1, 1);
            if (variant == 2) {
                int n = image.getRaster().getNumBands();
                p.setSourceBands(format.equals("jpeg") ? new int[]{1}
                        : n == 4 ? new int[]{2,1,0,3} : new int[]{2,1,0});
            }
            writer.write(null, new IIOImage(image, null, null), p);
        } finally {
            writer.dispose();
        }
    }

    static void check(File file, String format, int mode, int variant) throws Exception {
        BufferedImage decoded = ImageIO.read(file);
        int w = variant == 0 ? 7 : 3, h = variant == 0 ? 5 : 2;
        boolean jpeg = format.equals("jpeg");
        int n = mode < 2 || (jpeg && variant == 2) ? 1 : mode == 2 ? 3 : 4;
        if (decoded == null || decoded.getWidth() != w || decoded.getHeight() != h
                || decoded.getRaster().getNumBands() != n
                || decoded.isAlphaPremultiplied() != (mode == 4))
            throw new AssertionError("layout " + file + " " + decoded);
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w; x++)
                for (int b = 0; b < n; b++) {
                    int src = variant != 2 || b == 3 ? b : jpeg ? 1 : 2 - b;
                    int expected = value(mode, src, variant == 0 ? x : 2 + 2*x, variant == 0 ? y : 2 + 2*y);
                    int actual = decoded.getRaster().getSample(x, y, b);
                    if (Math.abs(actual - expected) > (jpeg ? 8 : 0))
                        throw new AssertionError(file + " (" + x + "," + y + ") " + b + ": " + expected + " != " + actual);
                }
    }

    public static void main(String[] args) throws Exception {
        ImageIO.setUseCache(false);
        boolean reference = args[0].equals("reference");
        boolean read = args[0].equals("read");
        int count = 0;
        for (String format : new String[]{"tiff", "bmp", "jpeg", "png", "gif"}) {
            // OpenJDK writers can reject these BMP layouts or lose GIF samples.
            // Validate those guest files using only OpenJDK's readers.
            if (reference && (format.equals("bmp") || format.equals("gif"))) continue;
            if (format.equals("tiff") && System.getProperty("java.specification.version").equals("1.8")) continue;
            for (int mode = 0; mode < 5; mode++) {
                if (mode == 1 && !(format.equals("tiff") || format.equals("png"))) continue;
                if (mode >= 3 && !format.equals("tiff")) continue;
                if (mode != 0 && format.equals("gif")) continue;
                for (int layout = 0; layout < 3; layout++) {
                    BufferedImage input = read ? null : source(mode, layout);
                    int variants = mode >= 2 && !format.equals("bmp") ? 3 : 2;
                    for (int variant = 0; variant < variants; variant++) {
                        File file = new File("component-" + mode + "-" + layout + "-" + variant + "." + format);
                        if (!read) write(file, format, input, variant);
                        if (reference || read) check(file, format, mode, variant);
                        count++;
                    }
                }
            }
        }
        System.out.println("PASS " + count + " component transfers");
    }
}
