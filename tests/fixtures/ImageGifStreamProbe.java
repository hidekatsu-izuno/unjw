import java.awt.image.BufferedImage;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;
import java.util.Arrays;

public class ImageGifStreamProbe extends IIOMetadata {
    static final String GIF = "javax_imageio_gif_stream_1.0";
    final int test;
    int calls;

    ImageGifStreamProbe(int test) {
        super(true, test % 2 == 0 ? GIF : null, null,
            test == 7 ? new String[]{GIF} : null, test == 7 ? new String[]{"unused"} : null);
        this.test = test;
    }

    public boolean isReadOnly() { return true; }
    public void reset() {}
    public void mergeTree(String name, Node root) {}

    static IIOMetadataNode add(Node root, String tag, String... pairs) {
        return ImageGifCustomProbe.add(root, tag, pairs);
    }

    public Node getAsTree(String name) {
        if (++calls > 1) throw new AssertionError("duplicate stream tree");
        Node root = new IIOMetadataNode(name);
        if (test == 8 || test == 9) return root;
        boolean nativeTree = GIF.equals(name);
        if (nativeTree) {
            add(root, "Version", "value", "87a");
            add(root, "LogicalScreenDescriptor", "logicalScreenWidth", test == 2 ? "" : test == 10 ? "65535" : "513",
                "logicalScreenHeight", test == 4 ? "65536" : "257", "colorResolution", test == 2 ? "" : test == 12 ? "1" : "6",
                "pixelAspectRatio", "113");
        } else {
            add(add(root, "Document"), "FormatVersion", "value", test == 3 ? "other" : "87a");
            Node d = add(root, "Dimension");
            add(d, "PixelAspectRatio", "value", test == 3 ? "1.0" : test == 5 ? "9.0" : "1.5");
            add(d, "HorizontalScreenSize", "value", "511");
            if (test != 3) add(d, "VerticalScreenSize", "value", "255");
            add(add(root, "Data"), "BitsPerSample", "value", "3");
        }
        if (test == 2 || test == 3) return root;
        Node chroma = nativeTree ? root : add(root, "Chroma");
        Node p = nativeTree ? add(root, "GlobalColorTable", "sizeOfGlobalColorTable", "2",
            "backgroundColorIndex", "1", "sortFlag", "TRUE") : add(chroma, "Palette");
        for (int i = test == 11 ? 2 : test == 13 ? 3 : 1; i >= 0; --i) {
            String v = i == 1 ? "255" : "0";
            add(p, nativeTree ? "ColorTableEntry" : "PaletteEntry",
                "index", ""+i, "red", test == 6 || test == 5 || test == 12 ? v : "128", "green", v, "blue", v);
        }
        if (!nativeTree) add(chroma, "BackgroundIndex", "value", "1");
        return root;
    }

    public static void main(String[] args) throws Exception {
        BufferedImage image = new BufferedImage(4, 2, BufferedImage.TYPE_BYTE_BINARY);
        image.setRGB(1, 0, -1);
        for (int size : new int[]{1, 3}) {
            ImageGifCustomProbe local = new ImageGifCustomProbe(1) {
                public Node getAsTree(String name) {
                    Node root = new IIOMetadataNode(name);
                    Node palette = add(add(root, "Chroma"), "Palette");
                    for (int i = 0; i < size; i++) {
                        add(palette, "PaletteEntry", "index", "" + i, "red", "0", "green", "0", "blue", "0");
                    }
                    return root;
                }
            };
            try {
                ImageGifRewriteProbe.rewrite(image, null, local);
                throw new AssertionError(size);
            } catch (java.io.IOException ex) {
                System.out.println("local " + size + " " + ex.getClass().getName() + " " + ex.getMessage());
            }
        }
        compare(image);
        BufferedImage taller = new BufferedImage(4, 7, BufferedImage.TYPE_BYTE_BINARY);
        taller.setRGB(1, 0, -1);
        compare(taller);
    }

    static void compare(BufferedImage image) throws Exception {
        for (int test = 0; test < 14; test++) {
            for (boolean frame : new boolean[]{false, true}) {
                ImageGifStreamProbe stream = new ImageGifStreamProbe(test);
                byte[] data;
                try {
                    data = ImageGifRewriteProbe.rewrite(image, stream, frame ? new ImageGifCustomProbe(0) : null);
                } catch (java.io.IOException ex) {
                    if (test != 11) throw ex;
                    System.out.println(test + " " + frame + " " + ex.getClass().getName() + " " + ex.getMessage());
                    continue;
                }
                if (stream.calls != 1) throw new AssertionError(test);
                System.out.println(test + " " + frame + " " + Arrays.toString(Arrays.copyOf(data,13)));
                ImageReader r = ImageIO.getImageReadersByFormatName("gif").next();
                try (ImageInputStream in = ImageGifRewriteProbe.input(data)) {
                    r.setInput(in);
                    ImageGifMetadataProbe.walk(r.getStreamMetadata().getAsTree(GIF));
                    ImageGifMetadataProbe.walk(r.getImageMetadata(0).getAsTree("javax_imageio_gif_image_1.0"));
                    BufferedImage restored = r.read(0);
                    System.out.println(Integer.toHexString(restored.getRGB(0,0)) + " "
                        + Integer.toHexString(restored.getRGB(1,0)));
                } finally { r.dispose(); }
            }
        }
    }
}
