import java.awt.image.*;
import java.io.*;
import java.util.Base64;
import javax.imageio.*;
import javax.imageio.stream.ImageInputStream;

public class ImageGrayKeyProbe {
    // Eight samples in one row, at depths 1, 2, 4, 8 and 16, then Adam7.
    // Each tRNS key is floor(maxSample / 2).
    static final String[] PNG = {
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABAQAAAADLe9LuAAAAAnRSTlMAAHaTzTgAAAAKSURBVHicYwgGAABVAFRUXdigAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABAgAAAACM26g+AAAAAnRSTlMAAQGU/a4AAAALSURBVHicYxAXBwAASAAvgC4aAAAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABBAAAAAADm12eAAAAAnRSTlMAB+j3WJsAAAANSURBVHicY2CsZ5cHAAGzAKcLxmvwAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABCAAAAADGa7CfAAAAAnRSTlMAf7YpoZUAAAARSURBVHicY2BgrP/PUM/4HwAKgwL/NskCwQAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABEAAAAACW+2zcAAAAAnRSTlN///M2R4wAAAAYSURBVHicBcEBAQAACMMgntzoE2BXcVk9LukG+6o8b/4AAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABAQAAAAG8fOJ4AAAAAnRSTlMAAHaTzTgAAAAOSURBVHicY2AAAgeGCwABmAERSvQtTgAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABAgAAAAH73JioAAAAAnRSTlMAAQGU/a4AAAAOSURBVHicY2AAggCGcgABbwDIXNZGdQAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABBAAAAAF0nG0IAAAAAnRSTlMAB+j3WJsAAAAPSURBVHicY2AAgkIG+XoAAooBEG7HZtcAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABCAAAAAGxbIAJAAAAAnRSTlMAf7YpoZUAAAASSURBVHicY2AAgnpGBsb/9f8BCIkC/3JakMAAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABEAAAAAHh/FxKAAAAAnRSTlN///M2R4wAAAAZSURBVHicY2AAg/r/DIwMDIz//9f///8fACV3BvtDu/qzAAAAAElFTkSuQmCC",
        // Explicit gray and alpha samples at 8 and 16 bits.
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABCAQAAABJCSfIAAAAGUlEQVR4nGNg+M/4L2V2fUN9w+yUf4z/GQBDzAf5P8tJnwAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAgAAAABEAQAAAAZmfuLAAAAJUlEQVR4nGNgYPj/n4Hx/z+GlP+zGer/NwARA5CVAhRhBMowAAAHJg/xoM5jcAAAAABJRU5ErkJggg==",
    };

    static void show(BufferedImage image) {
        Raster r = image.getRaster();
        System.out.print(image.getType() + "/" + r.getNumBands() + "/" + image.getColorModel().getPixelSize());
        for (int x = 0; x < image.getWidth(); x++) {
            System.out.print(" " + Integer.toHexString(image.getRGB(x, 0)));
            for (int b = 0; b < r.getNumBands(); b++) System.out.print(":" + r.getSample(x, 0, b));
        }
        System.out.println();
    }

    static void roundTrip(BufferedImage image) throws Exception {
        ColorModel model = image.getColorModel();
        WritableRaster raster = image.getRaster();
        System.out.println(model.getNumComponents() + "/" + model.getNumColorComponents()
                + "/" + model.hasAlpha() + "/" + model.getTransferType() + "/" + image.getTransparency());
        for (int x = 0; x < 4; x++) {
            Object pixel = raster.getDataElements(x, 0, null);
            if (model.getRGB(pixel) != image.getRGB(x, 0)) throw new AssertionError("transfer");
            raster.setDataElements(7 - x, 0, pixel);
        }
        image.setRGB(0, 0, 0x8100ff00);
        raster.setDataElements(1, 0, model.getDataElements(0x7fff0000, null));
        raster.setSample(2, 0, 1, 101);
        show(image);
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        if (!ImageIO.write(image.getSubimage(1, 0, 6, 1), "png", output))
            throw new AssertionError("write");
        byte[] encoded = output.toByteArray();
        System.out.println(encoded[24] + "/" + encoded[25]);
        show(ImageIO.read(new ByteArrayInputStream(encoded)));
    }

    public static void main(String[] args) throws Exception {
        ImageIO.setUseCache(false);
        for (String png : PNG) {
            byte[] data = Base64.getDecoder().decode(png);
            BufferedImage direct = ImageIO.read(new ByteArrayInputStream(data));
            show(direct);
            ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
            try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(data))) {
                reader.setInput(in);
                for (int type : new int[]{0, 10, 11, 12, 13, 5, 6}) {
                    for (boolean existing : new boolean[]{false, true}) {
                        if (type == 0 && existing) continue;
                        ImageReadParam p = reader.getDefaultReadParam();
                        if (type != 0) {
                            if (existing) p.setDestination(new BufferedImage(8, 1, type));
                            else p.setDestinationType(ImageTypeSpecifier.createFromBufferedImageType(type));
                        }
                        System.out.print(type + " " + existing + " ");
                        try { show(reader.read(0, p)); }
                        catch (IIOException e) { System.out.println(existing ? "invalid" : "unsupported"); }
                        catch (IllegalArgumentException e) { System.out.println("invalid"); }
                    }
                }
                ImageReadParam partial = reader.getDefaultReadParam();
                partial.setSourceSubsampling(2, 1, 0, 0);
                partial.setDestinationOffset(new java.awt.Point(1, 0));
                if (data[28] == 1) partial.setSourceProgressivePasses(0, 3);
                show(reader.read(0, partial));
                if (direct.getRaster().getNumBands() == 2) {
                    for (int i = PNG.length - 2; i < PNG.length; i++) {
                        byte[] dest = Base64.getDecoder().decode(PNG[i]);
                        BufferedImage target = ImageIO.read(new ByteArrayInputStream(dest));
                        ImageReadParam write = reader.getDefaultReadParam();
                        write.setDestination(target);
                        if (data[28] == 1) write.setSourceProgressivePasses(0, 4);
                        if (reader.read(0, write) != target) throw new AssertionError("destination");
                        show(target);
                    }
                }
            } finally { reader.dispose(); }
            if (direct.getRaster().getNumBands() == 2) roundTrip(direct);
        }
    }
}
