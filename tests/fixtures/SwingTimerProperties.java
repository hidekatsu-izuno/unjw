import javax.swing.Timer;
import java.awt.event.*;

public class SwingTimerProperties extends Timer {
    SwingTimerProperties(ActionListener listener) { super(90, listener); }
    void dispatch() { fireActionPerformed(new ActionEvent(this, 0, getActionCommand())); }
    public static void main(String[] args) {
        ActionListener listener = e -> System.out.println("first/" + e.getActionCommand());
        SwingTimerProperties timer = new SwingTimerProperties(listener);
        System.out.println(timer.getDelay() + "/" + timer.getInitialDelay() + "/" + timer.isCoalesce()
            + "/" + timer.isRepeats() + "/" + timer.getActionCommand());
        timer.setDelay(30);
        timer.setInitialDelay(200);
        timer.setCoalesce(false);
        timer.setRepeats(false);
        timer.setActionCommand("tick");
        try { timer.setInitialDelay(-1); } catch (IllegalArgumentException ex) { System.out.println("invalid"); }
        System.out.println(timer.getDelay() + "/" + timer.getInitialDelay() + "/" + timer.isCoalesce()
            + "/" + timer.isRepeats() + "/" + timer.getActionCommand());
        timer.addActionListener(e -> System.out.println("second/" + (e.getSource() == timer)));
        System.out.println(timer.getListeners(ActionListener.class).length);
        timer.dispatch();
        timer.removeActionListener(listener);
        System.out.println(timer.getActionListeners().length);
        timer.dispatch();
        Timer.setLogTimers(true);
        System.out.println(Timer.getLogTimers());
        Timer.setLogTimers(false);
    }
}
