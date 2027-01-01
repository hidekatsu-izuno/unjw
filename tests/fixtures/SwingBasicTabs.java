import java.awt.Insets;
import java.awt.Rectangle;
import javax.swing.JLabel;
import javax.swing.JTabbedPane;
import javax.swing.plaf.basic.BasicTabbedPaneUI;

public class SwingBasicTabs extends BasicTabbedPaneUI {
    void arrays() {
        assureRectsCreated(2);
        Rectangle first = rects[0];
        first.x = 19;
        assureRectsCreated(4);
        System.out.println((rects[0] == first) + "/" + rects[0].x + "/" + rects.length + "/" + rects[3].width);
        assureRectsCreated(1);
        System.out.println(rects[0] == first);
        tabRuns[0] = 4;
        runCount = 1;
        expandTabRunsArray();
        System.out.println(tabRuns.length + "/" + tabRuns[0]);
        runCount = 0;
    }
    void measures() {
        int placement = tabPane.getTabPlacement();
        Insets tab = getTabInsets(placement, 0);
        Insets pad = getSelectedTabPadInsets(placement);
        System.out.println(textIconGap + "/" + tabRunOverlay + "/" + tab.left + "/" + tab.right + "/" + pad.bottom);
        System.out.println(getTabRunIndent(placement, 0) + "/" + shouldRotateTabRuns(placement));
        System.out.println(calculateMaxTabHeight(placement) + "/" + calculateMaxTabWidth(placement)
            + "/" + calculateTabAreaWidth(placement, 0, 12) + "/" + calculateTabAreaHeight(placement, 2, 18));
        for (int side = 1; side <= 4; side++) {
            Insets v = new Insets(0, 0, 0, 0);
            rotateInsets(new Insets(1,2,3,4), v, side);
            System.out.println(v.top + "/" + v.left + "/" + v.bottom + "/" + v.right);
        }
        System.out.println(getRolloverTab());
        setRolloverTab(1);
        System.out.println(getRolloverTab());
        System.out.println(getMinimumSize(tabPane) == null && getMaximumSize(tabPane) == null);
        System.out.println(getBaselineResizeBehavior(tabPane));
        System.out.println(getIconForTab(0) == null && getTextViewForTab(0) == null);
        System.out.println(createScrollButton(EAST) != null);
        try { createScrollButton(2); }
        catch (IllegalArgumentException expected) { System.out.println("direction"); }
    }
    public static void main(String[] args) {
        SwingBasicTabs ui = new SwingBasicTabs();
        ui.arrays();
        JTabbedPane tabs = new JTabbedPane();
        tabs.addTab("One", new JLabel("first"));
        tabs.addTab("Two", new JLabel("second"));
        tabs.setUI(ui);
        tabs.setSize(250,100);
        ui.measures();
        tabs.setUI(null);
        System.out.println(ui.tabPane == null && ui.tabInsets == null && ui.mouseListener == null);
    }
}
