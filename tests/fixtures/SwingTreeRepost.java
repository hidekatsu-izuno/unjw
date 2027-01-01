import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;

public class SwingTreeRepost {
    static class Log extends MouseAdapter {
        void log(MouseEvent e) {
            System.out.println(e.getID() + "/" + e.getX() + "/" + e.getY() + "/" + e.getClickCount()
                + "/" + e.getButton() + "/" + e.getWhen());
        }
        public void mousePressed(MouseEvent e) { log(e); }
        public void mouseDragged(MouseEvent e) { log(e); }
        public void mouseReleased(MouseEvent e) { log(e); }
        public void mouseClicked(MouseEvent e) { log(e); }
    }
    static MouseEvent event(Component source, int id, int x, int y) {
        return new MouseEvent(source, id, 1200L, 0, x, y, 1, false, MouseEvent.BUTTON1);
    }
    public static void main(String[] args) {
        JPanel source = new JPanel(null);
        source.setSize(110, 60);
        JLabel dest = new JLabel();
        source.add(dest);
        dest.setBounds(14, 8, 60, 25);
        Log listener = new Log();
        dest.addMouseListener(listener);
        dest.addMouseMotionListener(listener);
        BasicTreeUI ui = new BasicTreeUI();
        int count = source.getMouseListeners().length;
        BasicTreeUI.MouseInputHandler handler = ui.new MouseInputHandler(
                source, dest, event(source, MouseEvent.MOUSE_PRESSED, 16, 10));
        System.out.println(source.getMouseListeners().length - count);
        handler.mouseDragged(event(source, MouseEvent.MOUSE_DRAGGED, 19, 23));
        handler.mouseClicked(event(source, MouseEvent.MOUSE_CLICKED, 27, 22));
        handler.mouseReleased(event(source, MouseEvent.MOUSE_RELEASED, 51, 19));
        handler.mouseClicked(event(source, MouseEvent.MOUSE_CLICKED, 31, 15));
        System.out.println(source.getMouseListeners().length - count);
    }
}
