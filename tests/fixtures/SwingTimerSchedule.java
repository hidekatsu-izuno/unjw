import javax.swing.Timer;
import java.awt.EventQueue;

public class SwingTimerSchedule {
    public static void main(String[] args) throws Exception {
        Timer timer = new Timer(60000, e -> {
            System.out.println("event/" + e.getID() + "/" + e.getActionCommand() + "/" + EventQueue.isDispatchThread());
        });
        timer.setActionCommand("scheduled");
        timer.setRepeats(false);
        System.out.println(timer.isRunning());
        timer.start();
        timer.start();
        System.out.println(timer.isRunning());
        timer.restart();
        System.out.println(timer.isRunning());
        timer.stop();
        System.out.println(timer.isRunning());
        timer.setInitialDelay(1);
        timer.start();
        Thread.sleep(150);
    }
}
