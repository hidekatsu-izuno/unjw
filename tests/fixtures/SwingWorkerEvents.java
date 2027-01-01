import javax.swing.SwingWorker;
import java.awt.EventQueue;
import java.beans.PropertyChangeListener;
import java.util.List;

public class SwingWorkerEvents extends SwingWorker<String,String> {
    protected String doInBackground() {
        publish("one");
        setProgress(10);
        publish("two", "three");
        setProgress(100);
        return "ok";
    }
    protected void process(List<String> values) {
        System.out.println(values + "/" + EventQueue.isDispatchThread());
    }
    protected void done() {
        System.out.println("done/" + EventQueue.isDispatchThread());
    }
    public static void main(String[] args) throws Exception {
        SwingWorkerEvents job = new SwingWorkerEvents();
        PropertyChangeListener unused = e -> System.out.println("removed");
        job.addPropertyChangeListener(unused);
        job.removePropertyChangeListener(unused);
        job.addPropertyChangeListener(e -> System.out.println(e.getPropertyName() + "/"
            + e.getOldValue() + "/" + e.getNewValue() + "/" + EventQueue.isDispatchThread()));
        job.execute();
        if (!"ok".equals(job.get())) throw new AssertionError();
        Thread.sleep(250);
    }
}
