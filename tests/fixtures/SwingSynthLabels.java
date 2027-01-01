import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;
import javax.swing.plaf.synth.*;

public class SwingSynthLabels {
    static class Metrics extends SynthGraphicsUtils {
        public Dimension getPreferredSize(SynthContext c,Font f,String text,Icon icon,
                int ha,int va,int ht,int vt,int gap,int mnemonic) {
            return new Dimension(text.length()+9,8);
        }
        public void paintText(SynthContext c,Graphics g,String text,Icon icon,
                int ha,int va,int ht,int vt,int gap,int mnemonic,int offset) {
            System.out.println("label/" + text + "/" + gap + "/" + offset);
        }
        public void paintText(SynthContext c,Graphics g,String text,int x,int y,int mnemonic) {
            System.out.println("tip/" + text + "/" + x + "/" + y + "/" + mnemonic);
        }
        public int computeStringWidth(SynthContext c,Font f,FontMetrics fm,String text) {
            return 45;
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.BLUE; }
        protected Font getFontForState(SynthContext c) { return new Font("Dialog",0,12); }
        public SynthGraphicsUtils getGraphicsUtils(SynthContext c) { return new Metrics(); }
    }
    static class Tip extends JToolTip {
        void install(SynthToolTipUI ui) { setUI(ui); }
    }
    public static void main(String[] args) {
        JLabel l = new JLabel("sample");
        System.out.println((BasicLabelUI.createUI(l)==BasicLabelUI.createUI(l)) + "/" +
                (MetalLabelUI.createUI(l)==MetalLabelUI.createUI(l)));
        l.setText("<html>one</html>");
        System.out.println(l.getClientProperty(BasicHTML.propertyKey)!=null);
        l.setText("two");
        System.out.println(l.getClientProperty(BasicHTML.propertyKey)==null);
        Tip tip = new Tip();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            SynthLabelUI label = new SynthLabelUI();
            SynthToolTipUI ui = new SynthToolTipUI();
            l.setUI(label);
            tip.install(ui);
            tip.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            tip.setTipText("hint");
            tip.setComponent(l);
            l.setEnabled(false);
            System.out.println(label.getContext(l).getComponentState() + "/" +
                ui.getContext(tip).getComponentState() + "/" +
                label.getPreferredSize(l).width + "/" + ui.getPreferredSize(tip).width);
            Graphics g = new BufferedImage(40,20,BufferedImage.TYPE_INT_RGB).getGraphics();
            label.paint(g,l);
            ui.paint(g,tip);
            g.dispose();
            l.setUI(null);
            tip.install(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
