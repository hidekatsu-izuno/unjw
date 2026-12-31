import java.io.ByteArrayOutputStream;
import java.io.InputStream;

public class NativeLoaderProbe extends ClassLoader {
    private final String file;

    NativeLoaderProbe(String file) { this.file = file; }

    protected String findLibrary(String name) {
        System.out.println("find " + name);
        if (name.equals("relative")) return "relative.so";
        if (name.equals("absent")) return file + ".missing";
        if (name.equals("custom")) return file;
        if (name.equals("error")) throw new IllegalStateException("loader error");
        return null;
    }

    public static class Child implements Runnable {
        private static native int owned();
        public void run() {
            for (String name : new String[]{"dir/file", "relative", "absent", "error", "custom", "unjwprobe"}) {
                try {
                    if (name.equals("custom") || name.equals("relative"))
                        Runtime.getRuntime().loadLibrary(name);
                    else System.loadLibrary(name);
                    System.out.println("loaded " + name);
                } catch (UnsatisfiedLinkError e) {
                    System.out.println(e.getMessage());
                } catch (IllegalStateException e) {
                    System.out.println(e.getMessage());
                }
            }
            System.out.println("owner " + owned());
            try {
                System.class.getMethod("loadLibrary", String.class).invoke(null, "custom");
                System.out.println("reflect loaded");
            } catch (ReflectiveOperationException e) {
                throw new AssertionError(e);
            }
        }
    }

    public static class Denied implements Runnable {
        public void run() {
            try {
                System.loadLibrary("custom");
                throw new AssertionError("unexpected native access");
            } catch (RuntimeException e) {
                System.out.println("direct " + e.getClass().getName());
            }
            try {
                System.class.getMethod("loadLibrary", String.class).invoke(null, "custom");
                throw new AssertionError("unexpected reflective access");
            } catch (ReflectiveOperationException e) {
                System.out.println("reflective " + e.getCause().getClass().getName());
            }
        }
    }

    private void start(String resource) throws Exception {
        try (InputStream in = getResourceAsStream(resource)) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buf = new byte[4096];
            int n;
            while ((n = in.read(buf)) != -1) bytes.write(buf, 0, n);
            Class<?> child = defineClass(null, bytes.toByteArray(), 0, bytes.size());
            ((Runnable)child.getConstructor().newInstance()).run();
        }
    }

    public static void main(String[] args) throws Exception {
        NativeLoaderProbe owner = new NativeLoaderProbe(args[0]);
        if (args.length == 2 && args[1].equals("deny")) {
            owner.start("Denied.bin");
            return;
        }
        owner.start("Child.bin");
        if (args.length == 2) {
            owner.start("Lookup.bin");
            new NativeLoaderProbe(args[0]).start("Lookup.bin");
        }
        try {
            System.load(args[0]);
            throw new AssertionError("cross-loader registration");
        } catch (UnsatisfiedLinkError expected) {
            System.out.println(expected.getMessage());
        }
        // Keep the loader live until after the second registration attempt.
        System.out.println(owner.file.equals(args[0]));
    }
}
