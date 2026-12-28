import java.io.*;
import java.net.*;
import java.util.logging.*;

public class CoreLibraryHandlerProbe {
    public static void main(String[] args) throws Exception {
        Thread thread = Thread.currentThread();
        ClassLoader previous = thread.getContextClassLoader();
        URL url = new File("handlers.jar").toURI().toURL();
        try (URLClassLoader loader = new URLClassLoader(new URL[]{url}, previous)) {
            thread.setContextClassLoader(loader);
            String config = "app.handlers=MissingHandler,ExternalHandler\n";
            LogManager.getLogManager().readConfiguration(new ByteArrayInputStream(config.getBytes("UTF-8")));
            Handler[] handlers = Logger.getLogger("app").getHandlers();
            if (handlers.length != 1 || handlers[0].getClass().getClassLoader() != loader) {
                throw new AssertionError("context handler");
            }
        } finally {
            thread.setContextClassLoader(previous);
        }
    }
}
