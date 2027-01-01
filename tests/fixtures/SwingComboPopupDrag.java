import java.awt.Rectangle;
import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicComboPopup;

public class SwingComboPopupDrag {
    static class Popup extends BasicComboPopup {
        private boolean showing;
        Popup(JComboBox<Object> box) { super(box); showing = true; }
        public boolean isVisible() { return showing; }
        protected JList<Object> createList() {
            return new JList<Object>(comboBox.getModel()) {
                public void computeVisibleRect(Rectangle r) { r.setBounds(0, 10, 80, 30); }
                public Rectangle getVisibleRect() { return new Rectangle(0, 10, 80, 30); }
            };
        }
        protected MouseEvent convertMouseEvent(MouseEvent event) { return event; }
        protected void startAutoScrolling(int direction) {
            isAutoScrolling = true;
            scrollDirection = direction;
            System.out.println("start/" + direction);
        }
        protected void stopAutoScrolling() {
            System.out.println("stop/" + hasEntered);
            isAutoScrolling = false;
        }
        protected void updateListBoxSelectionForEvent(MouseEvent event, boolean scroll) {
            System.out.println("over/" + event.getY() + "/" + scroll);
        }
        void drag(int y) {
            getMouseMotionListener().mouseDragged(new MouseEvent(comboBox, MouseEvent.MOUSE_DRAGGED,
                    0L, 0, 4, y, 1, false));
        }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"a", "b", "c"});
        box.setSize(80, 8);
        Popup popup = new Popup(box);
        popup.drag(4);
        popup.drag(10);
        popup.drag(40);
        popup.drag(42);
        popup.drag(5);
        popup.drag(30);
        popup.getList().setSelectedIndex(2);
        popup.getMouseListener().mouseReleased(new MouseEvent(box, MouseEvent.MOUSE_RELEASED,
                0L, 0, 4, 30, 1, false));
        System.out.println(box.getSelectedIndex());
    }
}
