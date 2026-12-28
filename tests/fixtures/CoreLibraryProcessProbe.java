import java.io.InputStream;

public class CoreLibraryProcessProbe {
    public static void main(String[] args) throws Exception {
        Process child = new ProcessBuilder("exit-print").start();
        try (InputStream out = child.getInputStream(); InputStream err = child.getErrorStream()) {
            if (out.read() != 'R') throw new AssertionError("ready");
            child.destroy();
            if (child.waitFor() != 42) throw new AssertionError("termination");
            child.destroy();
            if (out.read() != 'O' || err.read() != 'E' || out.read() != -1 || err.read() != -1) {
                throw new AssertionError("termination output");
            }
        } finally {
            if (child.isAlive()) child.destroyForcibly();
        }
    }
}
