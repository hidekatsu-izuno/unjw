import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.awt.image.BufferedImage;
import javax.imageio.*;
import javax.imageio.metadata.IIOMetadata;
import javax.imageio.stream.*;

public class ImageGifRewriteProbe {
    static void partial(BufferedImage image, IIOMetadata stream, IIOMetadata frame) throws Exception {
        // Interrupt each extension, the descriptor, its local palette, and the payload.
        for (int limit : new int[]{19, 27, 46, 65, 72, 82, 88}) {
            ImageWriter writer = ImageIO.getImageWritersByFormatName("gif").next();
            try (ImagePartialWriteProbe.Sink out = new ImagePartialWriteProbe.Sink(limit)) {
                writer.setOutput(out);
                try {
                    writer.write(stream, new IIOImage(image, null, frame), null);
                    throw new AssertionError("expected write failure");
                } catch (java.io.IOException ex) {
                    System.out.println("partial " + out.getStreamPosition() + " " + ex.getClass().getName()
                        + " " + ex.getMessage() + " " + (ex == out.failure || ex.getCause() == out.failure));
                }
            } finally {
                writer.dispose();
            }
        }
    }

    static byte[] rewrite(BufferedImage image, IIOMetadata stream, IIOMetadata frame) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        ImageWriter writer = ImageIO.getImageWritersByFormatName("gif").next();
        try (ImageOutputStream out = ImageIO.createImageOutputStream(bytes)) {
            writer.setOutput(out);
            writer.write(stream, new IIOImage(image, null, frame), null);
        } finally {
            writer.dispose();
        }
        return bytes.toByteArray();
    }

    static ImageInputStream input(byte[] bytes) throws Exception {
        return ImageIO.createImageInputStream(new ByteArrayInputStream(bytes));
    }

    static void longComments() throws Exception {
        byte[] source = ImageGifMetadataProbe.gif();
        ByteArrayOutputStream inputBytes = new ByteArrayOutputStream();
        inputBytes.write(source, 0, 19);
        for (int n : new int[]{255, 256, 510}) {
            inputBytes.write(33);
            inputBytes.write(254);
            // Deliberately split differently from the writer's 255-byte blocks.
            for (int i = 0; i < n; i++) {
                if (i % 100 == 0) inputBytes.write(Math.min(n-i, 100));
                inputBytes.write(128 + (i % 128));
            }
            inputBytes.write(0);
        }
        inputBytes.write(source, 19, source.length - 19);
        ImageReader r = ImageIO.getImageReadersByFormatName("gif").next();
        try (ImageInputStream in = input(inputBytes.toByteArray())) {
            r.setInput(in);
            IIOMetadata metadata = r.getImageMetadata(0);
            byte[] data = rewrite(r.read(0), r.getStreamMetadata(), metadata);
            r.reset();
            try (ImageInputStream result = input(data)) {
                r.setInput(result);
                IIOMetadata restored = r.getImageMetadata(0);
                org.w3c.dom.Node root = restored.getAsTree(restored.getNativeMetadataFormatName());
                org.w3c.dom.Node node = root.getLastChild().getFirstChild();
                for (int n : new int[]{255, 256, 510}) {
                    String v = ((javax.imageio.metadata.IIOMetadataNode)node).getAttribute("value");
                    if (v.length() != n) throw new AssertionError(v.length());
                    for (int j = 0; j < n; j++) {
                        if (v.charAt(j) != 128 + j % 128) throw new AssertionError(j);
                    }
                    node = node.getNextSibling();
                }
                System.out.println("long comments " + Integer.toHexString(r.read(0).getRGB(0, 0)));
            }
        } finally {
            r.dispose();
        }
    }

    public static void main(String[] args) throws Exception {
        longComments();
        ImageReader reader = ImageIO.getImageReadersByFormatName("gif").next();
        try (ImageInputStream in = input(ImageGifMetadataProbe.gif())) {
            reader.setInput(in);
            IIOMetadata stream = reader.getStreamMetadata();
            for (int i = 0; i < 2; i++) {
                IIOMetadata frame = reader.getImageMetadata(i);
                BufferedImage image = reader.read(i);
                if (i == 0) partial(image, stream, frame);
                for (int flags = 1; flags <= 3; flags++) {
                    byte[] bytes = rewrite(image, (flags & 1) != 0 ? stream : null,
                        (flags & 2) != 0 ? frame : null);
                    System.out.println("frame=" + i + " flags=" + flags);
                    ImageReader verify = ImageIO.getImageReadersByFormatName("gif").next();
                    try (ImageInputStream round = input(bytes)) {
                        verify.setInput(round);
                        ImageGifMetadataProbe.show(verify.getStreamMetadata());
                        ImageGifMetadataProbe.show(verify.getImageMetadata(0));
                        System.out.println("pixel=" + Integer.toHexString(verify.read(0).getRGB(0,0)));
                    } finally {
                        verify.dispose();
                    }
                }
            }
        } finally {
            reader.dispose();
        }
    }
}
