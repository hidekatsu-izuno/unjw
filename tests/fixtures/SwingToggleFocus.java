import java.awt.event.FocusEvent;
import javax.swing.*;

public class SwingToggleFocus {
    static final class Target extends JToggleButton {
        int checked;
        public boolean isDisplayable() { checked++; return false; }
    }
    public static void main(String[] args) {
        ButtonGroup group = new ButtonGroup();
        Target chosen = new Target();
        JToggleButton other = new JToggleButton();
        group.add(chosen);
        group.add(other);
        chosen.setSelected(true);
        System.out.println(new FocusEvent(other, FocusEvent.FOCUS_GAINED).getCause());
        for (FocusEvent.Cause c : FocusEvent.Cause.values()) {
            FocusEvent e = new FocusEvent(other, FocusEvent.FOCUS_GAINED, false, chosen, c);
            chosen.checked = 0;
            other.requestFocus(c);
            boolean window = other.requestFocusInWindow(c);
            System.out.println(e.getCause() + " " + (e.getOppositeComponent() == chosen) + " " + window + " " + chosen.checked);
        }
        try { other.requestFocus(null); } catch (NullPointerException e) { System.out.println("null"); }
    }
}
