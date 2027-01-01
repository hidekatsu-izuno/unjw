import java.awt.*;
import java.awt.event.*;
import java.util.Arrays;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.tree.*;

public class SwingTreeMouse {
    static class UI extends BasicTreeUI {
        MouseListener mouse() { return new MouseHandler(); }
        // The headless toolkit has no platform menu shortcut mask.
        protected boolean isToggleSelectionEvent(MouseEvent e) {
            return SwingUtilities.isLeftMouseButton(e) && e.isControlDown();
        }
    }
    static class Cell extends JLabel implements TreeCellRenderer {
        public Component getTreeCellRendererComponent(JTree tree, Object value, boolean selected,
                boolean expanded, boolean leaf, int row, boolean focus) { return this; }
        public Dimension getPreferredSize() { return new Dimension(45,16); }
    }
    static void click(JTree t, MouseListener mouse, int row, int dx, int count, int modifiers) {
        Rectangle r = t.getRowBounds(row);
        int x = r.x + dx, y = r.y + 5;
        MouseEvent e = new MouseEvent(t, MouseEvent.MOUSE_PRESSED, 1L, modifiers, x, y,
                count, false, MouseEvent.BUTTON1);
        mouse.mousePressed(e);
        mouse.mouseReleased(new MouseEvent(t, MouseEvent.MOUSE_RELEASED, 2L, modifiers,
                x, y, count, false, MouseEvent.BUTTON1));
        System.out.println(t.getRowCount() + "/" + Arrays.toString(t.getSelectionRows())
                + "/" + t.getLeadSelectionRow() + "/" + t.getRowForPath(t.getAnchorSelectionPath()));
    }
    public static void main(String[] args) {
        JTree t = new JTree();
        t.setSize(150,160);
        t.setRowHeight(16);
        t.setCellRenderer(new Cell());
        UI ui = new UI();
        t.setUI(ui);
        MouseListener mouse = ui.mouse();
        click(t,mouse,1,4,1,0);
        click(t,mouse,3,4,1,InputEvent.SHIFT_DOWN_MASK);
        click(t,mouse,2,4,1,0);
        click(t,mouse,1,4,1,InputEvent.CTRL_DOWN_MASK);
        click(t,mouse,2,4,1,InputEvent.CTRL_DOWN_MASK);
        click(t,mouse,1,4,2,0);
        click(t,mouse,3,4,1,0);
        click(t,mouse,1,-12,1,0);
        click(t,mouse,2,70,1,0);
        t.setToggleClickCount(1);
        click(t,mouse,2,4,1,0);
        t.setEnabled(false);
        click(t,mouse,1,4,1,0);
    }
}
