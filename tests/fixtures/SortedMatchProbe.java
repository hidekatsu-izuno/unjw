import java.util.*;
import java.util.regex.*;

public class SortedMatchProbe {
    static long byRank(int count, int seed) {
        Map<String,Integer> values = new HashMap<>(128);
        List<String> order = new ArrayList<>(256);
        for (int i = 0; i < count; i++) {
            int val = seed + i * 31;
            String key = "sku:" + (val % 13) + "/" + (i % 7);
            values.put(key, val);
            order.add(key);
        }
        order.sort(Comparator.naturalOrder());
        long result = 17;
        for (int j = 0; j < count; j++) {
            Integer v = values.get(order.get(j));
            if (v != null) result += (long) v * (j + 7);
        }
        return result;
    }

    static long overflow(int seed) {
        Map<String,Integer> values = new HashMap<>(128);
        List<String> order = new ArrayList<>(256);
        for (int i = 0; i < 511; i++) {
            int val = seed - i * 4;
            String key = "sku:" + val + "-" + (seed + i);
            values.put(key, val);
            order.add(key);
        }
        order.sort(Comparator.naturalOrder());
        long result = -10;
        for (int j = 0; j < 511; j++) {
            Integer v = values.get(order.get(j));
            if (v != null) result ^= (long) v + j;
        }
        return result;
    }

    // No map or String key. Exercise the iterator and signed natural order.
    static long iterate(int n) {
        List<Integer> values = new ArrayList<>(n);
        for (int i = 0; i < n; i++) values.add(i * 7913259 - 19);
        values.sort(Comparator.naturalOrder());
        long result = 1;
        for (int x : values) result = result * 31 + x;
        return result;
    }

    // Explicit iterator without sorting. A fresh cursor starts at zero
    // on each traversal, including after early termination.
    static int scan(int n) {
        ArrayList<Integer> data = new ArrayList<>(n);
        for (int i = 0; i < n; i++) data.add(i - 5);
        int sum = 0;
        for (int stop = 0; stop < 5; stop++) {
            Iterator<Integer> it = data.iterator();
            while (it.hasNext()) {
                int value = it.next();
                if (value == stop) break;
                sum += value;
            }
        }
        return sum;
    }

    // No list or sorting. Check misses, replacement, and capacity fallback.
    static int lookup(int n) {
        HashMap<Integer,Integer> table = new HashMap<>(64);
        for (int j = 1; j < n; j++) table.put(j >> 1, 11 - j);
        int result = table.size();
        for (int i = n; i >= 0; i--) {
            Integer v = table.get(i);
            if (v != null) result ^= v * (i + 3);
        }
        return result;
    }

    static int stringMap(int n) {
        Map<String,Integer> table = new HashMap<>(n);
        for (int j = 0; j < n; j++) table.put("prod" + j, 13 * j);
        int result = 0;
        for (int i = 0; i < n; i++) result += table.get("prod" + i);
        return result;
    }

    static int changingList(int n) {
        List<Integer> values = new ArrayList<>(n);
        for (int i = 0; i < (n >> 1); i++) values.add(i);
        for (int v : values) values.add(v + 1);
        return values.size();
    }

    // A cursor saved across iterations must keep its own position.
    static int distinctCursors(int n) {
        List<Integer> list = new ArrayList<>(n);
        for (int i = 0; i < n; i++) list.add(i);
        Iterator<Integer> saved = null;
        int total = 0;
        for (int i = 0; i < n; i++) {
            Iterator<Integer> current = list.iterator();
            if (i != 0) total += saved.next();
            total += current.next();
            saved = current;
        }
        return total;
    }

    // Lengths 1 and 17 use the same slot. Rewriting the builder before
    // matches() must not change the captured snapshot.
    static int snapshots(Pattern pattern, String[] texts) {
        StringBuilder b = new StringBuilder();
        int result = 0;
        for (String text : texts) {
            b.setLength(0);
            b.append(text);
            Matcher m = pattern.matcher(b.toString());
            b.setLength(0);
            b.append("different");
            if (m.matches()) result = result * 31 + m.group(1).length() + m.start(1);
        }
        return result;
    }

    static void savedGroups(Pattern pattern, String[] texts) {
        StringBuilder b = new StringBuilder();
        String[] saved = new String[texts.length];
        for (int i = 0; i < texts.length; i++) {
            b.setLength(0);
            b.append(texts[i]);
            Matcher m = pattern.matcher(b.toString());
            if (m.matches()) saved[i] = m.group();
        }
        for (int j = 0; j < saved.length; j++) System.out.println(saved[j]);
    }

    static void records(Pattern[] patterns, CharSequence[] inputs) {
        for (int i = 0; i < inputs.length; i++) {
            Matcher matcher = patterns[i / 4].matcher(inputs[i]);
            if (matcher.matches()) System.out.println(matcher.group(1) + ":" + matcher.start(1));
            else System.out.println("miss");
        }
    }

    static void escaped(Pattern p, String[] inputs) {
        Matcher[] saved = new Matcher[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            Matcher matcher = p.matcher(inputs[i]);
            matcher.matches();
            saved[i] = matcher;
        }
        for (Matcher matcher : saved) System.out.println(matcher.group(1));
    }

    static int length(Matcher m, int index) {
        return m.group(index).length();
    }

    static void boundaries() {
        Matcher m = Pattern.compile("(a)?(b*)").matcher("");
        for (int i : new int[]{-1, 0, 1, 2, 3}) {
            m.reset();
            try { System.out.println(length(m, i)); }
            catch (IllegalStateException e) { System.out.println("no match"); }
            m.matches();
            try { System.out.println(length(m, i)); }
            catch (IndexOutOfBoundsException e) { System.out.println("bad index"); }
            catch (NullPointerException e) { System.out.println("absent group"); }
        }
        for (int cap : new int[]{0, 3, 16, 41, 128}) {
            StringBuilder b = new StringBuilder(cap);
            for (int v : new int[]{-1, 0, 9, 10, 99, 100, 1000, 10000, 999999,
                                  1000000, Integer.MIN_VALUE, Integer.MAX_VALUE}) {
                b.setLength(0);
                b.append("abc").append(v).append(':').append((char) v).append("äΩ");
                System.out.println(b.toString() + "/" + b.capacity());
            }
        }
    }

    static void check(Pattern p, String text) {
        Matcher m = p.matcher(text);
        boolean ok = m.matches();
        System.out.println(text + " " + ok);
        if (ok) {
            for (int i = 0; i <= m.groupCount(); i++)
                System.out.println(i + "/" + m.start(i) + "/" + m.end(i) + "/" + m.group(i));
            System.out.println(m.find());
            System.out.println(m.reset().matches());
        }
    }

    public static void main(String[] args) {
        for (int count : new int[]{0, 42, 128, 511, 3013}) {
            System.out.println(iterate(count));
            System.out.println(scan(count));
            System.out.println(lookup(count));
            System.out.println(stringMap(count));
            for (int seed : new int[]{Integer.MIN_VALUE, -7191, 0, 911, Integer.MAX_VALUE})
                System.out.println(byRank(count, seed));
        }
        try {
            System.out.println(changingList(20));
        } catch (ConcurrentModificationException expected) {
            System.out.println("concurrent change");
        }
        System.out.println(overflow(3));
        System.out.println(overflow(Integer.MIN_VALUE));
        System.out.println(distinctCursors(9));
        boundaries();
        String[] texts = {"x", "猫", "", "y".repeat(17), "a", "𐐀", "99", "x".repeat(256),
                          "z".repeat(257), "x".repeat(17), "α", "42", "b", "33"};
        Pattern suffixPattern = Pattern.compile(".*?([a-z]+|[0-9]+)");
        System.out.println(snapshots(suffixPattern, texts));
        savedGroups(Pattern.compile("(.*)"), texts);
        Pattern digits = Pattern.compile("^(\\d+)0$");
        records(new Pattern[]{digits, Pattern.compile("(a)?(b+)")},
                new CharSequence[]{"10", "x", "330", "40", "ab", "b", new StringBuilder("abb"), "abbb"});
        escaped(digits, new String[]{"10", "200", "3000"});
        for (String suffix : new String[]{"", null, "abc", "äΩ", "𐐀", "x".repeat(32), "猫".repeat(33)})
            System.out.println(new StringBuilder("X").append(suffix).toString());
        Pattern record = Pattern.compile("^(\\w+)\\s+([a-z0-9_-]+):(\\d{2})$");
        for (String s : new String[]{"", "   a:00", "foo a-b_6:19", "A9\t  z:00",
                                     "a a:3", "Ü b:44", "abc :00", "a a:22\n", "x y:34!"})
            check(record, s);
        check(Pattern.compile("^(\\d+)0$"), "1000");
        check(Pattern.compile("^(\\d+)0$"), "0");
        check(Pattern.compile("^(\\d+)0$"), "x0");
        check(Pattern.compile(record.pattern(), Pattern.CASE_INSENSITIVE), "foo ABC:12");
        check(Pattern.compile(record.pattern(), Pattern.UNICODE_CHARACTER_CLASS), "ü abc:12");
        check(Pattern.compile("^((a+)b)(\\d+)$"), "aaab123");
        check(Pattern.compile("^([a-z]+)$"), "ok");
        for (int i : new int[]{0, 3, -9, 10, -100, Integer.MIN_VALUE, Integer.MAX_VALUE})
            System.out.println("k=" + i + ":\u0000" + (i+1) + ":" + (i-1));
    }
}
