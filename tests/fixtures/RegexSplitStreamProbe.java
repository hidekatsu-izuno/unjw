import java.util.Iterator;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import java.util.stream.Stream;

public class RegexSplitStreamProbe {
    static void split(String regex, String input) {
        System.out.println(Pattern.compile(regex).splitAsStream(input)
                .map(value -> "[" + value + "]").collect(Collectors.joining(",")));
    }

    public static void main(String[] args) {
        split(",", "");
        split(",", "abc");
        split(",", ",");
        split(",", ",a,,b,,,");
        split("::|,", "α::β,,中:::c,");
        split("", "abc");
        split("(?=b)", "abcbb");
        split("(?<=[:])", "x:y::z");
        split("^|$", "abc");
        split("[0-9]+", "123a456b789");
        split("\\s+", " one two   three ");
        Pattern comma = Pattern.compile(",");
        Iterator<String> values = comma.splitAsStream(",,x,,,y,,").iterator();
        while (values.hasNext()) System.out.println(values.hasNext() + "/" + values.next());
        StringBuilder mutable = new StringBuilder("red,green");
        Stream<String> deferred = comma.splitAsStream(mutable);
        mutable.append(",blue");
        System.out.println(deferred.collect(Collectors.joining("/")));
        System.out.println(comma.splitAsStream("left,right,last").limit(1).findFirst().get());
        System.out.println(comma.splitAsStream("a,b").spliterator().characteristics());
        comma.splitAsStream("a,,b,,,").parallel().spliterator()
            .forEachRemaining(s -> System.out.println("[" + s + "]"));
    }
}
