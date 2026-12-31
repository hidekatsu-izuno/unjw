import java.util.Spliterator;
import java.util.regex.MatchResult;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RegexResultSplitProbe {
    static final Pattern WORD = Pattern.compile("([a-z])");

    static void action(Runnable op) {
        try {
            op.run();
        } catch (RuntimeException e) {
            System.out.print(e.getClass().getSimpleName());
        }
        System.out.print(" / ");
    }

    static void rest(Spliterator<MatchResult> it) {
        action(() -> it.forEachRemaining(m -> System.out.print(m.group(1))));
        action(() -> System.out.print(it.tryAdvance(m -> System.out.print(m.group(1)))));
        System.out.println();
    }

    static void bulk(int mode) {
        Matcher matcher = WORD.matcher("abcd");
        Spliterator<MatchResult> it = matcher.results().parallel().spliterator();
        if (mode == 0) it.tryAdvance(m -> System.out.print(m.group()));
        action(() -> it.forEachRemaining(m -> {
            System.out.print(m.group());
            if (m.start() == 1) {
                if (mode == 0) matcher.reset();
                if (mode == 1) throw new IllegalStateException();
                if (mode == 2) System.out.print(it.tryAdvance(n -> System.out.print(n.group())));
                if (mode == 3) matcher.find();
            }
        }));
        rest(it);
    }

    static void split(int length, boolean reset) {
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < length; i++) text.append((char) ('a' + i % 26));
        Matcher matcher = WORD.matcher(text);
        Spliterator<MatchResult> it = matcher.results().parallel().spliterator();
        Spliterator<MatchResult> prefix = it.trySplit();
        System.out.print(length + " " + prefix.estimateSize() + " ");
        if (reset) matcher.reset("xy");
        int[] next = {0};
        prefix.forEachRemaining(m -> {
            if (m.start() != next[0] || m.group(1).charAt(0) != text.charAt(next[0]++)) {
                throw new AssertionError("unstable split");
            }
        });
        System.out.print(next[0] + " ");
        rest(it);
    }

    public static void main(String[] args) {
        for (int i = 0; i < 4; i++) bulk(i);
        for (int length : new int[]{3, 1024, 1027}) {
            split(length, false);
            split(length, true);
        }
        Matcher m = WORD.matcher("abc");
        Spliterator<MatchResult> it = m.results().parallel().spliterator();
        m.reset("yx");
        rest(it);
        m.reset("ab");
        rest(it);
        Spliterator<MatchResult> initial = m.results().parallel().spliterator();
        action(() -> initial.forEachRemaining(null));
        rest(initial);
        Spliterator<MatchResult> tail = m.reset().results().parallel().spliterator();
        while (tail.tryAdvance(result -> System.out.print(result.group()))) {}
        rest(tail);
        m.reset();
        rest(tail);
    }
}
