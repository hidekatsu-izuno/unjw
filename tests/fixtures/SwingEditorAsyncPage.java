import java.awt.EventQueue;
import java.io.ByteArrayInputStream;
import java.io.InputStream;
import java.net.URL;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import javax.swing.JEditorPane;
import javax.swing.text.AbstractDocument;

public class SwingEditorAsyncPage {
    static class Pane extends JEditorPane {
        volatile boolean background;
        protected InputStream getStream(URL url) {
            background = !EventQueue.isDispatchThread();
            return new ByteArrayInputStream(new byte[]{'o', 'k'});
        }
    }
    public static void main(String[] args) throws Exception {
        Pane pane = new Pane();
        ((AbstractDocument) pane.getDocument()).setAsynchronousLoadPriority(3);
        CountDownLatch loaded = new CountDownLatch(1);
        pane.addPropertyChangeListener("page", event -> {
            System.out.println(EventQueue.isDispatchThread() + "/" + pane.background);
            System.out.println(event.getNewValue() + "/" + pane.getText());
            loaded.countDown();
        });
        pane.setPage(new URL("file:/test-async"));
        if (!loaded.await(10, TimeUnit.SECONDS)) throw new AssertionError("page event timeout");
    }
}
