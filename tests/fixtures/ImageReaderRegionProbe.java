import java.awt.Point;
import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import java.awt.image.IndexColorModel;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.util.Arrays;
import javax.imageio.*;
import javax.imageio.stream.ImageInputStream;

public class ImageReaderRegionProbe {
    static ImageInputStream input(String format, int w, int h) throws Exception {
        BufferedImage original = new BufferedImage(w, h, BufferedImage.TYPE_INT_RGB);
        for (int y=0; y<h; y++)
            for (int x=0; x<w; x++)
                original.setRGB(x, y, ((x * 21) << 16) | ((y * 19) << 8) | (x + y));
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        if (!ImageIO.write(original, format, out)) throw new AssertionError(format);
        return ImageIO.createImageInputStream(new ByteArrayInputStream(out.toByteArray()));
    }
    static void show(BufferedImage image) {
        int w = image.getWidth(), h = image.getHeight();
        System.out.println(w + "/" + h + "/" + Arrays.hashCode(image.getRGB(0,0,w,h,null,0,w)));
    }
    // The Java 8 BMP reader consumes the pixel stream on each read.
    static void rewindBmp(String format, ImageInputStream in, ImageReader reader) throws Exception {
        if ("BMP".equals(format)) {
            in.seek(0);
            reader.setInput(in);
        }
    }
    static void checkPasses(String format) throws Exception {
        byte[] wbmp = {0, 0, 11, 3, 0x55, 0x40, (byte)0xaa, (byte)0xa0, 0x0f, 0x20};
        int[] expected = null;
        for (int first : new int[]{-1, 0, 1, 7}) {
            ImageReader reader = ImageIO.getImageReadersByFormatName(format).next();
            try (ImageInputStream in = "WBMP".equals(format)
                    ? ImageIO.createImageInputStream(new ByteArrayInputStream(wbmp))
                    : input(format, 11, 9)) {
                reader.setInput(in);
                ImageReadParam param = reader.getDefaultReadParam();
                if (first >= 0) param.setSourceProgressivePasses(first, 1);
                BufferedImage result = reader.read(0, param);
                int[] pixels = result.getRGB(0, 0, result.getWidth(), result.getHeight(),
                        null, 0, result.getWidth());
                if (expected != null && !Arrays.equals(expected, pixels))
                    throw new AssertionError(format + " pass " + first);
                expected = pixels;
                show(result);
            } finally { reader.dispose(); }
        }
    }
    static void test(String format) throws Exception {
        ImageReader reader = ImageIO.getImageReadersByFormatName(format).next();
        System.out.println(reader.getFormatName());
        try (ImageInputStream in = input(format, 11, 9)) {
            ImageReader detected = ImageIO.getImageReaders(in).next();
            System.out.println(detected.getFormatName() + "/" + in.getStreamPosition());
            detected.dispose();
            reader.setInput(in);
            try { reader.setInput("invalid"); throw new AssertionError(); }
            catch (IllegalArgumentException ok) { System.out.println(reader.getInput() == in); }
            System.out.println(reader.getNumImages(false));
            System.out.println(reader.getNumImages(true) + "/" + reader.getWidth(0) + "/" + reader.getHeight(0));
            System.out.println(reader.getNumImages(false));
            ImageReadParam p = reader.getDefaultReadParam();
            p.setSourceRegion(new Rectangle(2, 1, 20, 7));
            p.setSourceSubsampling(2, 3, 1, 1);
            p.setDestinationOffset(new Point(2, 1));
            show(reader.read(0, p));
            BufferedImage dst = new BufferedImage(4, 4, BufferedImage.TYPE_3BYTE_BGR);
            for (int y=0; y<4; y++) for (int x=0; x<4; x++) dst.setRGB(x, y, 0x123456);
            p.setDestination(dst);
            rewindBmp(format, in, reader);
            System.out.println(reader.read(0, p) == dst);
            show(dst);
            rewindBmp(format, in, reader);
            p.setDestinationOffset(new Point(-1, -1));
            show(reader.read(0, p));
            rewindBmp(format, in, reader);
            BufferedImage copy = reader.read(0);
            copy.setRGB(0, 0, 0xffabcdef);
            rewindBmp(format, in, reader);
            show(reader.read(0));
            try { reader.read(1); throw new AssertionError(); }
            catch (IndexOutOfBoundsException ok) { System.out.println("index"); }
            reader.reset();
            System.out.println(reader.getInput() == null);
            in.getStreamPosition();
        }
        try (ImageInputStream in = input(format, 5, 7)) {
            reader.setInput(in, false, true);
            System.out.println(reader.getWidth(0) + "/" + reader.getHeight(0));
            rewindBmp(format, in, reader);
            show(reader.read(0));
            reader.dispose();
            in.getStreamPosition();
        }
    }
    // OpenJDK PNGs with the same two pixels in 8-bit RGB and RGBA.
    static void pngTypes(String encoded) throws Exception {
        byte[] data = java.util.Base64.getDecoder().decode(encoded);
        BufferedImage direct = ImageIO.read(new ByteArrayInputStream(data));
        System.out.print("direct " + direct.getType() + " ");
        show(direct);
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(data))) {
            reader.setInput(in);
            for (int type = 0; type <= 6; type++) {
                ImageReadParam p = reader.getDefaultReadParam();
                if (type != 0) p.setDestinationType(ImageTypeSpecifier.createFromBufferedImageType(type));
                try {
                    BufferedImage result = reader.read(0, p);
                    System.out.print(result.getType() + " ");
                    show(result);
                } catch (IIOException rejected) {
                    System.out.println("unsupported " + type);
                }
            }
            for (int type : new int[]{1, 2, 4, 5, 6, 10}) {
                BufferedImage target = new BufferedImage(2, 1, type);
                target.setRGB(0, 0, 0x50807060);
                ImageReadParam p = reader.getDefaultReadParam();
                p.setDestination(target);
                try {
                    if (reader.read(0, p) != target) throw new AssertionError();
                    System.out.print("existing " + type + " ");
                    show(target);
                } catch (IllegalArgumentException ex) {
                    System.out.println("invalid " + type);
                } catch (IIOException ex) {
                    // JDK-8154352. Compare rejection here, check the exact
                    // exception separately in ImageDestinationErrorProbe.
                    System.out.println("invalid " + type);
                }
            }
            if (data[28] == 1) {
                ImageReadParam p = reader.getDefaultReadParam();
                p.setSourceProgressivePasses(0, 1);
                p.setDestinationType(ImageTypeSpecifier.createFromBufferedImageType(6));
                try {
                    show(reader.read(0, p));
                } catch (IIOException ex) {
                    System.out.println("unsupported partial");
                }
            }
        } finally {
            reader.dispose();
        }
    }
    // OpenJDK grayscale PNGs, including low 16-bit samples lost by RGBA8.
    static void grayPng(String encoded) throws Exception {
        byte[] data = java.util.Base64.getDecoder().decode(encoded);
        BufferedImage direct = ImageIO.read(new ByteArrayInputStream(data));
        System.out.println("gray " + direct.getType());
        show(direct);
        if (direct.getType() == BufferedImage.TYPE_BYTE_BINARY) {
            IndexColorModel palette = (IndexColorModel)direct.getColorModel();
            int[] colors = new int[palette.getMapSize()];
            palette.getRGBs(colors);
            System.out.println(palette.getPixelSize() + "/" + colors.length + "/" + Arrays.hashCode(colors));
            BufferedImage child = direct.getSubimage(1, 0, direct.getWidth() - 1, 2);
            for (int c : new int[]{0xff123456, 0xffff0000, 0xff00ff00, 0xff0000ff, 0xff808080, 0x00ffffff}) {
                child.setRGB(0, 0, c);
                System.out.println(child.getType() + "/" + direct.getRaster().getSample(1, 0, 0) + "/" + direct.getRGB(1, 0));
            }
            child.getRaster().setSample(0, 1, 0, colors.length + 1);
            System.out.println(direct.getRaster().getSample(1, 1, 0));
            child.getRaster().setDataElements(0, 1, new byte[]{-2});
            System.out.println(direct.getRaster().getSample(1, 1, 0) + "/" + child.getRGB(0, 1));
        }
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(data))) {
            reader.setInput(in);
            for (int type : new int[]{0, 1, 5, 10, 11, 12, 13}) {
                ImageReadParam p = reader.getDefaultReadParam();
                if (type != 0) p.setDestinationType(ImageTypeSpecifier.createFromBufferedImageType(type));
                try {
                    BufferedImage image = reader.read(0, p);
                    System.out.print(image.getType() + " ");
                    for (int x = 0; x < image.getWidth(); x++)
                        System.out.print(image.getRaster().getSample(x, 0, 0) + " ");
                    show(image);
                    p.setSourceSubsampling(2, 1, 1, 0);
                    p.setDestinationOffset(new Point(1, 1));
                    show(reader.read(0, p));
                } catch (IIOException rejected) {
                    System.out.println("unsupported " + type);
                }
            }
            for (int type : new int[]{1, 10, 11, 12, 13}) {
                BufferedImage dst = new BufferedImage(9, 4, type);
                ImageReadParam p = reader.getDefaultReadParam();
                p.setDestination(dst);
                p.setDestinationOffset(new Point(1, 1));
                try {
                    if (reader.read(0, p) != dst) throw new AssertionError();
                    for (int x = 0; x < dst.getWidth(); x++)
                        System.out.print(dst.getRaster().getSample(x, 1, 0) + " ");
                    System.out.println();
                } catch (IllegalArgumentException | IIOException bad) {
                    System.out.println("invalid destination " + type);
                }
            }
        } finally { reader.dispose(); }
    }
    static void indexedDestination(String encoded) throws Exception {
        byte[] data = java.util.Base64.getDecoder().decode(encoded);
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(data))) {
            reader.setInput(in);
            for (int type : new int[]{10, 11, 12, 13}) {
                BufferedImage target = new BufferedImage(4, 1, type);
                ImageReadParam p = reader.getDefaultReadParam();
                p.setDestination(target);
                if (reader.read(0, p) != target) throw new AssertionError();
                for (int x = 0; x < 4; x++)
                    System.out.print(target.getRaster().getSample(x, 0, 0) + " ");
                System.out.println();
            }
        } finally { reader.dispose(); }
    }
    public static void main(String[] args) throws Exception {
        ImageIO.setUseCache(false);
        System.out.println(ImageIO.getImageReadersBySuffix("JPG").next().getFormatName());
        System.out.println(ImageIO.getImageReadersByMIMEType("image/png").next().getFormatName());
        System.out.println(ImageIO.getImageReadersByFormatName("not-an-image").hasNext());
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAD0lEQVR4XmMQMglLT3UGAAURAawAq4kYAAAAAElFTkSuQmCC");
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR4XmMQMglrSE91/g8ACtkDK2DWovEAAAAASUVORK5CYII=");
        // RGB with a matched or unused tRNS key, opaque RGBA, and keyed Adam7.
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABnRSTlMAEgA0AFbV7Hr+AAAAD0lEQVR4nGMQMglLT3UGAAURAawjD1WmAAAAAElFTkSuQmCC");
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABnRSTlMAAAABAAKBagyKAAAAD0lEQVR4nGMQMglLT3UGAAURAawjD1WmAAAAAElFTkSuQmCC");
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR4nGMQMgn7n57q/B8ADVQDqn4/GrEAAAAASUVORK5CYII=");
        pngTypes("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAEMR9hLAAAABnRSTlMAEgA0AFbV7Hr+AAAAEElEQVR4nGMQMgljSE91BgAFrgGsy93WdAAAAABJRU5ErkJggg==");
        // Custom two- and eight-bit palettes with transparent and translucent entries.
        indexedDestination("iVBORw0KGgoAAAANSUhEUgAAAAQAAAABAgMAAACEUudeAAAADFBMVEUSRWOZiHf//wDN76uoFzaUAAAABHRSTlMAQP9/kJd6hQAAAApJREFUeJxjkAYAAB0AHI709SEAAAAASUVORK5CYII=");
        indexedDestination("iVBORw0KGgoAAAANSUhEUgAAAAQAAAABCAMAAADO4v//AAAADFBMVEUSRWOZiHf//wDN76uoFzaUAAAABHRSTlMAQP9/kJd6hQAAAA1JREFUeJxjYGBkYgYAAA8AB4SOmW0AAAAASUVORK5CYII=");
        grayPng("iVBORw0KGgoAAAANSUhEUgAAAAcAAAACCAAAAACx9Jm8AAAAEklEQVR4XmNgYJRs+M/4nwEKABtZApqfCjx6AAAAAElFTkSuQmCC");
        grayPng("iVBORw0KGgoAAAANSUhEUgAAAAcAAAACEAAAAADhZEX/AAAAGklEQVR4XmNgYGBgZJBkaGD438D4/z8DKgAAS+0EGfBwUn8AAAAASUVORK5CYII=");
        grayPng("iVBORw0KGgoAAAANSUhEUgAAAAcAAAACAQAAAAC85PvNAAAADElEQVR4XmPIY2AAAAFOAG+xmqnfAAAAAElFTkSuQmCC");
        // Non-byte-aligned rows with every grayscale index and a partial last byte.
        grayPng("iVBORw0KGgoAAAANSUhEUgAAABEAAAACAgAAAADR9HCyAAAAD0lEQVR4nGOQBoIGBjAJAAmIAdmjj5zHAAAAAElFTkSuQmCC");
        grayPng("iVBORw0KGgoAAAANSUhEUgAAABEAAAACBAAAAABetIUSAAAAFUlEQVR4nGNgVHZN71x99n0BA5wFAEjsCGEzYOc4AAAAAElFTkSuQmCC");
        checkPasses("WBMP");
        for (String format : args) {
            test(format);
            if (!"GIF".equals(format)) checkPasses(format);
        }
    }
}
