import java.awt.Transparency;
import java.awt.color.ColorSpace;
import java.awt.image.ColorModel;
import java.awt.image.DataBuffer;

public class OpenJdkTransferTypeProbe extends ColorModel {
    OpenJdkTransferTypeProbe(int type) {
        super(24, new int[]{8, 8, 8}, ColorSpace.getInstance(ColorSpace.CS_sRGB),
              false, false, Transparency.OPAQUE, type);
    }

    public int getAlpha(int pixel) { return 255; }
    public int getRed(int pixel) { return (pixel >>> 16) & 255; }
    public int getGreen(int pixel) { return (pixel >>> 8) & 255; }
    public int getBlue(int pixel) { return pixel & 255; }

    public static void main(String[] args) {
        for (int type = DataBuffer.TYPE_BYTE; type <= DataBuffer.TYPE_DOUBLE; type++) {
            if (new OpenJdkTransferTypeProbe(type).getTransferType() != type)
                throw new AssertionError("JDK-4242722 valid transfer type " + type);
        }
        for (int type : new int[]{Integer.MIN_VALUE, -1, 6, DataBuffer.TYPE_UNDEFINED, Integer.MAX_VALUE}) {
            try {
                new OpenJdkTransferTypeProbe(type);
                throw new AssertionError("JDK-4242722 accepted transfer type " + type);
            } catch (IllegalArgumentException expected) {}
        }
    }
}
