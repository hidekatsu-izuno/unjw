import java.awt.*;
import java.awt.image.*;

public class VolatileImageProbe {
    static class TestEnvironment extends GraphicsEnvironment {
        public GraphicsDevice[] getScreenDevices() { return new GraphicsDevice[0]; }
        public GraphicsDevice getDefaultScreenDevice() { throw new AssertionError("device lookup"); }
        public Graphics2D createGraphics(BufferedImage image) { return image.createGraphics(); }
        public Font[] getAllFonts() { return new Font[0]; }
        public String[] getAvailableFontFamilyNames() { return new String[0]; }
        public String[] getAvailableFontFamilyNames(java.util.Locale locale) { return new String[0]; }
    }

    // JDK-8235526. A subclass need not check headless mode for us.
    static void screenBounds() {
        TestEnvironment env = new TestEnvironment();
        try {
            env.getCenterPoint();
            throw new AssertionError("headless center");
        } catch (HeadlessException expected) {}
        try {
            env.getMaximumWindowBounds();
            throw new AssertionError("headless bounds");
        } catch (HeadlessException expected) {}
    }

    static class Custom extends VolatileImage {
        final BufferedImage backing = new BufferedImage(1,1,BufferedImage.TYPE_INT_RGB);
        public int getWidth(){return 1;}
        public int getHeight(){return 1;}
        public int getWidth(ImageObserver observer){return getWidth();}
        public int getHeight(ImageObserver observer){return getHeight();}
        public Graphics2D createGraphics(){return backing.createGraphics();}
        public BufferedImage getSnapshot(){return backing;}
        public Object getProperty(String name, ImageObserver observer){return UndefinedProperty;}
        public int validate(GraphicsConfiguration gc){return IMAGE_OK;}
        public boolean contentsLost(){return false;}
        public ImageCapabilities getCapabilities(){return new ImageCapabilities(false);}
        void opaque(){transparency=Transparency.OPAQUE;}
    }
    static class Strategy extends BufferStrategy {
        final BufferCapabilities caps;
        Strategy(BufferCapabilities caps) { this.caps = caps; }
        public BufferCapabilities getCapabilities() { return caps; }
        public Graphics getDrawGraphics() { return null; }
        public boolean contentsLost() { return false; }
        public boolean contentsRestored() { return false; }
        public void show() {}
    }
    static void deviceInfo(GraphicsConfiguration gc) {
        GraphicsDevice device = gc.getDevice();
        DisplayMode mode = device.getDisplayMode();
        DisplayMode[] modes = device.getDisplayModes();
        System.out.println(mode + " " + mode.hashCode() + " " + modes.length + " "
                + mode.equals(modes[0]) + " " + (modes != device.getDisplayModes()));
        DisplayMode test = new DisplayMode(1920, 1080, 24, 60);
        System.out.println(test + " " + test.hashCode() + " " + test.getWidth() + " "
                + test.getHeight() + " " + test.getBitDepth() + " " + test.getRefreshRate());
        System.out.println(new DisplayMode(0, -1, DisplayMode.BIT_DEPTH_MULTI, DisplayMode.REFRESH_RATE_UNKNOWN));
        System.out.println(test.equals((Object)new DisplayMode(1920,1080,24,60))
                + " " + test.equals(null) + " " + test.equals("other") + " " + test.equals(mode));
        device.setFullScreenWindow(null);
        System.out.println(device.isFullScreenSupported() + " " + (device.getFullScreenWindow() == null)
                + " " + device.isDisplayChangeSupported() + " " + gc.isTranslucencyCapable());
        for (GraphicsDevice.WindowTranslucency t : GraphicsDevice.WindowTranslucency.values())
            System.out.println(t + " " + device.isWindowTranslucencySupported(t));
        try { device.isWindowTranslucencySupported(null); throw new AssertionError(); }
        catch (NullPointerException expected) {}
        try { device.setDisplayMode(test); throw new AssertionError(); }
        catch (UnsupportedOperationException expected) { System.out.println(expected.getMessage()); }
        BufferCapabilities defaults = gc.getBufferCapabilities();
        System.out.println((gc.getBufferCapabilities() == defaults) + " "
                + (defaults.getFrontBufferCapabilities() == gc.getImageCapabilities()) + " "
                + (defaults.getBackBufferCapabilities() == gc.getImageCapabilities()) + " "
                + defaults.isPageFlipping() + " " + defaults.isFullScreenRequired() + " "
                + defaults.isMultiBufferAvailable());
        ImageCapabilities front = new ImageCapabilities(true), back = new ImageCapabilities(false);
        for (BufferCapabilities.FlipContents flip : new BufferCapabilities.FlipContents[]{
                BufferCapabilities.FlipContents.UNDEFINED, BufferCapabilities.FlipContents.BACKGROUND,
                BufferCapabilities.FlipContents.PRIOR, BufferCapabilities.FlipContents.COPIED}) {
            BufferCapabilities caps = new BufferCapabilities(front, back, flip);
            BufferCapabilities copy = (BufferCapabilities)caps.clone();
            BufferStrategy strategy = new Strategy(copy);
            strategy.dispose();
            System.out.println(flip + " " + flip.hashCode() + " " + (copy != caps) + " "
                    + (copy.getFlipContents() == flip) + " " + copy.isPageFlipping() + " "
                    + (strategy.getCapabilities().getFrontBufferCapabilities() == front) + " "
                    + (copy.getBackBufferCapabilities() == back));
        }
        for (int i = 0; i < 2; i++) {
            try { new BufferCapabilities(i == 0 ? null : front, i == 1 ? null : back, null); throw new AssertionError(); }
            catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        }
    }
    static void sample(VolatileImage v, GraphicsConfiguration gc) throws Exception {
        System.out.println(v.getWidth()+"x"+v.getHeight()+" "+v.getWidth(null)+"x"+v.getHeight(null)
            +" "+v.getTransparency()+" "+v.getCapabilities().isAccelerated()+" "+v.getCapabilities().isTrueVolatile());
        System.out.println(v.contentsLost()+" "+v.validate(gc)+" "+v.validate(null)+" "+v.contentsLost());
        BufferedImage before=v.getSnapshot();
        Graphics2D g=v.createGraphics();
        System.out.println(before.getType()+" "+before.getRGB(0,0)+" "+g.getColor().getRGB()+" "+g.getBackground().getRGB());
        g.setColor(Color.RED);
        g.fillRect(1,0,1,1);
        g.dispose();
        BufferedImage after=v.getSnapshot();
        System.out.println(before.getRGB(1,0)+" "+after.getRGB(1,0)+" "+(before==after));
        after.setRGB(1,0,0);
        BufferedImage dest = new BufferedImage(4,3,BufferedImage.TYPE_INT_ARGB);
        Graphics copy = dest.getGraphics();
        System.out.println(copy.drawImage(v,1,1,null)+" "+dest.getRGB(2,1));
        copy.dispose();
        PixelGrabber grab=new PixelGrabber(v,1,0,1,1,true);
        System.out.println(grab.grabPixels(1000)+" "+((int[])grab.getPixels())[0]+" "+(v.getProperty("missing",null)==Image.UndefinedProperty));
        v.flush();
        System.out.println(v.contentsLost()+" "+v.validate(gc)+" "+v.getSnapshot().getRGB(1,0));
    }
    static void detachedCanvas(boolean reference) throws Exception {
        Canvas canvas = new Canvas();
        System.out.println(canvas.getIgnoreRepaint() + " " + (canvas.getBufferStrategy() == null));
        canvas.setIgnoreRepaint(true);
        for (int count = 0; count <= 1; count++) {
            try { canvas.createBufferStrategy(count, null); throw new AssertionError(); }
            catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        }
        canvas.createBufferStrategy(1);
        BufferStrategy single = canvas.getBufferStrategy();
        System.out.println(canvas.getIgnoreRepaint() + " " + (single.getDrawGraphics() == null)
                + " " + single.contentsLost() + " " + single.contentsRestored()
                + " " + single.getCapabilities().getFrontBufferCapabilities().isAccelerated());
        single.show();
        single.dispose();
        System.out.println(single == canvas.getBufferStrategy());
        ImageCapabilities soft = new ImageCapabilities(false);
        BufferCapabilities caps = new BufferCapabilities(soft, soft, null);
        canvas.createBufferStrategy(1, caps);
        System.out.println(canvas.getBufferStrategy().getCapabilities() == caps);
        for (int count : new int[] {2, 3}) {
            try {
                if (count == 2) canvas.createBufferStrategy(count);
                else canvas.createBufferStrategy(count, caps);
                throw new AssertionError("detached multi-buffer canvas");
            } catch (ClassCastException e) {
                // JDK-8366745: OpenJDK 25 casts the headless environment.
                if (!reference) throw e;
            } catch (IllegalStateException expected) {
                // A detached canvas has no display peer.
            }
        }
        System.out.println("headless");
    }
    public static void main(String[] args) throws Exception {
        boolean reference = args.length > 0 && "reference".equals(args[0]);
        if (!reference) screenBounds();
        detachedCanvas(reference);
        BufferedImage base=new BufferedImage(3,2,BufferedImage.TYPE_INT_ARGB);
        Graphics2D g=base.createGraphics();
        GraphicsConfiguration gc=g.getDeviceConfiguration();
        System.out.println(new Canvas(gc).getGraphicsConfiguration() == gc);
        deviceInfo(gc);
        Custom custom=new Custom();
        System.out.println(custom.getTransparency());
        custom.opaque();
        System.out.println(custom.getTransparency()+" "+(custom.getSource()==custom.backing.getSource()));
        GraphicsDevice device=gc.getDevice();
        System.out.println(device.getIDstring()+" "+device.getType()+" "+device.getConfigurations().length+" "+(device.getDefaultConfiguration()==gc));
        System.out.println(gc.getBounds().width+" "+gc.getDefaultTransform().isIdentity()+" "+gc.getNormalizingTransform().isIdentity());
        System.out.println(gc.getImageCapabilities().isAccelerated()+" "+base.getCapabilities(gc).isAccelerated()+" "+gc.createCompatibleImage(1,1).getType());
        sample(gc.createCompatibleVolatileImage(3,2),gc);
        sample(gc.createCompatibleVolatileImage(3,2,Transparency.TRANSLUCENT),gc);
        sample(gc.createCompatibleVolatileImage(3,2,Transparency.BITMASK),gc);
        ImageCapabilities caps=new ImageCapabilities(false);
        BufferedImage mask=gc.createCompatibleImage(4,1,Transparency.BITMASK);
        DirectColorModel model=(DirectColorModel)mask.getColorModel();
        System.out.println(mask.getType()+" "+mask.getTransparency()+" "+model.getAlphaMask()
            +" "+model.getComponentSize(3)+" "+mask.getSampleModel().getSampleSize(3));
        mask.setRGB(0,0,4,1,new int[]{0x00123456,0x7f123456,0x80123456,0xff123456},0,4);
        for(int i=0;i<4;i++){
            int raw=((int[])mask.getRaster().getDataElements(i,0,null))[0];
            System.out.println(raw+" "+mask.getRGB(i,0)+" "+model.getRGB(raw)+" "+mask.getRaster().getSample(i,0,3));
        }
        System.out.println((caps.clone()!=caps)+" "+gc.getColorModel(Transparency.BITMASK).getPixelSize()+" "+(gc.getColorModel(-1)==null));
        VolatileImage v=gc.createCompatibleVolatileImage(2,1,caps,Transparency.TRANSLUCENT);
        Graphics paint=v.getGraphics();
        paint.fillRect(0,0,1,1);
        paint.dispose();
        System.out.println(v.getSnapshot().getRGB(0,0)+" "+v.validate(null)+" "+v.getSnapshot().getRGB(0,0));
        try {gc.createCompatibleVolatileImage(0,2);} catch(IllegalArgumentException e){System.out.println("size");}
        try {gc.createCompatibleVolatileImage(1,1,4);} catch(IllegalArgumentException e){System.out.println("mode");}
        try {gc.createCompatibleVolatileImage(1,1,new ImageCapabilities(true));} catch(AWTException e){System.out.println(e.getMessage());}
        g.dispose();
    }
}
