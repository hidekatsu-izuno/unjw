import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.synth.*;

public class SwingSynthSpinner {
    static class Painter extends SynthPainter {
        public void paintSpinnerBackground(SynthContext c, Graphics g, int x, int y, int w, int h) {
            System.out.println("background/" + w + "/" + h);
        }
        public void paintSpinnerBorder(SynthContext c, Graphics g, int x, int y, int w, int h) {
            System.out.println("border/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c, ColorType type) { return Color.GRAY; }
        protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN, 12); }
        public Object get(SynthContext c, Object key) {
            if ("Spinner.editorAlignment".equals(key)) return Integer.valueOf(SwingConstants.CENTER);
            if ("ArrowButton.size".equals(key)) return Integer.valueOf(12);
            return super.get(c, key);
        }
        public SynthPainter getPainter(SynthContext c) { return new Painter(); }
    }
    public static void main(String[] args) {
        JSpinner spinner = new JSpinner();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        final Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            SynthSpinnerUI ui = new SynthSpinnerUI();
            spinner.setUI(ui);
            spinner.setBorder(BorderFactory.createEmptyBorder(1, 2, 3, 4));
            spinner.setSize(80, 25);
            spinner.doLayout();
            JSpinner.DefaultEditor editor = (JSpinner.DefaultEditor)spinner.getEditor();
            System.out.println(editor.getName() + "/" + editor.getTextField().getHorizontalAlignment());
            System.out.println(spinner.getLayout() instanceof UIResource);
            for (int i = 0; i < 2; ++i) {
                Component c = spinner.getComponent(i);
                System.out.println(c.getName() + "/" + c.getWidth() + "/" + c.getHeight());
            }
            SynthContext context = ui.getContext(spinner);
            System.out.println((context.getRegion() == Region.SPINNER) + "/" + (context.getStyle() == style));
            Graphics g = new BufferedImage(80, 25, BufferedImage.TYPE_INT_ARGB).getGraphics();
            ui.update(g, spinner);
            ui.paintBorder(context, g, 2, 1, 76, 21);
            g.dispose();
            spinner.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
