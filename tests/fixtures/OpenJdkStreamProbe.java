import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.charset.UnmappableCharacterException;
import java.nio.file.Files;
import java.nio.file.Path;

public class OpenJdkStreamProbe {
    static int failures;

    static void check(int id, boolean ok) {
        System.out.println("JDK-" + id + (ok ? " PASS" : " FAIL"));
        if (!ok) failures++;
    }

    static class Lines extends PrintStream {
        Lines(OutputStream out) { super(out); }
        public void println() { print("***"); super.println(); }
    }

    static class TranslatedFile extends RandomAccessFile {
        int reads;
        TranslatedFile(File file) throws IOException { super(file, "r"); }
        public int read() throws IOException {
            reads++;
            int value = super.read();
            return value == 'x' ? 'y' : value;
        }
    }

    static boolean invalidCount(int token) throws IOException, ClassNotFoundException {
        // TC_RESET then a standalone descriptor, or TC_OBJECT then its descriptor.
        byte[] data = {(byte)0xac, (byte)0xed, 0, 5, (byte)token, 0x7d, -1, -1, -1, -1, 0x70, 0, 0, 0, 0x78};
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(data))) {
            in.readObject();
            return false;
        } catch (StreamCorruptedException expected) {
            return true;
        }
    }

    static boolean encoding(Path file) throws IOException {
        try (BufferedWriter w = Files.newBufferedWriter(file, StandardCharsets.US_ASCII)) {
            w.write("\u00ff");
            try {
                w.flush();
                return false;
            } catch (UnmappableCharacterException expected) {
                w.write("ok");
            }
        }
        return "ok".equals(new String(Files.readAllBytes(file), StandardCharsets.US_ASCII));
    }

    public static void main(String[] args) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (Lines lines = new Lines(bytes)) {
            lines.println("test");
            lines.println(42);
            lines.println(new char[]{'x'});
        }
        String nl = "***" + System.lineSeparator();
        check(8307863, bytes.toString("UTF-8").equals("test" + nl + "42" + nl + "x" + nl));

        Path file = Files.createTempFile("readline", ".txt");
        try {
            Files.write(file, new byte[]{'x', 13, 10, 'x', 13, 'x', 10});
            try (TranslatedFile reader = new TranslatedFile(file.toFile())) {
                check(8378469, "y".equals(reader.readLine()) && reader.reads == 3
                        && "y".equals(reader.readLine()) && reader.getFilePointer() == 5
                        && "y".equals(reader.readLine()) && reader.readLine() == null);
            }
            check(7093345, encoding(file));
        } finally {
            Files.delete(file);
        }
        check(8393526, invalidCount(0x79) && invalidCount(0x73));
        if (failures != 0) throw new AssertionError(failures);
    }
}
