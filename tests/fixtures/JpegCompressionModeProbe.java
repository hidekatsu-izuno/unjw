import javax.imageio.ImageWriteParam;
import javax.imageio.plugins.bmp.BMPImageWriteParam;
import javax.imageio.plugins.jpeg.JPEGImageWriteParam;

// JDK-4972154. Mandatory compression must be enforced before changing state.
public class JpegCompressionModeProbe {
    private static void rejectDisabled(ImageWriteParam param) {
        int before = param.getCompressionMode();
        try {
            param.setCompressionMode(ImageWriteParam.MODE_DISABLED);
            throw new AssertionError("JPEG accepted uncompressed output");
        } catch (UnsupportedOperationException expected) {
            if (param.getCompressionMode() != before) throw new AssertionError("mode changed");
        }
    }

    public static void main(String[] args) {
        ImageWriteParam jpeg = new JPEGImageWriteParam(null);
        rejectDisabled(jpeg);
        jpeg.setCompressionMode(ImageWriteParam.MODE_EXPLICIT);
        jpeg.setCompressionQuality(0.5f);
        rejectDisabled(jpeg);
        if (jpeg.getCompressionQuality() != 0.5f) throw new AssertionError("quality changed");
        jpeg.setProgressiveMode(ImageWriteParam.MODE_DISABLED);
        ImageWriteParam bmp = new BMPImageWriteParam();
        bmp.setCompressionMode(ImageWriteParam.MODE_DISABLED);
        if (bmp.getCompressionMode() != ImageWriteParam.MODE_DISABLED)
            throw new AssertionError("BMP compression mode");
    }
}
