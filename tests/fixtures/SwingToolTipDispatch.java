import java.awt.event.*;
import javax.swing.*;

public class SwingToolTipDispatch {
    static void count(JComponent component, MouseMotionListener listener) {
        int count = 0;
        for (MouseMotionListener l : component.getMouseMotionListeners()) {
            if (l == listener) count++;
        }
        System.out.println(count);
    }
    public static void main(String[] args) {
        JLabel label = new JLabel("label");
        label.setSize(48, 20);
        ToolTipManager manager = ToolTipManager.sharedInstance();
        manager.setInitialDelay(60000);
        manager.registerComponent(label);
        MouseEvent enter = new MouseEvent(label, MouseEvent.MOUSE_ENTERED, 16L, 0, 10, 10, 0, false);
        count(label, manager);
        manager.mouseEntered(enter);
        manager.mouseEntered(enter);
        count(label, manager);
        manager.mouseMoved(new MouseEvent(label, MouseEvent.MOUSE_MOVED, 20L, 0, 18, 11, 0, false));
        manager.mouseExited(new MouseEvent(label, MouseEvent.MOUSE_EXITED, 28L, 0, 48, 11, 0, false));
        count(label, manager);
        manager.unregisterComponent(label);
        JMenuItem item = new JMenuItem("item");
        int keys = item.getMenuKeyListeners().length;
        manager.registerComponent(item);
        manager.registerComponent(item);
        System.out.println(item.getMenuKeyListeners().length - keys);
        manager.unregisterComponent(item);
        System.out.println(item.getMenuKeyListeners().length - keys);
    }
}
