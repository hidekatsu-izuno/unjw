import java.io.*;
import java.security.*;
import java.util.jar.*;

public class JarLimitsProbe {
    private static int count(CodeSigner[] signers) {
        if (signers == null) return 0;
        if (signers.length == 0) throw new AssertionError("expected null");
        return signers.length;
    }
    private static void read(InputStream in, JarEntry entry) throws IOException {
        byte[] buffer = new byte[512];
        while (in.read(buffer) != -1) {}
        System.out.println(entry.getName() + " " + count(entry.getCodeSigners()));
    }
    public static void main(String[] args) throws Exception {
        CodeSource source = JarLimitsProbe.class.getProtectionDomain().getCodeSource();
        System.out.println("class " + count(source.getCodeSigners()));
        if (args.length != 0) {
            Security.setProperty("jdk.jar.disabledAlgorithms", args[0]);
            if (args.length > 1) Security.setProperty("jdk.disabled.namedCurves", args[1]);
        }
        try (JarFile file = new JarFile("fixture.jar")) {
            JarEntry entry = file.getJarEntry("payload");
            try (InputStream input = file.getInputStream(entry)) {
                read(input, entry);
            }
        }
        try (JarInputStream input = new JarInputStream(new FileInputStream("fixture.jar"))) {
            for (JarEntry entry; (entry = input.getNextJarEntry()) != null;) {
                if ("payload".equals(entry.getName())) {
                    read(input, entry);
                    return;
                }
            }
        }
        throw new AssertionError("missing payload");
    }
}
