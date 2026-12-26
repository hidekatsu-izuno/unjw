import java.awt.color.*;
import java.awt.image.*;
import java.nio.file.*;

public class IccIntentProbe {
    static void print(float[] v) {
        for (float x : v) System.out.print(Math.round(x * 255) + " ");
    }
    public static void main(String[] args) throws Exception {
        for (String name : args) {
            ICC_Profile profile = ICC_Profile.getInstance(Files.readAllBytes(Paths.get(name)));
            ICC_ColorSpace space = new ICC_ColorSpace(profile);
            if (profile instanceof ICC_ProfileRGB) throw new AssertionError("table type");
            System.out.println("class " + profile.getProfileClass() + " " + profile.getPCSType());
            for (float[] v : new float[][]{{.2f, .4f, .5f}, {0, 0, 0}, {.9f, .6f, .8f}}) {
                System.out.print("read ");
                print(space.toRGB(v));
                print(space.fromRGB(v));
                print(space.toCIEXYZ(v));
                print(space.fromCIEXYZ(v));
                System.out.println();
            }
            ICC_Profile rgb = ICC_Profile.getInstance(ColorSpace.CS_sRGB);
            ColorConvertOp op = new ColorConvertOp(new ICC_Profile[]{profile, rgb}, null);
            WritableRaster src = Raster.createInterleavedRaster(DataBuffer.TYPE_BYTE, 2, 1, 3, null);
            src.setPixels(0, 0, 2, 1, new int[]{51, 102, 128, 230, 153, 204});
            Raster dst = op.filter(src, null);
            System.out.print("read");
            for (int v : dst.getPixels(0, 0, 2, 1, (int[])null)) System.out.print(" " + v);
            System.out.println();
        }
    }
}
