import java.util.Locale;
import javax.imageio.ImageIO;
import javax.imageio.metadata.IIOMetadataFormat;
import javax.imageio.spi.ImageReaderWriterSpi;

public class ImageNativeFormatProbe {
    static void dump(IIOMetadataFormat f, String parent, String node) {
        int policy = f.getChildPolicy(node);
        boolean repeat = policy == IIOMetadataFormat.CHILD_POLICY_REPEAT;
        System.out.println("E\t" + parent + "\t" + node + "\t" + policy
                + "\t" + (repeat ? f.getElementMinChildren(node) : 0)
                + "\t" + (repeat ? f.getElementMaxChildren(node) : 0)
                + "\t" + f.getElementDescription(node, Locale.US));
        if (f.getObjectValueType(node) == IIOMetadataFormat.VALUE_LIST) {
            System.out.println("O\t" + node + "\t" + f.getObjectClass(node).getName()
                    + "\t" + f.getObjectArrayMinLength(node) + "\t" + f.getObjectArrayMaxLength(node));
        } else if (f.getObjectValueType(node) != 0) throw new AssertionError(node);
        if (!f.canNodeAppear(node, null))
            throw new AssertionError(node);
        for (String attr : f.getAttributeNames(node)) {
            int kind = f.getAttributeValueType(node, attr);
            boolean range = (kind & IIOMetadataFormat.VALUE_RANGE) != 0;
            String options = kind == IIOMetadataFormat.VALUE_ENUMERATION
                    ? String.join("|", f.getAttributeEnumerations(node, attr)) : "";
            System.out.println("A\t" + node + "\t" + attr + "\t" + kind
                    + "\t" + f.getAttributeDataType(node, attr)
                    + "\t" + f.isAttributeRequired(node, attr)
                    + "\t" + f.getAttributeDefaultValue(node, attr)
                    + "\t" + (range ? f.getAttributeMinValue(node, attr) : null)
                    + "\t" + (range ? f.getAttributeMaxValue(node, attr) : null)
                    + "\t" + options + "\t" + f.getAttributeDescription(node, attr, Locale.US));
        }
        String[] children = f.getChildNames(node);
        if (children != null) for (String child : children) dump(f, node, child);
    }

    public static void main(String[] args) throws Exception {
        String format = args.length == 0 ? "bmp" : args[0];
        javax.imageio.spi.ImageReaderSpi reader = ImageIO.getImageReadersByFormatName(format).next().getOriginatingProvider();
        ImageReaderWriterSpi writer = ImageIO.getImageWritersByFormatName(format).next().getOriginatingProvider();
        String name = reader.getNativeImageMetadataFormatName();
        IIOMetadataFormat f = reader.getImageMetadataFormat(name);
        System.out.println(f.getClass().getName() + " " + writer.getNativeImageMetadataFormatName());
        if (writer.getImageMetadataFormat(name) != f) throw new AssertionError("not shared");
        dump(f, "", f.getRootName());
        if ("png".equals(format)) {
            java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
            ImageIO.write(new java.awt.image.BufferedImage(1, 1, java.awt.image.BufferedImage.TYPE_INT_RGB),
                    format, bytes);
            javax.imageio.ImageReader instance = reader.createReaderInstance();
            try (javax.imageio.stream.ImageInputStream input = ImageIO.createImageInputStream(
                    new java.io.ByteArrayInputStream(bytes.toByteArray()))) {
                instance.setInput(input);
                if (instance.getImageMetadata(0).getMetadataFormat(name) != f)
                    throw new AssertionError("PNG reader returned a different format");
            } finally {
                instance.dispose();
            }
        }
        if ("gif".equals(format)) {
            name = reader.getNativeStreamMetadataFormatName();
            f = reader.getStreamMetadataFormat(name);
            System.out.println(f.getClass().getName() + " " + writer.getNativeStreamMetadataFormatName());
            if (writer.getStreamMetadataFormat(name) != f) throw new AssertionError("not shared");
            dump(f, "", f.getRootName());
        }
    }
}
