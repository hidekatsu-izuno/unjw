import java.awt.event.MouseEvent;
import javax.swing.JSlider;
import javax.swing.plaf.basic.BasicSliderUI;

public class SwingSliderMouse extends BasicSliderUI {
    SwingSliderMouse(JSlider s) { super(s); }
    MouseEvent event(int type, int x, int y, int button) {
        return new MouseEvent(slider, type, 1, MouseEvent.BUTTON1_DOWN_MASK, x, y, 1, false, button);
    }
    void report() {
        System.out.println(isDragging() + "/" + slider.getValueIsAdjusting() + "/" + slider.getValue());
    }
    void drag() {
        calculateGeometry();
        int y = thumbRect.y + thumbRect.height / 2;
        int x = xPositionForValue(slider.getValue());
        report();
        trackListener.mousePressed(event(MouseEvent.MOUSE_PRESSED, x, y, MouseEvent.BUTTON1));
        report();
        int target = xPositionForValue(75);
        trackListener.mouseDragged(event(MouseEvent.MOUSE_DRAGGED, target, y, MouseEvent.NOBUTTON));
        report();
        trackListener.mouseReleased(event(MouseEvent.MOUSE_RELEASED, target, y, MouseEvent.BUTTON1));
        report();
    }
    public static void main(String[] args) {
        JSlider s = new JSlider(0, 100, 25);
        s.setSize(211, 41);
        SwingSliderMouse ui = new SwingSliderMouse(s);
        s.setUI(ui);
        ui.drag();
        s.setEnabled(false);
        ui.drag();
    }
}
