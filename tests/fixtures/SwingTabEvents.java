import java.awt.Rectangle;
import java.awt.event.ActionEvent;
import java.awt.event.MouseEvent;
import javax.swing.JLabel;
import javax.swing.JTabbedPane;
import javax.swing.KeyStroke;
import javax.swing.plaf.basic.BasicTabbedPaneUI;

public class SwingTabEvents extends BasicTabbedPaneUI {
    void action(String key) {
        tabPane.getActionMap().get(key).actionPerformed(new ActionEvent(tabPane, ActionEvent.ACTION_PERFORMED, "c"));
        System.out.println(tabPane.getSelectedIndex() + "/" + getFocusIndex());
    }
    void check() {
        System.out.println(tabPane.getInputMap().get(KeyStroke.getKeyStroke("RIGHT")));
        action("navigateNext");
        action("navigateRight");
        action("navigatePrevious");
        action("navigatePageUp");
        action("setSelectedIndex");
        for (int i=0; i<3; i++) {
            Rectangle r = getTabBounds(tabPane, i);
            createMouseListener().mousePressed(new MouseEvent(tabPane, MouseEvent.MOUSE_PRESSED,
                1L, 0, r.x+r.width/2, r.y+r.height/2, 1, false));
            System.out.println(tabPane.getSelectedIndex() + "/" + getFocusIndex());
        }
    }
    public static void main(String[] args) {
        JTabbedPane pane = new JTabbedPane();
        SwingTabEvents ui = new SwingTabEvents();
        pane.setUI(ui);
        pane.addTab("A",new JLabel("first"));
        pane.addTab("B",new JLabel("second"));
        pane.addTab("C",new JLabel("third"));
        pane.setEnabledAt(1,false);
        pane.setMnemonicAt(2,'C');
        pane.setSize(270,120);
        pane.doLayout();
        int before = pane.getChangeListeners().length;
        pane.setUI(new BasicTabbedPaneUI());
        pane.setUI(ui);
        System.out.println(before == pane.getChangeListeners().length);
        pane.doLayout();
        ui.check();
    }
}
