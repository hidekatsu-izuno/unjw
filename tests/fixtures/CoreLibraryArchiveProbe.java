import java.io.*;
import java.lang.ref.WeakReference;
import java.net.*;
import java.util.*;
import java.util.jar.JarFile;
import java.util.zip.*;

public class CoreLibraryArchiveProbe {
    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    // Simulate a peer that waits for a reply before sending more entries.
    private static class Feed extends FilterInputStream {
        Feed(byte[] data) {
            super(new ByteArrayInputStream(data));
        }
        public int read() throws IOException {
            if (available() == 0) throw new IOException("unexpected refill");
            return super.read();
        }
        public int read(byte[] b, int off, int len) throws IOException {
            if (len > 0 && available() == 0) throw new IOException("unexpected refill");
            return super.read(b, off, len);
        }
    }

    private static void zip() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        String[] names = {"one", "two"};
        try (ZipOutputStream out = new ZipOutputStream(bytes)) {
            for (String name : names) {
                out.putNextEntry(new ZipEntry(name));
                out.write(65);
                out.closeEntry();
            }
            out.flush();
            try (ZipInputStream in = new ZipInputStream(new Feed(bytes.toByteArray()))) {
                for (String name : names) {
                    check(name.equals(in.getNextEntry().getName()), name);
                    check(in.read() == 65 && in.read() == -1, "compressed data");
                }
            }
        }
    }

    private static JarFile file(URL url) throws IOException {
        return ((JarURLConnection) url.openConnection()).getJarFile();
    }

    private static WeakReference<JarFile> loaders(URL url) throws IOException {
        URL[] path = {url};
        try (URLClassLoader a = new URLClassLoader(path, null);
             URLClassLoader b = new URLClassLoader(path, null);
             InputStream first = a.getResourceAsStream("item");
             InputStream second = b.getResourceAsStream("item")) {
            check(first.read() == 65 && second.read() == 65, "first byte");
            URL item = a.findResources("item").nextElement();
            URL other = b.getResources("item").nextElement();
            try (InputStream in = item.openStream()) {
                check(in.read() == 65, "enumerated URL");
            }
            JarFile shared = file(item);
            a.close();
            check(second.read() == 66, "second loader");
            check(file(other) == shared && shared.size() > 0, "live shared file");
            return new WeakReference<>(shared);
        }
    }

    public static void main(String[] args) throws Exception {
        zip();
        Locale locale = new Locale("no", "NO", "NY");
        for (int i = 0; i < 2; i++) {
            ResourceBundle bundle = ResourceBundle.getBundle("message", locale);
            check("preferred".equals(bundle.getString("msg")), "Nynorsk lookup " + i);
        }
        URL jar = new File("dir!/probe.jar").toURI().toURL();
        WeakReference<JarFile> ref = loaders(jar);
        System.gc();
        check(ref.get() == null, "cache retained unused JarFile");
        try (URLClassLoader loader = new URLClassLoader(new URL[]{jar}, null)) {
            ResourceBundle bundle = ResourceBundle.getBundle("archive", Locale.ROOT, loader);
            check("ok".equals(bundle.getString("msg")), "bundle in dir!");
        }
    }
}
