import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthPanel extends SynthPanelUI {
    static class Paint extends SynthPainter {
        public void paintPanelBackground(SynthContext c, Graphics g, int x,int y,int w,int h) {
            System.out.println("fill/" + w + "/" + h);
        }
        public void paintPanelBorder(SynthContext c, Graphics g, int x,int y,int w,int h) {
            System.out.println("edge/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.BLUE; }
        protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN,12); }
        public SynthPainter getPainter(SynthContext c) { return new Paint(); }
    }
    protected void paint(SynthContext c, Graphics g) {
        System.out.println("paint/" + c.getComponentState());
    }
    void run() {
        JPanel p = new JPanel();
        final Style style = new Style();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region region) { return style; }
        });
        try {
            p.setUI(this);
            p.setSize(36,24);
            SynthContext ctx = getContext(p);
            System.out.println((ctx.getComponent() == p) + "/" + (ctx.getStyle() == style) + "/" +
                    (ctx.getRegion() == Region.PANEL) + "/" + (createUI(p) != createUI(p)));
            Graphics g = new BufferedImage(36,24,BufferedImage.TYPE_INT_RGB).getGraphics();
            update(g,p);
            paintBorder(ctx,g,1,2,24,14);
            p.setEnabled(false);
            paint(g,p);
            g.dispose();
            p.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
    public static void main(String[] args) { new SwingSynthPanel().run(); }
}
