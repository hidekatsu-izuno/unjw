import java.awt.Rectangle;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;

public class SwingTreeUIHandlers extends BasicTreeUI {
    int changes;
    @Override protected void updateSize() { changes++; super.updateSize(); }
    class Tracker extends ComponentHandler {
        JScrollPane pane() { return getScrollPane(); }
        @Override protected void startTimer() { System.out.println("start"); }
    }
    static class Tree extends JTree {
        int paints;
        @Override public void repaint(Rectangle r) { paints++; }
    }
    public static void main(String[] args) {
        SwingTreeUIHandlers ui = new SwingTreeUIHandlers();
        Tree tree = new Tree();
        tree.setUI(ui);
        tree.setSelectionRow(0);
        tree.setLeadSelectionPath(tree.getPathForRow(0));
        tree.paints=0;
        FocusHandler f = ui.new FocusHandler();
        f.focusGained(null);
        f.focusLost(null);
        System.out.println(tree.paints);
        Tracker tracker = ui.new Tracker();
        ui.changes=0;
        tracker.componentMoved(null);
        System.out.println((tracker.pane()==null)+"/"+ui.changes);
        JScrollPane pane = new JScrollPane(tree);
        System.out.println(tracker.pane()==pane);
        pane.getVerticalScrollBar().setValueIsAdjusting(true);
        ui.changes=0;
        tracker.componentMoved(null);
        tracker.actionPerformed(null);
        System.out.println(ui.changes);
        pane.getVerticalScrollBar().setValueIsAdjusting(false);
        ui.changes=0;
        tracker.actionPerformed(null);
        System.out.println(ui.changes);
    }
}
