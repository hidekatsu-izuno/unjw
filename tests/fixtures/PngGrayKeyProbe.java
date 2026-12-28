import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.util.Base64;
import javax.imageio.ImageIO;

public class PngGrayKeyProbe {
    // Two grayscale pixels, 1 and 0. Only the first matches the tRNS key.
    private static final String[] PNG = {
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABAQAAAADcWUInAAAAAnRSTlMAAQGU/a4AAAAKSURBVHicY2gAAACCAIF3zXK2AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABAgAAAACb+Tj3AAAAAnRSTlMAAQGU/a4AAAAKSURBVHicY3AAAABCAEEpN/TvAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABBAAAAAAUuc1XAAAAAnRSTlMAAQGU/a4AAAAKSURBVHicYxAAAAASABGlVsdOAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAAAAADRSSBWAAAAAnRSTlMAAQGU/a4AAAALSURBVHicY2BkAAAABQAC0WYzeAAAAABJRU5ErkJggg==",
    };

    public static void main(String[] args) throws Exception {
        for (String encoded : PNG) {
            byte[] bytes = Base64.getDecoder().decode(encoded);
            BufferedImage image = ImageIO.read(new ByteArrayInputStream(bytes));
            if ((image.getRGB(0, 0) >>> 24) != 0 || (image.getRGB(1, 0) >>> 24) != 255)
                throw new AssertionError("depth " + bytes[24]);
        }
    }
}
