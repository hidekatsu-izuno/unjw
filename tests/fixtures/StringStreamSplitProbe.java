import java.util.Spliterator;
import java.util.stream.IntStream;

public class StringStreamSplitProbe {
    static void dump(Spliterator.OfInt it, StringBuilder out, int depth) {
        out.append('(').append(it.characteristics()).append('/')
           .append(it.estimateSize()).append('/').append(it.getExactSizeIfKnown()).append(':');
        Spliterator.OfInt prefix = depth == 0 ? null : it.trySplit();
        if (prefix == null) {
            it.forEachRemaining((int n) -> out.append(n).append(','));
        } else {
            dump(prefix, out, depth - 1);
            dump(it, out, depth - 1);
        }
        out.append(')');
    }

    static void check(IntStream stream, boolean partial) {
        Spliterator.OfInt it = stream.spliterator();
        StringBuilder out = new StringBuilder();
        if (partial) it.tryAdvance((int n) -> out.append(n).append(';'));
        dump(it, out, 3);
        System.out.println(out);
    }

    static void batches(IntStream stream) {
        Spliterator.OfInt it = stream.spliterator();
        for (int i = 0; i < 3; i++) {
            Spliterator.OfInt part = it.trySplit();
            if (part == null) break;
            System.out.print(part.estimateSize() + "/" + it.estimateSize() + "/");
            long[] sum = {0};
            part.forEachRemaining((int n) -> sum[0] += n);
            System.out.println(sum[0]);
        }
    }

    static void count(String value) {
        int[] visited = {0};
        long result = value.codePoints().peek(n -> visited[0]++).count();
        System.out.println(result + "/" + visited[0]);
    }

    public static void main(String[] args) {
        StringBuilder builder = new StringBuilder();
        for (int i = 0; i < 4100; i++) builder.appendCodePoint(i % 3 == 0 ? 0x1f600 : i);
        String longText = builder.toString();
        batches(longText.chars());
        batches(longText.codePoints().parallel().map(n -> n + 1));
        count("ab\u00ff");
        count("ab\u0100");
        count(longText);
        for (String text : new String[]{"", "x", "a\u00ffbc", "\u0100abc", "\ud83d\ude00",
                "\ud83d\ude00a", "a\ud83d\ude00b", "\ud800a\udc00", "a\ud800\ud800\udc00\udc00",
                "\ud83d\ude00\ud83d\ude01\u0100xyz"}) {
            check(text.chars(), false);
            check(text.codePoints(), false);
            check(text.chars().parallel().map(n -> n + 1), false);
            check(text.codePoints().parallel().map(n -> n + 1), false);
            check(text.chars(), true);
            check(text.codePoints(), true);
        }
    }
}
