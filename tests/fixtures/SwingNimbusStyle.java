import java.awt.Color;
import java.awt.Insets;
import java.beans.PropertyChangeEvent;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusStyle extends NimbusLookAndFeel {
    static class Empty extends State<JButton> {
        Empty() { super("Empty"); }
        public boolean isInState(JButton b) { return b.getText().isEmpty(); }
    }
    public static void main(String[] args) throws Exception {
        SwingNimbusStyle laf = new SwingNimbusStyle();
        UIManager.setLookAndFeel(laf);
        JButton button = new JButton("go");
        System.out.println(new Empty() + "/" + new Empty().isInState(button));
        for (String key : new String[] {"Nimbus.Overrides", "ancestor", "JComponent.sizeVariant", "other"})
            System.out.println(key + "/" + laf.shouldUpdateStyleOnEvent(new PropertyChangeEvent(button, key, null, null)));
        Color a = new Color(10, 20, 30);
        Color b = new Color(80, 120, 155);
        System.out.println(laf.getDerivedColor(a, b, .25f).getRGB());
        System.out.println(laf.getDerivedColor(a, b, .75f, false) instanceof UIResource);
        UIManager.put("probe.base", Color.RED);
        Color copy = laf.getDerivedColor("probe.base", .5f, 0, 0, -20, false);
        System.out.println(copy.getRGB() + "/" + (copy instanceof UIResource));
        System.out.println(copy == laf.getDerivedColor("probe.base", .5f, 0, 0, -20, false));
        System.out.println(laf.getDerivedColor("probe.base", .5f, 0, 0, -20, true) instanceof UIResource);
        UIDefaults overrides = new UIDefaults();
        overrides.put("Button.opaque", true);
        overrides.put("Button.contentMargins", new Insets(2, 7, 4, 10));
        overrides.put("Button.demo", "fallback");
        overrides.put("Button[Disabled].demo", "inactive");
        overrides.put("Button[Enabled].demo", "active");
        Painter<Object> paint = (g, c, w, h) -> {
            g.setColor(Color.RED);
            g.fillRect(0, 0, w, h);
        };
        overrides.put("Button[Enabled].backgroundPainter", paint);
        button.putClientProperty("Nimbus.Overrides", overrides);
        button.putClientProperty("Nimbus.Overrides.InheritDefaults", false);
        button.putClientProperty("JComponent.sizeVariant", "small");
        NimbusStyle style = NimbusLookAndFeel.getStyle(button, Region.BUTTON);
        for (int state : new int[]{SynthConstants.ENABLED, SynthConstants.DISABLED}) {
            SynthContext ctx = new SynthContext(button, Region.BUTTON, style, state);
            Insets i = style.getInsets(ctx, null);
            System.out.println(style.get(ctx, "Button.demo") + "/" + style.isOpaque(ctx) + "/" +
                    i.top + "/" + i.left + "/" + i.bottom + "/" + i.right);
            System.out.println(style.getBackgroundPainter(ctx) == paint);
            java.awt.image.BufferedImage image = new java.awt.image.BufferedImage(8, 6, java.awt.image.BufferedImage.TYPE_INT_ARGB);
            java.awt.Graphics2D graphics = image.createGraphics();
            style.getPainter(ctx).paintButtonBackground(ctx, graphics, 2, 1, 4, 3);
            graphics.dispose();
            System.out.println(image.getRGB(2, 1) + "/" + image.getRGB(1, 0));
        }
    }
}
