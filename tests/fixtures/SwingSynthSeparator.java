import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthSeparator {
    static class Paint extends SynthPainter {
        public void paintSeparatorBackground(SynthContext c, Graphics g,int x,int y,int w,int h,int axis) {
            System.out.println("background/" + w + "/" + h + "/" + axis);
        }
        public void paintSeparatorForeground(SynthContext c, Graphics g,int x,int y,int w,int h,int axis) {
            System.out.println("foreground/" + w + "/" + h + "/" + axis);
        }
        public void paintSeparatorBorder(SynthContext c, Graphics g,int x,int y,int w,int h,int axis) {
            System.out.println("border/" + w + "/" + h + "/" + axis);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.GRAY; }
        protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN,12); }
        public Object get(SynthContext c, Object k) {
            if ("Separator.thickness".equals(k)) return Integer.valueOf(7);
            return super.get(c,k);
        }
        public SynthPainter getPainter(SynthContext c) { return new Paint(); }
    }
    static void size(Dimension d) { System.out.println(d.width + "/" + d.height); }
    public static void main(String[] args) {
        JSeparator sep = new JSeparator();
        SynthSeparatorUI ui = new SynthSeparatorUI();
        final Style style = new Style();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region region) { return style; }
        });
        try {
            sep.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            sep.setUI(ui);
            sep.setSize(30,20);
            SynthContext ctx = ui.getContext(sep);
            System.out.println((ctx.getStyle() == style) + "/" + (ctx.getRegion() == Region.SEPARATOR));
            size(ui.getPreferredSize(sep));
            size(ui.getMinimumSize(sep));
            size(ui.getMaximumSize(sep));
            sep.setOrientation(JSeparator.VERTICAL);
            size(ui.getPreferredSize(sep));
            Graphics g = new BufferedImage(30,20,BufferedImage.TYPE_INT_RGB).getGraphics();
            ui.update(g,sep);
            ui.paintBorder(ctx,g,1,2,22,17);
            g.dispose();
            sep.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
