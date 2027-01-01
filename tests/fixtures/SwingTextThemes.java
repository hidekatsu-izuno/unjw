import java.awt.Color;
import java.awt.Font;
import java.awt.Graphics;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.metal.*;
import javax.swing.plaf.synth.*;
import javax.swing.text.*;

public class SwingTextThemes {
    static class Painter extends SynthPainter {
        int borders;
        int backgrounds;
        public void paintTextFieldBorder(SynthContext context, Graphics g, int x, int y, int w, int h) {
            borders++;
            System.out.println(context.getRegion().getName() + "/" + x + "/" + y + "/" + w + "/" + h);
        }
        public void paintTextFieldBackground(SynthContext context, Graphics g, int x, int y, int w, int h) {
            backgrounds++;
        }
    }
    static class Style extends SynthStyle {
        final Painter painter = new Painter();
        protected Color getColorForState(SynthContext context, ColorType color) { return Color.RED; }
        protected Font getFontForState(SynthContext context) { return new Font("Dialog", Font.PLAIN, 12); }
        public SynthPainter getPainter(SynthContext context) { return painter; }
        public Object get(SynthContext context, Object key) {
            if ("size".equals(key)) return Integer.valueOf(15);
            return null;
        }
    }
    public static void main(String[] args) {
        JTextField field = new JTextField("demo");
        Element line = field.getDocument().getDefaultRootElement();
        field.updateUI();
        System.out.println(field.getUI() instanceof MetalTextFieldUI);
        System.out.println(MetalTextFieldUI.createUI(field) instanceof MetalTextFieldUI);
        System.out.println(new MetalTextFieldUI().create(line) instanceof FieldView);
        System.out.println(SynthTextAreaUI.createUI(null) instanceof SynthUI);
        System.out.println(SynthTextPaneUI.createUI(null) instanceof SynthEditorPaneUI);
        System.out.println(SynthFormattedTextFieldUI.createUI(null) instanceof SynthTextFieldUI);
        System.out.println(new SynthPasswordFieldUI().create(line) instanceof PasswordView);
        final Style style = new Style();
        SynthContext context = new SynthContext(field, Region.TEXT_FIELD, style, SynthConstants.ENABLED);
        System.out.println((context.getComponent() == field) + "/" + (context.getStyle() == style));
        System.out.println(context.getComponentState() + "/" + Region.TEXT_FIELD.isSubregion() +
                "/" + Region.SCROLL_BAR_THUMB.isSubregion());
        System.out.println(ColorType.TEXT_FOREGROUND + "/" + ColorType.TEXT_BACKGROUND + "/" + ColorType.MAX_COUNT);
        System.out.println(style.getInt(context,"size",-1) + "/" + style.getBoolean(context,"size",true));
        Graphics g = new BufferedImage(120,40,2).getGraphics();
        g.setClip(0,0,120,40);
        SynthTextFieldUI ui = new SynthTextFieldUI();
        ui.paintBorder(context, g, 2, 3, 50, 24);
        System.out.println(style.painter.borders);
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        try {
            SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
                public SynthStyle getStyle(JComponent c, Region r) { return style; }
            });
            System.out.println(SynthLookAndFeel.getRegion(field) == Region.TEXT_FIELD);
            System.out.println(SynthLookAndFeel.getStyle(field,Region.TEXT_FIELD) == style);
            field.setSize(120,40);
            field.setUI(ui);
            SynthContext installed = ui.getContext(field);
            System.out.println((installed.getRegion() == Region.TEXT_FIELD) + "/" + (installed.getStyle() == style));
            field.setEnabled(false);
            System.out.println(ui.getContext(field).getComponentState() == SynthConstants.DISABLED);
            ui.update(g, field);
            System.out.println(style.painter.backgrounds);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
            g.dispose();
        }
    }
}
