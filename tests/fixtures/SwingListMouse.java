import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.MouseInputListener;
import javax.swing.plaf.basic.BasicListUI;

public class SwingListMouse {
    static class UI extends BasicListUI {
        MouseInputListener mouse() { return mouseInputListener; }
        void next() { selectNextIndex(); }
        void prev() { selectPreviousIndex(); }
    }
    static boolean registered(JList<String> list, MouseInputListener h) {
        for (MouseListener m : list.getMouseListeners()) {
            if (m == h) {
                for (MouseMotionListener l : list.getMouseMotionListeners()) if (l == h) return true;
            }
        }
        return false;
    }
    static void report(JList<String> list) {
        System.out.println(list.getSelectedIndex() + "/" + list.getValueIsAdjusting());
    }
    public static void main(String[] args) {
        JList<String> list = new JList<>(new String[]{"a","b","c","d"});
        list.setSize(90,80);
        list.setFixedCellWidth(90);
        list.setFixedCellHeight(20);
        UI ui = new UI();
        list.setUI(ui);
        MouseInputListener h = ui.mouse();
        System.out.println(registered(list,h));
        ui.next();
        ui.next();
        report(list);
        ui.prev();
        report(list);
        MouseEvent press = new MouseEvent(list,501,100L,InputEvent.BUTTON1_DOWN_MASK,85,25,1,false,1);
        MouseEvent release = new MouseEvent(list,502,130L,0,85,25,1,false,1);
        list.setEnabled(false);
        h.mousePressed(press);
        report(list);
        list.setEnabled(true);
        list.putClientProperty("List.isFileList", Boolean.TRUE);
        h.mousePressed(press);
        report(list);
        h.mouseReleased(release);
        report(list);
        press.consume();
        h.mousePressed(press);
        report(list);
        list.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println(list.getInputMap().get(KeyStroke.getKeyStroke("LEFT")));
        list.setUI(new BasicListUI());
        System.out.println(registered(list,h));
    }
}
