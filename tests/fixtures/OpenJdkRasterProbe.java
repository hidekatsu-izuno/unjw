import java.awt.image.*;
import java.util.Arrays;

public class OpenJdkRasterProbe {
    static void check(boolean ok, int issue) {
        if (!ok) throw new AssertionError("JDK-" + issue);
    }

    public static void main(String[] args) {
        MultiPixelPackedSampleModel packed =
                new MultiPixelPackedSampleModel(DataBuffer.TYPE_INT, 2, 1, 32);
        DataBuffer data = packed.createDataBuffer();
        data.setElem(0, 0x12345678);
        data.setElem(1, -1);
        check(packed.getSample(0, 0, 0, data) == 0x12345678, 8398468);
        packed.setSample(0, 0, 0, 0x87654321, data);
        check(data.getElem(0) == 0x87654321 && data.getElem(1) == -1, 8398468);
        packed.setSample(1, 0, 0, 0, data);
        check(data.getElem(1) == 0, 8398468);

        PixelInterleavedSampleModel rgbx = new PixelInterleavedSampleModel(
                DataBuffer.TYPE_BYTE, 1, 1, 4, 4, new int[]{0, 1, 2});
        WritableRaster rgb = Raster.createWritableRaster(rgbx, null);
        int[] pixel = {11, 22, 33};
        rgb.setPixel(0, 0, pixel);
        check(Arrays.equals(rgb.getPixel(0, 0, (int[]) null), pixel), 8352407);

        for (int type : new int[]{BufferedImage.TYPE_3BYTE_BGR, BufferedImage.TYPE_4BYTE_ABGR,
                BufferedImage.TYPE_4BYTE_ABGR_PRE, BufferedImage.TYPE_BYTE_GRAY}) {
            WritableRaster src = new BufferedImage(3, 3, type).getRaster();
            WritableRaster dst = new BufferedImage(1, 1, type).getRaster().createWritableTranslatedChild(2, 2);
            src.setSample(2, 2, 0, 123);
            dst.setRect(src);
            check(dst.getSample(2, 2, 0) == 123, 4847156);
            src.setSample(1, 1, 0, 99);
            dst.setRect(1, 1, src);
            check(dst.getSample(2, 2, 0) == 99, 4847156);
        }

        BufferedImage image = new BufferedImage(3, 3, BufferedImage.TYPE_BYTE_GRAY);
        image.getRaster().setSample(2, 2, 0, 123);
        image.getRaster().setSample(0, 0, 0, 45);
        WritableRaster out = image.getRaster().createCompatibleWritableRaster(2, 2);
        WritableRaster part = out.createWritableTranslatedChild(2, 2);
        out.setSample(1, 1, 0, 17);
        check(image.copyData(part) == part && out.getSample(0, 0, 0) == 123
                && out.getSample(1, 1, 0) == 17, 4698403);
        image.copyData(out.createWritableTranslatedChild(-1, -1));
        check(out.getSample(1, 1, 0) == 45 && out.getSample(0, 0, 0) == 123, 4698403);
        WritableRaster outside = out.createWritableTranslatedChild(0, 3);
        check(image.copyData(outside) == outside && out.getSample(1, 1, 0) == 45, 4698403);
        System.out.println("JDK-8398468 JDK-8352407 JDK-4847156 JDK-4698403 PASS");
    }
}
