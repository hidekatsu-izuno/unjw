package demo;

import java.awt.*;
import java.awt.event.*;
import java.awt.image.*;
import java.awt.font.*;
import java.awt.geom.PathIterator;
import java.io.*;
import java.text.AttributedString;

public class BrowserPaintWheel {
    private int badge = 1; // 1=red, 2=blue, 0=transparent
    private int wheelCount;
    private int stage;
    private Graphics direct;
    private final Label status = new Label("Waiting");

    private static BufferedImage swatch;

    // Exercise the same raster and font APIs in CLI and Web AWT builds.
    private static void checkComponentPainting() {
        Panel panel = new Panel(null);
        panel.setSize(16, 16);
        Canvas canvas = new Canvas() {
            public void paint(Graphics g) { g.fillRect(-1, -1, 10, 10); }
            public void print(Graphics g) { g.setColor(Color.BLUE); paint(g); }
        };
        canvas.setBounds(4, 5, 6, 7);
        canvas.setForeground(Color.RED);
        panel.add(canvas);
        if (canvas.createImage(2, 3) != null || canvas.createVolatileImage(2, 3) != null)
            throw new AssertionError("undisplayable canvas");
        panel.addNotify();
        if (canvas.getColorModel() == null) throw new AssertionError("color model");
        Image copy = canvas.createImage(2, 3);
        VolatileImage buffer = canvas.createVolatileImage(4, 5);
        // JDK-8137047: the component overload must honor required capabilities.
        try {
            VolatileImage software = canvas.createVolatileImage(4, 5, new ImageCapabilities(false));
            if ((software == null) != GraphicsEnvironment.isHeadless())
                throw new AssertionError("software image");
            if (software != null) software.flush();
        } catch (AWTException unexpected) {
            throw new AssertionError(unexpected);
        }
        try {
            VolatileImage accelerated = canvas.createVolatileImage(4, 5, new ImageCapabilities(true));
            if (accelerated != null || !GraphicsEnvironment.isHeadless())
                throw new AssertionError("unsupported acceleration");
        } catch (AWTException expected) {
            if (GraphicsEnvironment.isHeadless()) throw new AssertionError(expected);
        }
        if (GraphicsEnvironment.isHeadless()) {
            if (copy != null || buffer != null) throw new AssertionError("headless surface");
        } else {
            if (copy.getWidth(null) != 2 || copy.getHeight(null) != 3 ||
                    buffer.getWidth() != 4 || buffer.getHeight() != 5)
                throw new AssertionError("offscreen dimensions");
            Graphics pen = copy.getGraphics();
            pen.setColor(Color.RED);
            pen.fillRect(0, 0, 2, 3);
            pen.dispose();
            pen = buffer.getGraphics();
            pen.drawImage(copy, 1, 1, null);
            pen.dispose();
            if (buffer.getSnapshot().getRGB(2, 3) != Color.RED.getRGB())
                throw new AssertionError("offscreen copy");
        }
        BufferedImage image = new BufferedImage(16, 16, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        panel.paintComponents(g);
        if (image.getRGB(4, 5) != Color.RED.getRGB() || image.getRGB(3, 5) != 0 ||
                image.getRGB(10, 9) != 0) throw new AssertionError("component paint");
        panel.printAll(g);
        if (image.getRGB(4, 5) != Color.BLUE.getRGB()) throw new AssertionError("component print");
        g.dispose();
        panel.removeNotify();
    }

    private static void checkAnimatedImage() {
        int[] rgba = {Color.RED.getRGB(), Color.GREEN.getRGB()};
        java.util.Hashtable<String, Object> properties = new java.util.Hashtable<>();
        Object token = new Object();
        properties.put("token", token);
        MemoryImageSource source = new MemoryImageSource(2, 1, rgba, 0, 2, properties);
        source.setAnimated(true);
        Image scaled = Toolkit.getDefaultToolkit().createImage(source).getScaledInstance(4, 2, Image.SCALE_FAST);
        BufferedImage out = new BufferedImage(4, 2, BufferedImage.TYPE_INT_ARGB);
        Graphics g = out.getGraphics();
        int[] repaints = {0};
        Canvas observer = new Canvas() {
            public void repaint(long delay, int x, int y, int w, int h) {
                repaints[0]++;
                g.drawImage(scaled, 0, 0, this);
            }
        };
        g.drawImage(scaled, 0, 0, observer);
        if (out.getRGB(3, 1) != Color.GREEN.getRGB()) throw new AssertionError("initial frame");
        if (scaled.getProperty("token", null) != token || !"4x2".equals(scaled.getProperty("rescale", null))
                || scaled.getProperty("missing", null) != Image.UndefinedProperty)
            throw new AssertionError("filtered properties");
        rgba[0] = rgba[1] = Color.BLUE.getRGB();
        source.newPixels(1, 0, 1, 1);
        if (repaints[0] != 1) throw new AssertionError("frame repaint");
        source.newPixels(1, 0, 1, 1);
        if (repaints[0] != 2) throw new AssertionError("duplicate repaint");
        if (out.getRGB(0, 0) != Color.RED.getRGB() || out.getRGB(3, 1) != Color.BLUE.getRGB())
            throw new AssertionError("partial update");
        scaled.flush();
        g.drawImage(scaled, 0, 0, null);
        if (out.getRGB(0, 0) != Color.BLUE.getRGB()) throw new AssertionError("flushed frame");
        source.setAnimated(false);
        g.dispose();
    }

    private static void checkFirstFrame() {
        Toolkit tk = Toolkit.getDefaultToolkit();
        int[] pixels = {Color.RED.getRGB(), Color.GREEN.getRGB()};
        Image image = tk.createImage(new MemoryImageSource(2, 1, pixels, 0, 2));
        BufferedImage target = new BufferedImage(2, 1, BufferedImage.TYPE_INT_ARGB);
        Graphics g = target.getGraphics();
        tk.prepareImage(image, -1, -1, (img, flags, x, y, w, h) -> {
            int state = tk.checkImage(img, -1, -1, null);
            if (img.getWidth(null) != 2 || img.getHeight(null) != 1 || (state & 3) != 3)
                throw new AssertionError("dimensions during production");
            if (flags == ImageObserver.SOMEBITS && (g.drawImage(img, 0, 0, null)
                    || target.getRGB(0, 0) != 0)) throw new AssertionError("premature pixels");
            if (flags == ImageObserver.ALLBITS && (state != 39 || !g.drawImage(img, 0, 0, null)))
                throw new AssertionError("first complete frame");
            return true;
        });
        g.dispose();
        if (target.getRGB(1, 0) != Color.GREEN.getRGB()) throw new AssertionError("observer draw");
    }

    private static void checkDecodedImage() throws java.io.IOException {
        BufferedImage raster = new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB);
        raster.setRGB(2, 1, Color.RED.getRGB());
        java.io.ByteArrayOutputStream png = new java.io.ByteArrayOutputStream();
        if (!javax.imageio.ImageIO.write(raster, "png", png)) throw new AssertionError("encode");
        Toolkit tk = Toolkit.getDefaultToolkit();
        byte[] data = png.toByteArray();
        Image source = tk.createImage(data);
        BufferedImage out = new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB);
        Graphics g = out.getGraphics();
        int[] received = {0};
        g.drawImage(source, 0, 0, (img, flags, x, y, width, height) -> {
            if (img != source || width != 3 || img.getHeight(null) != 2)
                throw new AssertionError("decoded image dimensions");
            if (flags == ImageObserver.SOMEBITS && (y != received[0]-1 || height != 1))
                throw new AssertionError("scanline notification");
            received[0]++;
            return true;
        });
        g.dispose();
        if (received[0] != 4 || out.getRGB(2, 1) != Color.RED.getRGB())
            throw new AssertionError("decoded image draw");
        if (source.getProperty("missing", null) != Image.UndefinedProperty)
            throw new AssertionError("decoded properties");
        byte signature = data[0];
        data[0] = 0;
        if (!tk.prepareImage(source, -1, -1, null)) throw new AssertionError("cached image");
        source.flush();
        if (tk.prepareImage(source, -1, -1, null)) throw new AssertionError("stale pixels");
        data[0] = signature;
        source.flush();
        if (!tk.prepareImage(source, -1, -1, null) || source.getWidth(null) != 3)
            throw new AssertionError("reload after failure");
        Image broken = tk.createImage(new byte[]{1, 2, 3});
        int[] failure = {0};
        tk.prepareImage(broken, -1, -1, (img, flags, x, y, w, h) -> {
            failure[0] = flags;
            return false;
        });
        if (failure[0] != ImageObserver.ERROR) throw new AssertionError("decode error");
    }

    private static void checkPolygon() throws IOException, ClassNotFoundException {
        Polygon triangle = new Polygon(new int[]{0, 4, 0}, new int[]{0, 0, 12}, 3);
        triangle.getBounds();
        triangle.xpoints[1] = 12;
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(triangle);
            out.writeObject(triangle.xpoints);
        }
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            Polygon p = (Polygon) in.readObject();
            if (p.xpoints != in.readObject() || p.contains(6, 2))
                throw new AssertionError("polygon stream");
            p.invalidate();
            PathIterator it = p.getPathIterator(null);
            p.translate(1, 2);
            double[] xy = new double[2];
            if (!p.contains(7, 4) || it.currentSegment(xy) != PathIterator.SEG_MOVETO
                    || xy[0] != 1 || xy[1] != 2)
                throw new AssertionError("polygon geometry");
            BufferedImage image = new BufferedImage(16, 16, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = image.createGraphics();
            g.setColor(Color.RED);
            g.fill(p);
            g.dispose();
            if (image.getRGB(7, 4) != Color.RED.getRGB() || image.getRGB(14, 14) != 0)
                throw new AssertionError("polygon fill");
        }
    }

    public static void main(String[] args) throws Exception {
        checkPolygon();
        checkFirstFrame();
        checkDecodedImage();
        checkAnimatedImage();
        checkComponentPainting();
        Canvas target = new Canvas();
        Toolkit toolkit = Toolkit.getDefaultToolkit();
        Font font = Font.decode("Dialog-PLAIN-14");
        Rectangle region = new Rectangle(new Point(2, 3), new Dimension(4, 4));
        region.grow(1, 2);
        region.translate(1, -1);
        if (!region.equals(new Rectangle(2, 0, 6, 8)) ||
                !region.contains(new Point(3, 3)) ||
                !font.getFamily().equals("Dialog") || font.canDisplayUpTo("Test") != -1 ||
                font.deriveFont(Font.BOLD).getSize() != 14) throw new AssertionError();
        if (target.getToolkit() != toolkit || target.getFontMetrics(font).stringWidth("Test") <= 0)
            throw new AssertionError();
        swatch = new BufferedImage(9, 11, BufferedImage.TYPE_INT_ARGB);
        float[] stops = {0, .5f, 1};
        Color[] colors = {Color.RED, Color.GREEN, Color.BLUE};
        sample(new LinearGradientPaint(0, 0, 8, 0, stops, colors,
                MultipleGradientPaint.CycleMethod.REFLECT), 0);
        sample(new RadialGradientPaint(4, 0, 4, stops, colors), 1);
        Graphics2D pen = swatch.createGraphics();
        pen.setStroke(new BasicStroke(2, BasicStroke.CAP_BUTT, BasicStroke.JOIN_MITER));
        if (font.getStringBounds("Test", pen.getFontRenderContext()).getWidth() <= 0)
            throw new AssertionError();
        checkTextRuns(font, pen.getFontRenderContext());
        pen.setColor(Color.getHSBColor(5f / 6, 1, 1));
        pen.drawLine(0, 3, 9, 3);
        pen.setColor(Color.BLUE);
        pen.fillRect(0, 4, 9, 1);
        pen.setComposite(AlphaComposite.SrcOver.derive(.5f));
        pen.setColor(Color.RED);
        pen.fillRect(0, 4, 9, 1);
        pen.setComposite(AlphaComposite.Clear);
        pen.fillRect(0, 4, 1, 1);
        pen.setComposite(AlphaComposite.Src.derive(0f));
        pen.fillRect(1, 4, 1, 1);
        pen.setPaintMode();
        Polygon box = new Polygon(new int[]{0, 4, 4, 0}, new int[]{5, 5, 9, 9}, 4);
        if (!pen.hit(new Rectangle(1, 6, 1, 1), box, false) ||
                !pen.hit(new Rectangle(4, 6, 1, 1), box, true)) throw new AssertionError();
        pen.setColor(Color.GREEN);
        pen.fillPolygon(box);
        pen.setStroke(new BasicStroke());
        pen.setColor(Color.BLUE);
        pen.drawPolygon(box);
        pen.setColor(new Color(70, 70, 70));
        pen.fill3DRect(5, 5, 4, 4, true);
        BufferedImage strip = new BufferedImage(4, 1, BufferedImage.TYPE_INT_ARGB);
        if (strip.getAccelerationPriority() != 0.5f) throw new AssertionError();
        strip.setAccelerationPriority(0.25f);
        Graphics2D test = strip.createGraphics();
        test.setColor(Color.RED);
        test.fillRect(0, 0, 1, 1);
        test.copyArea(0, 0, 1, 1, 1, 0);
        test.setXORMode(Color.GREEN);
        test.fillRect(1, 0, 1, 1);
        test.dispose();
        if (strip.getAccelerationPriority() != 0.25f || strip.getRGB(1, 0) != Color.GREEN.getRGB())
            throw new AssertionError();
        strip.setRGB(0, 0, Color.GREEN.getRGB());
        strip.setRGB(1, 0, Color.RED.getRGB());
        strip.setRGB(2, 0, 0x80ff0000);
        if (!pen.drawImage(strip, 0, 9, 9, 11, 4, 0, 1, 1, Color.BLUE, null))
            throw new AssertionError();
        pen.dispose();
        MediaTracker tracker = new MediaTracker(target);
        tracker.addImage(swatch, 1);
        if (!tracker.checkAll(true) || tracker.isErrorAny() ||
                swatch.getRGB(1, 9) != Color.BLUE.getRGB() ||
                swatch.getRGB(4, 10) != 0xff80007f ||
                swatch.getRGB(7, 10) != Color.RED.getRGB() ||
                swatch.getRGB(2, 7) != Color.GREEN.getRGB() ||
                swatch.getRGB(0, 5) != Color.BLUE.getRGB() ||
                swatch.getRGB(0, 7) != Color.BLUE.getRGB() ||
                swatch.getRGB(5, 6) != 0xff646464 ||
                swatch.getRGB(1, 4) != 0x00ff0000 ||
                swatch.getRGB(4, 4) != 0xff80007f || swatch.getRGB(0, 4) != 0 ||
                swatch.getRGB(4, 2) != Color.MAGENTA.getRGB() ||
                swatch.getRGB(4, 3) != Color.MAGENTA.getRGB() ||
                swatch.getRGB(4, 0) != Color.GREEN.getRGB() ||
                swatch.getRGB(4, 1) != Color.RED.getRGB()) throw new AssertionError();
        if (GraphicsEnvironment.isHeadless()) {
            if (toolkit.isAlwaysOnTopSupported()) throw new AssertionError();
            try {
                toolkit.isFrameStateSupported(Frame.ICONIFIED);
                throw new AssertionError();
            } catch (HeadlessException expected) {}
            try {
                toolkit.getScreenSize();
                throw new AssertionError();
            } catch (HeadlessException expected) {
                System.out.println("headless swatch");
            }
            return;
        }
        if (!toolkit.isAlwaysOnTopSupported() || toolkit.isFrameStateSupported(-1) ||
                toolkit.isFrameStateSupported(8)) throw new AssertionError();
        for (int i = 0; i < 8; i++)
            if (!toolkit.isFrameStateSupported(i)) throw new AssertionError();
        if (toolkit.getScreenResolution() != 96 || toolkit.getColorModel() != ColorModel.getRGBdefault())
            throw new AssertionError();
        new BrowserPaintWheel().open();
    }

    private static void checkTextRuns(Font font, FontRenderContext context) {
        Font plain = new Font("SansSerif", Font.PLAIN, 36);
        LineMetrics one = plain.getLineMetrics("A", context);
        LineMetrics many = plain.getLineMetrics("Many", context);
        if (!one.equals(many) || one.hashCode() != many.hashCode() ||
                one.equals(font.getLineMetrics("A", context)))
            throw new AssertionError("line metrics");
        java.util.Map<TextAttribute,Object> features = new java.util.HashMap<>();
        features.put(TextAttribute.KERNING, TextAttribute.KERNING_ON);
        features.put(TextAttribute.LIGATURES, TextAttribute.LIGATURES_ON);
        Font shapedFont = plain.deriveFont(features);
        if (new TextLayout("AV", shapedFont, context).getAdvance() >=
                new TextLayout("AV", plain, context).getAdvance() ||
                shapedFont.layoutGlyphVector(context, "ffi".toCharArray(), 0, 3, 0).getNumGlyphs() >= 3)
            throw new AssertionError();
        features.put(TextAttribute.TRACKING, .125f);
        Font tracked = plain.deriveFont(features);
        float delta = new TextLayout("ffi", tracked, context).getAdvance()
                - new TextLayout("ffi", shapedFont, context).getAdvance();
        if (Math.abs(delta - 4.5f) > .01f) throw new AssertionError();
        BufferedImage lines = new BufferedImage(90, 48, BufferedImage.TYPE_INT_ARGB);
        Graphics2D ink = lines.createGraphics();
        features.clear();
        features.put(TextAttribute.UNDERLINE, TextAttribute.UNDERLINE_ON);
        features.put(TextAttribute.STRIKETHROUGH, TextAttribute.STRIKETHROUGH_ON);
        ink.setFont(plain.deriveFont(features));
        ink.setColor(Color.BLUE);
        ink.drawString("    ", 3, 32);
        ink.dispose();
        if (lines.getRGB(8, 32) != Color.BLUE.getRGB() || lines.getRGB(8, 22) != Color.BLUE.getRGB()
                || lines.getRGB(8, 27) != 0 || lines.getRGB(72, 32) != 0) throw new AssertionError();
        features.clear();
        features.put(TextAttribute.SWAP_COLORS, TextAttribute.SWAP_COLORS_ON);
        TextLayout swapped = new TextLayout("    ", plain.deriveFont(features), context);
        Graphics2D paint = lines.createGraphics();
        paint.setColor(Color.YELLOW);
        swapped.draw(paint, 0, 34);
        if (lines.getRGB(4, 24) != Color.YELLOW.getRGB()) throw new AssertionError();
        paint.setColor(Color.RED);
        swapped.draw(paint, 0, 34);
        if (lines.getRGB(4, 24) != Color.RED.getRGB() || !Color.RED.equals(paint.getColor()))
            throw new AssertionError();
        paint.dispose();
        TextLayout kanji = new TextLayout("日本語", font, context);
        TextLayout wide = kanji.getJustifiedLayout(kanji.getAdvance() + 24);
        TextHitInfo middle = TextHitInfo.leading(1);
        if (Math.abs(wide.getAdvance() - kanji.getAdvance() - 24) > .01f ||
                Math.abs(wide.getCaretInfo(middle)[0] - kanji.getCaretInfo(middle)[0] - 6) > .01f ||
                wide.getCaretShapes(1)[1] != null) throw new AssertionError();
        Font spacingFont = plain.deriveFont(20f);
        TextLayout spaces = new TextLayout(" A B", spacingFont, context);
        float leadingSpace = spaces.getCaretInfo(middle)[0];
        TextLayout expanded = spaces.getJustifiedLayout(spaces.getAdvance() + 100);
        TextLayout compressed = spaces.getJustifiedLayout(spaces.getAdvance() - 12);
        if (Math.abs(expanded.getCaretInfo(middle)[0] - leadingSpace - 40) > .01f ||
                Math.abs(compressed.getCaretInfo(middle)[0] - leadingSpace + 17f / 3) > .01f)
            throw new AssertionError();
        TextLayout pair = new TextLayout("A 😀B", spacingFont, context);
        TextLayout adjusted = pair.getJustifiedLayout(pair.getAdvance() + 24);
        TextHitInfo secondUnit = TextHitInfo.leading(3);
        if (Math.abs(adjusted.getCaretInfo(secondUnit)[2] - pair.getCaretInfo(secondUnit)[2] - 24) > .01f)
            throw new AssertionError();
        AttributedString reversed = new AttributedString("אב 😀 גד  ");
        reversed.addAttribute(TextAttribute.FONT, spacingFont);
        reversed.addAttribute(TextAttribute.RUN_DIRECTION, TextAttribute.RUN_DIRECTION_RTL);
        TextLayout original = new TextLayout(reversed.getIterator(), context);
        TextLayout justified = original.getJustifiedLayout(original.getVisibleAdvance() + 100);
        if (Math.abs(justified.getAdvance() - original.getAdvance() - 100) > .01f ||
                Math.abs(justified.getVisibleAdvance() - original.getVisibleAdvance() - 72) > .01f)
            throw new AssertionError();
        AttributedString rtl = new AttributedString("abc אב  ");
        rtl.addAttribute(TextAttribute.FONT, font);
        rtl.addAttribute(TextAttribute.RUN_DIRECTION, TextAttribute.RUN_DIRECTION_RTL);
        rtl.addAttribute(TextAttribute.JUSTIFICATION, 0.5f);
        TextLayout direction = new TextLayout(rtl.getIterator(), context);
        float visible = direction.getVisibleAdvance();
        if (direction.isLeftToRight() || direction.getCharacterLevel(0) != 2 ||
                visible >= direction.getAdvance() ||
                Math.abs(direction.getJustifiedLayout(visible + 20).getVisibleAdvance() - visible - 10) > .01f)
            throw new AssertionError();
        AttributedString digits = new AttributedString("123");
        digits.addAttribute(TextAttribute.FONT, font);
        digits.addAttribute(TextAttribute.NUMERIC_SHAPING, NumericShaper.getShaper(NumericShaper.ARABIC));
        TextLayout shaped = new TextLayout(digits.getIterator(), context);
        if (Math.abs(shaped.getAdvance() - new TextLayout("١٢٣", font, context).getAdvance()) > .01f)
            throw new AssertionError();
        GlyphVector glyphs = font.createGlyphVector(context, "WW");
        Object copy = font.createGlyphVector(context, "WW");
        if (!copy.equals(glyphs) || glyphs.hashCode() != copy.hashCode()) throw new AssertionError();
        glyphs.setGlyphPosition(1, new Point(40, 0));
        if (copy.equals(glyphs)) throw new AssertionError();
        Font narrow = font.deriveFont(java.util.Collections.singletonMap(
                TextAttribute.WIDTH, TextAttribute.WIDTH_CONDENSED));
        AttributedString widths = new AttributedString("WW");
        widths.addAttribute(TextAttribute.FONT, narrow, 0, 1);
        widths.addAttribute(TextAttribute.FONT, font, 1, 2);
        float normal = new TextLayout("W", font, context).getAdvance();
        if (Math.abs(new TextLayout(widths.getIterator(), context).getAdvance() - 1.75f * normal) > .01f)
            throw new AssertionError();
        Font large = font.deriveFont(28f);
        AttributedString text = new AttributedString("WW");
        text.addAttribute(TextAttribute.FONT, font, 0, 1);
        text.addAttribute(TextAttribute.FONT, large, 1, 2);
        text.addAttribute(TextAttribute.FOREGROUND, Color.RED, 0, 1);
        text.addAttribute(TextAttribute.FOREGROUND, Color.BLUE, 1, 2);
        TextLayout layout = new TextLayout(text.getIterator(), context);
        float first = new TextLayout("W", font, context).getAdvance();
        float second = new TextLayout("W", large, context).getAdvance();
        if (Math.abs(layout.getAdvance() - first - second) > .01f) throw new AssertionError();
        BufferedImage image = new BufferedImage(64, 40, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        layout.draw(g, 0, 32);
        AttributedString marks = new AttributedString("##");
        marks.addAttribute(TextAttribute.FOREGROUND, Color.GREEN);
        marks.addAttribute(TextAttribute.CHAR_REPLACEMENT,
                new ShapeGraphicAttribute(new Rectangle(0, -4, 5, 5), 0, false));
        TextLayout graphics = new TextLayout(marks.getIterator(), context);
        graphics.draw(g, 50, 8);
        if (graphics.getAdvance() != 10 || image.getRGB(51, 6) != Color.GREEN.getRGB()
                || image.getRGB(56, 6) != Color.GREEN.getRGB()) throw new AssertionError();
        g.dispose();
        boolean red = false, blue = false;
        for (int y = 0; y < 40; y++) for (int x = 0; x < 64; x++) {
            int rgb = image.getRGB(x, y);
            red |= x < first && (rgb & 0xffffff) == 0xff0000;
            blue |= x >= first && (rgb & 0xffffff) == 0xff;
        }
        if (!red || !blue) throw new AssertionError();
    }

    private static void sample(MultipleGradientPaint paint, int y) {
        Graphics2D g = swatch.createGraphics();
        g.translate(0, y);
        g.setPaint(paint);
        g.fillRect(0, 0, 9, 1);
        g.dispose();
    }

    private void open() {
        Frame frame = new Frame("Paint and wheel");
        frame.setLayout(new BorderLayout(4, 4));
        Canvas board = new Canvas() {
            public void paint(Graphics g) {
                if (!(g instanceof Graphics2D) || g.getFont() != getFont()) throw new AssertionError();
                g.setColor(new Color(240, 240, 240));
                if (badge == 0) {
                    // Paint around (20, 20, 30, 30) so the cleared region stays transparent.
                    g.fillRect(0, 0, 200, 20);
                    g.fillRect(0, 50, 200, 70);
                    g.fillRect(0, 20, 20, 30);
                    g.fillRect(50, 20, 150, 30);
                } else {
                    g.fillRect(0, 0, 200, 120);
                    g.setColor(badge == 1 ? Color.red : Color.blue);
                    g.fillRect(20, 20, 30, 30);
                }
                g.drawImage(swatch, 10, 100, null);
                if (stage > 0) {
                    g.setColor(Color.red);
                    g.fillRect(110, 20, 10, 10);
                    if (stage == 1) {
                        stage = 2;
                        repaint(100L, 135, 20, 10, 10);
                    } else {
                        g.setColor(Color.blue);
                        g.fillRect(135, 20, 10, 10);
                    }
                }
                if (wheelCount > 0) {
                    g.setColor(new Color(0, 180, 0));
                    g.fillRect(80, 20, 20, 20);
                }
            }
        };
        board.setSize(200, 120);
        board.setForeground(Color.MAGENTA);
        board.setBackground(Color.WHITE);
        if (board.getGraphics() != null) throw new AssertionError("detached canvas");
        board.getAccessibleContext().setAccessibleName("Board");
        board.getAccessibleContext().setAccessibleDescription("Patch\tcanvas\nboard");
        board.setFont(new Font("SansSerif\t;color:red\n", Font.PLAIN, 14));
        board.addMouseWheelListener(e -> {
            if (e.getComponent() != board || e.getID() != MouseEvent.MOUSE_WHEEL ||
                    e.getPoint().x != e.getX() || e.getPoint().y != e.getY()) throw new AssertionError();
            wheelCount++;
            status.setText("Wheel " + e.getWheelRotation() + " units " + e.getUnitsToScroll()
                    + " type " + e.getScrollType() + " at " + e.getX() + "," + e.getY()
                    + " precise " + e.getPreciseWheelRotation());
            board.repaint(80, 20, 20, 20);
        });

        Panel bar = new Panel(new FlowLayout());
        Button toggle = new Button("Toggle");
        toggle.addActionListener(e -> {
            badge = badge == 1 ? 2 : 1;
            status.setText("Badge " + badge);
            ImageObserver observer = board;
            if (observer.imageUpdate(swatch, ImageObserver.ALLBITS, 0, 0, 9, 11))
                throw new AssertionError("image complete");
        });
        Button clear = new Button("Clear");
        clear.addActionListener(e -> {
            badge = 0;
            status.setText("Cleared");
            board.repaint(20, 20, 30, 30);
        });
        Button noop = new Button("Noop");
        noop.addActionListener(e -> {
            status.setText("Noop");
            board.repaint();
        });
        bar.add(toggle);
        bar.add(clear);
        bar.add(noop);
        Button ink = new Button("Ink");
        ink.addActionListener(e -> {
            if (direct == null) {
                direct = board.getGraphics();
                Graphics2D other = (Graphics2D)board.getGraphics();
                if (direct == other || direct.getFont() != board.getFont() ||
                        !other.getBackground().equals(Color.WHITE) ||
                        !other.getColor().equals(Color.MAGENTA)) throw new AssertionError("direct state");
                direct.setColor(Color.GREEN);
                direct.fillRect(60, 20, 4, 5);
                other.fillRect(64, 20, 4, 5);
                other.dispose();
                status.setText("Ink drawn");
            } else {
                direct.fillRect(68, 20, 4, 5);
                direct.dispose();
                direct = null;
                status.setText("Ink added");
            }
        });
        bar.add(ink);

        Panel holder = new Panel();
        holder.add(board);
        Button detach = new Button("Detach");
        detach.addActionListener(e -> {
            frame.remove(holder);
            if (board.getGraphics() != null) throw new AssertionError("removed canvas");
            status.setText("Detached");
        });
        Button attach = new Button("Attach");
        attach.addActionListener(e -> {
            frame.add(holder, BorderLayout.CENTER);
            status.setText("Attached");
        });
        bar.add(detach);
        bar.add(attach);
        Button timer = new Button("Timer");
        timer.addActionListener(e -> {
            stage = 1;
            Dimension screen = board.getToolkit().getScreenSize();
            status.setText("Scheduled " + screen.width + "x" + screen.height);
            board.repaint(Long.MAX_VALUE);
            board.repaint(200L);
        });
        bar.add(timer);
        frame.add(holder, BorderLayout.CENTER);
        frame.add(bar, BorderLayout.NORTH);
        frame.add(status, BorderLayout.SOUTH);
        frame.setSize(560, 260);
        frame.setVisible(true);
    }
}
