import java.awt.RenderingHints;
import java.awt.geom.Point2D;
import java.awt.geom.Rectangle2D;
import java.awt.image.*;
import java.util.Arrays;

public class ConvolveOpProbe {
    private static BufferedImage sample(int type) {
        BufferedImage img = new BufferedImage(5, 5, type);
        WritableRaster r = img.getRaster();
        int[] samples = new int[25 * r.getNumBands()];
        for (int i = 0; i < samples.length; i++) samples[i] = (i * 19 + 7) & 255;
        r.setPixels(0, 0, 5, 5, samples);
        return img;
    }

    private static void print(Raster r) {
        System.out.println(r.getMinX() + " " + r.getMinY() + " " + Arrays.toString(
                r.getPixels(r.getMinX(), r.getMinY(), r.getWidth(), r.getHeight(), (int[])null)));
    }

    public static void main(String[] args) throws Exception {
        boolean reference = args.length > 0 && "reference".equals(args[0]);
        Class<?> api = ConvolveOp.class;
        int methods = 0;
        for (java.lang.reflect.Method method : api.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers())) methods++;
        }
        System.out.println("api " + api.getConstructors().length + " " + methods + " "
                + api.getField("EDGE_ZERO_FILL").getInt(null) + " " + api.getField("EDGE_NO_OP").getInt(null));
        RenderingHints hints = new RenderingHints(RenderingHints.KEY_RENDERING,
                RenderingHints.VALUE_RENDER_QUALITY);
        Kernel sharpen = new Kernel(3, 3, new float[]{0,-1,0,-1,5,-1,0,-1,0});
        ConvolveOp op = new ConvolveOp(sharpen, ConvolveOp.EDGE_NO_OP, hints);
        System.out.println(op.getEdgeCondition() + " " + (op.getRenderingHints() == hints)
                + " " + (op.getKernel() != sharpen) + " " + (op.getKernel() != op.getKernel())
                + " " + Arrays.toString(op.getKernel().getKernelData(null)));
        BufferedImage src = sample(BufferedImage.TYPE_BYTE_GRAY);
        BufferedImageOp image = op;
        RasterOp raster = op;
        Rectangle2D bounds = image.getBounds2D(src);
        Point2D q = image.getPoint2D(new Point2D.Double(1.5, -2), null);
        System.out.println(bounds.getWidth() + " " + bounds.getHeight() + " " + q.getX() + " " + q.getY());
        WritableRaster translated = src.getRaster().createWritableTranslatedChild(7, -4);
        bounds = raster.getBounds2D(translated);
        System.out.println(bounds.getX() + " " + bounds.getY());
        print(raster.filter(translated, null));
        WritableRaster dest = raster.createCompatibleDestRaster(src.getRaster()).createWritableTranslatedChild(5, 8);
        System.out.println(raster.filter(src.getRaster(), dest) == dest);
        print(dest);
        for (int width : new int[]{1,2,3,4,5,7}) {
            for (int height : new int[]{1,3}) {
                float[] coefficients = new float[width * height];
                coefficients[0] = 1;
                for (int edge : new int[]{0,1}) {
                    ConvolveOp test = new ConvolveOp(new Kernel(width,height,coefficients),edge,null);
                    System.out.println(width + "x" + height + " " + test.getEdgeCondition());
                    print(test.filter(src, null).getRaster());
                }
            }
        }
        ConvolveOp half = new ConvolveOp(new Kernel(3,3,new float[]{0,0,0,0,0.5f,0,0,0,0}));
        System.out.println(half.getEdgeCondition() + " " + (half.getRenderingHints() == null));
        for (int type : new int[]{1,2,3,4,5,6,7,8,9,10,11,12,13}) {
            BufferedImage input = sample(type);
            BufferedImage filtered = half.filter(input, null);
            System.out.println("type " + type + " -> " + filtered.getType());
            print(filtered.getRaster());
            if (type < 12) {
                BufferedImage out = image.createCompatibleDestImage(input, null);
                System.out.println(image.filter(input, out) == out);
                // JDK-4943139: OpenJDK wraps negative results to unsigned
                // shorts. This sharpen kernel only exceeds the lower bound.
                if (reference && type == BufferedImage.TYPE_USHORT_GRAY) {
                    WritableRaster r = out.getRaster();
                    for (int y = 1; y < 4; y++) {
                        for (int x = 1; x < 4; x++) {
                            int value = 5 * input.getRaster().getSample(x, y, 0)
                                    - input.getRaster().getSample(x - 1, y, 0)
                                    - input.getRaster().getSample(x + 1, y, 0)
                                    - input.getRaster().getSample(x, y - 1, 0)
                                    - input.getRaster().getSample(x, y + 1, 0);
                            r.setSample(x, y, 0, Math.max(0, value));
                        }
                    }
                }
                print(out.getRaster());
            }
        }
        BufferedImage gray = new BufferedImage(5,5,BufferedImage.TYPE_USHORT_GRAY);
        // High unsigned samples and negative coefficients are checked by UnsignedConvolutionProbe.
        gray.getRaster().setPixels(1,1,3,3,new int[]{0,0,0,1,7,31,256,8192,16383});
        for (float factor : new float[]{0.5f, 2f}) {
            ConvolveOp scale = new ConvolveOp(new Kernel(3,3,new float[]{0,0,0,0,factor,0,0,0,0}));
            print(scale.filter(gray,null).getRaster());
            print(scale.filter(gray.getRaster(),null));
        }
        BufferedImage indexed = sample(BufferedImage.TYPE_BYTE_INDEXED);
        System.out.println("indexed destination " + op.createCompatibleDestImage(indexed,null).getType());
        BufferedImage color = sample(BufferedImage.TYPE_INT_RGB);
        for (int type : new int[]{BufferedImage.TYPE_BYTE_BINARY, BufferedImage.TYPE_BYTE_INDEXED}) {
            BufferedImage source = sample(type);
            IndexColorModel model = (IndexColorModel) source.getColorModel();
            Raster child = source.getRaster().createWritableTranslatedChild(-2, 4);
            for (boolean force : new boolean[]{false, true}) {
                BufferedImage result = model.convertToIntDiscrete(child, force);
                System.out.println("expanded " + type + " " + result.getType() + " "
                        + Arrays.toString(result.getRGB(0, 0, 5, 5, null, 0, 5)));
                System.out.println(Arrays.toString((int[]) result.getRaster().getDataElements(0, 0, 5, 1, null)));
            }
            try {
                model.convertToIntDiscrete(color.getRaster(), false);
            } catch (IllegalArgumentException e) {
                System.out.println(e.getMessage());
            }
            BufferedImage clipped = new BufferedImage(3, 6, type);
            print(half.filter(color, clipped).getRaster());
            for (int from : new int[]{1, 2, 13}) {
                BufferedImage output = sample(type);
                System.out.println("palette " + from + " -> " + type + " "
                        + (half.filter(sample(from), output) == output));
                print(output.getRaster());
            }
        }
        for (int i = 0; i < 5; i++) {
            try {
                switch (i) {
                    case 0: image.filter(null, null); break;
                    case 1: image.filter(src, src); break;
                    case 2: raster.filter(translated, translated); break;
                    case 3: raster.filter(translated, color.getRaster()); break;
                    case 4: raster.filter(sample(BufferedImage.TYPE_3BYTE_BGR).getRaster(), null); break;
                }
            } catch (RuntimeException e) {
                System.out.println(e.getClass().getName() + " " + e.getMessage());
            }
        }
    }
}
