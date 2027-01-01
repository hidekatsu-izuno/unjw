import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthProgress {
    static class Painter extends SynthPainter {
        public void paintProgressBarBackground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("background/" + w + "/" + h + "/" + orientation);
        }
        public void paintProgressBarForeground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("bar/" + x + "/" + y + "/" + w + "/" + h + "/" + orientation);
        }
        public void paintProgressBarBorder(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("border/" + x + "/" + y + "/" + w + "/" + h + "/" + orientation);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.GRAY; }
        protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN, 12); }
        public Object get(SynthContext c, Object key) {
            if ("ProgressBar.progressPadding".equals(key)) return Integer.valueOf(2);
            return super.get(c, key);
        }
        public SynthPainter getPainter(SynthContext c) { return new Painter(); }
    }
    public static void main(String[] args) {
        JProgressBar bar = new JProgressBar();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        final Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            SynthProgressBarUI ui = new SynthProgressBarUI();
            bar.setUI(ui);
            bar.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            bar.setSize(110,28);
            bar.setValue(30);
            SynthContext context = ui.getContext(bar);
            System.out.println((context.getRegion() == Region.PROGRESS_BAR) + "/" + (context.getStyle() == style));
            Graphics g = new BufferedImage(110,28,BufferedImage.TYPE_INT_ARGB).getGraphics();
            ui.update(g,bar);
            ui.paintBorder(context,g,2,1,104,24);
            bar.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
            ui.paint(g,bar);
            bar.setOrientation(JProgressBar.VERTICAL);
            ui.paint(g,bar);
            g.dispose();
            bar.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
