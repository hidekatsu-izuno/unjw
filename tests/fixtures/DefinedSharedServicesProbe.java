import java.io.InputStream;
import java.lang.management.ManagementFactory;
import java.net.ServerSocket;
import java.net.Socket;
import java.util.Timer;

public final class DefinedSharedServicesProbe extends ClassLoader {
    public static final class Reader {
        public static Object[] values() throws Exception {
            new Timer(true).cancel();
            try (Socket socket = new Socket(); ServerSocket server = new ServerSocket()) {
                return new Object[] {
                    ManagementFactory.getRuntimeMXBean().getInputArguments(),
                    socket.supportedOptions(), server.supportedOptions(),
                    String.class.getPackage(), sun.reflect.ReflectionFactory.getReflectionFactory()
                };
            }
        }
    }

    private Object[] read() throws Exception {
        try (InputStream input = getResourceAsStream("Reader.bin")) {
            byte[] bytes = input.readAllBytes();
            Class<?> type = defineClass("DefinedSharedServicesProbe$Reader", bytes, 0, bytes.length);
            return (Object[])type.getMethod("values").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        new Timer(true).cancel();
        try (Socket socket = new Socket(); ServerSocket server = new ServerSocket()) {
            Object[] main = {
                ManagementFactory.getRuntimeMXBean().getInputArguments(),
                socket.supportedOptions(), server.supportedOptions(),
                String.class.getPackage(), sun.reflect.ReflectionFactory.getReflectionFactory()
            };
            Object[] other = new DefinedSharedServicesProbe().read();
            for (int i = 0; i < main.length; i++) {
                if (main[i] == null || other[i] == null) throw new AssertionError(i);
                System.out.println(i + " same " + (main[i] == other[i]) + " equal " + main[i].equals(other[i]));
            }
            int cleaners = 0;
            for (Thread thread : Thread.getAllStackTraces().keySet()) {
                if (thread.getName().equals("Common-Cleaner")) cleaners++;
            }
            System.out.println("common cleaners " + cleaners);
        }
    }
}
