import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.synth.*;

public class SwingViewportUI extends BasicViewportUI {
    int installs, removals;
    protected void installDefaults(JComponent c) { super.installDefaults(c); installs++; }
    protected void uninstallDefaults(JComponent c) { super.uninstallDefaults(c); removals++; }
    void run() {
        JViewport v = new JViewport();
        System.out.println((v.getUI() == createUI(v)) + "/" + (new JViewport().getUI() == createUI(null)));
        v.setOpaque(false);
        v.setUI(this);
        System.out.println(installs + "/" + v.isOpaque() + "/" + (v.getBorder() == null));
        v.setUI(null);
        System.out.println(removals);
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        final SynthStyle style = new SynthStyle() {
            protected Color getColorForState(SynthContext c, ColorType type) { return Color.RED; }
            protected Font getFontForState(SynthContext c) { return new Font(Font.DIALOG, Font.PLAIN, 12); }
        };
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            SynthViewportUI ui = new SynthViewportUI();
            v.setUI(ui);
            SynthContext ctx = ui.getContext(v);
            System.out.println((ctx.getComponent() == v) + "/" + (ctx.getRegion() == Region.VIEWPORT) + "/" + (ctx.getStyle() == style));
            v.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
    public static void main(String[] args) { new SwingViewportUI().run(); }
}
