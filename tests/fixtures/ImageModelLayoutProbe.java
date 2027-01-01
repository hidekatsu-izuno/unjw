import java.awt.Point;
import java.awt.Transparency;
import java.awt.color.ColorSpace;
import java.awt.image.*;
import java.io.*;
import javax.imageio.ImageIO;

public class ImageModelLayoutProbe {
    static final ColorSpace RGB = ColorSpace.getInstance(ColorSpace.CS_sRGB);
    static final int[] MASKS = {0xff0000, 0xff00, 255};
    static class Direct extends DirectColorModel {
        Direct() { super(24, MASKS[0], MASKS[1], MASKS[2]); }
    }
    static class Component extends ComponentColorModel {
        Component() { super(RGB, false, false, Transparency.OPAQUE, DataBuffer.TYPE_BYTE); }
    }
    static class Packed extends SinglePixelPackedSampleModel {
        Packed() { super(DataBuffer.TYPE_INT, 5, 4, MASKS); }
    }
    static class Interleaved extends PixelInterleavedSampleModel {
        Interleaved() { super(DataBuffer.TYPE_BYTE, 5, 4, 3, 15, new int[]{2,1,0}); }
    }
    static class View extends WritableRaster {
        View(SampleModel m) { super(m, new Point()); }
    }

    static final ColorSpace GRAY = ColorSpace.getInstance(ColorSpace.CS_GRAY);
    static final byte[] LUT = {0, 85, (byte)170, (byte)255};
    static class Gray extends ComponentColorModel {
        Gray(int t) { super(GRAY, false, false, Transparency.OPAQUE, t); }
    }
    static class Indexed extends IndexColorModel {
        Indexed() { super(8, 4, LUT, LUT, LUT); }
    }
    static class Single extends PixelInterleavedSampleModel {
        Single(int t) { super(t, 5, 4, 1, 5, new int[]{0}); }
    }
    static void checkSingle(int mode, int flags) throws Exception {
        int t = mode == 1 ? DataBuffer.TYPE_USHORT : DataBuffer.TYPE_BYTE;
        ColorModel cm;
        if (mode == 2) {
            cm = (flags & 1) != 0 ? new Indexed() : new IndexColorModel(8,4,LUT,LUT,LUT);
        } else {
            cm = (flags & 1) != 0 ? new Gray(t) :
                new ComponentColorModel(GRAY, false, false, Transparency.OPAQUE, t);
        }
        SampleModel sm = (flags & 2) != 0 ? new Single(t) :
            new PixelInterleavedSampleModel(t, 5, 4, 1, 5, new int[]{0});
        checkImage("single" + mode, flags, cm, sm, mode == 2 ? 2 : mode == 1 ? 32768 : 128);
    }

    static void check(boolean packed, int flags) throws Exception {
        ColorModel cm;
        SampleModel sm;
        if (packed) {
            cm = (flags & 1) != 0 ? new Direct() : new DirectColorModel(24, MASKS[0], MASKS[1], MASKS[2]);
            sm = (flags & 2) != 0 ? new Packed() : new SinglePixelPackedSampleModel(DataBuffer.TYPE_INT, 5, 4, MASKS);
        } else {
            cm = (flags & 1) != 0 ? new Component() :
                new ComponentColorModel(RGB, false, false, Transparency.OPAQUE, DataBuffer.TYPE_BYTE);
            sm = (flags & 2) != 0 ? new Interleaved() :
                new PixelInterleavedSampleModel(DataBuffer.TYPE_BYTE,5,4,3,15,new int[]{2,1,0});
        }
        checkImage(packed ? "rgb" : "bgr", flags, cm, sm, -1);
    }

    static void checkImage(String kind, int flags, ColorModel cm, SampleModel sm, int sample) throws Exception {
        WritableRaster r = (flags & 4) != 0 ? new View(sm) : Raster.createWritableRaster(sm, new Point());
        BufferedImage img = new BufferedImage(cm, r, false, null);
        if (sample < 0) img.setRGB(2, 1, 0xff345678);
        else r.setSample(2, 1, 0, sample);
        BufferedImage child = img.getSubimage(1, 1, 3, 2);
        System.out.println(kind + " " + flags + " " + img.getType() + " " + child.getType()
            + " " + Integer.toHexString(img.getRGB(2, 1)) + " " + Integer.toHexString(child.getRGB(1,0)));
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        if (!ImageIO.write(child, "png", out)) throw new AssertionError("no PNG");
        BufferedImage round = ImageIO.read(new ByteArrayInputStream(out.toByteArray()));
        System.out.println("png " + Integer.toHexString(round.getRGB(1, 0)));
    }

    public static void main(String[] args) throws Exception {
        for (int mode = 0; mode < 3; mode++) {
            for (int i = 0; i < 8; i++) checkSingle(mode, i);
        }
        for (boolean packed : new boolean[]{true,false}) {
            for (int i = 0; i < 8; i++) {
                check(packed, i);
            }
        }
    }
}
