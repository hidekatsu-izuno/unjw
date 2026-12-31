import java.io.ByteArrayInputStream;
import java.util.Arrays;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.metadata.IIOMetadataNode;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;

public class ImageGifMetadataProbe {
    static byte[] gif() {
        return new byte[] {
            'G','I','F','8','9','a', 3,0,2,0, (byte)0xb8,1,49,
            17,34,51, 68,85,102,
            33,(byte)255,11,'N','E','T','S','C','A','P','E','2','.','0',3,1,2,0,0,
            33,(byte)254,2,'a','b',1,(byte)233,0,
            33,1,12,1,0,2,0,3,0,4,0,5,6,1,0,2,'h','i',0,
            33,(byte)249,4,11,5,0,1,0,
            44,1,0,1,0,1,0,1,0,(byte)224,
            12,34,56, 78,90,100, 2,2,68,1,0,
            44,0,0,0,0,1,0,1,0,0, 2,2,68,1,0,59
        };
    }

    static byte[] localOnly() {
        byte[] src = gif();
        byte[] dst = new byte[src.length - 6];
        System.arraycopy(src, 0, dst, 0, 13);
        System.arraycopy(src, 19, dst, 13, src.length - 19);
        dst[10] = 0;
        dst[12] = 2;
        return dst;
    }

    static void walk(Node n) {
        System.out.print(n.getNodeName());
        for (int i=0; i<n.getAttributes().getLength(); i++) {
            Node a = n.getAttributes().item(i);
            System.out.print(" " + a.getNodeName() + "=" + a.getNodeValue());
        }
        Object data = ((IIOMetadataNode)n).getUserObject();
        if (data != null) System.out.print(" " + Arrays.toString((byte[])data));
        System.out.println();
        for (Node child=n.getFirstChild(); child!=null; child=child.getNextSibling()) walk(child);
    }

    static void show(IIOMetadata m) {
        System.out.println(m.getClass().getName()+" "+m.isReadOnly());
        for (String name : m.getMetadataFormatNames()) walk(m.getAsTree(name));
    }

    public static void main(String[] args) throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName("gif").next();
        for (boolean ignore : new boolean[]{false,true}) {
            try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(gif()))) {
                reader.setInput(in, false, ignore);
                IIOMetadata stream = reader.getStreamMetadata();
                IIOMetadata first = reader.getImageMetadata(0);
                System.out.println((stream == reader.getStreamMetadata())+" "+(first == reader.getImageMetadata(0)));
                Node root = first.getAsTree(first.getNativeMetadataFormatName());
                ((IIOMetadataNode)root.getFirstChild()).setAttribute("imageWidth", "999");
                for (Node n=root.getFirstChild(); n!=null; n=n.getNextSibling()) {
                    if ("ApplicationExtensions".equals(n.getNodeName())) {
                        byte[] data = (byte[])((IIOMetadataNode)n.getFirstChild()).getUserObject();
                        data[0] = 99;
                    }
                }
                IIOMetadata second = reader.getImageMetadata(1);
                try {
                    reader.getImageMetadata(2);
                    throw new AssertionError("missing frame accepted");
                } catch (IndexOutOfBoundsException expected) {
                    System.out.println("index rejected");
                }
                reader.reset();
                show(stream);
                show(first);
                show(second);
            }
        }
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(localOnly()))) {
            reader.setInput(in);
            show(reader.getStreamMetadata());
            show(reader.getImageMetadata(0));
        }
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(gif()))) {
            reader.setInput(in, true, false);
            IIOMetadata frame = reader.getImageMetadata(1);
            for (String format : new String[]{null, "unknown"}) {
                try {
                    frame.getAsTree(format);
                    throw new AssertionError("invalid format");
                } catch (RuntimeException e) {
                    System.out.println(e.getClass().getName());
                }
            }
            for (int index : new int[]{0, 1, 2, 1}) {
                try {
                    reader.getImageMetadata(index);
                    System.out.println("ok " + reader.getMinIndex());
                } catch (IndexOutOfBoundsException e) {
                    System.out.println("rejected " + reader.getMinIndex());
                }
            }
        }
        reader.dispose();
    }
}
