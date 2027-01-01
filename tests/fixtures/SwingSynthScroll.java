import javax.swing.*;
import javax.swing.plaf.synth.*;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
public class SwingSynthScroll {
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        JScrollBar bar = new JScrollBar();
        SynthScrollBarUI ui = new SynthScrollBarUI();
        bar.setUI(ui);
        System.out.println(ui.getContext(bar).getRegion() == Region.SCROLL_BAR);
        System.out.println(ui.getContext(bar).getComponent() == bar);
        System.out.println(ui.getSupportsAbsolutePositioning() + "/" + bar.getComponentCount());
        JScrollPane pane = new JScrollPane();
        SynthScrollPaneUI p = new SynthScrollPaneUI();
        pane.setUI(p);
        System.out.println(p.getContext(pane).getRegion() == Region.SCROLL_PANE);
        System.out.println(p.getContext(pane).getStyle() != null);
        pane.setUI(null);
        bar.setUI(null);
        System.out.println(bar.getComponentCount());
    }
}
