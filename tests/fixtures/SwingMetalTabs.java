import java.awt.Rectangle;
import javax.swing.JLabel;
import javax.swing.JTabbedPane;
import javax.swing.plaf.metal.MetalTabbedPaneUI;

public class SwingMetalTabs extends MetalTabbedPaneUI {
    void check() {
        TabbedPaneLayout layout = (TabbedPaneLayout)tabPane.getLayout();
        layout.calculateLayoutInfo();
        int p = tabPane.getTabPlacement();
        int count = tabPane.getTabCount();
        System.out.println(minTabWidth + "/" + getBaselineOffset() + "/" + getTabRunOverlay(p));
        System.out.println(runCount + "/" + rects.length + "/" + selectedRun + "/" + maxTabHeight);
        for (int run=0; run<runCount; run++) {
            System.out.println(tabRuns[run] + "/" + lastTabInRun(count, run) + "/" +
                getPreviousTabRun(run) + "/" + getNextTabRun(run) + "/" +
                shouldRotateTabRuns(p, run) + "/" + shouldPadTabRun(p, run));
        }
        for (int i=0; i<count; i++) {
            Rectangle target = new Rectangle();
            System.out.println(getRunForTab(count,i) + "/" + getNextTabIndexInRun(count,i)
                + "/" + getPreviousTabIndexInRun(count,i) + "/" + (target == getTabBounds(i,target))
                + "/" + target.equals(rects[i]) + "/" + getTabLabelShiftX(p,i,true)
                + "/" + getTabLabelShiftY(p,i,false));
        }
    }
    public static void main(String[] args) {
        JTabbedPane tabs = new JTabbedPane();
        SwingMetalTabs ui = new SwingMetalTabs();
        tabs.setUI(ui);
        for (int i=0; i<5; i++) tabs.addTab("Tab",new JLabel("body"));
        tabs.setSize(118,170);
        tabs.doLayout();
        ui.check();
        tabs.setTabPlacement(JTabbedPane.LEFT);
        tabs.doLayout();
        ui.check();
    }
}
