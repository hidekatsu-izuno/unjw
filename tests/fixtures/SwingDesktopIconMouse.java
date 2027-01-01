import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicDesktopIconUI;

public class SwingDesktopIconMouse {
    static class Manager extends DefaultDesktopManager {
        public void beginDraggingFrame(JComponent frame) { System.out.println("start"); }
        public void endDraggingFrame(JComponent frame) { System.out.println("end"); }
        public void dragFrame(JComponent icon, int x, int y) { System.out.println(x + "/" + y); }
    }
    static MouseEvent event(JComponent icon, int id, int x, int y) {
        // Supply coordinates in one fixed space. With no source or destination
        // to convert, SwingUtilities.convertPoint needs no enclosing Window.
        return new MouseEvent(icon, id, 0L, 0, x, y, 1, false) {
            @Override public Object getSource() { return null; }
        };
    }
    public static void main(String[] args) throws Exception {
        JDesktopPane pane = new JDesktopPane();
        pane.setSize(400, 200);
        JInternalFrame frame = new JInternalFrame("Doc", true, true, true, true);
        pane.add(frame);
        frame.setIcon(true);
        JInternalFrame.JDesktopIcon icon = frame.getDesktopIcon();
        BasicDesktopIconUI ui = new BasicDesktopIconUI();
        icon.setUI(ui);
        icon.setBounds(20, 25, 90, 24);
        pane.setDesktopManager(new Manager());
        BasicDesktopIconUI.MouseInputHandler mouse = ui.new MouseInputHandler();
        mouse.mousePressed(event(icon, MouseEvent.MOUSE_PRESSED, 4, 3));
        mouse.mouseDragged(event(icon, MouseEvent.MOUSE_DRAGGED, 11, 13));
        mouse.mouseReleased(event(icon, MouseEvent.MOUSE_RELEASED, 11, 13));
        mouse.moveAndRepaint(icon, 15, 19, 80, 26);
        System.out.println(icon.getX() + "/" + icon.getY() + "/" + icon.getWidth());
        ui.deiconize();
        System.out.println(frame.isIcon());
    }
}
