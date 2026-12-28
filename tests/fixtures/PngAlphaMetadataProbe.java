import java.io.ByteArrayInputStream;
import java.util.Base64;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.metadata.IIOMetadataNode;
import javax.imageio.stream.MemoryCacheImageInputStream;

public class PngAlphaMetadataProbe {
    // JDK-8229398. One pixel each, RGBA, gray with alpha, indexed with tRNS, RGB.
    private static final String[] PNG = {
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGPgElNqAAABMwDD36TxGQAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGPgagAAAJcAi7iRmuUAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAMAAAAoyzS7AAAAA1BMVEUKFiJjFUw/AAAAAXRSTlOArV5bRgAAAApJREFUeJxjYAAAAAIAAUivpHEAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGPgElMCAABwAENhXlADAAAAAElFTkSuQmCC",
    };

    public static void main(String[] args) throws Exception {
        for (String encoded : PNG) {
            byte[] bytes = Base64.getDecoder().decode(encoded);
            ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
            try (MemoryCacheImageInputStream input =
                    new MemoryCacheImageInputStream(new ByteArrayInputStream(bytes))) {
                reader.setInput(input);
                IIOMetadataNode tree = (IIOMetadataNode)reader.getImageMetadata(0)
                        .getAsTree("javax_imageio_1.0");
                IIOMetadataNode alpha = (IIOMetadataNode)tree.getElementsByTagName("Alpha").item(0);
                // JDK-6788456. Count the index, not the palette components.
                IIOMetadataNode bits = (IIOMetadataNode)tree.getElementsByTagName("BitsPerSample").item(0);
                String samples = bytes[25] == 3 ? "8" : bytes[25] == 4 ? "8 8"
                        : bytes[25] == 2 ? "8 8 8" : "8 8 8 8";
                if (!samples.equals(bits.getAttribute("value")))
                    throw new AssertionError(bytes[25] + " bits " + bits.getAttribute("value"));
                String expected = bytes[25] == 2 ? "none" : "nonpremultiplied";
                if (!expected.equals(alpha.getAttribute("value")))
                    throw new AssertionError(bytes[25] + " " + alpha.getAttribute("value"));
            } finally {
                reader.dispose();
            }
        }
    }
}
