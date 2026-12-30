import java.io.ByteArrayInputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.metadata.IIOMetadataNode;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;

public class ImageBmpMetadataProbe {
    static byte[] image() {
        // A 2x1 BI_RGB bitmap with a four-byte aligned row and two RGBQUADs.
        ByteBuffer b = ByteBuffer.allocate(66).order(ByteOrder.LITTLE_ENDIAN);
        b.putShort((short) 0x4d42).putInt(66).putInt(0).putInt(62);
        b.putInt(40).putInt(2).putInt(1).putShort((short) 1).putShort((short) 1);
        b.putInt(0).putInt(4).putInt(1000).putInt(2000).putInt(2).putInt(0);
        b.putInt(0x112233).putInt(0x445566).putInt(0x40);
        return b.array();
    }

    static void inspect(Node node) {
        if ("PaletteEntry".equals(node.getNodeName())) {
            IIOMetadataNode entry = (IIOMetadataNode) node;
            if (entry.hasChildNodes()) {
                System.out.print("native");
                for (Node n = node.getFirstChild(); n != null; n = n.getNextSibling()) {
                    System.out.print(" " + n.getNodeName() + "=" + n.getNodeValue());
                }
                System.out.println();
            } else {
                System.out.println("standard " + entry.getAttribute("red") + " "
                        + entry.getAttribute("green") + " " + entry.getAttribute("blue")
                        + " alpha=" + entry.getAttribute("alpha"));
            }
        }
        for (Node n = node.getFirstChild(); n != null; n = n.getNextSibling()) inspect(n);
    }

    public static void main(String[] args) throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName("bmp").next();
        try (ImageInputStream stream = ImageIO.createImageInputStream(new ByteArrayInputStream(image()))) {
            reader.setInput(stream);
            IIOMetadata metadata = reader.getImageMetadata(0);
            if (metadata == null) {
                System.out.println("missing metadata");
            } else {
                inspect(metadata.getAsTree(metadata.getNativeMetadataFormatName()));
                inspect(metadata.getAsTree("javax_imageio_1.0"));
            }
            java.awt.image.BufferedImage decoded = reader.read(0);
            for (int x = 0; x < 2; x++) {
                System.out.println("pixel " + Integer.toHexString(decoded.getRGB(x, 0)));
            }
        } finally {
            reader.dispose();
        }
    }
}
