import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import javax.imageio.*;
import javax.imageio.metadata.IIOMetadataNode;
import javax.imageio.stream.ImageOutputStream;
import org.w3c.dom.Node;

public class ImageGifPositionProbe extends ImageIoGifProbe.Metadata {
    final String left, top;
    final boolean reverse;
    int calls;

    ImageGifPositionProbe(String scans, boolean extra, String left, String top, boolean reverse) {
        super(scans, true, extra);
        this.left = left;
        this.top = top;
        this.reverse = reverse;
    }

    public Node getAsTree(String name) {
        if (++calls != 1) throw new AssertionError("duplicate getAsTree");
        Node root = super.getAsTree(name);
        if (GIF.equals(name)) {
            IIOMetadataNode d = (IIOMetadataNode)root.getFirstChild();
            d.setAttribute("imageLeftPosition", left);
            d.setAttribute("imageTopPosition", top);
        } else {
            IIOMetadataNode dimension = new IIOMetadataNode("Dimension");
            for (int i = 0; i < 2; i++) {
                boolean x = (i == 0) != reverse;
                IIOMetadataNode n = new IIOMetadataNode(x ? "HorizontalPixelOffset" : "VerticalPixelOffset");
                n.setAttribute("value", x ? left : top);
                dimension.appendChild(n);
            }
            if (reverse) root.insertBefore(dimension, root.getFirstChild());
            else root.appendChild(dimension);
        }
        return root;
    }

    static int word(byte[] data, int i) {
        return (data[i] & 255) | (data[i + 1] & 255) << 8;
    }

    public static void main(String[] args) throws Exception {
        BufferedImage image = new BufferedImage(9, 13, BufferedImage.TYPE_BYTE_BINARY);
        ImageWriter writer = ImageIO.getImageWritersByFormatName("gif").next();
        try {
            for (int mode : new int[]{-1, 0, 1, 3}) {
                ImageWriteParam param = mode < 0 ? null : writer.getDefaultWriteParam();
                if (param != null) param.setProgressiveMode(mode);
                for (ImageGifPositionProbe m : new ImageGifPositionProbe[]{
                    new ImageGifPositionProbe(null, false, "", "7", false),
                    new ImageGifPositionProbe("4", false, "22", "", true),
                    new ImageGifPositionProbe(null, false, "33", "bad", false),
                    new ImageGifPositionProbe("4", false, "34", "bad", true),
                    new ImageGifPositionProbe(null, false, "17", "258", false),
                    new ImageGifPositionProbe("4", true, "65535", "32768", false),
                    new ImageGifPositionProbe(null, false, "256", "65536", false),
                    new ImageGifPositionProbe(null, false, "-1", "222", false),
                    new ImageGifPositionProbe("4", false, "19", "321", false),
                    new ImageGifPositionProbe("4", false, "20", "322", true),
                    new ImageGifPositionProbe("1", false, "65535", "65535", true),
                    new ImageGifPositionProbe("4", false, "130", "-1", false),
                    new ImageGifPositionProbe("4", false, "65536", "130", true)
                }) {
                    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
                    try (ImageOutputStream out = ImageIO.createImageOutputStream(bytes)) {
                        writer.setOutput(out);
                        writer.write(null, new IIOImage(image, null, m), param);
                    }
                    byte[] data = bytes.toByteArray();
                    int pos = 13;
                    if ((data[10] & 128) != 0) pos += 6 << (data[10] & 7);
                    if (data[pos] == 33 && data[pos+1] == (byte)249) pos += 8;
                    if (data[pos] != 44) throw new AssertionError("descriptor");
                    System.out.println(mode + " " + pos + " " + word(data, pos+1) + " "
                        + word(data, pos+3) + " " + word(data, pos+5) + " " + word(data, pos+7)
                        + " " + ImageIoGifProbe.interlaced(data));
                }
            }
        } finally { writer.dispose(); }
    }
}
