import java.io.*;
import java.util.*;
import java.util.concurrent.ConcurrentSkipListSet;

public class CoreLibraryTextProbe {
    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static class Sink extends ByteArrayOutputStream {
        int flushes;
        public void flush() { flushes++; }
    }

    static class ChangingSet extends ConcurrentSkipListSet<Integer> {
        boolean grow;
        public Iterator<Integer> iterator() {
            if (grow) add(2);
            else clear();
            return super.iterator();
        }
    }

    public static void main(String[] args) throws Exception {
        ChangingSet set = new ChangingSet();
        set.add(1);
        check(new TreeSet<Integer>(set).isEmpty(), "shrinking collection");
        set.add(1);
        set.grow = true;
        check(new TreeSet<Integer>(set).size() == 2, "growing collection");

        Sink sink = new Sink();
        PrintStream stream = new PrintStream(sink, true, "UTF-8");
        stream.print('A');
        stream.print('字');
        check(sink.flushes == 0, "char flush");
        stream.print('\n');
        check(sink.flushes == 1, "newline");
        stream.write(new byte[] {66});
        check(sink.flushes == 2 && sink.toString("UTF-8").equals("A字\nB"), "byte array");

        Scanner scanner = new Scanner("Line0\n\r\n  \nend\n");
        scanner.nextLine();
        check("".equals(scanner.findInLine("^\\s*$")), "empty line");
        check(scanner.nextLine().isEmpty(), "separator");
        check("  ".equals(scanner.findInLine("^\\s*$")), "blank line");
        scanner.nextLine();
        check(scanner.findInLine("^\\s*$") == null, "nonempty line");
        check("end".equals(scanner.nextLine()), "next line");
        check(scanner.findInLine(".*") == null, "end of input");
    }
}
