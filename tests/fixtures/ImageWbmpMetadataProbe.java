import java.io.ByteArrayInputStream;
import java.util.Arrays;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.metadata.IIOMetadataNode;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;

public class ImageWbmpMetadataProbe {
    static boolean direct;

    static void print(Node n) {
        IIOMetadataNode node = (IIOMetadataNode)n;
        Object user = node.getUserObject();
        System.out.println(node.getNodeName() + "/" + node.getNodeValue() + "/"
                + node.getAttribute("value") + "/" + (user == null ? "-" : user.getClass().getName() + "=" + user));
        for (Node child = n.getFirstChild(); child != null; child = child.getNextSibling()) print(child);
    }

    static IIOMetadata inspect(ImageReader reader, byte[] data, boolean ignore) throws Exception {
        try (ImageInputStream stream = ImageIO.createImageInputStream(new ByteArrayInputStream(data))) {
            reader.setInput(stream, false, ignore);
            if (ignore && !direct) System.out.println("width " + reader.getWidth(0));
            IIOMetadata meta = reader.getImageMetadata(0);
            if (meta == null) throw new AssertionError("missing metadata");
            System.out.println(Arrays.toString(meta.getMetadataFormatNames()) + "/" + meta.isReadOnly()
                    + "/" + (meta == reader.getImageMetadata(0)) + "/" + meta.isStandardMetadataFormatSupported());
            String name = meta.getNativeMetadataFormatName();
            javax.imageio.metadata.IIOMetadataFormat schema = meta.getMetadataFormat(name);
            String item = schema.getChildNames(name)[0];
            System.out.println(item + Arrays.toString(schema.getAttributeNames(item))
                    + "/" + schema.getAttributeMinValue(item, "Height")
                    + "/" + schema.getAttributeMaxValue(item, "Width")
                    + "/" + (schema == reader.getOriginatingProvider().getImageMetadataFormat(name)));
            for (String format : meta.getMetadataFormatNames()) {
                Node tree = meta.getAsTree(format);
                print(tree);
                tree.removeChild(tree.getFirstChild());
                System.out.println(meta.getAsTree(format).getChildNodes().getLength());
            }
            try { meta.reset(); throw new AssertionError(); }
            catch (IllegalStateException expected) { System.out.println("reset"); }
            try { meta.setFromTree("unknown", null); throw new AssertionError(); }
            catch (IllegalStateException expected) { System.out.println("set"); }
            try { meta.mergeTree("unknown", null); throw new AssertionError(); }
            catch (IllegalStateException expected) { System.out.println("merge"); }
            try { meta.getAsTree("unknown"); throw new AssertionError(); }
            catch (IllegalArgumentException expected) { System.out.println("format"); }
            try { reader.getImageMetadata(1); throw new AssertionError(); }
            catch (IndexOutOfBoundsException expected) { System.out.println("index"); }
            return meta;
        }
    }

    public static void main(String[] args) throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName("wbmp").next();
        IIOMetadata first = inspect(reader, new byte[]{0,0,3,2,0,0}, false);
        reader.reset();
        byte[] second = new byte[22];
        second[2] = (byte)0x81;
        second[3] = 1;
        second[4] = 1;
        direct = args.length > 0 && "direct".equals(args[0]);
        boolean same = first == inspect(reader, second, true);
        System.out.println("same " + same);
        if (!direct && same) throw new AssertionError();
        reader.dispose();
        print(first.getAsTree(first.getNativeMetadataFormatName()));
        javax.imageio.ImageWriter writer = ImageIO.getImageWritersByFormatName("wbmp").next();
        IIOMetadata defaults = writer.getDefaultImageMetadata(null, null);
        print(defaults.getAsTree(defaults.getNativeMetadataFormatName()));
        writer.dispose();
    }
}
