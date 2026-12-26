import java.awt.color.*;
import java.awt.image.*;
import java.io.*;
import javax.imageio.*;
import javax.imageio.stream.*;

public class ImageJpegCmykIccProbe {
    static void samples(int[] values) {
        for (int v : values) System.out.print(" " + v);
    }
    static void floats(float[] values) {
        for (float f : values) System.out.print(" " + Math.round(f * 255));
    }
    static void rgb(int v) {
        samples(new int[]{v >>> 16 & 255, v >>> 8 & 255, v & 255});
    }
    static void check(BufferedImage img) {
        ICC_ColorSpace space = (ICC_ColorSpace)img.getColorModel().getColorSpace();
        ICC_Profile profile = space.getProfile();
        if (space.getType() != ColorSpace.TYPE_CMYK || space.getNumComponents() != 4
                || profile.getNumComponents() != 4 || profile.getColorSpaceType() != ColorSpace.TYPE_CMYK
                || img.getColorModel().hasAlpha()) throw new AssertionError("CMYK layout");
        ICC_Profile copy = ICC_Profile.getInstance(profile.getData());
        System.out.println("profile " + profile.getProfileClass() + " " + profile.getPCSType()
                + " " + copy.getProfileClass() + " " + copy.getPCSType());
        int[] pixel = img.getRaster().getPixel(0, 0, (int[])null);
        System.out.print("raw");
        samples(pixel);
        System.out.println();
        System.out.print("read");
        rgb(img.getRGB(0, 0));
        rgb(img.getRGB(0, 0, 2, 2, null, 0, 2)[3]);
        rgb(img.getColorModel().getRGB(img.getRaster().getDataElements(0, 0, null)));
        rgb(img.getSubimage(1, 1, 2, 2).getRGB(0, 0));
        float[] ink = new float[4];
        for (int i = 0; i < 4; i++) ink[i] = pixel[i] / 255f;
        floats(space.toRGB(ink));
        floats(space.toCIEXYZ(ink));
        floats(new ICC_ColorSpace(copy).toRGB(ink));
        floats(space.fromCIEXYZ(new float[]{0.18f, 0.23f, 0.35f}));
        System.out.println();
        for (int value : new int[]{0xff125aed, 0xff000000, 0xffffffff, 0xff875125}) {
            img.setRGB(1, 1, value);
            System.out.print("store");
            samples(img.getRaster().getPixel(1, 1, (int[])null));
            byte[] transfer = (byte[])img.getColorModel().getDataElements(value, null);
            for (byte sample : transfer) System.out.print(" " + (sample & 255));
            floats(space.fromRGB(new float[]{(value >>> 16 & 255) / 255f,
                    (value >>> 8 & 255) / 255f, (value & 255) / 255f}));
            System.out.println();
        }
    }
    static void legacy(String name, boolean reference) throws Exception {
        File file = new File(name + ".jpg");
        ICC_ColorSpace space;
        int[] raw = {191, 159, 95, 63};
        if (reference) {
            try {
                ImageIO.read(file);
                throw new AssertionError("expected OpenJDK profile serialization error");
            } catch (IIOException ex) {
                if (!(ex.getCause() instanceof CMMException)) throw ex;
            }
            space = new ICC_ColorSpace(ICC_Profile.getInstance(
                    java.nio.file.Files.readAllBytes(java.nio.file.Paths.get(name + ".icc"))));
        } else {
            BufferedImage image = ImageIO.read(file);
            space = (ICC_ColorSpace)image.getColorModel().getColorSpace();
            raw = image.getRaster().getPixel(0, 0, (int[])null);
            BufferedImage sub = image.getSubimage(1, 1, 2, 2);
            if (sub.getRGB(0, 0) != image.getRGB(0, 0)) throw new AssertionError("subimage");
        }
        System.out.print("raw");
        samples(raw);
        System.out.println();
        float[] rgb = space.toRGB(new float[]{191/255f, 159/255f, 95/255f, 63/255f});
        System.out.print("read");
        floats(rgb);
        if (reference) floats(rgb);
        else rgb(ImageIO.read(file).getRGB(0, 0));
        System.out.println();
        System.out.print("store");
        floats(space.fromRGB(new float[]{18/255f, 90/255f, 237/255f}));
        System.out.println();
    }

    static void partial(BufferedImage image) {
        ICC_ColorSpace space = (ICC_ColorSpace)image.getColorModel().getColorSpace();
        float[] ink = {.1f, .2f, .3f, .4f};
        System.out.print("read");
        rgb(image.getRGB(0, 0));
        floats(space.toRGB(ink));
        System.out.println();
        try {
            float[] xyz = space.toCIEXYZ(ink);
            System.out.print("read");
            floats(xyz);
            System.out.println();
        } catch (CMMException e) {
            System.out.println("forward-CMMException");
        }
        try {
            float[] out = space.fromCIEXYZ(new float[]{.18f, .23f, .35f});
            System.out.print("store");
            floats(out);
            System.out.println();
        } catch (CMMException e) {
            System.out.println("reverse-CMMException");
        }
    }

    public static void main(String[] args) throws Exception {
        ImageIO.setUseCache(false);
        boolean reference = args[0].equals("reference");
        int[] previous = null;
        for (int i = 1; i < args.length; i++) {
            String arg = args[i];
            if (arg.startsWith("legacy")) {
                legacy(arg, reference);
                continue;
            }
            File file = new File(arg);
            BufferedImage decoded = ImageIO.read(file);
            if (arg.startsWith("partial")) {
                partial(decoded);
                continue;
            }
            check(decoded);
            if (arg.startsWith("float")) {
                // Changing only the header preference must not change the
                // perceptual transform, even within the rounding tolerance.
                decoded.setRGB(0, 0, 0xff000000);
                int[] black = decoded.getRaster().getPixel(0, 0, (int[])null);
                if (previous != null && !java.util.Arrays.equals(previous, black))
                    throw new AssertionError("header changed RGB conversion");
                previous = black;
            }
            ImageReader reader = ImageIO.getImageReadersByFormatName("jpeg").next();
            try (ImageInputStream in = ImageIO.createImageInputStream(file)) {
                reader.setInput(in);
                ImageReadParam param = reader.getDefaultReadParam();
                param.setSourceSubsampling(2, 2, 1, 1);
                check(reader.read(0, param));
            } finally { reader.dispose(); }
        }
    }
}
