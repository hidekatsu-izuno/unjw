import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthMetrics {
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType key) { return Color.BLACK; }
        protected Font getFontForState(SynthContext c) { return c.getComponent().getFont(); }
    }
    static class Accent extends ColorType {
        Accent() { super("Accent"); }
    }
    static class Custom extends Region {
        Custom() { super("Custom", "CustomUI", false); }
    }
    static class Widget extends JComponent {
        public String getUIClassID() { return "CustomUI"; }
    }
    static class Paint extends SynthPainter {
        public void paintSliderBorder(SynthContext context, Graphics g, int x, int y, int w, int h) {
            System.out.println("border/" + w + "/" + h);
        }
    }
    public static void main(String[] args) {
        Style style = new Style();
        Widget widget = new Widget();
        widget.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 12));
        Custom custom = new Custom();
        System.out.println(SynthLookAndFeel.getRegion(widget) == custom);
        Accent accent = new Accent();
        System.out.println(accent + "/" + (accent.getID() >= ColorType.MAX_COUNT));
        SynthContext context = new SynthContext(widget, custom, style, SynthConstants.ENABLED);
        SynthGraphicsUtils utils = style.getGraphicsUtils(context);
        FontMetrics fm = widget.getFontMetrics(widget.getFont());
        System.out.println(utils.computeStringWidth(context, widget.getFont(), fm, "abc") == fm.stringWidth("abc"));
        System.out.println(utils.getMaximumCharHeight(context) == fm.getAscent() + fm.getDescent());
        BufferedImage image = new BufferedImage(100,80,BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.RED);
        utils.drawLine(context, null, g, 1, 6, 8, 6, "dashed");
        for (int x = 1; x < 9; x++) System.out.print(image.getRGB(x,6) == Color.RED.getRGB() ? 1 : 0);
        System.out.println();
        new Paint().paintSliderBorder(context,g,0,0,14,25,SwingConstants.HORIZONTAL);
        Rectangle text = new Rectangle();
        String label = utils.layoutText(context, fm, "abc", null, SwingConstants.LEFT,
            SwingConstants.TOP, SwingConstants.RIGHT, SwingConstants.CENTER,
            new Rectangle(5,7,90,45), new Rectangle(), text, 4);
        System.out.println(label + "/" + text.x + "/" + text.y + "/" + (text.width == fm.stringWidth(label)));
        g.dispose();
    }
}
