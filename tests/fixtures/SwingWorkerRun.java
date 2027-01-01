import javax.swing.SwingWorker;
import java.util.concurrent.*;

public class SwingWorkerRun extends SwingWorker<String,Integer> {
    int calls;
    boolean fail;
    protected String doInBackground() {
        calls++;
        if (fail) throw new IllegalStateException("background");
        setProgress(77);
        return getState().name();
    }
    public static void main(String[] args) throws Exception {
        SwingWorkerRun job = new SwingWorkerRun();
        System.out.println(job.getState() + "/" + job.getProgress() + "/" + job.isDone());
        try { job.setProgress(-1); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { job.setProgress(101); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        job.run();
        job.run();
        System.out.println(job.get() + "/" + job.getState() + "/" + job.calls + "/" + job.getProgress()
            + "/" + job.get(0, TimeUnit.SECONDS) + "/" + job.cancel(false));
        SwingWorkerRun stopped = new SwingWorkerRun();
        System.out.println(stopped.cancel(false) + "/" + stopped.isCancelled() + "/" + stopped.getState());
        stopped.run();
        try { stopped.get(); } catch (CancellationException e) { System.out.println("cancelled/" + stopped.calls); }
        SwingWorkerRun broken = new SwingWorkerRun();
        broken.fail = true;
        broken.run();
        try { broken.get(); } catch (ExecutionException e) {
            System.out.println(broken.getState() + "/" + e.getCause().getMessage());
        }
    }
}
