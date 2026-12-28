import java.awt.color.ColorSpace;
import java.awt.image.*;
import java.io.ByteArrayInputStream;
import javax.imageio.ImageIO;

// Use raw samples so that a conversion through sRGB loses information.
public class ImagePngComponentsProbe {
    static boolean normalizeReference;

    // JDK-6508158: use the color model's sRGB conversion as the reference
    // for whole images. Explicit band selection still tests raw samples.
    static BufferedImage wholeImage(BufferedImage view) {
        if (!normalizeReference || view.getColorModel().getColorSpace()
                != ColorSpace.getInstance(ColorSpace.CS_LINEAR_RGB)) return view;
        int width = view.getWidth(), height = view.getHeight();
        BufferedImage rgb = new BufferedImage(width, height, view.getColorModel().hasAlpha()
                ? BufferedImage.TYPE_INT_ARGB : BufferedImage.TYPE_INT_RGB);
        rgb.setRGB(0, 0, width, height, view.getRGB(0, 0, width, height, null, 0, width), 0, width);
        return rgb;
    }

    static void check(String name, BufferedImage source) throws Exception {
        WritableRaster raster = source.getRaster();
        int count = raster.getNumBands();
        for (int b = 0; b < count; b++)
            for (int y = 0; y < 5; y++)
                for (int x = 0; x < 8; x++)
                    raster.setSample(x, y, b, (x * 31 + b * 63 + y * 7) & 255);
        if (source.isAlphaPremultiplied()) {
            int[] opacity = {0, 1, 3, 14, 42, 128, 254, 255};
            for (int y = 0; y < 5; y++)
                for (int x = 0; x < 8; x++) {
                    int a = opacity[x];
                    raster.setSample(x, y, 3, a);
                    for (int b = 0; b < 3; b++)
                        raster.setSample(x, y, b, (x * 31 + b * 63 + y * 7) % (a + 1));
                }
        }
        BufferedImage view = source.getSubimage(0, 1, 8, 3);
        System.out.print(name + "/" + count + " direct ");
        javax.imageio.ImageTypeSpecifier spec = javax.imageio.ImageTypeSpecifier.createFromRenderedImage(view);
        boolean available = ImageIO.getImageWriters(spec, "png").hasNext();
        System.out.print(available + " ");
        if (name.equals("cmyk")) {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            System.out.println(ImageIO.write(view, "png", out) + "/" + out.size());
        } else {
            ImagePngAssociatedProbe.write(wholeImage(view), null, -1);
        }
        for (int mode : new int[]{0, 1}) {
            for (int[] bands : new int[][]{null, {2, 1, 0}, {1}, {count - 1, 0}}) {
                System.out.print(name + "/" + count + " ");
                ImagePngAssociatedProbe.write(bands == null ? wholeImage(view) : view, bands, mode);
            }
        }
    }

    public static void main(String[] args) throws Exception {
        ImageIO.setUseCache(false);
        ImagePngAssociatedProbe.checkFiles = args.length > 0 && args[0].equals("check");
        normalizeReference = args.length > 0 && args[0].equals("srgb-reference");
        for (int space : new int[]{ColorSpace.CS_sRGB, ColorSpace.CS_LINEAR_RGB, ColorSpace.CS_CIEXYZ}) {
            ColorConvertOp op = new ColorConvertOp(ColorSpace.getInstance(space), null);
            for (int type : new int[]{BufferedImage.TYPE_INT_RGB, BufferedImage.TYPE_INT_ARGB}) {
                BufferedImage input = new BufferedImage(8, 5, type);
                check("space" + space, op.createCompatibleDestImage(input, null));
            }
            for (int mode = 0; mode < 3; mode++) {
                boolean alpha = mode != 0;
                boolean pre = mode == 2;
                ColorModel model = new ComponentColorModel(ColorSpace.getInstance(space), alpha, pre,
                        alpha ? java.awt.Transparency.TRANSLUCENT : java.awt.Transparency.OPAQUE,
                        DataBuffer.TYPE_BYTE);
                for (int layout = 0; layout < 3; layout++) {
                    WritableRaster raster;
                    if (layout == 0) raster = model.createCompatibleWritableRaster(8, 5);
                    else if (layout == 1) raster = Raster.createInterleavedRaster(
                            DataBuffer.TYPE_BYTE, 8, 5, 43, 5,
                            alpha ? new int[]{1, 3, 2, 0} : new int[]{1, 3, 2}, null);
                    else raster = Raster.createBandedRaster(DataBuffer.TYPE_BYTE, 8, 5, alpha ? 4 : 3, null);
                    check("custom" + space + "-" + layout + "-" + pre, new BufferedImage(model, raster, pre, null));
                }
            }
        }
        java.awt.Graphics2D graphics = new BufferedImage(1, 1, BufferedImage.TYPE_INT_RGB).createGraphics();
        try {
            check("bitmask", graphics.getDeviceConfiguration().createCompatibleImage(
                    8, 5, java.awt.Transparency.BITMASK));
        } finally {
            graphics.dispose();
        }
        check("cmyk", ImageIO.read(new ByteArrayInputStream(ImageJpegCmykProbe.fixture(0))));
    }
}
