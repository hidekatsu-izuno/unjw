import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingUtilityEvents {
    static void dump(MouseEvent e, Component dest) {
        System.out.println(e.getClass().getName() + " " + (dest == e.getSource())
            + " " + e.getX() + "," + e.getY() + " " + e.getXOnScreen() + "," + e.getYOnScreen()
            + " " + e.getClickCount() + " " + e.getWhen() + " " + e.isPopupTrigger() + " " + e.getButton());
    }
    public static void main(String[] args) {
        JPanel parent = new JPanel(null);
        JPanel src = new JPanel(null);
        JPanel dest = new JPanel(null);
        parent.add(src);
        parent.add(dest);
        src.setBounds(20, 17, 40, 30);
        dest.setBounds(8, 10, 100, 100);
        MouseEvent e = new MouseEvent(src, 501, 111, 0, 3, 7, 33, 44, 1, true, 1);
        dump(SwingUtilities.convertMouseEvent(src, e, dest), dest);
        MouseWheelEvent wheel = new MouseWheelEvent(src, 507, 222, 0, 1, 2, 77, 88, 0, false, 0, 4, -1, -0.75);
        MouseWheelEvent copy = (MouseWheelEvent)SwingUtilities.convertMouseEvent(src, wheel, dest);
        dump(copy, dest);
        System.out.println(copy.getScrollAmount() + "/" + copy.getWheelRotation() + "/" + copy.getPreciseWheelRotation());
        MenuElement[] path = {new JMenuItem("entry")};
        MenuSelectionManager manager = new MenuSelectionManager();
        MenuDragMouseEvent menu = new MenuDragMouseEvent(src, 506, 333, 0, 4, 5, 80, 70, 0, false, path, manager);
        MenuDragMouseEvent drag = (MenuDragMouseEvent) SwingUtilities.convertMouseEvent(src, menu, dest);
        dump(drag, dest);
        System.out.println((drag.getPath() == path) + "/" + (drag.getMenuSelectionManager() == manager));
        System.out.println(SwingUtilities.findFocusOwner(src) == null);
        JViewport viewport = new JViewport();
        JPanel view = new JPanel();
        viewport.setView(new JLayer<JComponent>(new JLayer<JPanel>(view)));
        System.out.println(SwingUtilities.getUnwrappedView(viewport) == view);
        System.out.println(SwingUtilities.getUnwrappedParent(view) == viewport);
        System.out.println(SwingUtilities.getAccessibleAt(dest, new Point(2, 3)) == dest);
        System.out.println(SwingUtilities.getAccessibleAt(dest, new Point(-1, 2)) == null);
    }
}
