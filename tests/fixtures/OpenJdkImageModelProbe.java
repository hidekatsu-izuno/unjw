import java.awt.Transparency;
import java.awt.color.ColorSpace;
import java.awt.image.*;

public class OpenJdkImageModelProbe {
    static void check(int issue, boolean ok) {
        if (!ok) throw new AssertionError(issue);
        System.out.println("JDK-" + issue + " PASS");
    }

    public static void main(String[] args) {
        byte[] red = {0, -1}, zero = {0, 0};
        IndexColorModel palette = new IndexColorModel(8, 2, red, zero, zero);
        byte[] pixel = (byte[]) palette.getDataElements(new int[]{255, 0, 0}, 0, null);
        check(6886792, pixel[0] == 1
                && palette.getDataElements(new int[]{7, 0, 0, 0}, 1, pixel) == pixel && pixel[0] == 0);

        ComponentSampleModel model = new ComponentSampleModel(DataBuffer.TYPE_BYTE,
                10, 10, 4, 40, new int[]{0, 1, 2});
        ComponentSampleModel resized = (ComponentSampleModel) model.createCompatibleSampleModel(16, 16);
        ComponentSampleModel back = (ComponentSampleModel) resized.createCompatibleSampleModel(10, 10);
        check(8047708, resized.getPixelStride() == 4 && resized.getScanlineStride() == 64
                && back.getPixelStride() == 4 && back.getScanlineStride() == 40);

        ComponentColorModel rgb = new ComponentColorModel(ColorSpace.getInstance(ColorSpace.CS_sRGB),
                false, false, Transparency.OPAQUE, DataBuffer.TYPE_INT);
        int[] samples = {0, Integer.MIN_VALUE, -1};
        float[] values = rgb.getNormalizedComponents(samples, null, 0);
        int[] restored = (int[]) rgb.getDataElements(values, 0, null);
        check(6193686, values[0] == 0 && values[1] == 0.5f && values[2] == 1
                && restored[0] == 0 && restored[1] == Integer.MIN_VALUE && restored[2] == -1);

        ComponentColorModel gray = new ComponentColorModel(ColorSpace.getInstance(ColorSpace.CS_GRAY),
                null, false, false, Transparency.OPAQUE, DataBuffer.TYPE_INT);
        float[] level = gray.getNormalizedComponents(new int[]{0x40000000}, null, 0);
        check(8214261, level[0] == 0.25f
                && ((int[]) gray.getDataElements(new float[]{1}, 0, null))[0] == -1);
    }
}
