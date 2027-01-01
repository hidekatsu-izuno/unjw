import java.awt.Component;
import java.awt.EventQueue;
import java.awt.event.*;
import javax.swing.*;

public class SwingActionContext extends Component {
    private static final long WHEN = 4000000000000L;
    private static void exercise(DefaultButtonModel model) {
        model.setActionCommand("model");
        model.addActionListener(e -> System.out.println(e.getActionCommand() + "/"
                + (e.getWhen() == WHEN) + "/" + e.getModifiers()));
        model.setArmed(true);
        model.setPressed(true);
        model.setPressed(false);
    }

    public static void main(String[] args) throws Exception {
        exercise(new DefaultButtonModel());
        EventQueue.invokeAndWait(() -> {
            SwingActionContext source = new SwingActionContext();
            source.addMouseListener(new MouseAdapter() {
                public void mousePressed(MouseEvent e) {
                    System.out.println((EventQueue.getCurrentEvent() == e) + "/"
                            + (EventQueue.getMostRecentEventTime() == WHEN));
                    exercise(new DefaultButtonModel());
                    exercise(new JToggleButton.ToggleButtonModel());
                }
            });
            source.dispatchEvent(new MouseEvent(source, MouseEvent.MOUSE_PRESSED,
                    WHEN, InputEvent.SHIFT_DOWN_MASK, 3, 4, 3, 4, 1, false, MouseEvent.BUTTON1));
        });
        exercise(new DefaultButtonModel());
    }
}
