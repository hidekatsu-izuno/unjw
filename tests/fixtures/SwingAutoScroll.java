import java.awt.Point;
import java.awt.Rectangle;
import java.awt.event.*;
import javax.swing.*;

public class SwingAutoScroll extends JComponent {
    public boolean isShowing() { return true; }
    public Rectangle getVisibleRect() { return new Rectangle(0, 0, 10, 10); }
    public Point getLocationOnScreen() { return new Point(40, 60); }
    MouseEvent mouse(int id, int x) {
        return new MouseEvent(this, id, 1, 0, x, 4, x + 40, 64, 0, false, 0);
    }
    void drag(int x) { processMouseMotionEvent(mouse(MouseEvent.MOUSE_DRAGGED, x)); }
    void check() {
        addMouseMotionListener(new MouseMotionAdapter() {
            public void mouseDragged(MouseEvent e) { System.out.println("drag " + e.getX()); }
        });
        setAutoscrolls(true);
        drag(1);
        drag(12);
        drag(13);
        drag(2);
        drag(3);
        drag(16);
        processMouseEvent(mouse(MouseEvent.MOUSE_RELEASED, 16));
        drag(4);
        drag(-8);
        processFocusEvent(new FocusEvent(this, FocusEvent.FOCUS_LOST));
        drag(5);
        setAutoscrolls(false);
        drag(22);
        drag(23);
    }
    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> new SwingAutoScroll().check());
    }
}
