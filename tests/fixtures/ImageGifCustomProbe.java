import java.awt.image.BufferedImage;
import java.util.Arrays;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.stream.ImageInputStream;
import org.w3c.dom.Node;

public class ImageGifCustomProbe extends IIOMetadata {
    static final String GIF = "javax_imageio_gif_image_1.0";
    final int test;
    int calls;

    ImageGifCustomProbe(int test) {
        super(true, (test & 1) == 0 ? GIF : null, null, null, null);
        this.test = test;
    }
    public boolean isReadOnly() { return true; }
    public void reset() {}
    public void mergeTree(String name, Node tree) {}

    static IIOMetadataNode add(Node parent, String name, String... pairs) {
        IIOMetadataNode n = new IIOMetadataNode(name);
        for (int i = 0; i < pairs.length; i += 2) n.setAttribute(pairs[i], pairs[i+1]);
        parent.appendChild(n);
        return n;
    }

    public Node getAsTree(String name) {
        if (++calls != 1) throw new AssertionError("tree requested twice");
        IIOMetadataNode root = new IIOMetadataNode(name);
        boolean nativeTree = GIF.equals(name);
        if (nativeTree) {
            add(root, "ImageDescriptor", "imageLeftPosition", "5", "imageTopPosition", "7",
                "imageWidth", "4", "imageHeight", "2", "interlaceFlag", "FALSE");
            add(root, "GraphicControlExtension", "disposalMethod", "restoreToBackgroundColor",
                "userInputFlag", "TRUE", "transparentColorFlag", "TRUE", "delayTime", "513",
                "transparentColorIndex", "1");
        }
        if (test != 2 && test != 3) {
            Node p = nativeTree ? add(root, "LocalColorTable", "sizeOfLocalColorTable", "2", "sortFlag", "FALSE")
                : add(add(root, "Chroma"), "Palette");
            for (int index : new int[]{1, 0}) {
                add(p, nativeTree ? "ColorTableEntry" : "PaletteEntry",
                    "index", "" + index, "red", index == 1 ? "128" : "23",
                    "green", "117", "blue", test >= 4 && index == 0 ? "256" : "220");
            }
        }
        char[] chars = new char[510];
        Arrays.fill(chars, 'z');
        if (nativeTree) {
            add(root, "PlainTextExtension", "textGridLeft", "1", "textGridTop", "2",
                "textGridWidth", "12", "textGridHeight", "13", "characterCellWidth", "3",
                "characterCellHeight", "4", "textForegroundColor", "1", "textBackgroundColor", "0",
                "text", "caf\u00e9");
            add(add(root, "ApplicationExtensions"), "ApplicationExtension",
                "applicationID", "EXAMPLE1", "authenticationCode", "123")
                .setUserObject(new byte[]{1, 0, -1, 37});
            Node comments = add(root, "CommentExtensions");
            add(comments, "CommentExtension", "value", "caf\u00e9\u2603");
            add(comments, "CommentExtension", "value", new String(chars));
        } else {
            add(add(root, "Transparency"), "TransparentIndex", "value", "1");
            Node text = add(root, "Text");
            add(text, "TextEntry", "value", "caf\u00e9\u2603", "encoding", "UTF-8");
            add(text, "TextEntry", "value", "skip", "compression", "zip");
            add(text, "TextEntry", "value", "skip", "encoding", "unknown");
            add(text, "TextEntry", "value", new String(chars));
        }
        return root;
    }

    public static void main(String[] args) throws Exception {
        for (int test = 0; test < 6; test++) {
            BufferedImage image = new BufferedImage(4, 2, BufferedImage.TYPE_BYTE_BINARY);
            image.setRGB(1, 0, -1);
            byte[] data = ImageGifRewriteProbe.rewrite(image, null, new ImageGifCustomProbe(test));
            ImageReader reader = ImageIO.getImageReadersByFormatName("gif").next();
            try (ImageInputStream in = ImageGifRewriteProbe.input(data)) {
                reader.setInput(in);
                IIOMetadata m = reader.getImageMetadata(0);
                ImageGifMetadataProbe.walk(m.getAsTree(GIF));
                BufferedImage restored = reader.read(0);
                System.out.println(test + " " + Integer.toHexString(restored.getRGB(0,0))
                    + " " + Integer.toHexString(restored.getRGB(1,0)));
            } finally {
                reader.dispose();
            }
        }
    }
}
