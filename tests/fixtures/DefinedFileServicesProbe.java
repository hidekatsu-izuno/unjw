import java.io.ByteArrayOutputStream;
import java.io.FilePermission;
import java.io.InputStream;
import java.net.URI;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.spi.FileSystemProvider;
import java.nio.file.spi.FileTypeDetector;
import java.util.List;
import java.util.jar.JarFile;

public final class DefinedFileServicesProbe extends ClassLoader {
    public static final List<FileSystemProvider> PROVIDERS = FileSystemProvider.installedProviders();
    public static int instances;
    public static final Runtime.Version VERSION = Runtime.version();
    public static final Runtime.Version BASE = JarFile.baseVersion();
    public static final Runtime.Version RELEASE = JarFile.runtimeVersion();

    public static final class Detector extends FileTypeDetector {
        private int calls;
        public Detector() { instances++; }
        public String probeContentType(Path path) {
            return "text/x-call-" + ++calls;
        }
    }

    public static final class Reader {
        public static void visit() throws Exception {
            System.out.println("permission " + new FilePermission("probe", "read").getActions());
            System.out.println("versions " + (VERSION == Runtime.version()) + " "
                    + (BASE == JarFile.baseVersion()) + " " + (RELEASE == JarFile.runtimeVersion()));
            System.out.println("providers " + (FileSystemProvider.installedProviders() == PROVIDERS));
            System.out.println(Paths.get(URI.create("unjw-test:/path")));
            System.out.println(Files.probeContentType(Paths.get("probe")));
        }
    }

    private Class<?> reader() throws Exception {
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] chunk = new byte[4096];
            int n;
            while ((n = in.read(chunk)) != -1) out.write(chunk, 0, n);
            byte[] data = out.toByteArray();
            return defineClass("DefinedFileServicesProbe$Reader", data, 0, data.length);
        }
    }

    public static void main(String[] args) throws Exception {
        System.out.println(Files.probeContentType(Paths.get("probe")));
        // FilePermission reads this setting only once, including across loaders.
        System.out.println("initial " + new FilePermission("probe", "write").getActions());
        String key = "jdk.io.permissionsUseCanonicalPath";
        String previous = System.setProperty(key, "invalid-after-initialization");
        try {
            new DefinedFileServicesProbe().reader().getMethod("visit").invoke(null);
        } finally {
            if (previous == null) System.clearProperty(key);
            else System.setProperty(key, previous);
        }
        System.out.println(Files.probeContentType(Paths.get("probe")));
        System.out.println("instances " + instances);
    }
}
