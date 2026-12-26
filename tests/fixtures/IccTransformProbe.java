import java.awt.Transparency;
import java.awt.color.*;
import java.awt.image.*;

public class IccTransformProbe {
    static byte[] gamma(int exponent) {
        return new byte[]{99,117,114,118,0,0,0,0,0,0,0,1,(byte)exponent,0};
    }

    static ICC_Profile copy(int id) {
        return ICC_Profile.getInstance(ICC_Profile.getInstance(id).getData());
    }

    static void values(String op, float[] v) {
        for (float x : v) {
            if (!(x >= 0 && x < 2)) throw new AssertionError();
            System.out.println(op + " " + Math.round(x*32768));
        }
    }

    static void check(ICC_Profile p) {
        ICC_ColorSpace space = new ICC_ColorSpace(ICC_Profile.getInstance(p.getData()));
        float[] rgb = {0.5f, 0.375f, 0.25f};
        float[] nativeValues = space.getNumComponents() == 1 ? new float[]{0.5f} : rgb;
        values("toRGB", space.toRGB(nativeValues));
        values("fromRGB", space.fromRGB(rgb));
        values("toXYZ", space.toCIEXYZ(nativeValues));
        values("fromXYZ", space.fromCIEXYZ(new float[]{0.24f,0.25f,0.20f}));
        int transfer = space.getNumComponents() == 1 ? DataBuffer.TYPE_USHORT : DataBuffer.TYPE_BYTE;
        pixels(new ComponentColorModel(space, true, false, Transparency.TRANSLUCENT, transfer));
        if (space.getNumComponents() == 1) {
            ComponentColorModel bytes = new ComponentColorModel(space, true, false,
                    Transparency.TRANSLUCENT, DataBuffer.TYPE_BYTE);
            try {
                bytes.getDataElements(0x805ca741, null);
                throw new AssertionError("expected missing 16-bit gray table");
            } catch (NullPointerException expected) {
                // Both reference JDKs dereference an uninitialized table.
            }
        }
        if (space.getNumComponents() == 3) {
            pixels(new DirectColorModel(space, 32, 0xff0000, 0xff00, 255, 0xff000000, false, DataBuffer.TYPE_INT));
        }
    }

    static void pixels(ColorModel model) {
        WritableRaster raster = model.createCompatibleWritableRaster(1, 1);
        BufferedImage image = new BufferedImage(model, raster, false, null);
        if (model.isAlphaPremultiplied() || image.isAlphaPremultiplied())
            throw new AssertionError("unexpected alpha premultiplication");
        image.setRGB(0, 0, 0x805ca741);
        for (int sample : raster.getPixel(0, 0, (int[])null)) System.out.println("sample " + sample);
        int rgb = image.getRGB(0, 0);
        for (int shift = 0; shift < 32; shift += 8) System.out.println("pixel " + (rgb >>> shift & 255));
    }

    public static void main(String[] args) {
        ICC_Profile gray = copy(ColorSpace.CS_GRAY);
        gray.setData(ICC_Profile.icSigGrayTRCTag, gamma(2));
        check(gray);
        ICC_Profile linear = copy(ColorSpace.CS_LINEAR_RGB);
        linear.setData(ICC_Profile.icSigRedTRCTag, gamma(2));
        check(linear);
        byte[] red = linear.getData(ICC_Profile.icSigRedColorantTag);
        linear.setData(ICC_Profile.icSigRedColorantTag, linear.getData(ICC_Profile.icSigBlueColorantTag));
        linear.setData(ICC_Profile.icSigBlueColorantTag, red);
        check(linear);
        ICC_Profile srgb = copy(ColorSpace.CS_sRGB);
        srgb.setData(ICC_Profile.icSigGreenTRCTag,
                new byte[]{99,117,114,118,0,0,0,0,0,0,0,3,0,0,64,0,-1,-1});
        check(srgb);
    }
}
