import java.awt.color.ColorSpace;
import java.awt.image.*;

public class OpenJdkImageOpProbe {
    static void check(boolean ok, int issue) {
        if (!ok) throw new AssertionError("JDK-" + issue);
    }

    static void transferArray() {
        DirectColorModel model = new DirectColorModel(24, 0xff0000, 0xff00, 0xff);
        int[] rgb = {80, 255, 160};
        for (Object wrong : new Object[]{new String[2], new byte[1], new short[1]}) {
            try {
                model.getDataElements(rgb, 0, wrong);
                throw new AssertionError("JDK-6594302 wrong array accepted");
            } catch (ClassCastException expected) {}
        }
        int[] pixel = (int[]) model.getDataElements(rgb, 0, null);
        check(pixel[0] == 0x50ffa0 && model.getDataElements(rgb, 0, pixel) == pixel, 6594302);
    }

    static void edge() {
        Kernel kernel = new Kernel(3, 3, new float[]{0,0,0,0,1,0,0,0,0});
        BufferedImage src = new BufferedImage(5, 5, BufferedImage.TYPE_INT_ARGB);
        src.setRGB(0, 0, -1);
        src.setRGB(2, 2, -1);
        for (int value : new int[]{0, 1, -1, 42}) {
            ConvolveOp op = new ConvolveOp(kernel, value, null);
            int rule = value == 1 ? ConvolveOp.EDGE_NO_OP : ConvolveOp.EDGE_ZERO_FILL;
            check(op.getEdgeCondition() == rule, 8393153);
            BufferedImage dst = new BufferedImage(5, 5, BufferedImage.TYPE_INT_ARGB);
            dst.setRGB(0, 0, -1);
            op.filter(src, dst);
            check(dst.getRGB(0, 0) == (rule == 1 ? -1 : 0) && dst.getRGB(2, 2) == -1, 8393153);
        }
    }

    static void indexed() {
        ColorConvertOp op = new ColorConvertOp(null);
        BufferedImage src = new BufferedImage(2, 1, BufferedImage.TYPE_INT_ARGB);
        src.setRGB(0, 0, -1);
        src.setRGB(1, 0, 0xff000000);
        for (int type : new int[]{BufferedImage.TYPE_BYTE_BINARY, BufferedImage.TYPE_BYTE_INDEXED}) {
            BufferedImage dst = new BufferedImage(2, 1, type);
            dst.setRGB(1, 0, -1);
            check(op.filter(src, dst) == dst, 8306701);
            // The default indexed palette dithers colors. Compare it with the
            // explicit sRGB path, and verify exact white for the binary palette.
            BufferedImage reference = new BufferedImage(2, 1, type);
            new ColorConvertOp(ColorSpace.getInstance(ColorSpace.CS_sRGB), null).filter(src, reference);
            check(dst.getRGB(0, 0) == reference.getRGB(0, 0) && dst.getRGB(1, 0) == 0xff000000, 8306701);
            if (type == BufferedImage.TYPE_BYTE_BINARY) check(dst.getRGB(0, 0) == -1, 8306701);
        }
        try {
            op.filter(src, new BufferedImage(1, 1, BufferedImage.TYPE_BYTE_BINARY));
            throw new AssertionError("mismatched size");
        } catch (IllegalArgumentException expected) {}
        try {
            op.filter(src, null);
            throw new AssertionError("missing destination space");
        } catch (IllegalArgumentException expected) {}
    }

    public static void main(String[] args) {
        transferArray();
        edge();
        indexed();
        System.out.println("JDK-6594302 JDK-8393153 JDK-8306701 PASS");
    }
}
