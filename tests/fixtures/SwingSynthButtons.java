import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthButtons extends SynthButtonUI {
    static class Painter extends SynthPainter {
        public void paintButtonBackground(SynthContext c, Graphics g, int x, int y, int w, int h) {
            System.out.println("fill/" + c.getComponentState() + "/" + w + "/" + h);
        }
        public void paintButtonBorder(SynthContext c, Graphics g, int x, int y, int w, int h) {
            System.out.println("border/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    static class Metrics extends SynthGraphicsUtils {
        public void paintText(SynthContext c, Graphics g, String text, Icon icon,
                int ha, int va, int ht, int vt, int gap, int mnemonic, int shift) {
            System.out.println(text + "/" + gap + "/" + mnemonic + "/" + shift);
        }
        public Dimension getPreferredSize(SynthContext c, Font f, String text, Icon icon,
                int ha, int va, int ht, int vt, int gap, int mnemonic) {
            return new Dimension(gap + 15, 12);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.BLUE; }
        protected Font getFontForState(SynthContext c) { return new Font("Dialog",0,12); }
        public SynthPainter getPainter(SynthContext c) { return new Painter(); }
        public SynthGraphicsUtils getGraphicsUtils(SynthContext c) { return new Metrics(); }
        public Object get(SynthContext c, Object key) {
            if ("Button.textShiftOffset".equals(key)) return Integer.valueOf(3);
            if ("Button.iconTextGap".equals(key)) return Integer.valueOf(7);
            return null;
        }
    }
    void run() {
        JButton b = new JButton("push");
        JToggleButton t = new JToggleButton();
        JRadioButton r = new JRadioButton();
        JCheckBox check = new JCheckBox();
        Style style = new Style();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region region) { return style; }
        });
        try {
            b.setUI(this);
            b.setSize(40, 23);
            Graphics g = new BufferedImage(40,23,BufferedImage.TYPE_INT_RGB).getGraphics();
            System.out.println((getContext(b).getRegion() == Region.BUTTON) + "/" +
                (getContext(b).getStyle() == style) + "/" + getPreferredSize(b).width);
            update(g,b);
            paintBorder(getContext(b),g,3,4,30,20);
            b.getModel().setArmed(true);
            b.getModel().setPressed(true);
            update(g,b);
            b.setContentAreaFilled(false);
            update(g,b);
            b.setEnabled(false);
            System.out.println(getContext(b).getComponentState());
            g.dispose();
            SynthToggleButtonUI toggle = new SynthToggleButtonUI();
            SynthRadioButtonUI radio = new SynthRadioButtonUI();
            SynthCheckBoxUI box = new SynthCheckBoxUI();
            t.setUI(toggle);
            r.setUI(radio);
            check.setUI(box);
            t.setSelected(true);
            r.getModel().setRollover(true);
            check.setSelected(true);
            check.setEnabled(false);
            System.out.println(toggle.getContext(t).getComponentState() + "/" +
                radio.getContext(r).getComponentState() + "/" + box.getContext(check).getComponentState());
            b.setUI(null);
            t.setUI(null);
            r.setUI(null);
            check.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
    public static void main(String[] args) { new SwingSynthButtons().run(); }
}
