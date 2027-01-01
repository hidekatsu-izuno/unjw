import javax.swing.*;
import javax.swing.plaf.synth.*;
import java.awt.*;
import java.awt.image.BufferedImage;
public class SwingSynthContainers {
    static class Painter extends SynthPainter {
        public void paintToolBarBackground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("bar/" + w + "/" + h + "/" + orientation);
        }
        public void paintToolBarContentBackground(SynthContext c, Graphics g, int x, int y, int w, int h, int orientation) {
            System.out.println("content/" + (c.getRegion()==Region.TOOL_BAR_CONTENT) + "/" + w + "/" + h);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c,ColorType type) { return Color.BLUE; }
        protected Font getFontForState(SynthContext c) { return new Font("Dialog",0,12); }
        public SynthPainter getPainter(SynthContext c) { return new Painter(); }
        public Object get(SynthContext c,Object k) {
            if ("OptionPane.minimumSize".equals(k)) return new Dimension(300,101);
            if ("OptionPane.separatorPadding".equals(k)) return Integer.valueOf(9);
            return null;
        }
    }
    static void layout(JToolBar bar, int width) {
        bar.setSize(width,32);
        bar.doLayout();
        for (int i=0;i<bar.getComponentCount();i++) {
            Component c = bar.getComponent(i);
            System.out.println(c.getX()+"/"+c.getY()+"/"+c.getWidth()+"/"+c.getHeight());
        }
    }
    public static void main(String[] args) {
        JRootPane r = new JRootPane();
        JToolBar b = new JToolBar();
        JOptionPane p = new JOptionPane("question",JOptionPane.PLAIN_MESSAGE);
        b.setFloatable(false);
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c,Region region) { return style; }
        });
        try {
            SynthRootPaneUI root = new SynthRootPaneUI();
            SynthToolBarUI tool = new SynthToolBarUI();
            SynthOptionPaneUI option = new SynthOptionPaneUI();
            r.setUI(root);
            b.setUI(tool);
            p.setUI(option);
            System.out.println((root.getContext(r).getRegion()==Region.ROOT_PANE) + "/" +
                (tool.getContext(b).getRegion()==Region.TOOL_BAR) + "/" +
                (option.getContext(p).getRegion()==Region.OPTION_PANE));
            Dimension min = option.getMinimumOptionPaneSize();
            System.out.println(min.width + "/" + min.height + "/" + p.getComponentCount() + "/" +
                p.getComponent(1).getName() + "/" + p.getComponent(2).getPreferredSize().height);
            b.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            for (int j=0;j<2;j++) {
                if (j==1) b.add(Box.createHorizontalGlue());
                JLabel c = new JLabel();
                c.setPreferredSize(new Dimension(40,20));
                c.setMinimumSize(new Dimension(10,10));
                b.add(c);
            }
            System.out.println(b.getLayout().preferredLayoutSize(b).width);
            layout(b,106);
            layout(b,76);
            b.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
            layout(b,106);
            Graphics g = new BufferedImage(106,32,BufferedImage.TYPE_INT_RGB).getGraphics();
            tool.update(g,b);
            g.dispose();
            r.setUI(null);
            b.setUI(null);
            p.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
