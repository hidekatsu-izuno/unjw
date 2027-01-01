import java.awt.Image;
import java.awt.image.*;
import java.util.Arrays;
import java.util.Hashtable;

public class AttachedRasterProbe {
    static void check(int type, boolean pre) {
        BufferedImage base = new BufferedImage(6, 4, type);
        base.setRGB(2, 1, 0x807ac910);
        WritableRaster view = base.getRaster().createWritableChild(1, 1, 4, 3, 0, 0, null);
        ColorModel model = base.getColorModel();
        BufferedImage image = new BufferedImage(model, view, pre, null);
        System.out.println(type + " " + pre + " " + image.getType() + " "
            + image.isAlphaPremultiplied() + " " + (view == image.getRaster()) + " "
            + (model == image.getColorModel()) + " " + image.getRGB(1, 0) + " "
            + (image.getPropertyNames() == null));
        image.setRGB(1, 0, 0x8866cc11);
        System.out.println(base.getRGB(2, 1) + " " + image.getRGB(1, 0));
        int[] pixels = {0xff112233, 0x70000fff, 0, 0xff332211};
        image.setRGB(1, 1, 2, 2, pixels, 0, 2);
        System.out.println(Arrays.toString(image.getRGB(0, 1, 4, 2, null, 0, 4)));
        BufferedImage sub = image.getSubimage(1, 1, 2, 2);
        sub.setRGB(1, 0, 0xff113399);
        System.out.println(sub.getType() + " " + base.getRGB(3, 2) + " " + image.getRGB(2, 1));
        base.setRGB(3, 2, 0xffeecc22);
        System.out.println(sub.getRGB(1, 0));
    }

    static void layout(WritableRaster r, boolean allowJdk8352407) {
        ColorModel model = new BufferedImage(1, 1, BufferedImage.TYPE_3BYTE_BGR).getColorModel();
        BufferedImage image = new BufferedImage(model, r, false, null);
        r.setPixel(0, 0, new int[]{17, 34, 51});
        image.setRGB(1, 0, 0xff112299);
        System.out.println(image.getType() + " " + image.getRGB(0, 0) + " "
            + Arrays.toString(r.getPixel(1, 0, (int[]) null)) + " "
            + Arrays.toString(image.getRGB(0, 0, 2, 1, null, 0, 2)));
        java.awt.Graphics2D graphics;
        try {
            graphics = image.createGraphics();
        } catch (RasterFormatException ex) {
            if (!allowJdk8352407) throw ex;
            // Some JDKs require unused trailing padding in their 1x1
            // graphics layout probe. Draw the reference into dense BGR.
            BufferedImage dense = new BufferedImage(2, 1, BufferedImage.TYPE_3BYTE_BGR);
            dense.setData(r);
            r = dense.getRaster();
            graphics = dense.createGraphics();
        }
        try {
            graphics.setColor(java.awt.Color.RED);
            graphics.fillRect(0, 0, 2, 1);
            graphics.setColor(new java.awt.Color(0, 0, 255, 128));
            graphics.fillRect(1, 0, 1, 1);
        } finally {
            graphics.dispose();
        }
        System.out.println(Arrays.toString(r.getPixels(0, 0, 2, 1, (int[]) null)));
    }

    static void properties() {
        Hashtable<Object,Object> props = new Hashtable<>();
        Object token = new Object();
        props.put("saved", token);
        props.put(9, "ignored");
        BufferedImage base = new BufferedImage(2, 2, BufferedImage.TYPE_INT_RGB);
        BufferedImage image = new BufferedImage(base.getColorModel(), base.getRaster(), false, props);
        props.clear();
        String[] names = image.getPropertyNames();
        System.out.println(Arrays.toString(names));
        names[0] = "changed";
        System.out.println(Arrays.toString(image.getPropertyNames()) + " "
            + (image.getProperty("saved") == token) + " "
            + (image.getProperty("saved", null) == token) + " "
            + (image.getProperty("other") == Image.UndefinedProperty) + " "
            + (image.getSubimage(0, 0, 1, 1).getProperty("saved") == token));
        try { image.getProperty(null); }
        catch (NullPointerException expected) { System.out.println("null key"); }
        try { new BufferedImage(base.getColorModel(),
            base.getRaster().createWritableTranslatedChild(0, 3), false, null); }
        catch (IllegalArgumentException expected) { System.out.println("origin"); }
        try { new BufferedImage(ColorModel.getRGBdefault(), base.getRaster(), false, null); }
        catch (IllegalArgumentException expected) { System.out.println("layout"); }
    }

    public static void main(String[] args) {
        properties();
        layout(Raster.createBandedRaster(DataBuffer.TYPE_BYTE, 2, 1, 3, null), false);
        layout(Raster.createInterleavedRaster(DataBuffer.TYPE_BYTE, 2, 1, 3, null), false);
        layout(Raster.createInterleavedRaster(DataBuffer.TYPE_BYTE, 2, 1, 6, 3, new int[]{2, 1, 0}, null), false);
        layout(Raster.createInterleavedRaster(DataBuffer.TYPE_BYTE, 2, 1, 8, 4, new int[]{2, 1, 0}, null),
            args.length == 1 && "reference".equals(args[0]));
        for (int i = 1; i <= 13; i++) {
            check(i, false);
            check(i, true);
        }
    }
}
