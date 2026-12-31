// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.datatransfer.Clipboard;
import java.awt.font.*;
import java.awt.geom.*;
import java.awt.im.InputMethodHighlight;
import java.awt.image.*;
import java.awt.image.renderable.RenderableImage;
import java.text.*;
import java.net.URL;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class DrawingContextTest {
    static class Canvas extends Graphics {
        final Graphics target;
        Canvas(Graphics graphics) { super(); target = graphics; }
        public Graphics create() { return target.create(); }
        public void translate(int x, int y) { target.translate(x, y); }
        public Color getColor() { return target.getColor(); }
        public void setColor(Color value) { target.setColor(value); }
        public void setPaintMode() { target.setPaintMode(); }
        public void setXORMode(Color value) { target.setXORMode(value); }
        public Font getFont() { return target.getFont(); }
        public void setFont(Font value) { target.setFont(value); }
        public FontMetrics getFontMetrics(Font value) { return target.getFontMetrics(value); }
        public Rectangle getClipBounds() { return target.getClipBounds(); }
        public void clipRect(int x, int y, int width, int height) { target.clipRect(x, y, width, height); }
        public void setClip(int x, int y, int width, int height) { target.setClip(x, y, width, height); }
        public Shape getClip() { return target.getClip(); }
        public void setClip(Shape value) { target.setClip(value); }
        public void copyArea(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.copyArea(x, y, width, height, arcWidth, arcHeight);
        }
        public void drawLine(int x1, int y1, int x2, int y2) { target.drawLine(x1, y1, x2, y2); }
        public void fillRect(int x, int y, int width, int height) { target.fillRect(x, y, width, height); }
        public void clearRect(int x, int y, int width, int height) { target.clearRect(x, y, width, height); }
        public void drawRoundRect(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.drawRoundRect(x, y, width, height, arcWidth, arcHeight);
        }
        public void fillRoundRect(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.fillRoundRect(x, y, width, height, arcWidth, arcHeight);
        }
        public void drawOval(int x, int y, int width, int height) { target.drawOval(x, y, width, height); }
        public void fillOval(int x, int y, int width, int height) { target.fillOval(x, y, width, height); }
        public void drawArc(int x, int y, int width, int height, int start, int extent) {
            target.drawArc(x, y, width, height, start, extent);
        }
        public void fillArc(int x, int y, int width, int height, int start, int extent) {
            target.fillArc(x, y, width, height, start, extent);
        }
        public void drawPolyline(int[] xs, int[] ys, int count) { target.drawPolyline(xs, ys, count); }
        public void drawPolygon(int[] xs, int[] ys, int count) { target.drawPolygon(xs, ys, count); }
        public void fillPolygon(int[] xs, int[] ys, int count) { target.fillPolygon(xs, ys, count); }
        public void drawString(String text, int x, int y) { target.drawString(text, x, y); }
        public void drawString(AttributedCharacterIterator text, int x, int y) { target.drawString(text, x, y); }
        public boolean drawImage(Image image, int x, int y, ImageObserver width) {
            return target.drawImage(image, x, y, width);
        }
        public boolean drawImage(Image image, int x, int y, int width, int height, ImageObserver observer) {
            return target.drawImage(image, x, y, width, height, observer);
        }
        public boolean drawImage(Image image, int x, int y, Color width, ImageObserver height) {
            return target.drawImage(image, x, y, width, height);
        }
        public boolean drawImage(Image image, int x, int y, int width, int height, Color background, ImageObserver observer) {
            return target.drawImage(image, x, y, width, height, background, observer);
        }
        public boolean drawImage(Image image, int x1, int y1, int x2, int y2, int sx1, int sy1, int sx2, int sy2, ImageObserver observer) {
            return target.drawImage(image, x1, y1, x2, y2, sx1, sy1, sx2, sy2, observer);
        }
        public boolean drawImage(Image image, int x1, int y1, int x2, int y2, int sx1, int sy1, int sx2, int sy2, Color background, ImageObserver observer) {
            return target.drawImage(image, x1, y1, x2, y2, sx1, sy1, sx2, sy2, background, observer);
        }
        public void dispose() { target.dispose(); }
    }

    static class Surface extends Graphics2D {
        final Graphics2D target;
        Surface(Graphics2D graphics) { super(); target = graphics; }
        public void draw(Shape value) { target.draw(value); }
        public boolean drawImage(Image image, AffineTransform transform, ImageObserver observer) {
            return target.drawImage(image, transform, observer);
        }
        public void drawImage(BufferedImage image, BufferedImageOp operation, int x, int y) {
            target.drawImage(image, operation, x, y);
        }
        public void drawRenderedImage(RenderedImage image, AffineTransform transform) {
            target.drawRenderedImage(image, transform);
        }
        public void drawRenderableImage(RenderableImage image, AffineTransform transform) {
            target.drawRenderableImage(image, transform);
        }
        public void drawString(String text, int x, int y) { target.drawString(text, x, y); }
        public void drawString(String text, float x, float y) { target.drawString(text, x, y); }
        public void drawString(AttributedCharacterIterator text, int x, int y) { target.drawString(text, x, y); }
        public void drawString(AttributedCharacterIterator text, float x, float y) { target.drawString(text, x, y); }
        public void drawGlyphVector(GlyphVector index, float count, float out) {
            target.drawGlyphVector(index, count, out);
        }
        public void fill(Shape value) { target.fill(value); }
        public boolean hit(Rectangle rectangle, Shape shape, boolean stroke) {
            return target.hit(rectangle, shape, stroke);
        }
        public GraphicsConfiguration getDeviceConfiguration() { return target.getDeviceConfiguration(); }
        public void setComposite(Composite value) { target.setComposite(value); }
        public void setPaint(Paint value) { target.setPaint(value); }
        public void setStroke(Stroke value) { target.setStroke(value); }
        public void setRenderingHint(RenderingHints.Key key, Object value) { target.setRenderingHint(key, value); }
        public Object getRenderingHint(RenderingHints.Key value) { return target.getRenderingHint(value); }
        public void setRenderingHints(Map<?, ?> value) { target.setRenderingHints(value); }
        public void addRenderingHints(Map<?, ?> value) { target.addRenderingHints(value); }
        public RenderingHints getRenderingHints() { return target.getRenderingHints(); }
        public void translate(int x, int y) { target.translate(x, y); }
        public void translate(double x, double y) { target.translate(x, y); }
        public void rotate(double value) { target.rotate(value); }
        public void rotate(double angle, double x, double y) { target.rotate(angle, x, y); }
        public void scale(double x, double y) { target.scale(x, y); }
        public void shear(double x, double y) { target.shear(x, y); }
        public void transform(AffineTransform value) { target.transform(value); }
        public void setTransform(AffineTransform value) { target.setTransform(value); }
        public AffineTransform getTransform() { return target.getTransform(); }
        public Paint getPaint() { return target.getPaint(); }
        public Composite getComposite() { return target.getComposite(); }
        public void setBackground(Color value) { target.setBackground(value); }
        public Color getBackground() { return target.getBackground(); }
        public Stroke getStroke() { return target.getStroke(); }
        public void clip(Shape value) { target.clip(value); }
        public FontRenderContext getFontRenderContext() { return target.getFontRenderContext(); }
        public Graphics create() { return target.create(); }
        public Color getColor() { return target.getColor(); }
        public void setColor(Color value) { target.setColor(value); }
        public void setPaintMode() { target.setPaintMode(); }
        public void setXORMode(Color value) { target.setXORMode(value); }
        public Font getFont() { return target.getFont(); }
        public void setFont(Font value) { target.setFont(value); }
        public FontMetrics getFontMetrics(Font value) { return target.getFontMetrics(value); }
        public Rectangle getClipBounds() { return target.getClipBounds(); }
        public void clipRect(int x, int y, int width, int height) { target.clipRect(x, y, width, height); }
        public void setClip(int x, int y, int width, int height) { target.setClip(x, y, width, height); }
        public Shape getClip() { return target.getClip(); }
        public void setClip(Shape value) { target.setClip(value); }
        public void copyArea(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.copyArea(x, y, width, height, arcWidth, arcHeight);
        }
        public void drawLine(int x1, int y1, int x2, int y2) { target.drawLine(x1, y1, x2, y2); }
        public void fillRect(int x, int y, int width, int height) { target.fillRect(x, y, width, height); }
        public void clearRect(int x, int y, int width, int height) { target.clearRect(x, y, width, height); }
        public void drawRoundRect(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.drawRoundRect(x, y, width, height, arcWidth, arcHeight);
        }
        public void fillRoundRect(int x, int y, int width, int height, int arcWidth, int arcHeight) {
            target.fillRoundRect(x, y, width, height, arcWidth, arcHeight);
        }
        public void drawOval(int x, int y, int width, int height) { target.drawOval(x, y, width, height); }
        public void fillOval(int x, int y, int width, int height) { target.fillOval(x, y, width, height); }
        public void drawArc(int x, int y, int width, int height, int start, int extent) {
            target.drawArc(x, y, width, height, start, extent);
        }
        public void fillArc(int x, int y, int width, int height, int start, int extent) {
            target.fillArc(x, y, width, height, start, extent);
        }
        public void drawPolyline(int[] xs, int[] ys, int count) { target.drawPolyline(xs, ys, count); }
        public void drawPolygon(int[] xs, int[] ys, int count) { target.drawPolygon(xs, ys, count); }
        public void fillPolygon(int[] xs, int[] ys, int count) { target.fillPolygon(xs, ys, count); }
        public boolean drawImage(Image image, int x, int y, ImageObserver width) {
            return target.drawImage(image, x, y, width);
        }
        public boolean drawImage(Image image, int x, int y, int width, int height, ImageObserver observer) {
            return target.drawImage(image, x, y, width, height, observer);
        }
        public boolean drawImage(Image image, int x, int y, Color width, ImageObserver height) {
            return target.drawImage(image, x, y, width, height);
        }
        public boolean drawImage(Image image, int x, int y, int width, int height, Color background, ImageObserver observer) {
            return target.drawImage(image, x, y, width, height, background, observer);
        }
        public boolean drawImage(Image image, int x1, int y1, int x2, int y2, int sx1, int sy1, int sx2, int sy2, ImageObserver observer) {
            return target.drawImage(image, x1, y1, x2, y2, sx1, sy1, sx2, sy2, observer);
        }
        public boolean drawImage(Image image, int x1, int y1, int x2, int y2, int sx1, int sy1, int sx2, int sy2, Color background, ImageObserver observer) {
            return target.drawImage(image, x1, y1, x2, y2, sx1, sy1, sx2, sy2, background, observer);
        }
        public void dispose() { target.dispose(); }
    }

    static class Tools extends Toolkit {
        final Toolkit target;
        Tools() { super(); target = Toolkit.getDefaultToolkit(); }
        public Dimension getScreenSize() { return target.getScreenSize(); }
        public int getScreenResolution() { return target.getScreenResolution(); }
        public ColorModel getColorModel() { return target.getColorModel(); }
        public String[] getFontList() { return target.getFontList(); }
        public FontMetrics getFontMetrics(Font value) { return target.getFontMetrics(value); }
        public void sync() { target.sync(); }
        public Image getImage(String value) { return target.getImage(value); }
        public Image getImage(URL value) { return target.getImage(value); }
        public Image createImage(String value) { return target.createImage(value); }
        public Image createImage(URL value) { return target.createImage(value); }
        public boolean prepareImage(Image image, int width, int height, ImageObserver observer) {
            return target.prepareImage(image, width, height, observer);
        }
        public int checkImage(Image image, int width, int height, ImageObserver observer) {
            return target.checkImage(image, width, height, observer);
        }
        public Image createImage(ImageProducer value) { return target.createImage(value); }
        public Image createImage(byte[] data, int offset, int length) {
            return target.createImage(data, offset, length);
        }
        public PrintJob getPrintJob(Frame frame, String title, Properties options) {
            return target.getPrintJob(frame, title, options);
        }
        public void beep() { target.beep(); }
        public Clipboard getSystemClipboard() { return target.getSystemClipboard(); }
        public EventQueue getSystemEventQueueImpl() { return target.getSystemEventQueue(); }
        public boolean isModalityTypeSupported(Dialog.ModalityType value) {
            return target.isModalityTypeSupported(value);
        }
        public boolean isModalExclusionTypeSupported(Dialog.ModalExclusionType value) {
            return target.isModalExclusionTypeSupported(value);
        }
        public Map<TextAttribute, ?> mapInputMethodHighlight(InputMethodHighlight value) {
            return target.mapInputMethodHighlight(value);
        }
    }

    static class Glyphs extends GlyphVector {
        final GlyphVector target;
        Glyphs(GlyphVector source) { super(); target = source; }
        public Font getFont() { return target.getFont(); }
        public FontRenderContext getFontRenderContext() { return target.getFontRenderContext(); }
        public void performDefaultLayout() { target.performDefaultLayout(); }
        public int getNumGlyphs() { return target.getNumGlyphs(); }
        public int getGlyphCode(int value) { return target.getGlyphCode(value); }
        public int[] getGlyphCodes(int index, int count, int[] out) {
            return target.getGlyphCodes(index, count, out);
        }
        public Rectangle2D getLogicalBounds() { return target.getLogicalBounds(); }
        public Rectangle2D getVisualBounds() { return target.getVisualBounds(); }
        public Shape getOutline() { return target.getOutline(); }
        public Shape getOutline(float x, float y) { return target.getOutline(x, y); }
        public Shape getGlyphOutline(int value) { return target.getGlyphOutline(value); }
        public Point2D getGlyphPosition(int value) { return target.getGlyphPosition(value); }
        public void setGlyphPosition(int index, Point2D value) { target.setGlyphPosition(index, value); }
        public AffineTransform getGlyphTransform(int value) { return target.getGlyphTransform(value); }
        public void setGlyphTransform(int index, AffineTransform value) { target.setGlyphTransform(index, value); }
        public float[] getGlyphPositions(int index, int count, float[] out) {
            return target.getGlyphPositions(index, count, out);
        }
        public Shape getGlyphLogicalBounds(int value) { return target.getGlyphLogicalBounds(value); }
        public Shape getGlyphVisualBounds(int value) { return target.getGlyphVisualBounds(value); }
        public GlyphMetrics getGlyphMetrics(int value) { return target.getGlyphMetrics(value); }
        public GlyphJustificationInfo getGlyphJustificationInfo(int value) {
            return target.getGlyphJustificationInfo(value);
        }
        public boolean equals(GlyphVector value) { return target.equals(value); }
    }

    static class Metrics extends LineMetrics {
        final LineMetrics target;
        Metrics(LineMetrics source) { super(); target = source; }
        public int getNumChars() { return target.getNumChars(); }
        public float getAscent() { return target.getAscent(); }
        public float getDescent() { return target.getDescent(); }
        public float getLeading() { return target.getLeading(); }
        public float getHeight() { return target.getHeight(); }
        public int getBaselineIndex() { return target.getBaselineIndex(); }
        public float[] getBaselineOffsets() { return target.getBaselineOffsets(); }
        public float getStrikethroughOffset() { return target.getStrikethroughOffset(); }
        public float getStrikethroughThickness() { return target.getStrikethroughThickness(); }
        public float getUnderlineOffset() { return target.getUnderlineOffset(); }
        public float getUnderlineThickness() { return target.getUnderlineThickness(); }
    }

    static class Position extends LayoutPath {
        final LayoutPath target;
        Position(LayoutPath path) { super(); target = path; }
        public boolean pointToPath(Point2D point, Point2D path) { return target.pointToPath(point, path); }
        public void pathToPoint(Point2D path, boolean before, Point2D point) { target.pathToPoint(path, before, point); }
    }

    static class Context extends FontRenderContext {
        Context() { super(); }
    }

    private final Font font = new Font(Font.DIALOG, Font.PLAIN, 20);
    private final FontRenderContext context = new Context();

    @Test void inheritedClippedCopyCannotPaintOutsideItsLocalRectangle() {
        var image = new BufferedImage(80, 40, BufferedImage.TYPE_INT_ARGB);
        Graphics original = new Canvas(image.getGraphics());
        Graphics copy = original.create(10, 4, 22, 28);
        try {
            copy.setFont(font);
            copy.setColor(Color.RED);
            copy.drawString("MMMM", 0, 20);
            int red = 0;
            for (int y = 0; y < image.getHeight(); y++) {
                for (int x = 0; x < image.getWidth(); x++) {
                    if ((image.getRGB(x, y) >>> 24) == 0) continue;
                    assertTrue(x >= 10 && x < 32 && y >= 4 && y < 32);
                    assertEquals(0xff0000, image.getRGB(x, y) & 0xffffff);
                    red++;
                }
            }
            assertTrue(red > 0);
            assertNull(original.getClip());
        } finally {
            copy.dispose();
            original.dispose();
        }
    }

    @Test void attributedStringUsesItsForegroundWithoutReplacingTheGraphicsPaint() {
        var image = new BufferedImage(80, 40, BufferedImage.TYPE_INT_ARGB);
        Graphics2D graphics = new Surface(image.createGraphics());
        try {
            graphics.setColor(Color.RED);
            graphics.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_OFF);
            var text = new AttributedString("Blue");
            text.addAttribute(TextAttribute.FONT, font);
            text.addAttribute(TextAttribute.FOREGROUND, Color.BLUE);
            graphics.drawString(text.getIterator(), 2, 25);
            var pixels = image.getRGB(0, 0, 80, 40, null, 0, 80);
            assertTrue(Arrays.stream(pixels).anyMatch(rgb -> rgb == Color.BLUE.getRGB()));
            assertFalse(Arrays.stream(pixels).anyMatch(rgb -> rgb == Color.RED.getRGB()));
            assertEquals(Color.RED, graphics.getPaint());
            RenderingHints hints = graphics.getRenderingHints();
            assertTrue(hints.toString().contains(RenderingHints.VALUE_TEXT_ANTIALIAS_OFF.toString()));
        } finally {
            graphics.dispose();
        }
    }

    @Test void toolkitExpandsEncodedDataAndUsesTheSharedEventQueue() throws Exception {
        var image = new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB);
        image.setRGB(1, 1, Color.YELLOW.getRGB());
        var out = new java.io.ByteArrayOutputStream();
        assertTrue(javax.imageio.ImageIO.write(image, "png", out));
        Toolkit tools = new Tools();
        Image decoded = tools.createImage(out.toByteArray());
        var pixels = new int[6];
        var grab = new PixelGrabber(decoded, 0, 0, 3, 2, pixels, 0, 3);
        assertTrue(grab.grabPixels(5000));
        assertEquals(Color.YELLOW.getRGB(), pixels[4]);
        assertSame(Toolkit.getDefaultToolkit().getSystemEventQueue(), tools.getSystemEventQueue());
    }

    @Test void glyphOutlineTracksPositionChangesAndLayoutRestoresOffsets() {
        var glyphs = new Glyphs(font.createGlyphVector(context, "AB"));
        assertEquals(2, glyphs.getNumGlyphs());
        assertArrayEquals(new int[]{0, 1}, glyphs.getGlyphCharIndices(0, 2, null));
        var initial = glyphs.getGlyphPosition(1);
        var bounds = glyphs.getGlyphOutline(1).getBounds2D();
        glyphs.setGlyphPosition(1, new Point2D.Double(initial.getX() + 3, initial.getY() + 5));
        var moved = glyphs.getGlyphOutline(1).getBounds2D();
        assertEquals(bounds.getX() + 3, moved.getX(), 0.01);
        assertEquals(bounds.getY() + 5, moved.getY(), 0.01);
        glyphs.performDefaultLayout();
        assertEquals(initial, glyphs.getGlyphPosition(1));
        var metrics = new Metrics(font.getLineMetrics("AB", context));
        assertEquals(2, metrics.getNumChars());
        assertEquals(metrics.getAscent() + metrics.getDescent() + metrics.getLeading(), metrics.getHeight(), 0.001);
        assertTrue(metrics.getAscent() > 0);
    }

    @Test void rotatedBaselineConvertsOffsetsInBothDirections() {
        var vertical = font.deriveFont(AffineTransform.getQuadrantRotateInstance(1));
        var layout = new TextLayout("vertical", vertical, context);
        var path = new Position(layout.getLayoutPath());
        var screen = new Point2D.Double();
        var recovered = new Point2D.Double();
        path.pathToPoint(new Point2D.Double(8, 3), false, screen);
        assertEquals(-3, screen.x, 0.001);
        assertEquals(8, screen.y, 0.001);
        path.pointToPath(screen, recovered);
        assertEquals(8, recovered.x, 0.001);
        assertEquals(3, recovered.y, 0.001);
    }
}
