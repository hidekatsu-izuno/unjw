import java.awt.geom.AffineTransform;
import java.awt.image.*;

public class ImageModelProbe {
    // JDK-4975118
    static void filterModel() {
        for (int type : new int[]{BufferedImage.TYPE_INT_RGB, BufferedImage.TYPE_INT_ARGB,
                                  BufferedImage.TYPE_BYTE_INDEXED}) {
            BufferedImage src = new BufferedImage(2, 2, type);
            for (int y = 0; y < 2; y++) {
                src.setRGB(0, y, 0xffff0000);
                src.setRGB(1, y, 0xff0000ff);
            }
            for (int mode = 1; mode <= 3; mode++) {
                AffineTransformOp op = new AffineTransformOp(AffineTransform.getScaleInstance(2, 2), mode);
                BufferedImage result = op.filter(src, null);
                if (!src.getColorModel().equals(result.getColorModel())
                        || result.getRGB(0, 0) != 0xffff0000 || result.getRGB(3, 3) != 0xff0000ff)
                    throw new AssertionError("filter model " + type + "/" + mode);
                if (mode != 1 && type == BufferedImage.TYPE_BYTE_INDEXED
                        && (result.getRGB(1, 0) & 0xff00) != 0)
                    throw new AssertionError("interpolated palette index");
                BufferedImage dst = new BufferedImage(4, 4, BufferedImage.TYPE_INT_ARGB);
                if (op.filter(src, dst) != dst || dst.getRGB(3, 3) != 0xff0000ff)
                    throw new AssertionError("explicit destination");
            }
        }
    }

    // JDK-6588409
    static void sampleHashes() {
        ComponentSampleModel base = new ComponentSampleModel(0, 1, 1, 1, 1, new int[]{0});
        for (ComponentSampleModel other : new ComponentSampleModel[]{
                new PixelInterleavedSampleModel(0, 1, 1, 1, 1, new int[]{0}),
                new BandedSampleModel(0, 1, 1, 1)}) {
            if (!base.equals(other) || !other.equals(base) || base.hashCode() != other.hashCode())
                throw new AssertionError("equivalent sample layouts");
        }
    }

    public static void main(String[] args) {
        sampleHashes();
        filterModel();
    }
}
