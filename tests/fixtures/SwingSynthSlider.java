import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthSlider extends SynthSliderUI {
    SwingSynthSlider(JSlider s) { super(s); }
    static class Painter extends SynthPainter {
        public void paintSliderBackground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("slider/" + w + "/" + h + "/" + orientation);
        }
        public void paintSliderTrackBackground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println((c.getRegion() == Region.SLIDER_TRACK) + "/" + x + "/" + y + "/" + w + "/" + h);
        }
        public void paintSliderThumbBorder(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println((c.getRegion() == Region.SLIDER_THUMB) + "/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.GRAY; }
        protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN, 12); }
        public Object get(SynthContext c, Object key) {
            if ("Slider.paintValue".equals(key)) return Boolean.FALSE;
            if ("Slider.trackBorder".equals(key)) return 2;
            if ("Slider.thumbWidth".equals(key)) return 16;
            if ("Slider.thumbHeight".equals(key)) return 12;
            return super.get(c, key);
        }
        public SynthPainter getPainter(SynthContext c) { return new Painter(); }
    }
    void report() {
        calculateGeometry();
        Dimension pref = getPreferredSize(slider), min = getMinimumSize(slider);
        System.out.println(pref.width + "/" + pref.height + " " + min.width + "/" + min.height);
        System.out.println(xPositionForValue(0) + "/" + xPositionForValue(50) + "/" + xPositionForValue(100));
        System.out.println(valueForXPosition(10) + "/" + valueForXPosition(55) + "/" + valueForXPosition(100));
    }
    public static void main(String[] args) {
        JSlider s = new JSlider(0,100,25) {
            // Synth checks for hover during layout, even before the first paint.
            @Override public Point getMousePosition() { return null; }
        };
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        final Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            s.setSize(110,30);
            s.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            SwingSynthSlider ui = new SwingSynthSlider(s);
            s.setUI(ui);
            SynthContext c = ui.getContext(s);
            System.out.println((c.getRegion() == Region.SLIDER) + "/" + (c.getStyle() == style));
            Graphics g = new BufferedImage(110,30,BufferedImage.TYPE_INT_ARGB).getGraphics();
            g.setClip(0,0,110,30);
            ui.report();
            ui.update(g,s);
            s.setInverted(true);
            ui.report();
            ui.paint(g,s);
            g.dispose();
            s.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
