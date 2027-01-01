import java.awt.FontMetrics;
import java.awt.Insets;
import java.awt.Rectangle;
import javax.swing.JTabbedPane;
import javax.swing.JPanel;
import javax.swing.plaf.basic.BasicTabbedPaneUI;

public class SwingTabGeometry extends BasicTabbedPaneUI {
    protected int calculateTabWidth(int placement, int index, FontMetrics fm) {
        return 37 + 8*index;
    }
    protected int calculateTabHeight(int placement, int index, int fontHeight) {
        return 20 + 4*index;
    }
    protected Insets getTabAreaInsets(int placement) { return new Insets(3, 4, 5, 6); }
    protected Insets getContentBorderInsets(int placement) { return new Insets(7, 8, 9, 10); }
    protected Insets getSelectedTabPadInsets(int placement) { return new Insets(1, 2, 3, 4); }
    void dump(Rectangle r) {
        System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);
    }
    void check(int placement) {
        tabPane.setTabPlacement(placement);
        tabPane.doLayout();
        for (int i=0; i<3; i++) dump(tabPane.getBoundsAt(i));
        dump(tabPane.getSelectedComponent().getBounds());
    }
    public static void main(String[] args) {
        JTabbedPane pane = new JTabbedPane();
        for (int i=0; i<3; i++) pane.addTab("custom", new JPanel());
        SwingTabGeometry ui = new SwingTabGeometry();
        pane.setUI(ui);
        pane.setSelectedIndex(1);
        pane.setSize(230, 165);
        for (int i=1; i<=4; i++) ui.check(i);
    }
}
