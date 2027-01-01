import java.awt.image.BufferedImage;
import javax.imageio.*;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;

public class ImageGifSortProbe {
    static String sorted(IIOMetadata metadata) {
        Node root = metadata.getAsTree(metadata.getNativeMetadataFormatName());
        for (Node n = root.getFirstChild(); n != null; n = n.getNextSibling()) {
            if (n.getNodeName().equals("LocalColorTable"))
                return n.getAttributes().getNamedItem("sortFlag").getNodeValue();
        }
        return "absent";
    }

    public static void main(String[] args) throws Exception {
        for (int mask : new int[]{0, 8, 16, 24, 32, 40, 48, 56, 0xa0}) {
            // The last case has equal palettes, so the local table is omitted.
            boolean equal = mask == 0xa0;
            // Global palette black/white, distinct local palette red/blue.
            byte[] src = {'G','I','F','8','9','a',1,0,1,0,(byte)0xf8,0,0,
                0,0,0,-1,-1,-1,44,0,0,0,0,1,0,1,0,(byte)(128 | mask),
                -1,0,0,0,0,-1,2,2,68,1,0,59};
            if (equal) System.arraycopy(src, 13, src, 29, 6);
            ImageReader r = ImageIO.getImageReadersByFormatName("gif").next();
            try (ImageInputStream in = ImageGifRewriteProbe.input(src)) {
                r.setInput(in);
                IIOMetadata frame = r.getImageMetadata(0);
                String before = sorted(frame);
                BufferedImage image = r.read(0);
                byte[] data = ImageGifRewriteProbe.rewrite(image, r.getStreamMetadata(), frame);
                r.reset();
                // A graphics control extension can precede the only descriptor.
                int at = data[19] == 33 ? 27 : 19;
                if (data[at] != 44 || ((data[at + 9] & 128) == 0) != equal)
                    throw new AssertionError(mask);
                try (ImageInputStream result = ImageGifRewriteProbe.input(data)) {
                    r.setInput(result);
                    System.out.println(mask + " " + before + " " + (data[10] & 8) + " "
                        + (data[at + 9] & 56) + " " + sorted(r.getImageMetadata(0))
                        + " " + Integer.toHexString(r.read(0).getRGB(0,0)));
                }
            } finally {
                r.dispose();
            }
        }
    }
}
