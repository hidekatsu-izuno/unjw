import javax.swing.*;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
import javax.swing.plaf.synth.*;
import java.awt.*;

public class SwingSynthTabs {
    static class Tabs extends SynthTabbedPaneUI {
        void check() {
            SynthContext context = getContext(tabPane);
            System.out.println((context.getComponent() == tabPane) + "/" +
                (context.getRegion() == Region.TABBED_PANE) + "/" + (context.getStyle() != null));
            int placement = tabPane.getTabPlacement();
            Insets insets = getTabInsets(placement, 0);
            System.out.println(insets.top + "/" + insets.left + "/" + insets.bottom + "/" + insets.right);
            System.out.println(calculateTabWidth(placement, 0, getFontMetrics()) - insets.left - insets.right);
            System.out.println(getTabLabelShiftX(placement, 0, true) + "/" +
                getTabLabelShiftY(placement, 0, true));
            setRolloverTab(1);
            System.out.println(getRolloverTab());
        }
    }
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        JTabbedPane pane = new JTabbedPane();
        pane.addTab("first", new JPanel());
        pane.addTab("last", new JPanel());
        JPanel header = new JPanel();
        header.setPreferredSize(new Dimension(63, 21));
        pane.setTabComponentAt(0, header);
        System.out.println(SynthTabbedPaneUI.createUI(pane).getClass() == SynthTabbedPaneUI.class);
        Tabs ui = new Tabs();
        pane.setUI(ui);
        ui.check();
        pane.setUI(null);
    }
}
