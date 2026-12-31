import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.util.Arrays;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.stream.*;
import org.w3c.dom.Node;

public class ImageTiffStreamProbe {
    static final String FORMAT = "javax_imageio_tiff_stream_1.0";

    static final class Foreign extends IIOMetadata {
        final String value;
        Foreign(String name, String value) {
            super(false, name, "NoFactory", null, null);
            this.value = value;
        }
        public boolean isReadOnly() { return true; }
        public Node getAsTree(String name) {
            if (!FORMAT.equals(name)) throw new AssertionError(name);
            IIOMetadataNode root = new IIOMetadataNode(FORMAT);
            IIOMetadataNode child = new IIOMetadataNode("ByteOrder");
            child.setAttribute("value", value);
            root.appendChild(child);
            return root;
        }
        public void mergeTree(String f, Node n) { throw new IllegalStateException(); }
        public void reset() { throw new IllegalStateException(); }
    }

    static String order(IIOMetadata m) {
        Node root = m.getAsTree(FORMAT);
        if (!FORMAT.equals(root.getNodeName())) throw new AssertionError();
        IIOMetadataNode child = (IIOMetadataNode)root.getFirstChild();
        if (!"ByteOrder".equals(child.getNodeName())) throw new AssertionError();
        return child.getAttribute("value");
    }

    static void change(IIOMetadata m, String value) throws Exception {
        Node root = m.getAsTree(FORMAT);
        ((IIOMetadataNode)root.getFirstChild()).setAttribute("value", value);
        m.mergeTree(FORMAT, root);
    }

    static void roundTrip(ImageWriter writer, IIOMetadata m, int type) throws Exception {
        BufferedImage img = new BufferedImage(7, 3, type);
        img.setRGB(1, 1, 0xff5eab93);
        if (type == BufferedImage.TYPE_USHORT_GRAY) img.getRaster().setSample(1, 1, 0, 0x1234);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ImageOutputStream out = ImageIO.createImageOutputStream(bytes)) {
            writer.setOutput(out);
            writer.write(m, new IIOImage(img, null, null), null);
        }
        byte[] b = bytes.toByteArray();
        ImageReader reader = ImageIO.getImageReadersByFormatName("tiff").next();
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(b))) {
            reader.setInput(in);
            IIOMetadata data = reader.getStreamMetadata();
            boolean same = data == reader.getStreamMetadata();
            BufferedImage result = reader.read(0);
            if (type == BufferedImage.TYPE_USHORT_GRAY && result.getRaster().getSample(1, 1, 0) != 0x1234)
                throw new AssertionError("16-bit sample");
            System.out.println(type + " " + (char)b[0] + (char)b[1] + " " + order(data)
                + " " + same + " " + Integer.toHexString(result.getRGB(1,1)));
            change(data, "LITTLE_ENDIAN");
            System.out.println("reread " + order(reader.getStreamMetadata()));
        } finally {
            reader.dispose();
        }
    }

    public static void main(String[] args) throws Exception {
        ImageWriter writer = ImageIO.getImageWritersByFormatName("tiff").next();
        try {
            IIOMetadata m = writer.getDefaultStreamMetadata(null);
            IIOMetadata foreign = new Foreign(FORMAT, "LITTLE_ENDIAN");
            System.out.println("foreign " + order(writer.convertStreamMetadata(foreign, null))
                + " " + (writer.convertStreamMetadata(new Foreign("other", "bad"), null) == null)
                + " " + (writer.convertStreamMetadata(new Foreign(FORMAT, "bad"), null) == null));
            roundTrip(writer, foreign, BufferedImage.TYPE_INT_RGB);
            System.out.println(m.getClass().getName() + " " + m.isReadOnly() + " "
                + Arrays.toString(m.getMetadataFormatNames()) + " " + order(m));
            System.out.println("other " + m.getAsTree("unknown").getNodeName());
            try {
                change(m, "invalid");
                throw new AssertionError();
            } catch (IIOInvalidTreeException e) {
                System.out.println(e.getMessage() + " " + e.getOffendingNode().getNodeName());
            }
            try {
                IIOMetadataFormat f = m.getMetadataFormat(FORMAT);
                System.out.println("schema " + f.getClass().getName() + " " + f.getRootName());
            } catch (RuntimeException e) {
                System.out.println("schema " + e.getClass().getName() + " " + e.getMessage());
            }
            System.out.println("spi " + writer.getOriginatingProvider().getNativeStreamMetadataFormatName());
            try {
                writer.convertStreamMetadata(null, null);
                throw new AssertionError();
            } catch (NullPointerException expected) {
                System.out.println("null input " + expected.getMessage());
            }
            try {
                m.mergeTree(FORMAT, null);
                throw new AssertionError();
            } catch (NullPointerException expected) {
                System.out.println("null root " + expected.getMessage());
            }
            change(m, "LITTLE_ENDIAN");
            IIOMetadata copy = writer.convertStreamMetadata(m, null);
            m.reset();
            System.out.println("copy " + order(m) + " " + order(copy));
            for (IIOMetadata sm : new IIOMetadata[]{null, m, copy}) {
                for (int type : new int[]{BufferedImage.TYPE_INT_RGB, BufferedImage.TYPE_USHORT_GRAY,
                        BufferedImage.TYPE_BYTE_INDEXED}) roundTrip(writer, sm, type);
            }
        } finally {
            writer.dispose();
        }
    }
}
