// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.geom.AffineTransform;
import java.awt.image.*;
import java.util.List;
import java.util.Locale;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class DisplaySurfaceTest {
    static class Screens extends GraphicsEnvironment {
        final GraphicsEnvironment target;
        Screens() { super(); target = GraphicsEnvironment.getLocalGraphicsEnvironment(); }
        public GraphicsDevice[] getScreenDevices() { return target.getScreenDevices(); }
        public GraphicsDevice getDefaultScreenDevice() { return target.getDefaultScreenDevice(); }
        public Graphics2D createGraphics(BufferedImage value) { return target.createGraphics(value); }
        public Font[] getAllFonts() { return target.getAllFonts(); }
        public String[] getAvailableFontFamilyNames() { return target.getAvailableFontFamilyNames(); }
        public String[] getAvailableFontFamilyNames(Locale value) {
            return target.getAvailableFontFamilyNames(value);
        }
    }

    static class Screen extends GraphicsDevice {
        final GraphicsDevice target;
        Screen(GraphicsDevice device) { super(); target = device; }
        public int getType() { return target.getType(); }
        public String getIDstring() { return target.getIDstring(); }
        public GraphicsConfiguration[] getConfigurations() { return target.getConfigurations(); }
        public GraphicsConfiguration getDefaultConfiguration() { return target.getDefaultConfiguration(); }
    }

    static class Config extends GraphicsConfiguration {
        final GraphicsConfiguration target;
        Config(GraphicsConfiguration config) { super(); target = config; }
        public GraphicsDevice getDevice() { return target.getDevice(); }
        public ColorModel getColorModel() { return target.getColorModel(); }
        public ColorModel getColorModel(int value) { return target.getColorModel(value); }
        public AffineTransform getDefaultTransform() { return target.getDefaultTransform(); }
        public AffineTransform getNormalizingTransform() { return target.getNormalizingTransform(); }
        public Rectangle getBounds() { return target.getBounds(); }
    }

    static class Surface extends VolatileImage {
        final VolatileImage target;
        Surface(VolatileImage surface) { super(); target = surface; }
        public BufferedImage getSnapshot() { return target.getSnapshot(); }
        public int getWidth() { return target.getWidth(); }
        public int getHeight() { return target.getHeight(); }
        public Graphics2D createGraphics() { return target.createGraphics(); }
        public int validate(GraphicsConfiguration value) { return target.validate(value); }
        public boolean contentsLost() { return target.contentsLost(); }
        public ImageCapabilities getCapabilities() { return target.getCapabilities(); }
        public int getWidth(ImageObserver value) { return target.getWidth(value); }
        public int getHeight(ImageObserver value) { return target.getHeight(value); }
        public Object getProperty(String x, ImageObserver y) { return target.getProperty(x, y); }
    }

    static class Buffers extends BufferStrategy {
        final BufferStrategy target;
        Buffers(BufferStrategy strategy) { super(); target = strategy; }
        public BufferCapabilities getCapabilities() { return target.getCapabilities(); }
        public Graphics getDrawGraphics() { return target.getDrawGraphics(); }
        public boolean contentsLost() { return target.contentsLost(); }
        public boolean contentsRestored() { return target.contentsRestored(); }
        public void show() { target.show(); }
    }

    static class Source extends Image {
        final Image target;
        Source(BufferedImage image) { super(); target = image; }
        public int getWidth(ImageObserver value) { return target.getWidth(value); }
        public int getHeight(ImageObserver value) { return target.getHeight(value); }
        public ImageProducer getSource() { return target.getSource(); }
        public Graphics getGraphics() { return target.getGraphics(); }
        public Object getProperty(String x, ImageObserver y) { return target.getProperty(x, y); }
    }

    @Test void screenAndPageBuffersShareTheSelectedDevice(@TempDir Path dir) throws Exception {
        DesktopProbe.run(DisplaySurfaceTest.class, dir, false);
    }

    public static void main(String[] args) {
        var screens = new Screens();
        var screen = new Screen(screens.getDefaultScreenDevice());
        GraphicsConfiguration config = new Config(screen.getDefaultConfiguration());
        var image = config.createCompatibleImage(7, 5);
        assertEquals(config.getColorModel(), image.getColorModel());
        assertEquals(config.getBounds().width, screen.getDisplayMode().getWidth());
        assertEquals(config.getColorModel().getPixelSize(), screen.getDisplayMode().getBitDepth());
        assertTrue(config.getBounds().contains(screens.getCenterPoint()));
        var surface = new Surface(config.createCompatibleVolatileImage(7, 5));
        try {
            assertNotEquals(VolatileImage.IMAGE_INCOMPATIBLE, surface.validate(screen.getDefaultConfiguration()));
            Graphics drawing = surface.getGraphics();
            try {
                drawing.setColor(Color.BLUE);
                drawing.fillRect(0, 0, 7, 5);
            } finally { drawing.dispose(); }
            assertEquals(Color.BLUE.getRGB(), surface.getSnapshot().getRGB(3, 2));
            assertNotNull(surface.getSource());
        } finally { surface.target.flush(); }

        Frame window = new Frame(screen.getDefaultConfiguration());
        try {
            window.setSize(80, 60);
            window.addNotify();
            window.createBufferStrategy(2);
            var buffers = new Buffers(window.getBufferStrategy());
            Graphics drawing = buffers.getDrawGraphics();
            try {
                drawing.setColor(Color.RED);
                drawing.fillRect(0, 0, 10, 10);
                assertEquals(Color.RED, drawing.getColor());
            } finally { drawing.dispose(); }
            buffers.show();
            assertFalse(buffers.contentsLost());
            buffers.dispose();
            buffers.target.dispose();
            assertNull(window.getBufferStrategy());
        } finally { window.dispose(); }
        System.out.println("probe complete");
    }

    static class Variants extends AbstractMultiResolutionImage {
        final BaseMultiResolutionImage images;
        Variants(BaseMultiResolutionImage images) { super(); this.images = images; }
        public Image getResolutionVariant(double w, double h) { return images.getResolutionVariant(w, h); }
        public List<Image> getResolutionVariants() { return images.getResolutionVariants(); }
        protected Image getBaseImage() {
            InvocationEvidence.callback();
            return images.getResolutionVariants().getFirst();
        }
    }

    static class LargeDefault extends BaseMultiResolutionImage {
        LargeDefault(Image small, Image large) { super(1, small, large); }
        Image selected() { return super.getBaseImage(); }
    }

    @Test void baseDimensionsAndVariantSelectionAreIndependent() {
        var small = new Source(new BufferedImage(4, 3, BufferedImage.TYPE_INT_RGB));
        var large = new Source(new BufferedImage(8, 6, BufferedImage.TYPE_INT_RGB));
        assertEquals(0.5f, small.getAccelerationPriority());
        small.setAccelerationPriority(0.25f);
        assertEquals(0.25f, small.getAccelerationPriority());
        assertEquals(0.5f, large.getAccelerationPriority());
        var images = new LargeDefault(small, large);
        assertSame(large, images.selected());
        assertEquals(8, images.getWidth(null));
        assertSame(small, images.getResolutionVariant(4, 3));
        var variants = new Variants(images);
        assertEquals(4, variants.getWidth(null));
        assertEquals(3, variants.getHeight(null));
        assertSame(large, variants.getResolutionVariant(4, 3.1));
        assertThrows(UnsupportedOperationException.class, variants::getGraphics);
    }

    @Test void diagnosticsPreserveOffsetsDimensionsAndUnknownRefreshRate() {
        assertEquals("java.awt.Point[x=-2,y=7]", new Point(-2, 7).toString());
        assertEquals("java.awt.Dimension[width=6,height=9]", new Dimension(6, 9).toString());
        assertEquals("java.awt.Insets[top=2,left=4,bottom=6,right=8]", new Insets(2, 4, 6, 8).toString());
        assertEquals("java.awt.SystemColor[i=" + SystemColor.WINDOW + "]", SystemColor.window.toString());
        assertEquals("800x600x32bpp@60Hz", new DisplayMode(800, 600, 32, 60).toString());
        assertEquals("640x480x[Multi depth]@[Unknown refresh rate]",
                new DisplayMode(640, 480, DisplayMode.BIT_DEPTH_MULTI, DisplayMode.REFRESH_RATE_UNKNOWN).toString());
    }
}
