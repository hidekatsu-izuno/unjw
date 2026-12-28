import java.awt.*;
import java.awt.geom.AffineTransform;
import java.awt.image.*;
import java.awt.image.renderable.*;
import java.util.Vector;

public class GraphicsImageOpsProbe implements RenderableImage {
    private final BufferedImage source;
    private AffineTransform transform;

    GraphicsImageOpsProbe(BufferedImage source) { this.source = source; }
    public Object getProperty(String n) { return Image.UndefinedProperty; }
    public String[] getPropertyNames() { return null; }
    public Vector<RenderableImage> getSources() { return null; }
    public boolean isDynamic() { return false; }
    public float getWidth() { return source.getWidth(); }
    public float getHeight() { return source.getHeight(); }
    public float getMinX() { return 0; }
    public float getMinY() { return 0; }
    public RenderedImage createRendering(RenderContext context) {
        transform = context.getTransform();
        return source;
    }
    public RenderedImage createDefaultRendering() { throw new AssertionError(); }
    public RenderedImage createScaledRendering(int w, int h, RenderingHints hints) {
        throw new AssertionError();
    }

    static void sample(BufferedImage d) {
        int hash = 1;
        for (int y = 0; y < d.getHeight(); y++) {
            for (int x = 0; x < d.getWidth(); x++) {
                hash = 31 * hash + d.getRGB(x, y);
                d.setRGB(x, y, 0);
            }
        }
        System.out.println(hash);
    }

    public static void main(String[] args) {
        BufferedImage src = new BufferedImage(3, 2, BufferedImage.TYPE_INT_ARGB);
        src.setRGB(0, 0, 3, 2, new int[]{0xff0000ff, 0xff00ff00, 0xffff0000,
                0xffff00ff, 0x800000ff, 0}, 0, 3);
        BufferedImage dst = new BufferedImage(15, 12, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = dst.createGraphics();
        g.translate(2, 1);
        g.setClip(-2, -1, 14, 11);
        AffineTransform saved = g.getTransform();
        AffineTransform scale = AffineTransform.getScaleInstance(2, 3);
        if (!g.drawImage(src, scale, null)) throw new AssertionError();
        sample(dst);
        if (!g.drawImage(src, (AffineTransform)null, null)) throw new AssertionError();
        sample(dst);
        g.drawImage(src, (BufferedImageOp)null, 1, 1);
        sample(dst);
        g.drawImage(src, new RescaleOp(1f, -3f, null), 1, 1);
        sample(dst);
        AffineTransform tx = AffineTransform.getTranslateInstance(-1, 1);
        tx.scale(2, 2);
        g.drawImage(src, new AffineTransformOp(tx, AffineTransformOp.TYPE_NEAREST_NEIGHBOR), 1, 1);
        sample(dst);
        g.drawRenderedImage(src, scale);
        sample(dst);
        g.drawRenderedImage(new ImageRenderedProbe(BufferedImage.TYPE_INT_ARGB, 2, 3),
                AffineTransform.getTranslateInstance(1, -2));
        sample(dst);
        GraphicsImageOpsProbe renderable = new GraphicsImageOpsProbe(src);
        g.drawRenderableImage(renderable, scale);
        sample(dst);
        AffineTransform expected = AffineTransform.getScaleInstance(2, 3);
        if (!expected.equals(scale)) throw new AssertionError();
        // JDK-8399252. The image transform must run before the graphics transform.
        boolean reference = args.length == 1 && "reference".equals(args[0]);
        if (reference) expected = new AffineTransform(2, 0, 0, 3, 4, 3);
        else expected = new AffineTransform(2, 0, 0, 3, 2, 1);
        if (!expected.equals(renderable.transform)) throw new AssertionError(renderable.transform);
        if (!reference) {
            g.scale(0, 2);
            AffineTransform singular = g.getTransform();
            expected = new AffineTransform(0, 0, 0, 6, 2, 1);
            g.drawRenderableImage(renderable, scale);
            if (!expected.equals(renderable.transform) || !singular.equals(g.getTransform()))
                throw new AssertionError("singular transform");
            g.setTransform(saved);
        }
        g.drawRenderedImage(null, null);
        g.drawRenderableImage(null, null);
        g.drawImage(null, (BufferedImageOp)null, 0, 0);
        if (!g.drawImage(null, scale, null) || !saved.equals(g.getTransform()))
            throw new AssertionError();
        sample(dst);
        g.dispose();
    }
}
